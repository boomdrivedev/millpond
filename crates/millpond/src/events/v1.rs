// Written by `weir schema gen` from version 1 of the store's schema. Do not edit it by hand.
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
///A capture was taken into the inbox by a run of an adapter or by the intake, with its own signal and the move its rule made, in one write.
#[derive(
    ::livestore_schema::Event,
    ::serde::Deserialize,
    ::serde::Serialize,
    Clone,
    Debug
)]
#[event(name = "v1.CaptureTaken")]
#[serde(deny_unknown_fields)]
pub struct CaptureTaken {
    ///The adapter whose run offered the capture, or null where the intake took it.
    #[serde(deserialize_with = "::std::option::Option::deserialize")]
    pub adapter: ::std::option::Option<::std::string::String>,
    pub at: At,
    pub host: Host,
    ///The move by which the capture's rule joined its own signal to the rule's item, or null where no rule joined it.
    #[serde(deserialize_with = "::std::option::Option::deserialize")]
    pub join: ::std::option::Option<CaptureTakenJoin>,
    ///The capture's key.
    pub key: Key,
    pub records: Records,
}
///The move by which the capture's rule joined its own signal to the rule's item, or null where no rule joined it.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
#[serde(deny_unknown_fields)]
pub struct CaptureTakenJoin {
    ///The item it joined.
    pub item: Item,
    ///The rule that joined it.
    pub rule: Rule,
    ///The signal joined, `<key>#1`.
    pub signal: ::std::string::String,
}
///Captures were imported into the inbox by weir's import, with their signals and moves, in one write.
#[derive(
    ::livestore_schema::Event,
    ::serde::Deserialize,
    ::serde::Serialize,
    Clone,
    Debug
)]
#[event(name = "v1.CapturesImported")]
#[serde(deny_unknown_fields)]
pub struct CapturesImported {
    pub at: At,
    pub host: Host,
    ///The key of each capture imported.
    pub keys: ::std::vec::Vec<Key>,
    pub records: Records,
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
///An item, by its name.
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
///A rule's item was closed at its window, with its brief of its signals' excerpts.
#[derive(
    ::livestore_schema::Event,
    ::serde::Deserialize,
    ::serde::Serialize,
    Clone,
    Debug
)]
#[event(name = "v1.ItemClosed")]
#[serde(deny_unknown_fields)]
pub struct ItemClosed {
    ///When the item was closed, its record's `closed_at`.
    pub at: At,
    pub host: Host,
    ///The item closed.
    pub item: Item,
    pub records: Records,
    ///The rule the item is of.
    pub rule: Rule,
}
///An item was sent to its target, once flume launched the place that holds its brief.
#[derive(
    ::livestore_schema::Event,
    ::serde::Deserialize,
    ::serde::Serialize,
    Clone,
    Debug
)]
#[event(name = "v1.ItemSent")]
#[serde(deny_unknown_fields)]
pub struct ItemSent {
    pub at: At,
    pub host: Host,
    ///The item sent.
    pub item: Item,
    pub records: Records,
    ///The send's number on the item.
    pub send: Send,
    ///The send's target, `place:<kind>:<name>:<repository>`.
    pub target: ::std::string::String,
}
///A capture's key, as weir's capture contract gives it.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
#[serde(transparent)]
pub struct Key(pub ::std::string::String);
impl ::std::ops::Deref for Key {
    type Target = ::std::string::String;
    fn deref(&self) -> &::std::string::String {
        &self.0
    }
}
impl ::std::convert::From<Key> for ::std::string::String {
    fn from(value: Key) -> Self {
        value.0
    }
}
impl ::std::convert::From<::std::string::String> for Key {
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
///A send of an item, by its number, from 1.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
#[serde(transparent)]
pub struct Send(pub i64);
impl ::std::ops::Deref for Send {
    type Target = i64;
    fn deref(&self) -> &i64 {
        &self.0
    }
}
impl ::std::convert::From<Send> for i64 {
    fn from(value: Send) -> Self {
        value.0
    }
}
impl ::std::convert::From<i64> for Send {
    fn from(value: i64) -> Self {
        Self(value)
    }
}
///A send's place landed its work, as sluice's record of the place's branch says.
#[derive(
    ::livestore_schema::Event,
    ::serde::Deserialize,
    ::serde::Serialize,
    Clone,
    Debug
)]
#[event(name = "v1.SendLanded")]
#[serde(deny_unknown_fields)]
pub struct SendLanded {
    pub at: At,
    ///The branch the place's work landed onto.
    pub branch: ::std::string::String,
    pub host: Host,
    ///The item whose send landed.
    pub item: Item,
    pub records: Records,
    ///The landing's revision, as sluice recorded it.
    pub revision: ::std::string::String,
    ///The send's number on the item.
    pub send: Send,
}
///A send of the notes a person wrote in Boom was read after millpond's position for the drive, its notes whose version no elaboration made taken as captures in the same write and each other note left to flume; its entry is millpond's new position.
#[derive(
    ::livestore_schema::Event,
    ::serde::Deserialize,
    ::serde::Serialize,
    Clone,
    Debug
)]
#[event(name = "v1.SendRead")]
#[serde(deny_unknown_fields)]
pub struct SendRead {
    pub at: At,
    ///The send's entry in Boom's log, from 1.
    pub entry: i64,
    pub host: Host,
    ///The key of each capture taken for a note of the send, in the send's order.
    pub keys: ::std::vec::Vec<Key>,
    ///The name of each note of the send whose version an elaboration made, left to flume, in the send's order.
    pub left: ::std::vec::Vec<::std::string::String>,
    ///The person who sent the notes, as Boom names them.
    pub person: ::std::string::String,
}
///A person recorded the inbox's settings whole; the newest stands.
#[derive(
    ::livestore_schema::Event,
    ::serde::Deserialize,
    ::serde::Serialize,
    Clone,
    Debug
)]
#[event(name = "v1.SettingsSet")]
#[serde(deny_unknown_fields)]
pub struct SettingsSet {
    pub at: At,
    pub host: Host,
    ///The settings' text whole, as recorded.
    pub text: ::std::string::String,
}
impl ::livestore_schema::SchemaType for At {
    fn schema() -> ::livestore_schema::ValueSchema {
        <::std::string::String as ::livestore_schema::SchemaType>::schema()
    }
}
impl ::livestore_schema::SchemaType for CaptureTakenJoin {
    fn schema() -> ::livestore_schema::ValueSchema {
        ::livestore_schema::value_schema::struct_([
            ("item", <Item as ::livestore_schema::SchemaType>::schema()),
            ("rule", <Rule as ::livestore_schema::SchemaType>::schema()),
            (
                "signal",
                <::std::string::String as ::livestore_schema::SchemaType>::schema(),
            ),
        ])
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
impl ::livestore_schema::SchemaType for Key {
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
impl ::livestore_schema::SchemaType for Rule {
    fn schema() -> ::livestore_schema::ValueSchema {
        <::std::string::String as ::livestore_schema::SchemaType>::schema()
    }
}
impl ::livestore_schema::SchemaType for Send {
    fn schema() -> ::livestore_schema::ValueSchema {
        <i64 as ::livestore_schema::SchemaType>::schema()
    }
}
/// The text of each file of the version, as the schema's folder
/// holds it.
pub const SCHEMA: ::weir_instance::Version<'static> = ::weir_instance::Version {
    number: 1,
    shared: ::std::option::Option::Some(
        "{\n  \"$schema\": \"https://json-schema.org/draft/2020-12/schema\",\n  \"$comment\": \"What version 1's events share: the host that made the act, when it was made, an inbox's records by their place, a capture's key, an item's name and a rule's name.\",\n  \"$defs\": {\n    \"host\": {\n      \"description\": \"The host that made the act, by its name as the host's configuration gives it, else its short hostname.\",\n      \"type\": \"string\",\n      \"minLength\": 1\n    },\n    \"at\": {\n      \"description\": \"When the act was made.\",\n      \"type\": \"string\",\n      \"format\": \"date-time\"\n    },\n    \"key\": {\n      \"description\": \"A capture's key, as weir's capture contract gives it.\",\n      \"type\": \"string\",\n      \"minLength\": 1\n    },\n    \"item\": {\n      \"description\": \"An item, by its name.\",\n      \"type\": \"string\",\n      \"minLength\": 1\n    },\n    \"rule\": {\n      \"description\": \"A rule of the keeper's policy, by its name.\",\n      \"type\": \"string\",\n      \"minLength\": 1\n    },\n    \"send\": {\n      \"description\": \"A send of an item, by its number, from 1.\",\n      \"type\": \"integer\",\n      \"minimum\": 1,\n      \"maximum\": 9007199254740991\n    },\n    \"records\": {\n      \"description\": \"The records weir formed for the act, in weir's text, each by its place under `inbox/`: the records added after the place's text where weir appends there, and the place's whole text elsewhere.\",\n      \"type\": \"array\",\n      \"items\": {\n        \"description\": \"One place's records.\",\n        \"type\": \"object\",\n        \"additionalProperties\": false,\n        \"required\": [\"place\", \"text\"],\n        \"properties\": {\n          \"place\": {\n            \"description\": \"The place's path, under `inbox/`, as weir's layout gives it.\",\n            \"type\": \"string\",\n            \"pattern\": \"^inbox/.+\"\n          },\n          \"text\": {\n            \"description\": \"The place's records, in weir's text.\",\n            \"type\": \"string\"\n          }\n        }\n      }\n    }\n  }\n}\n",
    ),
    files: &[
        (
            "CaptureTaken",
            "{\n  \"$schema\": \"https://json-schema.org/draft/2020-12/schema\",\n  \"title\": \"A capture taken\",\n  \"description\": \"A capture was taken into the inbox by a run of an adapter or by the intake, with its own signal and the move its rule made, in one write.\",\n  \"x-permission\": \"millpond.take\",\n  \"type\": \"object\",\n  \"additionalProperties\": false,\n  \"required\": [\"key\", \"host\", \"at\", \"adapter\", \"join\", \"records\"],\n  \"properties\": {\n    \"key\": {\n      \"description\": \"The capture's key.\",\n      \"$ref\": \"shared.schema.json#/$defs/key\"\n    },\n    \"host\": {\n      \"$ref\": \"shared.schema.json#/$defs/host\"\n    },\n    \"at\": {\n      \"$ref\": \"shared.schema.json#/$defs/at\"\n    },\n    \"adapter\": {\n      \"description\": \"The adapter whose run offered the capture, or null where the intake took it.\",\n      \"type\": [\"string\", \"null\"],\n      \"minLength\": 1\n    },\n    \"join\": {\n      \"description\": \"The move by which the capture's rule joined its own signal to the rule's item, or null where no rule joined it.\",\n      \"type\": [\"object\", \"null\"],\n      \"additionalProperties\": false,\n      \"required\": [\"signal\", \"item\", \"rule\"],\n      \"properties\": {\n        \"signal\": {\n          \"description\": \"The signal joined, `<key>#1`.\",\n          \"type\": \"string\",\n          \"minLength\": 1\n        },\n        \"item\": {\n          \"description\": \"The item it joined.\",\n          \"$ref\": \"shared.schema.json#/$defs/item\"\n        },\n        \"rule\": {\n          \"description\": \"The rule that joined it.\",\n          \"$ref\": \"shared.schema.json#/$defs/rule\"\n        }\n      }\n    },\n    \"records\": {\n      \"$ref\": \"shared.schema.json#/$defs/records\"\n    }\n  },\n  \"examples\": [\n    {\n      \"key\": \"release/github/boomdrivedev/sluice/0.97.0\",\n      \"host\": \"deneb\",\n      \"at\": \"2026-11-19T10:03:00Z\",\n      \"adapter\": null,\n      \"join\": null,\n      \"records\": [\n        {\n          \"place\": \"inbox/captures/release/github/boomdrivedev/sluice/0.97.0/capture.rec\",\n          \"text\": \"key: release/github/boomdrivedev/sluice/0.97.0\\nsource: release\\nevent_at: 2026-11-19T09:58:00Z\\ntaken_at: 2026-11-19T10:03:00Z\\ntaken_by: deneb\\n\"\n        },\n        {\n          \"place\": \"inbox/captures/release/github/boomdrivedev/sluice/0.97.0/signals.rec\",\n          \"text\": \"signal: release/github/boomdrivedev/sluice/0.97.0#1\\nkind: ask\\nasserted_by: boomdrivedev/sluice\\nassertion: sluice 0.97.0 is released; the repository pins 0.95.1.\\n\"\n        }\n      ]\n    },\n    {\n      \"key\": \"release/github/boomdrivedev/sluice/0.97.0\",\n      \"host\": \"vega\",\n      \"at\": \"2026-11-19T10:04:00Z\",\n      \"adapter\": \"releases\",\n      \"join\": {\n        \"signal\": \"release/github/boomdrivedev/sluice/0.97.0#1\",\n        \"item\": \"family-20261119T101000Z\",\n        \"rule\": \"family\"\n      },\n      \"records\": [\n        {\n          \"place\": \"inbox/captures/release/github/boomdrivedev/sluice/0.97.0/capture.rec\",\n          \"text\": \"key: release/github/boomdrivedev/sluice/0.97.0\\nsource: release\\nevent_at: 2026-11-19T09:58:00Z\\ntaken_at: 2026-11-19T10:03:00Z\\ntaken_by: deneb\\n\"\n        },\n        {\n          \"place\": \"inbox/captures/release/github/boomdrivedev/sluice/0.97.0/signals.rec\",\n          \"text\": \"signal: release/github/boomdrivedev/sluice/0.97.0#1\\nkind: ask\\nasserted_by: boomdrivedev/sluice\\nassertion: sluice 0.97.0 is released; the repository pins 0.95.1.\\n\"\n        },\n        {\n          \"place\": \"inbox/moves/moves.rec\",\n          \"text\": \"signal: release/github/boomdrivedev/sluice/0.97.0#1\\nby: rule:family\\nat: 2026-11-19T10:03:00Z\\noutcome: join family-20261119T101000Z\\n\"\n        },\n        {\n          \"place\": \"inbox/items/family-20261119T101000Z/item.rec\",\n          \"text\": \"name: family-20261119T101000Z\\nrule: family\\npriority: normal\\nnamed_by: rule:family\\nnamed_at: 2026-11-19T10:03:00Z\\n\"\n        }\n      ]\n    }\n  ]\n}\n",
        ),
        (
            "CapturesImported",
            "{\n  \"$schema\": \"https://json-schema.org/draft/2020-12/schema\",\n  \"title\": \"Captures imported\",\n  \"description\": \"Captures were imported into the inbox by weir's import, with their signals and moves, in one write.\",\n  \"x-permission\": \"millpond.import\",\n  \"type\": \"object\",\n  \"additionalProperties\": false,\n  \"required\": [\"keys\", \"host\", \"at\", \"records\"],\n  \"properties\": {\n    \"keys\": {\n      \"description\": \"The key of each capture imported.\",\n      \"type\": \"array\",\n      \"minItems\": 1,\n      \"items\": {\n        \"$ref\": \"shared.schema.json#/$defs/key\"\n      }\n    },\n    \"host\": {\n      \"$ref\": \"shared.schema.json#/$defs/host\"\n    },\n    \"at\": {\n      \"$ref\": \"shared.schema.json#/$defs/at\"\n    },\n    \"records\": {\n      \"$ref\": \"shared.schema.json#/$defs/records\"\n    }\n  },\n  \"examples\": [\n    {\n      \"keys\": [\"release/github/boomdrivedev/sluice/0.97.0\"],\n      \"host\": \"deneb\",\n      \"at\": \"2026-11-19T10:03:00Z\",\n      \"records\": [\n        {\n          \"place\": \"inbox/captures/release/github/boomdrivedev/sluice/0.97.0/capture.rec\",\n          \"text\": \"key: release/github/boomdrivedev/sluice/0.97.0\\nsource: release\\nevent_at: 2026-11-19T09:58:00Z\\ntaken_at: 2026-11-19T10:03:00Z\\ntaken_by: deneb\\n\"\n        },\n        {\n          \"place\": \"inbox/captures/release/github/boomdrivedev/sluice/0.97.0/signals.rec\",\n          \"text\": \"signal: release/github/boomdrivedev/sluice/0.97.0#1\\nkind: ask\\nasserted_by: boomdrivedev/sluice\\nassertion: sluice 0.97.0 is released; the repository pins 0.95.1.\\n\"\n        }\n      ]\n    }\n  ]\n}\n",
        ),
        (
            "ItemClosed",
            "{\n  \"$schema\": \"https://json-schema.org/draft/2020-12/schema\",\n  \"title\": \"A rule's item closed\",\n  \"description\": \"A rule's item was closed at its window, with its brief of its signals' excerpts.\",\n  \"x-permission\": \"millpond.close\",\n  \"type\": \"object\",\n  \"additionalProperties\": false,\n  \"required\": [\"item\", \"rule\", \"host\", \"at\", \"records\"],\n  \"properties\": {\n    \"item\": {\n      \"description\": \"The item closed.\",\n      \"$ref\": \"shared.schema.json#/$defs/item\"\n    },\n    \"rule\": {\n      \"description\": \"The rule the item is of.\",\n      \"$ref\": \"shared.schema.json#/$defs/rule\"\n    },\n    \"host\": {\n      \"$ref\": \"shared.schema.json#/$defs/host\"\n    },\n    \"at\": {\n      \"description\": \"When the item was closed, its record's `closed_at`.\",\n      \"$ref\": \"shared.schema.json#/$defs/at\"\n    },\n    \"records\": {\n      \"$ref\": \"shared.schema.json#/$defs/records\"\n    }\n  },\n  \"examples\": [\n    {\n      \"item\": \"family-20261119T101000Z\",\n      \"rule\": \"family\",\n      \"host\": \"deneb\",\n      \"at\": \"2026-11-19T10:10:30Z\",\n      \"records\": [\n        {\n          \"place\": \"inbox/items/family-20261119T101000Z/item.rec\",\n          \"text\": \"name: family-20261119T101000Z\\nrule: family\\npriority: normal\\nnamed_by: rule:family\\nnamed_at: 2026-11-19T10:03:00Z\\nclosed_at: 2026-11-19T10:10:30Z\\n\"\n        },\n        {\n          \"place\": \"inbox/items/family-20261119T101000Z/brief.md\",\n          \"text\": \"## sluice v0.97.0\\n\\n- what changed\\n\"\n        }\n      ]\n    }\n  ]\n}\n",
        ),
        (
            "ItemSent",
            "{\n  \"$schema\": \"https://json-schema.org/draft/2020-12/schema\",\n  \"title\": \"An item sent\",\n  \"description\": \"An item was sent to its target, once flume launched the place that holds its brief.\",\n  \"x-permission\": \"millpond.send\",\n  \"type\": \"object\",\n  \"additionalProperties\": false,\n  \"required\": [\"item\", \"send\", \"target\", \"host\", \"at\", \"records\"],\n  \"properties\": {\n    \"item\": {\n      \"description\": \"The item sent.\",\n      \"$ref\": \"shared.schema.json#/$defs/item\"\n    },\n    \"send\": {\n      \"description\": \"The send's number on the item.\",\n      \"$ref\": \"shared.schema.json#/$defs/send\"\n    },\n    \"target\": {\n      \"description\": \"The send's target, `place:<kind>:<name>:<repository>`.\",\n      \"type\": \"string\",\n      \"minLength\": 1\n    },\n    \"host\": {\n      \"$ref\": \"shared.schema.json#/$defs/host\"\n    },\n    \"at\": {\n      \"$ref\": \"shared.schema.json#/$defs/at\"\n    },\n    \"records\": {\n      \"$ref\": \"shared.schema.json#/$defs/records\"\n    }\n  },\n  \"examples\": [\n    {\n      \"item\": \"family-20261119T101000Z\",\n      \"send\": 1,\n      \"target\": \"place:boomdrive-update:family-20261119T101000Z--1:~/Code/boomdrive\",\n      \"host\": \"deneb\",\n      \"at\": \"2026-11-19T10:10:31Z\",\n      \"records\": [\n        {\n          \"place\": \"inbox/items/family-20261119T101000Z/sends.rec\",\n          \"text\": \"target: place:boomdrive-update:family-20261119T101000Z--1:~/Code/boomdrive\\nsent_at: 2026-11-19T10:10:31Z\\noutcome: open\\n\"\n        }\n      ]\n    }\n  ]\n}\n",
        ),
        (
            "SendLanded",
            "{\n  \"$schema\": \"https://json-schema.org/draft/2020-12/schema\",\n  \"title\": \"A send's landing\",\n  \"description\": \"A send's place landed its work, as sluice's record of the place's branch says.\",\n  \"x-permission\": \"millpond.land\",\n  \"type\": \"object\",\n  \"additionalProperties\": false,\n  \"required\": [\"item\", \"send\", \"branch\", \"revision\", \"host\", \"at\", \"records\"],\n  \"properties\": {\n    \"item\": {\n      \"description\": \"The item whose send landed.\",\n      \"$ref\": \"shared.schema.json#/$defs/item\"\n    },\n    \"send\": {\n      \"description\": \"The send's number on the item.\",\n      \"$ref\": \"shared.schema.json#/$defs/send\"\n    },\n    \"branch\": {\n      \"description\": \"The branch the place's work landed onto.\",\n      \"type\": \"string\",\n      \"minLength\": 1\n    },\n    \"revision\": {\n      \"description\": \"The landing's revision, as sluice recorded it.\",\n      \"type\": \"string\",\n      \"minLength\": 1\n    },\n    \"host\": {\n      \"$ref\": \"shared.schema.json#/$defs/host\"\n    },\n    \"at\": {\n      \"$ref\": \"shared.schema.json#/$defs/at\"\n    },\n    \"records\": {\n      \"$ref\": \"shared.schema.json#/$defs/records\"\n    }\n  },\n  \"examples\": [\n    {\n      \"item\": \"family-20261119T101000Z\",\n      \"send\": 1,\n      \"branch\": \"main\",\n      \"revision\": \"abc1234\",\n      \"host\": \"deneb\",\n      \"at\": \"2026-11-19T11:00:00Z\",\n      \"records\": [\n        {\n          \"place\": \"inbox/items/family-20261119T101000Z/sends.rec\",\n          \"text\": \"target: place:boomdrive-update:family-20261119T101000Z--1:~/Code/boomdrive\\nsent_at: 2026-11-19T10:10:31Z\\noutcome: landing main abc1234\\n\"\n        }\n      ]\n    }\n  ]\n}\n",
        ),
        (
            "SendRead",
            "{\n  \"$schema\": \"https://json-schema.org/draft/2020-12/schema\",\n  \"title\": \"A send of Boom's read\",\n  \"description\": \"A send of the notes a person wrote in Boom was read after millpond's position for the drive, its notes whose version no elaboration made taken as captures in the same write and each other note left to flume; its entry is millpond's new position.\",\n  \"x-permission\": \"millpond.take\",\n  \"type\": \"object\",\n  \"additionalProperties\": false,\n  \"required\": [\"entry\", \"person\", \"host\", \"at\", \"keys\", \"left\"],\n  \"properties\": {\n    \"entry\": {\n      \"description\": \"The send's entry in Boom's log, from 1.\",\n      \"type\": \"integer\",\n      \"minimum\": 1,\n      \"maximum\": 9007199254740991\n    },\n    \"person\": {\n      \"description\": \"The person who sent the notes, as Boom names them.\",\n      \"type\": \"string\",\n      \"minLength\": 1\n    },\n    \"host\": {\n      \"$ref\": \"shared.schema.json#/$defs/host\"\n    },\n    \"at\": {\n      \"$ref\": \"shared.schema.json#/$defs/at\"\n    },\n    \"keys\": {\n      \"description\": \"The key of each capture taken for a note of the send, in the send's order.\",\n      \"type\": \"array\",\n      \"items\": {\n        \"$ref\": \"shared.schema.json#/$defs/key\"\n      }\n    },\n    \"left\": {\n      \"description\": \"The name of each note of the send whose version an elaboration made, left to flume, in the send's order.\",\n      \"type\": \"array\",\n      \"items\": {\n        \"description\": \"A note, by its name in Boom.\",\n        \"type\": \"string\",\n        \"minLength\": 1\n      }\n    }\n  },\n  \"examples\": [\n    {\n      \"entry\": 42,\n      \"person\": \"chuck\",\n      \"host\": \"deneb\",\n      \"at\": \"2026-12-09T12:00:00Z\",\n      \"keys\": [\"note/capture-design/3f0c2a9b71de\"],\n      \"left\": [\"9a7e5c3b1d20\"]\n    }\n  ]\n}\n",
        ),
        (
            "SettingsSet",
            "{\n  \"$schema\": \"https://json-schema.org/draft/2020-12/schema\",\n  \"title\": \"The settings set\",\n  \"description\": \"A person recorded the inbox's settings whole; the newest stands.\",\n  \"x-permission\": \"millpond.settings\",\n  \"type\": \"object\",\n  \"additionalProperties\": false,\n  \"required\": [\"text\", \"host\", \"at\"],\n  \"properties\": {\n    \"text\": {\n      \"description\": \"The settings' text whole, as recorded.\",\n      \"type\": \"string\"\n    },\n    \"host\": {\n      \"$ref\": \"shared.schema.json#/$defs/host\"\n    },\n    \"at\": {\n      \"$ref\": \"shared.schema.json#/$defs/at\"\n    }\n  },\n  \"examples\": [\n    {\n      \"text\": \"limit = 4096\\n\",\n      \"host\": \"deneb\",\n      \"at\": \"2026-11-19T09:00:00Z\"\n    }\n  ]\n}\n",
        ),
    ],
};
