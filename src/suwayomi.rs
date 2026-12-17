//! Every call to the Suwayomi API lives here, so an API change is fixed in one file.
use crate::browse::{Listed, Request};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use std::time::Duration;

pub type Res<T> = Result<T, String>;

#[derive(Clone)]
pub struct Suwayomi {
    http: reqwest::Client,
    base: String,
}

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
}

#[derive(Deserialize, Clone)]
#[serde(rename_all = "camelCase")]
pub struct Card {
    pub id: i64,
    pub title: String,
    pub unread_count: i64,
    pub download_count: i64,
    pub thumbnail_url: Option<String>,
    pub last_read_chapter: Option<LastRead>,
    pub in_library_at: String,
    pub categories: Nodes<Id>,
    pub status: String,
    pub source: Option<Source>,
    /// Tags the source gives the title.
    #[serde(default)]
    pub genre: Vec<String>,
}

impl Card {
    pub fn source_name(&self) -> &str {
        self.source.as_ref().map_or("", |source| &source.display_name)
    }

    /// Suwayomi lists titles without a category under the default one.
    pub fn is_in(&self, category: i64) -> bool {
        let own = &self.categories.nodes;
        own.iter().any(|c| c.id == category) || (category == DEFAULT_CATEGORY && own.is_empty())
    }
}

pub const DEFAULT_CATEGORY: i64 = 0;

#[derive(Deserialize, Clone)]
pub struct Id {
    pub id: i64,
}

#[derive(Deserialize, Clone)]
pub struct Category {
    pub id: i64,
    pub name: String,
    #[serde(default)]
    pub meta: Vec<Meta>,
}

/// Where Mangarove keeps the icon of a category, next to the settings of Suwayomi's own web page.
pub const ICON_META: &str = "mangarove_icon";
/// The key from before the rename to Mangarove; still read.
const LEGACY_ICON_META: &str = "yomu_icon";

impl Category {
    pub fn icon(&self) -> Option<&str> {
        let value = |key: &str| self.meta.iter().find(|m| m.key == key).map(|m| m.value.as_str());
        value(ICON_META).or_else(|| value(LEGACY_ICON_META))
    }
}

/// A downloaded chapter, for clearing space.
#[derive(Deserialize, Clone)]
#[serde(rename_all = "camelCase")]
pub struct Stored {
    pub id: i64,
    pub is_read: bool,
    pub is_bookmarked: bool,
    pub manga: Titled,
}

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
}

#[derive(Serialize, Deserialize, Clone)]
#[serde(rename_all = "camelCase")]
pub struct UpdateManga {
    pub id: i64,
    pub title: String,
    pub in_library_at: String,
}

#[derive(Deserialize, Clone)]
pub struct Meta {
    pub key: String,
    pub value: String,
}

#[derive(Deserialize, Clone)]
#[serde(rename_all = "camelCase")]
pub struct SourceInfo {
    pub id: String,
    pub display_name: String,
    pub lang: String,
    pub supports_latest: bool,
    pub meta: Vec<Meta>,
}

impl SourceInfo {
    /// Suwayomi's own web page keeps this choice; following it keeps both in step.
    pub fn is_enabled(&self) -> bool {
        !self.meta.iter().any(|m| m.key == "webUI_isEnabled" && m.value == "false")
    }
}

/// A title in the results of a source.
#[derive(Deserialize, Clone)]
pub struct Found {
    pub id: i64,
    pub title: String,
}

#[derive(Deserialize, Clone)]
#[serde(rename_all = "camelCase")]
pub struct Listing {
    pub has_next_page: bool,
    pub mangas: Vec<Found>,
}

#[derive(Deserialize, Clone)]
pub struct Filter {
    #[serde(default)]
    pub name: String,
    #[serde(flatten)]
    pub kind: FilterKind,
}

#[derive(Deserialize, Clone)]
#[serde(tag = "__typename")]
pub enum FilterKind {
    #[serde(rename = "CheckBoxFilter")]
    CheckBox { #[serde(rename = "on")] default: bool },
    #[serde(rename = "TriStateFilter")]
    TriState { #[serde(rename = "state")] default: String },
    #[serde(rename = "SelectFilter")]
    Select { values: Vec<String>, #[serde(rename = "index")] default: usize },
    #[serde(rename = "TextFilter")]
    Text { #[serde(rename = "text")] default: String },
    #[serde(rename = "SortFilter")]
    Sort { values: Vec<String>, #[serde(rename = "sort")] default: Option<SortChoice> },
    #[serde(rename = "GroupFilter")]
    Group { filters: Vec<Filter> },
    /// Headings and separators.
    #[serde(other)]
    Other,
}

#[derive(Deserialize, Clone)]
pub struct SortChoice {
    pub index: usize,
    pub ascending: bool,
}

/// State of the check for new chapters.
pub struct Check {
    pub is_running: bool,
    pub finished: i64,
    pub total: i64,
    pub last: Option<i64>,
    pub failed: Vec<Titled>,
}

#[derive(Deserialize, Clone)]
#[serde(rename_all = "camelCase")]
pub struct LastRead {
    pub last_read_at: String,
}

#[derive(Deserialize, Clone)]
#[serde(rename_all = "camelCase")]
pub struct Manga {
    pub id: i64,
    pub title: String,
    pub author: Option<String>,
    pub description: Option<String>,
    pub genre: Vec<String>,
    pub status: String,
    pub source: Option<Source>,
    /// The page of the title on the source's own site.
    pub real_url: Option<String>,
    pub in_library: bool,
    pub initialized: bool,
    pub categories: Nodes<Id>,
    pub chapters: Nodes<Chapter>,
    #[serde(default)]
    pub meta: Vec<Meta>,
}

#[derive(Deserialize, Clone)]
#[serde(rename_all = "camelCase")]
pub struct Source {
    /// Empty in lists that do not ask for it.
    #[serde(default)]
    pub id: String,
    pub display_name: String,
    /// The extension the source comes from, to know when it has an update.
    #[serde(default)]
    pub extension: Option<Pkg>,
}

#[derive(Deserialize, Clone)]
#[serde(rename_all = "camelCase")]
pub struct Pkg {
    pub pkg_name: String,
}

#[derive(Deserialize, Clone)]
pub struct Nodes<T> {
    pub nodes: Vec<T>,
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

const READ_CHAPTERS: usize = 150;
const UPDATE_BATCH: usize = 300;
const MAX_UPDATE_BATCHES: usize = 5;
const ENOUGH_UPDATES: usize = 60;

const CHAPTER: &str =
    "id name chapterNumber sourceOrder isRead isDownloaded isBookmarked lastPageRead scanlator uploadDate";

impl Suwayomi {
    pub fn new(base: String) -> Self {
        let http = reqwest::Client::builder()
            .timeout(Duration::from_secs(90))
            .pool_idle_timeout(Duration::from_secs(60))
            .build()
            .expect("http client");
        Self { http, base }
    }

    async fn gql(&self, query: &str, variables: Value) -> Res<Value> {
        let body = json!({ "query": query, "variables": variables });
        let reply: Value = self
            .http
            .post(format!("{}/api/graphql", self.base))
            .json(&body)
            .send()
            .await
            .map_err(|e| format!("{}{e}", crate::failure::UNREACHABLE))?
            .json()
            .await
            .map_err(|e| format!("{}{e}", crate::failure::UNREACHABLE))?;
        if let Some(error) = reply["errors"][0]["message"].as_str() {
            return Err(error.to_string());
        }
        Ok(reply["data"].clone())
    }

    pub async fn library(&self) -> Res<Vec<Card>> {
        let data = self
            .gql(
                "{mangas(condition:{inLibrary:true}){nodes{id title unreadCount downloadCount \
                 thumbnailUrl inLibraryAt status genre source{displayName extension{pkgName}} categories{nodes{id}} lastReadChapter{lastReadAt}}}}",
                json!({}),
            )
            .await?;
        parse(&data["mangas"]["nodes"])
    }

    pub async fn manga(&self, id: i64) -> Res<Manga> {
        let query = format!(
            "query($id:Int!){{manga(id:$id){{id title author description genre status realUrl inLibrary initialized meta{{key value}} \
             source{{id displayName extension{{pkgName}}}} categories{{nodes{{id}}}} chapters{{nodes{{{CHAPTER}}}}}}}}}"
        );
        let data = self.gql(&query, json!({ "id": id })).await?;
        let mut manga: Manga = parse(&data["manga"])?;
        manga.chapters.nodes.sort_by_key(|c| c.source_order);
        Ok(manga)
    }

    /// The installed sources, and the languages chosen in Suwayomi's own web page (empty: all).
    pub async fn sources(&self) -> Res<(Vec<SourceInfo>, Vec<String>)> {
        let data = self
            .gql(
                "{sources{nodes{id displayName lang supportsLatest meta{key value}}} \
                 metas(filter:{key:{equalTo:\"webUI_browseLanguages\"}}){nodes{value}}}",
                json!({}),
            )
            .await?;
        let languages = data["metas"]["nodes"][0]["value"].as_str().and_then(|text| serde_json::from_str(text).ok());
        Ok((parse(&data["sources"]["nodes"])?, languages.unwrap_or_default()))
    }

    pub async fn browse(&self, request: &Request) -> Res<Listing> {
        let mut input = json!({ "source": request.source, "page": request.page });
        input["type"] = match request.listed {
            _ if !request.search.is_empty() || !request.filters.is_empty() => {
                input["filters"] = json!(crate::filters::changes(&request.filters));
                input["query"] = json!(request.search);
                json!("SEARCH")
            }
            Listed::Popular => json!("POPULAR"),
            Listed::Latest => json!("LATEST"),
        };
        let data = self
            .gql(
                "mutation($i:FetchSourceMangaInput!){fetchSourceManga(input:$i){hasNextPage mangas{id title}}}",
                json!({ "i": input }),
            )
            .await?;
        parse(&data["fetchSourceManga"])
    }

    pub async fn filters(&self, source: &str) -> Res<Vec<Filter>> {
        const LEAF: &str = "__typename ... on CheckBoxFilter{name on:default} ... on TriStateFilter{name state:default} \
                            ... on SelectFilter{name values index:default} ... on TextFilter{name text:default} \
                            ... on SortFilter{name values sort:default{index ascending}} ... on HeaderFilter{name}";
        let query = format!("query($id:LongString!){{source(id:$id){{filters{{{LEAF} ... on GroupFilter{{name filters{{{LEAF}}}}}}}}}}}");
        let data = self.gql(&query, json!({ "id": source })).await?;
        parse(&data["source"]["filters"])
    }

    pub async fn source_icon(&self, source: &str) -> Res<(String, axum::body::Bytes)> {
        let data = self.gql("query($id:LongString!){source(id:$id){iconUrl}}", json!({ "id": source })).await?;
        let path = data["source"]["iconUrl"].as_str().filter(|path| path.starts_with("/api/")).ok_or("No icon")?;
        self.bytes(path).await
    }

    /// Asks the source for the details and chapters of a title.
    pub async fn refresh(&self, manga: i64) -> Res<()> {
        self.gql(
            "mutation($id:Int!){fetchMangaAndChapters(input:{id:$id,fetchManga:true,fetchChapters:true}){manga{id}}}",
            json!({ "id": manga }),
        )
        .await
        .map(drop)
    }

    pub async fn set_in_library(&self, manga: i64, is_in: bool) -> Res<()> {
        self.gql(
            "mutation($id:Int!,$in:Boolean!){updateManga(input:{id:$id,patch:{inLibrary:$in}}){manga{id}}}",
            json!({ "id": manga, "in": is_in }),
        )
        .await
        .map(drop)
    }

    pub async fn version(&self) -> Res<String> {
        let data = self.gql("{aboutServer{version}}", json!({})).await?;
        parse(&data["aboutServer"]["version"])
    }

    pub async fn categories(&self) -> Res<Vec<Category>> {
        let data = self.gql("{categories(order:[{by:ORDER}]){nodes{id name meta{key value}}}}", json!({})).await?;
        parse(&data["categories"]["nodes"])
    }

    pub async fn create_category(&self, name: &str) -> Res<()> {
        self.gql(
            "mutation($n:String!){createCategory(input:{name:$n}){category{id}}}",
            json!({ "n": name }),
        )
        .await
        .map(drop)
    }

    pub async fn rename_category(&self, id: i64, name: &str) -> Res<()> {
        self.gql(
            "mutation($id:Int!,$n:String!){updateCategory(input:{id:$id,patch:{name:$n}}){category{id}}}",
            json!({ "id": id, "n": name }),
        )
        .await
        .map(drop)
    }

    pub async fn move_category(&self, id: i64, position: i64) -> Res<()> {
        self.gql(
            "mutation($id:Int!,$p:Int!){updateCategoryOrder(input:{id:$id,position:$p}){categories{id}}}",
            json!({ "id": id, "p": position }),
        )
        .await
        .map(drop)
    }

    pub async fn delete_category(&self, id: i64) -> Res<()> {
        self.gql(
            "mutation($id:Int!){deleteCategory(input:{categoryId:$id}){category{id}}}",
            json!({ "id": id }),
        )
        .await
        .map(drop)
    }

    pub async fn set_manga_meta(&self, id: i64, key: &str, value: &str) -> Res<()> {
        self.gql(
            "mutation($id:Int!,$k:String!,$v:String!){setMangaMeta(input:{meta:{mangaId:$id,key:$k,value:$v}}){meta{key}}}",
            json!({ "id": id, "k": key, "v": value }),
        )
        .await
        .map(drop)
    }

    pub async fn set_category_icon(&self, id: i64, icon: &str) -> Res<()> {
        self.gql(
            "mutation($id:Int!,$k:String!){deleteCategoryMeta(input:{categoryId:$id,key:$k}){category{id}}}",
            json!({ "id": id, "k": LEGACY_ICON_META }),
        )
        .await?;
        let result = if icon.is_empty() {
            self.gql(
                "mutation($id:Int!,$k:String!){deleteCategoryMeta(input:{categoryId:$id,key:$k}){category{id}}}",
                json!({ "id": id, "k": ICON_META }),
            )
            .await
        } else {
            self.gql(
                "mutation($id:Int!,$k:String!,$v:String!){setCategoryMeta(input:{meta:{categoryId:$id,key:$k,value:$v}}){meta{key}}}",
                json!({ "id": id, "k": ICON_META, "v": icon }),
            )
            .await
        };
        result.map(drop)
    }

    pub async fn assign_category(&self, manga: i64, category: i64, on: bool) -> Res<()> {
        let patch = if on { json!({ "addToCategories": [category] }) } else { json!({ "removeFromCategories": [category] }) };
        self.gql(
            "mutation($id:Int!,$p:UpdateMangaCategoriesPatchInput!){updateMangaCategories(input:{id:$id,patch:$p}){manga{id}}}",
            json!({ "id": manga, "p": patch }),
        )
        .await
        .map(drop)
    }

    /// New chapters, newest first, without the ones that came along when a title was added.
    /// The second value is where the older ones start, if there are any.
    pub async fn updates(&self, mut offset: usize) -> Res<(Vec<Update>, Option<usize>)> {
        let mut updates = Vec::new();
        // One added title can bring hundreds of chapters, so a single batch may hold few updates.
        for _ in 0..MAX_UPDATE_BATCHES {
            let batch = self.update_batch(offset).await?;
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
                 {nodes{id name fetchedAt isRead manga{id title inLibraryAt}}}}",
                json!({ "o": offset, "n": UPDATE_BATCH }),
            )
            .await?;
        parse(&data["chapters"]["nodes"])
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

    pub async fn manga_id_of(&self, chapter: i64) -> Res<i64> {
        let data = self
            .gql("query($id:Int!){chapter(id:$id){mangaId}}", json!({ "id": chapter }))
            .await
            // Suwayomi's way of saying it has no such chapter.
            .map_err(|e| if e.contains("null value") { "No such chapter".to_string() } else { e })?;
        data["chapter"]["mangaId"].as_i64().ok_or_else(|| "No such chapter".into())
    }

    pub async fn thumbnail_url(&self, manga: i64) -> Res<String> {
        let data = self
            .gql("query($id:Int!){manga(id:$id){thumbnailUrl}}", json!({ "id": manga }))
            .await?;
        data["manga"]["thumbnailUrl"].as_str().map(String::from).ok_or_else(|| "No cover".into())
    }

    /// Asks the source for the page list and returns the number of pages.
    pub async fn page_count(&self, chapter: i64) -> Res<usize> {
        let data = self
            .gql(
                "mutation($id:Int!){fetchChapterPages(input:{chapterId:$id}){pages}}",
                json!({ "id": chapter }),
            )
            .await?;
        data["fetchChapterPages"]["pages"]
            .as_array()
            .map(Vec::len)
            .filter(|n| *n > 0)
            .ok_or_else(|| "The source returned no pages".into())
    }

    pub async fn bytes(&self, path: &str) -> Res<(String, axum::body::Bytes)> {
        let reply = self
            .http
            .get(format!("{}{path}", self.base))
            .send()
            .await
            .and_then(|r| r.error_for_status())
            .map_err(|e| e.to_string())?;
        let mime = reply
            .headers()
            .get("content-type")
            .and_then(|v| v.to_str().ok())
            .unwrap_or("image/jpeg")
            .replace("image/jpg", "image/jpeg");
        Ok((mime, reply.bytes().await.map_err(|e| e.to_string())?))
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

    pub async fn bookmarks(&self) -> Res<Vec<Update>> {
        Ok(self.read_chapters("condition:{isBookmarked:true}", 0).await?.0)
    }

    async fn read_chapters(&self, which: &str, offset: usize) -> Res<(Vec<Update>, Option<usize>)> {
        let query = format!(
            "query($o:Int!,$n:Int!){{chapters({which},order:[{{by:LAST_READ_AT,byType:DESC}}],offset:$o,first:$n)\
             {{nodes{{id name fetchedAt:lastReadAt isRead lastPageRead manga{{id title inLibraryAt}}}}}}}}"
        );
        let data = self.gql(&query, json!({ "o": offset, "n": READ_CHAPTERS })).await?;
        let chapters: Vec<Update> = parse(&data["chapters"]["nodes"])?;
        let older = (chapters.len() == READ_CHAPTERS).then_some(offset + READ_CHAPTERS);
        Ok((chapters, older))
    }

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

    /// Installed extensions, with whether each has an update or no longer gets any.
    pub async fn extensions(&self) -> Res<Vec<crate::extensions::Extension>> {
        let data = self
            .gql("{extensions(condition:{isInstalled:true}){nodes{pkgName name versionName hasUpdate isObsolete}}}", json!({}))
            .await?;
        parse(&data["extensions"]["nodes"])
    }

    /// Asks the extension stores for new versions.
    pub async fn fetch_extensions(&self) -> Res<()> {
        self.gql("mutation{fetchExtensions(input:{}){extensions{pkgName}}}", json!({})).await.map(drop)
    }

    pub async fn update_extensions(&self, ids: &[String]) -> Res<()> {
        self.gql(
            "mutation($ids:[String!]!){updateExtensions(input:{ids:$ids,patch:{update:true}}){extensions{pkgName}}}",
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

impl Update {
    fn is_new(&self) -> bool {
        let number = |text: &str| text.parse::<i64>().unwrap_or(0);
        number(&self.fetched_at) > number(&self.manga.in_library_at) + ADDING_SECONDS
    }
}

/// The first chapter list arrives shortly after a title is added.
const ADDING_SECONDS: i64 = 300;

fn parse<T: serde::de::DeserializeOwned>(value: &Value) -> Res<T> {
    if value.is_null() {
        return Err("Not found".into());
    }
    T::deserialize(value).map_err(|e| e.to_string())
}

/// The chapter after `index`, skipping other scanlators' copies of the same number.
pub fn next_index(chapters: &[Chapter], index: usize) -> Option<usize> {
    let current = chapters.get(index)?;
    (index + 1..chapters.len()).find(|i| is_other_number(current, &chapters[*i]))
}

pub fn previous_index(chapters: &[Chapter], index: usize) -> Option<usize> {
    let current = chapters.get(index)?;
    (0..index).rev().find(|i| is_other_number(current, &chapters[*i]))
}

fn is_other_number(a: &Chapter, b: &Chapter) -> bool {
    // Suwayomi reports unrecognised numbers as negative; those are never duplicates.
    a.chapter_number < 0.0 || a.chapter_number != b.chapter_number
}

#[cfg(test)]
mod tests {
    use super::*;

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
