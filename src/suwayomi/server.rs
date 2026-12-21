//! The server itself: its version, and checking the library for new chapters.
use super::*;

/// State of the check for new chapters.
pub struct Check {
    pub is_running: bool,
    pub finished: i64,
    pub total: i64,
    pub last: Option<i64>,
    pub failed: Vec<Titled>,
    /// Left out of the last check by the rules below or a category.
    pub skipped: Vec<Titled>,
    /// Being checked right now, with the name of its source.
    pub running: Vec<(Titled, String)>,
}

/// Suwayomi's own rules for checking for new chapters, and for downloading them.
#[derive(Deserialize, Serialize, Clone, Debug, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct CheckSettings {
    /// Hours between checks; 0 is never.
    pub global_update_interval: f64,
    pub exclude_completed: bool,
    pub exclude_not_started: bool,
    pub exclude_entry_with_unread_chapters: bool,
    pub auto_download_new_chapters: bool,
}

const CHECK_SETTINGS: &str =
    "globalUpdateInterval excludeCompleted excludeNotStarted excludeEntryWithUnreadChapters autoDownloadNewChapters";

impl Suwayomi {
    pub async fn version(&self) -> Res<String> {
        let data = self.gql("{aboutServer{version}}", json!({})).await?;
        parse(&data["aboutServer"]["version"])
    }

    pub async fn check(&self) -> Res<Check> {
        let data = self
            .gql(
                "{lastUpdateTimestamp{timestamp} libraryUpdateStatus{jobsInfo{isRunning totalJobs finishedJobs} \
                 mangaUpdates{status manga{id title source{displayName}}}}}",
                json!({}),
            )
            .await?;
        let (status, jobs) = (&data["libraryUpdateStatus"], &data["libraryUpdateStatus"]["jobsInfo"]);
        let failed = status["mangaUpdates"].as_array().into_iter().flatten();
        Ok(Check {
            is_running: jobs["isRunning"].as_bool().unwrap_or(false),
            finished: jobs["finishedJobs"].as_i64().unwrap_or(0),
            total: jobs["totalJobs"].as_i64().unwrap_or(0),
            last: data["lastUpdateTimestamp"]["timestamp"].as_str().and_then(|t| t.parse().ok()),
            failed: failed.clone().filter(|u| u["status"] == "FAILED").filter_map(|u| parse(&u["manga"]).ok()).collect(),
            skipped: failed.clone().filter(|u| u["status"] == "SKIPPED").filter_map(|u| parse(&u["manga"]).ok()).collect(),
            running: failed
                .filter(|u| u["status"] == "RUNNING")
                .filter_map(|u| {
                    let source = u["manga"]["source"]["displayName"].as_str().unwrap_or("").to_string();
                    parse(&u["manga"]).ok().map(|title| (title, source))
                })
                .collect(),
        })
    }

    pub async fn start_check(&self) -> Res<()> {
        self.gql("mutation{updateLibrary(input:{}){updateStatus{jobsInfo{isRunning}}}}", json!({})).await.map(drop)
    }

    /// Checks only the titles of these categories.
    pub async fn start_check_of(&self, categories: &[i64]) -> Res<()> {
        self.gql("mutation($c:[Int!]){updateLibrary(input:{categories:$c}){updateStatus{jobsInfo{isRunning}}}}", json!({ "c": categories }))
            .await
            .map(drop)
    }

    pub async fn check_settings(&self) -> Res<CheckSettings> {
        let data = self.gql(&format!("{{settings{{{CHECK_SETTINGS}}}}}"), json!({})).await?;
        parse(&data["settings"])
    }

    pub async fn set_check_settings(&self, settings: &CheckSettings) -> Res<()> {
        self.gql(
            &format!("mutation($s:PartialSettingsTypeInput!){{setSettings(input:{{settings:$s}}){{settings{{{CHECK_SETTINGS}}}}}}}"),
            json!({ "s": settings }),
        )
        .await
        .map(drop)
    }

    pub async fn stop_check(&self) -> Res<()> {
        self.gql("mutation{updateStop(input:{}){clientMutationId}}", json!({})).await.map(drop)
    }
}
