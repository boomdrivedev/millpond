// Written by `weir schema gen` from version 2 of the store's schema. Do not edit it by hand.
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
///A send of the notes a person wrote in Boom was read after millpond's position for the drive, its notes whose version no elaboration made taken as captures in the same write and each other note left to flume; its entry is millpond's new position.
#[derive(
    ::livestore_schema::Event,
    ::serde::Deserialize,
    ::serde::Serialize,
    Clone,
    Debug
)]
#[event(name = "v2.SendRead")]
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
/// The text of each file of the version, as the schema's folder
/// holds it.
pub const SCHEMA: ::weir_instance::Version<'static> = ::weir_instance::Version {
    number: 2,
    shared: ::std::option::Option::Some(
        "{\n  \"$schema\": \"https://json-schema.org/draft/2020-12/schema\",\n  \"$comment\": \"What version 2's events share: the host that made the act, when it was made, and a capture's key.\",\n  \"$defs\": {\n    \"host\": {\n      \"description\": \"The host that made the act, by its name as the host's configuration gives it, else its short hostname.\",\n      \"type\": \"string\",\n      \"minLength\": 1\n    },\n    \"at\": {\n      \"description\": \"When the act was made.\",\n      \"type\": \"string\",\n      \"format\": \"date-time\"\n    },\n    \"key\": {\n      \"description\": \"A capture's key, as weir's capture contract gives it.\",\n      \"type\": \"string\",\n      \"minLength\": 1\n    }\n  }\n}\n",
    ),
    files: &[
        (
            "SendRead",
            "{\n  \"$schema\": \"https://json-schema.org/draft/2020-12/schema\",\n  \"title\": \"A send of Boom's read\",\n  \"description\": \"A send of the notes a person wrote in Boom was read after millpond's position for the drive, its notes whose version no elaboration made taken as captures in the same write and each other note left to flume; its entry is millpond's new position.\",\n  \"x-permission\": \"millpond.take\",\n  \"type\": \"object\",\n  \"additionalProperties\": false,\n  \"required\": [\"entry\", \"person\", \"host\", \"at\", \"keys\", \"left\"],\n  \"properties\": {\n    \"entry\": {\n      \"description\": \"The send's entry in Boom's log, from 1.\",\n      \"type\": \"integer\",\n      \"minimum\": 1,\n      \"maximum\": 9007199254740991\n    },\n    \"person\": {\n      \"description\": \"The person who sent the notes, as Boom names them.\",\n      \"type\": \"string\",\n      \"minLength\": 1\n    },\n    \"host\": {\n      \"$ref\": \"shared.schema.json#/$defs/host\"\n    },\n    \"at\": {\n      \"$ref\": \"shared.schema.json#/$defs/at\"\n    },\n    \"keys\": {\n      \"description\": \"The key of each capture taken for a note of the send, in the send's order.\",\n      \"type\": \"array\",\n      \"items\": {\n        \"$ref\": \"shared.schema.json#/$defs/key\"\n      }\n    },\n    \"left\": {\n      \"description\": \"The name of each note of the send whose version an elaboration made, left to flume, in the send's order.\",\n      \"type\": \"array\",\n      \"items\": {\n        \"description\": \"A note, by its name in Boom.\",\n        \"type\": \"string\",\n        \"minLength\": 1\n      }\n    }\n  },\n  \"examples\": [\n    {\n      \"entry\": 42,\n      \"person\": \"chuck\",\n      \"host\": \"deneb\",\n      \"at\": \"2026-12-09T12:00:00Z\",\n      \"keys\": [\"note/capture-design/3f0c2a9b71de\"],\n      \"left\": [\"9a7e5c3b1d20\"]\n    }\n  ]\n}\n",
        ),
    ],
};
