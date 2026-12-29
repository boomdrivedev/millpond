// Written by `weir schema gen` from version 7 of the store's schema. Do not edit it by hand.
#![allow(clippy::all, clippy::pedantic, clippy::nursery, missing_docs)]
///How a person answers a part, in lowercase words joined by `_`: `words`, in words, `one`, by one option, `several`, by several, or `number`, by a number. Their own words are always possible. The list can grow: a reader that does not know the word shows the part's text and takes words, and shows each option that the part has as a line with its detail, to read and not to pick. It hides no part of the question for that, also none that waits on an option of this part, and the answer in own words counts. The writer refuses a word that its list lacks, and names it.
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
///A curation run wrote a batch of moves. The batch stands once written, and no member is asked. It starts no work: each new intent, each elaboration and each chore waits for a member's yes. A reader whose copy lacks this event stops at it and reads nothing after it.
#[derive(
    ::livestore_schema::Event,
    ::serde::Deserialize,
    ::serde::Serialize,
    Clone,
    Debug
)]
#[event(name = "v7.BatchPassed")]
pub struct BatchPassed {
    pub at: At,
    ///Each signal that the batch adds to an intent in progress, in the batch's order.
    pub attaches: ::std::vec::Vec<Move>,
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
///A signal of the batch, with the rule that it matched.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
pub struct Matched {
    ///The rule's name in the inbox's settings, null where none matched.
    #[serde(deserialize_with = "::std::option::Option::deserialize")]
    pub rule: ::std::option::Option<::std::string::String>,
    pub signal: Signal,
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
impl ::livestore_schema::SchemaType for Batch {
    fn schema() -> ::livestore_schema::ValueSchema {
        <::std::string::String as ::livestore_schema::SchemaType>::schema()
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
impl ::livestore_schema::SchemaType for PartId {
    fn schema() -> ::livestore_schema::ValueSchema {
        <::std::string::String as ::livestore_schema::SchemaType>::schema()
    }
}
impl ::livestore_schema::SchemaType for QuestionWords {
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
/// The text of each file of the version, as the schema's folder
/// holds it.
pub const SCHEMA: ::weir_instance::Version<'static> = ::weir_instance::Version {
    number: 7,
    shared: ::std::option::Option::Some(
        "{\n  \"$schema\": \"https://json-schema.org/draft/2020-12/schema\",\n  \"$comment\": \"What version 7's one event, a batch of curation's that stands once written, is made of: the batch's name, the host that made the act, when it was made, an intent in Boom by its name, a join or an attach of the batch, curation's words for a new intent, its choice of an elaboration and of that elaboration's kind, an inbox's records by their place, a signal, a chore, a signal that leads to no work, the rule that a signal matched, and a question to a person, word for word as `formats/questions` holds it.\",\n  \"$defs\": {\n    \"batch\": {\n      \"description\": \"A batch of moves, by its name as weir names it: one character or more, with no `/`.\",\n      \"type\": \"string\",\n      \"pattern\": \"^[^/]+$\"\n    },\n    \"host\": {\n      \"description\": \"The host that made the act, by its name as the host's configuration gives it, else its short hostname.\",\n      \"type\": \"string\",\n      \"minLength\": 1\n    },\n    \"at\": {\n      \"description\": \"When the act was made.\",\n      \"type\": \"string\",\n      \"format\": \"date-time\"\n    },\n    \"intent\": {\n      \"description\": \"An intent in Boom, by its name alone, kebab case, as Boom's store names an intent: an intent keeps one name for life, and a signal joins the intent, whatever version of it stands.\",\n      \"type\": \"string\",\n      \"pattern\": \"^[a-z0-9]+(-[a-z0-9]+)*$\"\n    },\n    \"move\": {\n      \"description\": \"A join or an attach of a batch: the signal it moves and the intent in Boom it names.\",\n      \"type\": \"object\",\n      \"additionalProperties\": false,\n      \"required\": [\n        \"signal\",\n        \"intent\"\n      ],\n      \"properties\": {\n        \"signal\": {\n          \"description\": \"The signal, `<key>#<n>`, as a take's join gives it.\",\n          \"type\": \"string\",\n          \"minLength\": 1\n        },\n        \"intent\": {\n          \"description\": \"The intent that a join joins the signal into, or that an attach adds the signal to.\",\n          \"$ref\": \"#/$defs/intent\"\n        }\n      }\n    },\n    \"new_intent\": {\n      \"description\": \"Curation's words for a new intent, which a join of the batch names: a proposal, since Boom alone keeps the intent.\",\n      \"type\": \"object\",\n      \"additionalProperties\": false,\n      \"required\": [\n        \"name\",\n        \"subject\",\n        \"brief\"\n      ],\n      \"properties\": {\n        \"name\": {\n          \"description\": \"The new intent's name, one that a join of the batch names.\",\n          \"$ref\": \"#/$defs/intent\"\n        },\n        \"subject\": {\n          \"description\": \"The intent in one line, as Boom's `subject` holds it.\",\n          \"type\": \"string\",\n          \"minLength\": 1\n        },\n        \"brief\": {\n          \"description\": \"The intent's brief, in Markdown.\",\n          \"type\": \"string\",\n          \"minLength\": 1\n        }\n      }\n    },\n    \"elaboration_kind\": {\n      \"description\": \"An elaboration's kind, by the name the drive gives it and with no version: the launch picks the kind's version.\",\n      \"type\": \"string\",\n      \"minLength\": 1,\n      \"maxLength\": 200,\n      \"pattern\": \"^[^@]+$\"\n    },\n    \"records\": {\n      \"description\": \"The records weir formed for the act, in weir's text, each by its place under `inbox/`: the records added after the place's text where weir appends there, and the place's whole text elsewhere.\",\n      \"type\": \"array\",\n      \"items\": {\n        \"description\": \"One place's records.\",\n        \"type\": \"object\",\n        \"additionalProperties\": false,\n        \"required\": [\n          \"place\",\n          \"text\"\n        ],\n        \"properties\": {\n          \"place\": {\n            \"description\": \"The place's path, under `inbox/`, as weir's layout gives it.\",\n            \"type\": \"string\",\n            \"pattern\": \"^inbox/.+\"\n          },\n          \"text\": {\n            \"description\": \"The place's records, in weir's text.\",\n            \"type\": \"string\"\n          }\n        }\n      }\n    },\n    \"signal\": {\n      \"description\": \"The signal, `<key>#<n>`, as a take's join gives it.\",\n      \"type\": \"string\",\n      \"minLength\": 1\n    },\n    \"elaboration\": {\n      \"description\": \"Curation's choice of an elaboration of one or more intents of the batch.\",\n      \"type\": \"object\",\n      \"additionalProperties\": false,\n      \"required\": [\n        \"subject\",\n        \"kind\",\n        \"intents\",\n        \"why\",\n        \"questions\"\n      ],\n      \"properties\": {\n        \"subject\": {\n          \"description\": \"The elaboration in one line, what it is about: the name that each surface shows of it.\",\n          \"type\": \"string\",\n          \"minLength\": 1,\n          \"maxLength\": 80,\n          \"pattern\": \"^[^\\\\r\\\\n]+$\",\n          \"examples\": [\n            \"?\",\n            \"How the shop's one page names the shop, says when it opens and gives its address\"\n          ]\n        },\n        \"kind\": {\n          \"description\": \"The kind that the elaboration runs as.\",\n          \"$ref\": \"#/$defs/elaboration_kind\"\n        },\n        \"intents\": {\n          \"description\": \"The intents that the elaboration covers, one or more, each by its name, one that a join or an attach of the batch names.\",\n          \"type\": \"array\",\n          \"minItems\": 1,\n          \"items\": {\n            \"$ref\": \"#/$defs/intent\"\n          }\n        },\n        \"claims\": {\n          \"description\": \"The accepted claims that the elaboration is about, each `<name>@<version>`, its version 12 lowercase hex digits. Left out where curation names none.\",\n          \"type\": \"array\",\n          \"items\": {\n            \"type\": \"string\",\n            \"pattern\": \"^[a-z0-9]+(-[a-z0-9]+)*@[0-9a-f]{12}$\"\n          }\n        },\n        \"why\": {\n          \"description\": \"Why this kind, in one sentence, as the intent's card shows it.\",\n          \"type\": \"string\",\n          \"minLength\": 1,\n          \"maxLength\": 300\n        },\n        \"questions\": {\n          \"description\": \"The questions that only a member can answer, none where nothing is missing.\",\n          \"type\": \"array\",\n          \"maxItems\": 3,\n          \"items\": {\n            \"$ref\": \"#/$defs/curation_question\"\n          }\n        }\n      }\n    },\n    \"chore\": {\n      \"description\": \"A signal that is small work for one repository, with no intent and no claim.\",\n      \"type\": \"object\",\n      \"additionalProperties\": false,\n      \"required\": [\n        \"signal\",\n        \"repository\",\n        \"subject\",\n        \"why\",\n        \"questions\"\n      ],\n      \"properties\": {\n        \"signal\": {\n          \"$ref\": \"#/$defs/signal\"\n        },\n        \"repository\": {\n          \"description\": \"The registered repository, by its `owner/name`, as the forge names it.\",\n          \"type\": \"string\",\n          \"maxLength\": 200,\n          \"pattern\": \"^[A-Za-z0-9][A-Za-z0-9_.-]*/[A-Za-z0-9_.-]+$\"\n        },\n        \"subject\": {\n          \"description\": \"The work in one line, as its card shows it.\",\n          \"type\": \"string\",\n          \"minLength\": 1,\n          \"maxLength\": 200\n        },\n        \"why\": {\n          \"description\": \"Why the signal is a chore, in one sentence, as the chore's card shows it.\",\n          \"type\": \"string\",\n          \"minLength\": 1,\n          \"maxLength\": 300\n        },\n        \"questions\": {\n          \"description\": \"The questions that only a member can answer, none where nothing is missing.\",\n          \"type\": \"array\",\n          \"maxItems\": 3,\n          \"items\": {\n            \"$ref\": \"#/$defs/curation_question\"\n          }\n        }\n      }\n    },\n    \"other\": {\n      \"description\": \"A signal that leads to no intent and no work.\",\n      \"type\": \"object\",\n      \"additionalProperties\": false,\n      \"required\": [\n        \"signal\",\n        \"move\",\n        \"claim\",\n        \"why\"\n      ],\n      \"properties\": {\n        \"signal\": {\n          \"$ref\": \"#/$defs/signal\"\n        },\n        \"move\": {\n          \"description\": \"What becomes of the signal: nothing, a claim that answers it already, or a claim that it argues with.\",\n          \"enum\": [\n            \"drop\",\n            \"answered\",\n            \"challenge\"\n          ]\n        },\n        \"claim\": {\n          \"description\": \"The claim, `<name>@<version>`, its version 12 lowercase hex digits, for `answered` and `challenge`, and null for `drop`.\",\n          \"type\": [\n            \"string\",\n            \"null\"\n          ],\n          \"pattern\": \"^[a-z0-9]+(-[a-z0-9]+)*@[0-9a-f]{12}$\"\n        },\n        \"why\": {\n          \"description\": \"Why, in one sentence.\",\n          \"type\": \"string\",\n          \"minLength\": 1,\n          \"maxLength\": 300\n        }\n      }\n    },\n    \"matched\": {\n      \"description\": \"A signal of the batch, with the rule that it matched.\",\n      \"type\": \"object\",\n      \"additionalProperties\": false,\n      \"required\": [\n        \"signal\",\n        \"rule\"\n      ],\n      \"properties\": {\n        \"signal\": {\n          \"$ref\": \"#/$defs/signal\"\n        },\n        \"rule\": {\n          \"description\": \"The rule's name in the inbox's settings, null where none matched.\",\n          \"type\": [\n            \"string\",\n            \"null\"\n          ],\n          \"minLength\": 1\n        }\n      }\n    },\n    \"curation_question\": {\n      \"description\": \"One part of a question of curation's: a `question` with no `advice` and no `writes`, since nothing is worked out yet. Curation's list has three parts at most and no `view`.\",\n      \"type\": \"object\",\n      \"additionalProperties\": false,\n      \"required\": [\n        \"text\"\n      ],\n      \"properties\": {\n        \"id\": {\n          \"description\": \"The part's name in its set, which its answer and another part's `only_if` name. Either each part of a set has one or none has.\",\n          \"$ref\": \"#/$defs/part_id\"\n        },\n        \"text\": {\n          \"description\": \"What is asked, in plain words. A page draws it as text, so a tag shows as it was written.\",\n          \"type\": \"string\",\n          \"minLength\": 1\n        },\n        \"answer\": {\n          \"description\": \"How a person answers the part. A part without it is answered in words.\",\n          \"$ref\": \"#/$defs/answer_kind\"\n        },\n        \"optional\": {\n          \"description\": \"True where the part can stay empty.\",\n          \"type\": \"boolean\"\n        },\n        \"options\": {\n          \"description\": \"For `one` and `several`, what the person can pick. None is picked beforehand, and the person can always use their own words.\",\n          \"type\": \"array\",\n          \"minItems\": 1,\n          \"items\": {\n            \"$ref\": \"#/$defs/curation_option\"\n          }\n        },\n        \"least\": {\n          \"description\": \"For `several`, the fewest options to pick. For `number`, the lowest number.\",\n          \"type\": \"number\"\n        },\n        \"most\": {\n          \"description\": \"For `several`, the most options to pick. For `number`, the highest number.\",\n          \"type\": \"number\"\n        },\n        \"takes\": {\n          \"description\": \"For `words`, what they are, in lowercase words joined by `_`: `email`, an email address, `link` or `date`. Any words where it is left out. The list can grow: a reader that does not know the word takes any words and checks nothing. The writer refuses a word that its list lacks, and names it.\",\n          \"type\": \"string\",\n          \"maxLength\": 64,\n          \"pattern\": \"^[a-z0-9]+(_[a-z0-9]+)*$\"\n        },\n        \"long\": {\n          \"description\": \"For `words`, true where the answer takes more than one line.\",\n          \"type\": \"boolean\"\n        },\n        \"draft\": {\n          \"description\": \"For `words`, a text that the person changes. It is no answer until they send it.\",\n          \"$ref\": \"#/$defs/question_words\"\n        },\n        \"suggestions\": {\n          \"description\": \"For `words`, texts that the person can take, each with where it was found.\",\n          \"type\": \"array\",\n          \"minItems\": 1,\n          \"items\": {\n            \"$ref\": \"#/$defs/suggestion\"\n          }\n        },\n        \"unit\": {\n          \"description\": \"For `number`, what is counted, such as `pounds` or `days`.\",\n          \"$ref\": \"#/$defs/question_words\"\n        },\n        \"start\": {\n          \"description\": \"For `number`, where the control stands at first. A number that the person did not set is no answer.\",\n          \"type\": \"number\"\n        },\n        \"only_if\": {\n          \"description\": \"The part is asked only once this option of another part is picked.\",\n          \"$ref\": \"#/$defs/only_if\"\n        }\n      },\n      \"examples\": [\n        {\n          \"text\": \"What is the street now?\"\n        },\n        {\n          \"id\": \"cost\",\n          \"text\": \"Should the page show what a project costs?\",\n          \"answer\": \"one\",\n          \"options\": [\n            {\n              \"id\": \"show\",\n              \"label\": \"Show the price\",\n              \"detail\": \"From the call on Monday\"\n            },\n            {\n              \"id\": \"leave\",\n              \"label\": \"Leave the price out\",\n              \"detail\": \"From the mail on Tuesday\"\n            }\n          ]\n        }\n      ]\n    },\n    \"answer_kind\": {\n      \"description\": \"How a person answers a part, in lowercase words joined by `_`: `words`, in words, `one`, by one option, `several`, by several, or `number`, by a number. Their own words are always possible. The list can grow: a reader that does not know the word shows the part's text and takes words, and shows each option that the part has as a line with its detail, to read and not to pick. It hides no part of the question for that, also none that waits on an option of this part, and the answer in own words counts. The writer refuses a word that its list lacks, and names it.\",\n      \"type\": \"string\",\n      \"maxLength\": 64,\n      \"pattern\": \"^[a-z0-9]+(_[a-z0-9]+)*$\"\n    },\n    \"curation_option\": {\n      \"description\": \"One thing that the person can pick in a question of curation's: a `question_option` with no `writes`.\",\n      \"type\": \"object\",\n      \"additionalProperties\": false,\n      \"required\": [\n        \"id\",\n        \"label\",\n        \"detail\"\n      ],\n      \"properties\": {\n        \"id\": {\n          \"description\": \"The option's name in its part, which the answer holds.\",\n          \"$ref\": \"#/$defs/part_id\"\n        },\n        \"label\": {\n          \"description\": \"The option in a few words.\",\n          \"$ref\": \"#/$defs/question_words\"\n        },\n        \"detail\": {\n          \"description\": \"What picking it means, in one line.\",\n          \"$ref\": \"#/$defs/question_words\"\n        }\n      }\n    },\n    \"suggestion\": {\n      \"description\": \"A text that the person can take.\",\n      \"type\": \"object\",\n      \"additionalProperties\": false,\n      \"required\": [\n        \"text\",\n        \"from\"\n      ],\n      \"properties\": {\n        \"text\": {\n          \"description\": \"The text.\",\n          \"$ref\": \"#/$defs/question_words\"\n        },\n        \"from\": {\n          \"description\": \"Where it was found.\",\n          \"$ref\": \"#/$defs/question_words\"\n        }\n      }\n    },\n    \"only_if\": {\n      \"description\": \"What must be picked before a part is asked.\",\n      \"type\": \"object\",\n      \"additionalProperties\": false,\n      \"required\": [\n        \"question\",\n        \"option\"\n      ],\n      \"properties\": {\n        \"question\": {\n          \"description\": \"The other part of the same set, by its `id`.\",\n          \"$ref\": \"#/$defs/part_id\"\n        },\n        \"option\": {\n          \"description\": \"The option of that part, by its `id`.\",\n          \"$ref\": \"#/$defs/part_id\"\n        }\n      }\n    },\n    \"part_id\": {\n      \"description\": \"A part's or an option's name: lowercase letters `a` to `z` and digits, in words joined by one hyphen, 64 characters at most.\",\n      \"type\": \"string\",\n      \"maxLength\": 64,\n      \"pattern\": \"^[a-z0-9]+(-[a-z0-9]+)*$\"\n    },\n    \"question_words\": {\n      \"description\": \"Words for a person to read, as plain text. A page draws them as text, so a tag shows as it was written.\",\n      \"type\": \"string\",\n      \"minLength\": 1\n    }\n  }\n}\n",
    ),
    files: &[
        (
            "BatchPassed",
            "{\n  \"$schema\": \"https://json-schema.org/draft/2020-12/schema\",\n  \"title\": \"A batch that curation sorted\",\n  \"description\": \"A curation run wrote a batch of moves. The batch stands once written, and no member is asked. It starts no work: each new intent, each elaboration and each chore waits for a member's yes. A reader whose copy lacks this event stops at it and reads nothing after it.\",\n  \"x-permission\": \"millpond.curate\",\n  \"type\": \"object\",\n  \"additionalProperties\": false,\n  \"required\": [\n    \"batch\",\n    \"run\",\n    \"withdraws\",\n    \"host\",\n    \"at\",\n    \"joins\",\n    \"attaches\",\n    \"chores\",\n    \"others\",\n    \"rules\",\n    \"intents\",\n    \"elaborations\",\n    \"records\"\n  ],\n  \"properties\": {\n    \"batch\": {\n      \"description\": \"The batch, by its name as weir names it.\",\n      \"$ref\": \"shared.schema.json#/$defs/batch\"\n    },\n    \"run\": {\n      \"description\": \"The curation run that wrote the batch, by the id of its Flume place.\",\n      \"type\": \"string\",\n      \"minLength\": 1,\n      \"maxLength\": 200\n    },\n    \"withdraws\": {\n      \"description\": \"Each batch of curation's that waited, which this run replaces. The same write gives each `stands: no`, in this event's records.\",\n      \"type\": \"array\",\n      \"items\": {\n        \"$ref\": \"shared.schema.json#/$defs/batch\"\n      }\n    },\n    \"host\": {\n      \"$ref\": \"shared.schema.json#/$defs/host\"\n    },\n    \"at\": {\n      \"$ref\": \"shared.schema.json#/$defs/at\"\n    },\n    \"joins\": {\n      \"description\": \"Each signal that the batch joins into an intent, in the batch's order.\",\n      \"type\": \"array\",\n      \"items\": {\n        \"$ref\": \"shared.schema.json#/$defs/move\"\n      }\n    },\n    \"attaches\": {\n      \"description\": \"Each signal that the batch adds to an intent in progress, in the batch's order.\",\n      \"type\": \"array\",\n      \"items\": {\n        \"$ref\": \"shared.schema.json#/$defs/move\"\n      }\n    },\n    \"chores\": {\n      \"description\": \"Each signal that is small work for a repository, in the batch's order.\",\n      \"type\": \"array\",\n      \"items\": {\n        \"$ref\": \"shared.schema.json#/$defs/chore\"\n      }\n    },\n    \"others\": {\n      \"description\": \"Each signal that leads to no intent and no work, in the batch's order.\",\n      \"type\": \"array\",\n      \"items\": {\n        \"$ref\": \"shared.schema.json#/$defs/other\"\n      }\n    },\n    \"rules\": {\n      \"description\": \"Each signal of the batch once, with the rule of the inbox's settings that it matched. It decides nothing about the batch, which stands whatever rule its signals matched.\",\n      \"type\": \"array\",\n      \"minItems\": 1,\n      \"items\": {\n        \"$ref\": \"shared.schema.json#/$defs/matched\"\n      }\n    },\n    \"intents\": {\n      \"description\": \"Curation's words for each new intent that a join names. A join into an intent that Boom holds as proposed has no entry.\",\n      \"type\": \"array\",\n      \"items\": {\n        \"$ref\": \"shared.schema.json#/$defs/new_intent\"\n      }\n    },\n    \"elaborations\": {\n      \"description\": \"Curation's choice of an elaboration for each new intent, and for an intent in progress to which the batch adds something new. Each new intent stands in one entry.\",\n      \"type\": \"array\",\n      \"items\": {\n        \"$ref\": \"shared.schema.json#/$defs/elaboration\"\n      }\n    },\n    \"records\": {\n      \"description\": \"The records weir formed for the batch, in weir's text, each by its place under `inbox/`: the batch's whole file under `inbox/moves/batches/`, with its proposal, its moves and its decision `stands: yes`, its moves added to `inbox/moves/moves.rec`, the `item.rec` under `inbox/items/` of each intent that a join names first, and the decision `stands: no` of each batch withdrawn.\",\n      \"$ref\": \"shared.schema.json#/$defs/records\"\n    }\n  },\n  \"examples\": [\n    {\n      \"batch\": \"2027-01-04-a\",\n      \"run\": \"0f1e2d3c4b5a69788796a5b4c3d2e1f0\",\n      \"withdraws\": [],\n      \"host\": \"testhost\",\n      \"at\": \"2027-01-04T09:00:00Z\",\n      \"joins\": [\n        {\n          \"signal\": \"palette/dlv-3f9c2a7e5b1d4c8a9e0f6b2d7a4c1e85#1\",\n          \"intent\": \"the-shop-has-one-page\"\n        }\n      ],\n      \"attaches\": [],\n      \"chores\": [\n        {\n          \"signal\": \"palette/dlv-5c7e9a1b3d5f7092b4d6e8fa1c3e5072#1\",\n          \"repository\": \"acme/shop\",\n          \"subject\": \"Correct the street in the page's footer\",\n          \"why\": \"It is one line on one page, and only the street is missing.\",\n          \"questions\": [\n            {\n              \"text\": \"What is the street now?\"\n            }\n          ]\n        }\n      ],\n      \"others\": [],\n      \"rules\": [\n        {\n          \"signal\": \"palette/dlv-3f9c2a7e5b1d4c8a9e0f6b2d7a4c1e85#1\",\n          \"rule\": null\n        },\n        {\n          \"signal\": \"palette/dlv-5c7e9a1b3d5f7092b4d6e8fa1c3e5072#1\",\n          \"rule\": null\n        }\n      ],\n      \"intents\": [\n        {\n          \"name\": \"the-shop-has-one-page\",\n          \"subject\": \"The shop has one page with its name and one line\",\n          \"brief\": \"> The shop has one page with its name and one line.\\n\\nmember-7f3a, 2027-01-04 08:58 UTC, palette/dlv-3f9c2a7e5b1d4c8a9e0f6b2d7a4c1e85#1\\n\"\n        }\n      ],\n      \"elaborations\": [\n        {\n          \"subject\": \"What the shop's one page holds\",\n          \"kind\": \"ruling\",\n          \"intents\": [\n            \"the-shop-has-one-page\"\n          ],\n          \"why\": \"The words state the rule whole.\",\n          \"questions\": []\n        }\n      ],\n      \"records\": [\n        {\n          \"place\": \"inbox/items/the-shop-has-one-page/item.rec\",\n          \"text\": \"format: weir-item/1\\nitem: the-shop-has-one-page\\nmade_by: join\\nnamed_by: curation\\nnamed_at: 2027-01-04T09:00:00Z\\n\"\n        },\n        {\n          \"place\": \"inbox/moves/batches/2027-01-04-a.rec\",\n          \"text\": \"format: weir-batch/1\\nbatch: 2027-01-04-a\\nproposed_by: curation\\nproposed_at: 2027-01-04T09:00:00Z\\n\\nformat: weir-move/1\\nsignal: palette/dlv-3f9c2a7e5b1d4c8a9e0f6b2d7a4c1e85#1\\nmove: join\\ntarget: the-shop-has-one-page\\nby: curation\\nat: 2027-01-04T09:00:00Z\\nbatch: 2027-01-04-a\\n\\nformat: weir-move/1\\nsignal: palette/dlv-5c7e9a1b3d5f7092b4d6e8fa1c3e5072#1\\nmove: route\\ntarget: acme/shop\\nnote: Correct the street in the page's footer\\nby: curation\\nat: 2027-01-04T09:00:00Z\\nbatch: 2027-01-04-a\\n\\nformat: weir-batch/1\\nbatch: 2027-01-04-a\\nstands: yes\\ndecided_by: curation\\ndecided_at: 2027-01-04T09:00:00Z\\n\"\n        },\n        {\n          \"place\": \"inbox/moves/moves.rec\",\n          \"text\": \"format: weir-move/1\\nsignal: palette/dlv-3f9c2a7e5b1d4c8a9e0f6b2d7a4c1e85#1\\nmove: join\\ntarget: the-shop-has-one-page\\nby: curation\\nat: 2027-01-04T09:00:00Z\\nbatch: 2027-01-04-a\\n\\nformat: weir-move/1\\nsignal: palette/dlv-5c7e9a1b3d5f7092b4d6e8fa1c3e5072#1\\nmove: route\\ntarget: acme/shop\\nnote: Correct the street in the page's footer\\nby: curation\\nat: 2027-01-04T09:00:00Z\\nbatch: 2027-01-04-a\\n\"\n        }\n      ]\n    }\n  ]\n}",
        ),
    ],
};
