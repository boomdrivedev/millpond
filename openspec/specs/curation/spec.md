# curation Specification

## Purpose
How a curation run sorts a drive's inbox through millpond: the list of
unmoved signals, the one file of moves and its checks, the batch that
stands once written, and the proposal of its new intents in Boom, with no
work started.

## Requirements

### Requirement: Signals lists each unmoved signal with its words

`millpond signals --unmoved --drive <drive> --json` SHALL give the drive
and `signals`, one entry for each signal with no standing move, by its
capture's event time as an instant, the oldest first, then by its name.
Each entry SHALL give `signal`, `source`, `event_at`, `asserted_by`,
`excerpt` and `new_intent`, which is `true` only where the capture states
that fact as `true`, and nothing else. It SHALL ask no other tool.

#### Scenario: A member's words from the palette

- **WHEN** a tick took the palette's offer of `dlv-3f9c2a7e5b1d4c8a9e0f6b2d7a4c1e85`, marked as a new intent, whose words are `The shop has one page with its name and one line.`, and `millpond signals --unmoved --drive local --json` is asked
- **THEN** `signals` gives one entry: the signal `palette/dlv-3f9c2a7e5b1d4c8a9e0f6b2d7a4c1e85#1`, the source `palette`, the offer's time, its member, its words as the excerpt, and `new_intent` true

#### Scenario: Two signals taken out of order

- **WHEN** a capture of `09:05` was taken before a capture of `08:30`
- **THEN** `signals` gives the signal of `08:30` first

#### Scenario: A signal that a batch moved

- **WHEN** a batch that stands moves the signal `palette/dlv-3f9c2a7e5b1d4c8a9e0f6b2d7a4c1e85#1`
- **THEN** `signals` does not give it

### Requirement: What a batch asks is given in plain words

`millpond signals --unmoved` without `--take` SHALL give `questions`, one
entry for each elaboration and chore, of the batches that stand, that asks
something. `millpond curate` SHALL give the same of the batch that it wrote.
Each entry SHALL give its `batch`, its `entry`, what it is `about` and
`asks`, the lines of each part: its text, how it is answered, each option
with its detail and each suggestion with its source. No line SHALL say that
an option is picked.

#### Scenario: What a batch asks

- **WHEN** a batch that stands holds an elaboration of `the-shop-has-one-page` whose question gives the options `Show the price` and `Leave it out`, and `millpond signals --unmoved --drive local --json` is asked
- **THEN** `questions` names that batch, `elaborations[0]` and that intent, and its lines give the question's text and each option with its detail

### Requirement: A question with a word from a later build is read

A reader of `v7.BatchPassed` SHALL refuse no batch for a word of `answer`
or `takes`, or for a field, that it does not know. It SHALL say such a part
as one that is answered in words, with each option as a line, and SHALL
leave out no part of the question, one that waits on such an option among
them (`a-reader-ignores-properties-its-pinned-set-lacks`).

#### Scenario: A word from a later build

- **WHEN** the store holds a batch whose chore asks a part with the `answer` `in_order` and two options
- **THEN** the batch stands, and `questions` gives the part's text, `Answer in words.` and both options

### Requirement: A plain look takes nothing

`millpond signals --unmoved` without `--take` SHALL commit nothing, take no
offer and wait for nothing.

#### Scenario: One who only looks

- **WHEN** an offer waits, and `millpond signals --unmoved --drive local --json` is asked with no `--take`
- **THEN** it answers at once without the offer's words, and the offer still waits

### Requirement: A run's reading takes what waits before it cuts its batch

`millpond signals --unmoved --take` SHALL be a curation run's own reading.
It SHALL first wait until the host's copy holds what the cloud holds, and
take each offer that waits, in a tick's turn, or wait while a tick of the
host takes it. It SHALL then cut the list once, from one read.
Where the host keeps no store of a synced drive yet, it SHALL make one.

#### Scenario: Words that still wait at the press

- **WHEN** a member's two offers wait, and `millpond signals --unmoved --take --drive local --json` is asked
- **THEN** `signals` gives the signal of each, and `untaken` is empty

#### Scenario: Words that only the cloud holds

- **WHEN** the drive's object in the cloud holds an offer that the host's copy lacks, and a run reads
- **THEN** `signals` gives the offer's signal

### Requirement: A run's reading waits for a bounded time that it says

A run's reading SHALL wait 60 seconds at the most, give that bound as
`within_seconds`, and let a write that has begun end. In a drive with no
cloud and no tick under way, it SHALL wait for nothing.

#### Scenario: A drive with nothing to wait for

- **WHEN** no `millpond host` runs, the drive has no cloud and no offer waits, and a run reads
- **THEN** it answers at once with the unmoved signals

### Requirement: A run's reading names each offer that it could not take

Beside `signals`, the run's reading SHALL give `untaken`, one entry for
each offer that still waits at the cut: its `key`, `at`, `asserted_by`,
`words`, the `computer` that it waits for, its `state`, `refused` or
`waits`, and `why`, one sentence for a person. Without `--json`, it SHALL
also write each sentence on standard error
(`each-wait-names-whom-or-what-it-waits-on`).

#### Scenario: An offer that the computer refuses

- **WHEN** the bank of `altair` refuses the raw material of one of two offers, and a run reads there
- **THEN** `signals` gives the other's signal, and `untaken` names the refused one with `altair`, `refused` and the bank's words

#### Scenario: A tick that does not end in time

- **WHEN** a tick of the drive on `altair` runs a source for the whole bound, and an offer waits
- **THEN** the reading answers once the bound ends, and `untaken` names the offer with `altair`, `waits` and the bound

### Requirement: A run's reading says where the copy is behind the cloud

Where the host's copy does not hold in time what the cloud holds, the run's
reading SHALL take no offer, since another host may have taken it, say so in
`behind`, which is null otherwise, and give the list all the same.

#### Scenario: A cloud that does not answer

- **WHEN** the cloud does not answer the store's pull, and a run reads on `altair`
- **THEN** `behind` says that `altair` does not hold yet what the cloud holds, and why, and `signals` gives what the copy holds

### Requirement: A capture from after the press is the next sort's

Where `--pressed-at <time>` gives the time of the press, the run's reading
SHALL leave each capture whose event time is after it out of `signals`,
name it once in `next`, with its `key`, `at`, `asserted_by`, `words` and
`why`, and wait for none of them. The option SHALL need `--take`.

#### Scenario: Words from after the press

- **WHEN** offers of 08:58 and 09:05 wait, and a run reads with `--pressed-at 2027-01-04T09:00:00Z`
- **THEN** `signals` gives the signal of 08:58 alone, and `next` names the capture of 09:05

### Requirement: Curate takes one file of six lists

`millpond curate <file> --drive <drive> --run <place>` SHALL take one
JSON object that holds `joins`, `attaches`, `chores`, `others`, `intents`
and `elaborations`, each a list in the form that `v7.BatchPassed` gives
it, and no other key. It SHALL refuse a file of another form, naming the
place in the file. A file whose six lists are empty SHALL write nothing.

#### Scenario: A list left out

- **WHEN** a file holds no `others`
- **THEN** it exits 1 naming `others`, and the store holds no new event

#### Scenario: A field that the form does not hold

- **WHEN** an entry of `chores` holds the key `bolt`
- **THEN** it exits 1 naming that entry and `bolt`, and the store holds no new event

#### Scenario: Six empty lists

- **WHEN** each of the six lists is empty
- **THEN** it exits 0, its answer's `batch` is null, and the store holds no new event

### Requirement: A file with a wrong entry is refused whole

`millpond curate` SHALL check each entry of the file before it writes.
Where one or more are wrong, it SHALL write nothing, exit 1 and name each
wrong entry, by its list and its place in it, with why. Entries that are
wrong for one same reason SHALL be named together, and the reason told
once. A signal that the file leaves out SHALL stay unmoved, and SHALL be
no error.

#### Scenario: Two wrong entries

- **WHEN** a file's first chore names no registered repository, and its second join names a signal that the inbox does not hold
- **THEN** it exits 1, its refusal names `chores[0]` and `joins[1]`, each with why, and the store holds no new event

#### Scenario: A signal left out

- **WHEN** the inbox holds two unmoved signals, and the file moves one of them
- **THEN** the batch stands, and `signals` still gives the other

### Requirement: Each signal of the file is unmoved and stands in one entry

`millpond curate` SHALL refuse an entry whose signal the inbox does not
hold, whose signal has a standing move, or whose signal stands in another
entry of the four lists of moves.

#### Scenario: A signal in two lists

- **WHEN** the file names one signal in `joins` and in `chores`
- **THEN** it is refused, naming the signal and both entries

#### Scenario: The same file twice

- **WHEN** a file whose batch stands is given again
- **THEN** it is refused, naming each signal and that it has a standing move, and the store holds one `v7.BatchPassed`

### Requirement: A signal marked as a new intent gets one

A signal is marked where its capture states `new_intent` as `true`
(`intent-marks-a-capture-as-a-new-intent`). `millpond curate` SHALL refuse
each move of a marked signal that neither joins a new intent of the same
file nor adds to an intent made from the same words. The refusal SHALL
name the entry and the signal, and say that it was captured as a new
intent.

#### Scenario: A marked signal in a new intent

- **WHEN** a file joins a marked signal into a new intent of its own, and attaches another signal of the same matter, with no mark, to an intent in progress
- **THEN** the batch stands with that join, that attach and that new intent

#### Scenario: A marked signal in a new intent with another

- **WHEN** a file joins a marked signal and one with no mark into one new intent, whose brief quotes both
- **THEN** the batch stands with both joins

#### Scenario: A marked signal attached to a near intent

- **WHEN** Boom holds `visitors-reach-the-shop-by-email` as `in_progress`, one signal says `Nobody should write to the shop by email from the page.`, a marked one says `The page has a short form there, and no address.`, and a file attaches both to that intent
- **THEN** it is refused, naming the marked signal's attach alone, that signal, and that it was captured as a new intent

#### Scenario: A marked signal joined into a near intent

- **WHEN** Boom holds an intent as `proposed`, no signal of it has the words of a marked one, and a file joins the marked one into it
- **THEN** it is refused, naming that join and the signal

#### Scenario: A marked signal dropped

- **WHEN** a file makes a marked signal a chore, a `drop`, an `answered` or a `challenge`
- **THEN** it is refused, naming that entry and the signal

#### Scenario: A marked signal left out

- **WHEN** a file moves another signal and leaves a marked one out
- **THEN** the batch stands, and `signals` still gives the marked one

#### Scenario: Two marked signals passed over

- **WHEN** a file attaches one marked signal to a near intent and drops another
- **THEN** it is refused, naming both entries and both signals, and telling the reason once

### Requirement: An intent made from the same words takes a marked signal

`millpond curate` SHALL take a join or an attach of a marked signal to an
intent, proposed or in progress, of which the inbox holds a signal with
the same words: the same text but for case, spaces and the mark that ends
its last sentence.

#### Scenario: The same words twice

- **WHEN** an intent that Boom holds as `proposed` or `in_progress` has a signal that says `The page has a short form there, and no address.`, and a file joins or attaches to it a marked signal that says the same but for a capital, a space and the full stop
- **THEN** the batch stands with that move

### Requirement: Each join names a new intent or a proposed one

`millpond curate` SHALL refuse a join whose intent is neither in the
file's `intents` nor one that Boom holds as `proposed`. The refusal SHALL
name the intent and its state in Boom, or say that Boom holds none of
that name.

#### Scenario: A join into a proposed intent

- **WHEN** Boom holds `the-shop-has-one-page` as `proposed`, and a file joins a signal into it, with no entry in `intents`
- **THEN** the batch stands with that join, and its `intents` is empty

#### Scenario: A join into an intent in progress

- **WHEN** Boom holds `the-shop-has-one-page` as `in_progress`, and a file joins a signal into it
- **THEN** it is refused, naming that join, the intent and `in_progress`

### Requirement: Each new intent is new, joined and in one elaboration

`millpond curate` SHALL refuse an entry of `intents` whose name another
entry, Boom in any state, or a batch that stands already holds; that no
join names; whose subject is not one line of 1 to 80 characters; or that
stands in no elaboration or in more than one. A read SHALL hold no intent to
that length, so an intent that stands with a longer subject stays readable.

#### Scenario: A name that Boom holds

- **WHEN** Boom holds `the-shop-has-one-page` as `rejected`, and a file's `intents` holds that name
- **THEN** it is refused, naming the intent and `rejected`

#### Scenario: A name that waits for the tick

- **WHEN** a batch that stands holds the new intent `the-shop-has-one-page`, no tick has proposed it, and a second file's `intents` holds that name
- **THEN** it is refused, naming the intent and that batch

#### Scenario: An intent's subject of 81 characters

- **WHEN** a file's new intent has a subject of 81 characters
- **THEN** the file is refused, naming `intents[0]`, `subject` and 80 characters

#### Scenario: A longer subject that stands

- **WHEN** a batch that stands holds a new intent whose subject has 120 characters
- **THEN** `millpond status` reads the store, and the next tick proposes that intent with its whole subject

#### Scenario: A new intent in no elaboration

- **WHEN** a file's new intent stands in no entry of `elaborations`
- **THEN** it is refused, naming that intent

### Requirement: Each elaboration says what it is about

Each entry of `elaborations` SHALL hold `subject`, what this piece of work
is about, in one line of 1 to 80 characters with no line break. `millpond
curate` SHALL refuse an entry that holds no `subject`, saying what to write,
and one whose subject is empty, longer or of more than one line, naming the
entry and `subject`. The subject MAY read the same as its intent's. The batch
SHALL hold each `subject` as the file gives it.

#### Scenario: An elaboration with no subject

- **WHEN** an entry of `elaborations` holds no `subject`
- **THEN** the file is refused, naming that entry, and says to write in one line, of 1 to 80 characters, what this piece of work is about, and the store holds no new event

#### Scenario: A subject of 80 characters and one of 81

- **WHEN** a file's elaboration has a subject of 80 characters, and a second file's one of 81
- **THEN** the first is taken, and the second is refused, naming that elaboration, `subject` and 80 characters

#### Scenario: A subject of two lines

- **WHEN** an elaboration's subject holds a line break, at its end or within it
- **THEN** the file is refused, naming that elaboration and that its `subject` is more than one line

#### Scenario: A subject that reads as its intent's

- **WHEN** a file's elaboration and the new intent that it covers have the same subject
- **THEN** the batch stands, and holds the subject of each

### Requirement: An elaboration covers intents that the batch makes or adds to

Each entry of `elaborations` SHALL cover one or more intents, each a new
one of the file or one in progress that an attach of the file names.
`millpond curate` SHALL refuse an entry that names any other intent,
naming the entry and that intent. An attach SHALL need no elaboration:
the run chooses one where the batch adds something new to the intent. The
elaboration SHALL start nothing, and waits for a member's yes.

#### Scenario: An intent in progress that the batch adds to

- **WHEN** Boom holds `the-shop-is-fast` as `in_progress`, and a file attaches a signal to it and holds a `research` that covers it
- **THEN** the batch stands with that attach, that elaboration and no new intent

#### Scenario: An intent that the batch adds nothing to

- **WHEN** Boom holds `the-shop-is-fast` as `in_progress`, and a file's elaboration covers it with no attach that names it
- **THEN** it is refused, naming that elaboration and the intent

#### Scenario: A proposed intent that a join names

- **WHEN** Boom holds `the-shop-has-one-page` as `proposed`, and a file joins a signal into it and holds an elaboration that covers it
- **THEN** it is refused, naming that elaboration and the intent

### Requirement: An intent in progress stands in one elaboration at the most

An intent in progress SHALL stand in one entry of `elaborations` at the
most, once in it, however many attaches name it. `millpond curate` SHALL
refuse each further place that names it, naming the entry, the first
entry and that intent.

#### Scenario: An intent in progress in two elaborations

- **WHEN** Boom holds `the-shop-is-fast` as `in_progress`, a file attaches a signal to it, and two of the file's elaborations cover it
- **THEN** it is refused, naming the second elaboration, the first and the intent

### Requirement: Each new intent's brief quotes each signal joined into it

`millpond curate` SHALL refuse an entry of `intents` whose brief has no
line that starts with `> `, or does not hold the id of each signal that
the file joins into it. The refusal SHALL name the intent and each such
signal.

#### Scenario: A brief that retells

- **WHEN** a file joins the signal `palette/dlv-3f9c2a7e5b1d4c8a9e0f6b2d7a4c1e85#1` into the new intent `the-shop-has-one-page`, whose brief is `Someone wants the shop to have a single page.`
- **THEN** it exits 1 naming `intents[0]`, that intent and that signal, and the store holds no new event

#### Scenario: A brief that leaves out one of two signals

- **WHEN** a file joins two signals into one new intent, whose brief quotes the first and does not hold the id of the second
- **THEN** it is refused, naming the intent and the second signal

### Requirement: Each elaboration and chore gives the questions that only a member can answer

Each entry of `elaborations` and of `chores` SHALL hold `questions`, a
list of none to three parts, empty where nothing is missing. Each part
SHALL have a `text`, the question in one plain sentence, and is answered in
words where it has nothing else. `millpond curate` SHALL refuse any other
`questions`, naming the entry and what is wrong. The batch SHALL hold each
part, in the file's order.

#### Scenario: A ruling that lacks one fact

- **WHEN** a file joins a signal into the new intent `visitors-can-reach-the-shop-by-email`, whose subject is `Visitors can reach the shop by email`, and its elaboration is a `ruling` with the one question `Which address do visitors write to?`
- **THEN** the batch stands, and its elaboration's `questions` holds one object, whose `text` is `Which address do visitors write to?`

#### Scenario: A chore that lacks one fact

- **WHEN** a file's chore of `acme/shop` holds the one question `What is the street now?`
- **THEN** the batch stands, and that chore's `questions` holds it

#### Scenario: No questions given

- **WHEN** an entry of `elaborations` or of `chores` holds no `questions`
- **THEN** the file is refused, naming that entry and `questions`, and the store holds no new event

#### Scenario: Four questions

- **WHEN** an elaboration's `questions` holds four questions
- **THEN** the file is refused, naming that elaboration, `questions` and that it holds more than three

#### Scenario: A question with no words

- **WHEN** a chore's second question has an empty `text`
- **THEN** the file is refused, naming that chore and `questions[1].text`

### Requirement: A part says how a person answers it

A part's `answer` SHALL be `words`, `one`, `several` or `number`, and
`words` where it gives none. `words` can have `takes` (`email`, `link` or
`date`), `long`, `draft` and `suggestions`, each with where it was found.
`one` and `several` have `options`, each an `id`, a `label` and a `detail`.
`several` and `number` can have `least` and `most`, and `number` a `unit`
and a `start`. Any part can have an `id`, `optional` and `only_if`
(`a-question-has-one-form-in-each-store-and-on-each-page`).

#### Scenario: A chore with a number

- **WHEN** a file's chore asks `How many streets?` with the `answer` `number`, from 1 to 9
- **THEN** the batch stands, and that chore's `questions` holds the part with both bounds

### Requirement: Curate refuses an answer that the form cannot hold

`millpond curate` SHALL refuse, before it writes, a part whose `answer` or
`takes` is a word that the form does not know, that holds a field of
another answer, that is a choice with no option, or whose `least`, `most`
and `start` no answer can keep. It SHALL refuse `advice`, a `view` and
`writes`, which curation does not give. The refusal SHALL name the entry,
the part and the word that is wrong.

#### Scenario: A word that the form does not know

- **WHEN** the second part of an elaboration's question has the `answer` `onee`
- **THEN** the file is refused, naming that elaboration, `questions[1].answer` and `onee`, and the store holds no new event

#### Scenario: Options on a number

- **WHEN** a chore's part has the `answer` `number` and holds `options`
- **THEN** the file is refused, naming that chore, `questions[0]`, `options` and `number`

#### Scenario: A pick of no option

- **WHEN** a chore's part has the `answer` `several` and a `most` of 0
- **THEN** the file is refused, naming that chore and `questions[0].most`

#### Scenario: Advice in a question

- **WHEN** a part holds `advice`
- **THEN** the file is refused, naming that part and `advice`

### Requirement: The parts of a question name each other by their ids

`millpond curate` SHALL refuse a part that has no `id` where another part
has one, two parts or two options of a part with one `id`, and an `only_if`
that names no part, no option of that part, or a part that waits on this
one. The refusal SHALL name the entry, the part and the word that is wrong.

#### Scenario: Two parts with one id

- **WHEN** two parts of a question have the `id` `cost`
- **THEN** the file is refused, naming the second part and `cost`

#### Scenario: A part with no id beside one that has it

- **WHEN** the first part of a question has an `id` and the second has none
- **THEN** the file is refused, naming the second part

#### Scenario: A part that waits on nothing

- **WHEN** a part's `only_if` names the part `price`, and no part has that `id`
- **THEN** the file is refused, naming that part, `only_if` and `price`

### Requirement: Two notes that disagree are one question

A file SHALL be able to give notes that ask for opposite things as one
intent, whose one elaboration asks a part with the `answer` `one` and each
side as an option (`two-notes-that-disagree-are-one-question-that-picks-one`).
The batch SHALL hold the sides in the file's order. `millpond` SHALL pick
none and mark none.

#### Scenario: Two notes that disagree

- **WHEN** a file joins two signals into one new intent, and its elaboration asks `Should the page show the price?` with the options `Show the price` and `Leave it out`
- **THEN** the batch stands with both joins, one new intent and one elaboration, whose question holds both options and names none as picked

### Requirement: An elaboration names the rules that it is about

An entry of `elaborations` SHALL be able to hold `claims`, the accepted
claims that it is about, each `<name>@<version>` as an entry of `others`
names one. It can name none. `millpond curate` SHALL refuse an entry with a
claim of another form, naming the entry, the claim's place and the claim.

#### Scenario: An elaboration about two rules

- **WHEN** a file's elaboration holds two claims, each a name with a version of 12 lowercase hex digits
- **THEN** the batch stands, and its elaboration holds both

#### Scenario: A rule with no version

- **WHEN** an elaboration's second claim is `a-price-is-shown`
- **THEN** the file is refused, naming that elaboration, `claims[1]` and `a-price-is-shown`

### Requirement: Each elaboration and chore says why it is one

Each entry of `elaborations` and of `chores` SHALL hold `why`, one
sentence of 1 to 300 characters: for an elaboration, why it is of its
kind, and for a chore, why it is a chore and no research. `millpond
curate` SHALL refuse an entry that holds no `why`, an empty one or a
longer one, naming the entry and `why`. The batch SHALL hold each `why`
as the file gives it.

#### Scenario: A chore with its reason

- **WHEN** a file's chore of `acme/shop` holds the `why` `The words name the one line to change.`
- **THEN** the batch stands, and that chore's `why` is `The words name the one line to change.`

#### Scenario: No reason given

- **WHEN** an entry of `elaborations` or of `chores` holds no `why`
- **THEN** the file is refused, naming that entry and `why`, and the store holds no new event

#### Scenario: An empty reason

- **WHEN** a chore's `why` is empty
- **THEN** the file is refused, naming that chore and `why`

### Requirement: An attach adds a signal to an intent in progress

`millpond curate` SHALL read the state of each attach's intent in Boom,
and hand weir the names of the intents that Boom holds as `in_progress`.
The batch SHALL hold an attach onto such an intent, whether or not the
inbox has an item of its name (`attach@b63d85769f06`). It SHALL refuse an
attach onto any other intent, naming the intent and its state, or saying
that Boom holds none of that name. It SHALL refuse each move that weir's
check of the batch refuses, naming the signal, in weir's words.

#### Scenario: Two captures of one intent in progress

- **WHEN** Boom holds `the-shop-has-one-page` as `in_progress`, the inbox holds two unmoved signals of the palette alone, and a file attaches both to it
- **THEN** the store holds one `v7.BatchPassed` with both attaches and no new intent, `signals` gives neither signal, and the next tick proposes nothing in Boom

#### Scenario: An attach to an intent that is not in progress

- **WHEN** Boom holds `the-shop-has-one-page` as `proposed`, `done` or `canceled`, and a file attaches a signal to it
- **THEN** it is refused, naming that attach, the intent and its state, and the signal stays unmoved

#### Scenario: An attach to an intent that Boom does not hold

- **WHEN** Boom holds no intent `the-shop-has-one-page`, and a file attaches a signal to it
- **THEN** it is refused, naming that attach and that Boom holds no intent of that name

### Requirement: Each chore names a registered repository of the drive

`millpond curate` SHALL refuse a chore whose repository is not one that
the host's `host.toml` gives the drive, listing those that it gives or
saying that it gives none. The batch SHALL name the repository by its
registered address (`a-chore-with-no-bolt-is-proposed-on-its-repository`).
It SHALL refuse a chore whose registered address `v7.BatchPassed` takes
none of: one that is not `owner/name` of ASCII letters, digits, `_`, `.`
and `-`, or that is longer than 200 characters.

#### Scenario: A repository that is not registered

- **WHEN** the drive's registered repositories are `acme/shop` and `acme/site`, and a chore names `acme/shopp`
- **THEN** it is refused, naming that chore, `acme/shop` and `acme/site`

#### Scenario: A registered repository

- **WHEN** a file's chore names `acme/shop`
- **THEN** the batch stands, and its `chores` gives that signal, `acme/shop`, the subject and the `why`

#### Scenario: A registered repository that a batch cannot name

- **WHEN** the host's `host.toml` gives the drive the repository `acme/shop/web`, and a chore names it
- **THEN** it is refused, naming that chore, `acme/shop/web` and the form `owner/name`

### Requirement: Each other move names a claim as its word asks

`millpond curate` SHALL refuse an entry of `others` whose move is `drop`
and names a claim, or whose move is `answered` or `challenge` and names
none. It SHALL refuse a claim that is not `<name>@<version>`: a name of
lowercase words and digits joined by `-`, and a version of 12 lowercase
hex digits.

#### Scenario: A drop alone

- **WHEN** a file holds one `drop` with its why and no claim
- **THEN** the batch stands with that drop alone

#### Scenario: An answered move with no claim

- **WHEN** an entry's move is `answered` and its `claim` is null
- **THEN** it is refused, naming that entry

#### Scenario: A claim with a short version

- **WHEN** an entry's `claim` is `a-page-has-one-line@fcead2`
- **THEN** it is refused, naming that entry, the claim and the form of a claim

### Requirement: Curate asks Boom only where the file needs it

`millpond curate` SHALL read the intents of the drive from Boom where the
file holds a join, an attach or a new intent, with the store let go.
Where the host has no boom, or Boom fails or answers from tables that
stopped, the file SHALL be refused saying so. A file of chores and other
moves alone SHALL ask Boom nothing.

#### Scenario: No boom on the host

- **WHEN** the host has no boom, and a file joins a signal into a new intent
- **THEN** it is refused saying that this host has no boom, and the store holds no new event

#### Scenario: Chores alone

- **WHEN** a file holds one chore, and the fake boom fails if it runs
- **THEN** the batch stands, and the fake boom was not run

### Requirement: What curation sorts always stands

`millpond curate` SHALL write every move of a file that it takes as one
`v7.BatchPassed`, formed and checked at the head of the host's copy, all
or nothing. The batch SHALL stand once written, whatever the source and the
settings, and each of its signals SHALL have its move. The answer SHALL give
the `drive`, the `batch`, the signals that `passed`, its new `intents`,
those `proposed`, its `questions`, the store's `sync` and the `errors` of
the proposal.

#### Scenario: A new intent and a chore

- **WHEN** the inbox holds two unmoved signals of the palette, and the file joins the first into the new intent `the-shop-has-one-page` and makes the second a chore of `acme/shop`
- **THEN** the store holds one `v7.BatchPassed` with that join, that chore, the intent's words and its elaboration, `signals` gives neither signal, and the answer names the batch, both signals and the intent

#### Scenario: Signals of two sources

- **WHEN** a file joins a signal of the palette and one of the source `release` into one new intent
- **THEN** the batch holds both joins and the intent, and `signals` gives neither signal

#### Scenario: No settings recorded

- **WHEN** the store holds no settings, and a file makes one signal a chore
- **THEN** the batch stands with that chore

### Requirement: A passed batch names what it rests on

A `v7.BatchPassed` SHALL name the batch, by its day in UTC and the first
letters that no batch of the inbox has had; the run that `--run` gives;
the host; and the time. Its `withdraws` SHALL be empty, and its records
SHALL be the ones that weir formed for the batch and its decision. An
empty `--run` SHALL be refused, and so SHALL one of more than 200
characters.

#### Scenario: The first two batches of a day

- **WHEN** two files are taken on `2027-01-04`, the first by the run `0123456789ab/curate--2027-01-04-a`
- **THEN** the batches are `2027-01-04-a` and `2027-01-04-b`, and the first names that run

### Requirement: A passed batch names each signal with its rule

A `v7.BatchPassed` SHALL give in `rules` each signal of its `joins`,
`attaches`, `chores` and `others` once, in that order, each with `rule`:
the name of the rule of the inbox's settings that the signal matched, or
null where none matched. `millpond curate` SHALL write each `rule` as null.
`rules` SHALL decide nothing about the batch.

#### Scenario: A signal in each list of moves

- **WHEN** a file joins one signal, attaches a second, makes a third a chore and drops a fourth
- **THEN** the batch's `rules` holds four entries, the joined signal's, the attached signal's, the chore's and the dropped signal's, each with its `rule` null

### Requirement: One host carries out the policy

The policy's host SHALL be the one that `[policy] host` names, else the one
that ran the newest curation: the host of the last batch that stands and
that the cloud holds. It alone SHALL propose new intents, and close and send
the rules' items. Two processes of one host SHALL propose for a drive one
after the other.

#### Scenario: The host that sorted last

- **WHEN** the settings hold no `[policy] host`, and `testhost` wrote the newest batch and ticks
- **THEN** boom is asked once to propose the batch's new intent, and the tick's `policy` names `testhost`

#### Scenario: A host that is gone

- **WHEN** the settings hold no `[policy] host`, `another` wrote a batch with a new intent and proposed nothing, and `testhost` then writes a batch and ticks
- **THEN** `testhost` proposes the new intent of `another`'s batch

#### Scenario: A newest batch that waits

- **WHEN** the newest batch that the cloud holds is of `altair`, and one of `vega` still waits on the copy of `vega`
- **THEN** the policy's host is `altair`

#### Scenario: The host ended after the batch

- **WHEN** `testhost` ended after it wrote the batch and before it proposed the new intent, and then ticks twice
- **THEN** the first tick proposes the intent, and the second proposes nothing

#### Scenario: A tick beside a sort

- **WHEN** a tick and `millpond curate` of one host come to the same new intent at once
- **THEN** boom is asked to propose it once

### Requirement: The tick proposes each new intent that Boom lacks

The policy's host's tick SHALL propose in Boom each new intent of each batch
that stands of which Boom holds no intent in any state, in the store's
order, with its subject, its brief as the body, and a provenance that names
the run and the batch. The tick's answer SHALL name each under `intents`.

#### Scenario: A batch that stands

- **WHEN** `testhost` is the policy's host, a batch with the new intent `the-shop-has-one-page` stands, Boom holds no intent, and the tick runs
- **THEN** boom is asked once to propose that name with its subject, its brief and a provenance that holds the run and the batch, and the tick's `intents` names it

#### Scenario: The next tick

- **WHEN** Boom holds the intent, in any state, and the tick runs again
- **THEN** boom is asked to propose nothing

#### Scenario: No new intent

- **WHEN** no batch that stands holds a new intent
- **THEN** the tick asks Boom nothing of intents

### Requirement: A sort proposes its new intents at once

Once its batch stands, `millpond curate` SHALL propose the batch's new
intents as a tick does, where this host is the policy's. Its
answer SHALL name each one proposed under `proposed`, and what kept one from
it under `errors`. The batch SHALL stand and the command SHALL succeed
whatever comes of the proposal, and a later tick SHALL propose what is left.

#### Scenario: A sort on the host that may propose

- **WHEN** the settings hold no `[policy] host`, and a file with a new intent is taken
- **THEN** the batch stands, and `proposed` names the intent, with no tick run

#### Scenario: A sort on another host

- **WHEN** the settings name another host as the policy's, and a file with a new intent is taken
- **THEN** the batch stands, `proposed` is empty, boom proposes nothing, and `errors` names that host

#### Scenario: Boom refuses the intent of a sort

- **WHEN** boom refuses the new intent of a file that is taken
- **THEN** the batch stands, `errors` gives boom's words, and the next tick asks boom for the intent again

### Requirement: An intent that could not be proposed waits for the next tick

Where boom is not on the host, fails, or answers from tables that
stopped, the tick SHALL propose no intent that it could not, name why in
its errors, and go on. The next tick SHALL try again.

#### Scenario: Boom refuses one of two

- **WHEN** a batch holds two new intents, and boom refuses the first
- **THEN** the tick proposes the second, names the first with boom's words in its errors, and the next tick asks boom for the first again

### Requirement: What waits for the policy's host is told by its name

On any other host, the tick's errors SHALL name each new intent that Boom
lacks, each item due to close and each item due to be sent, with the
policy's host and what to do. They SHALL name none while the cloud shows
that host connected to the drive's store. Where the cloud does not tell who
is connected, they SHALL say why. Where there is no policy's host, or the
policy is refused, they SHALL say so and what to do.

#### Scenario: A host that is not the policy's

- **WHEN** the settings name `another`, a batch with a new intent stands, and `testhost` ticks
- **THEN** boom proposes nothing, and the tick's errors name the intent, `another` and `[policy] host`

#### Scenario: The policy's host is connected

- **WHEN** an item is due to close, and the cloud shows the policy's host connected
- **THEN** the errors of another host's tick name nothing that waits

#### Scenario: Nobody can tell who is connected

- **WHEN** an item is due to close on `vega`, and the ask who is connected fails
- **THEN** the errors of another host's tick name the item, `vega` and why the ask failed

### Requirement: A batch that the cloud does not hold yet waits

Where the store has a backend, the tick SHALL propose no intent of a
batch whose event still waits on the host's copy once the tick's wait for
the cloud ends. Its errors SHALL name each such batch. Where the cloud
refused the push, its errors SHALL name the event and the cloud's reason.
The batch SHALL stay on the host's copy for the next run.

#### Scenario: A cloud that does not take the event yet

- **WHEN** the cloud refuses a push of `v7.BatchPassed`, the batch holds a new intent, and the policy's host ticks
- **THEN** the tick's errors name `v7.BatchPassed`, the cloud's reason and the batch, boom proposes nothing, and the event still waits on the host's copy

#### Scenario: The cloud takes it later

- **WHEN** the cloud then takes the event, and the next tick runs
- **THEN** the tick proposes the intent

### Requirement: Millpond gives the kind that sorts an inbox

Millpond's Boomdrive plugin, `plugins/boomdrive`, SHALL hold the flume
kind `millpond/curate`, one package for each version under `kinds/`. Its
one agent SHALL read the unmoved signals by the run's own reading,
`millpond signals --unmoved --take`, with the time of the press where its
brief gives one, and write one file of moves.

#### Scenario: The kind read by weir

- **WHEN** `weir check` reads the `kind.toml` of `plugins/boomdrive/kinds/curate@1`
- **THEN** it exits 0 and lists the one kind `curate@1`

### Requirement: The kind's program hands the file to curate

The program of `millpond/curate` SHALL hand the agent's file to `millpond
curate`, with the drive that the launch's parameters name and the place as
the run, and SHALL check nothing of the file itself. It SHALL send the
first refused file back to the agent, with millpond's words. It SHALL end
the sort at the second refusal, or where the host has no millpond.

#### Scenario: A file that millpond takes

- **WHEN** the agent wrote its file, and `millpond curate` exits 0 on it
- **THEN** the program exits 4, and the sort ends

#### Scenario: A file refused twice

- **WHEN** `millpond curate` refuses the agent's first file and its second
- **THEN** the program exits 3 at the first, with the file set aside as `refused.json`, and 5 at the second, and the sort ends

#### Scenario: No millpond on the host

- **WHEN** the host has no millpond on its PATH
- **THEN** the program says so and exits 5

### Requirement: A passed batch starts no work

A batch that stands SHALL start no work. `millpond curate` SHALL ask
flume nothing, and a tick SHALL launch nothing for a join, a chore or an
elaboration of a batch
(`a-curation-run-opens-no-intent-and-starts-no-work`).

#### Scenario: A tick after a batch with a chore

- **WHEN** a batch with a new intent and a chore stands, and the policy's host ticks with a fake flume
- **THEN** the fake flume was not run, and the store holds no `v1.ItemSent`
