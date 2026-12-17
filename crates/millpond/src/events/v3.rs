// Written by `weir schema gen` from version 3 of the store's schema. Do not edit it by hand.
#![allow(clippy::all, clippy::pedantic, clippy::nursery, missing_docs)]
///An adapter, by the name its declaration gives it.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
#[serde(transparent)]
pub struct Adapter(pub ::std::string::String);
impl ::std::ops::Deref for Adapter {
    type Target = ::std::string::String;
    fn deref(&self) -> &::std::string::String {
        &self.0
    }
}
impl ::std::convert::From<Adapter> for ::std::string::String {
    fn from(value: Adapter) -> Self {
        value.0
    }
}
impl ::std::convert::From<::std::string::String> for Adapter {
    fn from(value: ::std::string::String) -> Self {
        Self(value)
    }
}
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
///A reader read one capture that waited unread, and weir wrote the reading in one write: the capture's signals, numbered from 1 in the order the reader gave them, or, for a reading of none, weir's one line that marks the capture read.
#[derive(
    ::livestore_schema::Event,
    ::serde::Deserialize,
    ::serde::Serialize,
    Clone,
    Debug
)]
#[event(name = "v3.CaptureRead")]
#[serde(deny_unknown_fields)]
pub struct CaptureRead {
    pub at: At,
    pub host: Host,
    ///The key of the capture read.
    pub key: Key,
    ///The records weir formed for the reading: the capture's `signals.rec`, whole, holding its signals in `weir-signal/1` records, or the one line `# weir-signal/1: read, no signals` for a reading of none.
    pub records: Records,
}
///A complete run of an adapter offered a cursor, and the adapter's cursor for the drive moved to the last cursor the run offered. millpond writes it after the events of the captures the run took, and writes none for a run that failed or offered no cursor. An adapter's cursor for the drive is the `cursor` of its newest `v3.CursorMoved` in the store's order, or none where the store holds none.
#[derive(
    ::livestore_schema::Event,
    ::serde::Deserialize,
    ::serde::Serialize,
    Clone,
    Debug
)]
#[event(name = "v3.CursorMoved")]
#[serde(deny_unknown_fields)]
pub struct CursorMoved {
    pub adapter: Adapter,
    pub at: At,
    ///The last cursor the run offered, kept as the adapter wrote it and never read for meaning.
    pub cursor: ::std::string::String,
    pub host: Host,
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
impl ::livestore_schema::SchemaType for Adapter {
    fn schema() -> ::livestore_schema::ValueSchema {
        <::std::string::String as ::livestore_schema::SchemaType>::schema()
    }
}
impl ::livestore_schema::SchemaType for At {
    fn schema() -> ::livestore_schema::ValueSchema {
        <::std::string::String as ::livestore_schema::SchemaType>::schema()
    }
}
impl ::livestore_schema::SchemaType for Host {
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
/// The text of each file of the version, as the schema's folder
/// holds it.
pub const SCHEMA: ::weir_instance::Version<'static> = ::weir_instance::Version {
    number: 3,
    shared: ::std::option::Option::Some(
        "{\n  \"$schema\": \"https://json-schema.org/draft/2020-12/schema\",\n  \"$comment\": \"What version 3's events share: an adapter, the host that made the act, when it was made, a capture's key, and an inbox's records by their place.\",\n  \"$defs\": {\n    \"adapter\": {\n      \"description\": \"An adapter, by the name its declaration gives it.\",\n      \"type\": \"string\",\n      \"minLength\": 1\n    },\n    \"host\": {\n      \"description\": \"The host that made the act, by its name as the host's configuration gives it, else its short hostname.\",\n      \"type\": \"string\",\n      \"minLength\": 1\n    },\n    \"at\": {\n      \"description\": \"When the act was made.\",\n      \"type\": \"string\",\n      \"format\": \"date-time\"\n    },\n    \"key\": {\n      \"description\": \"A capture's key, as weir's capture contract gives it.\",\n      \"type\": \"string\",\n      \"minLength\": 1\n    },\n    \"records\": {\n      \"description\": \"The records weir formed for the act, in weir's text, each by its place under `inbox/`: the records added after the place's text where weir appends there, and the place's whole text elsewhere.\",\n      \"type\": \"array\",\n      \"items\": {\n        \"description\": \"One place's records.\",\n        \"type\": \"object\",\n        \"additionalProperties\": false,\n        \"required\": [\"place\", \"text\"],\n        \"properties\": {\n          \"place\": {\n            \"description\": \"The place's path, under `inbox/`, as weir's layout gives it.\",\n            \"type\": \"string\",\n            \"pattern\": \"^inbox/.+\"\n          },\n          \"text\": {\n            \"description\": \"The place's records, in weir's text.\",\n            \"type\": \"string\"\n          }\n        }\n      }\n    }\n  }\n}\n",
    ),
    files: &[
        (
            "CaptureRead",
            "{\n  \"$schema\": \"https://json-schema.org/draft/2020-12/schema\",\n  \"title\": \"A capture read\",\n  \"description\": \"A reader read one capture that waited unread, and weir wrote the reading in one write: the capture's signals, numbered from 1 in the order the reader gave them, or, for a reading of none, weir's one line that marks the capture read.\",\n  \"x-permission\": \"millpond.reading\",\n  \"type\": \"object\",\n  \"additionalProperties\": false,\n  \"required\": [\"key\", \"host\", \"at\", \"records\"],\n  \"properties\": {\n    \"key\": {\n      \"description\": \"The key of the capture read.\",\n      \"$ref\": \"shared.schema.json#/$defs/key\"\n    },\n    \"host\": {\n      \"$ref\": \"shared.schema.json#/$defs/host\"\n    },\n    \"at\": {\n      \"$ref\": \"shared.schema.json#/$defs/at\"\n    },\n    \"records\": {\n      \"description\": \"The records weir formed for the reading: the capture's `signals.rec`, whole, holding its signals in `weir-signal/1` records, or the one line `# weir-signal/1: read, no signals` for a reading of none.\",\n      \"$ref\": \"shared.schema.json#/$defs/records\"\n    }\n  },\n  \"examples\": [\n    {\n      \"key\": \"meeting/wispr/8f2c41d9\",\n      \"host\": \"deneb\",\n      \"at\": \"2026-12-11T17:20:00Z\",\n      \"records\": [\n        {\n          \"place\": \"inbox/captures/meeting/wispr/8f2c41d9/signals.rec\",\n          \"text\": \"format: weir-signal/1\\nsignal: meeting/wispr/8f2c41d9#1\\nkind: commitment\\nasserted_by: Dana Okafor\\nassertion: Dana sends the revised rollout plan to the team by Friday.\\nsubjects: rollout\\nexcerpt: I'll send the revised rollout plan to everyone by Friday.\\nposition: 8f2c41d9/turns.txt:14\\n\\nformat: weir-signal/1\\nsignal: meeting/wispr/8f2c41d9#2\\nkind: question\\nasserted_by: Lee Marsh\\nassertion: Lee asks whether staging takes the new schema before production does.\\nsubjects: staging\\nsubjects: schema\\nexcerpt: Does staging get the new schema before production does?\\nposition: 8f2c41d9/turns.txt:22\\n\"\n        }\n      ]\n    },\n    {\n      \"key\": \"meeting/wispr/b71e0a35\",\n      \"host\": \"vega\",\n      \"at\": \"2026-12-11T18:05:00Z\",\n      \"records\": [\n        {\n          \"place\": \"inbox/captures/meeting/wispr/b71e0a35/signals.rec\",\n          \"text\": \"# weir-signal/1: read, no signals\\n\"\n        }\n      ]\n    }\n  ]\n}\n",
        ),
        (
            "CursorMoved",
            "{\n  \"$schema\": \"https://json-schema.org/draft/2020-12/schema\",\n  \"title\": \"An adapter's cursor moved\",\n  \"description\": \"A complete run of an adapter offered a cursor, and the adapter's cursor for the drive moved to the last cursor the run offered. millpond writes it after the events of the captures the run took, and writes none for a run that failed or offered no cursor. An adapter's cursor for the drive is the `cursor` of its newest `v3.CursorMoved` in the store's order, or none where the store holds none.\",\n  \"x-permission\": \"millpond.take\",\n  \"type\": \"object\",\n  \"additionalProperties\": false,\n  \"required\": [\"adapter\", \"cursor\", \"host\", \"at\"],\n  \"properties\": {\n    \"adapter\": {\n      \"$ref\": \"shared.schema.json#/$defs/adapter\"\n    },\n    \"cursor\": {\n      \"description\": \"The last cursor the run offered, kept as the adapter wrote it and never read for meaning.\",\n      \"type\": \"string\"\n    },\n    \"host\": {\n      \"$ref\": \"shared.schema.json#/$defs/host\"\n    },\n    \"at\": {\n      \"$ref\": \"shared.schema.json#/$defs/at\"\n    }\n  },\n  \"examples\": [\n    {\n      \"adapter\": \"releases\",\n      \"cursor\": \"2026-11-19T10:00:00Z\",\n      \"host\": \"vega\",\n      \"at\": \"2026-11-19T10:05:00Z\"\n    },\n    {\n      \"adapter\": \"releases\",\n      \"cursor\": \"page=3&since=2026-11-20\",\n      \"host\": \"deneb\",\n      \"at\": \"2026-11-20T10:05:00Z\"\n    }\n  ]\n}\n",
        ),
    ],
};
