//! Sources, their lists and filters, and the extensions they come from.
use super::*;
use crate::browse::{Listed, Request};

#[derive(Deserialize, Clone)]
#[serde(rename_all = "camelCase")]
pub struct SourceInfo {
    pub id: String,
    pub display_name: String,
    pub lang: String,
    pub supports_latest: bool,
    pub meta: Vec<Meta>,
    #[serde(default)]
    pub extension: Option<Rated>,
}

/// What the repository says about the content of an extension: SAFE, MIXED or NSFW.
#[derive(Deserialize, Clone)]
#[serde(rename_all = "camelCase")]
pub struct Rated {
    #[serde(default)]
    pub content_warning: String,
}

impl SourceInfo {
    /// All of it is for adults; a source that only has some of that is not counted.
    pub fn is_mature(&self) -> bool {
        self.extension.as_ref().is_some_and(|e| e.content_warning == "NSFW")
    }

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
    CheckBox {
        #[serde(rename = "on")]
        default: bool,
    },
    #[serde(rename = "TriStateFilter")]
    TriState {
        #[serde(rename = "state")]
        default: String,
    },
    #[serde(rename = "SelectFilter")]
    Select {
        values: Vec<String>,
        #[serde(rename = "index")]
        default: usize,
    },
    #[serde(rename = "TextFilter")]
    Text {
        #[serde(rename = "text")]
        default: String,
    },
    #[serde(rename = "SortFilter")]
    Sort {
        values: Vec<String>,
        #[serde(rename = "sort")]
        default: Option<SortChoice>,
    },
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

impl Suwayomi {
    /// The installed sources, and the languages chosen in Suwayomi's own web page (empty: all).
    pub async fn sources(&self) -> Res<(Vec<SourceInfo>, Vec<String>)> {
        let data = self
            .gql(
                "{sources{nodes{id displayName lang supportsLatest meta{key value} extension{contentWarning}}} \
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
            .gql("mutation($i:FetchSourceMangaInput!){fetchSourceManga(input:$i){hasNextPage mangas{id title}}}", json!({ "i": input }))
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

    /// Installed extensions, with whether each has an update or no longer gets any.
    pub async fn extensions(&self) -> Res<Vec<crate::extensions::Extension>> {
        let data =
            self.gql("{extensions(condition:{isInstalled:true}){nodes{pkgName name versionName hasUpdate isObsolete}}}", json!({})).await?;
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
}
