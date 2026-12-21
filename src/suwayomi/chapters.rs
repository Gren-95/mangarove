//! Chapters: reading, bookmarks, the feeds of new and read chapters, and pages.
use super::*;

#[derive(Deserialize, Clone, Debug)]
#[serde(rename_all = "camelCase")]
pub struct Chapter {
    pub id: i64,
    pub name: String,
    pub chapter_number: f64,
    pub source_order: i64,
    pub is_read: bool,
    pub is_downloaded: bool,
    pub is_bookmarked: bool,
    pub last_page_read: i64,
    pub scanlator: Option<String>,
    /// When the source published it, in ms; "0" when unknown.
    #[serde(default)]
    pub upload_date: String,
    /// Pages, -1 until Suwayomi has opened the chapter once.
    #[serde(default = "unknown_pages")]
    pub page_count: i64,
}

fn unknown_pages() -> i64 {
    -1
}

pub const CHAPTER: &str = "id name chapterNumber sourceOrder isRead isDownloaded isBookmarked lastPageRead scanlator uploadDate pageCount";

#[derive(Serialize, Deserialize, Clone)]
#[serde(rename_all = "camelCase")]
pub struct Update {
    pub id: i64,
    pub name: String,
    pub fetched_at: String,
    pub is_read: bool,
    #[serde(default)]
    pub last_page_read: i64,
    pub manga: UpdateManga,
    #[serde(default = "unknown_number")]
    pub chapter_number: f64,
    /// The group that made it.
    #[serde(default)]
    pub scanlator: Option<String>,
}

fn unknown_number() -> f64 {
    -1.0
}

#[derive(Serialize, Deserialize, Clone)]
#[serde(rename_all = "camelCase")]
pub struct UpdateManga {
    pub id: i64,
    pub title: String,
    pub in_library_at: String,
}

const READ_CHAPTERS: usize = 150;

const UPDATE_BATCH: usize = 300;

const MAX_UPDATE_BATCHES: usize = 5;

const ENOUGH_UPDATES: usize = 60;

impl Update {
    fn is_new(&self) -> bool {
        let number = |text: &str| text.parse::<i64>().unwrap_or(0);
        number(&self.fetched_at) > number(&self.manga.in_library_at) + ADDING_SECONDS
    }
}

/// The first chapter list arrives shortly after a title is added.
const ADDING_SECONDS: i64 = 300;

impl Suwayomi {
    /// New chapters, newest first, without the ones that came along when a title was added.
    /// The second value is where the older ones start, if there are any.
    pub async fn updates(&self, mut offset: usize) -> Res<(Vec<Update>, Option<usize>)> {
        let mut updates = Vec::new();
        // One added title can bring hundreds of chapters, so a single batch may hold few updates.
        // Each batch takes Suwayomi most of a second: the first is often enough, and when it is
        // not, the others are asked side by side rather than one after another.
        let first = self.update_batch(offset).await?;
        let mut batches = vec![first];
        if batches[0].len() == UPDATE_BATCH && batches[0].iter().filter(|u| u.is_new()).count() < ENOUGH_UPDATES {
            let at = |n: usize| offset + n * UPDATE_BATCH;
            let (b1, b2, b3, b4) =
                tokio::try_join!(self.update_batch(at(1)), self.update_batch(at(2)), self.update_batch(at(3)), self.update_batch(at(4)))?;
            batches.extend([b1, b2, b3, b4].into_iter().take(MAX_UPDATE_BATCHES - 1));
        }
        for batch in batches {
            let is_last = batch.len() < UPDATE_BATCH;
            offset += batch.len();
            updates.extend(batch.into_iter().filter(Update::is_new));
            if is_last {
                return Ok((updates, None));
            }
            if updates.len() >= ENOUGH_UPDATES {
                break;
            }
        }
        Ok((updates, Some(offset)))
    }

    async fn update_batch(&self, offset: usize) -> Res<Vec<Update>> {
        let data = self
            .gql(
                "query($o:Int!,$n:Int!){chapters(filter:{inLibrary:{equalTo:true}},\
                 order:[{by:FETCHED_AT,byType:DESC},{by:SOURCE_ORDER,byType:DESC}],offset:$o,first:$n)\
                 {nodes{id name chapterNumber scanlator fetchedAt isRead manga{id title inLibraryAt}}}}",
                json!({ "o": offset, "n": UPDATE_BATCH }),
            )
            .await?;
        parse(&data["chapters"]["nodes"])
    }

    /// The title and number of a chapter, also of one that left the title's chapter list.
    pub async fn chapter_place(&self, chapter: i64) -> Res<(i64, f64)> {
        let data = self.gql("query($id:Int!){chapter(id:$id){mangaId chapterNumber}}", json!({ "id": chapter })).await?;
        let place = &data["chapter"];
        Ok((place["mangaId"].as_i64().ok_or("No such chapter")?, place["chapterNumber"].as_f64().unwrap_or(-1.0)))
    }

    /// The page of a chapter on its source's site, else that of its title: only web addresses.
    pub async fn chapter_url(&self, chapter: i64) -> Res<Option<String>> {
        let data = self.gql("query($id:Int!){chapter(id:$id){realUrl manga{realUrl}}}", json!({ "id": chapter })).await?;
        let place = &data["chapter"];
        let found = [&place["realUrl"], &place["manga"]["realUrl"]]
            .into_iter()
            .filter_map(|url| url.as_str())
            .find(|url| url.starts_with("https://") || url.starts_with("http://"))
            .map(str::to_string);
        Ok(found)
    }

    pub async fn manga_id_of(&self, chapter: i64) -> Res<i64> {
        let data = self
            .gql("query($id:Int!){chapter(id:$id){mangaId}}", json!({ "id": chapter }))
            .await
            // Suwayomi's way of saying it has no such chapter.
            .map_err(|e| if e.contains("null value") { "No such chapter".to_string() } else { e })?;
        data["chapter"]["mangaId"].as_i64().ok_or_else(|| "No such chapter".into())
    }

    /// Asks the source for the page list and returns the number of pages.
    pub async fn page_count(&self, chapter: i64) -> Res<usize> {
        let data = self.gql("mutation($id:Int!){fetchChapterPages(input:{chapterId:$id}){pages}}", json!({ "id": chapter })).await?;
        data["fetchChapterPages"]["pages"].as_array().map(Vec::len).filter(|n| *n > 0).ok_or_else(|| "The source returned no pages".into())
    }

    pub async fn page(&self, manga: i64, order: i64, page: usize) -> Res<(String, axum::body::Bytes)> {
        self.bytes(&format!("/api/v1/manga/{manga}/chapter/{order}/page/{page}")).await
    }

    pub async fn save_progress(&self, chapter: i64, page: i64, read: bool) -> Res<()> {
        let mut patch = json!({ "lastPageRead": page });
        if read {
            patch["isRead"] = json!(true);
        }
        self.gql(
            "mutation($id:Int!,$p:UpdateChapterPatchInput!){updateChapter(input:{id:$id,patch:$p}){chapter{id}}}",
            json!({ "id": chapter, "p": patch }),
        )
        .await
        .map(drop)
    }

    pub async fn set_read(&self, ids: &[i64], read: bool) -> Res<()> {
        let patch = if read { json!({ "isRead": true }) } else { json!({ "isRead": false, "lastPageRead": 0 }) };
        self.gql(
            "mutation($ids:[Int!]!,$p:UpdateChapterPatchInput!){updateChapters(input:{ids:$ids,patch:$p}){chapters{id}}}",
            json!({ "ids": ids, "p": patch }),
        )
        .await
        .map(drop)
    }

    /// What makes up each chapter's file name in the downloads folder, for Komga and Kavita: its
    /// title, name and group, and whether it is read and downloaded. Gone chapters are left out.
    pub async fn chapter_files(&self, ids: &[i64]) -> Res<Vec<Value>> {
        let data = self
            .gql(
                "query($ids:[Int!]!){chapters(filter:{id:{in:$ids}}){nodes{id name scanlator isRead isDownloaded manga{title}}}}",
                json!({ "ids": ids }),
            )
            .await?;
        Ok(data["chapters"]["nodes"].as_array().cloned().unwrap_or_default())
    }

    pub async fn set_bookmarked(&self, ids: &[i64], is_on: bool) -> Res<()> {
        self.gql(
            "mutation($ids:[Int!]!,$on:Boolean!){updateChapters(input:{ids:$ids,patch:{isBookmarked:$on}}){chapters{id}}}",
            json!({ "ids": ids, "on": is_on }),
        )
        .await
        .map(drop)
    }

    /// Chapters by when they were last read. The time is in `fetched_at`, so days group the same way.
    pub async fn history(&self, offset: usize) -> Res<(Vec<Update>, Option<usize>)> {
        self.read_chapters("filter:{lastReadAt:{greaterThan:\"0\"}}", offset).await
    }

    /// When each read chapter was last read: title and seconds. For the statistics.
    pub async fn read_dates(&self) -> Res<Vec<(i64, i64)>> {
        let data = self.gql("{chapters(filter:{lastReadAt:{greaterThan:\"0\"}}){nodes{mangaId lastReadAt}}}", json!({})).await?;
        Ok(data["chapters"]["nodes"]
            .as_array()
            .into_iter()
            .flatten()
            .filter_map(|n| {
                Some((n["mangaId"].as_i64()?, n["lastReadAt"].as_str().and_then(|s| s.parse().ok()).or(n["lastReadAt"].as_i64())?))
            })
            .filter(|(_, at)| *at > 0)
            .collect())
    }

    pub async fn bookmarks(&self) -> Res<Vec<Update>> {
        Ok(self.read_chapters("condition:{isBookmarked:true}", 0).await?.0)
    }

    async fn read_chapters(&self, which: &str, offset: usize) -> Res<(Vec<Update>, Option<usize>)> {
        let query = format!(
            "query($o:Int!,$n:Int!){{chapters({which},order:[{{by:LAST_READ_AT,byType:DESC}}],offset:$o,first:$n)\
             {{nodes{{id name chapterNumber fetchedAt:lastReadAt isRead lastPageRead manga{{id title inLibraryAt}}}}}}}}"
        );
        let data = self.gql(&query, json!({ "o": offset, "n": READ_CHAPTERS })).await?;
        let chapters: Vec<Update> = parse(&data["chapters"]["nodes"])?;
        let older = (chapters.len() == READ_CHAPTERS).then_some(offset + READ_CHAPTERS);
        Ok((chapters, older))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn next_index(list: &[Chapter], index: usize) -> Option<usize> {
        crate::groups::Groups::default().next(list, index)
    }

    fn previous_index(list: &[Chapter], index: usize) -> Option<usize> {
        crate::groups::Groups::default().previous(list, index)
    }

    fn chapters(numbers: &[f64]) -> Vec<Chapter> {
        numbers
            .iter()
            .enumerate()
            .map(|(i, n)| Chapter {
                id: i as i64,
                name: String::new(),
                chapter_number: *n,
                source_order: i as i64,
                is_read: false,
                is_downloaded: false,
                is_bookmarked: false,
                last_page_read: 0,
                scanlator: None,
                upload_date: String::new(),
                page_count: -1,
            })
            .collect()
    }

    #[test]
    fn next_chapter_skips_copies_of_the_same_number() {
        let list = chapters(&[1.0, 1.0, 2.0]);
        assert_eq!(next_index(&list, 0), Some(2));
        assert_eq!(previous_index(&list, 2), Some(1));
    }

    #[test]
    fn chapters_that_came_with_a_new_title_are_not_updates() {
        let update = |fetched: &str| Update {
            id: 1,
            name: String::new(),
            fetched_at: fetched.into(),
            is_read: false,
            last_page_read: 0,
            manga: UpdateManga { id: 1, title: String::new(), in_library_at: "1000".into() },
            chapter_number: 1.0,
            scanlator: None,
        };
        assert!(!update("900").is_new());
        assert!(!update("1060").is_new());
        assert!(update("9000").is_new());
    }

    #[test]
    fn unnumbered_chapters_are_not_treated_as_copies() {
        assert_eq!(next_index(&chapters(&[-1.0, -1.0]), 0), Some(1));
    }

    #[test]
    fn there_is_nothing_past_either_end() {
        let list = chapters(&[1.0, 2.0]);
        assert_eq!(next_index(&list, 1), None);
        assert_eq!(previous_index(&list, 0), None);
        assert_eq!(next_index(&list, 9), None);
    }
}
