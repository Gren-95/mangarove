//! Titles, the library, categories and their metadata.
use super::*;

#[derive(Deserialize, Clone)]
#[serde(rename_all = "camelCase")]
pub struct Card {
    pub id: i64,
    pub title: String,
    pub unread_count: i64,
    pub download_count: i64,
    pub last_read_chapter: Option<LastRead>,
    pub in_library_at: String,
    pub categories: Nodes<Id>,
    pub status: String,
    pub source: Option<Source>,
    /// Tags the source gives the title.
    #[serde(default)]
    pub genre: Vec<String>,
    #[serde(default)]
    pub meta: Vec<Meta>,
}

/// Where a note of one's own on a title is kept, in Suwayomi, so every device shares it.
pub const NOTE_META: &str = "mangarove_note";

/// The longest note kept.
pub const NOTE_MOST: usize = 2000;

/// The note among the metadata of a title, if there is one.
pub fn note_in(meta: &[Meta]) -> Option<&str> {
    meta.iter().find(|m| m.key == NOTE_META).map(|m| m.value.as_str()).filter(|n| !n.trim().is_empty())
}

impl Card {
    pub fn note(&self) -> Option<&str> {
        note_in(&self.meta)
    }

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
#[serde(rename_all = "camelCase")]
pub struct Category {
    pub id: i64,
    pub name: String,
    /// INCLUDE, EXCLUDE or UNSET: whether Suwayomi checks its titles for new chapters.
    #[serde(default = "unset")]
    pub include_in_update: String,
    /// The same for downloading new chapters by itself.
    #[serde(default = "unset")]
    pub include_in_download: String,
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

#[derive(Deserialize, Clone)]
pub struct Meta {
    pub key: String,
    pub value: String,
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
#[serde(rename_all = "camelCase")]
pub struct LastRead {
    pub last_read_at: String,
}

fn unset() -> String {
    "UNSET".into()
}

/// A chapter of one of several titles, for changing them all at once.
#[derive(Deserialize, Clone)]
#[serde(rename_all = "camelCase")]
pub struct OfTitle {
    pub id: i64,
    pub manga_id: i64,
    pub source_order: i64,
    pub is_read: bool,
    pub is_downloaded: bool,
}

impl Suwayomi {
    /// Adds many titles to the library or removes them, in one call.
    pub async fn set_in_library_many(&self, ids: &[i64], is_in: bool) -> Res<()> {
        self.gql(
            "mutation($ids:[Int!]!,$in:Boolean!){updateMangas(input:{ids:$ids,patch:{inLibrary:$in}}){mangas{id}}}",
            json!({ "ids": ids, "in": is_in }),
        )
        .await
        .map(drop)
    }

    /// Puts many titles in a category or takes them out, in one call.
    pub async fn assign_category_many(&self, ids: &[i64], category: i64, on: bool) -> Res<()> {
        let patch = if on { json!({ "addToCategories": [category] }) } else { json!({ "removeFromCategories": [category] }) };
        self.gql(
            "mutation($ids:[Int!]!,$p:UpdateMangaCategoriesPatchInput!){updateMangasCategories(input:{ids:$ids,patch:$p}){mangas{id}}}",
            json!({ "ids": ids, "p": patch }),
        )
        .await
        .map(drop)
    }

    /// Every chapter of these titles.
    pub async fn chapters_of(&self, titles: &[i64]) -> Res<Vec<OfTitle>> {
        let data = self
            .gql(
                "query($ids:[Int!]!){chapters(filter:{mangaId:{in:$ids}}){nodes{id mangaId sourceOrder isRead isDownloaded}}}",
                json!({ "ids": titles }),
            )
            .await?;
        parse(&data["chapters"]["nodes"])
    }

    pub async fn library(&self) -> Res<Vec<Card>> {
        let data = self
            .gql(
                "{mangas(condition:{inLibrary:true}){nodes{id title unreadCount downloadCount \
                 inLibraryAt status genre meta{key value} source{id displayName extension{pkgName}} categories{nodes{id}} lastReadChapter{lastReadAt}}}}",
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

    pub async fn categories(&self) -> Res<Vec<Category>> {
        let data = self.gql("{categories(order:[{by:ORDER}]){nodes{id name includeInUpdate includeInDownload meta{key value}}}}", json!({})).await?;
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

    /// `field` is includeInUpdate or includeInDownload; `value` INCLUDE, EXCLUDE or UNSET.
    pub async fn set_category_include(&self, id: i64, field: &str, value: &str) -> Res<()> {
        let patch = json!({ field: value });
        self.gql(
            "mutation($id:Int!,$p:UpdateCategoryPatchInput!){updateCategory(input:{id:$id,patch:$p}){category{id}}}",
            json!({ "id": id, "p": patch }),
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

    /// A value of Suwayomi's own, shared by every client: none when it was never set.
    pub async fn global_meta(&self, key: &str) -> Res<Option<String>> {
        let data = self.gql("query($k:String!){metas(filter:{key:{equalTo:$k}}){nodes{value}}}", json!({ "k": key })).await?;
        Ok(data["metas"]["nodes"][0]["value"].as_str().map(str::to_string))
    }

    pub async fn set_global_meta(&self, key: &str, value: &str) -> Res<()> {
        self.gql("mutation($k:String!,$v:String!){setGlobalMeta(input:{meta:{key:$k,value:$v}}){meta{key}}}", json!({ "k": key, "v": value }))
            .await
            .map(drop)
    }

    pub async fn delete_manga_meta(&self, id: i64, key: &str) -> Res<()> {
        self.gql(
            "mutation($id:Int!,$k:String!){deleteMangaMeta(input:{mangaId:$id,key:$k}){manga{id}}}",
            json!({ "id": id, "k": key }),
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

    pub async fn thumbnail_url(&self, manga: i64) -> Res<String> {
        let data = self
            .gql("query($id:Int!){manga(id:$id){thumbnailUrl}}", json!({ "id": manga }))
            .await?;
        data["manga"]["thumbnailUrl"].as_str().map(String::from).ok_or_else(|| "No cover".into())
    }
}
