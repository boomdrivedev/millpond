## RENAMED Requirements

- FROM: `### Requirement: The store's events are one schema in millpond's repository`
- TO: `### Requirement: The store's events are the published schema millpond pins`

- FROM: `### Requirement: A store speaks only the versions the cloud's pin marks spoken`
- TO: `### Requirement: A store speaks only the versions it lists, each marked stable`

## MODIFIED Requirements

### Requirement: The store syncs while an account's host.toml names its drive

The store SHALL have the cloud's backend where an account's `host.toml`
names its drive, the first account in the order of its folder's name
under `$XDG_CONFIG_HOME/flume/accounts/`, else
`~/.config/flume/accounts/`, whose file reads and names it, and that
file lists `millpond` among the drive's stores; it SHALL have no backend
otherwise, nor for the drive `local` (`a-store-syncs-with-its-object-while-host-toml-names-its-drive`).

#### Scenario: No account names the drive

- **WHEN** no account's `host.toml` names the drive a command reaches
- **THEN** status says the store has no backend, and no command opens a connection

#### Scenario: An account names the drive and the cloud does not answer

- **WHEN** an account's `host.toml` names the drive and lists `millpond` among its stores, and its cloud does not answer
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

- **WHEN** the devenv shell pins `boomdrivedev/schemas` at `ac3cdcf11df06eff7eb14e14e7c8a3bf4425d736`
- **THEN** `moon run millpond:schema-generated` passes, the generated Rust holds versions 1, 2, 3, 4 and 5, and version 5's events are `v5.CaptureTaken` and `v5.CaptureOffered`

#### Scenario: A schema changed and its Rust not

- **WHEN** the pin moves to a commit whose `stores/millpond/` differs, and the Rust is not written again
- **THEN** `moon run millpond:schema-generated` fails naming the generated file that differs

#### Scenario: A schema folder of millpond's own

- **WHEN** the tree is read
- **THEN** it holds no `schema/` folder, and no JSON Schema of the store's events

#### Scenario: A send read written as its schema says

- **WHEN** a tick on a host whose store speaks version 2 reads a send of Boom's
- **THEN** the store holds a `v2.SendRead` naming the send's entry, its person, the host, the time, the keys taken and the notes left, which the pinned copy's `v2/SendRead.schema.json` holds to its form

### Requirement: Each write is one event formed at the head of the host's copy

Each write SHALL be formed by weir's operation from the inbox read at
the head of the host's copy, checked there, and committed as one event,
all or nothing, carrying the records weir formed, in weir's text, each
by its place under `inbox/`: the records added after the place's text
where weir appends there, and the place's whole text elsewhere (4, 81,
82).

#### Scenario: A capture's event

- **WHEN** the release `release/github/boomdrivedev/sluice/0.97.0` is landed with no rule matching it
- **THEN** the store holds one `v5.CaptureTaken` naming that key and the host, carrying its `capture.rec`, whose `format` is `weir-capture/2`, and its `signals.rec`, and no other event

### Requirement: A send of Boom's read is one commit of its events

A send of Boom's read SHALL be one commit of its notes' events and its
`v2.SendRead`, all or nothing, each capture formed at the head of the
host's copy with the captures before it in that commit laid on it.

#### Scenario: A send of two notes taken

- **WHEN** a tick on a host whose store speaks version 2 reads a send naming two notes whose `elaboration` is null
- **THEN** one commit adds two `v5.CaptureTaken`, one for each note, then one `v2.SendRead` naming both keys

### Requirement: A store speaks only the versions it lists, each marked stable

millpond SHALL open each store speaking the versions it lists as
spoken, versions 1 and 5, each one that the pinned copy's `marks.json`
marks stable, and no other. weir SHALL refuse a commit holding an event
of another version, naming the store, the event and its version, and
the store SHALL hold nothing of that commit
(`each-tool-offers-only-schema-versions-the-cloud-speaks`).

#### Scenario: A commit of a version the store does not speak

- **WHEN** a store that speaks versions 1 and 5 is given a `v1.SettingsSet` and a `v2.SendRead` in one commit
- **THEN** the commit is refused naming `millpond_local`, `v2.SendRead` and version 2, and the store holds neither

#### Scenario: The versions a build speaks

- **WHEN** a build of millpond opens a store
- **THEN** it speaks versions 1 and 5, and the pinned copy's `marks.json` marks each of them stable

## ADDED Requirements

### Requirement: A capture is taken as version 5 with its wait and its answer

Each take SHALL be committed as one `v5.CaptureTaken`: its key, the host,
when, the adapter that offered it or none for the intake, its rule's
join, the rule's wait that the take handed, the wait that the capture
answers, and its records, the capture's record `weir-capture/2`. Each of
the join, the wait and the answer SHALL be null where the take holds
none. millpond SHALL write no `v1.CaptureTaken` (13, 127;
`a-rules-soak-waits-as-a-row-in-millpond`).

#### Scenario: A take with no rule

- **WHEN** the intake lands `release/github/boomdrivedev/sluice/0.97.0` with no policy
- **THEN** its `v5.CaptureTaken` has no adapter, its `join`, `wait` and `answers` are null, and the store holds no `v1.CaptureTaken`

#### Scenario: A take whose rule joins

- **WHEN** a run of the adapter `releases` lands a release that the rule `family` matches
- **THEN** its `v5.CaptureTaken` names the adapter `releases` and the join of `<key>#1` into the rule's item by `family`, and its `wait` and `answers` are null

#### Scenario: A take whose rule waits

- **WHEN** the rule `point-releases` waits on `release/npm/zod/3.23.10#1` until `2026-12-15T09:00:00Z`
- **THEN** the capture's `v5.CaptureTaken` names that wait, its `join` and `answers` are null, and its records hold no move

#### Scenario: A take that answers a wait

- **WHEN** the capture `release/npm/zod/3.23.10/point-releases/20261214T090000Z` answers the wait of `point-releases` on `release/npm/zod/3.23.10#1`, and the rule's match now holds
- **THEN** its `v5.CaptureTaken` answers that rule and that signal, joins `release/npm/zod/3.23.10#1` into the rule's item, and its `capture.rec` names `wait_rule` and `wait_signal`

### Requirement: The read lays no capture of an earlier version or format

The read SHALL pass over each `v1.CaptureTaken`, laying none of its
records, and status SHALL list it as passed over, why `millpond reads no
such event`. A record of `weir-capture/1` that another event lays SHALL be
refused by weir's read, and the command SHALL refuse naming its place
(5; `until-an-outside-account-holds-data-each-tool-reads-only-the-newest-format`).

#### Scenario: A store that holds a take of version 1

- **WHEN** the store holds a `v1.CaptureTaken` of `release/github/boomdrivedev/sluice/0.96.0`, then a `v5.CaptureTaken` of `release/github/boomdrivedev/sluice/0.97.0`
- **THEN** the inbox holds the capture of `0.97.0` alone, and status lists the `v1.CaptureTaken` as passed over, why `millpond reads no such event`

#### Scenario: An import of a record of weir-capture/1

- **WHEN** the store holds a `v1.CapturesImported` whose `capture.rec` names `weir-capture/1`, and `millpond status` is asked
- **THEN** status is refused naming the place of that `capture.rec` and `weir-capture/1`
