# note-intake Specification

## Purpose
How millpond takes the notes a person sends through Boom that no
elaboration made: each tick reads Boom's sends after millpond's
position for the drive, takes each such note as a capture whose own
signal is the note, leaves each other note to flume, and moves its
position in the same commit
(`the-person-sends-the-notes-written-outside-a-round-in-one-act`,
`a-note-on-a-narrative-reopens-the-elaboration-that-made-it`).

## Requirements

### Requirement: A tick reads Boom's sends after millpond's position

Each tick, on any host, SHALL ask `boom --drive <drive> sends --after
<position> --json`, `boom` the program `MILLPOND_BOOM` names, else the
one on `PATH`, the drive the tick's and the position millpond's for it,
0 where it has none. The position SHALL be the greatest entry of a send
read, and no `head` of boom's answer SHALL move it. The tick SHALL hold no
store while boom answers (`a-reader-keeps-its-own-position`; 104).

#### Scenario: A first tick asks from the start

- **WHEN** a drive's store holds no `SendRead`, and `millpond tick --drive local` runs with a fake boom
- **THEN** the fake boom is asked `--drive local sends --after 0 --json`

#### Scenario: A later tick asks after the position

- **WHEN** the drive's store holds a `SendRead` of the entry 41, and a tick runs
- **THEN** the fake boom is asked `sends --after 41`

#### Scenario: A head before the position

- **WHEN** the position is 42, boom answers the `head` 41 and no send, and at the next tick the `head` 43 and the send of the entry 43
- **THEN** the first tick writes nothing and gives the position 42, both ticks ask `sends --after 42`, and the send of the entry 43 is read once, a note of it that the inbox holds not taken again

### Requirement: A note no elaboration made is taken as a capture

Each note of a send whose `elaboration` is null SHALL be taken as one
capture: key `note/<claim>/<note>`, source `note`, event time the
send's time, its own excerpt the note's words whole, kind `ask`,
asserted by the note's person, its subjects `note` and the claim, and
arguing with `<claim>@<version>`. It SHALL be taken as the intake takes
any capture, a rule's move among it (9, 17, 18, 34, 127).

#### Scenario: A note on a design moved from a file

- **WHEN** a send of the entry 42 by `chuck` names the note `3f0c2a9b71de` on paragraph 2 of `capture-design@5d1e09a2b3c4`, whose `elaboration` is null, and a tick reads it
- **THEN** the inbox holds the capture `note/capture-design/3f0c2a9b71de` of the source `note`, and its one signal, unmoved, holds the note's words, asserted by `chuck`, arguing with `capture-design@5d1e09a2b3c4`

#### Scenario: The selected words name the signal's position

- **WHEN** a taken note holds the selected words `one worktree` in paragraph 3
- **THEN** its signal's position is `paragraph 3, "one worktree"`

### Requirement: A taken note's raw material is banked

A taken note's raw material SHALL be the note as Boom's answer gave it,
with its send's entry, person and time, whole, as `note.json`, banked on
the host that took it under the capture's key before its commit (14 to
16; C.3).

#### Scenario: The note banked

- **WHEN** a tick takes the note `3f0c2a9b71de` on `capture-design`
- **THEN** the host's bank for the drive holds `note/capture-design/3f0c2a9b71de/note.json` naming the send's entry and the note's words, and the capture's event holds no words of it but its excerpt

### Requirement: A note an elaboration made is left to flume

A note whose `elaboration` names one SHALL be taken by no capture, and
the send's `SendRead` SHALL name it as left
(`an-elaboration-is-a-flume-kind-that-proposes-claims-to-boom`,
`flume-launches-an-elaboration-again-for-the-notes-sent-on-its-work`).

#### Scenario: A send of two notes

- **WHEN** a send names one note whose `elaboration` is `elaboration:millpond/design--intake` and one whose `elaboration` is null, and a tick reads it
- **THEN** the inbox holds one capture, of the second note, and the send's `SendRead` names the first note as left

### Requirement: Each send is one commit with its position

Where millpond lists `v1.SendRead` as spoken, each send SHALL be read,
the oldest first, as one commit of the drive's store, all or nothing: a
`CaptureTaken` for each note it takes, then one `SendRead` naming the
send's entry, its person, the host, the time, the keys taken and the
notes left. Where the head's position is at or after the send's entry,
it SHALL write nothing (`a-reader-keeps-its-own-position`; 4, 82).

#### Scenario: A send of notes all left

- **WHEN** a tick reads a send of the entry 57 whose every note names an elaboration
- **THEN** the store holds one new `SendRead` of the entry 57 with no key, and a later tick asks `sends --after 57`

#### Scenario: The same send read on two hosts

- **WHEN** the host `deneb` read the send of the entry 42, and a tick on `vega` reads its store's copy at that head and is answered the same send
- **THEN** `vega` writes nothing for it

#### Scenario: A note refused stops its send

- **WHEN** weir refuses the capture of a note of a send
- **THEN** nothing of that send is committed, the position stays before it, and the tick's errors name the note and why

### Requirement: A send not read leaves the position where it was

Where boom is not found, the tick SHALL read no send and say so; where
boom fails, refuses the position, or answers what is not
`boom-sends/1`, the tick SHALL name it in its errors in boom's words.
Neither SHALL write anything or move the position.

#### Scenario: No boom on the host

- **WHEN** `MILLPOND_BOOM` names no program and `PATH` holds no `boom`, and a tick runs
- **THEN** the tick's answer says it read no send because this host has no boom, its errors name none, and the store holds no new event

#### Scenario: A position past the host's copy of Boom

- **WHEN** the fake boom refuses `--after 90` as after the log's last entry, and a tick runs
- **THEN** the tick's errors give boom's words, and the store holds no new event

### Requirement: A send waits while millpond does not speak a send's read

Where the events that millpond lists as spoken do not name `v1.SendRead`,
weir SHALL refuse each send's commit at it. The tick's errors SHALL name the
send and weir's words, which name the store and the event; nothing of the
send SHALL be committed or stay banked, and the position SHALL stay, so the
next tick asks after it again
(`each-tool-offers-only-schema-versions-the-cloud-speaks`).

#### Scenario: A send while millpond does not speak a send's read

- **WHEN** millpond does not list `v1.SendRead` as spoken, and a tick is answered the send of the entry 42 holding a note whose `elaboration` is null
- **THEN** the tick's errors name the send of the entry 42, `millpond_local` and `v1.SendRead`; its `notes` give no send read and the position 0; the store holds no event, no `v1.CaptureTaken` of the note among them; the host's bank holds nothing under the note's key; and the next tick asks `sends --after 0`
