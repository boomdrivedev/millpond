// Written by `weir schema gen` from version 4 of the store's schema. Do not edit it by hand.
#![allow(clippy::all, clippy::pedantic, clippy::nursery, missing_docs)]
///When the act was made.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
#[serde(transparent)]
pub struct At(pub ::std::string::String);
impl ::std::ops::Deref for At {
    type Target = ::std::string::String;
    fn deref(&self) -> &::std::string::String {
        &self.0
    }
}
impl ::std::convert::From<At> for ::std::string::String {
    fn from(value: At) -> Self {
        value.0
    }
}
impl ::std::convert::From<::std::string::String> for At {
    fn from(value: ::std::string::String) -> Self {
        Self(value)
    }
}
///A place's brief, of its signals' excerpts, held inline: empty for an item with no signal.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
#[serde(transparent)]
pub struct Brief(pub ::std::string::String);
impl ::std::ops::Deref for Brief {
    type Target = ::std::string::String;
    fn deref(&self) -> &::std::string::String {
        &self.0
    }
}
impl ::std::convert::From<Brief> for ::std::string::String {
    fn from(value: Brief) -> Self {
        value.0
    }
}
impl ::std::convert::From<::std::string::String> for Brief {
    fn from(value: ::std::string::String) -> Self {
        Self(value)
    }
}
///The host that made the act, by its name as the host's configuration gives it, else its short hostname.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
#[serde(transparent)]
pub struct Host(pub ::std::string::String);
impl ::std::ops::Deref for Host {
    type Target = ::std::string::String;
    fn deref(&self) -> &::std::string::String {
        &self.0
    }
}
impl ::std::convert::From<Host> for ::std::string::String {
    fn from(value: Host) -> Self {
        value.0
    }
}
impl ::std::convert::From<::std::string::String> for Host {
    fn from(value: ::std::string::String) -> Self {
        Self(value)
    }
}
///An item, by its name: 1 to 160 of ASCII letters, digits, `.`, `_` and `-`, so that `<item>--<n>` is a place's name and a branch's.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
#[serde(transparent)]
pub struct Item(pub ::std::string::String);
impl ::std::ops::Deref for Item {
    type Target = ::std::string::String;
    fn deref(&self) -> &::std::string::String {
        &self.0
    }
}
impl ::std::convert::From<Item> for ::std::string::String {
    fn from(value: Item) -> Self {
        value.0
    }
}
impl ::std::convert::From<::std::string::String> for Item {
    fn from(value: ::std::string::String) -> Self {
        Self(value)
    }
}
///A rule's item was closed at its window and handed to the planner, with the rule's kind or a person's turn, the rule's priority, and each place of the item's work. millpond writes it in place of `v1.ItemClosed` for a rule's item that closes in an inbox whose items go to a planner, and the planner's take of it is the item's send.
#[derive(
    ::livestore_schema::Event,
    ::serde::Deserialize,
    ::serde::Serialize,
    Clone,
    Debug
)]
#[event(name = "v4.ItemHanded")]
#[serde(deny_unknown_fields)]
pub struct ItemHanded {
    ///When the item was closed, its record's `closed_at`.
    pub at: At,
    pub host: Host,
    ///The item handed.
    pub item: Item,
    ///The kind the rule launches, or null where the rule leaves the item to a person.
    pub kind: Kind,
    ///Each place of the item's work, in order, the first place number 1: one for a rule that names one repository, and one for each repository that pins the item's releases.
    pub places: ::std::vec::Vec<ItemHandedPlacesItem>,
    pub priority: ItemHandedPriority,
    pub records: Records,
    ///The rule the item is of.
    pub rule: Rule,
}
///One place of the item's work.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
#[serde(deny_unknown_fields)]
pub struct ItemHandedPlacesItem {
    pub brief: Brief,
    pub parameters: Parameters,
    ///The repository the place works in.
    pub repository: Repository,
}
///The rule's priority: its level, and the whole number the settings give that level.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
#[serde(deny_unknown_fields)]
pub struct ItemHandedPriority {
    pub level: Level,
    ///The whole number the settings give the level.
    pub number: i64,
}
///The rule's kind by its identity, `<source>/<name>@<version>`: its source and name each one to 64 of ASCII letters, digits, `.`, `_` and `-`, and its version a positive whole number; or null for a person's turn.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
#[serde(transparent)]
pub struct Kind(pub ::std::option::Option<::std::string::String>);
impl ::std::ops::Deref for Kind {
    type Target = ::std::option::Option<::std::string::String>;
    fn deref(&self) -> &::std::option::Option<::std::string::String> {
        &self.0
    }
}
impl ::std::convert::From<Kind> for ::std::option::Option<::std::string::String> {
    fn from(value: Kind) -> Self {
        value.0
    }
}
impl ::std::convert::From<::std::option::Option<::std::string::String>> for Kind {
    fn from(value: ::std::option::Option<::std::string::String>) -> Self {
        Self(value)
    }
}
///A priority's level, as the keeper's policy names it.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub enum Level {
    #[serde(rename = "low")]
    Low,
    #[serde(rename = "normal")]
    Normal,
    #[serde(rename = "elevated")]
    Elevated,
    #[serde(rename = "high")]
    High,
    #[serde(rename = "urgent")]
    Urgent,
}
///A place's parameters as text, the facts of each of its signals, which the planner hands on byte for byte and never reads.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
#[serde(transparent)]
pub struct Parameters(pub ::std::string::String);
impl ::std::ops::Deref for Parameters {
    type Target = ::std::string::String;
    fn deref(&self) -> &::std::string::String {
        &self.0
    }
}
impl ::std::convert::From<Parameters> for ::std::string::String {
    fn from(value: Parameters) -> Self {
        value.0
    }
}
impl ::std::convert::From<::std::string::String> for Parameters {
    fn from(value: ::std::string::String) -> Self {
        Self(value)
    }
}
///The records weir formed for the act, in weir's text, each by its place under `inbox/`: the records added after the place's text where weir appends there, and the place's whole text elsewhere.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
#[serde(transparent)]
pub struct Records(pub ::std::vec::Vec<RecordsItem>);
impl ::std::ops::Deref for Records {
    type Target = ::std::vec::Vec<RecordsItem>;
    fn deref(&self) -> &::std::vec::Vec<RecordsItem> {
        &self.0
    }
}
impl ::std::convert::From<Records> for ::std::vec::Vec<RecordsItem> {
    fn from(value: Records) -> Self {
        value.0
    }
}
impl ::std::convert::From<::std::vec::Vec<RecordsItem>> for Records {
    fn from(value: ::std::vec::Vec<RecordsItem>) -> Self {
        Self(value)
    }
}
///One place's records.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
#[serde(deny_unknown_fields)]
pub struct RecordsItem {
    ///The place's path, under `inbox/`, as weir's layout gives it.
    pub place: ::std::string::String,
    ///The place's records, in weir's text.
    pub text: ::std::string::String,
}
///A repository by its `owner/name`, as the forge names it.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
#[serde(transparent)]
pub struct Repository(pub ::std::string::String);
impl ::std::ops::Deref for Repository {
    type Target = ::std::string::String;
    fn deref(&self) -> &::std::string::String {
        &self.0
    }
}
impl ::std::convert::From<Repository> for ::std::string::String {
    fn from(value: Repository) -> Self {
        value.0
    }
}
impl ::std::convert::From<::std::string::String> for Repository {
    fn from(value: ::std::string::String) -> Self {
        Self(value)
    }
}
///A rule of the keeper's policy, by its name.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
#[serde(transparent)]
pub struct Rule(pub ::std::string::String);
impl ::std::ops::Deref for Rule {
    type Target = ::std::string::String;
    fn deref(&self) -> &::std::string::String {
        &self.0
    }
}
impl ::std::convert::From<Rule> for ::std::string::String {
    fn from(value: Rule) -> Self {
        value.0
    }
}
impl ::std::convert::From<::std::string::String> for Rule {
    fn from(value: ::std::string::String) -> Self {
        Self(value)
    }
}
impl ::livestore_schema::SchemaType for At {
    fn schema() -> ::livestore_schema::ValueSchema {
        <::std::string::String as ::livestore_schema::SchemaType>::schema()
    }
}
impl ::livestore_schema::SchemaType for Brief {
    fn schema() -> ::livestore_schema::ValueSchema {
        <::std::string::String as ::livestore_schema::SchemaType>::schema()
    }
}
impl ::livestore_schema::SchemaType for Host {
    fn schema() -> ::livestore_schema::ValueSchema {
        <::std::string::String as ::livestore_schema::SchemaType>::schema()
    }
}
impl ::livestore_schema::SchemaType for Item {
    fn schema() -> ::livestore_schema::ValueSchema {
        <::std::string::String as ::livestore_schema::SchemaType>::schema()
    }
}
impl ::livestore_schema::SchemaType for ItemHandedPlacesItem {
    fn schema() -> ::livestore_schema::ValueSchema {
        ::livestore_schema::value_schema::struct_([
            ("brief", <Brief as ::livestore_schema::SchemaType>::schema()),
            ("parameters", <Parameters as ::livestore_schema::SchemaType>::schema()),
            ("repository", <Repository as ::livestore_schema::SchemaType>::schema()),
        ])
    }
}
impl ::livestore_schema::SchemaType for ItemHandedPriority {
    fn schema() -> ::livestore_schema::ValueSchema {
        ::livestore_schema::value_schema::struct_([
            ("level", <Level as ::livestore_schema::SchemaType>::schema()),
            ("number", <i64 as ::livestore_schema::SchemaType>::schema()),
        ])
    }
}
impl ::livestore_schema::SchemaType for Kind {
    fn schema() -> ::livestore_schema::ValueSchema {
        <::std::option::Option<
            ::std::string::String,
        > as ::livestore_schema::SchemaType>::schema()
    }
}
impl ::livestore_schema::SchemaType for Level {
    fn schema() -> ::livestore_schema::ValueSchema {
        ::livestore_schema::value_schema::literals([
            "low",
            "normal",
            "elevated",
            "high",
            "urgent",
        ])
    }
}
impl ::livestore_schema::SchemaType for Parameters {
    fn schema() -> ::livestore_schema::ValueSchema {
        <::std::string::String as ::livestore_schema::SchemaType>::schema()
    }
}
impl ::livestore_schema::SchemaType for Records {
    fn schema() -> ::livestore_schema::ValueSchema {
        <::std::vec::Vec<RecordsItem> as ::livestore_schema::SchemaType>::schema()
    }
}
impl ::livestore_schema::SchemaType for RecordsItem {
    fn schema() -> ::livestore_schema::ValueSchema {
        ::livestore_schema::value_schema::struct_([
            (
                "place",
                <::std::string::String as ::livestore_schema::SchemaType>::schema(),
            ),
            ("text", <::std::string::String as ::livestore_schema::SchemaType>::schema()),
        ])
    }
}
impl ::livestore_schema::SchemaType for Repository {
    fn schema() -> ::livestore_schema::ValueSchema {
        <::std::string::String as ::livestore_schema::SchemaType>::schema()
    }
}
impl ::livestore_schema::SchemaType for Rule {
    fn schema() -> ::livestore_schema::ValueSchema {
        <::std::string::String as ::livestore_schema::SchemaType>::schema()
    }
}
/// The text of each file of the version, as the schema's folder
/// holds it.
pub const SCHEMA: ::weir_instance::Version<'static> = ::weir_instance::Version {
    number: 4,
    shared: ::std::option::Option::Some(
        "{\n  \"$schema\": \"https://json-schema.org/draft/2020-12/schema\",\n  \"$comment\": \"What version 4's events share: the host that made the act, when it was made, an inbox's records by their place, an item's name, a rule's name, a rule's kind, a priority's level, and a place's repository, brief and parameters.\",\n  \"$defs\": {\n    \"host\": {\n      \"description\": \"The host that made the act, by its name as the host's configuration gives it, else its short hostname.\",\n      \"type\": \"string\",\n      \"minLength\": 1\n    },\n    \"at\": {\n      \"description\": \"When the act was made.\",\n      \"type\": \"string\",\n      \"format\": \"date-time\"\n    },\n    \"records\": {\n      \"description\": \"The records weir formed for the act, in weir's text, each by its place under `inbox/`: the records added after the place's text where weir appends there, and the place's whole text elsewhere.\",\n      \"type\": \"array\",\n      \"items\": {\n        \"description\": \"One place's records.\",\n        \"type\": \"object\",\n        \"additionalProperties\": false,\n        \"required\": [\"place\", \"text\"],\n        \"properties\": {\n          \"place\": {\n            \"description\": \"The place's path, under `inbox/`, as weir's layout gives it.\",\n            \"type\": \"string\",\n            \"pattern\": \"^inbox/.+\"\n          },\n          \"text\": {\n            \"description\": \"The place's records, in weir's text.\",\n            \"type\": \"string\"\n          }\n        }\n      }\n    },\n    \"item\": {\n      \"description\": \"An item, by its name: 1 to 160 of ASCII letters, digits, `.`, `_` and `-`, so that `<item>--<n>` is a place's name and a branch's.\",\n      \"type\": \"string\",\n      \"pattern\": \"^[A-Za-z0-9._-]{1,160}$\"\n    },\n    \"rule\": {\n      \"description\": \"A rule of the keeper's policy, by its name.\",\n      \"type\": \"string\",\n      \"minLength\": 1\n    },\n    \"kind\": {\n      \"description\": \"The rule's kind by its identity, `<source>/<name>@<version>`: its source and name each one to 64 of ASCII letters, digits, `.`, `_` and `-`, and its version a positive whole number; or null for a person's turn.\",\n      \"type\": [\"string\", \"null\"],\n      \"pattern\": \"^[A-Za-z0-9._-]{1,64}/[A-Za-z0-9._-]{1,64}@[1-9][0-9]{0,14}$\"\n    },\n    \"level\": {\n      \"description\": \"A priority's level, as the keeper's policy names it.\",\n      \"type\": \"string\",\n      \"enum\": [\"low\", \"normal\", \"elevated\", \"high\", \"urgent\"]\n    },\n    \"repository\": {\n      \"description\": \"A repository by its `owner/name`, as the forge names it.\",\n      \"type\": \"string\",\n      \"maxLength\": 200,\n      \"pattern\": \"^[A-Za-z0-9][A-Za-z0-9_.-]*/[A-Za-z0-9_.-]+$\"\n    },\n    \"brief\": {\n      \"description\": \"A place's brief, of its signals' excerpts, held inline: empty for an item with no signal.\",\n      \"type\": \"string\",\n      \"maxLength\": 8000\n    },\n    \"parameters\": {\n      \"description\": \"A place's parameters as text, the facts of each of its signals, which the planner hands on byte for byte and never reads.\",\n      \"type\": \"string\",\n      \"maxLength\": 16384\n    }\n  }\n}\n",
    ),
    files: &[
        (
            "ItemHanded",
            "{\n  \"$schema\": \"https://json-schema.org/draft/2020-12/schema\",\n  \"title\": \"A rule's item handed\",\n  \"description\": \"A rule's item was closed at its window and handed to the planner, with the rule's kind or a person's turn, the rule's priority, and each place of the item's work. millpond writes it in place of `v1.ItemClosed` for a rule's item that closes in an inbox whose items go to a planner, and the planner's take of it is the item's send.\",\n  \"x-permission\": \"millpond.close\",\n  \"type\": \"object\",\n  \"additionalProperties\": false,\n  \"required\": [\"item\", \"rule\", \"kind\", \"priority\", \"places\", \"host\", \"at\", \"records\"],\n  \"properties\": {\n    \"item\": {\n      \"description\": \"The item handed.\",\n      \"$ref\": \"shared.schema.json#/$defs/item\"\n    },\n    \"rule\": {\n      \"description\": \"The rule the item is of.\",\n      \"$ref\": \"shared.schema.json#/$defs/rule\"\n    },\n    \"kind\": {\n      \"description\": \"The kind the rule launches, or null where the rule leaves the item to a person.\",\n      \"$ref\": \"shared.schema.json#/$defs/kind\"\n    },\n    \"priority\": {\n      \"description\": \"The rule's priority: its level, and the whole number the settings give that level.\",\n      \"type\": \"object\",\n      \"additionalProperties\": false,\n      \"required\": [\"level\", \"number\"],\n      \"properties\": {\n        \"level\": {\n          \"$ref\": \"shared.schema.json#/$defs/level\"\n        },\n        \"number\": {\n          \"description\": \"The whole number the settings give the level.\",\n          \"type\": \"integer\",\n          \"minimum\": -9007199254740991,\n          \"maximum\": 9007199254740991\n        }\n      }\n    },\n    \"places\": {\n      \"description\": \"Each place of the item's work, in order, the first place number 1: one for a rule that names one repository, and one for each repository that pins the item's releases.\",\n      \"type\": \"array\",\n      \"minItems\": 1,\n      \"maxItems\": 16,\n      \"items\": {\n        \"description\": \"One place of the item's work.\",\n        \"type\": \"object\",\n        \"additionalProperties\": false,\n        \"required\": [\"repository\", \"brief\", \"parameters\"],\n        \"properties\": {\n          \"repository\": {\n            \"description\": \"The repository the place works in.\",\n            \"$ref\": \"shared.schema.json#/$defs/repository\"\n          },\n          \"brief\": {\n            \"$ref\": \"shared.schema.json#/$defs/brief\"\n          },\n          \"parameters\": {\n            \"$ref\": \"shared.schema.json#/$defs/parameters\"\n          }\n        }\n      }\n    },\n    \"host\": {\n      \"$ref\": \"shared.schema.json#/$defs/host\"\n    },\n    \"at\": {\n      \"description\": \"When the item was closed, its record's `closed_at`.\",\n      \"$ref\": \"shared.schema.json#/$defs/at\"\n    },\n    \"records\": {\n      \"$ref\": \"shared.schema.json#/$defs/records\"\n    }\n  },\n  \"examples\": [\n    {\n      \"item\": \"point-releases--20261112-1430\",\n      \"rule\": \"point-releases\",\n      \"kind\": \"headwater/bump@1\",\n      \"priority\": { \"level\": \"low\", \"number\": 10 },\n      \"places\": [\n        {\n          \"repository\": \"madswan/atlas\",\n          \"brief\": \"## zod v3.23.9\\n\\n- Fix a type error in z.object\\n\",\n          \"parameters\": \"{\\\"rule\\\":\\\"point-releases\\\",\\\"updates\\\":[{\\\"dependency\\\":\\\"pkg:npm/zod\\\",\\\"from\\\":\\\"3.23.8\\\",\\\"to\\\":\\\"3.23.9\\\",\\\"level\\\":\\\"patch\\\",\\\"move\\\":\\\"npm install zod@3.23.9\\\"}]}\"\n        }\n      ],\n      \"host\": \"deneb\",\n      \"at\": \"2026-11-12T14:30:00Z\",\n      \"records\": [\n        {\n          \"place\": \"inbox/items/point-releases--20261112-1430/item.rec\",\n          \"text\": \"format: weir-item/1\\nitem: point-releases--20261112-1430\\nmade_by: join\\nnamed_by: rule:point-releases\\nnamed_at: 2026-11-12T14:21:00Z\\nrule: point-releases\\npriority: low\\nclosed_at: 2026-11-12T14:30:00Z\\n\"\n        },\n        {\n          \"place\": \"inbox/items/point-releases--20261112-1430/brief.md\",\n          \"text\": \"<!-- format: weir-brief/1 -->\\n## zod v3.23.9\\n\\n- Fix a type error in z.object\\n\"\n        }\n      ]\n    },\n    {\n      \"item\": \"majors--20261109-0900\",\n      \"rule\": \"majors\",\n      \"kind\": null,\n      \"priority\": { \"level\": \"normal\", \"number\": 20 },\n      \"places\": [\n        {\n          \"repository\": \"madswan/atlas\",\n          \"brief\": \"## vite v6.0.0\\n\\n- Drop Node 18\\n\",\n          \"parameters\": \"{\\\"rule\\\":\\\"majors\\\",\\\"updates\\\":[{\\\"dependency\\\":\\\"pkg:npm/vite\\\",\\\"from\\\":\\\"5.4.11\\\",\\\"to\\\":\\\"6.0.0\\\",\\\"level\\\":\\\"major\\\",\\\"move\\\":\\\"npm install vite@6.0.0\\\"}]}\"\n        }\n      ],\n      \"host\": \"vega\",\n      \"at\": \"2026-11-09T09:00:00Z\",\n      \"records\": [\n        {\n          \"place\": \"inbox/items/majors--20261109-0900/item.rec\",\n          \"text\": \"format: weir-item/1\\nitem: majors--20261109-0900\\nmade_by: join\\nnamed_by: rule:majors\\nnamed_at: 2026-11-09T08:47:00Z\\nrule: majors\\npriority: normal\\nclosed_at: 2026-11-09T09:00:00Z\\n\"\n        },\n        {\n          \"place\": \"inbox/items/majors--20261109-0900/brief.md\",\n          \"text\": \"<!-- format: weir-brief/1 -->\\n## vite v6.0.0\\n\\n- Drop Node 18\\n\"\n        }\n      ]\n    }\n  ]\n}\n",
        ),
    ],
};
