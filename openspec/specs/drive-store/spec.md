# drive-store Specification

## Purpose
millpond's store for a drive, the inbox store's one profile (B.2): where
each drive's inbox and settings are kept as events, how a command reaches
and syncs the store, how each write becomes one event, and how the inbox
and its settings are read back in the store's order.

## Requirements

### Requirement: Each drive's inbox is millpond's store for the drive

millpond SHALL keep each drive's inbox, its captures, signals, moves,
items, briefs and sends, and its settings, as events of the store
`millpond_<drive>`, kept in `stores/millpond_<drive>/` of millpond's
state folder, `$XDG_STATE_HOME/millpond`, else `~/.local/state/millpond`,
and never on a branch, in a file of its own or in a database of its own
(80, 82; `every-tools-records-for-a-drive-are-its-livestore-store`).

#### Scenario: The local drive's store

- **WHEN** a release is landed on a host with `XDG_STATE_HOME` set, naming no drive
- **THEN** `$XDG_STATE_HOME/millpond/stores/millpond_local/` holds millpond's store, and `millpond status` names the drive `local` and the store `millpond_local`

### Requirement: A command names its drive

Each command SHALL reach the drive `--drive` names, else the one
`MILLPOND_DRIVE` names, else `local`, an empty value passed over. Each
command but `status`, `items`, `signals`, `curate`, `updates` without
`--take` and `settings` without
`--set` SHALL refuse, naming it, a drive that is not letters, digits, `-` and `_`,
before it reads or writes anything.

#### Scenario: The drive from the environment

- **WHEN** `MILLPOND_DRIVE` is `7c9e6679-7425-40de-944b-e07fc1f90ae7` and `millpond land` names no drive
- **THEN** it reads and writes the store `millpond_7c9e6679-7425-40de-944b-e07fc1f90ae7`

#### Scenario: A drive of no drive's form

- **WHEN** `millpond land --drive 'my drive'` is asked
- **THEN** it is refused naming `my drive`, and no store is opened

#### Scenario: The updates of a drive asked by its name

- **WHEN** the host's own `host.toml` lists the drive `d1` named `Boomdrive Ops`, and `millpond updates --drive 'Boomdrive Ops'` is asked, and then the same with `--take '~/Code/web'`
- **THEN** the first answers for the drive `d1`, and the second is refused naming `Boomdrive Ops`

### Requirement: The store syncs while an account's host.toml names its drive

The store SHALL have the cloud's backend where an account's `host.toml`
names its drive, the first account in the order of its folder's name
under `$XDG_CONFIG_HOME/flume/accounts/`, else
`~/.config/flume/accounts/`, whose file reads and names it, and that
file lists `millpond` among the drive's stores; it SHALL have no backend
otherwise, nor for the drive `local` (`a-store-syncs-with-its-object-while-host-toml-names-its-drive`).

#### Scenario: No account names the drive

- **WHEN** the host keeps the store of a drive that no account's `host.toml` names, and a command reaches that drive
- **THEN** status says the store has no backend, and no command opens a connection

#### Scenario: An account names the drive and the cloud does not answer

- **WHEN** an account's `host.toml` names the drive and lists `millpond` among its stores, the host keeps the drive's store, and the cloud does not answer
- **THEN** status names the store's backend, says it is not connected, and gives the count of events waiting on the host's copy

#### Scenario: An account names the drive and lists no store of millpond's

- **WHEN** an account's `host.toml` names the drive and lists the stores `flume` and `sluice` for it
- **THEN** status says the store has no backend, and no command opens a connection

### Requirement: The store's events are the published schema millpond pins

The store's events SHALL be `stores/millpond/` of the copy of
`boomdrivedev/schemas` that millpond's devenv shell pins, closed JSON
Schema in weir's form, one folder for each version with `marks.json`
beside them; the repository SHALL hold no schema folder of its own. The
Rust that reads and writes them SHALL be what weir's generator writes
from that copy
(`a-tool-builds-each-schema-only-from-its-pinned-set`,
`each-stores-events-have-one-schema-and-one-generator`).

#### Scenario: The pinned copy and its Rust

- **WHEN** the devenv shell pins a commit of `boomdrivedev/schemas` that holds version 1 of millpond's store, its one version
- **THEN** `moon run millpond:schema-generated` passes, and the generated Rust holds version 1 alone, its seventeen events each once

#### Scenario: A schema changed and its Rust not

- **WHEN** the pin moves to a commit whose `stores/millpond/` differs, and the Rust is not written again
- **THEN** `moon run millpond:schema-generated` fails naming the generated file that differs

#### Scenario: A schema folder of millpond's own

- **WHEN** the tree is read
- **THEN** it holds no `schema/` folder, and no JSON Schema of the store's events

#### Scenario: A send read written as its schema says

- **WHEN** a tick on a host whose store speaks `v1.SendRead` reads a send of Boom's
- **THEN** the store holds a `v1.SendRead` naming the send's entry, its person, the host, the time, the keys taken and the notes left, which the pinned copy's `v1/SendRead.schema.json` holds to its form

### Requirement: main pins only a set that marks millpond's store stable

The task `millpond:schema-stable` SHALL fail while the `marks.json` of
`stores/millpond/` in the pinned copy marks a version other than stable,
naming each such version and its mark. The gate of `main` SHALL require
it, and no bolt's gate SHALL
(`each-tool-offers-only-schema-versions-the-cloud-speaks`).

#### Scenario: A beta version pinned

- **WHEN** the pinned copy's `marks.json` marks version 1 of millpond's store beta
- **THEN** `moon run millpond:schema-stable` fails saying that version 1 is beta, and a bolt's gate asks for no such run

#### Scenario: Every version stable

- **WHEN** the pinned copy's `marks.json` marks each version of millpond's store stable
- **THEN** `moon run millpond:schema-stable` passes

#### Scenario: No outside account holds data yet

- **WHEN** no account outside the makers' own holds data in Boomdrive
- **THEN** the gate of `main` holds `millpond:schema-stable` as a comment that says so and what brings it back, and `main` may pin a beta set (`until-an-outside-account-holds-data-each-tool-reads-only-the-newest-format`)

### Requirement: Each write is one event formed at the head of the host's copy

Each write SHALL be formed by weir's operation from the inbox read at
the head of the host's copy, checked there, and committed as one event,
all or nothing, carrying the records weir formed, in weir's text, each
by its place under `inbox/`: the records added after the place's text
where weir appends there, and the place's whole text elsewhere (4, 81,
82).

#### Scenario: A capture's event

- **WHEN** the release `release/github/boomdrivedev/sluice/0.97.0` is landed with no rule matching it
- **THEN** the store holds one `v1.CaptureTaken` naming that key and the host, carrying its `capture.rec`, whose `format` is `weir-capture/2`, and its `signals.rec`, and no other event

### Requirement: The inbox is read in the store's order

millpond SHALL read the inbox by laying each event's records in the
store's order, each place's text the records laid there, and reading the
whole by weir's read; where weir's read refuses what was laid, the
command SHALL refuse naming the place and why (80, 82; 1, 5).

#### Scenario: Read back as written

- **WHEN** a release is landed and `millpond items` and `millpond status` are asked
- **THEN** each answers from the inbox read from the store, status counting the release's signal unmoved

### Requirement: An event the inbox before it settles is passed over

The read SHALL pass over, laying none of its records: a capture whose key
the inbox holds before it; an import any of whose keys it holds; a close of
an item closed before it; a send of an item that holds a send to the same
repository; a landing of a send that holds one or that the item does not
hold; a `SendRead` at or before the greatest entry read; or a passed batch
whose name is held, or one of whose signals is moved or not held. Status
SHALL list each with what it names and why (4, 9, 115).

#### Scenario: One key taken on two hosts

- **WHEN** the store holds two `CaptureTaken` of `release/github/boomdrivedev/sluice/0.97.0`, from the hosts `deneb` and `vega`, `deneb`'s first in the store's order
- **THEN** the inbox holds `deneb`'s capture alone, and status lists `vega`'s event as passed over, its key held

#### Scenario: One send read on two hosts

- **WHEN** the store holds two `SendRead` of the entry 42, from the hosts `deneb` and `vega`, `deneb`'s first in the store's order, each after the `CaptureTaken` of the same note
- **THEN** the inbox holds `deneb`'s capture alone, the position is 42, and status lists `vega`'s two events as passed over, its key held and its send read

#### Scenario: One item sent to two repositories, and to one of them again

- **WHEN** the store holds three `WindowSent` of one item, to `acme/web`, to `acme/api` and to `acme/web` again
- **THEN** the item holds the first two sends, and status lists the third as passed over, the item holding a send to `acme/web`

#### Scenario: Two batches that move one signal

- **WHEN** the store holds a `v1.BatchPassed` from `altair` that moves the signal `palette/dlv-3f9c2a7e5b1d4c8a9e0f6b2d7a4c1e85#1`, then one of another name from `vega` that moves the same signal and a second one
- **THEN** the inbox holds `altair`'s batch alone, the second signal is unmoved, and status lists `vega`'s event as passed over, naming its batch and the signal that has a standing move

### Requirement: A take's second move of a signal is passed over

Where a take's records move a signal that holds a standing move, the read
SHALL pass over that move and lay the rest of the take, and status SHALL
list the move with the signal and why
(`no-event-in-a-stores-log-stops-the-stores-tables`).

#### Scenario: An act on a signal that a batch moved

- **WHEN** the store holds a `v1.BatchPassed` from `deneb` that moves the signal of a line of updates, then a `v1.CaptureTaken` from `vega` that answers that signal and its own
- **THEN** the inbox reads, the batch's move stands, `vega`'s capture is held and its own signal answered, and status lists the move of the line's signal as passed over

### Requirement: A store that an earlier millpond wrote starts over

millpond SHALL read one form of each event. A command that opens a store
holding an event of a name that this millpond does not know, or of another
form than its own, SHALL refuse, naming the event and saying in one sentence
what the person does. millpond SHALL move and empty no store by itself
(`until-an-outside-account-holds-data-each-tool-reads-only-the-newest-format`,
`each-event-is-critical-unless-its-schema-marks-it-skippable`).

#### Scenario: A store that an earlier millpond left

- **WHEN** the store of `local` holds a take of an earlier millpond, a `v5.CaptureTaken`, and `millpond status` is asked
- **THEN** it exits 1 naming the store's folder and `v5.CaptureTaken`, and says to move that folder to another place, which keeps it as a copy, or, where the cloud keeps the drive, to make a new drive, and to update millpond where a newer one wrote it; the folder stays as it was

#### Scenario: An older form under a name that stands

- **WHEN** the store of `local` holds a `v1.SendLanded` with an `item` and no `window`, and `millpond status` is asked
- **THEN** it exits 1 naming the store's folder, `v1.SendLanded` and what to do, and the folder stays as it was

#### Scenario: The folder moved

- **WHEN** the person then moves that folder to another place, and lands a capture
- **THEN** the store holds that capture alone

### Requirement: A write through the program stands on the inbox it was formed on

A commit that a command asks of `millpond host` SHALL name the last event
of the inbox that it was formed on. Where the store holds a later one,
nothing SHALL be written, and the command SHALL read again and form its
write again, for up to 30 seconds, then refuse naming the store. An event
that no read formed names none.

#### Scenario: Another write between a read and its commit

- **WHEN** another write enters the store after a command read it and before the command commits
- **THEN** the command's commit writes nothing, and the command reads the store again and forms its write there

### Requirement: A command asks millpond host, and holds the store itself only where none runs

A command SHALL read and commit on the socket of a running `millpond host`
that holds the drive, and open no store. Where none does, it SHALL open the
store only to read or write it, and shut it before an adapter runs, flume
launches a place or sluice answers; while another process holds the store it
SHALL wait for it up to 30 seconds, then refuse naming the store (104; 4;
`a-millpond-command-opens-its-store-only-to-read-or-write-it`). A signed save
of the settings opens its own copy.

#### Scenario: A landing while the program runs

- **WHEN** `millpond host` holds `d1`, and `millpond land --drive d1` lands a release
- **THEN** the report takes the release, and the command opened no store

#### Scenario: Two landings at once

- **WHEN** one command holds the drive's store, and a second command's take opens it
- **THEN** the second waits, takes its release once the first shuts the store, and the inbox holds both captures

#### Scenario: A store held past the wait

- **WHEN** another process holds the drive's store for longer than 30 seconds
- **THEN** the command is refused naming the store `millpond_<drive>` and that another process holds it

### Requirement: A write waits for its events to reach the cloud

Where the store has a backend, a command that wrote SHALL wait for its
events to reach the cloud, and a tick for every event of the host's copy,
up to 30 seconds, before it shuts the store; an event not pushed by then
SHALL stay on the host's copy, and the command SHALL answer as it would
have. `inbox-settings` says what a signed save of the settings does.

#### Scenario: A landing while the cloud does not answer

- **WHEN** a release is landed to a drive an account's `host.toml` names, whose cloud does not answer
- **THEN** the report takes the release once the wait of 30 seconds ends, and status counts one event waiting

### Requirement: A command that acts on what others wrote reads the store from its source

Where the store has a backend, `tick` and `run` SHALL first wait, up to
30 seconds, until the host's copy holds every event that the store's
object held when the sync connected. Where it does not by then, the
command SHALL fail saying why, with nothing run or taken. A store with
no backend SHALL wait for no pull
(`a-stores-copy-is-read-from-its-source-only-once-it-has-caught-up`).

#### Scenario: A tick on a fresh copy

- **WHEN** the drive's object in the cloud holds an offer, the host keeps no copy of the store yet, and `millpond tick` runs
- **THEN** the tick's `offers` names the offer's key, and the object holds its `v1.CaptureTaken`

#### Scenario: A tick whose first pull does not end

- **WHEN** an account's `host.toml` names the drive, the cloud does not answer the store's pull within 30 seconds, and `millpond tick` runs
- **THEN** it exits 1 saying that the copy of the store `millpond_<drive>` has not caught up with its object, prints no answer, and takes nothing

#### Scenario: A tick of a drive with no cloud

- **WHEN** `millpond tick --drive local` runs
- **THEN** it answers with no wait for a pull

### Requirement: A read never waits for the cloud

`status`, `items`, `signals` without `--take` and `settings` without
`--set` SHALL read the host's copy as it is, with no wait for the cloud
(`a-millpond-command-opens-its-store-only-to-read-or-write-it`).

#### Scenario: A status while the cloud does not answer

- **WHEN** the cloud does not answer, and status is asked of a synced drive whose store the host keeps
- **THEN** it answers at once from the host's copy, and its sync says it is not connected

### Requirement: millpond's position in Boom's sends is read from the store

millpond's position in Boom's sends for a drive SHALL be the greatest
entry of a `SendRead` the read did not pass over, and 0 where the store
holds none; no file, cursor or state of a host SHALL hold it
(`a-reader-keeps-its-own-position`).

#### Scenario: The position after two sends

- **WHEN** a tick reads the sends of the entries 42 and 57
- **THEN** the drive's position is 57, and the next tick asks `sends --after 57`

### Requirement: A send of Boom's read is one commit of its events

A send of Boom's read SHALL be one commit of its notes' events and its
`v1.SendRead`, all or nothing, each capture formed at the head of the
host's copy with the captures before it in that commit laid on it.

#### Scenario: A send of two notes taken

- **WHEN** a tick on a host whose store speaks `v1.SendRead` reads a send naming two notes whose `elaboration` is null
- **THEN** one commit adds two `v1.CaptureTaken`, one for each note, then one `v1.SendRead` naming both keys

### Requirement: A store speaks only the events it lists

millpond SHALL open each store speaking the events it lists by name, those
it writes and the offer, and no other. weir SHALL refuse a commit holding
another event, naming the store and the event, and the store SHALL hold
nothing of that commit
(`each-tool-offers-only-schema-versions-the-cloud-speaks`).

#### Scenario: A commit of an event the store does not speak

- **WHEN** a store is given a `v1.SettingsSet` and a `v1.SendRead` in one commit
- **THEN** the commit is refused naming `millpond_local` and `v1.SendRead`, and the store holds neither

#### Scenario: The events a build speaks

- **WHEN** a build of millpond opens a store
- **THEN** it speaks `v1.BatchPassed`, `v1.CaptureOffered`, `v1.CaptureTaken`, `v1.CapturesImported`, `v1.SendLanded`, `v1.SettingsSet`, `v1.WindowClosed` and `v1.WindowSent`, and no other

### Requirement: A capture is taken with its wait

Each take SHALL be one `v1.CaptureTaken`, in the one write of the
capture and its own signal: its key, host, time and adapter, its rule's
join, which names the window it joined, the rule's wait that the take
handed, and its records, the capture's record `weir-capture/2`. The join
and the wait SHALL be null where the take holds none, and `answers` SHALL
be null (13, 127; `a-rules-soak-waits-as-a-row-in-millpond`).

#### Scenario: A take with no rule

- **WHEN** the intake lands `release/github/boomdrivedev/sluice/0.97.0` with no policy
- **THEN** its `v1.CaptureTaken` has no adapter, and its `join`, `wait` and `answers` are null

#### Scenario: A take whose rule joins

- **WHEN** a run of the adapter `releases` lands a release that the rule `family` matches
- **THEN** its `v1.CaptureTaken` names the adapter `releases` and the join of `<key>#1` into the rule's window by `family`, and its `wait` and `answers` are null

#### Scenario: A take whose rule waits

- **WHEN** the rule `point-releases` waits on `release/npm/zod/3.23.10#1`, holding at `2026-12-15T09:00:00Z`
- **THEN** one write commits the capture's `v1.CaptureTaken`, which names that wait and carries the capture's record and its own signal and no move, and its `join` and `answers` are null

### Requirement: The read lays what it reads and passes over the rest

The read SHALL pass over an event that carries nothing for it, laying no
record of it, and status SHALL list it as passed over, why `millpond reads
no such event`. A record of `weir-capture/1` that an event lays SHALL be
refused by weir's read, and the command SHALL refuse naming its place
(5; `until-an-outside-account-holds-data-each-tool-reads-only-the-newest-format`).

#### Scenario: A trigger before a take

- **WHEN** the store holds a `v1.TriggerReceived`, then a `v1.CaptureTaken` of `release/github/boomdrivedev/sluice/0.97.0`
- **THEN** the inbox holds that capture, and status lists the `v1.TriggerReceived` as passed over, why `millpond reads no such event`

#### Scenario: An import of a record of weir-capture/1

- **WHEN** the store holds a `v1.CapturesImported` whose `capture.rec` names `weir-capture/1`, and `millpond status` is asked
- **THEN** status is refused naming the place of that `capture.rec` and `weir-capture/1`

### Requirement: The read keeps each offer, which waits until its key is held

The read SHALL take each offer from the store's `offers` table, in the
order of its row's sequence, with its delivery, member, surface,
client, words, mark and time. It SHALL lay no record of a
`v1.CaptureOffered` and pass none over. An offer SHALL wait while its
row names no take; of two offers of one key, only the row's SHALL wait
(`words-the-control-plane-takes-are-offered-to-the-inbox`; 9, 10).

#### Scenario: An offer that no take answers

- **WHEN** the store holds the palette's `v1.CaptureOffered` of `dlv-3f9c2a7e5b1d4c8a9e0f6b2d7a4c1e85` and no other event, and `millpond status` is asked
- **THEN** status gives the offer of `palette/dlv-3f9c2a7e5b1d4c8a9e0f6b2d7a4c1e85` as waiting, and lists no event as passed over

#### Scenario: An offer that a take answers

- **WHEN** the store holds that offer, then a `v1.CaptureTaken` of `palette/dlv-3f9c2a7e5b1d4c8a9e0f6b2d7a4c1e85`
- **THEN** status gives no offer as waiting, and lists no event as passed over

#### Scenario: A take on each of two hosts

- **WHEN** the store holds that offer, then a `v1.CaptureTaken` of its key from `deneb`, then one from `vega`
- **THEN** the inbox holds `deneb`'s capture alone, no offer waits, and status lists `vega`'s event as passed over, its key held

#### Scenario: Two offers of one delivery wait as one

- **WHEN** the store holds two `v1.CaptureOffered` of the delivery `dlv-3f9c2a7e5b1d4c8a9e0f6b2d7a4c1e85` from the palette, then the offer of `dlv-8b2e4d6f0a1c3e5b7d9f2a4c6e8b0d13` from `mcp`, and `millpond status` is asked
- **THEN** status's `offers` gives `palette/dlv-3f9c2a7e5b1d4c8a9e0f6b2d7a4c1e85`, with the first offer's time, then `mcp/dlv-8b2e4d6f0a1c3e5b7d9f2a4c6e8b0d13`

### Requirement: The store keeps each offer in its offers table

millpond's store SHALL keep a LiveStore table `offers`, which its
materializers make from the store's events alone. It SHALL hold one row
for each key, `<surface>/<delivery>`, from the first `v1.CaptureOffered`
of the key in the store's order. The row SHALL hold that offer's
sequence, delivery, member, surface, client, words, mark and time
(`tables-are-livestores-wherever-they-are-read`; 9, 10).

#### Scenario: An offer's row

- **WHEN** the store holds the `v1.CaptureOffered` of `dlv-8b2e4d6f0a1c3e5b7d9f2a4c6e8b0d13` by `member-7f3a` from `mcp`, whose client is `Claude Code`, marked as a new intent, at `2026-12-15T09:05:00Z`, and no other event
- **THEN** `offers` holds one row, keyed `mcp/dlv-8b2e4d6f0a1c3e5b7d9f2a4c6e8b0d13`, of the sequence 1, with that delivery, member, surface, client, words, `new_intent` true and time, and no take

#### Scenario: Two offers of one delivery

- **WHEN** the store holds two `v1.CaptureOffered` of the delivery `dlv-3f9c2a7e5b1d4c8a9e0f6b2d7a4c1e85` from the palette, whose words differ
- **THEN** `offers` holds one row, keyed `palette/dlv-3f9c2a7e5b1d4c8a9e0f6b2d7a4c1e85`, with the first offer's sequence and words

### Requirement: The first take of an offer's key answers its row

The first `v1.CaptureTaken` of an offer's key in the store's order SHALL
answer the offer's row, before or after the offer. The row SHALL name
the key as `taken_as`, the take's host as `taken_by` and its time as
`taken_at`. A later take of the key SHALL leave the row as it is, and a
row that no take answers SHALL name none of the three.

#### Scenario: A take answers the row

- **WHEN** the store holds the offer of `dlv-8b2e4d6f0a1c3e5b7d9f2a4c6e8b0d13` from `mcp`, then a `v1.CaptureTaken` of `mcp/dlv-8b2e4d6f0a1c3e5b7d9f2a4c6e8b0d13` by `deneb` at `2026-12-15T09:10:00Z`
- **THEN** its row's `taken_as` is `mcp/dlv-8b2e4d6f0a1c3e5b7d9f2a4c6e8b0d13`, its `taken_by` is `deneb`, and its `taken_at` is `2026-12-15T09:10:00Z`

#### Scenario: A take on each of two hosts

- **WHEN** the store holds that offer, then `deneb`'s take of its key, then a `v1.CaptureTaken` of the same key by `vega`
- **THEN** its row names `deneb`'s take, and `vega`'s changes nothing of it

#### Scenario: A take before its offer

- **WHEN** the store holds a `v1.CaptureTaken` of `palette/dlv-3f9c2a7e5b1d4c8a9e0f6b2d7a4c1e85` by `deneb`, then the palette's offer of `dlv-3f9c2a7e5b1d4c8a9e0f6b2d7a4c1e85`
- **THEN** the offer's row names `deneb`'s take, and status gives no offer as waiting

### Requirement: millpond names each event as its generated Rust names it

millpond SHALL take the name of each event that it reads, writes or
names as an event's maker from the Rust that weir's generator writes
from the pinned copy, and SHALL spell no event's name. The read SHALL
class each event of that Rust once: one it reads, the offer it takes
from the `offers` table, or one that carries nothing for it, which it
passes over; a test SHALL hold the classes to the Rust's list of names
(`a-reader-names-each-event-by-its-stores-generated-definition`).

#### Scenario: The read's classes of the pinned copy's events

- **WHEN** the crate's tests run on the Rust that weir's generator writes from the pinned copy
- **THEN** the read's classes name each of its seventeen events once: the read takes `v1.CaptureOffered` from the `offers` table, passes over `v1.BatchAnswered`, `v1.BatchApplied`, `v1.BatchProposed`, `v1.BatchWritten`, `v1.CaptureRead`, `v1.CursorMoved`, `v1.TriggerReceived` and `v1.WindowHanded`, why `millpond reads no such event`, and reads each other event

#### Scenario: An event the generated Rust gains

- **WHEN** weir's generator writes the Rust again from a copy that holds an event the read does not class
- **THEN** the crate's tests fail naming that event

#### Scenario: An event the generated Rust no longer holds

- **WHEN** weir's generator writes the Rust again from a copy that no longer holds an event that millpond reads or writes by its name, as when a beta version renames it
- **THEN** `moon run millpond:lint` fails naming that event's type

### Requirement: A read refuses a drive that the host does not keep

`status`, `items`, `signals`, `curate` and `settings` without `--set`
SHALL refuse a drive that has no store on this host and that no
`host.toml` of the host lists, the drive `local` among them. The refusal
SHALL be the same whether or not the text asked is of a drive id's form.
It SHALL give the name asked and list each drive that the host's `host.toml`
files list, by its name and its id, or say that they list none
(`every-tool-takes-its-drive-through-weirs-one-reading-of-host-toml`).

#### Scenario: A status of an unknown name

- **WHEN** an account's `host.toml` lists the drive `d1` named `work`, the host's own lists the drive `d2` with no name, and `millpond status --drive wrok` is asked
- **THEN** it exits 1, and its refusal gives `wrok`, `work` with `d1`, and `d2`

#### Scenario: Each read is refused

- **WHEN** `items`, `signals --unmoved`, `settings` and `curate batch.json --run r1` are each asked with `--drive wrok` on that host
- **THEN** each exits 1 with the same refusal

#### Scenario: An unknown name of no id's form

- **WHEN** the host's own `host.toml` lists the drive `d1` named `Boomdrive Ops`, millpond's state folder does not exist, and `millpond status --drive 'my drive'` is asked
- **THEN** it exits 1, its refusal gives `my drive`, and `Boomdrive Ops` with `d1`, and the state folder still does not exist

#### Scenario: A host that lists no drive

- **WHEN** a host has no `host.toml` and no store, and `millpond status` is asked, naming no drive
- **THEN** it exits 1, and its refusal gives `local` and says that no `host.toml` of the host lists a drive

#### Scenario: A drive with a store that no host.toml lists

- **WHEN** a release was landed to the drive `family`, which no `host.toml` lists, and `millpond status --drive family` is asked
- **THEN** status answers from the store `millpond_family`, counting the release's signal unmoved

### Requirement: A read makes no store and no folder

A read of a drive that has no store on this host SHALL make no store, no
folder and no file, whether it answers or is refused. Where a `host.toml`
of the host lists the drive, the read SHALL answer as for a drive that
holds no event.

#### Scenario: An unknown name leaves the state folder as it was

- **WHEN** a host keeps the store `millpond_local`, and `status`, `items` and `settings` are each asked with `--drive wrok`, which no `host.toml` lists
- **THEN** millpond's state folder holds the same folders and files, with the same bytes, as before

#### Scenario: A host with no state folder

- **WHEN** millpond's state folder does not exist, and `millpond status --drive wrok` is asked
- **THEN** the state folder still does not exist

#### Scenario: A listed drive with no store yet

- **WHEN** an account's `host.toml` lists the drive `d1`, which has no store on this host, and `status`, `items` and `settings` are each asked with `--drive d1`
- **THEN** each answers for the drive `d1`, with no signal, no item and no recorded settings, and millpond's state folder does not exist

#### Scenario: A write makes the store

- **WHEN** a release is landed with `millpond land --drive d3`, and no `host.toml` lists `d3`
- **THEN** the release is taken, and the host keeps the store `millpond_d3`

### Requirement: A read takes a listed drive by its id or its name

A read SHALL take the store that this host keeps of the drive whose id is
the text asked; else the drive that a `host.toml` of the host lists by
that id; else the one that it lists by that name. A text that is not
letters, digits, `-` and `_` SHALL be taken as a name alone, and no path
SHALL be made from it. The answer SHALL name the drive by its id. A name that two listed drives hold SHALL be refused,
naming the id of each.

#### Scenario: A drive asked by its name

- **WHEN** the host's own `host.toml` lists the drive `d1` named `work`, a release was landed with `--drive d1`, and `millpond status --drive work` is asked
- **THEN** status names the drive `d1` and the store `millpond_d1`, and counts the release's signal unmoved

#### Scenario: A drive asked by a name of no id's form

- **WHEN** the host's own `host.toml` lists the drive `d1` named `Boomdrive Ops`, a release was landed with `--drive d1`, and `millpond status --drive 'Boomdrive Ops'` is asked
- **THEN** status names the drive `d1` and the store `millpond_d1`, and counts the release's signal unmoved

#### Scenario: A name from the environment

- **WHEN** `MILLPOND_DRIVE` is `Boomdrive Ops` on that host, and `status`, `items` and `settings` are each asked, naming no drive
- **THEN** each answers for the drive `d1`

#### Scenario: A name of two drives

- **WHEN** the host's `host.toml` files list the drives `d1` and `d2`, each named `work`, and `millpond status --drive work` is asked
- **THEN** it is refused naming `work`, `d1` and `d2`

### Requirement: A host.toml that does not read hides no drive

Where a `host.toml` of the host does not read, a read of a drive with no
store on this host, which no file that reads lists, SHALL be refused
naming that file and why it does not read. A read of any other drive SHALL
answer as it does where every file reads.

#### Scenario: An unknown name beside a broken file

- **WHEN** the account `acc-0`'s `host.toml` is not TOML, and `millpond status --drive wrok` is asked
- **THEN** it is refused naming `wrok` and that file, and no folder is made

#### Scenario: A drive with a store beside a broken file

- **WHEN** the account `acc-0`'s `host.toml` is not TOML, the host keeps the store `millpond_local`, and `millpond status` is asked
- **THEN** status answers from the store `millpond_local`

### Requirement: A landing is laid on the send that its records name

The send of a landing SHALL be the one of its item with the target and the
time that the landing's records name, whatever number the two events give.

#### Scenario: Two sends of one number, each landed

- **WHEN** the store holds two `WindowSent` of one item, both of the number 1, to `acme/api` and to `acme/web`, and then a `SendLanded` of each
- **THEN** each send holds its own landing, and the read passes over none

#### Scenario: A landing of a send that was passed over

- **WHEN** the store holds two `WindowSent` of one item to `acme/web`, from the hosts `deneb` and `vega`, `deneb`'s first in the store's order, and then a `SendLanded` of `vega`'s
- **THEN** the inbox reads, `deneb`'s send is open, and status lists `vega`'s two events as passed over
