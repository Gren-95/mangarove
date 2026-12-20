//! Trackers, such as AniList and MyAnimeList: Suwayomi signs in to them, keeps the links of titles
//! and sends progress. Names, passwords and tokens go to Suwayomi only; nothing here keeps or logs
//! them.
use super::*;

#[derive(Clone, Debug, PartialEq)]
pub struct TrackStatus {
    pub value: i64,
    pub name: String,
}

#[derive(Clone, Debug)]
pub struct Tracker {
    pub id: i64,
    pub name: String,
    pub is_logged_in: bool,
    pub is_token_expired: bool,
    /// Where to sign in through the site; none for trackers that take a name and password.
    pub auth_url: Option<String>,
    pub supports_track_deletion: bool,
    pub supports_reading_dates: bool,
    pub supports_private_tracking: bool,
    pub statuses: Vec<TrackStatus>,
    pub scores: Vec<String>,
}

impl Tracker {
    /// Signed in, and the sign in still holds.
    pub fn is_usable(&self) -> bool {
        self.is_logged_in && !self.is_token_expired
    }

    pub fn status_name(&self, value: i64) -> &str {
        self.statuses.iter().find(|s| s.value == value).map_or("", |s| s.name.as_str())
    }
}

/// A title's link to a tracker.
#[derive(Clone, Debug)]
pub struct TrackRecord {
    pub id: i64,
    pub tracker_id: i64,
    pub title: String,
    pub last_chapter_read: f64,
    /// 0 when the tracker does not know.
    pub total_chapters: i64,
    pub status: i64,
    pub display_score: String,
    pub remote_url: String,
    /// In ms; 0 when not set.
    pub start_date: i64,
    pub finish_date: i64,
    pub private: bool,
}

/// A title a tracker found.
#[derive(Clone, Debug)]
pub struct TrackSearch {
    pub remote_id: String,
    pub title: String,
    pub total_chapters: i64,
    pub tracking_url: String,
    pub summary: String,
    pub publishing_status: String,
    pub publishing_type: String,
    pub start_date: String,
}

/// Changes to a link; what is left out stays as it is.
#[derive(Default, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct TrackChange {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub status: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub last_chapter_read: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub score_string: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub start_date: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub finish_date: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub private: Option<bool>,
}

const TRACKER: &str = "id name isLoggedIn isTokenExpired authUrl supportsTrackDeletion supportsReadingDates supportsPrivateTracking statuses{value name} scores";
const RECORD: &str = "id trackerId title lastChapterRead totalChapters status displayScore remoteUrl startDate finishDate private";

/// Suwayomi gives large numbers as text.
fn long(value: &Value) -> i64 {
    value.as_i64().or_else(|| value.as_str().and_then(|s| s.parse().ok())).unwrap_or(0)
}

fn text(value: &Value) -> String {
    value.as_str().unwrap_or_default().to_string()
}

fn tracker(n: &Value) -> Option<Tracker> {
    Some(Tracker {
        id: n["id"].as_i64()?,
        name: n["name"].as_str()?.to_string(),
        is_logged_in: n["isLoggedIn"].as_bool().unwrap_or(false),
        is_token_expired: n["isTokenExpired"].as_bool().unwrap_or(false),
        auth_url: n["authUrl"].as_str().filter(|u| u.starts_with("https://")).map(str::to_string),
        supports_track_deletion: n["supportsTrackDeletion"].as_bool().unwrap_or(false),
        supports_reading_dates: n["supportsReadingDates"].as_bool().unwrap_or(false),
        supports_private_tracking: n["supportsPrivateTracking"].as_bool().unwrap_or(false),
        statuses: n["statuses"]
            .as_array()
            .into_iter()
            .flatten()
            .filter_map(|s| Some(TrackStatus { value: s["value"].as_i64()?, name: s["name"].as_str()?.to_string() }))
            .collect(),
        scores: n["scores"].as_array().into_iter().flatten().filter_map(|s| s.as_str().map(str::to_string)).collect(),
    })
}

fn record(n: &Value) -> Option<TrackRecord> {
    Some(TrackRecord {
        id: n["id"].as_i64()?,
        tracker_id: n["trackerId"].as_i64()?,
        title: text(&n["title"]),
        last_chapter_read: n["lastChapterRead"].as_f64().unwrap_or(0.0),
        total_chapters: n["totalChapters"].as_i64().unwrap_or(0),
        status: n["status"].as_i64().unwrap_or(0),
        display_score: text(&n["displayScore"]),
        remote_url: n["remoteUrl"]
            .as_str()
            .filter(|u| u.starts_with("https://") || u.starts_with("http://"))
            .unwrap_or_default()
            .to_string(),
        start_date: long(&n["startDate"]),
        finish_date: long(&n["finishDate"]),
        private: n["private"].as_bool().unwrap_or(false),
    })
}

fn records(nodes: &Value) -> Vec<TrackRecord> {
    nodes.as_array().into_iter().flatten().filter_map(record).collect()
}

impl Suwayomi {
    pub async fn trackers(&self) -> Res<Vec<Tracker>> {
        let data = self.gql(&format!("{{trackers{{nodes{{{TRACKER}}}}}}}"), json!({})).await?;
        Ok(data["trackers"]["nodes"].as_array().into_iter().flatten().filter_map(tracker).collect())
    }

    /// A tracker's logo, through Suwayomi.
    pub async fn tracker_icon(&self, tracker: i64) -> Res<(String, axum::body::Bytes)> {
        self.bytes(&format!("/api/v1/track/{tracker}/thumbnail")).await
    }

    /// Signs in with the address the tracker sent the browser back to. It holds a token, so its
    /// errors are never kept or repeated.
    pub async fn login_tracker_oauth(&self, tracker: i64, callback: &str) -> Res<bool> {
        let data = self
            .gql_noted(
                "mutation($t:Int!,$u:String!){loginTrackerOAuth(input:{trackerId:$t,callbackUrl:$u}){isLoggedIn}}",
                json!({ "t": tracker, "u": callback }),
            )
            .await
            .map_err(|_| tr!("tracking-sign-in-refused"))?;
        Ok(data["loginTrackerOAuth"]["isLoggedIn"].as_bool().unwrap_or(false))
    }

    /// Signs in with a name and password, which only Suwayomi keeps.
    pub async fn login_tracker_credentials(&self, tracker: i64, username: &str, password: &str) -> Res<bool> {
        let data = self
            .gql_noted(
                "mutation($t:Int!,$n:String!,$p:String!){loginTrackerCredentials(input:{trackerId:$t,username:$n,password:$p}){isLoggedIn}}",
                json!({ "t": tracker, "n": username, "p": password }),
            )
            .await
            .map_err(|_| tr!("tracking-password-refused"))?;
        Ok(data["loginTrackerCredentials"]["isLoggedIn"].as_bool().unwrap_or(false))
    }

    pub async fn logout_tracker(&self, tracker: i64) -> Res<()> {
        self.gql("mutation($t:Int!){logoutTracker(input:{trackerId:$t}){isLoggedIn}}", json!({ "t": tracker })).await.map(drop)
    }

    /// A title's links to trackers.
    pub async fn track_records(&self, manga: i64) -> Res<Vec<TrackRecord>> {
        let data =
            self.gql(&format!("query($id:Int!){{manga(id:$id){{trackRecords{{nodes{{{RECORD}}}}}}}}}"), json!({ "id": manga })).await?;
        Ok(records(&data["manga"]["trackRecords"]["nodes"]))
    }

    pub async fn search_tracker(&self, tracker: i64, query: &str) -> Res<Vec<TrackSearch>> {
        let data = self
            .gql(
                "query($t:Int!,$q:String!){searchTracker(input:{trackerId:$t,query:$q}){trackSearches{remoteId title totalChapters trackingUrl summary publishingStatus publishingType startDate}}}",
                json!({ "t": tracker, "q": query }),
            )
            .await?;
        Ok(data["searchTracker"]["trackSearches"]
            .as_array()
            .into_iter()
            .flatten()
            .filter_map(|n| {
                Some(TrackSearch {
                    remote_id: n["remoteId"].as_str().map(str::to_string).or_else(|| n["remoteId"].as_i64().map(|id| id.to_string()))?,
                    title: n["title"].as_str()?.to_string(),
                    total_chapters: n["totalChapters"].as_i64().unwrap_or(0),
                    tracking_url: n["trackingUrl"]
                        .as_str()
                        .filter(|u| u.starts_with("https://") || u.starts_with("http://"))
                        .unwrap_or_default()
                        .to_string(),
                    summary: text(&n["summary"]),
                    publishing_status: text(&n["publishingStatus"]),
                    publishing_type: text(&n["publishingType"]),
                    start_date: text(&n["startDate"]),
                })
            })
            .collect())
    }

    /// Links a title to what a tracker found. Suwayomi sends the chapters read so far with it.
    pub async fn bind_track(&self, manga: i64, tracker: i64, remote: &str, private: bool) -> Res<()> {
        self.gql(
            "mutation($m:Int!,$t:Int!,$r:LongString!,$p:Boolean){bindTrack(input:{mangaId:$m,trackerId:$t,remoteId:$r,private:$p}){trackRecord{id}}}",
            json!({ "m": manga, "t": tracker, "r": remote, "p": private }),
        )
        .await
        .map(drop)
    }

    /// Gives another title the same link, as when moving a title to another source.
    pub async fn bind_track_record(&self, manga: i64, record: i64) -> Res<()> {
        self.gql(
            "mutation($m:Int!,$r:Int!){bindTrackRecord(input:{mangaId:$m,trackRecordId:$r}){trackRecord{id}}}",
            json!({ "m": manga, "r": record }),
        )
        .await
        .map(drop)
    }

    pub async fn unbind_track(&self, record: i64, remove_there: bool) -> Res<()> {
        self.gql(
            "mutation($r:Int!,$d:Boolean){unbindTrack(input:{recordId:$r,deleteRemoteTrack:$d}){trackRecord{id}}}",
            json!({ "r": record, "d": remove_there }),
        )
        .await
        .map(drop)
    }

    pub async fn update_track(&self, record: i64, change: &TrackChange) -> Res<()> {
        let mut input = serde_json::to_value(change).map_err(|e| e.to_string())?;
        input["recordId"] = json!(record);
        self.gql("mutation($i:UpdateTrackInput!){updateTrack(input:$i){trackRecord{id}}}", json!({ "i": input })).await.map(drop)
    }

    /// Reads a link again from the tracker.
    pub async fn fetch_track(&self, record: i64) -> Res<()> {
        self.gql("mutation($r:Int!){fetchTrack(input:{recordId:$r}){trackRecord{id}}}", json!({ "r": record })).await.map(drop)
    }

    /// Asks Suwayomi to send a title's last read chapter to its trackers. Suwayomi reads the
    /// tracker first and only ever moves it forward. Gives the links as they are after.
    pub async fn track_progress(&self, manga: i64) -> Res<Vec<TrackRecord>> {
        let data = self
            .gql(&format!("mutation($m:Int!){{trackProgress(input:{{mangaId:$m}}){{trackRecords{{{RECORD}}}}}}}"), json!({ "m": manga }))
            .await?;
        Ok(records(&data["trackProgress"]["trackRecords"]))
    }

    /// The titles of these chapters, each once.
    pub async fn titles_of(&self, chapters: &[i64]) -> Res<Vec<i64>> {
        let data = self.gql("query($ids:[Int!]!){chapters(filter:{id:{in:$ids}}){nodes{mangaId}}}", json!({ "ids": chapters })).await?;
        let mut titles: Vec<i64> =
            data["chapters"]["nodes"].as_array().into_iter().flatten().filter_map(|n| n["mangaId"].as_i64()).collect();
        titles.sort_unstable();
        titles.dedup();
        Ok(titles)
    }

    /// The numbers of a title's read chapters.
    pub async fn read_numbers(&self, manga: i64) -> Res<Vec<f64>> {
        let data = self
            .gql(
                "query($m:Int!){chapters(filter:{mangaId:{equalTo:$m},isRead:{equalTo:true}}){nodes{chapterNumber}}}",
                json!({ "m": manga }),
            )
            .await?;
        Ok(data["chapters"]["nodes"].as_array().into_iter().flatten().filter_map(|n| n["chapterNumber"].as_f64()).collect())
    }
}
