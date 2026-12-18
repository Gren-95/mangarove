//! Upkeep of the server: backups, clearing caches, and its version.
use super::*;

/// What goes into a backup. Each is a flag of Suwayomi's `PartialBackupFlags`; one not given
/// goes in.
#[derive(Deserialize, Serialize, Clone, Copy, Debug, PartialEq)]
#[serde(rename_all = "camelCase", default)]
pub struct BackupFlags {
    pub include_manga: bool,
    pub include_categories: bool,
    pub include_chapters: bool,
    pub include_tracking: bool,
    pub include_history: bool,
    pub include_client_data: bool,
    pub include_server_settings: bool,
}

impl Default for BackupFlags {
    fn default() -> Self {
        Self {
            include_manga: true,
            include_categories: true,
            include_chapters: true,
            include_tracking: true,
            include_history: true,
            include_client_data: true,
            include_server_settings: true,
        }
    }
}

/// What checking a backup found: sources and trackers it needs that this Suwayomi lacks.
#[derive(Serialize, Debug, PartialEq, Default)]
pub struct BackupCheck {
    pub missing_sources: Vec<String>,
    pub missing_trackers: Vec<String>,
}

/// How far a restore is. `state` is Suwayomi's: IDLE, RESTORING_CATEGORIES, RESTORING_MANGA,
/// RESTORING_META, RESTORING_SETTINGS, SUCCESS or FAILURE.
#[derive(Deserialize, Serialize, Debug, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct RestoreStatus {
    pub state: String,
    pub total_manga: i64,
    pub manga_progress: i64,
}

/// The version of the server and its kind of builds ("Stable" or "Preview").
pub struct About {
    pub version: String,
    pub build_type: String,
}

/// A release of the server, on one channel.
#[derive(Deserialize, Serialize, Debug, PartialEq, Clone)]
pub struct Release {
    pub channel: String,
    pub tag: String,
    pub url: String,
}

const RESTORE_STATUS: &str = "state totalManga mangaProgress";

/// A body for a GraphQL request with one file, as the GraphQL multipart request spec has it:
/// the query, then which variable the file is, then the file. Returns the boundary too.
pub fn multipart(query: &str, variable: &str, file: &[u8], name: &str) -> (String, Vec<u8>) {
    let operations = json!({ "query": query, "variables": { variable: null } });
    let map = json!({ "0": [format!("variables.{variable}")] });
    let boundary = boundary(file, crate::saving::now_ms());
    let name: String = name.chars().filter(|c| c.is_ascii_alphanumeric() || "._-".contains(*c)).take(80).collect();
    let mut body = Vec::with_capacity(file.len() + 512);
    for (field, value) in [("operations", operations.to_string()), ("map", map.to_string())] {
        body.extend(format!("--{boundary}\r\nContent-Disposition: form-data; name=\"{field}\"\r\n\r\n{value}\r\n").as_bytes());
    }
    body.extend(format!("--{boundary}\r\nContent-Disposition: form-data; name=\"0\"; filename=\"{name}\"\r\nContent-Type: application/octet-stream\r\n\r\n").as_bytes());
    body.extend(file);
    body.extend(format!("\r\n--{boundary}--\r\n").as_bytes());
    (boundary, body)
}

/// A boundary between the parts that is not found in the file itself.
fn boundary(file: &[u8], mut seed: u64) -> String {
    loop {
        let candidate = format!("mangarove-{seed:x}");
        if !file.windows(candidate.len()).any(|w| w == candidate.as_bytes()) {
            return candidate;
        }
        seed = seed.wrapping_mul(31).wrapping_add(7);
    }
}

/// Whether `latest` is a newer build than `current`, both versions such as "v2.1.1867".
pub fn is_newer(latest: &str, current: &str) -> bool {
    matches!((build_of(latest), build_of(current)), (Some(latest), Some(current)) if latest > current)
}

impl Suwayomi {
    /// A GraphQL request carrying one file, as `$b`.
    async fn gql_file(&self, query: &str, file: &[u8], name: &str) -> Res<Value> {
        let (boundary, body) = multipart(query, "b", file, name);
        let url = format!("{}/api/graphql", self.base);
        let kind = format!("multipart/form-data; boundary={boundary}");
        let sent = async {
            let reply = self.send(|| self.http.post(&url).header("content-type", &kind).body(body.clone())).await?;
            let reply: Value = reply.json().await.map_err(unreachable)?;
            Self::answer_of(query, reply)
        };
        sent.await.inspect_err(|error| crate::failure::remember("Suwayomi", error))
    }

    /// Makes a backup and returns where Suwayomi keeps it for a while.
    pub async fn create_backup(&self, flags: &BackupFlags) -> Res<String> {
        // The flags one by one, so the query does not depend on the name of their input type.
        let data = self
            .gql(
                "mutation($m:Boolean,$c:Boolean,$ch:Boolean,$t:Boolean,$h:Boolean,$cd:Boolean,$s:Boolean){createBackup(input:{flags:{\
                 includeManga:$m,includeCategories:$c,includeChapters:$ch,includeTracking:$t,includeHistory:$h,\
                 includeClientData:$cd,includeServerSettings:$s}}){url}}",
                json!({
                    "m": flags.include_manga, "c": flags.include_categories, "ch": flags.include_chapters, "t": flags.include_tracking,
                    "h": flags.include_history, "cd": flags.include_client_data, "s": flags.include_server_settings,
                }),
            )
            .await?;
        parse(&data["createBackup"]["url"])
    }

    /// The file of a backup just made. `path` is what `create_backup` returned.
    pub async fn backup_file(&self, path: &str) -> Res<axum::body::Bytes> {
        // Only a path on Suwayomi itself, never an address elsewhere.
        if !path.starts_with('/') || path.starts_with("//") {
            return Err(format!("Unexpected backup address {path}"));
        }
        Ok(self.bytes(path).await?.1)
    }

    /// Reads a backup without restoring it. A damaged file is an error.
    pub async fn validate_backup(&self, file: &[u8], name: &str) -> Res<BackupCheck> {
        let data = self
            .gql_file("query($b:Upload!){validateBackup(input:{backup:$b}){missingSources{id name} missingTrackers{name}}}", file, name)
            .await?;
        let names = |list: &Value| -> Vec<String> {
            list.as_array().into_iter().flatten().filter_map(|item| item["name"].as_str().map(String::from)).collect()
        };
        let found = &data["validateBackup"];
        if found.is_null() {
            return Err("Suwayomi could not read the backup".into());
        }
        Ok(BackupCheck { missing_sources: names(&found["missingSources"]), missing_trackers: names(&found["missingTrackers"]) })
    }

    /// Starts restoring a backup; returns the id to follow it by.
    pub async fn restore_backup(&self, file: &[u8], name: &str) -> Res<String> {
        let query = format!("mutation($b:Upload!){{restoreBackup(input:{{backup:$b}}){{id status{{{RESTORE_STATUS}}}}}}}");
        let data = self.gql_file(&query, file, name).await?;
        parse(&data["restoreBackup"]["id"])
    }

    pub async fn restore_status(&self, id: &str) -> Res<RestoreStatus> {
        let data = self.gql(&format!("query($id:String!){{restoreStatus(id:$id){{{RESTORE_STATUS}}}}}"), json!({ "id": id })).await?;
        parse(&data["restoreStatus"])
    }

    /// Removes pages and covers kept from browsing. Downloads and the covers of the library stay.
    pub async fn clear_cached_images(&self) -> Res<()> {
        self.gql("mutation{clearCachedImages(input:{cachedPages:true,cachedThumbnails:true}){cachedPages cachedThumbnails}}", json!({}))
            .await
            .map(drop)
    }

    /// Forgets the cookies and cache of the browser Suwayomi uses for sites with checks.
    pub async fn clear_browser(&self) -> Res<()> {
        self.gql("mutation{clearCookiesAndCache(input:{}){clientMutationId}}", json!({})).await.map(drop)
    }

    pub async fn about(&self) -> Res<About> {
        let data = self.gql("{aboutServer{version buildType}}", json!({})).await?;
        let about = &data["aboutServer"];
        Ok(About { version: parse(&about["version"])?, build_type: about["buildType"].as_str().unwrap_or_default().to_string() })
    }

    /// The newest release of each channel, as Suwayomi learns from where it is published.
    pub async fn server_releases(&self) -> Res<Vec<Release>> {
        let data = self.gql("{checkForServerUpdates{channel tag url}}", json!({})).await?;
        parse(&data["checkForServerUpdates"])
    }

    /// Asks the source for the details of a title again, its cover among them. Suwayomi forgets
    /// the cover it kept when the source gives a new one.
    pub async fn refresh_details(&self, manga: i64) -> Res<()> {
        self.gql("mutation($id:Int!){fetchManga(input:{id:$id}){manga{id}}}", json!({ "id": manga })).await.map(drop)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_file_goes_as_the_graphql_multipart_spec_says() {
        let (boundary, body) = multipart("query($b:Upload!){x}", "b", b"\x1f\x8bfile", "my backup.tachibk");
        let text = String::from_utf8_lossy(&body);
        assert!(text.starts_with(&format!("--{boundary}\r\nContent-Disposition: form-data; name=\"operations\"\r\n\r\n")));
        assert!(text.contains(r#"{"query":"query($b:Upload!){x}","variables":{"b":null}}"#));
        assert!(text.contains(r#"name="map""#) && text.contains(r#"{"0":["variables.b"]}"#));
        assert!(text.contains("name=\"0\"; filename=\"mybackup.tachibk\"\r\nContent-Type: application/octet-stream\r\n\r\n"));
        assert!(text.ends_with(&format!("file\r\n--{boundary}--\r\n")));
    }

    #[test]
    fn the_boundary_is_not_in_the_file() {
        assert_eq!(boundary(b"plain", 255), "mangarove-ff");
        let other = boundary(b"xx--mangarove-ffyy", 255);
        assert!(other != "mangarove-ff" && other.starts_with("mangarove-"));
    }

    #[test]
    fn newer_builds_are_told_apart() {
        assert!(is_newer("v2.1.1900", "v2.1.1867"));
        assert!(!is_newer("v2.1.1867", "v2.1.1867") && !is_newer("v2.0.1700", "v2.1.1867") && !is_newer("nonsense", "v2.1.1867"));
    }
}
