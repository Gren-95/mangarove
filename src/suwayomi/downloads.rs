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

    pub async fn downloads(&self) -> Res<Vec<Download>> {
        let data = self
            .gql("{downloadStatus{queue{progress state chapter{id name} manga{id title}}}}", json!({}))
            .await?;
        parse(&data["downloadStatus"]["queue"])
    }
}
