// Written by `weir schema gen` from version 1 of the store's schema. Do not edit it by hand.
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
///How a person answers a part, in lowercase words joined by `_`: `words`, in words, `one`, by one option, `several`, by several, `number`, by a number, or `steps`, by the steps that they did. Their own words are always possible. The list can grow: a reader that does not know the word shows the part's text and takes words, and shows each option that the part has as a line with its detail, to read and not to pick. It hides no part of the question for that, also none that waits on an option of this part, and the answer in own words counts. The writer refuses a word that its list lacks, and names it.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
#[serde(transparent)]
pub struct AnswerKind(pub ::std::string::String);
impl ::std::ops::Deref for AnswerKind {
    type Target = ::std::string::String;
    fn deref(&self) -> &::std::string::String {
        &self.0
    }
}
impl ::std::convert::From<AnswerKind> for ::std::string::String {
    fn from(value: AnswerKind) -> Self {
        value.0
    }
}
impl ::std::convert::From<::std::string::String> for AnswerKind {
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
///An attach of a batch: the signal, the intent in progress in Boom that it adds the signal to, and the elaboration that its words are about.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct Attach {
    ///The elaboration of that intent that the words are about, proposed, open or closed, by its id in Rollway's store. Null, or left out, where they are about none that Rollway holds. Whoever writes the event gives it, null too.
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub elaboration: ::std::option::Option<::std::string::String>,
    ///The intent that the attach adds the signal to.
    pub intent: Intent,
    ///The signal, `<key>#<n>`, as a take's join gives it.
    pub signal: ::std::string::String,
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
#[event(name = "v1.BatchAnswered")]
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
#[event(name = "v1.BatchApplied")]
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
///A curation run wrote a batch of moves. The batch stands once written, and no member is asked. It starts no work: each new intent, each elaboration and each chore waits for a member's yes. A reader whose copy lacks this event stops at it and reads nothing after it.
#[derive(
    ::livestore_schema::Event,
    ::serde::Deserialize,
    ::serde::Serialize,
    Clone,
    Debug
)]
#[event(name = "v1.BatchPassed")]
pub struct BatchPassed {
    pub at: At,
    ///Each signal that the batch adds to an intent in progress, in the batch's order.
    pub attaches: ::std::vec::Vec<Attach>,
    ///The batch, by its name as weir names it.
    pub batch: Batch,
    ///Each signal that is small work for a repository, in the batch's order.
    pub chores: ::std::vec::Vec<Chore>,
    ///Curation's choice of an elaboration for each new intent, and for an intent in progress to which the batch adds something new. Each new intent stands in one entry.
    pub elaborations: ::std::vec::Vec<Elaboration>,
    pub host: Host,
    ///Curation's words for each new intent that a join names. A join into an intent that Boom holds as proposed has no entry.
    pub intents: ::std::vec::Vec<NewIntent>,
    ///Each signal that the batch joins into an intent, in the batch's order.
    pub joins: ::std::vec::Vec<Move>,
    ///Each signal that leads to no intent and no work, in the batch's order.
    pub others: ::std::vec::Vec<Other>,
    ///The records weir formed for the batch, in weir's text, each by its place under `inbox/`: the batch's whole file under `inbox/moves/batches/`, with its proposal, its moves and its decision `stands: yes`, its moves added to `inbox/moves/moves.rec`, the `item.rec` under `inbox/items/` of each intent that a join names first, and the decision `stands: no` of each batch withdrawn.
    pub records: Records,
    ///Each signal of the batch once, with the rule of the inbox's settings that it matched. It decides nothing about the batch, which stands whatever rule its signals matched.
    pub rules: ::std::vec::Vec<Matched>,
    ///The curation run that wrote the batch, by the id of its Flume place.
    pub run: ::std::string::String,
    ///Each batch of curation's that waited, which this run replaces. The same write gives each `stands: no`, in this event's records.
    pub withdraws: ::std::vec::Vec<Batch>,
}
///Curation proposed a batch of moves on the inbox's signals, none of which stands until a member accepts the batch or changes it. Each join and each attach of the batch names its signal and the intent in Boom by the intent's name; the batch's other moves stand in its records alone. The event also holds curation's words for each new intent and its choice of each first elaboration, both proposals: Boom alone keeps an intent.
#[derive(
    ::livestore_schema::Event,
    ::serde::Deserialize,
    ::serde::Serialize,
    Clone,
    Debug
)]
#[event(name = "v1.BatchProposed")]
pub struct BatchProposed {
    pub at: At,
    ///The batch's attaches, in the batch's order: each signal that it adds to an intent in progress.
    pub attaches: ::std::vec::Vec<Move>,
    ///The batch proposed.
    pub batch: Batch,
    ///Curation's choice of each first elaboration of the batch's new intents, empty where it makes none. A new intent that no entry covers takes the drive's default.
    pub elaborations: ::std::vec::Vec<ProposedElaboration>,
    pub host: Host,
    ///Curation's words for each new intent that a join of the batch names. A join into an intent that Boom already holds as proposed has no entry, and the list is empty where the batch names no new intent.
    pub intents: ::std::vec::Vec<NewIntent>,
    ///The batch's joins, in the batch's order: each signal that it joins into an intent.
    pub joins: ::std::vec::Vec<Move>,
    ///The question that the batch asks a member. millpond makes its id when it first asks the question, and a batch that replaces another names the same question.
    pub question: BatchQuestion,
    ///The records weir formed for the proposal, in weir's text, each by its place under `inbox/`: the batch's file under `inbox/moves/batches/`, its `weir-batch/1` proposal and its `weir-move/1` moves, none of them standing, and, where the batch replaces another, the replaced batch's `weir-batch/1` decision `stands: no`, added to that batch's file.
    pub records: Records,
    ///The name of curation's waiting batch that this one replaces, or null where it replaces none. The same write gives the replaced batch `stands: no`, in this event's records.
    #[serde(deserialize_with = "::std::option::Option::deserialize")]
    pub replaces: ::std::option::Option<::std::string::String>,
}
///The question that a proposed batch asks a member, by its id: a UUID version 7, hyphenated and in lower case, which millpond makes when it first asks the question. A batch that replaces another names the same question, so the question's card keeps its place on the rail.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
#[serde(transparent)]
pub struct BatchQuestion(pub ::std::string::String);
impl ::std::ops::Deref for BatchQuestion {
    type Target = ::std::string::String;
    fn deref(&self) -> &::std::string::String {
        &self.0
    }
}
impl ::std::convert::From<BatchQuestion> for ::std::string::String {
    fn from(value: BatchQuestion) -> Self {
        value.0
    }
}
impl ::std::convert::From<::std::string::String> for BatchQuestion {
    fn from(value: ::std::string::String) -> Self {
        Self(value)
    }
}
///A member changed a batch that curation proposed: the member's new batch, written whole in their name, which stands once written and replaces curation's. Each join and each attach of the new batch names its signal and the intent in Boom by the intent's name; the batch's other moves stand in its records alone. Curation's words for a new intent that the member keeps stay on the replaced batch's `v1.BatchProposed`, which `replaces` leads to.
#[derive(
    ::livestore_schema::Event,
    ::serde::Deserialize,
    ::serde::Serialize,
    Clone,
    Debug
)]
#[event(name = "v1.BatchWritten")]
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
///A place's brief, of its signals' excerpts, held inline: empty for a window with no signal.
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
///A member offered words to the drive's inbox, from the palette or from their agent through the cloud's MCP server. The cloud writes it for the member by millpond's store's own method, under the member's own permission, keyed by its delivery, and no client's push of it is taken. A host's intake takes the offer as a capture keyed `<surface>/<delivery>`, with one signal of kind ask asserted by the member. The offer starts no work.
#[derive(
    ::livestore_schema::Event,
    ::serde::Deserialize,
    ::serde::Serialize,
    Clone,
    Debug
)]
#[event(name = "v1.CaptureOffered")]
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
///A reader read one capture that waited unread, and weir wrote the reading in one write: the capture's signals, numbered from 1 in the order the reader gave them, or, for a reading of none, weir's one line that marks the capture read.
#[derive(
    ::livestore_schema::Event,
    ::serde::Deserialize,
    ::serde::Serialize,
    Clone,
    Debug
)]
#[event(name = "v1.CaptureRead")]
pub struct CaptureRead {
    pub at: At,
    pub host: Host,
    ///The key of the capture read.
    pub key: Key,
    ///The records weir formed for the reading: the capture's `signals.rec`, whole, holding its signals in `weir-signal/1` records, or the one line `# weir-signal/1: read, no signals` for a reading of none.
    pub records: Records,
}
///A capture was taken into the inbox by a run of an adapter or by the intake, in one write with its own signal and its rule's move or wait. millpond keeps a rule's wait until a capture answers it. A capture that answers a wait has no own signal, and its rule's join or wait is of the signal that waits.
#[derive(
    ::livestore_schema::Event,
    ::serde::Deserialize,
    ::serde::Serialize,
    Clone,
    Debug
)]
#[event(name = "v1.CaptureTaken")]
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
///Captures were imported into the inbox by weir's import, with their signals and moves, in one write.
#[derive(
    ::livestore_schema::Event,
    ::serde::Deserialize,
    ::serde::Serialize,
    Clone,
    Debug
)]
#[event(name = "v1.CapturesImported")]
pub struct CapturesImported {
    pub at: At,
    pub host: Host,
    ///The key of each capture imported.
    pub keys: ::std::vec::Vec<Key>,
    pub records: Records,
}
///A signal that is small work for one repository, with no intent and no claim.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct Chore {
    ///The questions that only a member can answer, none where nothing is missing.
    pub questions: ::std::vec::Vec<CurationQuestion>,
    ///The registered repository, by its `owner/name`, as the forge names it.
    pub repository: ::std::string::String,
    pub signal: Signal,
    ///The work in one line, as its card shows it.
    pub subject: ::std::string::String,
    ///Why the signal is a chore, in one sentence, as the chore's card shows it.
    pub why: ::std::string::String,
}
///One thing that the person can pick in a question of curation's: a `question_option` with no `writes`.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct CurationOption {
    ///What picking it means, in one line.
    pub detail: QuestionWords,
    ///The option's name in its part, which the answer holds.
    pub id: PartId,
    ///The option in a few words.
    pub label: QuestionWords,
}
///One part of a question of curation's: a `question` with no `advice` and no `writes`, since nothing is worked out yet. Curation's list has three parts at most and no `view`.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct CurationQuestion {
    ///How a person answers the part. A part without it is answered in words.
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub answer: ::std::option::Option<AnswerKind>,
    ///For `words`, a text that the person changes. It is no answer until they send it.
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub draft: ::std::option::Option<QuestionWords>,
    ///The part's name in its set, which its answer and another part's `only_if` name. Either each part of a set has one or none has.
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub id: ::std::option::Option<PartId>,
    ///For `several`, the fewest options to pick. For `number`, the lowest number.
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub least: ::std::option::Option<f64>,
    ///For `words`, true where the answer takes more than one line.
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub long: ::std::option::Option<bool>,
    ///For `several`, the most options to pick. For `number`, the highest number.
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub most: ::std::option::Option<f64>,
    ///The part is asked only once this option of another part is picked.
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub only_if: ::std::option::Option<OnlyIf>,
    ///True where the part can stay empty.
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub optional: ::std::option::Option<bool>,
    ///For `one` and `several`, what the person can pick. None is picked beforehand, and the person can always use their own words.
    #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
    pub options: ::std::vec::Vec<CurationOption>,
    ///For `number`, where the control stands at first. A number that the person did not set is no answer.
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub start: ::std::option::Option<f64>,
    ///For `words`, texts that the person can take, each with where it was found.
    #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
    pub suggestions: ::std::vec::Vec<Suggestion>,
    ///For `words`, what they are, in lowercase words joined by `_`: `email`, an email address, `link` or `date`. Any words where it is left out. The list can grow: a reader that does not know the word takes any words and checks nothing. The writer refuses a word that its list lacks, and names it.
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub takes: ::std::option::Option<::std::string::String>,
    ///What is asked, in plain words. A page draws it as text, so a tag shows as it was written.
    pub text: ::std::string::String,
    ///For `number`, what is counted, such as `pounds` or `days`.
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub unit: ::std::option::Option<QuestionWords>,
}
///A complete run of an adapter offered a cursor, and the adapter's cursor for the drive moved to the last cursor the run offered. millpond writes it after the events of the captures the run took, and writes none for a run that failed or offered no cursor. An adapter's cursor for the drive is the `cursor` of its newest `v1.CursorMoved` in the store's order, or none where the store holds none.
#[derive(
    ::livestore_schema::Event,
    ::serde::Deserialize,
    ::serde::Serialize,
    Clone,
    Debug
)]
#[event(name = "v1.CursorMoved")]
pub struct CursorMoved {
    pub adapter: Adapter,
    pub at: At,
    ///The last cursor the run offered, kept as the adapter wrote it and never read for meaning.
    pub cursor: ::std::string::String,
    pub host: Host,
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
///Curation's choice of an elaboration of one or more intents of the batch.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct Elaboration {
    ///The accepted claims that the elaboration is about, each `<name>@<version>`, its version 12 lowercase hex digits. Left out where curation names none.
    #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
    pub claims: ::std::vec::Vec<::std::string::String>,
    ///The intents that the elaboration covers, one or more, each by its name, one that a join or an attach of the batch names.
    pub intents: ::std::vec::Vec<Intent>,
    ///The kind that the elaboration runs as.
    pub kind: ElaborationKind,
    ///The questions that only a member can answer, none where nothing is missing.
    pub questions: ::std::vec::Vec<CurationQuestion>,
    ///The elaboration in one line, what it is about: the name that each surface shows of it.
    pub subject: ::std::string::String,
    ///Why this kind, in one sentence, as the intent's card shows it.
    pub why: ::std::string::String,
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
///A signal of the batch, with the rule that it matched.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct Matched {
    ///The rule's name in the inbox's settings, null where none matched.
    #[serde(deserialize_with = "::std::option::Option::deserialize")]
    pub rule: ::std::option::Option<::std::string::String>,
    pub signal: Signal,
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
///What must be picked before a part is asked.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct OnlyIf {
    ///The option of that part, by its `id`.
    pub option: PartId,
    ///The other part of the same set, by its `id`.
    pub question: PartId,
}
///A signal that leads to no intent and no work.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct Other {
    ///The claim, `<name>@<version>`, its version 12 lowercase hex digits, for `answered` and `challenge`, and null for `drop`.
    #[serde(deserialize_with = "::std::option::Option::deserialize")]
    pub claim: ::std::option::Option<::std::string::String>,
    ///What becomes of the signal: nothing, a claim that answers it already, or a claim that it argues with.
    #[serde(rename = "move")]
    pub move_: OtherMove,
    pub signal: Signal,
    ///Why, in one sentence.
    pub why: ::std::string::String,
}
///What becomes of the signal: nothing, a claim that answers it already, or a claim that it argues with.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub enum OtherMove {
    #[serde(rename = "drop")]
    Drop,
    #[serde(rename = "answered")]
    Answered,
    #[serde(rename = "challenge")]
    Challenge,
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
///A part's or an option's name: lowercase letters `a` to `z` and digits, in words joined by one hyphen, 64 characters at most.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
#[serde(transparent)]
pub struct PartId(pub ::std::string::String);
impl ::std::ops::Deref for PartId {
    type Target = ::std::string::String;
    fn deref(&self) -> &::std::string::String {
        &self.0
    }
}
impl ::std::convert::From<PartId> for ::std::string::String {
    fn from(value: PartId) -> Self {
        value.0
    }
}
impl ::std::convert::From<::std::string::String> for PartId {
    fn from(value: ::std::string::String) -> Self {
        Self(value)
    }
}
///Curation's choice of a first elaboration of one or more new intents of the batch.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct ProposedElaboration {
    ///The new intents that the elaboration covers, one or more, each by its name, one that a join of the batch names.
    pub intents: ::std::vec::Vec<Intent>,
    ///The kind that the elaboration runs as.
    pub kind: ElaborationKind,
}
///Words for a person to read, as plain text. A page draws them as text, so a tag shows as it was written.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
#[serde(transparent)]
pub struct QuestionWords(pub ::std::string::String);
impl ::std::ops::Deref for QuestionWords {
    type Target = ::std::string::String;
    fn deref(&self) -> &::std::string::String {
        &self.0
    }
}
impl ::std::convert::From<QuestionWords> for ::std::string::String {
    fn from(value: QuestionWords) -> Self {
        value.0
    }
}
impl ::std::convert::From<::std::string::String> for QuestionWords {
    fn from(value: ::std::string::String) -> Self {
        Self(value)
    }
}
///How far the signer had read this store when they signed: the number of the newest event they had read, and the head of the store's hash tree there.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct ReadUpTo {
    ///The root of the store's hash tree over the events up to that number: 64 lowercase hexadecimal digits.
    pub head: ::std::string::String,
    ///The number of the newest event of the store that the signer had read, or 0 for an empty log.
    pub number: i64,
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
///A send of a window, by its number, from 1.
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
///A send of the notes a person wrote in Boom was read after millpond's position for the drive, its notes whose version no elaboration made taken as captures in the same write and each other note left to flume; its entry is millpond's new position.
#[derive(
    ::livestore_schema::Event,
    ::serde::Deserialize,
    ::serde::Serialize,
    Clone,
    Debug
)]
#[event(name = "v1.SendRead")]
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
///A drive's owner recorded the inbox's settings whole; the newest stands. It is a signed act of the form `millpond-act/1`: the owner signs every field of it but `signature`. The signature covers the drive, the text, the settings that this act replaces, how far the owner had read the store and their act before this one, so an old signature saves nothing again. The store refuses an act whose `replaces` is not its newest settings, whose head is not its own at that number, or whose `signers_last_act` is not the signer's newest. A drive with no account takes the settings with no signature.
#[derive(
    ::livestore_schema::Event,
    ::serde::Deserialize,
    ::serde::Serialize,
    Clone,
    Debug
)]
#[event(name = "v1.SettingsSet")]
pub struct SettingsSet {
    ///Which act it is: the event's name without its version, so that the bytes of one act are never those of another.
    pub act: SettingsSetAct,
    pub at: At,
    ///The drive whose inbox the settings are for, by its id, or `local` where the store is a host's own. So an act of one drive is none in another.
    pub drive: ::std::string::String,
    ///The form of the signed act, with its version.
    pub format: SettingsSetFormat,
    pub host: Host,
    pub read_up_to: ReadUpTo,
    ///The settings that this act replaces, by the id of their `v1.SettingsSet`: the SHA-256 of the RFC 8785 canonical JSON of its arguments without `signature`, in 64 lowercase hexadecimal digits, or null for the store's first. An unsigned act has an id too.
    #[serde(deserialize_with = "::std::option::Option::deserialize")]
    pub replaces: ::std::option::Option<::std::string::String>,
    ///The owner's signature: an armored SSH signature in the namespace `millpond`, by the owner's passkey itself in OpenSSH's `webauthn-sk` form or by a security key, each a key that the ledger holds for them, over the RFC 8785 canonical JSON of the event's arguments without `signature`. It is null only where the drive has no account.
    #[serde(deserialize_with = "::std::option::Option::deserialize")]
    pub signature: ::std::option::Option<::std::string::String>,
    ///The id of the signer's act before this one in this store, by any key of the same member, made as `replaces` makes one, or null for their first and where nobody signs.
    #[serde(deserialize_with = "::std::option::Option::deserialize")]
    pub signers_last_act: ::std::option::Option<::std::string::String>,
    ///The settings' text whole, as recorded.
    pub text: ::std::string::String,
}
///Which act it is: the event's name without its version, so that the bytes of one act are never those of another.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub enum SettingsSetAct {
    SettingsSet,
}
///The form of the signed act, with its version.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub enum SettingsSetFormat {
    #[serde(rename = "millpond-act/1")]
    MillpondAct1,
}
///The signal, `<key>#<n>`, as a take's join gives it.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
#[serde(transparent)]
pub struct Signal(pub ::std::string::String);
impl ::std::ops::Deref for Signal {
    type Target = ::std::string::String;
    fn deref(&self) -> &::std::string::String {
        &self.0
    }
}
impl ::std::convert::From<Signal> for ::std::string::String {
    fn from(value: Signal) -> Self {
        value.0
    }
}
impl ::std::convert::From<::std::string::String> for Signal {
    fn from(value: ::std::string::String) -> Self {
        Self(value)
    }
}
///A text that the person can take.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct Suggestion {
    ///Where it was found.
    pub from: QuestionWords,
    ///The text.
    pub text: QuestionWords,
}
///A trigger is an event of another store of the drive that makes a source run at once, such as a channel's move in timber's store or a send of notes in Boom's. The cloud makes this event, and no host and no member writes it. It is no capture and needs no answer. One event of a store is a trigger once, by `store` and `number`: a second event of the same two adds nothing. A trigger proves nothing of what it names: a reader asks the named store.
#[derive(
    ::livestore_schema::Event,
    ::serde::Deserialize,
    ::serde::Serialize,
    Clone,
    Debug
)]
#[event(name = "v1.TriggerReceived")]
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
///A rule's window was closed, with its brief of its signals' excerpts.
#[derive(
    ::livestore_schema::Event,
    ::serde::Deserialize,
    ::serde::Serialize,
    Clone,
    Debug
)]
#[event(name = "v1.WindowClosed")]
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
///A rule's window was closed and handed to the planner, with the rule's kind or a person's turn, the rule's priority, and each place of the window's work. millpond writes it in place of `v1.WindowClosed` for a rule's window that closes in an inbox whose windows go to a planner, and the planner's take of it is the window's send.
#[derive(
    ::livestore_schema::Event,
    ::serde::Deserialize,
    ::serde::Serialize,
    Clone,
    Debug
)]
#[event(name = "v1.WindowHanded")]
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
    ///The rule the window is of.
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
///A rule's window was sent to its target at the ask of who asked for the send, once flume launched the place that holds its brief.
#[derive(
    ::livestore_schema::Event,
    ::serde::Deserialize,
    ::serde::Serialize,
    Clone,
    Debug
)]
#[event(name = "v1.WindowSent")]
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
impl ::livestore_schema::SchemaType for Adapter {
    fn schema() -> ::livestore_schema::ValueSchema {
        <::std::string::String as ::livestore_schema::SchemaType>::schema()
    }
}
impl ::livestore_schema::SchemaType for AnswerHash {
    fn schema() -> ::livestore_schema::ValueSchema {
        <::std::string::String as ::livestore_schema::SchemaType>::schema()
    }
}
impl ::livestore_schema::SchemaType for AnswerKind {
    fn schema() -> ::livestore_schema::ValueSchema {
        <::std::string::String as ::livestore_schema::SchemaType>::schema()
    }
}
impl ::livestore_schema::SchemaType for At {
    fn schema() -> ::livestore_schema::ValueSchema {
        <::std::string::String as ::livestore_schema::SchemaType>::schema()
    }
}
impl ::livestore_schema::SchemaType for Attach {
    fn schema() -> ::livestore_schema::ValueSchema {
        ::livestore_schema::value_schema::struct_([
            (
                "elaboration",
                <::std::option::Option<
                    ::std::string::String,
                > as ::livestore_schema::SchemaType>::schema(),
            ),
            ("intent", <Intent as ::livestore_schema::SchemaType>::schema()),
            (
                "signal",
                <::std::string::String as ::livestore_schema::SchemaType>::schema(),
            ),
        ])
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
impl ::livestore_schema::SchemaType for BatchQuestion {
    fn schema() -> ::livestore_schema::ValueSchema {
        <::std::string::String as ::livestore_schema::SchemaType>::schema()
    }
}
impl ::livestore_schema::SchemaType for Brief {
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
impl ::livestore_schema::SchemaType for Chore {
    fn schema() -> ::livestore_schema::ValueSchema {
        ::livestore_schema::value_schema::struct_([
            (
                "questions",
                <::std::vec::Vec<
                    CurationQuestion,
                > as ::livestore_schema::SchemaType>::schema(),
            ),
            (
                "repository",
                <::std::string::String as ::livestore_schema::SchemaType>::schema(),
            ),
            ("signal", <Signal as ::livestore_schema::SchemaType>::schema()),
            (
                "subject",
                <::std::string::String as ::livestore_schema::SchemaType>::schema(),
            ),
            ("why", <::std::string::String as ::livestore_schema::SchemaType>::schema()),
        ])
    }
}
impl ::livestore_schema::SchemaType for CurationOption {
    fn schema() -> ::livestore_schema::ValueSchema {
        ::livestore_schema::value_schema::struct_([
            ("detail", <QuestionWords as ::livestore_schema::SchemaType>::schema()),
            ("id", <PartId as ::livestore_schema::SchemaType>::schema()),
            ("label", <QuestionWords as ::livestore_schema::SchemaType>::schema()),
        ])
    }
}
impl ::livestore_schema::SchemaType for CurationQuestion {
    fn schema() -> ::livestore_schema::ValueSchema {
        ::livestore_schema::value_schema::struct_([
            (
                "answer",
                <::std::option::Option<
                    AnswerKind,
                > as ::livestore_schema::SchemaType>::schema(),
            ),
            (
                "draft",
                <::std::option::Option<
                    QuestionWords,
                > as ::livestore_schema::SchemaType>::schema(),
            ),
            (
                "id",
                <::std::option::Option<
                    PartId,
                > as ::livestore_schema::SchemaType>::schema(),
            ),
            (
                "least",
                <::std::option::Option<f64> as ::livestore_schema::SchemaType>::schema(),
            ),
            (
                "long",
                <::std::option::Option<bool> as ::livestore_schema::SchemaType>::schema(),
            ),
            (
                "most",
                <::std::option::Option<f64> as ::livestore_schema::SchemaType>::schema(),
            ),
            (
                "only_if",
                <::std::option::Option<
                    OnlyIf,
                > as ::livestore_schema::SchemaType>::schema(),
            ),
            (
                "optional",
                <::std::option::Option<bool> as ::livestore_schema::SchemaType>::schema(),
            ),
            (
                "options",
                <::std::vec::Vec<
                    CurationOption,
                > as ::livestore_schema::SchemaType>::schema(),
            ),
            (
                "start",
                <::std::option::Option<f64> as ::livestore_schema::SchemaType>::schema(),
            ),
            (
                "suggestions",
                <::std::vec::Vec<Suggestion> as ::livestore_schema::SchemaType>::schema(),
            ),
            (
                "takes",
                <::std::option::Option<
                    ::std::string::String,
                > as ::livestore_schema::SchemaType>::schema(),
            ),
            (
                "text",
                <::std::string::String as ::livestore_schema::SchemaType>::schema(),
            ),
            (
                "unit",
                <::std::option::Option<
                    QuestionWords,
                > as ::livestore_schema::SchemaType>::schema(),
            ),
        ])
    }
}
impl ::livestore_schema::SchemaType for Delivery {
    fn schema() -> ::livestore_schema::ValueSchema {
        <::std::string::String as ::livestore_schema::SchemaType>::schema()
    }
}
impl ::livestore_schema::SchemaType for Elaboration {
    fn schema() -> ::livestore_schema::ValueSchema {
        ::livestore_schema::value_schema::struct_([
            (
                "claims",
                <::std::vec::Vec<
                    ::std::string::String,
                > as ::livestore_schema::SchemaType>::schema(),
            ),
            (
                "intents",
                <::std::vec::Vec<Intent> as ::livestore_schema::SchemaType>::schema(),
            ),
            ("kind", <ElaborationKind as ::livestore_schema::SchemaType>::schema()),
            (
                "questions",
                <::std::vec::Vec<
                    CurationQuestion,
                > as ::livestore_schema::SchemaType>::schema(),
            ),
            (
                "subject",
                <::std::string::String as ::livestore_schema::SchemaType>::schema(),
            ),
            ("why", <::std::string::String as ::livestore_schema::SchemaType>::schema()),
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
impl ::livestore_schema::SchemaType for Matched {
    fn schema() -> ::livestore_schema::ValueSchema {
        ::livestore_schema::value_schema::struct_([
            (
                "rule",
                <::std::option::Option<
                    ::std::string::String,
                > as ::livestore_schema::SchemaType>::schema(),
            ),
            ("signal", <Signal as ::livestore_schema::SchemaType>::schema()),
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
impl ::livestore_schema::SchemaType for OnlyIf {
    fn schema() -> ::livestore_schema::ValueSchema {
        ::livestore_schema::value_schema::struct_([
            ("option", <PartId as ::livestore_schema::SchemaType>::schema()),
            ("question", <PartId as ::livestore_schema::SchemaType>::schema()),
        ])
    }
}
impl ::livestore_schema::SchemaType for Other {
    fn schema() -> ::livestore_schema::ValueSchema {
        ::livestore_schema::value_schema::struct_([
            (
                "claim",
                <::std::option::Option<
                    ::std::string::String,
                > as ::livestore_schema::SchemaType>::schema(),
            ),
            ("move", <OtherMove as ::livestore_schema::SchemaType>::schema()),
            ("signal", <Signal as ::livestore_schema::SchemaType>::schema()),
            ("why", <::std::string::String as ::livestore_schema::SchemaType>::schema()),
        ])
    }
}
impl ::livestore_schema::SchemaType for OtherMove {
    fn schema() -> ::livestore_schema::ValueSchema {
        ::livestore_schema::value_schema::literals(["drop", "answered", "challenge"])
    }
}
impl ::livestore_schema::SchemaType for Parameters {
    fn schema() -> ::livestore_schema::ValueSchema {
        <::std::string::String as ::livestore_schema::SchemaType>::schema()
    }
}
impl ::livestore_schema::SchemaType for PartId {
    fn schema() -> ::livestore_schema::ValueSchema {
        <::std::string::String as ::livestore_schema::SchemaType>::schema()
    }
}
impl ::livestore_schema::SchemaType for ProposedElaboration {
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
impl ::livestore_schema::SchemaType for QuestionWords {
    fn schema() -> ::livestore_schema::ValueSchema {
        <::std::string::String as ::livestore_schema::SchemaType>::schema()
    }
}
impl ::livestore_schema::SchemaType for ReadUpTo {
    fn schema() -> ::livestore_schema::ValueSchema {
        ::livestore_schema::value_schema::struct_([
            (
                "head",
                <::std::string::String as ::livestore_schema::SchemaType>::schema(),
            ),
            ("number", <i64 as ::livestore_schema::SchemaType>::schema()),
        ])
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
impl ::livestore_schema::SchemaType for SettingsSetAct {
    fn schema() -> ::livestore_schema::ValueSchema {
        ::livestore_schema::value_schema::literals(["SettingsSet"])
    }
}
impl ::livestore_schema::SchemaType for SettingsSetFormat {
    fn schema() -> ::livestore_schema::ValueSchema {
        ::livestore_schema::value_schema::literals(["millpond-act/1"])
    }
}
impl ::livestore_schema::SchemaType for Signal {
    fn schema() -> ::livestore_schema::ValueSchema {
        <::std::string::String as ::livestore_schema::SchemaType>::schema()
    }
}
impl ::livestore_schema::SchemaType for Suggestion {
    fn schema() -> ::livestore_schema::ValueSchema {
        ::livestore_schema::value_schema::struct_([
            ("from", <QuestionWords as ::livestore_schema::SchemaType>::schema()),
            ("text", <QuestionWords as ::livestore_schema::SchemaType>::schema()),
        ])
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
impl ::livestore_schema::SchemaType for Words {
    fn schema() -> ::livestore_schema::ValueSchema {
        <::std::string::String as ::livestore_schema::SchemaType>::schema()
    }
}
/// The text of each file of the version, as the schema's folder
/// holds it.
pub const SCHEMA: ::weir_instance::Version<'static> = ::weir_instance::Version {
    number: 1,
    shared: ::std::option::Option::Some(
        "{\n  \"$schema\": \"https://json-schema.org/draft/2020-12/schema\",\n  \"$comment\": \"What millpond's events share: the host that made the act, when it was made, an inbox's records by their place, an adapter, a capture's key, a rule's window by its name, a rule's name and kind, a send's number, a priority's level, and a place's repository, brief and parameters; an offer's delivery, the member who offered it and their words for the offer; and, for each act on a batch, the batch's name, a member's id, an intent in Boom by its name, a join or an attach of the batch, curation's words for a new intent, its choice of an elaboration, proposed or passed, and of that elaboration's kind, a signal, a chore, a signal that leads to no work, the rule that a signal matched, the question that a proposal asks, a question to a person, word for word as `formats/questions` holds it, the hash of a member's signed answer in Boom, and how far the signer of the settings had read this store.\",\n  \"$defs\": {\n    \"host\": {\n      \"description\": \"The host that made the act, by its name as the host's configuration gives it, else its short hostname.\",\n      \"type\": \"string\",\n      \"minLength\": 1\n    },\n    \"at\": {\n      \"description\": \"When the act was made.\",\n      \"type\": \"string\",\n      \"format\": \"date-time\"\n    },\n    \"key\": {\n      \"description\": \"A capture's key, as weir's capture contract gives it.\",\n      \"type\": \"string\",\n      \"minLength\": 1\n    },\n    \"rule\": {\n      \"description\": \"A rule of the keeper's policy, by its name.\",\n      \"type\": \"string\",\n      \"minLength\": 1\n    },\n    \"send\": {\n      \"description\": \"A send of a window, by its number, from 1.\",\n      \"type\": \"integer\",\n      \"minimum\": 1,\n      \"maximum\": 9007199254740991\n    },\n    \"records\": {\n      \"description\": \"The records weir formed for the act, in weir's text, each by its place under `inbox/`: the records added after the place's text where weir appends there, and the place's whole text elsewhere.\",\n      \"type\": \"array\",\n      \"items\": {\n        \"description\": \"One place's records.\",\n        \"type\": \"object\",\n        \"additionalProperties\": false,\n        \"required\": [\n          \"place\",\n          \"text\"\n        ],\n        \"properties\": {\n          \"place\": {\n            \"description\": \"The place's path, under `inbox/`, as weir's layout gives it.\",\n            \"type\": \"string\",\n            \"pattern\": \"^inbox/.+\"\n          },\n          \"text\": {\n            \"description\": \"The place's records, in weir's text.\",\n            \"type\": \"string\"\n          }\n        }\n      }\n    },\n    \"adapter\": {\n      \"description\": \"An adapter, by the name its declaration gives it.\",\n      \"type\": \"string\",\n      \"minLength\": 1\n    },\n    \"kind\": {\n      \"description\": \"The rule's kind by its identity, `<source>/<name>@<version>`: its source and name each one to 64 of ASCII letters, digits, `.`, `_` and `-`, and its version a positive whole number; or null for a person's turn.\",\n      \"type\": [\"string\", \"null\"],\n      \"pattern\": \"^[A-Za-z0-9._-]{1,64}/[A-Za-z0-9._-]{1,64}@[1-9][0-9]{0,14}$\"\n    },\n    \"level\": {\n      \"description\": \"A priority's level, as the keeper's policy names it.\",\n      \"type\": \"string\",\n      \"enum\": [\"low\", \"normal\", \"elevated\", \"high\", \"urgent\"]\n    },\n    \"repository\": {\n      \"description\": \"A repository by its `owner/name`, as the forge names it.\",\n      \"type\": \"string\",\n      \"maxLength\": 200,\n      \"pattern\": \"^[A-Za-z0-9][A-Za-z0-9_.-]*/[A-Za-z0-9_.-]+$\"\n    },\n    \"brief\": {\n      \"description\": \"A place's brief, of its signals' excerpts, held inline: empty for a window with no signal.\",\n      \"type\": \"string\",\n      \"maxLength\": 8000\n    },\n    \"parameters\": {\n      \"description\": \"A place's parameters as text, the facts of each of its signals, which the planner hands on byte for byte and never reads.\",\n      \"type\": \"string\",\n      \"maxLength\": 16384\n    },\n    \"delivery\": {\n      \"description\": \"The delivery that carried an offer: `dlv-` and the first 32 hexadecimal digits of the SHA-256 digest of the drive, the member and the caller's request, so that one delivery makes one offer.\",\n      \"type\": \"string\",\n      \"pattern\": \"^dlv-[0-9a-f]{32}$\"\n    },\n    \"member\": {\n      \"description\": \"The member's id.\",\n      \"type\": \"string\",\n      \"minLength\": 1,\n      \"maxLength\": 200\n    },\n    \"words\": {\n      \"description\": \"The member's words, whole, as they offered them: 1 to 16,384 code points, one of them not white space.\",\n      \"type\": \"string\",\n      \"minLength\": 1,\n      \"maxLength\": 16384,\n      \"pattern\": \"\\\\S\"\n    },\n    \"window\": {\n      \"description\": \"A rule's window, by its name.\",\n      \"type\": \"string\",\n      \"minLength\": 1\n    },\n    \"batch\": {\n      \"description\": \"A batch of moves, by its name as weir names it: one character or more, with no `/`.\",\n      \"type\": \"string\",\n      \"pattern\": \"^[^/]+$\"\n    },\n    \"intent\": {\n      \"description\": \"An intent in Boom, by its name alone, kebab case, as Boom's store names an intent: an intent keeps one name for life, and a signal joins the intent, whatever version of it stands.\",\n      \"type\": \"string\",\n      \"pattern\": \"^[a-z0-9]+(-[a-z0-9]+)*$\"\n    },\n    \"attach\": {\n      \"description\": \"An attach of a batch: the signal, the intent in progress in Boom that it adds the signal to, and the elaboration that its words are about.\",\n      \"type\": \"object\",\n      \"additionalProperties\": false,\n      \"required\": [\"signal\", \"intent\"],\n      \"properties\": {\n        \"signal\": {\n          \"description\": \"The signal, `<key>#<n>`, as a take's join gives it.\",\n          \"type\": \"string\",\n          \"minLength\": 1\n        },\n        \"intent\": {\n          \"description\": \"The intent that the attach adds the signal to.\",\n          \"$ref\": \"#/$defs/intent\"\n        },\n        \"elaboration\": {\n          \"description\": \"The elaboration of that intent that the words are about, proposed, open or closed, by its id in Rollway's store. Null, or left out, where they are about none that Rollway holds. Whoever writes the event gives it, null too.\",\n          \"type\": [\"string\", \"null\"],\n          \"pattern\": \"^[0-9a-f]{32}$\"\n        }\n      }\n    },\n    \"move\": {\n      \"description\": \"A join or an attach of a batch: the signal it moves and the intent in Boom it names.\",\n      \"type\": \"object\",\n      \"additionalProperties\": false,\n      \"required\": [\n        \"signal\",\n        \"intent\"\n      ],\n      \"properties\": {\n        \"signal\": {\n          \"description\": \"The signal, `<key>#<n>`, as a take's join gives it.\",\n          \"type\": \"string\",\n          \"minLength\": 1\n        },\n        \"intent\": {\n          \"description\": \"The intent that a join joins the signal into, or that an attach adds the signal to.\",\n          \"$ref\": \"#/$defs/intent\"\n        }\n      }\n    },\n    \"batch_question\": {\n      \"description\": \"The question that a proposed batch asks a member, by its id: a UUID version 7, hyphenated and in lower case, which millpond makes when it first asks the question. A batch that replaces another names the same question, so the question's card keeps its place on the rail.\",\n      \"type\": \"string\",\n      \"pattern\": \"^[0-9a-f]{8}-[0-9a-f]{4}-7[0-9a-f]{3}-[89ab][0-9a-f]{3}-[0-9a-f]{12}$\"\n    },\n    \"new_intent\": {\n      \"description\": \"Curation's words for a new intent, which a join of the batch names: a proposal, since Boom alone keeps the intent.\",\n      \"type\": \"object\",\n      \"additionalProperties\": false,\n      \"required\": [\n        \"name\",\n        \"subject\",\n        \"brief\"\n      ],\n      \"properties\": {\n        \"name\": {\n          \"description\": \"The new intent's name, one that a join of the batch names.\",\n          \"$ref\": \"#/$defs/intent\"\n        },\n        \"subject\": {\n          \"description\": \"The intent in one line, as Boom's `subject` holds it.\",\n          \"type\": \"string\",\n          \"minLength\": 1\n        },\n        \"brief\": {\n          \"description\": \"The intent's brief, in Markdown.\",\n          \"type\": \"string\",\n          \"minLength\": 1\n        }\n      }\n    },\n    \"proposed_elaboration\": {\n      \"description\": \"Curation's choice of a first elaboration of one or more new intents of the batch.\",\n      \"type\": \"object\",\n      \"additionalProperties\": false,\n      \"required\": [\"kind\", \"intents\"],\n      \"properties\": {\n        \"kind\": {\n          \"description\": \"The kind that the elaboration runs as.\",\n          \"$ref\": \"#/$defs/elaboration_kind\"\n        },\n        \"intents\": {\n          \"description\": \"The new intents that the elaboration covers, one or more, each by its name, one that a join of the batch names.\",\n          \"type\": \"array\",\n          \"minItems\": 1,\n          \"items\": {\n            \"$ref\": \"#/$defs/intent\"\n          }\n        }\n      }\n    },\n    \"elaboration_kind\": {\n      \"description\": \"An elaboration's kind, by the name the drive gives it and with no version: the launch picks the kind's version.\",\n      \"type\": \"string\",\n      \"minLength\": 1,\n      \"maxLength\": 200,\n      \"pattern\": \"^[^@]+$\"\n    },\n    \"answer_hash\": {\n      \"description\": \"The act hash of the member's signed answer to the intent in Boom, its `v7.IntentAnswered`: the SHA-256 of the answer's signed bytes, as 64 lowercase hex digits.\",\n      \"type\": \"string\",\n      \"pattern\": \"^[0-9a-f]{64}$\"\n    },\n    \"signal\": {\n      \"description\": \"The signal, `<key>#<n>`, as a take's join gives it.\",\n      \"type\": \"string\",\n      \"minLength\": 1\n    },\n    \"elaboration\": {\n      \"description\": \"Curation's choice of an elaboration of one or more intents of the batch.\",\n      \"type\": \"object\",\n      \"additionalProperties\": false,\n      \"required\": [\n        \"subject\",\n        \"kind\",\n        \"intents\",\n        \"why\",\n        \"questions\"\n      ],\n      \"properties\": {\n        \"subject\": {\n          \"description\": \"The elaboration in one line, what it is about: the name that each surface shows of it.\",\n          \"type\": \"string\",\n          \"minLength\": 1,\n          \"maxLength\": 80,\n          \"pattern\": \"^[^\\\\r\\\\n]+$\",\n          \"examples\": [\n            \"?\",\n            \"How the shop's one page names the shop, says when it opens and gives its address\"\n          ]\n        },\n        \"kind\": {\n          \"description\": \"The kind that the elaboration runs as.\",\n          \"$ref\": \"#/$defs/elaboration_kind\"\n        },\n        \"intents\": {\n          \"description\": \"The intents that the elaboration covers, one or more, each by its name, one that a join or an attach of the batch names.\",\n          \"type\": \"array\",\n          \"minItems\": 1,\n          \"items\": {\n            \"$ref\": \"#/$defs/intent\"\n          }\n        },\n        \"claims\": {\n          \"description\": \"The accepted claims that the elaboration is about, each `<name>@<version>`, its version 12 lowercase hex digits. Left out where curation names none.\",\n          \"type\": \"array\",\n          \"items\": {\n            \"type\": \"string\",\n            \"pattern\": \"^[a-z0-9]+(-[a-z0-9]+)*@[0-9a-f]{12}$\"\n          }\n        },\n        \"why\": {\n          \"description\": \"Why this kind, in one sentence, as the intent's card shows it.\",\n          \"type\": \"string\",\n          \"minLength\": 1,\n          \"maxLength\": 300\n        },\n        \"questions\": {\n          \"description\": \"The questions that only a member can answer, none where nothing is missing.\",\n          \"type\": \"array\",\n          \"maxItems\": 3,\n          \"items\": {\n            \"$ref\": \"#/$defs/curation_question\"\n          }\n        }\n      }\n    },\n    \"chore\": {\n      \"description\": \"A signal that is small work for one repository, with no intent and no claim.\",\n      \"type\": \"object\",\n      \"additionalProperties\": false,\n      \"required\": [\n        \"signal\",\n        \"repository\",\n        \"subject\",\n        \"why\",\n        \"questions\"\n      ],\n      \"properties\": {\n        \"signal\": {\n          \"$ref\": \"#/$defs/signal\"\n        },\n        \"repository\": {\n          \"description\": \"The registered repository, by its `owner/name`, as the forge names it.\",\n          \"type\": \"string\",\n          \"maxLength\": 200,\n          \"pattern\": \"^[A-Za-z0-9][A-Za-z0-9_.-]*/[A-Za-z0-9_.-]+$\"\n        },\n        \"subject\": {\n          \"description\": \"The work in one line, as its card shows it.\",\n          \"type\": \"string\",\n          \"minLength\": 1,\n          \"maxLength\": 200\n        },\n        \"why\": {\n          \"description\": \"Why the signal is a chore, in one sentence, as the chore's card shows it.\",\n          \"type\": \"string\",\n          \"minLength\": 1,\n          \"maxLength\": 300\n        },\n        \"questions\": {\n          \"description\": \"The questions that only a member can answer, none where nothing is missing.\",\n          \"type\": \"array\",\n          \"maxItems\": 3,\n          \"items\": {\n            \"$ref\": \"#/$defs/curation_question\"\n          }\n        }\n      }\n    },\n    \"other\": {\n      \"description\": \"A signal that leads to no intent and no work.\",\n      \"type\": \"object\",\n      \"additionalProperties\": false,\n      \"required\": [\n        \"signal\",\n        \"move\",\n        \"claim\",\n        \"why\"\n      ],\n      \"properties\": {\n        \"signal\": {\n          \"$ref\": \"#/$defs/signal\"\n        },\n        \"move\": {\n          \"description\": \"What becomes of the signal: nothing, a claim that answers it already, or a claim that it argues with.\",\n          \"enum\": [\n            \"drop\",\n            \"answered\",\n            \"challenge\"\n          ]\n        },\n        \"claim\": {\n          \"description\": \"The claim, `<name>@<version>`, its version 12 lowercase hex digits, for `answered` and `challenge`, and null for `drop`.\",\n          \"type\": [\n            \"string\",\n            \"null\"\n          ],\n          \"pattern\": \"^[a-z0-9]+(-[a-z0-9]+)*@[0-9a-f]{12}$\"\n        },\n        \"why\": {\n          \"description\": \"Why, in one sentence.\",\n          \"type\": \"string\",\n          \"minLength\": 1,\n          \"maxLength\": 300\n        }\n      }\n    },\n    \"matched\": {\n      \"description\": \"A signal of the batch, with the rule that it matched.\",\n      \"type\": \"object\",\n      \"additionalProperties\": false,\n      \"required\": [\n        \"signal\",\n        \"rule\"\n      ],\n      \"properties\": {\n        \"signal\": {\n          \"$ref\": \"#/$defs/signal\"\n        },\n        \"rule\": {\n          \"description\": \"The rule's name in the inbox's settings, null where none matched.\",\n          \"type\": [\n            \"string\",\n            \"null\"\n          ],\n          \"minLength\": 1\n        }\n      }\n    },\n    \"curation_question\": {\n      \"description\": \"One part of a question of curation's: a `question` with no `advice` and no `writes`, since nothing is worked out yet. Curation's list has three parts at most and no `view`.\",\n      \"type\": \"object\",\n      \"additionalProperties\": false,\n      \"required\": [\n        \"text\"\n      ],\n      \"properties\": {\n        \"id\": {\n          \"description\": \"The part's name in its set, which its answer and another part's `only_if` name. Either each part of a set has one or none has.\",\n          \"$ref\": \"#/$defs/part_id\"\n        },\n        \"text\": {\n          \"description\": \"What is asked, in plain words. A page draws it as text, so a tag shows as it was written.\",\n          \"type\": \"string\",\n          \"minLength\": 1\n        },\n        \"answer\": {\n          \"description\": \"How a person answers the part. A part without it is answered in words.\",\n          \"$ref\": \"#/$defs/answer_kind\"\n        },\n        \"optional\": {\n          \"description\": \"True where the part can stay empty.\",\n          \"type\": \"boolean\"\n        },\n        \"options\": {\n          \"description\": \"For `one` and `several`, what the person can pick. None is picked beforehand, and the person can always use their own words.\",\n          \"type\": \"array\",\n          \"minItems\": 1,\n          \"items\": {\n            \"$ref\": \"#/$defs/curation_option\"\n          }\n        },\n        \"least\": {\n          \"description\": \"For `several`, the fewest options to pick. For `number`, the lowest number.\",\n          \"type\": \"number\"\n        },\n        \"most\": {\n          \"description\": \"For `several`, the most options to pick. For `number`, the highest number.\",\n          \"type\": \"number\"\n        },\n        \"takes\": {\n          \"description\": \"For `words`, what they are, in lowercase words joined by `_`: `email`, an email address, `link` or `date`. Any words where it is left out. The list can grow: a reader that does not know the word takes any words and checks nothing. The writer refuses a word that its list lacks, and names it.\",\n          \"type\": \"string\",\n          \"maxLength\": 64,\n          \"pattern\": \"^[a-z0-9]+(_[a-z0-9]+)*$\"\n        },\n        \"long\": {\n          \"description\": \"For `words`, true where the answer takes more than one line.\",\n          \"type\": \"boolean\"\n        },\n        \"draft\": {\n          \"description\": \"For `words`, a text that the person changes. It is no answer until they send it.\",\n          \"$ref\": \"#/$defs/question_words\"\n        },\n        \"suggestions\": {\n          \"description\": \"For `words`, texts that the person can take, each with where it was found.\",\n          \"type\": \"array\",\n          \"minItems\": 1,\n          \"items\": {\n            \"$ref\": \"#/$defs/suggestion\"\n          }\n        },\n        \"unit\": {\n          \"description\": \"For `number`, what is counted, such as `pounds` or `days`.\",\n          \"$ref\": \"#/$defs/question_words\"\n        },\n        \"start\": {\n          \"description\": \"For `number`, where the control stands at first. A number that the person did not set is no answer.\",\n          \"type\": \"number\"\n        },\n        \"only_if\": {\n          \"description\": \"The part is asked only once this option of another part is picked.\",\n          \"$ref\": \"#/$defs/only_if\"\n        }\n      },\n      \"examples\": [\n        {\n          \"text\": \"What is the street now?\"\n        },\n        {\n          \"id\": \"cost\",\n          \"text\": \"Should the page show what a project costs?\",\n          \"answer\": \"one\",\n          \"options\": [\n            {\n              \"id\": \"show\",\n              \"label\": \"Show the price\",\n              \"detail\": \"From the call on Monday\"\n            },\n            {\n              \"id\": \"leave\",\n              \"label\": \"Leave the price out\",\n              \"detail\": \"From the mail on Tuesday\"\n            }\n          ]\n        }\n      ]\n    },\n    \"answer_kind\": {\n      \"description\": \"How a person answers a part, in lowercase words joined by `_`: `words`, in words, `one`, by one option, `several`, by several, `number`, by a number, or `steps`, by the steps that they did. Their own words are always possible. The list can grow: a reader that does not know the word shows the part's text and takes words, and shows each option that the part has as a line with its detail, to read and not to pick. It hides no part of the question for that, also none that waits on an option of this part, and the answer in own words counts. The writer refuses a word that its list lacks, and names it.\",\n      \"type\": \"string\",\n      \"maxLength\": 64,\n      \"pattern\": \"^[a-z0-9]+(_[a-z0-9]+)*$\"\n    },\n    \"curation_option\": {\n      \"description\": \"One thing that the person can pick in a question of curation's: a `question_option` with no `writes`.\",\n      \"type\": \"object\",\n      \"additionalProperties\": false,\n      \"required\": [\n        \"id\",\n        \"label\",\n        \"detail\"\n      ],\n      \"properties\": {\n        \"id\": {\n          \"description\": \"The option's name in its part, which the answer holds.\",\n          \"$ref\": \"#/$defs/part_id\"\n        },\n        \"label\": {\n          \"description\": \"The option in a few words.\",\n          \"$ref\": \"#/$defs/question_words\"\n        },\n        \"detail\": {\n          \"description\": \"What picking it means, in one line.\",\n          \"$ref\": \"#/$defs/question_words\"\n        }\n      }\n    },\n    \"suggestion\": {\n      \"description\": \"A text that the person can take.\",\n      \"type\": \"object\",\n      \"additionalProperties\": false,\n      \"required\": [\n        \"text\",\n        \"from\"\n      ],\n      \"properties\": {\n        \"text\": {\n          \"description\": \"The text.\",\n          \"$ref\": \"#/$defs/question_words\"\n        },\n        \"from\": {\n          \"description\": \"Where it was found.\",\n          \"$ref\": \"#/$defs/question_words\"\n        }\n      }\n    },\n    \"only_if\": {\n      \"description\": \"What must be picked before a part is asked.\",\n      \"type\": \"object\",\n      \"additionalProperties\": false,\n      \"required\": [\n        \"question\",\n        \"option\"\n      ],\n      \"properties\": {\n        \"question\": {\n          \"description\": \"The other part of the same set, by its `id`.\",\n          \"$ref\": \"#/$defs/part_id\"\n        },\n        \"option\": {\n          \"description\": \"The option of that part, by its `id`.\",\n          \"$ref\": \"#/$defs/part_id\"\n        }\n      }\n    },\n    \"part_id\": {\n      \"description\": \"A part's or an option's name: lowercase letters `a` to `z` and digits, in words joined by one hyphen, 64 characters at most.\",\n      \"type\": \"string\",\n      \"maxLength\": 64,\n      \"pattern\": \"^[a-z0-9]+(-[a-z0-9]+)*$\"\n    },\n    \"question_words\": {\n      \"description\": \"Words for a person to read, as plain text. A page draws them as text, so a tag shows as it was written.\",\n      \"type\": \"string\",\n      \"minLength\": 1\n    },\n    \"read_up_to\": {\n      \"description\": \"How far the signer had read this store when they signed: the number of the newest event they had read, and the head of the store's hash tree there.\",\n      \"type\": \"object\",\n      \"additionalProperties\": false,\n      \"required\": [\n        \"number\",\n        \"head\"\n      ],\n      \"properties\": {\n        \"number\": {\n          \"description\": \"The number of the newest event of the store that the signer had read, or 0 for an empty log.\",\n          \"type\": \"integer\",\n          \"minimum\": 0,\n          \"maximum\": 9007199254740991\n        },\n        \"head\": {\n          \"description\": \"The root of the store's hash tree over the events up to that number: 64 lowercase hexadecimal digits.\",\n          \"type\": \"string\",\n          \"pattern\": \"^[0-9a-f]{64}$\"\n        }\n      }\n    }\n  }\n}\n",
    ),
    files: &[
        (
            "BatchAnswered",
            "{\n  \"$schema\": \"https://json-schema.org/draft/2020-12/schema\",\n  \"title\": \"A batch answered\",\n  \"description\": \"A member accepted or declined a batch that curation proposed. The answer adds the batch's decision to its records: an accept makes the batch's moves stand whole, and a decline makes none stand. The event names the batch that the member read, never its question, so an answer to a replaced batch does not count for the batch that replaced it.\",\n  \"x-permission\": \"boomdrive.capture.write\",\n  \"type\": \"object\",\n  \"additionalProperties\": false,\n  \"required\": [\"batch\", \"member\", \"at\", \"answer\", \"joins\", \"attaches\", \"records\"],\n  \"properties\": {\n    \"batch\": {\n      \"description\": \"The batch answered, as the member read it.\",\n      \"$ref\": \"shared.schema.json#/$defs/batch\"\n    },\n    \"member\": {\n      \"description\": \"The member who answered the batch, and the event's maker.\",\n      \"$ref\": \"shared.schema.json#/$defs/member\"\n    },\n    \"at\": {\n      \"$ref\": \"shared.schema.json#/$defs/at\"\n    },\n    \"answer\": {\n      \"description\": \"The member's answer: `accept`, by which the batch's moves stand, or `decline`, by which none does.\",\n      \"type\": \"string\",\n      \"enum\": [\"accept\", \"decline\"]\n    },\n    \"joins\": {\n      \"description\": \"The joins that the answer makes stand, in the batch's order: the batch's own for an accept, and none for a decline.\",\n      \"type\": \"array\",\n      \"items\": {\n        \"$ref\": \"shared.schema.json#/$defs/move\"\n      }\n    },\n    \"attaches\": {\n      \"description\": \"The attaches that the answer makes stand, in the batch's order: the batch's own for an accept, and none for a decline.\",\n      \"type\": \"array\",\n      \"items\": {\n        \"$ref\": \"shared.schema.json#/$defs/move\"\n      }\n    },\n    \"records\": {\n      \"description\": \"The records weir formed for the answer, in weir's text, each by its place under `inbox/`: the batch's `weir-batch/1` decision added to its file under `inbox/moves/batches/`, `stands: yes` for an accept and `stands: no` for a decline, and, for an accept alone, the batch's `weir-move/1` moves added to `inbox/moves/moves.rec`.\",\n      \"$ref\": \"shared.schema.json#/$defs/records\"\n    }\n  },\n  \"examples\": [\n    {\n      \"batch\": \"2026-12-18-b\",\n      \"member\": \"member-7f3a\",\n      \"at\": \"2026-12-18T11:30:00Z\",\n      \"answer\": \"accept\",\n      \"joins\": [\n        {\n          \"signal\": \"mcp/dlv-8b2e4d6f0a1c3e5b7d9f2a4c6e8b0d13#1\",\n          \"intent\": \"orders-exported-as-csv\"\n        },\n        {\n          \"signal\": \"palette/dlv-5c7e9a1b3d5f7092b4d6e8fa1c3e5072#1\",\n          \"intent\": \"orders-exported-as-csv\"\n        },\n        {\n          \"signal\": \"mcp/dlv-c1d3e5f7092b4a6c8e0f1a3b5c7d9e2f#1\",\n          \"intent\": \"exports-arrive-overnight\"\n        }\n      ],\n      \"attaches\": [\n        {\n          \"signal\": \"palette/dlv-3f9c2a7e5b1d4c8a9e0f6b2d7a4c1e85#1\",\n          \"intent\": \"nightly-exports-for-globex\"\n        }\n      ],\n      \"records\": [\n        {\n          \"place\": \"inbox/moves/batches/2026-12-18-b.rec\",\n          \"text\": \"format: weir-batch/1\\nbatch: 2026-12-18-b\\nstands: yes\\ndecided_by: member-7f3a\\ndecided_at: 2026-12-18T11:30:00Z\\n\"\n        },\n        {\n          \"place\": \"inbox/moves/moves.rec\",\n          \"text\": \"format: weir-move/1\\nsignal: mcp/dlv-8b2e4d6f0a1c3e5b7d9f2a4c6e8b0d13#1\\nmove: join\\ntarget: orders-exported-as-csv\\nby: curation\\nat: 2026-12-18T11:00:00Z\\nbatch: 2026-12-18-b\\n\\nformat: weir-move/1\\nsignal: palette/dlv-5c7e9a1b3d5f7092b4d6e8fa1c3e5072#1\\nmove: join\\ntarget: orders-exported-as-csv\\nby: curation\\nat: 2026-12-18T11:00:00Z\\nbatch: 2026-12-18-b\\n\\nformat: weir-move/1\\nsignal: mcp/dlv-c1d3e5f7092b4a6c8e0f1a3b5c7d9e2f#1\\nmove: join\\ntarget: exports-arrive-overnight\\nby: curation\\nat: 2026-12-18T11:00:00Z\\nbatch: 2026-12-18-b\\n\\nformat: weir-move/1\\nsignal: palette/dlv-3f9c2a7e5b1d4c8a9e0f6b2d7a4c1e85#1\\nmove: attach\\ntarget: nightly-exports-for-globex\\nby: curation\\nat: 2026-12-18T11:00:00Z\\nbatch: 2026-12-18-b\\n\"\n        }\n      ]\n    },\n    {\n      \"batch\": \"2026-12-18-b\",\n      \"member\": \"member-7f3a\",\n      \"at\": \"2026-12-18T11:30:00Z\",\n      \"answer\": \"decline\",\n      \"joins\": [],\n      \"attaches\": [],\n      \"records\": [\n        {\n          \"place\": \"inbox/moves/batches/2026-12-18-b.rec\",\n          \"text\": \"format: weir-batch/1\\nbatch: 2026-12-18-b\\nstands: no\\ndecided_by: member-7f3a\\ndecided_at: 2026-12-18T11:30:00Z\\n\"\n        }\n      ]\n    }\n  ]\n}\n",
        ),
        (
            "BatchApplied",
            "{\n  \"$schema\": \"https://json-schema.org/draft/2020-12/schema\",\n  \"title\": \"A batch applied\",\n  \"description\": \"A host wrote the moves of a member's reject or split of an intent in Boom, whole, as one batch that stands once written. A reject's batch holds drops alone, so no join and no attach; a split's joins each signal into one of the split's two intents. Each move replaces its signal's standing move, by its number in weir's text. The member's signed answer in Boom, which `answer_hash` names, says who acted and whether it is a reject or a split.\",\n  \"x-permission\": \"millpond.apply\",\n  \"type\": \"object\",\n  \"additionalProperties\": false,\n  \"required\": [\"batch\", \"host\", \"at\", \"answer_hash\", \"joins\", \"attaches\", \"records\"],\n  \"properties\": {\n    \"batch\": {\n      \"description\": \"The batch applied.\",\n      \"$ref\": \"shared.schema.json#/$defs/batch\"\n    },\n    \"host\": {\n      \"$ref\": \"shared.schema.json#/$defs/host\"\n    },\n    \"at\": {\n      \"$ref\": \"shared.schema.json#/$defs/at\"\n    },\n    \"answer_hash\": {\n      \"$ref\": \"shared.schema.json#/$defs/answer_hash\"\n    },\n    \"joins\": {\n      \"description\": \"The batch's joins, all standing, in the batch's order: each signal that it joins into an intent, and none for a reject.\",\n      \"type\": \"array\",\n      \"items\": {\n        \"$ref\": \"shared.schema.json#/$defs/move\"\n      }\n    },\n    \"attaches\": {\n      \"description\": \"The batch's attaches, all standing, in the batch's order: each signal that it adds to an intent in progress, and none for a reject.\",\n      \"type\": \"array\",\n      \"items\": {\n        \"$ref\": \"shared.schema.json#/$defs/move\"\n      }\n    },\n    \"records\": {\n      \"description\": \"The records weir formed for the batch, in weir's text, each by its place under `inbox/`: the batch's whole file under `inbox/moves/batches/`, its `weir-batch/1` proposal, its `weir-move/1` moves and its decision `stands: yes`, and its moves added to `inbox/moves/moves.rec`.\",\n      \"$ref\": \"shared.schema.json#/$defs/records\"\n    }\n  },\n  \"examples\": [\n    {\n      \"batch\": \"2026-12-18-d\",\n      \"host\": \"build-1\",\n      \"at\": \"2026-12-18T13:00:00Z\",\n      \"answer_hash\": \"084e990a49ba65e622926853785e0ed05c63fc7fbf798a26e8242b5ee3d7ce9f\",\n      \"joins\": [],\n      \"attaches\": [],\n      \"records\": [\n        {\n          \"place\": \"inbox/moves/batches/2026-12-18-d.rec\",\n          \"text\": \"format: weir-batch/1\\nbatch: 2026-12-18-d\\nproposed_by: millpond\\nproposed_at: 2026-12-18T13:00:00Z\\n\\nformat: weir-move/1\\nsignal: mcp/dlv-c1d3e5f7092b4a6c8e0f1a3b5c7d9e2f#1\\nmove: drop\\ntarget: the intent exports-arrive-overnight was rejected\\nnote: the intent exports-arrive-overnight was rejected\\nby: millpond\\nat: 2026-12-18T13:00:00Z\\nbatch: 2026-12-18-d\\nreplaces: 1\\n\\nformat: weir-batch/1\\nbatch: 2026-12-18-d\\nstands: yes\\ndecided_by: millpond\\ndecided_at: 2026-12-18T13:00:00Z\\n\"\n        },\n        {\n          \"place\": \"inbox/moves/moves.rec\",\n          \"text\": \"format: weir-move/1\\nsignal: mcp/dlv-c1d3e5f7092b4a6c8e0f1a3b5c7d9e2f#1\\nmove: drop\\ntarget: the intent exports-arrive-overnight was rejected\\nnote: the intent exports-arrive-overnight was rejected\\nby: millpond\\nat: 2026-12-18T13:00:00Z\\nbatch: 2026-12-18-d\\nreplaces: 1\\n\"\n        }\n      ]\n    },\n    {\n      \"batch\": \"2026-12-18-e\",\n      \"host\": \"build-1\",\n      \"at\": \"2026-12-18T13:05:00Z\",\n      \"answer_hash\": \"ad1a64057f9ab34fecfe3f4ee78660bb0316dbda9370581ffbeb1e8bddf3d598\",\n      \"joins\": [\n        {\n          \"signal\": \"mcp/dlv-8b2e4d6f0a1c3e5b7d9f2a4c6e8b0d13#1\",\n          \"intent\": \"orders-exported-from-the-page\"\n        },\n        {\n          \"signal\": \"palette/dlv-5c7e9a1b3d5f7092b4d6e8fa1c3e5072#1\",\n          \"intent\": \"orders-exported-on-a-schedule\"\n        }\n      ],\n      \"attaches\": [],\n      \"records\": [\n        {\n          \"place\": \"inbox/moves/batches/2026-12-18-e.rec\",\n          \"text\": \"format: weir-batch/1\\nbatch: 2026-12-18-e\\nproposed_by: millpond\\nproposed_at: 2026-12-18T13:05:00Z\\n\\nformat: weir-move/1\\nsignal: mcp/dlv-8b2e4d6f0a1c3e5b7d9f2a4c6e8b0d13#1\\nmove: join\\ntarget: orders-exported-from-the-page\\nby: millpond\\nat: 2026-12-18T13:05:00Z\\nbatch: 2026-12-18-e\\nreplaces: 1\\n\\nformat: weir-move/1\\nsignal: palette/dlv-5c7e9a1b3d5f7092b4d6e8fa1c3e5072#1\\nmove: join\\ntarget: orders-exported-on-a-schedule\\nby: millpond\\nat: 2026-12-18T13:05:00Z\\nbatch: 2026-12-18-e\\nreplaces: 1\\n\\nformat: weir-batch/1\\nbatch: 2026-12-18-e\\nstands: yes\\ndecided_by: millpond\\ndecided_at: 2026-12-18T13:05:00Z\\n\"\n        },\n        {\n          \"place\": \"inbox/moves/moves.rec\",\n          \"text\": \"format: weir-move/1\\nsignal: mcp/dlv-8b2e4d6f0a1c3e5b7d9f2a4c6e8b0d13#1\\nmove: join\\ntarget: orders-exported-from-the-page\\nby: millpond\\nat: 2026-12-18T13:05:00Z\\nbatch: 2026-12-18-e\\nreplaces: 1\\n\\nformat: weir-move/1\\nsignal: palette/dlv-5c7e9a1b3d5f7092b4d6e8fa1c3e5072#1\\nmove: join\\ntarget: orders-exported-on-a-schedule\\nby: millpond\\nat: 2026-12-18T13:05:00Z\\nbatch: 2026-12-18-e\\nreplaces: 1\\n\"\n        }\n      ]\n    }\n  ]\n}\n",
        ),
        (
            "BatchPassed",
            "{\n  \"$schema\": \"https://json-schema.org/draft/2020-12/schema\",\n  \"title\": \"A batch that curation sorted\",\n  \"description\": \"A curation run wrote a batch of moves. The batch stands once written, and no member is asked. It starts no work: each new intent, each elaboration and each chore waits for a member's yes. A reader whose copy lacks this event stops at it and reads nothing after it.\",\n  \"x-permission\": \"millpond.curate\",\n  \"type\": \"object\",\n  \"additionalProperties\": false,\n  \"required\": [\n    \"batch\",\n    \"run\",\n    \"withdraws\",\n    \"host\",\n    \"at\",\n    \"joins\",\n    \"attaches\",\n    \"chores\",\n    \"others\",\n    \"rules\",\n    \"intents\",\n    \"elaborations\",\n    \"records\"\n  ],\n  \"properties\": {\n    \"batch\": {\n      \"description\": \"The batch, by its name as weir names it.\",\n      \"$ref\": \"shared.schema.json#/$defs/batch\"\n    },\n    \"run\": {\n      \"description\": \"The curation run that wrote the batch, by the id of its Flume place.\",\n      \"type\": \"string\",\n      \"minLength\": 1,\n      \"maxLength\": 200\n    },\n    \"withdraws\": {\n      \"description\": \"Each batch of curation's that waited, which this run replaces. The same write gives each `stands: no`, in this event's records.\",\n      \"type\": \"array\",\n      \"items\": {\n        \"$ref\": \"shared.schema.json#/$defs/batch\"\n      }\n    },\n    \"host\": {\n      \"$ref\": \"shared.schema.json#/$defs/host\"\n    },\n    \"at\": {\n      \"$ref\": \"shared.schema.json#/$defs/at\"\n    },\n    \"joins\": {\n      \"description\": \"Each signal that the batch joins into an intent, in the batch's order.\",\n      \"type\": \"array\",\n      \"items\": {\n        \"$ref\": \"shared.schema.json#/$defs/move\"\n      }\n    },\n    \"attaches\": {\n      \"description\": \"Each signal that the batch adds to an intent in progress, in the batch's order.\",\n      \"type\": \"array\",\n      \"items\": {\n        \"$ref\": \"shared.schema.json#/$defs/attach\"\n      }\n    },\n    \"chores\": {\n      \"description\": \"Each signal that is small work for a repository, in the batch's order.\",\n      \"type\": \"array\",\n      \"items\": {\n        \"$ref\": \"shared.schema.json#/$defs/chore\"\n      }\n    },\n    \"others\": {\n      \"description\": \"Each signal that leads to no intent and no work, in the batch's order.\",\n      \"type\": \"array\",\n      \"items\": {\n        \"$ref\": \"shared.schema.json#/$defs/other\"\n      }\n    },\n    \"rules\": {\n      \"description\": \"Each signal of the batch once, with the rule of the inbox's settings that it matched. It decides nothing about the batch, which stands whatever rule its signals matched.\",\n      \"type\": \"array\",\n      \"minItems\": 1,\n      \"items\": {\n        \"$ref\": \"shared.schema.json#/$defs/matched\"\n      }\n    },\n    \"intents\": {\n      \"description\": \"Curation's words for each new intent that a join names. A join into an intent that Boom holds as proposed has no entry.\",\n      \"type\": \"array\",\n      \"items\": {\n        \"$ref\": \"shared.schema.json#/$defs/new_intent\"\n      }\n    },\n    \"elaborations\": {\n      \"description\": \"Curation's choice of an elaboration for each new intent, and for an intent in progress to which the batch adds something new. Each new intent stands in one entry.\",\n      \"type\": \"array\",\n      \"items\": {\n        \"$ref\": \"shared.schema.json#/$defs/elaboration\"\n      }\n    },\n    \"records\": {\n      \"description\": \"The records weir formed for the batch, in weir's text, each by its place under `inbox/`: the batch's whole file under `inbox/moves/batches/`, with its proposal, its moves and its decision `stands: yes`, its moves added to `inbox/moves/moves.rec`, the `item.rec` under `inbox/items/` of each intent that a join names first, and the decision `stands: no` of each batch withdrawn.\",\n      \"$ref\": \"shared.schema.json#/$defs/records\"\n    }\n  },\n  \"examples\": [\n    {\n      \"batch\": \"2027-01-04-a\",\n      \"run\": \"0f1e2d3c4b5a69788796a5b4c3d2e1f0\",\n      \"withdraws\": [],\n      \"host\": \"testhost\",\n      \"at\": \"2027-01-04T09:00:00Z\",\n      \"joins\": [\n        {\n          \"signal\": \"palette/dlv-3f9c2a7e5b1d4c8a9e0f6b2d7a4c1e85#1\",\n          \"intent\": \"the-shop-has-one-page\"\n        }\n      ],\n      \"attaches\": [],\n      \"chores\": [\n        {\n          \"signal\": \"palette/dlv-5c7e9a1b3d5f7092b4d6e8fa1c3e5072#1\",\n          \"repository\": \"acme/shop\",\n          \"subject\": \"Correct the street in the page's footer\",\n          \"why\": \"It is one line on one page, and only the street is missing.\",\n          \"questions\": [\n            {\n              \"text\": \"What is the street now?\"\n            }\n          ]\n        }\n      ],\n      \"others\": [],\n      \"rules\": [\n        {\n          \"signal\": \"palette/dlv-3f9c2a7e5b1d4c8a9e0f6b2d7a4c1e85#1\",\n          \"rule\": null\n        },\n        {\n          \"signal\": \"palette/dlv-5c7e9a1b3d5f7092b4d6e8fa1c3e5072#1\",\n          \"rule\": null\n        }\n      ],\n      \"intents\": [\n        {\n          \"name\": \"the-shop-has-one-page\",\n          \"subject\": \"The shop has one page with its name and one line\",\n          \"brief\": \"> The shop has one page with its name and one line.\\n\\nmember-7f3a, 2027-01-04 08:58 UTC, palette/dlv-3f9c2a7e5b1d4c8a9e0f6b2d7a4c1e85#1\\n\"\n        }\n      ],\n      \"elaborations\": [\n        {\n          \"subject\": \"What the shop's one page holds\",\n          \"kind\": \"ruling\",\n          \"intents\": [\n            \"the-shop-has-one-page\"\n          ],\n          \"why\": \"The words state the rule whole.\",\n          \"questions\": []\n        }\n      ],\n      \"records\": [\n        {\n          \"place\": \"inbox/items/the-shop-has-one-page/item.rec\",\n          \"text\": \"format: weir-item/1\\nitem: the-shop-has-one-page\\nmade_by: join\\nnamed_by: curation\\nnamed_at: 2027-01-04T09:00:00Z\\n\"\n        },\n        {\n          \"place\": \"inbox/moves/batches/2027-01-04-a.rec\",\n          \"text\": \"format: weir-batch/1\\nbatch: 2027-01-04-a\\nproposed_by: curation\\nproposed_at: 2027-01-04T09:00:00Z\\n\\nformat: weir-move/1\\nsignal: palette/dlv-3f9c2a7e5b1d4c8a9e0f6b2d7a4c1e85#1\\nmove: join\\ntarget: the-shop-has-one-page\\nby: curation\\nat: 2027-01-04T09:00:00Z\\nbatch: 2027-01-04-a\\n\\nformat: weir-move/1\\nsignal: palette/dlv-5c7e9a1b3d5f7092b4d6e8fa1c3e5072#1\\nmove: route\\ntarget: acme/shop\\nnote: Correct the street in the page's footer\\nby: curation\\nat: 2027-01-04T09:00:00Z\\nbatch: 2027-01-04-a\\n\\nformat: weir-batch/1\\nbatch: 2027-01-04-a\\nstands: yes\\ndecided_by: curation\\ndecided_at: 2027-01-04T09:00:00Z\\n\"\n        },\n        {\n          \"place\": \"inbox/moves/moves.rec\",\n          \"text\": \"format: weir-move/1\\nsignal: palette/dlv-3f9c2a7e5b1d4c8a9e0f6b2d7a4c1e85#1\\nmove: join\\ntarget: the-shop-has-one-page\\nby: curation\\nat: 2027-01-04T09:00:00Z\\nbatch: 2027-01-04-a\\n\\nformat: weir-move/1\\nsignal: palette/dlv-5c7e9a1b3d5f7092b4d6e8fa1c3e5072#1\\nmove: route\\ntarget: acme/shop\\nnote: Correct the street in the page's footer\\nby: curation\\nat: 2027-01-04T09:00:00Z\\nbatch: 2027-01-04-a\\n\"\n        }\n      ]\n    }\n  ]\n}",
        ),
        (
            "BatchProposed",
            "{\n  \"$schema\": \"https://json-schema.org/draft/2020-12/schema\",\n  \"title\": \"A batch proposed\",\n  \"description\": \"Curation proposed a batch of moves on the inbox's signals, none of which stands until a member accepts the batch or changes it. Each join and each attach of the batch names its signal and the intent in Boom by the intent's name; the batch's other moves stand in its records alone. The event also holds curation's words for each new intent and its choice of each first elaboration, both proposals: Boom alone keeps an intent.\",\n  \"x-permission\": \"millpond.curate\",\n  \"type\": \"object\",\n  \"additionalProperties\": false,\n  \"required\": [\n    \"batch\",\n    \"question\",\n    \"replaces\",\n    \"host\",\n    \"at\",\n    \"joins\",\n    \"attaches\",\n    \"intents\",\n    \"elaborations\",\n    \"records\"\n  ],\n  \"properties\": {\n    \"batch\": {\n      \"description\": \"The batch proposed.\",\n      \"$ref\": \"shared.schema.json#/$defs/batch\"\n    },\n    \"question\": {\n      \"description\": \"The question that the batch asks a member. millpond makes its id when it first asks the question, and a batch that replaces another names the same question.\",\n      \"$ref\": \"shared.schema.json#/$defs/batch_question\"\n    },\n    \"replaces\": {\n      \"description\": \"The name of curation's waiting batch that this one replaces, or null where it replaces none. The same write gives the replaced batch `stands: no`, in this event's records.\",\n      \"type\": [\"string\", \"null\"],\n      \"pattern\": \"^[^/]+$\"\n    },\n    \"host\": {\n      \"$ref\": \"shared.schema.json#/$defs/host\"\n    },\n    \"at\": {\n      \"$ref\": \"shared.schema.json#/$defs/at\"\n    },\n    \"joins\": {\n      \"description\": \"The batch's joins, in the batch's order: each signal that it joins into an intent.\",\n      \"type\": \"array\",\n      \"items\": {\n        \"$ref\": \"shared.schema.json#/$defs/move\"\n      }\n    },\n    \"attaches\": {\n      \"description\": \"The batch's attaches, in the batch's order: each signal that it adds to an intent in progress.\",\n      \"type\": \"array\",\n      \"items\": {\n        \"$ref\": \"shared.schema.json#/$defs/move\"\n      }\n    },\n    \"intents\": {\n      \"description\": \"Curation's words for each new intent that a join of the batch names. A join into an intent that Boom already holds as proposed has no entry, and the list is empty where the batch names no new intent.\",\n      \"type\": \"array\",\n      \"items\": {\n        \"$ref\": \"shared.schema.json#/$defs/new_intent\"\n      }\n    },\n    \"elaborations\": {\n      \"description\": \"Curation's choice of each first elaboration of the batch's new intents, empty where it makes none. A new intent that no entry covers takes the drive's default.\",\n      \"type\": \"array\",\n      \"items\": {\n        \"$ref\": \"shared.schema.json#/$defs/proposed_elaboration\"\n      }\n    },\n    \"records\": {\n      \"description\": \"The records weir formed for the proposal, in weir's text, each by its place under `inbox/`: the batch's file under `inbox/moves/batches/`, its `weir-batch/1` proposal and its `weir-move/1` moves, none of them standing, and, where the batch replaces another, the replaced batch's `weir-batch/1` decision `stands: no`, added to that batch's file.\",\n      \"$ref\": \"shared.schema.json#/$defs/records\"\n    }\n  },\n  \"examples\": [\n    {\n      \"batch\": \"2026-12-18-a\",\n      \"question\": \"01a28861-2e80-7c3e-9a41-5d8f2b6e0c17\",\n      \"replaces\": null,\n      \"host\": \"build-1\",\n      \"at\": \"2026-12-18T09:00:00Z\",\n      \"joins\": [\n        {\n          \"signal\": \"mcp/dlv-8b2e4d6f0a1c3e5b7d9f2a4c6e8b0d13#1\",\n          \"intent\": \"orders-exported-as-csv\"\n        }\n      ],\n      \"attaches\": [\n        {\n          \"signal\": \"palette/dlv-3f9c2a7e5b1d4c8a9e0f6b2d7a4c1e85#1\",\n          \"intent\": \"nightly-exports-for-globex\"\n        }\n      ],\n      \"intents\": [\n        {\n          \"name\": \"orders-exported-as-csv\",\n          \"subject\": \"A member exports a drive's orders as CSV\",\n          \"brief\": \"## What the signals ask\\n\\n- A CSV of the orders that the page lists\\n\"\n        }\n      ],\n      \"elaborations\": [\n        {\n          \"kind\": \"research\",\n          \"intents\": [\"orders-exported-as-csv\"]\n        }\n      ],\n      \"records\": [\n        {\n          \"place\": \"inbox/moves/batches/2026-12-18-a.rec\",\n          \"text\": \"format: weir-batch/1\\nbatch: 2026-12-18-a\\nproposed_by: curation\\nproposed_at: 2026-12-18T09:00:00Z\\n\\nformat: weir-move/1\\nsignal: mcp/dlv-8b2e4d6f0a1c3e5b7d9f2a4c6e8b0d13#1\\nmove: join\\ntarget: orders-exported-as-csv\\nby: curation\\nat: 2026-12-18T09:00:00Z\\nbatch: 2026-12-18-a\\n\\nformat: weir-move/1\\nsignal: palette/dlv-3f9c2a7e5b1d4c8a9e0f6b2d7a4c1e85#1\\nmove: attach\\ntarget: nightly-exports-for-globex\\nby: curation\\nat: 2026-12-18T09:00:00Z\\nbatch: 2026-12-18-a\\n\"\n        }\n      ]\n    },\n    {\n      \"batch\": \"2026-12-18-b\",\n      \"question\": \"01a28861-2e80-7c3e-9a41-5d8f2b6e0c17\",\n      \"replaces\": \"2026-12-18-a\",\n      \"host\": \"build-1\",\n      \"at\": \"2026-12-18T11:00:00Z\",\n      \"joins\": [\n        {\n          \"signal\": \"mcp/dlv-8b2e4d6f0a1c3e5b7d9f2a4c6e8b0d13#1\",\n          \"intent\": \"orders-exported-as-csv\"\n        },\n        {\n          \"signal\": \"palette/dlv-5c7e9a1b3d5f7092b4d6e8fa1c3e5072#1\",\n          \"intent\": \"orders-exported-as-csv\"\n        },\n        {\n          \"signal\": \"mcp/dlv-c1d3e5f7092b4a6c8e0f1a3b5c7d9e2f#1\",\n          \"intent\": \"exports-arrive-overnight\"\n        }\n      ],\n      \"attaches\": [\n        {\n          \"signal\": \"palette/dlv-3f9c2a7e5b1d4c8a9e0f6b2d7a4c1e85#1\",\n          \"intent\": \"nightly-exports-for-globex\"\n        }\n      ],\n      \"intents\": [\n        {\n          \"name\": \"orders-exported-as-csv\",\n          \"subject\": \"A member exports a drive's orders as CSV\",\n          \"brief\": \"## What the signals ask\\n\\n- A CSV of the orders that the page lists\\n- The same CSV each Monday, with no click\\n\"\n        },\n        {\n          \"name\": \"exports-arrive-overnight\",\n          \"subject\": \"An export asked for in the evening is there by morning\",\n          \"brief\": \"## What the signal asks\\n\\n- A large export runs overnight and waits in the morning\\n\"\n        }\n      ],\n      \"elaborations\": [\n        {\n          \"kind\": \"research\",\n          \"intents\": [\"orders-exported-as-csv\", \"exports-arrive-overnight\"]\n        }\n      ],\n      \"records\": [\n        {\n          \"place\": \"inbox/moves/batches/2026-12-18-a.rec\",\n          \"text\": \"format: weir-batch/1\\nbatch: 2026-12-18-a\\nstands: no\\ndecided_by: curation\\ndecided_at: 2026-12-18T11:00:00Z\\n\"\n        },\n        {\n          \"place\": \"inbox/moves/batches/2026-12-18-b.rec\",\n          \"text\": \"format: weir-batch/1\\nbatch: 2026-12-18-b\\nproposed_by: curation\\nproposed_at: 2026-12-18T11:00:00Z\\n\\nformat: weir-move/1\\nsignal: mcp/dlv-8b2e4d6f0a1c3e5b7d9f2a4c6e8b0d13#1\\nmove: join\\ntarget: orders-exported-as-csv\\nby: curation\\nat: 2026-12-18T11:00:00Z\\nbatch: 2026-12-18-b\\n\\nformat: weir-move/1\\nsignal: palette/dlv-5c7e9a1b3d5f7092b4d6e8fa1c3e5072#1\\nmove: join\\ntarget: orders-exported-as-csv\\nby: curation\\nat: 2026-12-18T11:00:00Z\\nbatch: 2026-12-18-b\\n\\nformat: weir-move/1\\nsignal: mcp/dlv-c1d3e5f7092b4a6c8e0f1a3b5c7d9e2f#1\\nmove: join\\ntarget: exports-arrive-overnight\\nby: curation\\nat: 2026-12-18T11:00:00Z\\nbatch: 2026-12-18-b\\n\\nformat: weir-move/1\\nsignal: palette/dlv-3f9c2a7e5b1d4c8a9e0f6b2d7a4c1e85#1\\nmove: attach\\ntarget: nightly-exports-for-globex\\nby: curation\\nat: 2026-12-18T11:00:00Z\\nbatch: 2026-12-18-b\\n\"\n        }\n      ]\n    }\n  ]\n}\n",
        ),
        (
            "BatchWritten",
            "{\n  \"$schema\": \"https://json-schema.org/draft/2020-12/schema\",\n  \"title\": \"A batch written\",\n  \"description\": \"A member changed a batch that curation proposed: the member's new batch, written whole in their name, which stands once written and replaces curation's. Each join and each attach of the new batch names its signal and the intent in Boom by the intent's name; the batch's other moves stand in its records alone. Curation's words for a new intent that the member keeps stay on the replaced batch's `v1.BatchProposed`, which `replaces` leads to.\",\n  \"x-permission\": \"boomdrive.capture.write\",\n  \"type\": \"object\",\n  \"additionalProperties\": false,\n  \"required\": [\"batch\", \"member\", \"at\", \"replaces\", \"joins\", \"attaches\", \"records\"],\n  \"properties\": {\n    \"batch\": {\n      \"description\": \"The member's new batch.\",\n      \"$ref\": \"shared.schema.json#/$defs/batch\"\n    },\n    \"member\": {\n      \"description\": \"The member who changed the batch, and the event's maker.\",\n      \"$ref\": \"shared.schema.json#/$defs/member\"\n    },\n    \"at\": {\n      \"$ref\": \"shared.schema.json#/$defs/at\"\n    },\n    \"replaces\": {\n      \"description\": \"The name of curation's batch that this one replaces. The same write gives the replaced batch `stands: no`, in this event's records.\",\n      \"$ref\": \"shared.schema.json#/$defs/batch\"\n    },\n    \"joins\": {\n      \"description\": \"The new batch's joins, all standing, in the batch's order: each signal that it joins into an intent.\",\n      \"type\": \"array\",\n      \"items\": {\n        \"$ref\": \"shared.schema.json#/$defs/move\"\n      }\n    },\n    \"attaches\": {\n      \"description\": \"The new batch's attaches, all standing, in the batch's order: each signal that it adds to an intent in progress.\",\n      \"type\": \"array\",\n      \"items\": {\n        \"$ref\": \"shared.schema.json#/$defs/move\"\n      }\n    },\n    \"records\": {\n      \"description\": \"The records weir formed for the change, in weir's text, each by its place under `inbox/`: the replaced batch's `weir-batch/1` decision `stands: no` added to its file under `inbox/moves/batches/`; the new batch's whole file there, its `weir-batch/1` proposal, its `weir-move/1` moves and its decision `stands: yes`; and its moves added to `inbox/moves/moves.rec`, each made by the member.\",\n      \"$ref\": \"shared.schema.json#/$defs/records\"\n    }\n  },\n  \"examples\": [\n    {\n      \"batch\": \"2026-12-18-c\",\n      \"member\": \"member-7f3a\",\n      \"at\": \"2026-12-18T11:30:00Z\",\n      \"replaces\": \"2026-12-18-b\",\n      \"joins\": [\n        {\n          \"signal\": \"mcp/dlv-8b2e4d6f0a1c3e5b7d9f2a4c6e8b0d13#1\",\n          \"intent\": \"orders-exported-as-csv\"\n        },\n        {\n          \"signal\": \"palette/dlv-5c7e9a1b3d5f7092b4d6e8fa1c3e5072#1\",\n          \"intent\": \"orders-exported-as-csv\"\n        }\n      ],\n      \"attaches\": [\n        {\n          \"signal\": \"palette/dlv-3f9c2a7e5b1d4c8a9e0f6b2d7a4c1e85#1\",\n          \"intent\": \"nightly-exports-for-globex\"\n        }\n      ],\n      \"records\": [\n        {\n          \"place\": \"inbox/moves/batches/2026-12-18-b.rec\",\n          \"text\": \"format: weir-batch/1\\nbatch: 2026-12-18-b\\nstands: no\\ndecided_by: member-7f3a\\ndecided_at: 2026-12-18T11:30:00Z\\n\"\n        },\n        {\n          \"place\": \"inbox/moves/batches/2026-12-18-c.rec\",\n          \"text\": \"format: weir-batch/1\\nbatch: 2026-12-18-c\\nproposed_by: member-7f3a\\nproposed_at: 2026-12-18T11:30:00Z\\n\\nformat: weir-move/1\\nsignal: mcp/dlv-8b2e4d6f0a1c3e5b7d9f2a4c6e8b0d13#1\\nmove: join\\ntarget: orders-exported-as-csv\\nby: member-7f3a\\nat: 2026-12-18T11:30:00Z\\nbatch: 2026-12-18-c\\n\\nformat: weir-move/1\\nsignal: palette/dlv-5c7e9a1b3d5f7092b4d6e8fa1c3e5072#1\\nmove: join\\ntarget: orders-exported-as-csv\\nby: member-7f3a\\nat: 2026-12-18T11:30:00Z\\nbatch: 2026-12-18-c\\n\\nformat: weir-move/1\\nsignal: palette/dlv-3f9c2a7e5b1d4c8a9e0f6b2d7a4c1e85#1\\nmove: attach\\ntarget: nightly-exports-for-globex\\nby: member-7f3a\\nat: 2026-12-18T11:30:00Z\\nbatch: 2026-12-18-c\\n\\nformat: weir-batch/1\\nbatch: 2026-12-18-c\\nstands: yes\\ndecided_by: member-7f3a\\ndecided_at: 2026-12-18T11:30:00Z\\n\"\n        },\n        {\n          \"place\": \"inbox/moves/moves.rec\",\n          \"text\": \"format: weir-move/1\\nsignal: mcp/dlv-8b2e4d6f0a1c3e5b7d9f2a4c6e8b0d13#1\\nmove: join\\ntarget: orders-exported-as-csv\\nby: member-7f3a\\nat: 2026-12-18T11:30:00Z\\nbatch: 2026-12-18-c\\n\\nformat: weir-move/1\\nsignal: palette/dlv-5c7e9a1b3d5f7092b4d6e8fa1c3e5072#1\\nmove: join\\ntarget: orders-exported-as-csv\\nby: member-7f3a\\nat: 2026-12-18T11:30:00Z\\nbatch: 2026-12-18-c\\n\\nformat: weir-move/1\\nsignal: palette/dlv-3f9c2a7e5b1d4c8a9e0f6b2d7a4c1e85#1\\nmove: attach\\ntarget: nightly-exports-for-globex\\nby: member-7f3a\\nat: 2026-12-18T11:30:00Z\\nbatch: 2026-12-18-c\\n\"\n        }\n      ]\n    }\n  ]\n}\n",
        ),
        (
            "CaptureOffered",
            "{\n  \"$schema\": \"https://json-schema.org/draft/2020-12/schema\",\n  \"title\": \"A capture offered\",\n  \"description\": \"A member offered words to the drive's inbox, from the palette or from their agent through the cloud's MCP server. The cloud writes it for the member by millpond's store's own method, under the member's own permission, keyed by its delivery, and no client's push of it is taken. A host's intake takes the offer as a capture keyed `<surface>/<delivery>`, with one signal of kind ask asserted by the member. The offer starts no work.\",\n  \"x-permission\": \"boomdrive.capture.write\",\n  \"type\": \"object\",\n  \"additionalProperties\": false,\n  \"required\": [\"delivery\", \"member\", \"surface\", \"client\", \"words\", \"new_intent\", \"at\"],\n  \"properties\": {\n    \"delivery\": {\n      \"description\": \"The delivery that carried the offer, by which a second delivery of it writes nothing more.\",\n      \"$ref\": \"shared.schema.json#/$defs/delivery\"\n    },\n    \"member\": {\n      \"description\": \"The member who offered the words, and the event's maker.\",\n      \"$ref\": \"shared.schema.json#/$defs/member\"\n    },\n    \"surface\": {\n      \"description\": \"Where the member offered the words: the drive's palette, or their agent through the cloud's MCP server.\",\n      \"type\": \"string\",\n      \"enum\": [\"palette\", \"mcp\"]\n    },\n    \"client\": {\n      \"description\": \"The client's name as the member's token names it, for `mcp`, and null for `palette`.\",\n      \"type\": [\"string\", \"null\"],\n      \"minLength\": 1,\n      \"maxLength\": 200\n    },\n    \"words\": {\n      \"description\": \"The words offered, whole.\",\n      \"$ref\": \"shared.schema.json#/$defs/words\"\n    },\n    \"new_intent\": {\n      \"description\": \"Whether the member marked the words as a new intent. Curation proposes a marked capture as a new intent. The mark is a fact of the offer, never read from the words.\",\n      \"type\": \"boolean\"\n    },\n    \"at\": {\n      \"$ref\": \"shared.schema.json#/$defs/at\"\n    }\n  },\n  \"examples\": [\n    {\n      \"delivery\": \"dlv-3f9c2a7e5b1d4c8a9e0f6b2d7a4c1e85\",\n      \"member\": \"member-7f3a\",\n      \"surface\": \"palette\",\n      \"client\": null,\n      \"words\": \"Globex asked whether exports can run nightly\",\n      \"new_intent\": false,\n      \"at\": \"2026-12-15T09:00:00Z\"\n    },\n    {\n      \"delivery\": \"dlv-8b2e4d6f0a1c3e5b7d9f2a4c6e8b0d13\",\n      \"member\": \"member-7f3a\",\n      \"surface\": \"mcp\",\n      \"client\": \"Claude Code\",\n      \"words\": \"Globex wants orders exported as CSV\",\n      \"new_intent\": true,\n      \"at\": \"2026-12-15T09:05:00Z\"\n    }\n  ]\n}\n",
        ),
        (
            "CaptureRead",
            "{\n  \"$schema\": \"https://json-schema.org/draft/2020-12/schema\",\n  \"title\": \"A capture read\",\n  \"description\": \"A reader read one capture that waited unread, and weir wrote the reading in one write: the capture's signals, numbered from 1 in the order the reader gave them, or, for a reading of none, weir's one line that marks the capture read.\",\n  \"x-permission\": \"millpond.reading\",\n  \"type\": \"object\",\n  \"additionalProperties\": false,\n  \"required\": [\"key\", \"host\", \"at\", \"records\"],\n  \"properties\": {\n    \"key\": {\n      \"description\": \"The key of the capture read.\",\n      \"$ref\": \"shared.schema.json#/$defs/key\"\n    },\n    \"host\": {\n      \"$ref\": \"shared.schema.json#/$defs/host\"\n    },\n    \"at\": {\n      \"$ref\": \"shared.schema.json#/$defs/at\"\n    },\n    \"records\": {\n      \"description\": \"The records weir formed for the reading: the capture's `signals.rec`, whole, holding its signals in `weir-signal/1` records, or the one line `# weir-signal/1: read, no signals` for a reading of none.\",\n      \"$ref\": \"shared.schema.json#/$defs/records\"\n    }\n  },\n  \"examples\": [\n    {\n      \"key\": \"meeting/wispr/8f2c41d9\",\n      \"host\": \"build-1\",\n      \"at\": \"2026-12-11T17:20:00Z\",\n      \"records\": [\n        {\n          \"place\": \"inbox/captures/meeting/wispr/8f2c41d9/signals.rec\",\n          \"text\": \"format: weir-signal/1\\nsignal: meeting/wispr/8f2c41d9#1\\nkind: commitment\\nasserted_by: Dana Okafor\\nassertion: Dana sends the revised rollout plan to the team by Friday.\\nsubjects: rollout\\nexcerpt: I'll send the revised rollout plan to everyone by Friday.\\nposition: 8f2c41d9/turns.txt:14\\n\\nformat: weir-signal/1\\nsignal: meeting/wispr/8f2c41d9#2\\nkind: question\\nasserted_by: Lee Marsh\\nassertion: Lee asks whether staging takes the new schema before production does.\\nsubjects: staging\\nsubjects: schema\\nexcerpt: Does staging get the new schema before production does?\\nposition: 8f2c41d9/turns.txt:22\\n\"\n        }\n      ]\n    },\n    {\n      \"key\": \"meeting/wispr/b71e0a35\",\n      \"host\": \"build-2\",\n      \"at\": \"2026-12-11T18:05:00Z\",\n      \"records\": [\n        {\n          \"place\": \"inbox/captures/meeting/wispr/b71e0a35/signals.rec\",\n          \"text\": \"# weir-signal/1: read, no signals\\n\"\n        }\n      ]\n    }\n  ]\n}\n",
        ),
        (
            "CaptureTaken",
            "{\n  \"$schema\": \"https://json-schema.org/draft/2020-12/schema\",\n  \"title\": \"A capture taken\",\n  \"description\": \"A capture was taken into the inbox by a run of an adapter or by the intake, in one write with its own signal and its rule's move or wait. millpond keeps a rule's wait until a capture answers it. A capture that answers a wait has no own signal, and its rule's join or wait is of the signal that waits.\",\n  \"x-permission\": \"millpond.take\",\n  \"type\": \"object\",\n  \"additionalProperties\": false,\n  \"required\": [\"key\", \"host\", \"at\", \"adapter\", \"join\", \"wait\", \"answers\", \"records\"],\n  \"properties\": {\n    \"key\": {\n      \"description\": \"The capture's key.\",\n      \"$ref\": \"shared.schema.json#/$defs/key\"\n    },\n    \"host\": {\n      \"$ref\": \"shared.schema.json#/$defs/host\"\n    },\n    \"at\": {\n      \"$ref\": \"shared.schema.json#/$defs/at\"\n    },\n    \"adapter\": {\n      \"description\": \"The adapter whose run offered the capture, or null where the intake took it.\",\n      \"type\": [\"string\", \"null\"],\n      \"minLength\": 1\n    },\n    \"join\": {\n      \"description\": \"The move by which the capture's rule joined a signal to the rule's window, or null where no rule joined one.\",\n      \"type\": [\"object\", \"null\"],\n      \"additionalProperties\": false,\n      \"required\": [\"signal\", \"window\", \"rule\"],\n      \"properties\": {\n        \"signal\": {\n          \"description\": \"The signal joined: the capture's own, `<key>#1`, or, for a capture that answers a wait, the signal that waits.\",\n          \"type\": \"string\",\n          \"minLength\": 1\n        },\n        \"window\": {\n          \"description\": \"The window it joined.\",\n          \"$ref\": \"shared.schema.json#/$defs/window\"\n        },\n        \"rule\": {\n          \"description\": \"The rule that joined it.\",\n          \"$ref\": \"shared.schema.json#/$defs/rule\"\n        }\n      }\n    },\n    \"wait\": {\n      \"description\": \"The rule's wait that the take handed in place of its move, which millpond keeps until a capture answers it, or null where no rule waits.\",\n      \"type\": [\"object\", \"null\"],\n      \"additionalProperties\": false,\n      \"required\": [\"signal\", \"rule\", \"until\"],\n      \"properties\": {\n        \"signal\": {\n          \"description\": \"The signal that waits: the capture's own, `<key>#1`, or, for a capture that answers a wait, the signal that waited on it.\",\n          \"type\": \"string\",\n          \"minLength\": 1\n        },\n        \"rule\": {\n          \"description\": \"The rule that waits.\",\n          \"$ref\": \"shared.schema.json#/$defs/rule\"\n        },\n        \"until\": {\n          \"description\": \"The instant the rule's match holds at, in RFC 3339 in UTC.\",\n          \"type\": \"string\",\n          \"format\": \"date-time\",\n          \"pattern\": \"^[0-9]{4}-[0-9]{2}-[0-9]{2}T[0-9]{2}:[0-9]{2}:[0-9]{2}(\\\\.[0-9]{1,9})?Z$\"\n        }\n      }\n    },\n    \"answers\": {\n      \"description\": \"The wait that the capture answers, as its record's `wait_rule` and `wait_signal` name it, or null where it answers none.\",\n      \"type\": [\"object\", \"null\"],\n      \"additionalProperties\": false,\n      \"required\": [\"rule\", \"signal\"],\n      \"properties\": {\n        \"rule\": {\n          \"description\": \"The rule that waits, the record's `wait_rule`.\",\n          \"$ref\": \"shared.schema.json#/$defs/rule\"\n        },\n        \"signal\": {\n          \"description\": \"The signal that waits, the record's `wait_signal`.\",\n          \"type\": \"string\",\n          \"minLength\": 1\n        }\n      }\n    },\n    \"records\": {\n      \"description\": \"The records weir formed for the take, in weir's text, each by its place under `inbox/`. The capture's record, its `capture.rec`, is `weir-capture/2`: with a `soak` field for each soak its offer stated, and, for a capture that answers a wait, its `wait_rule` and `wait_signal`.\",\n      \"$ref\": \"shared.schema.json#/$defs/records\"\n    }\n  },\n  \"examples\": [\n    {\n      \"key\": \"release/npm/zod/3.23.10\",\n      \"host\": \"build-1\",\n      \"at\": \"2026-12-14T09:05:00Z\",\n      \"adapter\": null,\n      \"join\": null,\n      \"wait\": {\n        \"signal\": \"release/npm/zod/3.23.10#1\",\n        \"rule\": \"point-releases\",\n        \"until\": \"2026-12-15T09:00:00Z\"\n      },\n      \"answers\": null,\n      \"records\": [\n        {\n          \"place\": \"inbox/captures/release/npm/zod/3.23.10/capture.rec\",\n          \"text\": \"format: weir-capture/2\\nkey: release/npm/zod/3.23.10\\nsource: release\\nevent_at: 2026-12-14T08:30:00Z\\ntitle: zod 3.23.10\\nurl: https://www.npmjs.com/package/zod/v/3.23.10\\ncame_in: intake\\nmachine: build-1\\ntaken_at: 2026-12-14T09:05:00Z\\nunread: no\\nsoak: 2026-12-14T09:00:00Z \\\"production\\\"\\nfact: identity \\\"pkg:npm/zod\\\"\\nfact: level \\\"patch\\\"\\nfact: version \\\"3.23.10\\\"\\n\"\n        },\n        {\n          \"place\": \"inbox/captures/release/npm/zod/3.23.10/signals.rec\",\n          \"text\": \"format: weir-signal/1\\nsignal: release/npm/zod/3.23.10#1\\nkind: ask\\nasserted_by: colinhacks/zod\\nassertion: zod 3.23.10 is released.\\nsubjects: release\\nsubjects: zod\\nargues_with: package.json\\nexcerpt: ## zod v3.23.10\\n+\\n+ - Fix a regression in z.union\\n+\\nposition: release notes\\n\"\n        }\n      ]\n    },\n    {\n      \"key\": \"release/npm/zod/3.23.10/point-releases/20261214T090000Z\",\n      \"host\": \"build-1\",\n      \"at\": \"2026-12-15T09:01:00Z\",\n      \"adapter\": \"releases\",\n      \"join\": {\n        \"signal\": \"release/npm/zod/3.23.10#1\",\n        \"window\": \"point-releases-20261215T090100Z\",\n        \"rule\": \"point-releases\"\n      },\n      \"wait\": null,\n      \"answers\": {\n        \"rule\": \"point-releases\",\n        \"signal\": \"release/npm/zod/3.23.10#1\"\n      },\n      \"records\": [\n        {\n          \"place\": \"inbox/captures/release/npm/zod/3.23.10/point-releases/20261214T090000Z/capture.rec\",\n          \"text\": \"format: weir-capture/2\\nkey: release/npm/zod/3.23.10/point-releases/20261214T090000Z\\nsource: release\\nevent_at: 2026-12-14T08:30:00Z\\ntitle: zod 3.23.10\\nurl: https://www.npmjs.com/package/zod/v/3.23.10\\ncame_in: run:releases\\nmachine: build-1\\ntaken_at: 2026-12-15T09:01:00Z\\nunread: no\\nwait_rule: point-releases\\nwait_signal: release/npm/zod/3.23.10#1\\nsoak: 2026-12-14T09:00:00Z \\\"production\\\"\\nfact: identity \\\"pkg:npm/zod\\\"\\nfact: level \\\"patch\\\"\\nfact: version \\\"3.23.10\\\"\\n\"\n        },\n        {\n          \"place\": \"inbox/items/point-releases-20261215T090100Z/item.rec\",\n          \"text\": \"format: weir-item/1\\nitem: point-releases-20261215T090100Z\\nmade_by: join\\nnamed_by: rule:point-releases\\nnamed_at: 2026-12-15T09:01:00Z\\nrule: point-releases\\npriority: low\\n\"\n        },\n        {\n          \"place\": \"inbox/moves/moves.rec\",\n          \"text\": \"format: weir-move/1\\nsignal: release/npm/zod/3.23.10#1\\nmove: join\\ntarget: point-releases-20261215T090100Z\\nby: rule:point-releases\\nat: 2026-12-15T09:01:00Z\\n\"\n        }\n      ]\n    }\n  ]\n}\n",
        ),
        (
            "CapturesImported",
            "{\n  \"$schema\": \"https://json-schema.org/draft/2020-12/schema\",\n  \"title\": \"Captures imported\",\n  \"description\": \"Captures were imported into the inbox by weir's import, with their signals and moves, in one write.\",\n  \"x-permission\": \"millpond.import\",\n  \"type\": \"object\",\n  \"additionalProperties\": false,\n  \"required\": [\"keys\", \"host\", \"at\", \"records\"],\n  \"properties\": {\n    \"keys\": {\n      \"description\": \"The key of each capture imported.\",\n      \"type\": \"array\",\n      \"minItems\": 1,\n      \"items\": {\n        \"$ref\": \"shared.schema.json#/$defs/key\"\n      }\n    },\n    \"host\": {\n      \"$ref\": \"shared.schema.json#/$defs/host\"\n    },\n    \"at\": {\n      \"$ref\": \"shared.schema.json#/$defs/at\"\n    },\n    \"records\": {\n      \"$ref\": \"shared.schema.json#/$defs/records\"\n    }\n  },\n  \"examples\": [\n    {\n      \"keys\": [\"release/github/boomdrivedev/sluice/0.97.0\"],\n      \"host\": \"build-1\",\n      \"at\": \"2026-11-19T10:03:00Z\",\n      \"records\": [\n        {\n          \"place\": \"inbox/captures/release/github/boomdrivedev/sluice/0.97.0/capture.rec\",\n          \"text\": \"key: release/github/boomdrivedev/sluice/0.97.0\\nsource: release\\nevent_at: 2026-11-19T09:58:00Z\\ntaken_at: 2026-11-19T10:03:00Z\\ntaken_by: build-1\\n\"\n        },\n        {\n          \"place\": \"inbox/captures/release/github/boomdrivedev/sluice/0.97.0/signals.rec\",\n          \"text\": \"signal: release/github/boomdrivedev/sluice/0.97.0#1\\nkind: ask\\nasserted_by: boomdrivedev/sluice\\nassertion: sluice 0.97.0 is released; the repository pins 0.95.1.\\n\"\n        }\n      ]\n    }\n  ]\n}\n",
        ),
        (
            "CursorMoved",
            "{\n  \"$schema\": \"https://json-schema.org/draft/2020-12/schema\",\n  \"title\": \"An adapter's cursor moved\",\n  \"description\": \"A complete run of an adapter offered a cursor, and the adapter's cursor for the drive moved to the last cursor the run offered. millpond writes it after the events of the captures the run took, and writes none for a run that failed or offered no cursor. An adapter's cursor for the drive is the `cursor` of its newest `v1.CursorMoved` in the store's order, or none where the store holds none.\",\n  \"x-permission\": \"millpond.take\",\n  \"type\": \"object\",\n  \"additionalProperties\": false,\n  \"required\": [\"adapter\", \"cursor\", \"host\", \"at\"],\n  \"properties\": {\n    \"adapter\": {\n      \"$ref\": \"shared.schema.json#/$defs/adapter\"\n    },\n    \"cursor\": {\n      \"description\": \"The last cursor the run offered, kept as the adapter wrote it and never read for meaning.\",\n      \"type\": \"string\"\n    },\n    \"host\": {\n      \"$ref\": \"shared.schema.json#/$defs/host\"\n    },\n    \"at\": {\n      \"$ref\": \"shared.schema.json#/$defs/at\"\n    }\n  },\n  \"examples\": [\n    {\n      \"adapter\": \"releases\",\n      \"cursor\": \"2026-11-19T10:00:00Z\",\n      \"host\": \"build-2\",\n      \"at\": \"2026-11-19T10:05:00Z\"\n    },\n    {\n      \"adapter\": \"releases\",\n      \"cursor\": \"page=3&since=2026-11-20\",\n      \"host\": \"build-1\",\n      \"at\": \"2026-11-20T10:05:00Z\"\n    }\n  ]\n}\n",
        ),
        (
            "SendLanded",
            "{\n  \"$schema\": \"https://json-schema.org/draft/2020-12/schema\",\n  \"title\": \"A send's landing\",\n  \"description\": \"A send's place landed its work, as sluice's record of the place's branch says.\",\n  \"x-permission\": \"millpond.land\",\n  \"type\": \"object\",\n  \"additionalProperties\": false,\n  \"required\": [\"window\", \"send\", \"branch\", \"revision\", \"host\", \"at\", \"records\"],\n  \"properties\": {\n    \"window\": {\n      \"description\": \"The window whose send landed.\",\n      \"$ref\": \"shared.schema.json#/$defs/window\"\n    },\n    \"send\": {\n      \"description\": \"The send's number on the window.\",\n      \"$ref\": \"shared.schema.json#/$defs/send\"\n    },\n    \"branch\": {\n      \"description\": \"The branch the place's work landed onto.\",\n      \"type\": \"string\",\n      \"minLength\": 1\n    },\n    \"revision\": {\n      \"description\": \"The landing's revision, as sluice recorded it.\",\n      \"type\": \"string\",\n      \"minLength\": 1\n    },\n    \"host\": {\n      \"$ref\": \"shared.schema.json#/$defs/host\"\n    },\n    \"at\": {\n      \"$ref\": \"shared.schema.json#/$defs/at\"\n    },\n    \"records\": {\n      \"$ref\": \"shared.schema.json#/$defs/records\"\n    }\n  },\n  \"examples\": [\n    {\n      \"window\": \"family-20261119T101000Z\",\n      \"send\": 1,\n      \"branch\": \"main\",\n      \"revision\": \"abc1234\",\n      \"host\": \"build-1\",\n      \"at\": \"2026-11-19T11:00:00Z\",\n      \"records\": [\n        {\n          \"place\": \"inbox/items/family-20261119T101000Z/sends.rec\",\n          \"text\": \"format: weir-send/1\\nitem: family-20261119T101000Z\\ntarget: place:boomdrive-update:family-20261119T101000Z--1:~/shop\\nsent_at: 2026-11-19T10:10:31Z\\noutcome: landing main abc1234\\n\"\n        }\n      ]\n    }\n  ]\n}\n",
        ),
        (
            "SendRead",
            "{\n  \"$schema\": \"https://json-schema.org/draft/2020-12/schema\",\n  \"title\": \"A send of Boom's read\",\n  \"description\": \"A send of the notes a person wrote in Boom was read after millpond's position for the drive, its notes whose version no elaboration made taken as captures in the same write and each other note left to flume; its entry is millpond's new position.\",\n  \"x-permission\": \"millpond.take\",\n  \"type\": \"object\",\n  \"additionalProperties\": false,\n  \"required\": [\"entry\", \"person\", \"host\", \"at\", \"keys\", \"left\"],\n  \"properties\": {\n    \"entry\": {\n      \"description\": \"The send's entry in Boom's log, from 1.\",\n      \"type\": \"integer\",\n      \"minimum\": 1,\n      \"maximum\": 9007199254740991\n    },\n    \"person\": {\n      \"description\": \"The person who sent the notes, as Boom names them.\",\n      \"type\": \"string\",\n      \"minLength\": 1\n    },\n    \"host\": {\n      \"$ref\": \"shared.schema.json#/$defs/host\"\n    },\n    \"at\": {\n      \"$ref\": \"shared.schema.json#/$defs/at\"\n    },\n    \"keys\": {\n      \"description\": \"The key of each capture taken for a note of the send, in the send's order.\",\n      \"type\": \"array\",\n      \"items\": {\n        \"$ref\": \"shared.schema.json#/$defs/key\"\n      }\n    },\n    \"left\": {\n      \"description\": \"The name of each note of the send whose version an elaboration made, left to flume, in the send's order.\",\n      \"type\": \"array\",\n      \"items\": {\n        \"description\": \"A note, by its name in Boom.\",\n        \"type\": \"string\",\n        \"minLength\": 1\n      }\n    }\n  },\n  \"examples\": [\n    {\n      \"entry\": 42,\n      \"person\": \"ada\",\n      \"host\": \"build-1\",\n      \"at\": \"2026-12-09T12:00:00Z\",\n      \"keys\": [\"note/capture-design/3f0c2a9b71de\"],\n      \"left\": [\"9a7e5c3b1d20\"]\n    }\n  ]\n}\n",
        ),
        (
            "SettingsSet",
            "{\n  \"$schema\": \"https://json-schema.org/draft/2020-12/schema\",\n  \"title\": \"The settings set\",\n  \"description\": \"A drive's owner recorded the inbox's settings whole; the newest stands. It is a signed act of the form `millpond-act/1`: the owner signs every field of it but `signature`. The signature covers the drive, the text, the settings that this act replaces, how far the owner had read the store and their act before this one, so an old signature saves nothing again. The store refuses an act whose `replaces` is not its newest settings, whose head is not its own at that number, or whose `signers_last_act` is not the signer's newest. A drive with no account takes the settings with no signature.\",\n  \"x-permission\": \"millpond.settings\",\n  \"type\": \"object\",\n  \"additionalProperties\": false,\n  \"required\": [\n    \"format\",\n    \"act\",\n    \"drive\",\n    \"text\",\n    \"replaces\",\n    \"read_up_to\",\n    \"signers_last_act\",\n    \"signature\",\n    \"host\",\n    \"at\"\n  ],\n  \"properties\": {\n    \"format\": {\n      \"description\": \"The form of the signed act, with its version.\",\n      \"const\": \"millpond-act/1\"\n    },\n    \"act\": {\n      \"description\": \"Which act it is: the event's name without its version, so that the bytes of one act are never those of another.\",\n      \"const\": \"SettingsSet\"\n    },\n    \"drive\": {\n      \"description\": \"The drive whose inbox the settings are for, by its id, or `local` where the store is a host's own. So an act of one drive is none in another.\",\n      \"type\": \"string\",\n      \"minLength\": 1,\n      \"maxLength\": 200,\n      \"pattern\": \"^[A-Za-z0-9_-]+$\"\n    },\n    \"text\": {\n      \"description\": \"The settings' text whole, as recorded.\",\n      \"type\": \"string\"\n    },\n    \"replaces\": {\n      \"description\": \"The settings that this act replaces, by the id of their `v1.SettingsSet`: the SHA-256 of the RFC 8785 canonical JSON of its arguments without `signature`, in 64 lowercase hexadecimal digits, or null for the store's first. An unsigned act has an id too.\",\n      \"type\": [\n        \"string\",\n        \"null\"\n      ],\n      \"pattern\": \"^[0-9a-f]{64}$\"\n    },\n    \"read_up_to\": {\n      \"$ref\": \"shared.schema.json#/$defs/read_up_to\"\n    },\n    \"signers_last_act\": {\n      \"description\": \"The id of the signer's act before this one in this store, by any key of the same member, made as `replaces` makes one, or null for their first and where nobody signs.\",\n      \"type\": [\n        \"string\",\n        \"null\"\n      ],\n      \"pattern\": \"^[0-9a-f]{64}$\"\n    },\n    \"signature\": {\n      \"description\": \"The owner's signature: an armored SSH signature in the namespace `millpond`, by the owner's passkey itself in OpenSSH's `webauthn-sk` form or by a security key, each a key that the ledger holds for them, over the RFC 8785 canonical JSON of the event's arguments without `signature`. It is null only where the drive has no account.\",\n      \"type\": [\n        \"string\",\n        \"null\"\n      ],\n      \"maxLength\": 4000,\n      \"pattern\": \"^-----BEGIN SSH SIGNATURE-----\\n[A-Za-z0-9+/=\\n]+\\n-----END SSH SIGNATURE-----\\n?$\"\n    },\n    \"host\": {\n      \"$ref\": \"shared.schema.json#/$defs/host\"\n    },\n    \"at\": {\n      \"$ref\": \"shared.schema.json#/$defs/at\"\n    }\n  },\n  \"examples\": [\n    {\n      \"format\": \"millpond-act/1\",\n      \"act\": \"SettingsSet\",\n      \"drive\": \"7c9e6679-7425-40de-944b-e07fc1f90ae7\",\n      \"text\": \"limit = 4096\\n\",\n      \"replaces\": null,\n      \"read_up_to\": {\n        \"number\": 0,\n        \"head\": \"e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855\"\n      },\n      \"signers_last_act\": null,\n      \"signature\": \"-----BEGIN SSH SIGNATURE-----\\nU1NIU0lHAAAAAQAAAEoAAAAac2stc3NoLWVkMjU1MTlAb3BlbnNzaC5jb20AAAAgvjUbuQ\\nMqBYINrHT/Boci9BVFFtCQ8r/ej17+BUnUFzMAAAAEc3NoOgAAAAhtaWxscG9uZAAAAAAA\\nAAAGc2hhNTEyAAAAZwAAABpzay1zc2gtZWQyNTUxOUBvcGVuc3NoLmNvbQAAAEAGL5ubp/\\n1QDpA13XmS/X/0URwbLlqS8kfuVrxOPQCve5URa6FSRsA8PUfIXcVpQ8Vvx9PbuPAlpyrh\\n50W5W9QBAQAAAAE=\\n-----END SSH SIGNATURE-----\\n\",\n      \"host\": \"build-1\",\n      \"at\": \"2026-11-19T09:00:00Z\"\n    },\n    {\n      \"format\": \"millpond-act/1\",\n      \"act\": \"SettingsSet\",\n      \"drive\": \"7c9e6679-7425-40de-944b-e07fc1f90ae7\",\n      \"text\": \"limit = 8192\\n\",\n      \"replaces\": \"925c1de2d70210cb2921a5ec69bd66cd98352e6b712f109cc3d38819400929bf\",\n      \"read_up_to\": {\n        \"number\": 7,\n        \"head\": \"80c2741567e2aa05f418a078c908858dd7c9b64e6245339d3b6c636d4770c705\"\n      },\n      \"signers_last_act\": \"925c1de2d70210cb2921a5ec69bd66cd98352e6b712f109cc3d38819400929bf\",\n      \"signature\": \"-----BEGIN SSH SIGNATURE-----\\nU1NIU0lHAAAAAQAAAEoAAAAac2stc3NoLWVkMjU1MTlAb3BlbnNzaC5jb20AAAAgvjUbuQ\\nMqBYINrHT/Boci9BVFFtCQ8r/ej17+BUnUFzMAAAAEc3NoOgAAAAhtaWxscG9uZAAAAAAA\\nAAAGc2hhNTEyAAAAZwAAABpzay1zc2gtZWQyNTUxOUBvcGVuc3NoLmNvbQAAAEDXDXGtZF\\nhqbpO/bYQXFmPLeO9cv3i6Syh8gyguY6veVMzWOKoPIJW+Ci9l1vcmhg0kCAP4ch1rf5uF\\nqeHEkwcAAQAAAAE=\\n-----END SSH SIGNATURE-----\\n\",\n      \"host\": \"build-2\",\n      \"at\": \"2026-11-20T09:00:00Z\"\n    },\n    {\n      \"format\": \"millpond-act/1\",\n      \"act\": \"SettingsSet\",\n      \"drive\": \"local\",\n      \"text\": \"limit = 4096\\n\",\n      \"replaces\": null,\n      \"read_up_to\": {\n        \"number\": 0,\n        \"head\": \"e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855\"\n      },\n      \"signers_last_act\": null,\n      \"signature\": null,\n      \"host\": \"build-1\",\n      \"at\": \"2026-11-19T09:00:00Z\"\n    }\n  ]\n}\n",
        ),
        (
            "TriggerReceived",
            "{\n  \"$schema\": \"https://json-schema.org/draft/2020-12/schema\",\n  \"title\": \"A trigger from another store's event\",\n  \"description\": \"A trigger is an event of another store of the drive that makes a source run at once, such as a channel's move in timber's store or a send of notes in Boom's. The cloud makes this event, and no host and no member writes it. It is no capture and needs no answer. One event of a store is a trigger once, by `store` and `number`: a second event of the same two adds nothing. A trigger proves nothing of what it names: a reader asks the named store.\",\n  \"$comment\": \"Skippable: a reader that passes over a trigger starts an update later, by its own schedule, and gets nothing wrong.\",\n  \"x-permission\": \"boomdrive.triggers.write\",\n  \"x-skippable\": true,\n  \"type\": \"object\",\n  \"additionalProperties\": false,\n  \"required\": [\"store\", \"number\", \"event\"],\n  \"properties\": {\n    \"store\": {\n      \"description\": \"The id of the store that the trigger came from, `<tool>_<drive>`. A store that starts over has another id, and can number its events from 1 again.\",\n      \"type\": \"string\",\n      \"pattern\": \"^[a-z][a-z0-9]{0,31}_[A-Za-z0-9_-]+$\"\n    },\n    \"number\": {\n      \"description\": \"The event's number in that store.\",\n      \"type\": \"integer\",\n      \"minimum\": 1,\n      \"maximum\": 9007199254740991\n    },\n    \"event\": {\n      \"description\": \"The event's full name, as that store's schema gives it.\",\n      \"type\": \"string\",\n      \"pattern\": \"^v[1-9][0-9]*\\\\.[A-Z][A-Za-z0-9]*$\"\n    },\n    \"repository\": {\n      \"description\": \"The repository that the event names, as the event gives it. Left out where the event names none.\",\n      \"type\": \"string\",\n      \"minLength\": 1\n    },\n    \"component\": {\n      \"description\": \"The component that the event names, as the event gives it. Left out where the event names none.\",\n      \"type\": \"string\",\n      \"minLength\": 1\n    },\n    \"channel\": {\n      \"description\": \"The channel that the event names, as the event gives it. Left out where the event names none.\",\n      \"type\": \"string\",\n      \"minLength\": 1\n    }\n  },\n  \"examples\": [\n    {\n      \"store\": \"timber_7c9e6679-7425-40de-944b-e07fc1f90ae7\",\n      \"number\": 4182,\n      \"event\": \"v1.Promoted\",\n      \"repository\": \"acme/site\",\n      \"component\": \"site\",\n      \"channel\": \"beta\"\n    },\n    {\n      \"store\": \"boom_7c9e6679-7425-40de-944b-e07fc1f90ae7\",\n      \"number\": 311,\n      \"event\": \"v1.Sent\"\n    }\n  ]\n}\n",
        ),
        (
            "WindowClosed",
            "{\n  \"$schema\": \"https://json-schema.org/draft/2020-12/schema\",\n  \"title\": \"A rule's window closed\",\n  \"description\": \"A rule's window was closed, with its brief of its signals' excerpts.\",\n  \"x-permission\": \"millpond.close\",\n  \"type\": \"object\",\n  \"additionalProperties\": false,\n  \"required\": [\"window\", \"rule\", \"host\", \"at\", \"records\"],\n  \"properties\": {\n    \"window\": {\n      \"description\": \"The window closed.\",\n      \"$ref\": \"shared.schema.json#/$defs/window\"\n    },\n    \"rule\": {\n      \"description\": \"The rule the window is of.\",\n      \"$ref\": \"shared.schema.json#/$defs/rule\"\n    },\n    \"host\": {\n      \"$ref\": \"shared.schema.json#/$defs/host\"\n    },\n    \"at\": {\n      \"description\": \"When the window was closed, its record's `closed_at`.\",\n      \"$ref\": \"shared.schema.json#/$defs/at\"\n    },\n    \"records\": {\n      \"$ref\": \"shared.schema.json#/$defs/records\"\n    }\n  },\n  \"examples\": [\n    {\n      \"window\": \"family-20261119T101000Z\",\n      \"rule\": \"family\",\n      \"host\": \"build-1\",\n      \"at\": \"2026-11-19T10:10:30Z\",\n      \"records\": [\n        {\n          \"place\": \"inbox/items/family-20261119T101000Z/item.rec\",\n          \"text\": \"format: weir-item/1\\nitem: family-20261119T101000Z\\nmade_by: join\\nnamed_by: rule:family\\nnamed_at: 2026-11-19T10:03:00Z\\nrule: family\\npriority: normal\\nclosed_at: 2026-11-19T10:10:30Z\\n\"\n        },\n        {\n          \"place\": \"inbox/items/family-20261119T101000Z/brief.md\",\n          \"text\": \"<!-- format: weir-brief/1 -->\\n## sluice v0.97.0\\n\\n- what changed\\n\"\n        }\n      ]\n    }\n  ]\n}\n",
        ),
        (
            "WindowHanded",
            "{\n  \"$schema\": \"https://json-schema.org/draft/2020-12/schema\",\n  \"title\": \"A rule's window handed\",\n  \"description\": \"A rule's window was closed and handed to the planner, with the rule's kind or a person's turn, the rule's priority, and each place of the window's work. millpond writes it in place of `v1.WindowClosed` for a rule's window that closes in an inbox whose windows go to a planner, and the planner's take of it is the window's send.\",\n  \"x-permission\": \"millpond.close\",\n  \"type\": \"object\",\n  \"additionalProperties\": false,\n  \"required\": [\"window\", \"rule\", \"kind\", \"priority\", \"places\", \"host\", \"at\", \"records\"],\n  \"properties\": {\n    \"window\": {\n      \"description\": \"The window handed, by its name: 1 to 160 of ASCII letters, digits, `.`, `_` and `-`, so that `<window>--<n>` is a place's name and a branch's.\",\n      \"type\": \"string\",\n      \"pattern\": \"^[A-Za-z0-9._-]{1,160}$\"\n    },\n    \"rule\": {\n      \"description\": \"The rule the window is of.\",\n      \"$ref\": \"shared.schema.json#/$defs/rule\"\n    },\n    \"kind\": {\n      \"description\": \"The kind the rule launches, or null where the rule leaves the window to a person.\",\n      \"$ref\": \"shared.schema.json#/$defs/kind\"\n    },\n    \"priority\": {\n      \"description\": \"The rule's priority: its level, and the whole number the settings give that level.\",\n      \"type\": \"object\",\n      \"additionalProperties\": false,\n      \"required\": [\"level\", \"number\"],\n      \"properties\": {\n        \"level\": {\n          \"$ref\": \"shared.schema.json#/$defs/level\"\n        },\n        \"number\": {\n          \"description\": \"The whole number the settings give the level.\",\n          \"type\": \"integer\",\n          \"minimum\": -9007199254740991,\n          \"maximum\": 9007199254740991\n        }\n      }\n    },\n    \"places\": {\n      \"description\": \"Each place of the window's work, in order, the first place number 1: one for a rule that names one repository, and one for each repository that pins the window's releases.\",\n      \"type\": \"array\",\n      \"minItems\": 1,\n      \"maxItems\": 16,\n      \"items\": {\n        \"description\": \"One place of the window's work.\",\n        \"type\": \"object\",\n        \"additionalProperties\": false,\n        \"required\": [\"repository\", \"brief\", \"parameters\"],\n        \"properties\": {\n          \"repository\": {\n            \"description\": \"The repository the place works in.\",\n            \"$ref\": \"shared.schema.json#/$defs/repository\"\n          },\n          \"brief\": {\n            \"$ref\": \"shared.schema.json#/$defs/brief\"\n          },\n          \"parameters\": {\n            \"$ref\": \"shared.schema.json#/$defs/parameters\"\n          }\n        }\n      }\n    },\n    \"host\": {\n      \"$ref\": \"shared.schema.json#/$defs/host\"\n    },\n    \"at\": {\n      \"description\": \"When the window was closed, its record's `closed_at`.\",\n      \"$ref\": \"shared.schema.json#/$defs/at\"\n    },\n    \"records\": {\n      \"$ref\": \"shared.schema.json#/$defs/records\"\n    }\n  },\n  \"examples\": [\n    {\n      \"window\": \"point-releases--20261112-1430\",\n      \"rule\": \"point-releases\",\n      \"kind\": \"headwater/bump@1\",\n      \"priority\": { \"level\": \"low\", \"number\": 10 },\n      \"places\": [\n        {\n          \"repository\": \"acme/atlas\",\n          \"brief\": \"## zod v3.23.9\\n\\n- Fix a type error in z.object\\n\",\n          \"parameters\": \"{\\\"rule\\\":\\\"point-releases\\\",\\\"updates\\\":[{\\\"dependency\\\":\\\"pkg:npm/zod\\\",\\\"from\\\":\\\"3.23.8\\\",\\\"to\\\":\\\"3.23.9\\\",\\\"level\\\":\\\"patch\\\",\\\"move\\\":\\\"npm install zod@3.23.9\\\"}]}\"\n        }\n      ],\n      \"host\": \"build-1\",\n      \"at\": \"2026-11-12T14:30:00Z\",\n      \"records\": [\n        {\n          \"place\": \"inbox/items/point-releases--20261112-1430/item.rec\",\n          \"text\": \"format: weir-item/1\\nitem: point-releases--20261112-1430\\nmade_by: join\\nnamed_by: rule:point-releases\\nnamed_at: 2026-11-12T14:21:00Z\\nrule: point-releases\\npriority: low\\nclosed_at: 2026-11-12T14:30:00Z\\n\"\n        },\n        {\n          \"place\": \"inbox/items/point-releases--20261112-1430/brief.md\",\n          \"text\": \"<!-- format: weir-brief/1 -->\\n## zod v3.23.9\\n\\n- Fix a type error in z.object\\n\"\n        }\n      ]\n    },\n    {\n      \"window\": \"majors--20261109-0900\",\n      \"rule\": \"majors\",\n      \"kind\": null,\n      \"priority\": { \"level\": \"normal\", \"number\": 20 },\n      \"places\": [\n        {\n          \"repository\": \"acme/atlas\",\n          \"brief\": \"## vite v6.0.0\\n\\n- Drop Node 18\\n\",\n          \"parameters\": \"{\\\"rule\\\":\\\"majors\\\",\\\"updates\\\":[{\\\"dependency\\\":\\\"pkg:npm/vite\\\",\\\"from\\\":\\\"5.4.11\\\",\\\"to\\\":\\\"6.0.0\\\",\\\"level\\\":\\\"major\\\",\\\"move\\\":\\\"npm install vite@6.0.0\\\"}]}\"\n        }\n      ],\n      \"host\": \"build-2\",\n      \"at\": \"2026-11-09T09:00:00Z\",\n      \"records\": [\n        {\n          \"place\": \"inbox/items/majors--20261109-0900/item.rec\",\n          \"text\": \"format: weir-item/1\\nitem: majors--20261109-0900\\nmade_by: join\\nnamed_by: rule:majors\\nnamed_at: 2026-11-09T08:47:00Z\\nrule: majors\\npriority: normal\\nclosed_at: 2026-11-09T09:00:00Z\\n\"\n        },\n        {\n          \"place\": \"inbox/items/majors--20261109-0900/brief.md\",\n          \"text\": \"<!-- format: weir-brief/1 -->\\n## vite v6.0.0\\n\\n- Drop Node 18\\n\"\n        }\n      ]\n    }\n  ]\n}\n",
        ),
        (
            "WindowSent",
            "{\n  \"$schema\": \"https://json-schema.org/draft/2020-12/schema\",\n  \"title\": \"A rule's window sent\",\n  \"description\": \"A rule's window was sent to its target at the ask of who asked for the send, once flume launched the place that holds its brief.\",\n  \"x-permission\": \"millpond.send\",\n  \"type\": \"object\",\n  \"additionalProperties\": false,\n  \"required\": [\"window\", \"send\", \"by\", \"target\", \"host\", \"at\", \"records\"],\n  \"properties\": {\n    \"window\": {\n      \"description\": \"The window sent.\",\n      \"$ref\": \"shared.schema.json#/$defs/window\"\n    },\n    \"send\": {\n      \"description\": \"The send's number on the window.\",\n      \"$ref\": \"shared.schema.json#/$defs/send\"\n    },\n    \"by\": {\n      \"description\": \"Who asked for the send: `rule:<rule>` for a rule's own send. The schema fixes no other asker's form.\",\n      \"type\": \"string\",\n      \"minLength\": 1\n    },\n    \"target\": {\n      \"description\": \"The send's target, `place:<kind>:<name>:<repository>`, whose place is `<window>--<n>`.\",\n      \"type\": \"string\",\n      \"minLength\": 1\n    },\n    \"host\": {\n      \"$ref\": \"shared.schema.json#/$defs/host\"\n    },\n    \"at\": {\n      \"$ref\": \"shared.schema.json#/$defs/at\"\n    },\n    \"records\": {\n      \"$ref\": \"shared.schema.json#/$defs/records\"\n    }\n  },\n  \"examples\": [\n    {\n      \"window\": \"family-20261119T101000Z\",\n      \"send\": 1,\n      \"by\": \"rule:family\",\n      \"target\": \"place:boomdrive-update:family-20261119T101000Z--1:~/shop\",\n      \"host\": \"build-1\",\n      \"at\": \"2026-11-19T10:10:31Z\",\n      \"records\": [\n        {\n          \"place\": \"inbox/items/family-20261119T101000Z/sends.rec\",\n          \"text\": \"format: weir-send/1\\nitem: family-20261119T101000Z\\ntarget: place:boomdrive-update:family-20261119T101000Z--1:~/shop\\nbrief: ## sluice v0.97.0\\n+\\n+ - what changed\\n+\\nsent_at: 2026-11-19T10:10:31Z\\noutcome: open\\n\"\n        }\n      ]\n    }\n  ]\n}\n",
        ),
    ],
};
