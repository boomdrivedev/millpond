// Written by `weir schema gen` from versions 1, 2, 3, 4 and 5 of the store's schema. Do not edit it by hand.
#![allow(dead_code, missing_docs, clippy::all, clippy::pedantic, clippy::nursery)]
pub mod v1;
pub mod v2;
pub mod v3;
pub mod v4;
pub mod v5;
/// The number of each version of the schema, in order.
pub const VERSIONS: &[u32] = &[1, 2, 3, 4, 5];
/// The name `v<N>.<Name>` of each event or body, by version and
/// then by name.
pub const NAMES: &[&str] = &[
    "v1.CaptureTaken",
    "v1.CapturesImported",
    "v1.ItemClosed",
    "v1.ItemSent",
    "v1.SendLanded",
    "v1.SettingsSet",
    "v2.SendRead",
    "v3.CaptureRead",
    "v3.CursorMoved",
    "v4.ItemHanded",
    "v5.CaptureOffered",
    "v5.CaptureTaken",
];
/// The text of each version's files.
const SCHEMA: &[::weir_instance::Version<'static>] = &[
    v1::SCHEMA,
    v2::SCHEMA,
    v3::SCHEMA,
    v4::SCHEMA,
    v5::SCHEMA,
];
/// Holds `args` to the file of `name`, `v<N>.<Name>`, as weir's one
/// check does: every limit and format of the file, with the
/// version's own shared definitions, fetching nothing.
pub fn check(
    name: &str,
    args: &::serde_json::Value,
) -> ::std::result::Result<(), ::weir_instance::Refused> {
    ::weir_instance::check(SCHEMA, name, args)
}
/// The name `v<N>.<Name>` of each event marked skippable, by
/// version and then by name: a reader that does not know one of
/// these events may pass over it. Every other event is critical,
/// and a reader that does not know it stops at it.
pub const SKIPPABLE: &[&str] = &[];
/// Each event of each version: `<Name>` in the lowest version that
/// holds `<Name>`, and `V<N><Name>` in each later version `<N>`.
#[derive(Clone, Debug)]
pub enum Event {
    CaptureTaken(v1::CaptureTaken),
    CapturesImported(v1::CapturesImported),
    ItemClosed(v1::ItemClosed),
    ItemSent(v1::ItemSent),
    SendLanded(v1::SendLanded),
    SettingsSet(v1::SettingsSet),
    SendRead(v2::SendRead),
    CaptureRead(v3::CaptureRead),
    CursorMoved(v3::CursorMoved),
    ItemHanded(v4::ItemHanded),
    CaptureOffered(v5::CaptureOffered),
    V5CaptureTaken(v5::CaptureTaken),
}
impl ::std::convert::From<v1::CaptureTaken> for Event {
    fn from(event: v1::CaptureTaken) -> Self {
        Event::CaptureTaken(event)
    }
}
impl ::std::convert::From<v1::CapturesImported> for Event {
    fn from(event: v1::CapturesImported) -> Self {
        Event::CapturesImported(event)
    }
}
impl ::std::convert::From<v1::ItemClosed> for Event {
    fn from(event: v1::ItemClosed) -> Self {
        Event::ItemClosed(event)
    }
}
impl ::std::convert::From<v1::ItemSent> for Event {
    fn from(event: v1::ItemSent) -> Self {
        Event::ItemSent(event)
    }
}
impl ::std::convert::From<v1::SendLanded> for Event {
    fn from(event: v1::SendLanded) -> Self {
        Event::SendLanded(event)
    }
}
impl ::std::convert::From<v1::SettingsSet> for Event {
    fn from(event: v1::SettingsSet) -> Self {
        Event::SettingsSet(event)
    }
}
impl ::std::convert::From<v2::SendRead> for Event {
    fn from(event: v2::SendRead) -> Self {
        Event::SendRead(event)
    }
}
impl ::std::convert::From<v3::CaptureRead> for Event {
    fn from(event: v3::CaptureRead) -> Self {
        Event::CaptureRead(event)
    }
}
impl ::std::convert::From<v3::CursorMoved> for Event {
    fn from(event: v3::CursorMoved) -> Self {
        Event::CursorMoved(event)
    }
}
impl ::std::convert::From<v4::ItemHanded> for Event {
    fn from(event: v4::ItemHanded) -> Self {
        Event::ItemHanded(event)
    }
}
impl ::std::convert::From<v5::CaptureOffered> for Event {
    fn from(event: v5::CaptureOffered) -> Self {
        Event::CaptureOffered(event)
    }
}
impl ::std::convert::From<v5::CaptureTaken> for Event {
    fn from(event: v5::CaptureTaken) -> Self {
        Event::V5CaptureTaken(event)
    }
}
impl Event {
    /// The name `v<N>.<Name>` of each event, by version and then by
    /// name.
    pub const NAMES: &'static [&'static str] = self::NAMES;
    /// The event's name, `v<N>.<Name>`.
    pub fn name(&self) -> &'static str {
        match self {
            Event::CaptureTaken(_) => "v1.CaptureTaken",
            Event::CapturesImported(_) => "v1.CapturesImported",
            Event::ItemClosed(_) => "v1.ItemClosed",
            Event::ItemSent(_) => "v1.ItemSent",
            Event::SendLanded(_) => "v1.SendLanded",
            Event::SettingsSet(_) => "v1.SettingsSet",
            Event::SendRead(_) => "v2.SendRead",
            Event::CaptureRead(_) => "v3.CaptureRead",
            Event::CursorMoved(_) => "v3.CursorMoved",
            Event::ItemHanded(_) => "v4.ItemHanded",
            Event::CaptureOffered(_) => "v5.CaptureOffered",
            Event::V5CaptureTaken(_) => "v5.CaptureTaken",
        }
    }
    /// The number of the event's version.
    pub fn version(&self) -> u32 {
        match self {
            Event::CaptureTaken(_) => 1,
            Event::CapturesImported(_) => 1,
            Event::ItemClosed(_) => 1,
            Event::ItemSent(_) => 1,
            Event::SendLanded(_) => 1,
            Event::SettingsSet(_) => 1,
            Event::SendRead(_) => 2,
            Event::CaptureRead(_) => 3,
            Event::CursorMoved(_) => 3,
            Event::ItemHanded(_) => 4,
            Event::CaptureOffered(_) => 5,
            Event::V5CaptureTaken(_) => 5,
        }
    }
    /// The event's arguments, the JSON its type writes: null where
    /// its type could not write it, which its check refuses.
    pub fn args(&self) -> ::serde_json::Value {
        let written = match self {
            Event::CaptureTaken(event) => ::serde_json::to_value(event),
            Event::CapturesImported(event) => ::serde_json::to_value(event),
            Event::ItemClosed(event) => ::serde_json::to_value(event),
            Event::ItemSent(event) => ::serde_json::to_value(event),
            Event::SendLanded(event) => ::serde_json::to_value(event),
            Event::SettingsSet(event) => ::serde_json::to_value(event),
            Event::SendRead(event) => ::serde_json::to_value(event),
            Event::CaptureRead(event) => ::serde_json::to_value(event),
            Event::CursorMoved(event) => ::serde_json::to_value(event),
            Event::ItemHanded(event) => ::serde_json::to_value(event),
            Event::CaptureOffered(event) => ::serde_json::to_value(event),
            Event::V5CaptureTaken(event) => ::serde_json::to_value(event),
        };
        written.unwrap_or(::serde_json::Value::Null)
    }
    /// Holds the event's arguments to its version.
    pub fn check(&self) -> ::std::result::Result<(), ::weir_instance::Refused> {
        self::check(self.name(), &self.args())
    }
    /// Reads the event of `name`, which a store gave, from its
    /// arguments: leaves out each property that the event's version
    /// lacks, at any depth, and holds the rest to the version. A
    /// name of no event is refused, and so are arguments whose rest
    /// the check refuses, as it refuses it. A writer holds its JSON
    /// to `check` first, which refuses a property that this read
    /// would leave out.
    pub fn read(
        name: &str,
        args: ::serde_json::Value,
    ) -> ::std::result::Result<Event, ::weir_instance::Refused> {
        let args = ::weir_instance::read(SCHEMA, name, args)?;
        let unread = || ::weir_instance::Refused::Unread {
            name: name.to_string(),
        };
        match name {
            "v1.CaptureTaken" => {
                ::serde_json::from_value(args)
                    .map(Event::CaptureTaken)
                    .map_err(|_| unread())
            }
            "v1.CapturesImported" => {
                ::serde_json::from_value(args)
                    .map(Event::CapturesImported)
                    .map_err(|_| unread())
            }
            "v1.ItemClosed" => {
                ::serde_json::from_value(args)
                    .map(Event::ItemClosed)
                    .map_err(|_| unread())
            }
            "v1.ItemSent" => {
                ::serde_json::from_value(args).map(Event::ItemSent).map_err(|_| unread())
            }
            "v1.SendLanded" => {
                ::serde_json::from_value(args)
                    .map(Event::SendLanded)
                    .map_err(|_| unread())
            }
            "v1.SettingsSet" => {
                ::serde_json::from_value(args)
                    .map(Event::SettingsSet)
                    .map_err(|_| unread())
            }
            "v2.SendRead" => {
                ::serde_json::from_value(args).map(Event::SendRead).map_err(|_| unread())
            }
            "v3.CaptureRead" => {
                ::serde_json::from_value(args)
                    .map(Event::CaptureRead)
                    .map_err(|_| unread())
            }
            "v3.CursorMoved" => {
                ::serde_json::from_value(args)
                    .map(Event::CursorMoved)
                    .map_err(|_| unread())
            }
            "v4.ItemHanded" => {
                ::serde_json::from_value(args)
                    .map(Event::ItemHanded)
                    .map_err(|_| unread())
            }
            "v5.CaptureOffered" => {
                ::serde_json::from_value(args)
                    .map(Event::CaptureOffered)
                    .map_err(|_| unread())
            }
            "v5.CaptureTaken" => {
                ::serde_json::from_value(args)
                    .map(Event::V5CaptureTaken)
                    .map_err(|_| unread())
            }
            _ => {
                Err(::weir_instance::Refused::Unknown {
                    name: name.to_string(),
                })
            }
        }
    }
    /// LiveStore's input of the event, only once it passes its check.
    pub fn input(
        &self,
    ) -> ::std::result::Result<
        ::livestore_schema::EventInput,
        ::weir_instance::Refused,
    > {
        self.check()?;
        Ok(
            match self {
                Event::CaptureTaken(event) => {
                    ::livestore_schema::EventInput::from(event.clone())
                }
                Event::CapturesImported(event) => {
                    ::livestore_schema::EventInput::from(event.clone())
                }
                Event::ItemClosed(event) => {
                    ::livestore_schema::EventInput::from(event.clone())
                }
                Event::ItemSent(event) => {
                    ::livestore_schema::EventInput::from(event.clone())
                }
                Event::SendLanded(event) => {
                    ::livestore_schema::EventInput::from(event.clone())
                }
                Event::SettingsSet(event) => {
                    ::livestore_schema::EventInput::from(event.clone())
                }
                Event::SendRead(event) => {
                    ::livestore_schema::EventInput::from(event.clone())
                }
                Event::CaptureRead(event) => {
                    ::livestore_schema::EventInput::from(event.clone())
                }
                Event::CursorMoved(event) => {
                    ::livestore_schema::EventInput::from(event.clone())
                }
                Event::ItemHanded(event) => {
                    ::livestore_schema::EventInput::from(event.clone())
                }
                Event::CaptureOffered(event) => {
                    ::livestore_schema::EventInput::from(event.clone())
                }
                Event::V5CaptureTaken(event) => {
                    ::livestore_schema::EventInput::from(event.clone())
                }
            },
        )
    }
}
impl ::std::cmp::PartialEq for Event {
    fn eq(&self, other: &Self) -> bool {
        self.name() == other.name() && self.args() == other.args()
    }
}
impl ::std::cmp::Eq for Event {}
impl ::serde::Serialize for Event {
    fn serialize<S: ::serde::Serializer>(
        &self,
        serializer: S,
    ) -> ::std::result::Result<S::Ok, S::Error> {
        use ::serde::ser::SerializeStruct;
        let mut form = serializer.serialize_struct("Event", 2)?;
        form.serialize_field("name", self.name())?;
        form.serialize_field("args", &self.args())?;
        form.end()
    }
}
impl<'de> ::serde::Deserialize<'de> for Event {
    fn deserialize<D: ::serde::Deserializer<'de>>(
        deserializer: D,
    ) -> ::std::result::Result<Self, D::Error> {
        #[derive(::serde::Deserialize)]
        #[serde(deny_unknown_fields)]
        struct Form {
            name: ::std::string::String,
            args: ::serde_json::Value,
        }
        let form = Form::deserialize(deserializer)?;
        Event::read(&form.name, form.args).map_err(::serde::de::Error::custom)
    }
}
