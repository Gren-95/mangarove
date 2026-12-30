//! Titles, the library, categories and their metadata.
use super::*;

#[derive(Deserialize, Clone)]
#[serde(rename_all = "camelCase")]
pub struct Card {
    pub id: i64,
    pub title: String,
    /// To tell apart different works with the same name.
    #[serde(default)]
    pub author: Option<String>,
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

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct UnreadChapter {
    manga_id: i64,
    chapter_number: f64,
    source_order: i64,
    scanlator: Option<String>,
    #[serde(default)]
    name: String,
    #[serde(default = "unknown_pages")]
    page_count: i64,
}

fn unknown_pages() -> i64 {
    -1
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
    /// A title just added, as the library will list it.
    pub fn of(manga: &Manga) -> Self {
        let chapters = &manga.chapters.nodes;
        let last = chapters.iter().rev().find(|c| c.is_read || c.last_page_read > 0);
        Self {
            id: manga.id,
            title: manga.title.clone(),
            author: manga.author.clone(),
            unread_count: crate::groups::Groups::for_title(manga).unread(chapters) as i64,
            download_count: chapters.iter().filter(|c| c.is_downloaded).count() as i64,
            last_read_chapter: last.map(|c| LastRead { last_read_at: "0".into(), chapter_number: Some(c.chapter_number) }),
            in_library_at: jiff::Timestamp::now().as_second().to_string(),
            categories: manga.categories.clone(),
            status: manga.status.clone(),
            source: manga.source.clone(),
            genre: manga.genre.clone(),
            meta: manga.meta.clone(),
        }
    }

    pub fn put_in(&mut self, category: i64, on: bool) {
        self.categories.nodes.retain(|c| c.id != category);
        if on {
            self.categories.nodes.push(Id { id: category });
        }
    }

    pub fn set_meta(&mut self, key: &str, value: Option<&str>) {
        self.meta.retain(|m| m.key != key);
        self.meta.extend(value.map(|value| Meta { key: key.into(), value: value.into() }));
    }

    pub fn note(&self) -> Option<&str> {
        note_in(&self.meta)
    }

    /// A favourite, with favourites switched on.
    pub fn is_favourite(&self) -> bool {
        crate::favourites::shows(&self.meta)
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
    /// To know that later chapters are out, for notes between chapters.
    #[serde(default)]
    pub chapter_number: Option<f64>,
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
    #[serde(default)]
    pub chapter_number: f64,
}

/// Copies of chapters are only looked for in this many titles at once.
const COPIES_TITLES: usize = 10;

impl Suwayomi {
    /// These chapters and their copies from other groups: chapters of the same number next to
    /// them in their title (see `groups`). Changes to many titles at once keep to the chapters given.
    pub async fn with_copies(&self, ids: &[i64]) -> Res<Vec<i64>> {
        let data = self.gql("query($ids:[Int!]!){chapters(filter:{id:{in:$ids}}){nodes{mangaId}}}", json!({ "ids": ids })).await?;
        let mut titles: Vec<i64> =
            data["chapters"]["nodes"].as_array().into_iter().flatten().filter_map(|n| n["mangaId"].as_i64()).collect();
        titles.sort_unstable();
        titles.dedup();
        if titles.is_empty() || titles.len() > COPIES_TITLES {
            return Ok(ids.to_vec());
        }
        let mut all = self.chapters_of(&titles).await?;
        all.sort_by_key(|c| (c.manga_id, c.source_order));
        let mut found = ids.to_vec();
        for (i, chapter) in all.iter().enumerate() {
            if !ids.contains(&chapter.id) || chapter.chapter_number < 0.0 {
                continue;
            }
            let same = |other: &&OfTitle| other.manga_id == chapter.manga_id && other.chapter_number == chapter.chapter_number;
            let before = all[..i].iter().rev().take_while(same);
            let after = all[i + 1..].iter().take_while(same);
            found.extend(before.chain(after).map(|c| c.id));
        }
        found.sort_unstable();
        found.dedup();
        Ok(found)
    }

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
                "query($ids:[Int!]!){chapters(filter:{mangaId:{in:$ids}}){nodes{id mangaId sourceOrder isRead isDownloaded chapterNumber}}}",
                json!({ "ids": titles }),
            )
            .await?;
        parse(&data["chapters"]["nodes"])
    }

    /// Every chapter of the library with its dates, for the calendar.
    pub async fn dated_chapters(&self) -> Res<Vec<crate::calendar::Dated>> {
        let data = self
            .gql("{chapters(filter:{inLibrary:{equalTo:true}}){nodes{id mangaId name chapterNumber uploadDate fetchedAt}}}", json!({}))
            .await?;
        parse(&data["chapters"]["nodes"])
    }

    /// The titles of the library. Their unread chapters are counted once, whichever groups made
    /// them, and without hidden groups (see `groups`).
    pub async fn library(&self) -> Res<Vec<Card>> {
        let titles = self.gql(
            "{mangas(condition:{inLibrary:true}){nodes{id title author unreadCount downloadCount \
             inLibraryAt status genre meta{key value} source{id displayName extension{pkgName}} categories{nodes{id}} lastReadChapter{lastReadAt chapterNumber}}}}",
            json!({}),
        );
        let unread = self.gql(
            "{chapters(filter:{inLibrary:{equalTo:true},isRead:{equalTo:false}}){nodes{mangaId chapterNumber sourceOrder scanlator name pageCount}}}",
            json!({}),
        );
        let (titles, unread) = tokio::join!(titles, unread);
        let mut cards: Vec<Card> = parse(&titles?["mangas"]["nodes"])?;
        // Without the chapters, Suwayomi's own counts are better than none.
        let unread: Vec<UnreadChapter> = match unread.and_then(|data| parse(&data["chapters"]["nodes"])) {
            Ok(unread) => unread,
            Err(cause) => {
                eprintln!("unread chapters: {cause}");
                return Ok(cards);
            }
        };
        let choices = cards.iter().map(|c| (c.id, crate::groups::Groups::of(&c.meta))).filter(|(_, g)| !g.is_empty()).collect();
        // Notes between chapters that something follows are not counted (crate::notes).
        let mut highest: std::collections::HashMap<i64, f64> =
            cards.iter().map(|c| (c.id, c.last_read_chapter.as_ref().and_then(|l| l.chapter_number).unwrap_or(-1.0))).collect();
        for chapter in &unread {
            let known = highest.entry(chapter.manga_id).or_insert(-1.0);
            *known = known.max(chapter.chapter_number);
        }
        let by_id: std::collections::HashMap<i64, &Card> = cards.iter().map(|c| (c.id, c)).collect();
        let is_left_out = |c: &UnreadChapter| {
            by_id.get(&c.manga_id).is_some_and(|card| {
                let later = crate::notes::is_finished(&card.status) || highest.get(&c.manga_id).is_some_and(|h| *h > c.chapter_number);
                crate::notes::left_out(crate::notes::rule_for(&card.meta), c.chapter_number, &c.name, c.page_count, later)
            })
        };
        let unread: Vec<UnreadChapter> = unread.into_iter().filter(|c| !is_left_out(c)).collect();
        let rows = unread.into_iter().map(|c| (c.manga_id, c.chapter_number, c.source_order, c.scanlator.unwrap_or_default())).collect();
        let counts = crate::groups::unread_counts(rows, &choices);
        for card in &mut cards {
            card.unread_count = counts.get(&card.id).copied().unwrap_or(0);
        }
        Ok(cards)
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
        let data = self
            .gql("{categories(order:[{by:ORDER}]){nodes{id name includeInUpdate includeInDownload meta{key value}}}}", json!({}))
            .await?;
        parse(&data["categories"]["nodes"])
    }

    pub async fn create_category(&self, name: &str) -> Res<()> {
        self.gql("mutation($n:String!){createCategory(input:{name:$n}){category{id}}}", json!({ "n": name })).await.map(drop)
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
        self.gql("mutation($id:Int!){deleteCategory(input:{categoryId:$id}){category{id}}}", json!({ "id": id })).await.map(drop)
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
        self.gql(
            "mutation($k:String!,$v:String!){setGlobalMeta(input:{meta:{key:$k,value:$v}}){meta{key}}}",
            json!({ "k": key, "v": value }),
        )
        .await
        .map(drop)
    }

    pub async fn delete_manga_meta(&self, id: i64, key: &str) -> Res<()> {
        self.gql("mutation($id:Int!,$k:String!){deleteMangaMeta(input:{mangaId:$id,key:$k}){manga{id}}}", json!({ "id": id, "k": key }))
            .await
            .map(drop)
    }

    /// Sets a value in the metadata of a category; an empty one removes it.
    pub async fn set_category_meta(&self, id: i64, key: &str, value: &str) -> Res<()> {
        let result = if value.is_empty() {
            self.gql(
                "mutation($id:Int!,$k:String!){deleteCategoryMeta(input:{categoryId:$id,key:$k}){category{id}}}",
                json!({ "id": id, "k": key }),
            )
            .await
        } else {
            self.gql(
                "mutation($id:Int!,$k:String!,$v:String!){setCategoryMeta(input:{meta:{categoryId:$id,key:$k,value:$v}}){meta{key}}}",
                json!({ "id": id, "k": key, "v": value }),
            )
            .await
        };
        result.map(drop)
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
        let data = self.gql("query($id:Int!){manga(id:$id){thumbnailUrl}}", json!({ "id": manga })).await?;
        data["manga"]["thumbnailUrl"].as_str().map(String::from).ok_or_else(|| "No cover".into())
    }
}
