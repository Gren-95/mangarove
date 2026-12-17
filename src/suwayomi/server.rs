//! The server itself: its version, and checking the library for new chapters.
use super::*;

/// State of the check for new chapters.
pub struct Check {
    pub is_running: bool,
    pub finished: i64,
    pub total: i64,
    pub last: Option<i64>,
    pub failed: Vec<Titled>,
}

impl Suwayomi {
    pub async fn version(&self) -> Res<String> {
        let data = self.gql("{aboutServer{version}}", json!({})).await?;
        parse(&data["aboutServer"]["version"])
    }

    pub async fn check(&self) -> Res<Check> {
        let data = self
            .gql(
                "{lastUpdateTimestamp{timestamp} libraryUpdateStatus{jobsInfo{isRunning totalJobs finishedJobs} \
                 mangaUpdates{status manga{id title}}}}",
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
            failed: failed.filter(|u| u["status"] == "FAILED").filter_map(|u| parse(&u["manga"]).ok()).collect(),
        })
    }

    pub async fn start_check(&self) -> Res<()> {
        self.gql("mutation{updateLibrary(input:{}){updateStatus{jobsInfo{isRunning}}}}", json!({})).await.map(drop)
    }

    pub async fn stop_check(&self) -> Res<()> {
        self.gql("mutation{updateStop(input:{}){clientMutationId}}", json!({})).await.map(drop)
    }
}
