// Written by `weir schema gen` from version 6 of the store's schema. Do not edit it by hand.
#![allow(clippy::all, clippy::pedantic, clippy::nursery, missing_docs)]
///The act hash of the member's signed answer to the intent in Boom, its `v7.IntentAnswered`: the SHA-256 of the answer's signed bytes, as 64 lowercase hex digits.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
#[serde(transparent)]
pub struct AnswerHash(pub ::std::string::String);
impl ::std::ops::Deref for AnswerHash {
    type Target = ::std::string::String;
    fn deref(&self) -> &::std::string::String {
        &self.0
    }
}
impl ::std::convert::From<AnswerHash> for ::std::string::String {
    fn from(value: AnswerHash) -> Self {
        value.0
    }
}
impl ::std::convert::From<::std::string::String> for AnswerHash {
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
///A batch of moves, by its name as weir names it: one character or more, with no `/`.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
#[serde(transparent)]
pub struct Batch(pub ::std::string::String);
impl ::std::ops::Deref for Batch {
    type Target = ::std::string::String;
    fn deref(&self) -> &::std::string::String {
        &self.0
    }
}
impl ::std::convert::From<Batch> for ::std::string::String {
    fn from(value: Batch) -> Self {
        value.0
    }
}
impl ::std::convert::From<::std::string::String> for Batch {
    fn from(value: ::std::string::String) -> Self {
        Self(value)
    }
}
///A member accepted or declined a batch that curation proposed. The answer adds the batch's decision to its records: an accept makes the batch's moves stand whole, and a decline makes none stand. The event names the batch that the member read, never its question, so an answer to a replaced batch does not count for the batch that replaced it.
#[derive(
    ::livestore_schema::Event,
    ::serde::Deserialize,
    ::serde::Serialize,
    Clone,
    Debug
)]
#[event(name = "v6.BatchAnswered")]
pub struct BatchAnswered {
    ///The member's answer: `accept`, by which the batch's moves stand, or `decline`, by which none does.
    pub answer: BatchAnsweredAnswer,
    pub at: At,
    ///The attaches that the answer makes stand, in the batch's order: the batch's own for an accept, and none for a decline.
    pub attaches: ::std::vec::Vec<Move>,
    ///The batch answered, as the member read it.
    pub batch: Batch,
    ///The joins that the answer makes stand, in the batch's order: the batch's own for an accept, and none for a decline.
    pub joins: ::std::vec::Vec<Move>,
    ///The member who answered the batch, and the event's maker.
    pub member: Member,
    ///The records weir formed for the answer, in weir's text, each by its place under `inbox/`: the batch's `weir-batch/1` decision added to its file under `inbox/moves/batches/`, `stands: yes` for an accept and `stands: no` for a decline, and, for an accept alone, the batch's `weir-move/1` moves added to `inbox/moves/moves.rec`.
    pub records: Records,
}
///The member's answer: `accept`, by which the batch's moves stand, or `decline`, by which none does.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub enum BatchAnsweredAnswer {
    #[serde(rename = "accept")]
    Accept,
    #[serde(rename = "decline")]
    Decline,
}
///A host wrote the moves of a member's reject or split of an intent in Boom, whole, as one batch that stands once written. A reject's batch holds drops alone, so no join and no attach; a split's joins each signal into one of the split's two intents. Each move replaces its signal's standing move, by its number in weir's text. The member's signed answer in Boom, which `answer_hash` names, says who acted and whether it is a reject or a split.
#[derive(
    ::livestore_schema::Event,
    ::serde::Deserialize,
    ::serde::Serialize,
    Clone,
    Debug
)]
#[event(name = "v6.BatchApplied")]
pub struct BatchApplied {
    pub answer_hash: AnswerHash,
    pub at: At,
    ///The batch's attaches, all standing, in the batch's order: each signal that it adds to an intent in progress, and none for a reject.
    pub attaches: ::std::vec::Vec<Move>,
    ///The batch applied.
    pub batch: Batch,
    pub host: Host,
    ///The batch's joins, all standing, in the batch's order: each signal that it joins into an intent, and none for a reject.
    pub joins: ::std::vec::Vec<Move>,
    ///The records weir formed for the batch, in weir's text, each by its place under `inbox/`: the batch's whole file under `inbox/moves/batches/`, its `weir-batch/1` proposal, its `weir-move/1` moves and its decision `stands: yes`, and its moves added to `inbox/moves/moves.rec`.
    pub records: Records,
}
///Curation proposed a batch of moves on the inbox's signals, none of which stands until a member accepts the batch or changes it. Each join and each attach of the batch names its signal and the intent in Boom by the intent's name; the batch's other moves stand in its records alone. The event also holds curation's words for each new intent and its choice of each first elaboration, both proposals: Boom alone keeps an intent.
#[derive(
    ::livestore_schema::Event,
    ::serde::Deserialize,
    ::serde::Serialize,
    Clone,
    Debug
)]
#[event(name = "v6.BatchProposed")]
pub struct BatchProposed {
    pub at: At,
    ///The batch's attaches, in the batch's order: each signal that it adds to an intent in progress.
    pub attaches: ::std::vec::Vec<Move>,
    ///The batch proposed.
    pub batch: Batch,
    ///Curation's choice of each first elaboration of the batch's new intents, empty where it makes none. A new intent that no entry covers takes the drive's default.
    pub elaborations: ::std::vec::Vec<Elaboration>,
    pub host: Host,
    ///Curation's words for each new intent that a join of the batch names. A join into an intent that Boom already holds as proposed has no entry, and the list is empty where the batch names no new intent.
    pub intents: ::std::vec::Vec<NewIntent>,
    ///The batch's joins, in the batch's order: each signal that it joins into an intent.
    pub joins: ::std::vec::Vec<Move>,
    ///The question that the batch asks a member. millpond makes its id when it first asks the question, and a batch that replaces another names the same question.
    pub question: Question,
    ///The records weir formed for the proposal, in weir's text, each by its place under `inbox/`: the batch's file under `inbox/moves/batches/`, its `weir-batch/1` proposal and its `weir-move/1` moves, none of them standing, and, where the batch replaces another, the replaced batch's `weir-batch/1` decision `stands: no`, added to that batch's file.
    pub records: Records,
    ///The name of curation's waiting batch that this one replaces, or null where it replaces none. The same write gives the replaced batch `stands: no`, in this event's records.
    #[serde(deserialize_with = "::std::option::Option::deserialize")]
    pub replaces: ::std::option::Option<::std::string::String>,
}
///A member changed a batch that curation proposed: the member's new batch, written whole in their name, which stands once written and replaces curation's. Each join and each attach of the new batch names its signal and the intent in Boom by the intent's name; the batch's other moves stand in its records alone. Curation's words for a new intent that the member keeps stay on the replaced batch's `v6.BatchProposed`, which `replaces` leads to.
#[derive(
    ::livestore_schema::Event,
    ::serde::Deserialize,
    ::serde::Serialize,
    Clone,
    Debug
)]
#[event(name = "v6.BatchWritten")]
pub struct BatchWritten {
    pub at: At,
    ///The new batch's attaches, all standing, in the batch's order: each signal that it adds to an intent in progress.
    pub attaches: ::std::vec::Vec<Move>,
    ///The member's new batch.
    pub batch: Batch,
    ///The new batch's joins, all standing, in the batch's order: each signal that it joins into an intent.
    pub joins: ::std::vec::Vec<Move>,
    ///The member who changed the batch, and the event's maker.
    pub member: Member,
    ///The records weir formed for the change, in weir's text, each by its place under `inbox/`: the replaced batch's `weir-batch/1` decision `stands: no` added to its file under `inbox/moves/batches/`; the new batch's whole file there, its `weir-batch/1` proposal, its `weir-move/1` moves and its decision `stands: yes`; and its moves added to `inbox/moves/moves.rec`, each made by the member.
    pub records: Records,
    ///The name of curation's batch that this one replaces. The same write gives the replaced batch `stands: no`, in this event's records.
    pub replaces: Batch,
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
///A capture was taken into the inbox by a run of an adapter or by the intake, in one write with its own signal and its rule's move or wait. millpond writes it in place of `v5.CaptureTaken`, and keeps a rule's wait until a capture answers it. A capture that answers a wait has no own signal, and its rule's join or wait is of the signal that waits.
#[derive(
    ::livestore_schema::Event,
    ::serde::Deserialize,
    ::serde::Serialize,
    Clone,
    Debug
)]
#[event(name = "v6.CaptureTaken")]
pub struct CaptureTaken {
    ///The adapter whose run offered the capture, or null where the intake took it.
    #[serde(deserialize_with = "::std::option::Option::deserialize")]
    pub adapter: ::std::option::Option<::std::string::String>,
    ///The wait that the capture answers, as its record's `wait_rule` and `wait_signal` name it, or null where it answers none.
    #[serde(deserialize_with = "::std::option::Option::deserialize")]
    pub answers: ::std::option::Option<CaptureTakenAnswers>,
    pub at: At,
    pub host: Host,
    ///The move by which the capture's rule joined a signal to the rule's window, or null where no rule joined one.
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
pub struct CaptureTakenAnswers {
    ///The rule that waits, the record's `wait_rule`.
    pub rule: Rule,
    ///The signal that waits, the record's `wait_signal`.
    pub signal: ::std::string::String,
}
///The move by which the capture's rule joined a signal to the rule's window, or null where no rule joined one.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct CaptureTakenJoin {
    ///The rule that joined it.
    pub rule: Rule,
    ///The signal joined: the capture's own, `<key>#1`, or, for a capture that answers a wait, the signal that waits.
    pub signal: ::std::string::String,
    ///The window it joined.
    pub window: Window,
}
///The rule's wait that the take handed in place of its move, which millpond keeps until a capture answers it, or null where no rule waits.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct CaptureTakenWait {
    ///The rule that waits.
    pub rule: Rule,
    ///The signal that waits: the capture's own, `<key>#1`, or, for a capture that answers a wait, the signal that waited on it.
    pub signal: ::std::string::String,
    ///The instant the rule's match holds at, in RFC 3339 in UTC.
    pub until: ::std::string::String,
}
///Curation's choice of a first elaboration of one or more new intents of the batch.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct Elaboration {
    ///The new intents that the elaboration covers, one or more, each by its name, one that a join of the batch names.
    pub intents: ::std::vec::Vec<Intent>,
    ///The kind that the elaboration runs as.
    pub kind: ElaborationKind,
}
///An elaboration's kind, by the name the drive gives it and with no version: the launch picks the kind's version.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
#[serde(transparent)]
pub struct ElaborationKind(pub ::std::string::String);
impl ::std::ops::Deref for ElaborationKind {
    type Target = ::std::string::String;
    fn deref(&self) -> &::std::string::String {
        &self.0
    }
}
impl ::std::convert::From<ElaborationKind> for ::std::string::String {
    fn from(value: ElaborationKind) -> Self {
        value.0
    }
}
impl ::std::convert::From<::std::string::String> for ElaborationKind {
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
///An intent in Boom, by its name alone, kebab case, as Boom's store names an intent: an intent keeps one name for life, and a signal joins the intent, whatever version of it stands.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
#[serde(transparent)]
pub struct Intent(pub ::std::string::String);
impl ::std::ops::Deref for Intent {
    type Target = ::std::string::String;
    fn deref(&self) -> &::std::string::String {
        &self.0
    }
}
impl ::std::convert::From<Intent> for ::std::string::String {
    fn from(value: Intent) -> Self {
        value.0
    }
}
impl ::std::convert::From<::std::string::String> for Intent {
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
///A join or an attach of a batch: the signal it moves and the intent in Boom it names.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct Move {
    ///The intent that a join joins the signal into, or that an attach adds the signal to.
    pub intent: Intent,
    ///The signal, `<key>#<n>`, as a take's join gives it.
    pub signal: ::std::string::String,
}
///Curation's words for a new intent, which a join of the batch names: a proposal, since Boom alone keeps the intent.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct NewIntent {
    ///The intent's brief, in Markdown.
    pub brief: ::std::string::String,
    ///The new intent's name, one that a join of the batch names.
    pub name: Intent,
    ///The intent in one line, as Boom's `subject` holds it.
    pub subject: ::std::string::String,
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
///The question that a proposed batch asks a member, by its id: a UUID version 7, hyphenated and in lower case, which millpond makes when it first asks the question. A batch that replaces another names the same question, so the question's card keeps its place on the rail.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
#[serde(transparent)]
pub struct Question(pub ::std::string::String);
impl ::std::ops::Deref for Question {
    type Target = ::std::string::String;
    fn deref(&self) -> &::std::string::String {
        &self.0
    }
}
impl ::std::convert::From<Question> for ::std::string::String {
    fn from(value: Question) -> Self {
        value.0
    }
}
impl ::std::convert::From<::std::string::String> for Question {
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
///A send's place landed its work, as sluice's record of the place's branch says. millpond writes it in place of `v1.SendLanded`.
#[derive(
    ::livestore_schema::Event,
    ::serde::Deserialize,
    ::serde::Serialize,
    Clone,
    Debug
)]
#[event(name = "v6.SendLanded")]
pub struct SendLanded {
    pub at: At,
    ///The branch the place's work landed onto.
    pub branch: ::std::string::String,
    pub host: Host,
    pub records: Records,
    ///The landing's revision, as sluice recorded it.
    pub revision: ::std::string::String,
    ///The send's number on the window.
    pub send: Send,
    ///The window whose send landed.
    pub window: Window,
}
///A trigger is an event of another store of the drive that makes a source run at once, such as a channel's move in timber's store or a send of notes in Boom's. The cloud makes this event, and no host and no member writes it. It is no capture and needs no answer. One event of a store is a trigger once, by `store` and `number`: a second event of the same two adds nothing. A trigger proves nothing of what it names: a reader asks the named store.
#[derive(
    ::livestore_schema::Event,
    ::serde::Deserialize,
    ::serde::Serialize,
    Clone,
    Debug
)]
#[event(name = "v6.TriggerReceived")]
pub struct TriggerReceived {
    ///The channel that the event names, as the event gives it. Left out where the event names none.
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub channel: ::std::option::Option<::std::string::String>,
    ///The component that the event names, as the event gives it. Left out where the event names none.
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub component: ::std::option::Option<::std::string::String>,
    ///The event's full name, as that store's schema gives it.
    pub event: ::std::string::String,
    ///The event's number in that store.
    pub number: i64,
    ///The repository that the event names, as the event gives it. Left out where the event names none.
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub repository: ::std::option::Option<::std::string::String>,
    ///The id of the store that the trigger came from, `<tool>_<drive>`. A store that starts over has another id, and can number its events from 1 again.
    pub store: ::std::string::String,
}
///A rule's window, by its name.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
#[serde(transparent)]
pub struct Window(pub ::std::string::String);
impl ::std::ops::Deref for Window {
    type Target = ::std::string::String;
    fn deref(&self) -> &::std::string::String {
        &self.0
    }
}
impl ::std::convert::From<Window> for ::std::string::String {
    fn from(value: Window) -> Self {
        value.0
    }
}
impl ::std::convert::From<::std::string::String> for Window {
    fn from(value: ::std::string::String) -> Self {
        Self(value)
    }
}
///A rule's window was closed, with its brief of its signals' excerpts. millpond writes it in place of `v1.ItemClosed`.
#[derive(
    ::livestore_schema::Event,
    ::serde::Deserialize,
    ::serde::Serialize,
    Clone,
    Debug
)]
#[event(name = "v6.WindowClosed")]
pub struct WindowClosed {
    ///When the window was closed, its record's `closed_at`.
    pub at: At,
    pub host: Host,
    pub records: Records,
    ///The rule the window is of.
    pub rule: Rule,
    ///The window closed.
    pub window: Window,
}
///A rule's window was closed and handed to the planner, with the rule's kind or a person's turn, the rule's priority, and each place of the window's work. millpond writes it in place of `v4.ItemHanded`, and in place of `v6.WindowClosed` for a rule's window that closes in an inbox whose windows go to a planner, and the planner's take of it is the window's send.
#[derive(
    ::livestore_schema::Event,
    ::serde::Deserialize,
    ::serde::Serialize,
    Clone,
    Debug
)]
#[event(name = "v6.WindowHanded")]
pub struct WindowHanded {
    ///When the window was closed, its record's `closed_at`.
    pub at: At,
    pub host: Host,
    ///The kind the rule launches, or null where the rule leaves the window to a person.
    pub kind: Kind,
    ///Each place of the window's work, in order, the first place number 1: one for a rule that names one repository, and one for each repository that pins the window's releases.
    pub places: ::std::vec::Vec<WindowHandedPlacesItem>,
    pub priority: WindowHandedPriority,
    pub records: Records,
    ///The rule the item is of.
    pub rule: Rule,
    ///The window handed, by its name: 1 to 160 of ASCII letters, digits, `.`, `_` and `-`, so that `<window>--<n>` is a place's name and a branch's.
    pub window: ::std::string::String,
}
///One place of the window's work.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct WindowHandedPlacesItem {
    pub brief: Brief,
    pub parameters: Parameters,
    ///The repository the place works in.
    pub repository: Repository,
}
///The rule's priority: its level, and the whole number the settings give that level.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct WindowHandedPriority {
    pub level: Level,
    ///The whole number the settings give the level.
    pub number: i64,
}
///A rule's window was sent to its target at the ask of who asked for the send, once flume launched the place that holds its brief. millpond writes it in place of `v1.ItemSent`.
#[derive(
    ::livestore_schema::Event,
    ::serde::Deserialize,
    ::serde::Serialize,
    Clone,
    Debug
)]
#[event(name = "v6.WindowSent")]
pub struct WindowSent {
    pub at: At,
    ///Who asked for the send: `rule:<rule>` for a rule's own send. The schema fixes no other asker's form.
    pub by: ::std::string::String,
    pub host: Host,
    pub records: Records,
    ///The send's number on the window.
    pub send: Send,
    ///The send's target, `place:<kind>:<name>:<repository>`, whose place is `<window>--<n>`.
    pub target: ::std::string::String,
    ///The window sent.
    pub window: Window,
}
impl ::livestore_schema::SchemaType for AnswerHash {
    fn schema() -> ::livestore_schema::ValueSchema {
        <::std::string::String as ::livestore_schema::SchemaType>::schema()
    }
}
impl ::livestore_schema::SchemaType for At {
    fn schema() -> ::livestore_schema::ValueSchema {
        <::std::string::String as ::livestore_schema::SchemaType>::schema()
    }
}
impl ::livestore_schema::SchemaType for Batch {
    fn schema() -> ::livestore_schema::ValueSchema {
        <::std::string::String as ::livestore_schema::SchemaType>::schema()
    }
}
impl ::livestore_schema::SchemaType for BatchAnsweredAnswer {
    fn schema() -> ::livestore_schema::ValueSchema {
        ::livestore_schema::value_schema::literals(["accept", "decline"])
    }
}
impl ::livestore_schema::SchemaType for Brief {
    fn schema() -> ::livestore_schema::ValueSchema {
        <::std::string::String as ::livestore_schema::SchemaType>::schema()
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
            ("rule", <Rule as ::livestore_schema::SchemaType>::schema()),
            (
                "signal",
                <::std::string::String as ::livestore_schema::SchemaType>::schema(),
            ),
            ("window", <Window as ::livestore_schema::SchemaType>::schema()),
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
impl ::livestore_schema::SchemaType for Elaboration {
    fn schema() -> ::livestore_schema::ValueSchema {
        ::livestore_schema::value_schema::struct_([
            (
                "intents",
                <::std::vec::Vec<Intent> as ::livestore_schema::SchemaType>::schema(),
            ),
            ("kind", <ElaborationKind as ::livestore_schema::SchemaType>::schema()),
        ])
    }
}
impl ::livestore_schema::SchemaType for ElaborationKind {
    fn schema() -> ::livestore_schema::ValueSchema {
        <::std::string::String as ::livestore_schema::SchemaType>::schema()
    }
}
impl ::livestore_schema::SchemaType for Host {
    fn schema() -> ::livestore_schema::ValueSchema {
        <::std::string::String as ::livestore_schema::SchemaType>::schema()
    }
}
impl ::livestore_schema::SchemaType for Intent {
    fn schema() -> ::livestore_schema::ValueSchema {
        <::std::string::String as ::livestore_schema::SchemaType>::schema()
    }
}
impl ::livestore_schema::SchemaType for Key {
    fn schema() -> ::livestore_schema::ValueSchema {
        <::std::string::String as ::livestore_schema::SchemaType>::schema()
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
impl ::livestore_schema::SchemaType for Member {
    fn schema() -> ::livestore_schema::ValueSchema {
        <::std::string::String as ::livestore_schema::SchemaType>::schema()
    }
}
impl ::livestore_schema::SchemaType for Move {
    fn schema() -> ::livestore_schema::ValueSchema {
        ::livestore_schema::value_schema::struct_([
            ("intent", <Intent as ::livestore_schema::SchemaType>::schema()),
            (
                "signal",
                <::std::string::String as ::livestore_schema::SchemaType>::schema(),
            ),
        ])
    }
}
impl ::livestore_schema::SchemaType for NewIntent {
    fn schema() -> ::livestore_schema::ValueSchema {
        ::livestore_schema::value_schema::struct_([
            (
                "brief",
                <::std::string::String as ::livestore_schema::SchemaType>::schema(),
            ),
            ("name", <Intent as ::livestore_schema::SchemaType>::schema()),
            (
                "subject",
                <::std::string::String as ::livestore_schema::SchemaType>::schema(),
            ),
        ])
    }
}
impl ::livestore_schema::SchemaType for Parameters {
    fn schema() -> ::livestore_schema::ValueSchema {
        <::std::string::String as ::livestore_schema::SchemaType>::schema()
    }
}
impl ::livestore_schema::SchemaType for Question {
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
impl ::livestore_schema::SchemaType for Send {
    fn schema() -> ::livestore_schema::ValueSchema {
        <i64 as ::livestore_schema::SchemaType>::schema()
    }
}
impl ::livestore_schema::SchemaType for Window {
    fn schema() -> ::livestore_schema::ValueSchema {
        <::std::string::String as ::livestore_schema::SchemaType>::schema()
    }
}
impl ::livestore_schema::SchemaType for WindowHandedPlacesItem {
    fn schema() -> ::livestore_schema::ValueSchema {
        ::livestore_schema::value_schema::struct_([
            ("brief", <Brief as ::livestore_schema::SchemaType>::schema()),
            ("parameters", <Parameters as ::livestore_schema::SchemaType>::schema()),
            ("repository", <Repository as ::livestore_schema::SchemaType>::schema()),
        ])
    }
}
impl ::livestore_schema::SchemaType for WindowHandedPriority {
    fn schema() -> ::livestore_schema::ValueSchema {
        ::livestore_schema::value_schema::struct_([
            ("level", <Level as ::livestore_schema::SchemaType>::schema()),
            ("number", <i64 as ::livestore_schema::SchemaType>::schema()),
        ])
    }
}
/// The text of each file of the version, as the schema's folder
/// holds it.
pub const SCHEMA: ::weir_instance::Version<'static> = ::weir_instance::Version {
    number: 6,
    shared: ::std::option::Option::Some(
        "{\n  \"$schema\": \"https://json-schema.org/draft/2020-12/schema\",\n  \"$comment\": \"What version 6's events share: the host that made the act, when it was made, an inbox's records by their place, a capture's key, a rule's window by its name, a rule's name and a send's number for a rule's window; a rule's kind, a priority's level, and a place's repository, brief and parameters for a window's hand; and, for each act on a batch, the batch's name, a member's id, an intent in Boom by its name, a join or an attach of the batch, the question that a proposal asks, curation's words for a new intent, its choice of a first elaboration and of that elaboration's kind, and the hash of a member's signed answer in Boom.\",\n  \"$defs\": {\n    \"host\": {\n      \"description\": \"The host that made the act, by its name as the host's configuration gives it, else its short hostname.\",\n      \"type\": \"string\",\n      \"minLength\": 1\n    },\n    \"at\": {\n      \"description\": \"When the act was made.\",\n      \"type\": \"string\",\n      \"format\": \"date-time\"\n    },\n    \"key\": {\n      \"description\": \"A capture's key, as weir's capture contract gives it.\",\n      \"type\": \"string\",\n      \"minLength\": 1\n    },\n    \"window\": {\n      \"description\": \"A rule's window, by its name.\",\n      \"type\": \"string\",\n      \"minLength\": 1\n    },\n    \"rule\": {\n      \"description\": \"A rule of the keeper's policy, by its name.\",\n      \"type\": \"string\",\n      \"minLength\": 1\n    },\n    \"send\": {\n      \"description\": \"A send of an item, by its number, from 1.\",\n      \"type\": \"integer\",\n      \"minimum\": 1,\n      \"maximum\": 9007199254740991\n    },\n    \"records\": {\n      \"description\": \"The records weir formed for the act, in weir's text, each by its place under `inbox/`: the records added after the place's text where weir appends there, and the place's whole text elsewhere.\",\n      \"type\": \"array\",\n      \"items\": {\n        \"description\": \"One place's records.\",\n        \"type\": \"object\",\n        \"additionalProperties\": false,\n        \"required\": [\"place\", \"text\"],\n        \"properties\": {\n          \"place\": {\n            \"description\": \"The place's path, under `inbox/`, as weir's layout gives it.\",\n            \"type\": \"string\",\n            \"pattern\": \"^inbox/.+\"\n          },\n          \"text\": {\n            \"description\": \"The place's records, in weir's text.\",\n            \"type\": \"string\"\n          }\n        }\n      }\n    },\n    \"kind\": {\n      \"description\": \"The rule's kind by its identity, `<source>/<name>@<version>`: its source and name each one to 64 of ASCII letters, digits, `.`, `_` and `-`, and its version a positive whole number; or null for a person's turn.\",\n      \"type\": [\"string\", \"null\"],\n      \"pattern\": \"^[A-Za-z0-9._-]{1,64}/[A-Za-z0-9._-]{1,64}@[1-9][0-9]{0,14}$\"\n    },\n    \"level\": {\n      \"description\": \"A priority's level, as the keeper's policy names it.\",\n      \"type\": \"string\",\n      \"enum\": [\"low\", \"normal\", \"elevated\", \"high\", \"urgent\"]\n    },\n    \"repository\": {\n      \"description\": \"A repository by its `owner/name`, as the forge names it.\",\n      \"type\": \"string\",\n      \"maxLength\": 200,\n      \"pattern\": \"^[A-Za-z0-9][A-Za-z0-9_.-]*/[A-Za-z0-9_.-]+$\"\n    },\n    \"brief\": {\n      \"description\": \"A place's brief, of its signals' excerpts, held inline: empty for an item with no signal.\",\n      \"type\": \"string\",\n      \"maxLength\": 8000\n    },\n    \"parameters\": {\n      \"description\": \"A place's parameters as text, the facts of each of its signals, which the planner hands on byte for byte and never reads.\",\n      \"type\": \"string\",\n      \"maxLength\": 16384\n    },\n    \"batch\": {\n      \"description\": \"A batch of moves, by its name as weir names it: one character or more, with no `/`.\",\n      \"type\": \"string\",\n      \"pattern\": \"^[^/]+$\"\n    },\n    \"member\": {\n      \"description\": \"The member's id.\",\n      \"type\": \"string\",\n      \"minLength\": 1,\n      \"maxLength\": 200\n    },\n    \"intent\": {\n      \"description\": \"An intent in Boom, by its name alone, kebab case, as Boom's store names an intent: an intent keeps one name for life, and a signal joins the intent, whatever version of it stands.\",\n      \"type\": \"string\",\n      \"pattern\": \"^[a-z0-9]+(-[a-z0-9]+)*$\"\n    },\n    \"move\": {\n      \"description\": \"A join or an attach of a batch: the signal it moves and the intent in Boom it names.\",\n      \"type\": \"object\",\n      \"additionalProperties\": false,\n      \"required\": [\"signal\", \"intent\"],\n      \"properties\": {\n        \"signal\": {\n          \"description\": \"The signal, `<key>#<n>`, as a take's join gives it.\",\n          \"type\": \"string\",\n          \"minLength\": 1\n        },\n        \"intent\": {\n          \"description\": \"The intent that a join joins the signal into, or that an attach adds the signal to.\",\n          \"$ref\": \"#/$defs/intent\"\n        }\n      }\n    },\n    \"question\": {\n      \"description\": \"The question that a proposed batch asks a member, by its id: a UUID version 7, hyphenated and in lower case, which millpond makes when it first asks the question. A batch that replaces another names the same question, so the question's card keeps its place on the rail.\",\n      \"type\": \"string\",\n      \"pattern\": \"^[0-9a-f]{8}-[0-9a-f]{4}-7[0-9a-f]{3}-[89ab][0-9a-f]{3}-[0-9a-f]{12}$\"\n    },\n    \"new_intent\": {\n      \"description\": \"Curation's words for a new intent, which a join of the batch names: a proposal, since Boom alone keeps the intent.\",\n      \"type\": \"object\",\n      \"additionalProperties\": false,\n      \"required\": [\"name\", \"subject\", \"brief\"],\n      \"properties\": {\n        \"name\": {\n          \"description\": \"The new intent's name, one that a join of the batch names.\",\n          \"$ref\": \"#/$defs/intent\"\n        },\n        \"subject\": {\n          \"description\": \"The intent in one line, as Boom's `subject` holds it.\",\n          \"type\": \"string\",\n          \"minLength\": 1\n        },\n        \"brief\": {\n          \"description\": \"The intent's brief, in Markdown.\",\n          \"type\": \"string\",\n          \"minLength\": 1\n        }\n      }\n    },\n    \"elaboration\": {\n      \"description\": \"Curation's choice of a first elaboration of one or more new intents of the batch.\",\n      \"type\": \"object\",\n      \"additionalProperties\": false,\n      \"required\": [\"kind\", \"intents\"],\n      \"properties\": {\n        \"kind\": {\n          \"description\": \"The kind that the elaboration runs as.\",\n          \"$ref\": \"#/$defs/elaboration_kind\"\n        },\n        \"intents\": {\n          \"description\": \"The new intents that the elaboration covers, one or more, each by its name, one that a join of the batch names.\",\n          \"type\": \"array\",\n          \"minItems\": 1,\n          \"items\": {\n            \"$ref\": \"#/$defs/intent\"\n          }\n        }\n      }\n    },\n    \"elaboration_kind\": {\n      \"description\": \"An elaboration's kind, by the name the drive gives it and with no version: the launch picks the kind's version.\",\n      \"type\": \"string\",\n      \"minLength\": 1,\n      \"maxLength\": 200,\n      \"pattern\": \"^[^@]+$\"\n    },\n    \"answer_hash\": {\n      \"description\": \"The act hash of the member's signed answer to the intent in Boom, its `v7.IntentAnswered`: the SHA-256 of the answer's signed bytes, as 64 lowercase hex digits.\",\n      \"type\": \"string\",\n      \"pattern\": \"^[0-9a-f]{64}$\"\n    }\n  }\n}\n",
    ),
    files: &[
        (
            "BatchAnswered",
            "{\n  \"$schema\": \"https://json-schema.org/draft/2020-12/schema\",\n  \"title\": \"A batch answered\",\n  \"description\": \"A member accepted or declined a batch that curation proposed. The answer adds the batch's decision to its records: an accept makes the batch's moves stand whole, and a decline makes none stand. The event names the batch that the member read, never its question, so an answer to a replaced batch does not count for the batch that replaced it.\",\n  \"x-permission\": \"boomdrive.capture.write\",\n  \"type\": \"object\",\n  \"additionalProperties\": false,\n  \"required\": [\"batch\", \"member\", \"at\", \"answer\", \"joins\", \"attaches\", \"records\"],\n  \"properties\": {\n    \"batch\": {\n      \"description\": \"The batch answered, as the member read it.\",\n      \"$ref\": \"shared.schema.json#/$defs/batch\"\n    },\n    \"member\": {\n      \"description\": \"The member who answered the batch, and the event's maker.\",\n      \"$ref\": \"shared.schema.json#/$defs/member\"\n    },\n    \"at\": {\n      \"$ref\": \"shared.schema.json#/$defs/at\"\n    },\n    \"answer\": {\n      \"description\": \"The member's answer: `accept`, by which the batch's moves stand, or `decline`, by which none does.\",\n      \"type\": \"string\",\n      \"enum\": [\"accept\", \"decline\"]\n    },\n    \"joins\": {\n      \"description\": \"The joins that the answer makes stand, in the batch's order: the batch's own for an accept, and none for a decline.\",\n      \"type\": \"array\",\n      \"items\": {\n        \"$ref\": \"shared.schema.json#/$defs/move\"\n      }\n    },\n    \"attaches\": {\n      \"description\": \"The attaches that the answer makes stand, in the batch's order: the batch's own for an accept, and none for a decline.\",\n      \"type\": \"array\",\n      \"items\": {\n        \"$ref\": \"shared.schema.json#/$defs/move\"\n      }\n    },\n    \"records\": {\n      \"description\": \"The records weir formed for the answer, in weir's text, each by its place under `inbox/`: the batch's `weir-batch/1` decision added to its file under `inbox/moves/batches/`, `stands: yes` for an accept and `stands: no` for a decline, and, for an accept alone, the batch's `weir-move/1` moves added to `inbox/moves/moves.rec`.\",\n      \"$ref\": \"shared.schema.json#/$defs/records\"\n    }\n  },\n  \"examples\": [\n    {\n      \"batch\": \"2026-12-18-b\",\n      \"member\": \"member-7f3a\",\n      \"at\": \"2026-12-18T11:30:00Z\",\n      \"answer\": \"accept\",\n      \"joins\": [\n        {\n          \"signal\": \"mcp/dlv-8b2e4d6f0a1c3e5b7d9f2a4c6e8b0d13#1\",\n          \"intent\": \"orders-exported-as-csv\"\n        },\n        {\n          \"signal\": \"palette/dlv-5c7e9a1b3d5f7092b4d6e8fa1c3e5072#1\",\n          \"intent\": \"orders-exported-as-csv\"\n        },\n        {\n          \"signal\": \"mcp/dlv-c1d3e5f7092b4a6c8e0f1a3b5c7d9e2f#1\",\n          \"intent\": \"exports-arrive-overnight\"\n        }\n      ],\n      \"attaches\": [\n        {\n          \"signal\": \"palette/dlv-3f9c2a7e5b1d4c8a9e0f6b2d7a4c1e85#1\",\n          \"intent\": \"nightly-exports-for-globex\"\n        }\n      ],\n      \"records\": [\n        {\n          \"place\": \"inbox/moves/batches/2026-12-18-b.rec\",\n          \"text\": \"format: weir-batch/1\\nbatch: 2026-12-18-b\\nstands: yes\\ndecided_by: member-7f3a\\ndecided_at: 2026-12-18T11:30:00Z\\n\"\n        },\n        {\n          \"place\": \"inbox/moves/moves.rec\",\n          \"text\": \"format: weir-move/1\\nsignal: mcp/dlv-8b2e4d6f0a1c3e5b7d9f2a4c6e8b0d13#1\\nmove: join\\ntarget: orders-exported-as-csv\\nby: curation\\nat: 2026-12-18T11:00:00Z\\nbatch: 2026-12-18-b\\n\\nformat: weir-move/1\\nsignal: palette/dlv-5c7e9a1b3d5f7092b4d6e8fa1c3e5072#1\\nmove: join\\ntarget: orders-exported-as-csv\\nby: curation\\nat: 2026-12-18T11:00:00Z\\nbatch: 2026-12-18-b\\n\\nformat: weir-move/1\\nsignal: mcp/dlv-c1d3e5f7092b4a6c8e0f1a3b5c7d9e2f#1\\nmove: join\\ntarget: exports-arrive-overnight\\nby: curation\\nat: 2026-12-18T11:00:00Z\\nbatch: 2026-12-18-b\\n\\nformat: weir-move/1\\nsignal: palette/dlv-3f9c2a7e5b1d4c8a9e0f6b2d7a4c1e85#1\\nmove: attach\\ntarget: nightly-exports-for-globex\\nby: curation\\nat: 2026-12-18T11:00:00Z\\nbatch: 2026-12-18-b\\n\"\n        }\n      ]\n    },\n    {\n      \"batch\": \"2026-12-18-b\",\n      \"member\": \"member-7f3a\",\n      \"at\": \"2026-12-18T11:30:00Z\",\n      \"answer\": \"decline\",\n      \"joins\": [],\n      \"attaches\": [],\n      \"records\": [\n        {\n          \"place\": \"inbox/moves/batches/2026-12-18-b.rec\",\n          \"text\": \"format: weir-batch/1\\nbatch: 2026-12-18-b\\nstands: no\\ndecided_by: member-7f3a\\ndecided_at: 2026-12-18T11:30:00Z\\n\"\n        }\n      ]\n    }\n  ]\n}\n",
        ),
        (
            "BatchApplied",
            "{\n  \"$schema\": \"https://json-schema.org/draft/2020-12/schema\",\n  \"title\": \"A batch applied\",\n  \"description\": \"A host wrote the moves of a member's reject or split of an intent in Boom, whole, as one batch that stands once written. A reject's batch holds drops alone, so no join and no attach; a split's joins each signal into one of the split's two intents. Each move replaces its signal's standing move, by its number in weir's text. The member's signed answer in Boom, which `answer_hash` names, says who acted and whether it is a reject or a split.\",\n  \"x-permission\": \"millpond.apply\",\n  \"type\": \"object\",\n  \"additionalProperties\": false,\n  \"required\": [\"batch\", \"host\", \"at\", \"answer_hash\", \"joins\", \"attaches\", \"records\"],\n  \"properties\": {\n    \"batch\": {\n      \"description\": \"The batch applied.\",\n      \"$ref\": \"shared.schema.json#/$defs/batch\"\n    },\n    \"host\": {\n      \"$ref\": \"shared.schema.json#/$defs/host\"\n    },\n    \"at\": {\n      \"$ref\": \"shared.schema.json#/$defs/at\"\n    },\n    \"answer_hash\": {\n      \"$ref\": \"shared.schema.json#/$defs/answer_hash\"\n    },\n    \"joins\": {\n      \"description\": \"The batch's joins, all standing, in the batch's order: each signal that it joins into an intent, and none for a reject.\",\n      \"type\": \"array\",\n      \"items\": {\n        \"$ref\": \"shared.schema.json#/$defs/move\"\n      }\n    },\n    \"attaches\": {\n      \"description\": \"The batch's attaches, all standing, in the batch's order: each signal that it adds to an intent in progress, and none for a reject.\",\n      \"type\": \"array\",\n      \"items\": {\n        \"$ref\": \"shared.schema.json#/$defs/move\"\n      }\n    },\n    \"records\": {\n      \"description\": \"The records weir formed for the batch, in weir's text, each by its place under `inbox/`: the batch's whole file under `inbox/moves/batches/`, its `weir-batch/1` proposal, its `weir-move/1` moves and its decision `stands: yes`, and its moves added to `inbox/moves/moves.rec`.\",\n      \"$ref\": \"shared.schema.json#/$defs/records\"\n    }\n  },\n  \"examples\": [\n    {\n      \"batch\": \"2026-12-18-d\",\n      \"host\": \"deneb\",\n      \"at\": \"2026-12-18T13:00:00Z\",\n      \"answer_hash\": \"084e990a49ba65e622926853785e0ed05c63fc7fbf798a26e8242b5ee3d7ce9f\",\n      \"joins\": [],\n      \"attaches\": [],\n      \"records\": [\n        {\n          \"place\": \"inbox/moves/batches/2026-12-18-d.rec\",\n          \"text\": \"format: weir-batch/1\\nbatch: 2026-12-18-d\\nproposed_by: millpond\\nproposed_at: 2026-12-18T13:00:00Z\\n\\nformat: weir-move/1\\nsignal: mcp/dlv-c1d3e5f7092b4a6c8e0f1a3b5c7d9e2f#1\\nmove: drop\\ntarget: the intent exports-arrive-overnight was rejected\\nnote: the intent exports-arrive-overnight was rejected\\nby: millpond\\nat: 2026-12-18T13:00:00Z\\nbatch: 2026-12-18-d\\nreplaces: 1\\n\\nformat: weir-batch/1\\nbatch: 2026-12-18-d\\nstands: yes\\ndecided_by: millpond\\ndecided_at: 2026-12-18T13:00:00Z\\n\"\n        },\n        {\n          \"place\": \"inbox/moves/moves.rec\",\n          \"text\": \"format: weir-move/1\\nsignal: mcp/dlv-c1d3e5f7092b4a6c8e0f1a3b5c7d9e2f#1\\nmove: drop\\ntarget: the intent exports-arrive-overnight was rejected\\nnote: the intent exports-arrive-overnight was rejected\\nby: millpond\\nat: 2026-12-18T13:00:00Z\\nbatch: 2026-12-18-d\\nreplaces: 1\\n\"\n        }\n      ]\n    },\n    {\n      \"batch\": \"2026-12-18-e\",\n      \"host\": \"deneb\",\n      \"at\": \"2026-12-18T13:05:00Z\",\n      \"answer_hash\": \"ad1a64057f9ab34fecfe3f4ee78660bb0316dbda9370581ffbeb1e8bddf3d598\",\n      \"joins\": [\n        {\n          \"signal\": \"mcp/dlv-8b2e4d6f0a1c3e5b7d9f2a4c6e8b0d13#1\",\n          \"intent\": \"orders-exported-from-the-page\"\n        },\n        {\n          \"signal\": \"palette/dlv-5c7e9a1b3d5f7092b4d6e8fa1c3e5072#1\",\n          \"intent\": \"orders-exported-on-a-schedule\"\n        }\n      ],\n      \"attaches\": [],\n      \"records\": [\n        {\n          \"place\": \"inbox/moves/batches/2026-12-18-e.rec\",\n          \"text\": \"format: weir-batch/1\\nbatch: 2026-12-18-e\\nproposed_by: millpond\\nproposed_at: 2026-12-18T13:05:00Z\\n\\nformat: weir-move/1\\nsignal: mcp/dlv-8b2e4d6f0a1c3e5b7d9f2a4c6e8b0d13#1\\nmove: join\\ntarget: orders-exported-from-the-page\\nby: millpond\\nat: 2026-12-18T13:05:00Z\\nbatch: 2026-12-18-e\\nreplaces: 1\\n\\nformat: weir-move/1\\nsignal: palette/dlv-5c7e9a1b3d5f7092b4d6e8fa1c3e5072#1\\nmove: join\\ntarget: orders-exported-on-a-schedule\\nby: millpond\\nat: 2026-12-18T13:05:00Z\\nbatch: 2026-12-18-e\\nreplaces: 1\\n\\nformat: weir-batch/1\\nbatch: 2026-12-18-e\\nstands: yes\\ndecided_by: millpond\\ndecided_at: 2026-12-18T13:05:00Z\\n\"\n        },\n        {\n          \"place\": \"inbox/moves/moves.rec\",\n          \"text\": \"format: weir-move/1\\nsignal: mcp/dlv-8b2e4d6f0a1c3e5b7d9f2a4c6e8b0d13#1\\nmove: join\\ntarget: orders-exported-from-the-page\\nby: millpond\\nat: 2026-12-18T13:05:00Z\\nbatch: 2026-12-18-e\\nreplaces: 1\\n\\nformat: weir-move/1\\nsignal: palette/dlv-5c7e9a1b3d5f7092b4d6e8fa1c3e5072#1\\nmove: join\\ntarget: orders-exported-on-a-schedule\\nby: millpond\\nat: 2026-12-18T13:05:00Z\\nbatch: 2026-12-18-e\\nreplaces: 1\\n\"\n        }\n      ]\n    }\n  ]\n}\n",
        ),
        (
            "BatchProposed",
            "{\n  \"$schema\": \"https://json-schema.org/draft/2020-12/schema\",\n  \"title\": \"A batch proposed\",\n  \"description\": \"Curation proposed a batch of moves on the inbox's signals, none of which stands until a member accepts the batch or changes it. Each join and each attach of the batch names its signal and the intent in Boom by the intent's name; the batch's other moves stand in its records alone. The event also holds curation's words for each new intent and its choice of each first elaboration, both proposals: Boom alone keeps an intent.\",\n  \"x-permission\": \"millpond.curate\",\n  \"type\": \"object\",\n  \"additionalProperties\": false,\n  \"required\": [\n    \"batch\",\n    \"question\",\n    \"replaces\",\n    \"host\",\n    \"at\",\n    \"joins\",\n    \"attaches\",\n    \"intents\",\n    \"elaborations\",\n    \"records\"\n  ],\n  \"properties\": {\n    \"batch\": {\n      \"description\": \"The batch proposed.\",\n      \"$ref\": \"shared.schema.json#/$defs/batch\"\n    },\n    \"question\": {\n      \"description\": \"The question that the batch asks a member. millpond makes its id when it first asks the question, and a batch that replaces another names the same question.\",\n      \"$ref\": \"shared.schema.json#/$defs/question\"\n    },\n    \"replaces\": {\n      \"description\": \"The name of curation's waiting batch that this one replaces, or null where it replaces none. The same write gives the replaced batch `stands: no`, in this event's records.\",\n      \"type\": [\"string\", \"null\"],\n      \"pattern\": \"^[^/]+$\"\n    },\n    \"host\": {\n      \"$ref\": \"shared.schema.json#/$defs/host\"\n    },\n    \"at\": {\n      \"$ref\": \"shared.schema.json#/$defs/at\"\n    },\n    \"joins\": {\n      \"description\": \"The batch's joins, in the batch's order: each signal that it joins into an intent.\",\n      \"type\": \"array\",\n      \"items\": {\n        \"$ref\": \"shared.schema.json#/$defs/move\"\n      }\n    },\n    \"attaches\": {\n      \"description\": \"The batch's attaches, in the batch's order: each signal that it adds to an intent in progress.\",\n      \"type\": \"array\",\n      \"items\": {\n        \"$ref\": \"shared.schema.json#/$defs/move\"\n      }\n    },\n    \"intents\": {\n      \"description\": \"Curation's words for each new intent that a join of the batch names. A join into an intent that Boom already holds as proposed has no entry, and the list is empty where the batch names no new intent.\",\n      \"type\": \"array\",\n      \"items\": {\n        \"$ref\": \"shared.schema.json#/$defs/new_intent\"\n      }\n    },\n    \"elaborations\": {\n      \"description\": \"Curation's choice of each first elaboration of the batch's new intents, empty where it makes none. A new intent that no entry covers takes the drive's default.\",\n      \"type\": \"array\",\n      \"items\": {\n        \"$ref\": \"shared.schema.json#/$defs/elaboration\"\n      }\n    },\n    \"records\": {\n      \"description\": \"The records weir formed for the proposal, in weir's text, each by its place under `inbox/`: the batch's file under `inbox/moves/batches/`, its `weir-batch/1` proposal and its `weir-move/1` moves, none of them standing, and, where the batch replaces another, the replaced batch's `weir-batch/1` decision `stands: no`, added to that batch's file.\",\n      \"$ref\": \"shared.schema.json#/$defs/records\"\n    }\n  },\n  \"examples\": [\n    {\n      \"batch\": \"2026-12-18-a\",\n      \"question\": \"01a28861-2e80-7c3e-9a41-5d8f2b6e0c17\",\n      \"replaces\": null,\n      \"host\": \"deneb\",\n      \"at\": \"2026-12-18T09:00:00Z\",\n      \"joins\": [\n        {\n          \"signal\": \"mcp/dlv-8b2e4d6f0a1c3e5b7d9f2a4c6e8b0d13#1\",\n          \"intent\": \"orders-exported-as-csv\"\n        }\n      ],\n      \"attaches\": [\n        {\n          \"signal\": \"palette/dlv-3f9c2a7e5b1d4c8a9e0f6b2d7a4c1e85#1\",\n          \"intent\": \"nightly-exports-for-globex\"\n        }\n      ],\n      \"intents\": [\n        {\n          \"name\": \"orders-exported-as-csv\",\n          \"subject\": \"A member exports a drive's orders as CSV\",\n          \"brief\": \"## What the signals ask\\n\\n- A CSV of the orders that the page lists\\n\"\n        }\n      ],\n      \"elaborations\": [\n        {\n          \"kind\": \"research\",\n          \"intents\": [\"orders-exported-as-csv\"]\n        }\n      ],\n      \"records\": [\n        {\n          \"place\": \"inbox/moves/batches/2026-12-18-a.rec\",\n          \"text\": \"format: weir-batch/1\\nbatch: 2026-12-18-a\\nproposed_by: curation\\nproposed_at: 2026-12-18T09:00:00Z\\n\\nformat: weir-move/1\\nsignal: mcp/dlv-8b2e4d6f0a1c3e5b7d9f2a4c6e8b0d13#1\\nmove: join\\ntarget: orders-exported-as-csv\\nby: curation\\nat: 2026-12-18T09:00:00Z\\nbatch: 2026-12-18-a\\n\\nformat: weir-move/1\\nsignal: palette/dlv-3f9c2a7e5b1d4c8a9e0f6b2d7a4c1e85#1\\nmove: attach\\ntarget: nightly-exports-for-globex\\nby: curation\\nat: 2026-12-18T09:00:00Z\\nbatch: 2026-12-18-a\\n\"\n        }\n      ]\n    },\n    {\n      \"batch\": \"2026-12-18-b\",\n      \"question\": \"01a28861-2e80-7c3e-9a41-5d8f2b6e0c17\",\n      \"replaces\": \"2026-12-18-a\",\n      \"host\": \"deneb\",\n      \"at\": \"2026-12-18T11:00:00Z\",\n      \"joins\": [\n        {\n          \"signal\": \"mcp/dlv-8b2e4d6f0a1c3e5b7d9f2a4c6e8b0d13#1\",\n          \"intent\": \"orders-exported-as-csv\"\n        },\n        {\n          \"signal\": \"palette/dlv-5c7e9a1b3d5f7092b4d6e8fa1c3e5072#1\",\n          \"intent\": \"orders-exported-as-csv\"\n        },\n        {\n          \"signal\": \"mcp/dlv-c1d3e5f7092b4a6c8e0f1a3b5c7d9e2f#1\",\n          \"intent\": \"exports-arrive-overnight\"\n        }\n      ],\n      \"attaches\": [\n        {\n          \"signal\": \"palette/dlv-3f9c2a7e5b1d4c8a9e0f6b2d7a4c1e85#1\",\n          \"intent\": \"nightly-exports-for-globex\"\n        }\n      ],\n      \"intents\": [\n        {\n          \"name\": \"orders-exported-as-csv\",\n          \"subject\": \"A member exports a drive's orders as CSV\",\n          \"brief\": \"## What the signals ask\\n\\n- A CSV of the orders that the page lists\\n- The same CSV each Monday, with no click\\n\"\n        },\n        {\n          \"name\": \"exports-arrive-overnight\",\n          \"subject\": \"An export asked for in the evening is there by morning\",\n          \"brief\": \"## What the signal asks\\n\\n- A large export runs overnight and waits in the morning\\n\"\n        }\n      ],\n      \"elaborations\": [\n        {\n          \"kind\": \"research\",\n          \"intents\": [\"orders-exported-as-csv\", \"exports-arrive-overnight\"]\n        }\n      ],\n      \"records\": [\n        {\n          \"place\": \"inbox/moves/batches/2026-12-18-a.rec\",\n          \"text\": \"format: weir-batch/1\\nbatch: 2026-12-18-a\\nstands: no\\ndecided_by: curation\\ndecided_at: 2026-12-18T11:00:00Z\\n\"\n        },\n        {\n          \"place\": \"inbox/moves/batches/2026-12-18-b.rec\",\n          \"text\": \"format: weir-batch/1\\nbatch: 2026-12-18-b\\nproposed_by: curation\\nproposed_at: 2026-12-18T11:00:00Z\\n\\nformat: weir-move/1\\nsignal: mcp/dlv-8b2e4d6f0a1c3e5b7d9f2a4c6e8b0d13#1\\nmove: join\\ntarget: orders-exported-as-csv\\nby: curation\\nat: 2026-12-18T11:00:00Z\\nbatch: 2026-12-18-b\\n\\nformat: weir-move/1\\nsignal: palette/dlv-5c7e9a1b3d5f7092b4d6e8fa1c3e5072#1\\nmove: join\\ntarget: orders-exported-as-csv\\nby: curation\\nat: 2026-12-18T11:00:00Z\\nbatch: 2026-12-18-b\\n\\nformat: weir-move/1\\nsignal: mcp/dlv-c1d3e5f7092b4a6c8e0f1a3b5c7d9e2f#1\\nmove: join\\ntarget: exports-arrive-overnight\\nby: curation\\nat: 2026-12-18T11:00:00Z\\nbatch: 2026-12-18-b\\n\\nformat: weir-move/1\\nsignal: palette/dlv-3f9c2a7e5b1d4c8a9e0f6b2d7a4c1e85#1\\nmove: attach\\ntarget: nightly-exports-for-globex\\nby: curation\\nat: 2026-12-18T11:00:00Z\\nbatch: 2026-12-18-b\\n\"\n        }\n      ]\n    }\n  ]\n}\n",
        ),
        (
            "BatchWritten",
            "{\n  \"$schema\": \"https://json-schema.org/draft/2020-12/schema\",\n  \"title\": \"A batch written\",\n  \"description\": \"A member changed a batch that curation proposed: the member's new batch, written whole in their name, which stands once written and replaces curation's. Each join and each attach of the new batch names its signal and the intent in Boom by the intent's name; the batch's other moves stand in its records alone. Curation's words for a new intent that the member keeps stay on the replaced batch's `v6.BatchProposed`, which `replaces` leads to.\",\n  \"x-permission\": \"boomdrive.capture.write\",\n  \"type\": \"object\",\n  \"additionalProperties\": false,\n  \"required\": [\"batch\", \"member\", \"at\", \"replaces\", \"joins\", \"attaches\", \"records\"],\n  \"properties\": {\n    \"batch\": {\n      \"description\": \"The member's new batch.\",\n      \"$ref\": \"shared.schema.json#/$defs/batch\"\n    },\n    \"member\": {\n      \"description\": \"The member who changed the batch, and the event's maker.\",\n      \"$ref\": \"shared.schema.json#/$defs/member\"\n    },\n    \"at\": {\n      \"$ref\": \"shared.schema.json#/$defs/at\"\n    },\n    \"replaces\": {\n      \"description\": \"The name of curation's batch that this one replaces. The same write gives the replaced batch `stands: no`, in this event's records.\",\n      \"$ref\": \"shared.schema.json#/$defs/batch\"\n    },\n    \"joins\": {\n      \"description\": \"The new batch's joins, all standing, in the batch's order: each signal that it joins into an intent.\",\n      \"type\": \"array\",\n      \"items\": {\n        \"$ref\": \"shared.schema.json#/$defs/move\"\n      }\n    },\n    \"attaches\": {\n      \"description\": \"The new batch's attaches, all standing, in the batch's order: each signal that it adds to an intent in progress.\",\n      \"type\": \"array\",\n      \"items\": {\n        \"$ref\": \"shared.schema.json#/$defs/move\"\n      }\n    },\n    \"records\": {\n      \"description\": \"The records weir formed for the change, in weir's text, each by its place under `inbox/`: the replaced batch's `weir-batch/1` decision `stands: no` added to its file under `inbox/moves/batches/`; the new batch's whole file there, its `weir-batch/1` proposal, its `weir-move/1` moves and its decision `stands: yes`; and its moves added to `inbox/moves/moves.rec`, each made by the member.\",\n      \"$ref\": \"shared.schema.json#/$defs/records\"\n    }\n  },\n  \"examples\": [\n    {\n      \"batch\": \"2026-12-18-c\",\n      \"member\": \"member-7f3a\",\n      \"at\": \"2026-12-18T11:30:00Z\",\n      \"replaces\": \"2026-12-18-b\",\n      \"joins\": [\n        {\n          \"signal\": \"mcp/dlv-8b2e4d6f0a1c3e5b7d9f2a4c6e8b0d13#1\",\n          \"intent\": \"orders-exported-as-csv\"\n        },\n        {\n          \"signal\": \"palette/dlv-5c7e9a1b3d5f7092b4d6e8fa1c3e5072#1\",\n          \"intent\": \"orders-exported-as-csv\"\n        }\n      ],\n      \"attaches\": [\n        {\n          \"signal\": \"palette/dlv-3f9c2a7e5b1d4c8a9e0f6b2d7a4c1e85#1\",\n          \"intent\": \"nightly-exports-for-globex\"\n        }\n      ],\n      \"records\": [\n        {\n          \"place\": \"inbox/moves/batches/2026-12-18-b.rec\",\n          \"text\": \"format: weir-batch/1\\nbatch: 2026-12-18-b\\nstands: no\\ndecided_by: member-7f3a\\ndecided_at: 2026-12-18T11:30:00Z\\n\"\n        },\n        {\n          \"place\": \"inbox/moves/batches/2026-12-18-c.rec\",\n          \"text\": \"format: weir-batch/1\\nbatch: 2026-12-18-c\\nproposed_by: member-7f3a\\nproposed_at: 2026-12-18T11:30:00Z\\n\\nformat: weir-move/1\\nsignal: mcp/dlv-8b2e4d6f0a1c3e5b7d9f2a4c6e8b0d13#1\\nmove: join\\ntarget: orders-exported-as-csv\\nby: member-7f3a\\nat: 2026-12-18T11:30:00Z\\nbatch: 2026-12-18-c\\n\\nformat: weir-move/1\\nsignal: palette/dlv-5c7e9a1b3d5f7092b4d6e8fa1c3e5072#1\\nmove: join\\ntarget: orders-exported-as-csv\\nby: member-7f3a\\nat: 2026-12-18T11:30:00Z\\nbatch: 2026-12-18-c\\n\\nformat: weir-move/1\\nsignal: palette/dlv-3f9c2a7e5b1d4c8a9e0f6b2d7a4c1e85#1\\nmove: attach\\ntarget: nightly-exports-for-globex\\nby: member-7f3a\\nat: 2026-12-18T11:30:00Z\\nbatch: 2026-12-18-c\\n\\nformat: weir-batch/1\\nbatch: 2026-12-18-c\\nstands: yes\\ndecided_by: member-7f3a\\ndecided_at: 2026-12-18T11:30:00Z\\n\"\n        },\n        {\n          \"place\": \"inbox/moves/moves.rec\",\n          \"text\": \"format: weir-move/1\\nsignal: mcp/dlv-8b2e4d6f0a1c3e5b7d9f2a4c6e8b0d13#1\\nmove: join\\ntarget: orders-exported-as-csv\\nby: member-7f3a\\nat: 2026-12-18T11:30:00Z\\nbatch: 2026-12-18-c\\n\\nformat: weir-move/1\\nsignal: palette/dlv-5c7e9a1b3d5f7092b4d6e8fa1c3e5072#1\\nmove: join\\ntarget: orders-exported-as-csv\\nby: member-7f3a\\nat: 2026-12-18T11:30:00Z\\nbatch: 2026-12-18-c\\n\\nformat: weir-move/1\\nsignal: palette/dlv-3f9c2a7e5b1d4c8a9e0f6b2d7a4c1e85#1\\nmove: attach\\ntarget: nightly-exports-for-globex\\nby: member-7f3a\\nat: 2026-12-18T11:30:00Z\\nbatch: 2026-12-18-c\\n\"\n        }\n      ]\n    }\n  ]\n}\n",
        ),
        (
            "CaptureTaken",
            "{\n  \"$schema\": \"https://json-schema.org/draft/2020-12/schema\",\n  \"title\": \"A capture taken\",\n  \"description\": \"A capture was taken into the inbox by a run of an adapter or by the intake, in one write with its own signal and its rule's move or wait. millpond writes it in place of `v5.CaptureTaken`, and keeps a rule's wait until a capture answers it. A capture that answers a wait has no own signal, and its rule's join or wait is of the signal that waits.\",\n  \"x-permission\": \"millpond.take\",\n  \"type\": \"object\",\n  \"additionalProperties\": false,\n  \"required\": [\"key\", \"host\", \"at\", \"adapter\", \"join\", \"wait\", \"answers\", \"records\"],\n  \"properties\": {\n    \"key\": {\n      \"description\": \"The capture's key.\",\n      \"$ref\": \"shared.schema.json#/$defs/key\"\n    },\n    \"host\": {\n      \"$ref\": \"shared.schema.json#/$defs/host\"\n    },\n    \"at\": {\n      \"$ref\": \"shared.schema.json#/$defs/at\"\n    },\n    \"adapter\": {\n      \"description\": \"The adapter whose run offered the capture, or null where the intake took it.\",\n      \"type\": [\"string\", \"null\"],\n      \"minLength\": 1\n    },\n    \"join\": {\n      \"description\": \"The move by which the capture's rule joined a signal to the rule's window, or null where no rule joined one.\",\n      \"type\": [\"object\", \"null\"],\n      \"additionalProperties\": false,\n      \"required\": [\"signal\", \"window\", \"rule\"],\n      \"properties\": {\n        \"signal\": {\n          \"description\": \"The signal joined: the capture's own, `<key>#1`, or, for a capture that answers a wait, the signal that waits.\",\n          \"type\": \"string\",\n          \"minLength\": 1\n        },\n        \"window\": {\n          \"description\": \"The window it joined.\",\n          \"$ref\": \"shared.schema.json#/$defs/window\"\n        },\n        \"rule\": {\n          \"description\": \"The rule that joined it.\",\n          \"$ref\": \"shared.schema.json#/$defs/rule\"\n        }\n      }\n    },\n    \"wait\": {\n      \"description\": \"The rule's wait that the take handed in place of its move, which millpond keeps until a capture answers it, or null where no rule waits.\",\n      \"type\": [\"object\", \"null\"],\n      \"additionalProperties\": false,\n      \"required\": [\"signal\", \"rule\", \"until\"],\n      \"properties\": {\n        \"signal\": {\n          \"description\": \"The signal that waits: the capture's own, `<key>#1`, or, for a capture that answers a wait, the signal that waited on it.\",\n          \"type\": \"string\",\n          \"minLength\": 1\n        },\n        \"rule\": {\n          \"description\": \"The rule that waits.\",\n          \"$ref\": \"shared.schema.json#/$defs/rule\"\n        },\n        \"until\": {\n          \"description\": \"The instant the rule's match holds at, in RFC 3339 in UTC.\",\n          \"type\": \"string\",\n          \"format\": \"date-time\",\n          \"pattern\": \"^[0-9]{4}-[0-9]{2}-[0-9]{2}T[0-9]{2}:[0-9]{2}:[0-9]{2}(\\\\.[0-9]{1,9})?Z$\"\n        }\n      }\n    },\n    \"answers\": {\n      \"description\": \"The wait that the capture answers, as its record's `wait_rule` and `wait_signal` name it, or null where it answers none.\",\n      \"type\": [\"object\", \"null\"],\n      \"additionalProperties\": false,\n      \"required\": [\"rule\", \"signal\"],\n      \"properties\": {\n        \"rule\": {\n          \"description\": \"The rule that waits, the record's `wait_rule`.\",\n          \"$ref\": \"shared.schema.json#/$defs/rule\"\n        },\n        \"signal\": {\n          \"description\": \"The signal that waits, the record's `wait_signal`.\",\n          \"type\": \"string\",\n          \"minLength\": 1\n        }\n      }\n    },\n    \"records\": {\n      \"description\": \"The records weir formed for the take, in weir's text, each by its place under `inbox/`. The capture's record, its `capture.rec`, is `weir-capture/2`: with a `soak` field for each soak its offer stated, and, for a capture that answers a wait, its `wait_rule` and `wait_signal`.\",\n      \"$ref\": \"shared.schema.json#/$defs/records\"\n    }\n  },\n  \"examples\": [\n    {\n      \"key\": \"release/npm/zod/3.23.10\",\n      \"host\": \"deneb\",\n      \"at\": \"2026-12-14T09:05:00Z\",\n      \"adapter\": null,\n      \"join\": null,\n      \"wait\": {\n        \"signal\": \"release/npm/zod/3.23.10#1\",\n        \"rule\": \"point-releases\",\n        \"until\": \"2026-12-15T09:00:00Z\"\n      },\n      \"answers\": null,\n      \"records\": [\n        {\n          \"place\": \"inbox/captures/release/npm/zod/3.23.10/capture.rec\",\n          \"text\": \"format: weir-capture/2\\nkey: release/npm/zod/3.23.10\\nsource: release\\nevent_at: 2026-12-14T08:30:00Z\\ntitle: zod 3.23.10\\nurl: https://www.npmjs.com/package/zod/v/3.23.10\\ncame_in: intake\\nmachine: deneb\\ntaken_at: 2026-12-14T09:05:00Z\\nunread: no\\nsoak: 2026-12-14T09:00:00Z \\\"production\\\"\\nfact: identity \\\"pkg:npm/zod\\\"\\nfact: level \\\"patch\\\"\\nfact: version \\\"3.23.10\\\"\\n\"\n        },\n        {\n          \"place\": \"inbox/captures/release/npm/zod/3.23.10/signals.rec\",\n          \"text\": \"format: weir-signal/1\\nsignal: release/npm/zod/3.23.10#1\\nkind: ask\\nasserted_by: colinhacks/zod\\nassertion: zod 3.23.10 is released.\\nsubjects: release\\nsubjects: zod\\nargues_with: package.json\\nexcerpt: ## zod v3.23.10\\n+\\n+ - Fix a regression in z.union\\n+\\nposition: release notes\\n\"\n        }\n      ]\n    },\n    {\n      \"key\": \"release/npm/zod/3.23.10/point-releases/20261214T090000Z\",\n      \"host\": \"deneb\",\n      \"at\": \"2026-12-15T09:01:00Z\",\n      \"adapter\": \"releases\",\n      \"join\": {\n        \"signal\": \"release/npm/zod/3.23.10#1\",\n        \"window\": \"point-releases-20261215T090100Z\",\n        \"rule\": \"point-releases\"\n      },\n      \"wait\": null,\n      \"answers\": {\n        \"rule\": \"point-releases\",\n        \"signal\": \"release/npm/zod/3.23.10#1\"\n      },\n      \"records\": [\n        {\n          \"place\": \"inbox/captures/release/npm/zod/3.23.10/point-releases/20261214T090000Z/capture.rec\",\n          \"text\": \"format: weir-capture/2\\nkey: release/npm/zod/3.23.10/point-releases/20261214T090000Z\\nsource: release\\nevent_at: 2026-12-14T08:30:00Z\\ntitle: zod 3.23.10\\nurl: https://www.npmjs.com/package/zod/v/3.23.10\\ncame_in: run:releases\\nmachine: deneb\\ntaken_at: 2026-12-15T09:01:00Z\\nunread: no\\nwait_rule: point-releases\\nwait_signal: release/npm/zod/3.23.10#1\\nsoak: 2026-12-14T09:00:00Z \\\"production\\\"\\nfact: identity \\\"pkg:npm/zod\\\"\\nfact: level \\\"patch\\\"\\nfact: version \\\"3.23.10\\\"\\n\"\n        },\n        {\n          \"place\": \"inbox/items/point-releases-20261215T090100Z/item.rec\",\n          \"text\": \"format: weir-item/1\\nitem: point-releases-20261215T090100Z\\nmade_by: join\\nnamed_by: rule:point-releases\\nnamed_at: 2026-12-15T09:01:00Z\\nrule: point-releases\\npriority: low\\n\"\n        },\n        {\n          \"place\": \"inbox/moves/moves.rec\",\n          \"text\": \"format: weir-move/1\\nsignal: release/npm/zod/3.23.10#1\\nmove: join\\ntarget: point-releases-20261215T090100Z\\nby: rule:point-releases\\nat: 2026-12-15T09:01:00Z\\n\"\n        }\n      ]\n    }\n  ]\n}\n",
        ),
        (
            "SendLanded",
            "{\n  \"$schema\": \"https://json-schema.org/draft/2020-12/schema\",\n  \"title\": \"A send's landing\",\n  \"description\": \"A send's place landed its work, as sluice's record of the place's branch says. millpond writes it in place of `v1.SendLanded`.\",\n  \"x-permission\": \"millpond.land\",\n  \"type\": \"object\",\n  \"additionalProperties\": false,\n  \"required\": [\"window\", \"send\", \"branch\", \"revision\", \"host\", \"at\", \"records\"],\n  \"properties\": {\n    \"window\": {\n      \"description\": \"The window whose send landed.\",\n      \"$ref\": \"shared.schema.json#/$defs/window\"\n    },\n    \"send\": {\n      \"description\": \"The send's number on the window.\",\n      \"$ref\": \"shared.schema.json#/$defs/send\"\n    },\n    \"branch\": {\n      \"description\": \"The branch the place's work landed onto.\",\n      \"type\": \"string\",\n      \"minLength\": 1\n    },\n    \"revision\": {\n      \"description\": \"The landing's revision, as sluice recorded it.\",\n      \"type\": \"string\",\n      \"minLength\": 1\n    },\n    \"host\": {\n      \"$ref\": \"shared.schema.json#/$defs/host\"\n    },\n    \"at\": {\n      \"$ref\": \"shared.schema.json#/$defs/at\"\n    },\n    \"records\": {\n      \"$ref\": \"shared.schema.json#/$defs/records\"\n    }\n  },\n  \"examples\": [\n    {\n      \"window\": \"family-20261119T101000Z\",\n      \"send\": 1,\n      \"branch\": \"main\",\n      \"revision\": \"abc1234\",\n      \"host\": \"deneb\",\n      \"at\": \"2026-11-19T11:00:00Z\",\n      \"records\": [\n        {\n          \"place\": \"inbox/items/family-20261119T101000Z/sends.rec\",\n          \"text\": \"format: weir-send/1\\nitem: family-20261119T101000Z\\ntarget: place:boomdrive-update:family-20261119T101000Z--1:~/Code/boomdrive\\nsent_at: 2026-11-19T10:10:31Z\\noutcome: landing main abc1234\\n\"\n        }\n      ]\n    }\n  ]\n}\n",
        ),
        (
            "TriggerReceived",
            "{\n  \"$schema\": \"https://json-schema.org/draft/2020-12/schema\",\n  \"title\": \"A trigger from another store's event\",\n  \"description\": \"A trigger is an event of another store of the drive that makes a source run at once, such as a channel's move in timber's store or a send of notes in Boom's. The cloud makes this event, and no host and no member writes it. It is no capture and needs no answer. One event of a store is a trigger once, by `store` and `number`: a second event of the same two adds nothing. A trigger proves nothing of what it names: a reader asks the named store.\",\n  \"$comment\": \"Skippable: a reader that passes over a trigger starts an update later, by its own schedule, and gets nothing wrong.\",\n  \"x-permission\": \"boomdrive.triggers.write\",\n  \"x-skippable\": true,\n  \"type\": \"object\",\n  \"additionalProperties\": false,\n  \"required\": [\"store\", \"number\", \"event\"],\n  \"properties\": {\n    \"store\": {\n      \"description\": \"The id of the store that the trigger came from, `<tool>_<drive>`. A store that starts over has another id, and can number its events from 1 again.\",\n      \"type\": \"string\",\n      \"pattern\": \"^[a-z][a-z0-9]{0,31}_[A-Za-z0-9_-]+$\"\n    },\n    \"number\": {\n      \"description\": \"The event's number in that store.\",\n      \"type\": \"integer\",\n      \"minimum\": 1,\n      \"maximum\": 9007199254740991\n    },\n    \"event\": {\n      \"description\": \"The event's full name, as that store's schema gives it.\",\n      \"type\": \"string\",\n      \"pattern\": \"^v[1-9][0-9]*\\\\.[A-Z][A-Za-z0-9]*$\"\n    },\n    \"repository\": {\n      \"description\": \"The repository that the event names, as the event gives it. Left out where the event names none.\",\n      \"type\": \"string\",\n      \"minLength\": 1\n    },\n    \"component\": {\n      \"description\": \"The component that the event names, as the event gives it. Left out where the event names none.\",\n      \"type\": \"string\",\n      \"minLength\": 1\n    },\n    \"channel\": {\n      \"description\": \"The channel that the event names, as the event gives it. Left out where the event names none.\",\n      \"type\": \"string\",\n      \"minLength\": 1\n    }\n  },\n  \"examples\": [\n    {\n      \"store\": \"timber_7c9e6679-7425-40de-944b-e07fc1f90ae7\",\n      \"number\": 4182,\n      \"event\": \"v1.Promoted\",\n      \"repository\": \"acme/site\",\n      \"component\": \"site\",\n      \"channel\": \"beta\"\n    },\n    {\n      \"store\": \"boom_7c9e6679-7425-40de-944b-e07fc1f90ae7\",\n      \"number\": 311,\n      \"event\": \"v1.Sent\"\n    }\n  ]\n}\n",
        ),
        (
            "WindowClosed",
            "{\n  \"$schema\": \"https://json-schema.org/draft/2020-12/schema\",\n  \"title\": \"A rule's window closed\",\n  \"description\": \"A rule's window was closed, with its brief of its signals' excerpts. millpond writes it in place of `v1.ItemClosed`.\",\n  \"x-permission\": \"millpond.close\",\n  \"type\": \"object\",\n  \"additionalProperties\": false,\n  \"required\": [\"window\", \"rule\", \"host\", \"at\", \"records\"],\n  \"properties\": {\n    \"window\": {\n      \"description\": \"The window closed.\",\n      \"$ref\": \"shared.schema.json#/$defs/window\"\n    },\n    \"rule\": {\n      \"description\": \"The rule the window is of.\",\n      \"$ref\": \"shared.schema.json#/$defs/rule\"\n    },\n    \"host\": {\n      \"$ref\": \"shared.schema.json#/$defs/host\"\n    },\n    \"at\": {\n      \"description\": \"When the window was closed, its record's `closed_at`.\",\n      \"$ref\": \"shared.schema.json#/$defs/at\"\n    },\n    \"records\": {\n      \"$ref\": \"shared.schema.json#/$defs/records\"\n    }\n  },\n  \"examples\": [\n    {\n      \"window\": \"family-20261119T101000Z\",\n      \"rule\": \"family\",\n      \"host\": \"deneb\",\n      \"at\": \"2026-11-19T10:10:30Z\",\n      \"records\": [\n        {\n          \"place\": \"inbox/items/family-20261119T101000Z/item.rec\",\n          \"text\": \"format: weir-item/1\\nitem: family-20261119T101000Z\\nmade_by: join\\nnamed_by: rule:family\\nnamed_at: 2026-11-19T10:03:00Z\\nrule: family\\npriority: normal\\nclosed_at: 2026-11-19T10:10:30Z\\n\"\n        },\n        {\n          \"place\": \"inbox/items/family-20261119T101000Z/brief.md\",\n          \"text\": \"<!-- format: weir-brief/1 -->\\n## sluice v0.97.0\\n\\n- what changed\\n\"\n        }\n      ]\n    }\n  ]\n}\n",
        ),
        (
            "WindowHanded",
            "{\n  \"$schema\": \"https://json-schema.org/draft/2020-12/schema\",\n  \"title\": \"A rule's window handed\",\n  \"description\": \"A rule's window was closed and handed to the planner, with the rule's kind or a person's turn, the rule's priority, and each place of the window's work. millpond writes it in place of `v4.ItemHanded`, and in place of `v6.WindowClosed` for a rule's window that closes in an inbox whose windows go to a planner, and the planner's take of it is the window's send.\",\n  \"x-permission\": \"millpond.close\",\n  \"type\": \"object\",\n  \"additionalProperties\": false,\n  \"required\": [\"window\", \"rule\", \"kind\", \"priority\", \"places\", \"host\", \"at\", \"records\"],\n  \"properties\": {\n    \"window\": {\n      \"description\": \"The window handed, by its name: 1 to 160 of ASCII letters, digits, `.`, `_` and `-`, so that `<window>--<n>` is a place's name and a branch's.\",\n      \"type\": \"string\",\n      \"pattern\": \"^[A-Za-z0-9._-]{1,160}$\"\n    },\n    \"rule\": {\n      \"description\": \"The rule the item is of.\",\n      \"$ref\": \"shared.schema.json#/$defs/rule\"\n    },\n    \"kind\": {\n      \"description\": \"The kind the rule launches, or null where the rule leaves the window to a person.\",\n      \"$ref\": \"shared.schema.json#/$defs/kind\"\n    },\n    \"priority\": {\n      \"description\": \"The rule's priority: its level, and the whole number the settings give that level.\",\n      \"type\": \"object\",\n      \"additionalProperties\": false,\n      \"required\": [\"level\", \"number\"],\n      \"properties\": {\n        \"level\": {\n          \"$ref\": \"shared.schema.json#/$defs/level\"\n        },\n        \"number\": {\n          \"description\": \"The whole number the settings give the level.\",\n          \"type\": \"integer\",\n          \"minimum\": -9007199254740991,\n          \"maximum\": 9007199254740991\n        }\n      }\n    },\n    \"places\": {\n      \"description\": \"Each place of the window's work, in order, the first place number 1: one for a rule that names one repository, and one for each repository that pins the window's releases.\",\n      \"type\": \"array\",\n      \"minItems\": 1,\n      \"maxItems\": 16,\n      \"items\": {\n        \"description\": \"One place of the window's work.\",\n        \"type\": \"object\",\n        \"additionalProperties\": false,\n        \"required\": [\"repository\", \"brief\", \"parameters\"],\n        \"properties\": {\n          \"repository\": {\n            \"description\": \"The repository the place works in.\",\n            \"$ref\": \"shared.schema.json#/$defs/repository\"\n          },\n          \"brief\": {\n            \"$ref\": \"shared.schema.json#/$defs/brief\"\n          },\n          \"parameters\": {\n            \"$ref\": \"shared.schema.json#/$defs/parameters\"\n          }\n        }\n      }\n    },\n    \"host\": {\n      \"$ref\": \"shared.schema.json#/$defs/host\"\n    },\n    \"at\": {\n      \"description\": \"When the window was closed, its record's `closed_at`.\",\n      \"$ref\": \"shared.schema.json#/$defs/at\"\n    },\n    \"records\": {\n      \"$ref\": \"shared.schema.json#/$defs/records\"\n    }\n  },\n  \"examples\": [\n    {\n      \"window\": \"point-releases--20261112-1430\",\n      \"rule\": \"point-releases\",\n      \"kind\": \"headwater/bump@1\",\n      \"priority\": { \"level\": \"low\", \"number\": 10 },\n      \"places\": [\n        {\n          \"repository\": \"madswan/atlas\",\n          \"brief\": \"## zod v3.23.9\\n\\n- Fix a type error in z.object\\n\",\n          \"parameters\": \"{\\\"rule\\\":\\\"point-releases\\\",\\\"updates\\\":[{\\\"dependency\\\":\\\"pkg:npm/zod\\\",\\\"from\\\":\\\"3.23.8\\\",\\\"to\\\":\\\"3.23.9\\\",\\\"level\\\":\\\"patch\\\",\\\"move\\\":\\\"npm install zod@3.23.9\\\"}]}\"\n        }\n      ],\n      \"host\": \"deneb\",\n      \"at\": \"2026-11-12T14:30:00Z\",\n      \"records\": [\n        {\n          \"place\": \"inbox/items/point-releases--20261112-1430/item.rec\",\n          \"text\": \"format: weir-item/1\\nitem: point-releases--20261112-1430\\nmade_by: join\\nnamed_by: rule:point-releases\\nnamed_at: 2026-11-12T14:21:00Z\\nrule: point-releases\\npriority: low\\nclosed_at: 2026-11-12T14:30:00Z\\n\"\n        },\n        {\n          \"place\": \"inbox/items/point-releases--20261112-1430/brief.md\",\n          \"text\": \"<!-- format: weir-brief/1 -->\\n## zod v3.23.9\\n\\n- Fix a type error in z.object\\n\"\n        }\n      ]\n    },\n    {\n      \"window\": \"majors--20261109-0900\",\n      \"rule\": \"majors\",\n      \"kind\": null,\n      \"priority\": { \"level\": \"normal\", \"number\": 20 },\n      \"places\": [\n        {\n          \"repository\": \"madswan/atlas\",\n          \"brief\": \"## vite v6.0.0\\n\\n- Drop Node 18\\n\",\n          \"parameters\": \"{\\\"rule\\\":\\\"majors\\\",\\\"updates\\\":[{\\\"dependency\\\":\\\"pkg:npm/vite\\\",\\\"from\\\":\\\"5.4.11\\\",\\\"to\\\":\\\"6.0.0\\\",\\\"level\\\":\\\"major\\\",\\\"move\\\":\\\"npm install vite@6.0.0\\\"}]}\"\n        }\n      ],\n      \"host\": \"vega\",\n      \"at\": \"2026-11-09T09:00:00Z\",\n      \"records\": [\n        {\n          \"place\": \"inbox/items/majors--20261109-0900/item.rec\",\n          \"text\": \"format: weir-item/1\\nitem: majors--20261109-0900\\nmade_by: join\\nnamed_by: rule:majors\\nnamed_at: 2026-11-09T08:47:00Z\\nrule: majors\\npriority: normal\\nclosed_at: 2026-11-09T09:00:00Z\\n\"\n        },\n        {\n          \"place\": \"inbox/items/majors--20261109-0900/brief.md\",\n          \"text\": \"<!-- format: weir-brief/1 -->\\n## vite v6.0.0\\n\\n- Drop Node 18\\n\"\n        }\n      ]\n    }\n  ]\n}\n",
        ),
        (
            "WindowSent",
            "{\n  \"$schema\": \"https://json-schema.org/draft/2020-12/schema\",\n  \"title\": \"A rule's window sent\",\n  \"description\": \"A rule's window was sent to its target at the ask of who asked for the send, once flume launched the place that holds its brief. millpond writes it in place of `v1.ItemSent`.\",\n  \"x-permission\": \"millpond.send\",\n  \"type\": \"object\",\n  \"additionalProperties\": false,\n  \"required\": [\"window\", \"send\", \"by\", \"target\", \"host\", \"at\", \"records\"],\n  \"properties\": {\n    \"window\": {\n      \"description\": \"The window sent.\",\n      \"$ref\": \"shared.schema.json#/$defs/window\"\n    },\n    \"send\": {\n      \"description\": \"The send's number on the window.\",\n      \"$ref\": \"shared.schema.json#/$defs/send\"\n    },\n    \"by\": {\n      \"description\": \"Who asked for the send: `rule:<rule>` for a rule's own send. The schema fixes no other asker's form.\",\n      \"type\": \"string\",\n      \"minLength\": 1\n    },\n    \"target\": {\n      \"description\": \"The send's target, `place:<kind>:<name>:<repository>`, whose place is `<window>--<n>`.\",\n      \"type\": \"string\",\n      \"minLength\": 1\n    },\n    \"host\": {\n      \"$ref\": \"shared.schema.json#/$defs/host\"\n    },\n    \"at\": {\n      \"$ref\": \"shared.schema.json#/$defs/at\"\n    },\n    \"records\": {\n      \"$ref\": \"shared.schema.json#/$defs/records\"\n    }\n  },\n  \"examples\": [\n    {\n      \"window\": \"family-20261119T101000Z\",\n      \"send\": 1,\n      \"by\": \"rule:family\",\n      \"target\": \"place:boomdrive-update:family-20261119T101000Z--1:~/Code/boomdrive\",\n      \"host\": \"deneb\",\n      \"at\": \"2026-11-19T10:10:31Z\",\n      \"records\": [\n        {\n          \"place\": \"inbox/items/family-20261119T101000Z/sends.rec\",\n          \"text\": \"format: weir-send/1\\nitem: family-20261119T101000Z\\ntarget: place:boomdrive-update:family-20261119T101000Z--1:~/Code/boomdrive\\nbrief: ## sluice v0.97.0\\n+\\n+ - what changed\\n+\\nsent_at: 2026-11-19T10:10:31Z\\noutcome: open\\n\"\n        }\n      ]\n    }\n  ]\n}\n",
        ),
    ],
};
