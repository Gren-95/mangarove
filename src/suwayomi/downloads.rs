//! Downloads to the server: the queue, and chapters downloaded.
use super::*;

/// A downloaded chapter, for clearing space.
#[derive(Deserialize, Clone)]
#[serde(rename_all = "camelCase")]
pub struct Stored {
    pub id: i64,
    pub is_read: bool,
    pub is_bookmarked: bool,
    pub manga: Titled,
}

#[derive(Deserialize, Clone)]
pub struct Download {
    /// How often it was tried; a failed one says so.
    #[serde(default)]
    pub tries: i64,
    pub progress: f64,
    pub state: String,
    pub chapter: Named,
    pub manga: Titled,
}

#[derive(Deserialize, Clone)]
pub struct Named {
    pub id: i64,
    pub name: String,
}

#[derive(Deserialize, Clone)]
pub struct Titled {
    pub id: i64,
    pub title: String,
}

impl Suwayomi {
    pub async fn download(&self, ids: &[i64]) -> Res<()> {
        self.gql(
            "mutation($ids:[Int!]!){enqueueChapterDownloads(input:{ids:$ids}){downloadStatus{state}}}",
            json!({ "ids": ids }),
        )
        .await
        .map(drop)
    }

    pub async fn cancel_download(&self, ids: &[i64]) -> Res<()> {
        self.gql(
            "mutation($ids:[Int!]!){dequeueChapterDownloads(input:{ids:$ids}){downloadStatus{state}}}",
            json!({ "ids": ids }),
        )
        .await
        .map(drop)
    }

    pub async fn delete_downloads(&self, ids: &[i64]) -> Res<()> {
        self.gql(
            "mutation($ids:[Int!]!){deleteDownloadedChapters(input:{ids:$ids}){chapters{id}}}",
            json!({ "ids": ids }),
        )
        .await
        .map(drop)
    }

    /// Every chapter downloaded to the server.
    pub async fn stored(&self) -> Res<Vec<Stored>> {
        let data = self
            .gql("{chapters(condition:{isDownloaded:true}){nodes{id isRead isBookmarked manga{id title}}}}", json!({}))
            .await?;
        parse(&data["chapters"]["nodes"])
    }

    /// How many chapters are downloaded to the server, for noticing that some came or went.
    pub async fn downloaded_count(&self) -> Res<i64> {
        let data = self.gql("{chapters(condition:{isDownloaded:true}){totalCount}}", json!({})).await?;
        data["chapters"]["totalCount"].as_i64().ok_or_else(|| "Suwayomi did not answer as expected".to_string())
    }

    /// Whether the downloader is working (STARTED) or paused (STOPPED).
    pub async fn downloader_running(&self) -> Res<bool> {
        let data = self.gql("{downloadStatus{state}}", json!({})).await?;
        Ok(data["downloadStatus"]["state"] == "STARTED")
    }

    /// startDownloader, stopDownloader or clearDownloader.
    pub async fn downloader(&self, what: &str) -> Res<()> {
        let mutation = match what {
            "start" => "mutation{startDownloader(input:{}){downloadStatus{state}}}",
            "stop" => "mutation{stopDownloader(input:{}){downloadStatus{state}}}",
            "clear" => "mutation{clearDownloader(input:{}){downloadStatus{state}}}",
            _ => return Err("Unknown downloader action".into()),
        };
        self.gql(mutation, json!({})).await.map(drop)
    }

    /// Moves a queued chapter to this place, counted from 0.
    pub async fn reorder_download(&self, chapter: i64, to: usize) -> Res<()> {
        self.gql(
            "mutation($id:Int!,$to:Int!){reorderChapterDownload(input:{chapterId:$id,to:$to}){downloadStatus{state}}}",
            json!({ "id": chapter, "to": to }),
        )
        .await
        .map(drop)
    }

    pub async fn downloads(&self) -> Res<Vec<Download>> {
        let data = self
            .gql("{downloadStatus{queue{progress state tries chapter{id name} manga{id title}}}}", json!({}))
            .await?;
        parse(&data["downloadStatus"]["queue"])
    }
}
