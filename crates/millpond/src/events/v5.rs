// Written by `weir schema gen` from version 5 of the store's schema. Do not edit it by hand.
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
///A member offered words to the drive's inbox, from the palette or from their agent through the cloud's MCP server. The cloud writes it for the member by millpond's store's own method, under the member's own permission, keyed by its delivery, and no client's push of it is taken. A host's intake takes the offer as a capture keyed `<surface>/<delivery>`, with one signal of kind ask asserted by the member. The offer starts no work.
#[derive(
    ::livestore_schema::Event,
    ::serde::Deserialize,
    ::serde::Serialize,
    Clone,
    Debug
)]
#[event(name = "v5.CaptureOffered")]
#[serde(deny_unknown_fields)]
pub struct CaptureOffered {
    pub at: At,
    ///The client's name as the member's token names it, for `mcp`, and null for `palette`.
    #[serde(deserialize_with = "::std::option::Option::deserialize")]
    pub client: ::std::option::Option<::std::string::String>,
    ///The delivery that carried the offer, by which a second delivery of it writes nothing more.
    pub delivery: Delivery,
    ///The member who offered the words, and the event's maker.
    pub member: Member,
    ///Whether the member marked the words as a new intent. Curation proposes a marked capture as a new intent. The mark is a fact of the offer, never read from the words.
    pub new_intent: bool,
    ///Where the member offered the words: the drive's palette, or their agent through the cloud's MCP server.
    pub surface: CaptureOfferedSurface,
    ///The words offered, whole.
    pub words: Words,
}
///Where the member offered the words: the drive's palette, or their agent through the cloud's MCP server.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub enum CaptureOfferedSurface {
    #[serde(rename = "palette")]
    Palette,
    #[serde(rename = "mcp")]
    Mcp,
}
///A capture was taken into the inbox by a run of an adapter or by the intake, in one write with its own signal and its rule's move or wait. millpond writes it in place of `v1.CaptureTaken`, and keeps a rule's wait until a capture answers it. A capture that answers a wait has no own signal, and its rule's join or wait is of the signal that waits.
#[derive(
    ::livestore_schema::Event,
    ::serde::Deserialize,
    ::serde::Serialize,
    Clone,
    Debug
)]
#[event(name = "v5.CaptureTaken")]
#[serde(deny_unknown_fields)]
pub struct CaptureTaken {
    ///The adapter whose run offered the capture, or null where the intake took it.
    #[serde(deserialize_with = "::std::option::Option::deserialize")]
    pub adapter: ::std::option::Option<::std::string::String>,
    ///The wait that the capture answers, as its record's `wait_rule` and `wait_signal` name it, or null where it answers none.
    #[serde(deserialize_with = "::std::option::Option::deserialize")]
    pub answers: ::std::option::Option<CaptureTakenAnswers>,
    pub at: At,
    pub host: Host,
    ///The move by which the capture's rule joined a signal to the rule's item, or null where no rule joined one.
    #[serde(deserialize_with = "::std::option::Option::deserialize")]
    pub join: ::std::option::Option<CaptureTakenJoin>,
    ///The capture's key.
    pub key: Key,
    ///The records weir formed for the take, in weir's text, each by its place under `inbox/`. The capture's record, its `capture.rec`, is `weir-capture/2`: with a `soak` field for each soak its offer stated, and, for a capture that answers a wait, its `wait_rule` and `wait_signal`.
    pub records: Records,
    ///The rule's wait that the take handed in place of its move, which millpond keeps until a capture answers it, or null where no rule waits.
    #[serde(deserialize_with = "::std::option::Option::deserialize")]
    pub wait: ::std::option::Option<CaptureTakenWait>,
}
///The wait that the capture answers, as its record's `wait_rule` and `wait_signal` name it, or null where it answers none.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
#[serde(deny_unknown_fields)]
pub struct CaptureTakenAnswers {
    ///The rule that waits, the record's `wait_rule`.
    pub rule: Rule,
    ///The signal that waits, the record's `wait_signal`.
    pub signal: ::std::string::String,
}
///The move by which the capture's rule joined a signal to the rule's item, or null where no rule joined one.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
#[serde(deny_unknown_fields)]
pub struct CaptureTakenJoin {
    ///The item it joined.
    pub item: Item,
    ///The rule that joined it.
    pub rule: Rule,
    ///The signal joined: the capture's own, `<key>#1`, or, for a capture that answers a wait, the signal that waits.
    pub signal: ::std::string::String,
}
///The rule's wait that the take handed in place of its move, which millpond keeps until a capture answers it, or null where no rule waits.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
#[serde(deny_unknown_fields)]
pub struct CaptureTakenWait {
    ///The rule that waits.
    pub rule: Rule,
    ///The signal that waits: the capture's own, `<key>#1`, or, for a capture that answers a wait, the signal that waited on it.
    pub signal: ::std::string::String,
    ///The instant the rule's match holds at, in RFC 3339 in UTC.
    pub until: ::std::string::String,
}
///The delivery that carried an offer: `dlv-` and the first 32 hexadecimal digits of the SHA-256 digest of the drive, the member and the caller's request, so that one delivery makes one offer.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
#[serde(transparent)]
pub struct Delivery(pub ::std::string::String);
impl ::std::ops::Deref for Delivery {
    type Target = ::std::string::String;
    fn deref(&self) -> &::std::string::String {
        &self.0
    }
}
impl ::std::convert::From<Delivery> for ::std::string::String {
    fn from(value: Delivery) -> Self {
        value.0
    }
}
impl ::std::convert::From<::std::string::String> for Delivery {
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
///The member's id.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
#[serde(transparent)]
pub struct Member(pub ::std::string::String);
impl ::std::ops::Deref for Member {
    type Target = ::std::string::String;
    fn deref(&self) -> &::std::string::String {
        &self.0
    }
}
impl ::std::convert::From<Member> for ::std::string::String {
    fn from(value: Member) -> Self {
        value.0
    }
}
impl ::std::convert::From<::std::string::String> for Member {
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
///The member's words, whole, as they offered them: 1 to 16,384 code points, one of them not white space.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
#[serde(transparent)]
pub struct Words(pub ::std::string::String);
impl ::std::ops::Deref for Words {
    type Target = ::std::string::String;
    fn deref(&self) -> &::std::string::String {
        &self.0
    }
}
impl ::std::convert::From<Words> for ::std::string::String {
    fn from(value: Words) -> Self {
        value.0
    }
}
impl ::std::convert::From<::std::string::String> for Words {
    fn from(value: ::std::string::String) -> Self {
        Self(value)
    }
}
impl ::livestore_schema::SchemaType for At {
    fn schema() -> ::livestore_schema::ValueSchema {
        <::std::string::String as ::livestore_schema::SchemaType>::schema()
    }
}
impl ::livestore_schema::SchemaType for CaptureOfferedSurface {
    fn schema() -> ::livestore_schema::ValueSchema {
        ::livestore_schema::value_schema::literals(["palette", "mcp"])
    }
}
impl ::livestore_schema::SchemaType for CaptureTakenAnswers {
    fn schema() -> ::livestore_schema::ValueSchema {
        ::livestore_schema::value_schema::struct_([
            ("rule", <Rule as ::livestore_schema::SchemaType>::schema()),
            (
                "signal",
                <::std::string::String as ::livestore_schema::SchemaType>::schema(),
            ),
        ])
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
impl ::livestore_schema::SchemaType for CaptureTakenWait {
    fn schema() -> ::livestore_schema::ValueSchema {
        ::livestore_schema::value_schema::struct_([
            ("rule", <Rule as ::livestore_schema::SchemaType>::schema()),
            (
                "signal",
                <::std::string::String as ::livestore_schema::SchemaType>::schema(),
            ),
            (
                "until",
                <::std::string::String as ::livestore_schema::SchemaType>::schema(),
            ),
        ])
    }
}
impl ::livestore_schema::SchemaType for Delivery {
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
impl ::livestore_schema::SchemaType for Key {
    fn schema() -> ::livestore_schema::ValueSchema {
        <::std::string::String as ::livestore_schema::SchemaType>::schema()
    }
}
impl ::livestore_schema::SchemaType for Member {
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
impl ::livestore_schema::SchemaType for Words {
    fn schema() -> ::livestore_schema::ValueSchema {
        <::std::string::String as ::livestore_schema::SchemaType>::schema()
    }
}
/// The text of each file of the version, as the schema's folder
/// holds it.
pub const SCHEMA: ::weir_instance::Version<'static> = ::weir_instance::Version {
    number: 5,
    shared: ::std::option::Option::Some(
        "{\n  \"$schema\": \"https://json-schema.org/draft/2020-12/schema\",\n  \"$comment\": \"What version 5's two events, a capture taken and a capture offered, share: the host that made the act, when it was made, a capture's key, an item's name, a rule's name and an inbox's records by their place for the take; an offer's delivery, the member who offered it and their words for the offer.\",\n  \"$defs\": {\n    \"host\": {\n      \"description\": \"The host that made the act, by its name as the host's configuration gives it, else its short hostname.\",\n      \"type\": \"string\",\n      \"minLength\": 1\n    },\n    \"at\": {\n      \"description\": \"When the act was made.\",\n      \"type\": \"string\",\n      \"format\": \"date-time\"\n    },\n    \"key\": {\n      \"description\": \"A capture's key, as weir's capture contract gives it.\",\n      \"type\": \"string\",\n      \"minLength\": 1\n    },\n    \"item\": {\n      \"description\": \"An item, by its name.\",\n      \"type\": \"string\",\n      \"minLength\": 1\n    },\n    \"rule\": {\n      \"description\": \"A rule of the keeper's policy, by its name.\",\n      \"type\": \"string\",\n      \"minLength\": 1\n    },\n    \"records\": {\n      \"description\": \"The records weir formed for the act, in weir's text, each by its place under `inbox/`: the records added after the place's text where weir appends there, and the place's whole text elsewhere.\",\n      \"type\": \"array\",\n      \"items\": {\n        \"description\": \"One place's records.\",\n        \"type\": \"object\",\n        \"additionalProperties\": false,\n        \"required\": [\"place\", \"text\"],\n        \"properties\": {\n          \"place\": {\n            \"description\": \"The place's path, under `inbox/`, as weir's layout gives it.\",\n            \"type\": \"string\",\n            \"pattern\": \"^inbox/.+\"\n          },\n          \"text\": {\n            \"description\": \"The place's records, in weir's text.\",\n            \"type\": \"string\"\n          }\n        }\n      }\n    },\n    \"delivery\": {\n      \"description\": \"The delivery that carried an offer: `dlv-` and the first 32 hexadecimal digits of the SHA-256 digest of the drive, the member and the caller's request, so that one delivery makes one offer.\",\n      \"type\": \"string\",\n      \"pattern\": \"^dlv-[0-9a-f]{32}$\"\n    },\n    \"member\": {\n      \"description\": \"The member's id.\",\n      \"type\": \"string\",\n      \"minLength\": 1,\n      \"maxLength\": 200\n    },\n    \"words\": {\n      \"description\": \"The member's words, whole, as they offered them: 1 to 16,384 code points, one of them not white space.\",\n      \"type\": \"string\",\n      \"minLength\": 1,\n      \"maxLength\": 16384,\n      \"pattern\": \"\\\\S\"\n    }\n  }\n}\n",
    ),
    files: &[
        (
            "CaptureOffered",
            "{\n  \"$schema\": \"https://json-schema.org/draft/2020-12/schema\",\n  \"title\": \"A capture offered\",\n  \"description\": \"A member offered words to the drive's inbox, from the palette or from their agent through the cloud's MCP server. The cloud writes it for the member by millpond's store's own method, under the member's own permission, keyed by its delivery, and no client's push of it is taken. A host's intake takes the offer as a capture keyed `<surface>/<delivery>`, with one signal of kind ask asserted by the member. The offer starts no work.\",\n  \"x-permission\": \"boomdrive.capture.write\",\n  \"type\": \"object\",\n  \"additionalProperties\": false,\n  \"required\": [\"delivery\", \"member\", \"surface\", \"client\", \"words\", \"new_intent\", \"at\"],\n  \"properties\": {\n    \"delivery\": {\n      \"description\": \"The delivery that carried the offer, by which a second delivery of it writes nothing more.\",\n      \"$ref\": \"shared.schema.json#/$defs/delivery\"\n    },\n    \"member\": {\n      \"description\": \"The member who offered the words, and the event's maker.\",\n      \"$ref\": \"shared.schema.json#/$defs/member\"\n    },\n    \"surface\": {\n      \"description\": \"Where the member offered the words: the drive's palette, or their agent through the cloud's MCP server.\",\n      \"type\": \"string\",\n      \"enum\": [\"palette\", \"mcp\"]\n    },\n    \"client\": {\n      \"description\": \"The client's name as the member's token names it, for `mcp`, and null for `palette`.\",\n      \"type\": [\"string\", \"null\"],\n      \"minLength\": 1,\n      \"maxLength\": 200\n    },\n    \"words\": {\n      \"description\": \"The words offered, whole.\",\n      \"$ref\": \"shared.schema.json#/$defs/words\"\n    },\n    \"new_intent\": {\n      \"description\": \"Whether the member marked the words as a new intent. Curation proposes a marked capture as a new intent. The mark is a fact of the offer, never read from the words.\",\n      \"type\": \"boolean\"\n    },\n    \"at\": {\n      \"$ref\": \"shared.schema.json#/$defs/at\"\n    }\n  },\n  \"examples\": [\n    {\n      \"delivery\": \"dlv-3f9c2a7e5b1d4c8a9e0f6b2d7a4c1e85\",\n      \"member\": \"member-7f3a\",\n      \"surface\": \"palette\",\n      \"client\": null,\n      \"words\": \"Globex asked whether exports can run nightly\",\n      \"new_intent\": false,\n      \"at\": \"2026-12-15T09:00:00Z\"\n    },\n    {\n      \"delivery\": \"dlv-8b2e4d6f0a1c3e5b7d9f2a4c6e8b0d13\",\n      \"member\": \"member-7f3a\",\n      \"surface\": \"mcp\",\n      \"client\": \"Claude Code\",\n      \"words\": \"Globex wants orders exported as CSV\",\n      \"new_intent\": true,\n      \"at\": \"2026-12-15T09:05:00Z\"\n    }\n  ]\n}\n",
        ),
        (
            "CaptureTaken",
            "{\n  \"$schema\": \"https://json-schema.org/draft/2020-12/schema\",\n  \"title\": \"A capture taken\",\n  \"description\": \"A capture was taken into the inbox by a run of an adapter or by the intake, in one write with its own signal and its rule's move or wait. millpond writes it in place of `v1.CaptureTaken`, and keeps a rule's wait until a capture answers it. A capture that answers a wait has no own signal, and its rule's join or wait is of the signal that waits.\",\n  \"x-permission\": \"millpond.take\",\n  \"type\": \"object\",\n  \"additionalProperties\": false,\n  \"required\": [\"key\", \"host\", \"at\", \"adapter\", \"join\", \"wait\", \"answers\", \"records\"],\n  \"properties\": {\n    \"key\": {\n      \"description\": \"The capture's key.\",\n      \"$ref\": \"shared.schema.json#/$defs/key\"\n    },\n    \"host\": {\n      \"$ref\": \"shared.schema.json#/$defs/host\"\n    },\n    \"at\": {\n      \"$ref\": \"shared.schema.json#/$defs/at\"\n    },\n    \"adapter\": {\n      \"description\": \"The adapter whose run offered the capture, or null where the intake took it.\",\n      \"type\": [\"string\", \"null\"],\n      \"minLength\": 1\n    },\n    \"join\": {\n      \"description\": \"The move by which the capture's rule joined a signal to the rule's item, or null where no rule joined one.\",\n      \"type\": [\"object\", \"null\"],\n      \"additionalProperties\": false,\n      \"required\": [\"signal\", \"item\", \"rule\"],\n      \"properties\": {\n        \"signal\": {\n          \"description\": \"The signal joined: the capture's own, `<key>#1`, or, for a capture that answers a wait, the signal that waits.\",\n          \"type\": \"string\",\n          \"minLength\": 1\n        },\n        \"item\": {\n          \"description\": \"The item it joined.\",\n          \"$ref\": \"shared.schema.json#/$defs/item\"\n        },\n        \"rule\": {\n          \"description\": \"The rule that joined it.\",\n          \"$ref\": \"shared.schema.json#/$defs/rule\"\n        }\n      }\n    },\n    \"wait\": {\n      \"description\": \"The rule's wait that the take handed in place of its move, which millpond keeps until a capture answers it, or null where no rule waits.\",\n      \"type\": [\"object\", \"null\"],\n      \"additionalProperties\": false,\n      \"required\": [\"signal\", \"rule\", \"until\"],\n      \"properties\": {\n        \"signal\": {\n          \"description\": \"The signal that waits: the capture's own, `<key>#1`, or, for a capture that answers a wait, the signal that waited on it.\",\n          \"type\": \"string\",\n          \"minLength\": 1\n        },\n        \"rule\": {\n          \"description\": \"The rule that waits.\",\n          \"$ref\": \"shared.schema.json#/$defs/rule\"\n        },\n        \"until\": {\n          \"description\": \"The instant the rule's match holds at, in RFC 3339 in UTC.\",\n          \"type\": \"string\",\n          \"format\": \"date-time\",\n          \"pattern\": \"^[0-9]{4}-[0-9]{2}-[0-9]{2}T[0-9]{2}:[0-9]{2}:[0-9]{2}(\\\\.[0-9]{1,9})?Z$\"\n        }\n      }\n    },\n    \"answers\": {\n      \"description\": \"The wait that the capture answers, as its record's `wait_rule` and `wait_signal` name it, or null where it answers none.\",\n      \"type\": [\"object\", \"null\"],\n      \"additionalProperties\": false,\n      \"required\": [\"rule\", \"signal\"],\n      \"properties\": {\n        \"rule\": {\n          \"description\": \"The rule that waits, the record's `wait_rule`.\",\n          \"$ref\": \"shared.schema.json#/$defs/rule\"\n        },\n        \"signal\": {\n          \"description\": \"The signal that waits, the record's `wait_signal`.\",\n          \"type\": \"string\",\n          \"minLength\": 1\n        }\n      }\n    },\n    \"records\": {\n      \"description\": \"The records weir formed for the take, in weir's text, each by its place under `inbox/`. The capture's record, its `capture.rec`, is `weir-capture/2`: with a `soak` field for each soak its offer stated, and, for a capture that answers a wait, its `wait_rule` and `wait_signal`.\",\n      \"$ref\": \"shared.schema.json#/$defs/records\"\n    }\n  },\n  \"examples\": [\n    {\n      \"key\": \"release/npm/zod/3.23.10\",\n      \"host\": \"deneb\",\n      \"at\": \"2026-12-14T09:05:00Z\",\n      \"adapter\": null,\n      \"join\": null,\n      \"wait\": {\n        \"signal\": \"release/npm/zod/3.23.10#1\",\n        \"rule\": \"point-releases\",\n        \"until\": \"2026-12-15T09:00:00Z\"\n      },\n      \"answers\": null,\n      \"records\": [\n        {\n          \"place\": \"inbox/captures/release/npm/zod/3.23.10/capture.rec\",\n          \"text\": \"format: weir-capture/2\\nkey: release/npm/zod/3.23.10\\nsource: release\\nevent_at: 2026-12-14T08:30:00Z\\ntitle: zod 3.23.10\\nurl: https://www.npmjs.com/package/zod/v/3.23.10\\ncame_in: intake\\nmachine: deneb\\ntaken_at: 2026-12-14T09:05:00Z\\nunread: no\\nsoak: 2026-12-14T09:00:00Z \\\"production\\\"\\nfact: identity \\\"pkg:npm/zod\\\"\\nfact: level \\\"patch\\\"\\nfact: version \\\"3.23.10\\\"\\n\"\n        },\n        {\n          \"place\": \"inbox/captures/release/npm/zod/3.23.10/signals.rec\",\n          \"text\": \"format: weir-signal/1\\nsignal: release/npm/zod/3.23.10#1\\nkind: ask\\nasserted_by: colinhacks/zod\\nassertion: zod 3.23.10 is released.\\nsubjects: release\\nsubjects: zod\\nargues_with: package.json\\nexcerpt: ## zod v3.23.10\\n+\\n+ - Fix a regression in z.union\\n+\\nposition: release notes\\n\"\n        }\n      ]\n    },\n    {\n      \"key\": \"release/npm/zod/3.23.10/point-releases/20261214T090000Z\",\n      \"host\": \"deneb\",\n      \"at\": \"2026-12-15T09:01:00Z\",\n      \"adapter\": \"releases\",\n      \"join\": {\n        \"signal\": \"release/npm/zod/3.23.10#1\",\n        \"item\": \"point-releases-20261215T090100Z\",\n        \"rule\": \"point-releases\"\n      },\n      \"wait\": null,\n      \"answers\": {\n        \"rule\": \"point-releases\",\n        \"signal\": \"release/npm/zod/3.23.10#1\"\n      },\n      \"records\": [\n        {\n          \"place\": \"inbox/captures/release/npm/zod/3.23.10/point-releases/20261214T090000Z/capture.rec\",\n          \"text\": \"format: weir-capture/2\\nkey: release/npm/zod/3.23.10/point-releases/20261214T090000Z\\nsource: release\\nevent_at: 2026-12-14T08:30:00Z\\ntitle: zod 3.23.10\\nurl: https://www.npmjs.com/package/zod/v/3.23.10\\ncame_in: run:releases\\nmachine: deneb\\ntaken_at: 2026-12-15T09:01:00Z\\nunread: no\\nwait_rule: point-releases\\nwait_signal: release/npm/zod/3.23.10#1\\nsoak: 2026-12-14T09:00:00Z \\\"production\\\"\\nfact: identity \\\"pkg:npm/zod\\\"\\nfact: level \\\"patch\\\"\\nfact: version \\\"3.23.10\\\"\\n\"\n        },\n        {\n          \"place\": \"inbox/items/point-releases-20261215T090100Z/item.rec\",\n          \"text\": \"format: weir-item/1\\nitem: point-releases-20261215T090100Z\\nmade_by: join\\nnamed_by: rule:point-releases\\nnamed_at: 2026-12-15T09:01:00Z\\nrule: point-releases\\npriority: low\\n\"\n        },\n        {\n          \"place\": \"inbox/moves/moves.rec\",\n          \"text\": \"format: weir-move/1\\nsignal: release/npm/zod/3.23.10#1\\nmove: join\\ntarget: point-releases-20261215T090100Z\\nby: rule:point-releases\\nat: 2026-12-15T09:01:00Z\\n\"\n        }\n      ]\n    }\n  ]\n}\n",
        ),
    ],
};
