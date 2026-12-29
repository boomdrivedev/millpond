// Written by `weir schema gen` from version 1 of the store's schema. Do not edit it by hand.
#![allow(dead_code, missing_docs, clippy::all, clippy::pedantic, clippy::nursery)]
pub mod v1;
/// The number of each version of the schema, in order.
pub const VERSIONS: &[u32] = &[1];
/// The name `v<N>.<Name>` of each event or body, by version and
/// then by name.
pub const NAMES: &[&str] = &[
    "v1.BatchAnswered",
    "v1.BatchApplied",
    "v1.BatchPassed",
    "v1.BatchProposed",
    "v1.BatchWritten",
    "v1.CaptureOffered",
    "v1.CaptureRead",
    "v1.CaptureTaken",
    "v1.CapturesImported",
    "v1.CursorMoved",
    "v1.SendLanded",
    "v1.SendRead",
    "v1.SettingsSet",
    "v1.TriggerReceived",
    "v1.WindowClosed",
    "v1.WindowHanded",
    "v1.WindowSent",
];
/// The text of each version's files.
const SCHEMA: &[::weir_instance::Version<'static>] = &[v1::SCHEMA];
/// Holds `args` to the file of `name`, `v<N>.<Name>`, as weir's one
/// check does: every limit and format of the file, with the
/// version's own shared definitions, fetching nothing.
pub fn check(
    name: &str,
    args: &::serde_json::Value,
) -> ::std::result::Result<(), ::weir_instance::Refused> {
    ::weir_instance::check(SCHEMA, name, args)
}
/// Builds the checker of `name`, `v<N>.<Name>`, as weir's one check
/// builds it: it holds any number of values to the file and builds
/// nothing more. The caller keeps it. A name of no event is refused.
pub fn checker(
    name: &str,
) -> ::std::result::Result<::weir_instance::Checker, ::weir_instance::Refused> {
    ::weir_instance::checker(SCHEMA, name)
}
/// The name `v<N>.<Name>` of each event marked skippable, by
/// version and then by name: a reader that does not know one of
/// these events may pass over it. Every other event is critical,
/// and a reader that does not know it stops at it.
pub const SKIPPABLE: &[&str] = &["v1.TriggerReceived"];
/// Each event of each version: `<Name>` in the lowest version that
/// holds `<Name>`, and `V<N><Name>` in each later version `<N>`.
#[derive(Clone, Debug)]
pub enum Event {
    BatchAnswered(v1::BatchAnswered),
    BatchApplied(v1::BatchApplied),
    BatchPassed(v1::BatchPassed),
    BatchProposed(v1::BatchProposed),
    BatchWritten(v1::BatchWritten),
    CaptureOffered(v1::CaptureOffered),
    CaptureRead(v1::CaptureRead),
    CaptureTaken(v1::CaptureTaken),
    CapturesImported(v1::CapturesImported),
    CursorMoved(v1::CursorMoved),
    SendLanded(v1::SendLanded),
    SendRead(v1::SendRead),
    SettingsSet(v1::SettingsSet),
    TriggerReceived(v1::TriggerReceived),
    WindowClosed(v1::WindowClosed),
    WindowHanded(v1::WindowHanded),
    WindowSent(v1::WindowSent),
}
impl ::std::convert::From<v1::BatchAnswered> for Event {
    fn from(event: v1::BatchAnswered) -> Self {
        Event::BatchAnswered(event)
    }
}
impl ::std::convert::From<v1::BatchApplied> for Event {
    fn from(event: v1::BatchApplied) -> Self {
        Event::BatchApplied(event)
    }
}
impl ::std::convert::From<v1::BatchPassed> for Event {
    fn from(event: v1::BatchPassed) -> Self {
        Event::BatchPassed(event)
    }
}
impl ::std::convert::From<v1::BatchProposed> for Event {
    fn from(event: v1::BatchProposed) -> Self {
        Event::BatchProposed(event)
    }
}
impl ::std::convert::From<v1::BatchWritten> for Event {
    fn from(event: v1::BatchWritten) -> Self {
        Event::BatchWritten(event)
    }
}
impl ::std::convert::From<v1::CaptureOffered> for Event {
    fn from(event: v1::CaptureOffered) -> Self {
        Event::CaptureOffered(event)
    }
}
impl ::std::convert::From<v1::CaptureRead> for Event {
    fn from(event: v1::CaptureRead) -> Self {
        Event::CaptureRead(event)
    }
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
impl ::std::convert::From<v1::CursorMoved> for Event {
    fn from(event: v1::CursorMoved) -> Self {
        Event::CursorMoved(event)
    }
}
impl ::std::convert::From<v1::SendLanded> for Event {
    fn from(event: v1::SendLanded) -> Self {
        Event::SendLanded(event)
    }
}
impl ::std::convert::From<v1::SendRead> for Event {
    fn from(event: v1::SendRead) -> Self {
        Event::SendRead(event)
    }
}
impl ::std::convert::From<v1::SettingsSet> for Event {
    fn from(event: v1::SettingsSet) -> Self {
        Event::SettingsSet(event)
    }
}
impl ::std::convert::From<v1::TriggerReceived> for Event {
    fn from(event: v1::TriggerReceived) -> Self {
        Event::TriggerReceived(event)
    }
}
impl ::std::convert::From<v1::WindowClosed> for Event {
    fn from(event: v1::WindowClosed) -> Self {
        Event::WindowClosed(event)
    }
}
impl ::std::convert::From<v1::WindowHanded> for Event {
    fn from(event: v1::WindowHanded) -> Self {
        Event::WindowHanded(event)
    }
}
impl ::std::convert::From<v1::WindowSent> for Event {
    fn from(event: v1::WindowSent) -> Self {
        Event::WindowSent(event)
    }
}
impl Event {
    /// The name `v<N>.<Name>` of each event, by version and then by
    /// name.
    pub const NAMES: &'static [&'static str] = self::NAMES;
    /// The event's name, `v<N>.<Name>`.
    pub fn name(&self) -> &'static str {
        match self {
            Event::BatchAnswered(_) => "v1.BatchAnswered",
            Event::BatchApplied(_) => "v1.BatchApplied",
            Event::BatchPassed(_) => "v1.BatchPassed",
            Event::BatchProposed(_) => "v1.BatchProposed",
            Event::BatchWritten(_) => "v1.BatchWritten",
            Event::CaptureOffered(_) => "v1.CaptureOffered",
            Event::CaptureRead(_) => "v1.CaptureRead",
            Event::CaptureTaken(_) => "v1.CaptureTaken",
            Event::CapturesImported(_) => "v1.CapturesImported",
            Event::CursorMoved(_) => "v1.CursorMoved",
            Event::SendLanded(_) => "v1.SendLanded",
            Event::SendRead(_) => "v1.SendRead",
            Event::SettingsSet(_) => "v1.SettingsSet",
            Event::TriggerReceived(_) => "v1.TriggerReceived",
            Event::WindowClosed(_) => "v1.WindowClosed",
            Event::WindowHanded(_) => "v1.WindowHanded",
            Event::WindowSent(_) => "v1.WindowSent",
        }
    }
    /// The number of the event's version.
    pub fn version(&self) -> u32 {
        match self {
            Event::BatchAnswered(_) => 1,
            Event::BatchApplied(_) => 1,
            Event::BatchPassed(_) => 1,
            Event::BatchProposed(_) => 1,
            Event::BatchWritten(_) => 1,
            Event::CaptureOffered(_) => 1,
            Event::CaptureRead(_) => 1,
            Event::CaptureTaken(_) => 1,
            Event::CapturesImported(_) => 1,
            Event::CursorMoved(_) => 1,
            Event::SendLanded(_) => 1,
            Event::SendRead(_) => 1,
            Event::SettingsSet(_) => 1,
            Event::TriggerReceived(_) => 1,
            Event::WindowClosed(_) => 1,
            Event::WindowHanded(_) => 1,
            Event::WindowSent(_) => 1,
        }
    }
    /// The event's arguments, the JSON its type writes: null where
    /// its type could not write it, which its check refuses.
    pub fn args(&self) -> ::serde_json::Value {
        let written = match self {
            Event::BatchAnswered(event) => ::serde_json::to_value(event),
            Event::BatchApplied(event) => ::serde_json::to_value(event),
            Event::BatchPassed(event) => ::serde_json::to_value(event),
            Event::BatchProposed(event) => ::serde_json::to_value(event),
            Event::BatchWritten(event) => ::serde_json::to_value(event),
            Event::CaptureOffered(event) => ::serde_json::to_value(event),
            Event::CaptureRead(event) => ::serde_json::to_value(event),
            Event::CaptureTaken(event) => ::serde_json::to_value(event),
            Event::CapturesImported(event) => ::serde_json::to_value(event),
            Event::CursorMoved(event) => ::serde_json::to_value(event),
            Event::SendLanded(event) => ::serde_json::to_value(event),
            Event::SendRead(event) => ::serde_json::to_value(event),
            Event::SettingsSet(event) => ::serde_json::to_value(event),
            Event::TriggerReceived(event) => ::serde_json::to_value(event),
            Event::WindowClosed(event) => ::serde_json::to_value(event),
            Event::WindowHanded(event) => ::serde_json::to_value(event),
            Event::WindowSent(event) => ::serde_json::to_value(event),
        };
        written.unwrap_or(::serde_json::Value::Null)
    }
    /// Holds the event's arguments to its version. A writer makes its
    /// event from JSON with `write`, which refuses a property that the
    /// version lacks and names its place. It builds a checker for
    /// this one event: for many events, call `check_by`.
    pub fn check(&self) -> ::std::result::Result<(), ::weir_instance::Refused> {
        self::check(self.name(), &self.args())
    }
    /// `check`, by the checker of the event's name that `checkers`
    /// hold.
    pub fn check_by(
        &self,
        checkers: &(impl ::weir_instance::Checkers + ?Sized),
    ) -> ::std::result::Result<(), ::weir_instance::Refused> {
        checkers.checker(self.name())?.check(&self.args())
    }
    /// Reads the event of `name`, which a store gave, from its
    /// arguments: leaves out each property that the event's version
    /// lacks, at any depth, and holds the rest to the version. A
    /// name of no event is refused, and so are arguments whose rest
    /// the check refuses, as it refuses it. A writer makes its event
    /// with `write`, which refuses a property that this read would
    /// leave out. It builds a checker for this one event: for many
    /// events, call `read_by`.
    pub fn read(
        name: &str,
        args: ::serde_json::Value,
    ) -> ::std::result::Result<Event, ::weir_instance::Refused> {
        let args = ::weir_instance::read(SCHEMA, name, args)?;
        Event::typed(name, args)
    }
    /// `read`, by the checker of `name` that `checkers` hold.
    pub fn read_by(
        name: &str,
        args: ::serde_json::Value,
        checkers: &(impl ::weir_instance::Checkers + ?Sized),
    ) -> ::std::result::Result<Event, ::weir_instance::Refused> {
        let args = checkers.checker(name)?.read(args)?;
        Event::typed(name, args)
    }
    /// Makes the event of `name`, which a tool means to write, from
    /// its arguments. It refuses a property that the event's version
    /// lacks, at any depth, naming the place of each, and then what
    /// the check refuses. It writes nothing. It builds a checker for
    /// this one event: for many events, call `write_by`.
    pub fn write(
        name: &str,
        args: ::serde_json::Value,
    ) -> ::std::result::Result<Event, ::weir_instance::Refused> {
        ::weir_instance::write(SCHEMA, name, &args)?;
        Event::typed(name, args)
    }
    /// `write`, by the checker of `name` that `checkers` hold.
    pub fn write_by(
        name: &str,
        args: ::serde_json::Value,
        checkers: &(impl ::weir_instance::Checkers + ?Sized),
    ) -> ::std::result::Result<Event, ::weir_instance::Refused> {
        checkers.checker(name)?.write(&args)?;
        Event::typed(name, args)
    }
    /// The event of `name` from arguments that its version takes.
    fn typed(
        name: &str,
        args: ::serde_json::Value,
    ) -> ::std::result::Result<Event, ::weir_instance::Refused> {
        let unread = || ::weir_instance::Refused::Unread {
            name: name.to_string(),
        };
        match name {
            "v1.BatchAnswered" => {
                ::serde_json::from_value(args)
                    .map(Event::BatchAnswered)
                    .map_err(|_| unread())
            }
            "v1.BatchApplied" => {
                ::serde_json::from_value(args)
                    .map(Event::BatchApplied)
                    .map_err(|_| unread())
            }
            "v1.BatchPassed" => {
                ::serde_json::from_value(args)
                    .map(Event::BatchPassed)
                    .map_err(|_| unread())
            }
            "v1.BatchProposed" => {
                ::serde_json::from_value(args)
                    .map(Event::BatchProposed)
                    .map_err(|_| unread())
            }
            "v1.BatchWritten" => {
                ::serde_json::from_value(args)
                    .map(Event::BatchWritten)
                    .map_err(|_| unread())
            }
            "v1.CaptureOffered" => {
                ::serde_json::from_value(args)
                    .map(Event::CaptureOffered)
                    .map_err(|_| unread())
            }
            "v1.CaptureRead" => {
                ::serde_json::from_value(args)
                    .map(Event::CaptureRead)
                    .map_err(|_| unread())
            }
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
            "v1.CursorMoved" => {
                ::serde_json::from_value(args)
                    .map(Event::CursorMoved)
                    .map_err(|_| unread())
            }
            "v1.SendLanded" => {
                ::serde_json::from_value(args)
                    .map(Event::SendLanded)
                    .map_err(|_| unread())
            }
            "v1.SendRead" => {
                ::serde_json::from_value(args).map(Event::SendRead).map_err(|_| unread())
            }
            "v1.SettingsSet" => {
                ::serde_json::from_value(args)
                    .map(Event::SettingsSet)
                    .map_err(|_| unread())
            }
            "v1.TriggerReceived" => {
                ::serde_json::from_value(args)
                    .map(Event::TriggerReceived)
                    .map_err(|_| unread())
            }
            "v1.WindowClosed" => {
                ::serde_json::from_value(args)
                    .map(Event::WindowClosed)
                    .map_err(|_| unread())
            }
            "v1.WindowHanded" => {
                ::serde_json::from_value(args)
                    .map(Event::WindowHanded)
                    .map_err(|_| unread())
            }
            "v1.WindowSent" => {
                ::serde_json::from_value(args)
                    .map(Event::WindowSent)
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
    /// It builds a checker for this one event: for many events, call
    /// `input_by`.
    pub fn input(
        &self,
    ) -> ::std::result::Result<
        ::livestore_schema::EventInput,
        ::weir_instance::Refused,
    > {
        self.check()?;
        Ok(self.unchecked())
    }
    /// `input`, by the checker of the event's name that `checkers`
    /// hold.
    pub fn input_by(
        &self,
        checkers: &(impl ::weir_instance::Checkers + ?Sized),
    ) -> ::std::result::Result<
        ::livestore_schema::EventInput,
        ::weir_instance::Refused,
    > {
        self.check_by(checkers)?;
        Ok(self.unchecked())
    }
    /// LiveStore's input of the event, which passed its check.
    fn unchecked(&self) -> ::livestore_schema::EventInput {
        match self {
            Event::BatchAnswered(event) => {
                ::livestore_schema::EventInput::from(event.clone())
            }
            Event::BatchApplied(event) => {
                ::livestore_schema::EventInput::from(event.clone())
            }
            Event::BatchPassed(event) => {
                ::livestore_schema::EventInput::from(event.clone())
            }
            Event::BatchProposed(event) => {
                ::livestore_schema::EventInput::from(event.clone())
            }
            Event::BatchWritten(event) => {
                ::livestore_schema::EventInput::from(event.clone())
            }
            Event::CaptureOffered(event) => {
                ::livestore_schema::EventInput::from(event.clone())
            }
            Event::CaptureRead(event) => {
                ::livestore_schema::EventInput::from(event.clone())
            }
            Event::CaptureTaken(event) => {
                ::livestore_schema::EventInput::from(event.clone())
            }
            Event::CapturesImported(event) => {
                ::livestore_schema::EventInput::from(event.clone())
            }
            Event::CursorMoved(event) => {
                ::livestore_schema::EventInput::from(event.clone())
            }
            Event::SendLanded(event) => {
                ::livestore_schema::EventInput::from(event.clone())
            }
            Event::SendRead(event) => ::livestore_schema::EventInput::from(event.clone()),
            Event::SettingsSet(event) => {
                ::livestore_schema::EventInput::from(event.clone())
            }
            Event::TriggerReceived(event) => {
                ::livestore_schema::EventInput::from(event.clone())
            }
            Event::WindowClosed(event) => {
                ::livestore_schema::EventInput::from(event.clone())
            }
            Event::WindowHanded(event) => {
                ::livestore_schema::EventInput::from(event.clone())
            }
            Event::WindowSent(event) => {
                ::livestore_schema::EventInput::from(event.clone())
            }
        }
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
