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
`MILLPOND_DRIVE` names, else `local`, an empty value passed over, and
SHALL refuse, naming it, a drive that is not letters, digits, `-` and
`_`, before it reads or writes anything.

#### Scenario: The drive from the environment

- **WHEN** `MILLPOND_DRIVE` is `7c9e6679-7425-40de-944b-e07fc1f90ae7` and a command names no drive
- **THEN** it reads and writes the store `millpond_7c9e6679-7425-40de-944b-e07fc1f90ae7`

#### Scenario: A drive of no drive's form

- **WHEN** a command names `--drive 'my drive'`
- **THEN** it is refused naming `my drive`, and no store is opened

### Requirement: The store syncs while an account's host.toml names its drive

The store SHALL have the cloud's backend where an account's `host.toml`
names its drive, the first account in the order of its folder's name under
`$XDG_CONFIG_HOME/flume/accounts/`, else `~/.config/flume/accounts/`,
whose file reads and names it; it SHALL have no backend for the drive
`local` or a drive no account names (`a-store-syncs-with-its-object-while-host-toml-names-its-drive`).

#### Scenario: No account names the drive

- **WHEN** no account's `host.toml` names the drive a command reaches
- **THEN** status says the store has no backend, and no command opens a connection

#### Scenario: An account names the drive and the cloud does not answer

- **WHEN** an account's `host.toml` names the drive and its cloud does not answer
- **THEN** status names the store's backend, says it is not connected, and gives the count of events waiting on the host's copy

### Requirement: The store's events are one schema in millpond's repository

The store's events SHALL be `schema/` of millpond's repository, one
folder for each version, closed JSON Schema in weir's form: version 1,
`CaptureTaken`, `CapturesImported`, `ItemClosed`, `ItemSent`,
`SendLanded` and `SettingsSet`, and version 2, `SendRead`; each with its
one permission and each integer at most 2^53 − 1. The Rust that reads
and writes them SHALL be what weir's generator writes from that schema
(`each-stores-events-have-one-schema-and-one-generator`).

#### Scenario: A schema changed and its Rust not

- **WHEN** a property is added to `schema/v1/ItemSent.schema.json` and its Rust is not written again
- **THEN** `moon run millpond:schema-generated` fails naming the generated file that differs

#### Scenario: A send read written as its schema says

- **WHEN** a tick on a host whose store speaks version 2 reads a send of Boom's
- **THEN** the store holds a `v2.SendRead` naming the send's entry, its person, the host, the time, the keys taken and the notes left, which `schema/v2/SendRead.schema.json` holds to its form

### Requirement: Each write is one event formed at the head of the host's copy

Each write SHALL be formed by weir's operation from the inbox read at
the head of the host's copy, checked there, and committed as one event,
all or nothing, carrying the records weir formed, in weir's text, each
by its place under `inbox/`: the records added after the place's text
where weir appends there, and the place's whole text elsewhere (4, 81,
82).

#### Scenario: A capture's event

- **WHEN** the release `release/github/boomdrivedev/sluice/0.97.0` is landed with no rule matching it
- **THEN** the store holds one `CaptureTaken` naming that key and the host, carrying its `capture.rec` and its `signals.rec`, and no other event

### Requirement: The inbox is read in the store's order

millpond SHALL read the inbox by laying each event's records in the
store's order, each place's text the records laid there, and reading the
whole by weir's read; where weir's read refuses what was laid, the
command SHALL refuse naming the place and why (80, 82; 1, 5).

#### Scenario: Read back as written

- **WHEN** a release is landed and `millpond items` and `millpond status` are asked
- **THEN** each answers from the inbox read from the store, status counting the release's signal unmoved

### Requirement: An event the inbox before it settles is passed over

The read SHALL pass over, laying none of its records: a capture whose
key the inbox holds before it; an import any of whose keys it holds; a
close of an item closed before it; a send of an item that holds a send;
a landing of a send that holds a landing; a `SendRead` whose entry is
at or before the greatest entry of a `SendRead` before it. Status SHALL
list each event passed over with its event, what it names and why (4,
9, 115).

#### Scenario: One key taken on two hosts

- **WHEN** the store holds two `CaptureTaken` of `release/github/boomdrivedev/sluice/0.97.0`, from the hosts `deneb` and `vega`, `deneb`'s first in the store's order
- **THEN** the inbox holds `deneb`'s capture alone, and status lists `vega`'s event as passed over, its key held

#### Scenario: One send read on two hosts

- **WHEN** the store holds two `SendRead` of the entry 42, from the hosts `deneb` and `vega`, `deneb`'s first in the store's order, each after the `CaptureTaken` of the same note
- **THEN** the inbox holds `deneb`'s capture alone, the position is 42, and status lists `vega`'s two events as passed over, its key held and its send read

### Requirement: A command holds the store only while it reads or writes it

A command SHALL open the drive's store only to read or write it, and
shut it before an adapter runs, flume launches a place or sluice
answers; while another process holds the store it SHALL wait for it up
to 30 seconds, then refuse naming the store (104; 4).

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
have.

#### Scenario: A landing while the cloud does not answer

- **WHEN** a release is landed to a drive an account's `host.toml` names, whose cloud does not answer
- **THEN** the report takes the release once the wait of 30 seconds ends, and status counts one event waiting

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
`v2.SendRead`, all or nothing, each capture formed at the head of the
host's copy with the captures before it in that commit laid on it.

#### Scenario: A send of two notes taken

- **WHEN** a tick on a host whose store speaks version 2 reads a send naming two notes whose `elaboration` is null
- **THEN** one commit adds two `v1.CaptureTaken`, one for each note, then one `v2.SendRead` naming both keys

### Requirement: A store speaks only the versions the cloud's pin marks spoken

millpond SHALL open each store speaking the versions it lists as
spoken, each one that boomdrive-cloud's pin of millpond on main marks
spoken, and no other. weir SHALL refuse a commit holding an event of
another version, naming the store, the event and its version, and the
store SHALL hold nothing of that commit
(`each-tool-offers-only-schema-versions-the-cloud-speaks`,
`a-tools-store-schema-is-spoken-once-the-clouds-pin-on-main-marks-it`).

#### Scenario: A commit of a version the store does not speak

- **WHEN** a store that speaks version 1 alone is given a `v1.SettingsSet` and a `v2.SendRead` in one commit
- **THEN** the commit is refused naming `millpond_local`, `v2.SendRead` and version 2, and the store holds neither
