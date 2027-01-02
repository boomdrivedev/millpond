# curation-kind Specification

## Purpose
The flume kind `millpond/curate`, which Millpond's Boomdrive plugin gives: one agent sorts a drive's inbox into one file, asking a member in the one form of a question, and the kind's program hands that file to `millpond curate`.

## Requirements

### Requirement: Millpond's plugin gives the kind that sorts an inbox

Millpond's Boomdrive plugin, `plugins/boomdrive/`, SHALL hold the kind in `flume/kinds/`, one package for each version, which flume reads as `millpond/curate@<version>`. Its first version there SHALL be 2, since Millpond's version 0.6.0 gave other words as version 1. Every part of a package SHALL lie inside it. A change to a version that has been published SHALL be the next version (`a-kind-lies-with-the-tool-whose-program-it-runs-else-in-the-core-plugin`).

#### Scenario: The package read as flume reads it

- **WHEN** `plugins/boomdrive/flume/kinds/curate@2` is read through weir's kinds crate as `millpond/curate@2`
- **THEN** it reads as one statechart kind `curate` at version 2 that lands, with the label `Sort`, and each file that it names lies inside the package

#### Scenario: The folder's packages

- **WHEN** `plugins/boomdrive/flume/kinds/` is listed
- **THEN** it holds `curate@2` and nothing else

### Requirement: One agent sorts, and a command hands over

The kind's region `main` SHALL start at `sort`, a stage of one agent that runs in full, names the tools `search` and `fetch` for the web, sets Claude Code's `autoCompactWindow` to 600000 for itself alone, names no model, and delivers the report `sorted.json`. Its `context` SHALL list the goals, the intent and the brief, in that order, and no repository's rules. Its pass SHALL go to `hand`, a command stage. `hand` SHALL go to the final state `over`, or back to `sort` once.

#### Scenario: The statechart

- **WHEN** the package's statechart is read
- **THEN** its states are `sort`, `hand` and `over`; `sort` has that agent with its two tools, report and context; and `hand` goes to `over` on the exits 4 and 5 and on a failure, and to `sort` on the exit 3, with one send back at the most

### Requirement: The sort reads by the run's own reading

The agent SHALL read the unmoved signals with `millpond signals --unmoved --take`, and with `--pressed-at` where its brief gives the time of the press. It SHALL sort only what `signals` lists, and SHALL say in its last words each sentence that `untaken`, `next` and `behind` give.

#### Scenario: Words that could not be taken

- **WHEN** the reading gives one signal, and names one capture in `untaken`
- **THEN** the agent's file moves the one signal, and its last words give the capture's sentence

### Requirement: The sort asks as every agent asks

The agent's instructions SHALL hold the text on how to ask that the kinds of Boomdrive's tools share, word for word. They SHALL leave out its lines on `flume needs`, on `advice` and on `view`, which a sort does not use, and each part whose fields the form of a question of curation does not hold. No other line of the instructions SHALL say one of its lines in other words (`a-question-has-one-form-in-each-store-and-on-each-page`).

#### Scenario: A question with a reason above it

- **WHEN** a question does not explain itself
- **THEN** its `text` gives why in one or two short sentences, and its last line is the question, of 15 words at the most, with a question mark

### Requirement: The sort asks through its file alone

The agent SHALL ask for each missing fact in `questions` of the elaboration or the chore, in the form that `millpond curate` takes (curation, "A part says how a person answers it"): `one`, `several`, `number` or `words`, with a `draft` or `suggestions` where it found what may be the answer. It SHALL write no question into a brief, and SHALL give no `advice`, no `view` and no `writes`.

#### Scenario: An address that is missing

- **WHEN** the words are `Visitors can reach the shop by email`, and neither the repository, Boom nor the web gives the address
- **THEN** the elaboration is a `ruling` with one question in words, which takes an `email`

#### Scenario: A count that is missing

- **WHEN** the words are `The shop keeps an order for some days`
- **THEN** the question's `answer` is `number`, with its `unit`, its ends and where it starts

#### Scenario: Each example is a file that millpond takes

- **WHEN** Millpond's reader of a sort's file reads each example of the plugin's tests, which show each way to answer
- **THEN** it refuses none of them

### Requirement: The sort asks three questions at the most

The agent SHALL give at most three questions for one elaboration or chore, one that waits on another's answer among them, and an empty list where nothing is missing. Where more than three facts are missing, the work SHALL be `research`.

#### Scenario: Four facts are missing

- **WHEN** the words leave four facts open that only the person has
- **THEN** the elaboration is a `research`, and its `questions` holds three parts at the most

#### Scenario: Nothing is missing

- **WHEN** the words are `The shop has one page with its name and one line`
- **THEN** the elaboration is a `ruling`, and its `questions` is empty

### Requirement: The sort asks whether to do a thing with a yes and a no

Where the words ask whether to do a thing, or whether to change a rule, the first question SHALL have the `answer` `one` and exactly two options, `yes` and `no`, each saying in its `detail` what then holds for the product. A question that only a yes needs SHALL wait on it by `only_if`.

#### Scenario: A rule that the words argue with

- **WHEN** the words are `Should the shop take orders by phone?`, and an accepted claim says that the shop takes orders on its page alone
- **THEN** the first question has what holds today on a line above it and offers `yes` and `no`, and the question for the number waits on `yes`

### Requirement: The sort offers each side of notes that disagree

Where notes ask for opposite things, the agent SHALL ask one question that offers each side as an option, in the order in which they were said, with where and when in its `detail`. It SHALL pick no side, SHALL not say which is better, and SHALL not mark the question `optional` (`two-notes-that-disagree-are-one-question-that-picks-one`).

#### Scenario: Two notes that disagree

- **WHEN** one signal says `Take orders by phone`, and a later one says `Take no orders by phone`
- **THEN** one elaboration covers both, and its question offers the two sides in that order, with no word on which to pick

### Requirement: The kind's program hands the file to curate

The program of `millpond/curate` SHALL hand the agent's file to `millpond curate`, with the drive that the launch's parameters name and the place as the run, and SHALL check nothing of the file itself. It SHALL send the first refused file back to the agent, with millpond's words. It SHALL end the sort at the second refusal, or where the host has no millpond.

#### Scenario: A file that millpond takes

- **WHEN** the agent wrote its file, and `millpond curate` exits 0 on it
- **THEN** the program exits 4, and the sort ends

#### Scenario: A file refused twice

- **WHEN** `millpond curate` refuses the agent's first file and its second
- **THEN** the program exits 3 at the first, with the file set aside as `refused.json`, and 5 at the second, and the sort ends

#### Scenario: No millpond on the host

- **WHEN** the host has no millpond on its PATH
- **THEN** the program says so and exits 5
