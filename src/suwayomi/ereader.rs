//! E-readers: Suwayomi's own catalogue for them (OPDS), and its KOReader sync, which shares
//! progress through a KOReader sync server.
use super::*;

/// What Suwayomi does for e-readers, as its settings say.
#[derive(Deserialize, Clone, Debug, Default)]
#[serde(rename_all = "camelCase", default)]
pub struct Ereader {
    /// NONE, BASIC_AUTH, SIMPLE_LOGIN or UI_LOGIN.
    pub auth_mode: String,
    /// Downloads are kept as CBZ files, which an e-reader gets as they are.
    pub download_as_cbz: bool,
    /// Pages read in the e-reader count as progress when they are streamed.
    pub opds_enable_page_read_progress: bool,
    pub opds_mark_as_read_on_download: bool,
    pub opds_show_only_downloaded_chapters: bool,
    /// BINARY (the file's contents) or FILENAME.
    pub koreader_sync_checksum_method: String,
    /// When KOReader's progress is newer: PROMPT, KEEP_LOCAL, KEEP_REMOTE or DISABLED.
    pub koreader_sync_strategy_forward: String,
    /// When it is older.
    pub koreader_sync_strategy_backward: String,
    #[serde(skip)]
    pub sync: KoSync,
}

/// The KOReader sync account Suwayomi uses.
#[derive(Deserialize, Clone, Debug, Default, PartialEq)]
#[serde(rename_all = "camelCase", default)]
pub struct KoSync {
    pub is_logged_in: bool,
    pub server_address: Option<String>,
    pub username: Option<String>,
}

/// How differences between KOReader and Suwayomi are solved, and how documents are matched.
#[derive(Deserialize, Serialize, Clone, Debug, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct KoSyncRules {
    pub koreader_sync_strategy_forward: String,
    pub koreader_sync_strategy_backward: String,
    pub koreader_sync_checksum_method: String,
}

pub const STRATEGIES: [&str; 4] = ["PROMPT", "KEEP_LOCAL", "KEEP_REMOTE", "DISABLED"];
pub const CHECKSUMS: [&str; 2] = ["BINARY", "FILENAME"];

impl KoSyncRules {
    pub fn is_known(&self) -> bool {
        STRATEGIES.contains(&self.koreader_sync_strategy_forward.as_str())
            && STRATEGIES.contains(&self.koreader_sync_strategy_backward.as_str())
            && CHECKSUMS.contains(&self.koreader_sync_checksum_method.as_str())
    }
}

/// What opening a chapter found on the KOReader sync server.
#[derive(Clone, Debug, PartialEq)]
pub enum Pulled {
    /// Suwayomi took KOReader's page, as its rules say.
    Taken(i64),
    /// The two differ and Suwayomi asks: the device and its page (from 0, as `lastPageRead`).
    Asked { device: String, page: i64 },
}

const EREADER_SETTINGS: &str = "authMode downloadAsCbz opdsEnablePageReadProgress opdsMarkAsReadOnDownload opdsShowOnlyDownloadedChapters \
     koreaderSyncChecksumMethod koreaderSyncStrategyForward koreaderSyncStrategyBackward";
const KOSYNC_STATUS: &str = "isLoggedIn serverAddress username";

impl Suwayomi {
    pub async fn ereader(&self) -> Res<Ereader> {
        let data = self.gql(&format!("{{settings{{{EREADER_SETTINGS}}} koSyncStatus{{{KOSYNC_STATUS}}}}}"), json!({})).await?;
        let mut found: Ereader = parse(&data["settings"])?;
        found.sync = parse(&data["koSyncStatus"]).unwrap_or_default();
        Ok(found)
    }

    pub async fn kosync_status(&self) -> Res<KoSync> {
        let data = self.gql(&format!("{{koSyncStatus{{{KOSYNC_STATUS}}}}}"), json!({})).await?;
        parse(&data["koSyncStatus"])
    }

    /// Signs Suwayomi in to a KOReader sync server; a user it does not know yet is registered
    /// there. The message says why it did not work.
    pub async fn kosync_connect(&self, server: &str, user: &str, password: &str) -> Res<KoSync> {
        let data = self
            .gql(
                &format!(
                    "mutation($s:String!,$u:String!,$p:String!){{connectKoSyncAccount(input:{{serverAddress:$s,username:$u,password:$p}})\
                     {{message status{{{KOSYNC_STATUS}}}}}}}"
                ),
                json!({ "s": server, "u": user, "p": password }),
            )
            .await?;
        let answer = &data["connectKoSyncAccount"];
        let status: KoSync = parse(&answer["status"]).unwrap_or_default();
        if status.is_logged_in {
            Ok(status)
        } else {
            Err(answer["message"].as_str().unwrap_or("The sync server said no").to_string())
        }
    }

    pub async fn kosync_logout(&self) -> Res<()> {
        self.gql(&format!("mutation{{logoutKoSyncAccount(input:{{}}){{status{{{KOSYNC_STATUS}}}}}}}"), json!({})).await.map(drop)
    }

    pub async fn set_kosync_rules(&self, rules: &KoSyncRules) -> Res<()> {
        self.gql(
            "mutation($s:PartialSettingsTypeInput!){setSettings(input:{settings:$s}){settings{koreaderSyncStrategyForward}}}",
            json!({ "s": rules }),
        )
        .await
        .map(drop)
    }

    /// Asks Suwayomi to compare a chapter's progress with the KOReader sync server's, and to
    /// apply its rules. `before`: the page Mangarove knew.
    pub async fn kosync_pull(&self, chapter: i64, before: i64) -> Res<Option<Pulled>> {
        let data = self
            .gql(
                "mutation($id:Int!){pullKoSyncProgress(input:{chapterId:$id}){chapter{lastPageRead} syncConflict{deviceName remotePage}}}",
                json!({ "id": chapter }),
            )
            .await?;
        Ok(pulled(&data["pullKoSyncProgress"], before))
    }
}

fn pulled(answer: &Value, before: i64) -> Option<Pulled> {
    let conflict = &answer["syncConflict"];
    if let Some(page) = conflict["remotePage"].as_i64() {
        let device = conflict["deviceName"].as_str().filter(|d| !d.trim().is_empty()).unwrap_or("KOReader");
        return Some(Pulled::Asked { device: device.to_string(), page: page.max(0) });
    }
    answer["chapter"]["lastPageRead"].as_i64().filter(|page| *page != before).map(Pulled::Taken)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn what_a_pull_found() {
        assert_eq!(pulled(&json!({"chapter": {"lastPageRead": 3}, "syncConflict": null}), 3), None);
        assert_eq!(pulled(&json!({"chapter": {"lastPageRead": 7}, "syncConflict": null}), 3), Some(Pulled::Taken(7)));
        let asked = json!({"chapter": {"lastPageRead": 3}, "syncConflict": {"deviceName": "Kobo", "remotePage": 9}});
        assert_eq!(pulled(&asked, 3), Some(Pulled::Asked { device: "Kobo".into(), page: 9 }));
        let unnamed = json!({"syncConflict": {"deviceName": " ", "remotePage": 2}});
        assert_eq!(pulled(&unnamed, 0), Some(Pulled::Asked { device: "KOReader".into(), page: 2 }));
        assert_eq!(pulled(&Value::Null, 0), None);
    }

    #[test]
    fn only_known_rules_are_sent() {
        let rules = |f: &str, b: &str, c: &str| KoSyncRules {
            koreader_sync_strategy_forward: f.into(),
            koreader_sync_strategy_backward: b.into(),
            koreader_sync_checksum_method: c.into(),
        };
        assert!(rules("PROMPT", "DISABLED", "BINARY").is_known());
        assert!(!rules("PROMPT", "SOMETIMES", "BINARY").is_known());
        assert!(!rules("PROMPT", "DISABLED", "MD5").is_known());
    }
}
