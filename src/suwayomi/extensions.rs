//! Finding, installing and removing extensions, the repositories they come from (Suwayomi calls
//! them extension stores), and the settings of the sources they hold.
use super::*;

/// An extension a repository offers, installed or not.
#[derive(Deserialize, Clone, Debug, PartialEq, Default)]
#[serde(rename_all = "camelCase")]
pub struct Offered {
    pub pkg_name: String,
    pub name: String,
    /// "all" for one that holds sources in many languages.
    #[serde(default)]
    pub lang: String,
    #[serde(default)]
    pub version_name: String,
    #[serde(default)]
    pub is_installed: bool,
    #[serde(default)]
    pub has_update: bool,
    #[serde(default)]
    pub is_obsolete: bool,
    /// SAFE, MIXED or NSFW.
    #[serde(default)]
    pub content_warning: String,
    /// The repository it came from.
    #[serde(default)]
    pub store_index_url: Option<String>,
}

impl Offered {
    pub fn is_warned(&self) -> bool {
        matches!(self.content_warning.as_str(), "MIXED" | "NSFW")
    }
}

/// A repository of extensions.
#[derive(Deserialize, Clone, Debug, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct Store {
    #[serde(default)]
    pub name: String,
    pub index_url: String,
}

/// An installed source, with what managing it needs.
#[derive(Deserialize, Clone)]
#[serde(rename_all = "camelCase")]
pub struct SourceOf {
    #[serde(flatten)]
    pub info: SourceInfo,
    #[serde(default)]
    pub is_configurable: bool,
    #[serde(default)]
    pub extension: Option<Pkg>,
}

impl SourceOf {
    pub fn pkg(&self) -> Option<&str> {
        self.extension.as_ref().map(|e| e.pkg_name.as_str())
    }
}

/// A setting of a source. Its place in the full list (hidden ones included) is what Suwayomi
/// changes it by.
#[derive(Deserialize, Clone, Debug)]
pub struct Preference {
    #[serde(default)]
    pub title: Option<String>,
    #[serde(default)]
    pub summary: Option<String>,
    #[serde(default = "yes")]
    pub visible: bool,
    #[serde(default = "yes")]
    pub enabled: bool,
    #[serde(flatten)]
    pub kind: PreferenceKind,
}

fn yes() -> bool {
    true
}

/// The query asks the current value under a different name for each type, as GraphQL refuses one
/// name with two types.
#[derive(Deserialize, Clone, Debug)]
#[serde(tag = "__typename")]
pub enum PreferenceKind {
    #[serde(rename = "SwitchPreference")]
    Switch {
        on: Option<bool>,
        #[serde(rename = "onDefault")]
        default: Option<bool>,
    },
    #[serde(rename = "CheckBoxPreference")]
    CheckBox {
        on: Option<bool>,
        #[serde(rename = "onDefault")]
        default: Option<bool>,
    },
    #[serde(rename = "EditTextPreference")]
    Text {
        value: Option<String>,
        #[serde(rename = "valueDefault")]
        default: Option<String>,
    },
    #[serde(rename = "ListPreference")]
    List {
        value: Option<String>,
        #[serde(rename = "valueDefault")]
        default: Option<String>,
        entries: Vec<String>,
        #[serde(rename = "entryValues")]
        values: Vec<String>,
    },
    #[serde(rename = "MultiSelectListPreference")]
    Multi {
        chosen: Option<Vec<String>>,
        #[serde(rename = "chosenDefault")]
        default: Option<Vec<String>>,
        entries: Vec<String>,
        #[serde(rename = "entryValues")]
        values: Vec<String>,
    },
    #[serde(other)]
    Other,
}

/// One source with its settings.
#[derive(Deserialize, Clone)]
pub struct Configured {
    #[serde(flatten)]
    pub source: SourceOf,
    pub preferences: Vec<Preference>,
}

/// A changed setting, as Suwayomi's SourcePreferenceChange wants it.
pub enum Change {
    Switch(bool),
    CheckBox(bool),
    Text(String),
    List(String),
    Multi(Vec<String>),
}

const SOURCE_FIELDS: &str = "id displayName lang supportsLatest isConfigurable meta{key value} extension{pkgName}";

impl Suwayomi {
    /// Every extension the repositories offer, and the installed ones.
    pub async fn offered(&self) -> Res<Vec<Offered>> {
        let data = self
            .gql(
                "{extensions{nodes{pkgName name lang versionName isInstalled hasUpdate isObsolete contentWarning storeIndexUrl}}}",
                json!({}),
            )
            .await?;
        parse(&data["extensions"]["nodes"])
    }

    pub async fn extension_icon(&self, pkg: &str) -> Res<(String, axum::body::Bytes)> {
        let data = self.gql("query($p:String!){extensions(condition:{pkgName:$p}){nodes{iconUrl}}}", json!({ "p": pkg })).await?;
        let path = data["extensions"]["nodes"][0]["iconUrl"].as_str().filter(|path| path.starts_with("/api/")).ok_or("No icon")?;
        self.bytes(path).await
    }

    async fn change_extension(&self, pkg: &str, patch: Value) -> Res<bool> {
        let data = self
            .gql(
                "mutation($i:UpdateExtensionInput!){updateExtension(input:$i){extension{pkgName isInstalled}}}",
                json!({ "i": { "id": pkg, "patch": patch } }),
            )
            .await?;
        Ok(data["updateExtension"]["extension"]["isInstalled"].as_bool().unwrap_or(false))
    }

    pub async fn install_extension(&self, pkg: &str) -> Res<()> {
        match self.change_extension(pkg, json!({ "install": true })).await? {
            true => Ok(()),
            // Suwayomi skips one it does not know without a word.
            false => Err(tr!("sources-install-missing")),
        }
    }

    pub async fn uninstall_extension(&self, pkg: &str) -> Res<()> {
        self.change_extension(pkg, json!({ "uninstall": true })).await.map(drop)
    }

    pub async fn stores(&self) -> Res<Vec<Store>> {
        let data = self.gql("{extensionStores{nodes{name indexUrl}}}", json!({})).await?;
        parse(&data["extensionStores"]["nodes"])
    }

    /// Suwayomi reads the repository first, and refuses an address it cannot read.
    pub async fn add_store(&self, address: &str) -> Res<Store> {
        let data = self
            .gql(
                "mutation($i:AddExtensionStoreInput!){addExtensionStore(input:$i){extensionStore{name indexUrl}}}",
                json!({ "i": { "indexUrl": address } }),
            )
            .await?;
        parse(&data["addExtensionStore"]["extensionStore"])
    }

    pub async fn remove_store(&self, address: &str) -> Res<()> {
        self.gql(
            "mutation($i:RemoveExtensionStoreInput!){removeExtensionStore(input:$i){extensionStore{indexUrl}}}",
            json!({ "i": { "indexUrl": address } }),
        )
        .await
        .map(drop)
    }

    /// Every installed source, switched on or not, with its extension.
    pub async fn installed_sources(&self) -> Res<Vec<SourceOf>> {
        let data = self.gql(&format!("{{sources{{nodes{{{SOURCE_FIELDS}}}}}}}"), json!({})).await?;
        parse(&data["sources"]["nodes"])
    }

    pub async fn configured(&self, source: &str) -> Res<Configured> {
        const COMMON: &str = "key title summary visible enabled";
        let query = format!(
            "query($id:LongString!){{source(id:$id){{{SOURCE_FIELDS} preferences{{__typename \
             ... on SwitchPreference{{{COMMON} on:currentValue onDefault:default}} \
             ... on CheckBoxPreference{{{COMMON} on:currentValue onDefault:default}} \
             ... on EditTextPreference{{{COMMON} value:currentValue valueDefault:default}} \
             ... on ListPreference{{{COMMON} value:currentValue valueDefault:default entries entryValues}} \
             ... on MultiSelectListPreference{{{COMMON} chosen:currentValue chosenDefault:default entries entryValues}}}}}}}}"
        );
        let data = self.gql(&query, json!({ "id": source })).await?;
        parse(&data["source"])
    }

    /// The same switch as Suwayomi's own web page, so both agree.
    pub async fn set_source_enabled(&self, source: &str, is_on: bool) -> Res<()> {
        self.gql(
            "mutation($i:SetSourceMetaInput!){setSourceMeta(input:$i){meta{key}}}",
            json!({ "i": { "meta": { "sourceId": source, "key": "webUI_isEnabled", "value": is_on.to_string() } } }),
        )
        .await
        .map(drop)
    }

    pub async fn set_preference(&self, source: &str, position: usize, change: Change) -> Res<()> {
        let mut input = json!({ "position": position });
        match change {
            Change::Switch(on) => input["switchState"] = json!(on),
            Change::CheckBox(on) => input["checkBoxState"] = json!(on),
            Change::Text(text) => input["editTextState"] = json!(text),
            Change::List(value) => input["listState"] = json!(value),
            Change::Multi(values) => input["multiSelectState"] = json!(values),
        }
        self.gql(
            "mutation($i:UpdateSourcePreferenceInput!){updateSourcePreference(input:$i){source{id}}}",
            json!({ "i": { "source": source, "change": input } }),
        )
        .await
        .map(drop)
    }
}
