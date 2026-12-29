# command-line Specification

## Purpose
millpond's command line, one caller of the core printing what a program
reads as JSON (64, 65): `land`, `run`, `tick`, `status` and `items`; and
`host`, which stays in the foreground and prints a log.

## Requirements

### Requirement: Every answer is JSON

Each command but `host` SHALL print one JSON value on success, and on failure SHALL
print `millpond: <why>` on standard error and exit 1 (64, 65).

#### Scenario: A tick's answer

- **WHEN** `millpond tick` runs
- **THEN** it prints one JSON object naming the drive, the host, the time, the adapters it ran, the offers it took, the landings it wrote, the sends of Boom's it read, the policy, the items it closed and sent, the repositories it passed over, the intents it proposed in Boom, and its errors

#### Scenario: A tick's sends read

- **WHEN** a tick reads the send of the entry 42, taking one note and leaving one to flume
- **THEN** its answer's `notes` gives the entry 42 with the key taken and the note left, and the position 42

#### Scenario: A tick's offers taken

- **WHEN** a tick takes the palette's offer of `dlv-3f9c2a7e5b1d4c8a9e0f6b2d7a4c1e85`
- **THEN** its answer's `offers` gives the key `palette/dlv-3f9c2a7e5b1d4c8a9e0f6b2d7a4c1e85`

### Requirement: Status asks nothing and writes nothing

`millpond status --json` SHALL give, for this host, the drive and its
store; each of the drive's adapters that names this host, with its
cursor and last status; the policy's rules and host, or why it is
refused; the count and oldest event time of unmoved signals by source;
and millpond's position in Boom's sends with the last send read, its
entry, host and time. It SHALL ask no adapter, flume, sluice or boom,
and commit nothing (26, 67).

#### Scenario: An adapter's cursor

- **WHEN** the adapter `releases` completed a run offering the cursor `2026-11-19`
- **THEN** status gives `releases` with the cursor `2026-11-19`

#### Scenario: A drive with no cloud

- **WHEN** status is asked of the drive `local`
- **THEN** it names the drive `local` and the store `millpond_local`, and the store holds no event it did not hold before

#### Scenario: The position in Boom's sends

- **WHEN** a tick on `deneb` read the send of the entry 42, and status is asked with a fake boom that fails if it runs
- **THEN** status gives the position 42 and the send of the entry 42 read by `deneb`, and the fake boom was not run

### Requirement: Items are listed as recorded

`millpond items --json` SHALL list each item that holds signals or was
made from a conclusion, with its rule, priority, who named it and when,
when it closed, whether it is proposed or sent, its signals, weight and
brief, and each send with its outcome, open until one is recorded; it
SHALL ask the merge queue nothing (45, 49, 114, 117).

#### Scenario: A proposed item

- **WHEN** the family's rule has gathered one release
- **THEN** items lists `family-20261119T101000Z`, rule `family`, priority `normal`, state `proposed`, with that release's signal

### Requirement: The binary names its revision

`millpond --version` and `millpond -V` SHALL print `millpond revision
<commit>, built by <rustc -V> for <target>`, the commit the binary was
built from and the build that made it, and SHALL name no version
(a-build-names-its-revision-and-takes-nothing-from-outside-its-tree).

#### Scenario: Asking the version

- **WHEN** a binary is asked its version
- **THEN** it names the revision it was built from and the compiler that built it

#### Scenario: The short flag

- **WHEN** a binary is given `-V`
- **THEN** it prints the line that `--version` prints, and exits 0

#### Scenario: No version in the line

- **WHEN** a binary built from a tree whose manifests name no version is asked its version
- **THEN** its line is `millpond revision <commit>, built by <compiler> for <target>`, and holds neither `0.0.0` nor any other version of millpond

### Requirement: Status says how the store syncs and what the read passed over

`millpond status --json` SHALL give the store's sync: no backend, or the
backend, whether it is connected, the count of events waiting on the
host's copy, and the last error or the cloud's refusal of a push; and
each event the read passed over, with its event, what it names and why.
Where the host keeps no store of the drive yet, the sync SHALL give no
backend and say that.

#### Scenario: The sync of a drive with no cloud

- **WHEN** the host keeps the store of the drive `local`, and status is asked of it
- **THEN** its sync says the store has no backend

#### Scenario: The sync of a drive with no store yet

- **WHEN** an account's `host.toml` lists the drive `d1` with the store `millpond`, the host keeps no store of `d1`, and status is asked of it
- **THEN** its sync gives `backend` null and `said` `this host keeps no store of the drive yet`, and no connection is opened

#### Scenario: A capture passed over

- **WHEN** the store holds a second `CaptureTaken` of a key it holds, from another host
- **THEN** status lists that event as passed over, naming the key and that it is held

### Requirement: Every command takes its drive

`land`, `run`, `tick`, `status`, `items`, `signals`, `curate`, `updates`
and `settings` SHALL each take
`--drive <id>`, and SHALL take neither `--inbox` nor `--branch`;
`tick`, `status`, `items`, `signals`, `curate`, `updates` and `settings` SHALL name
the drive in their answer, and `land` and `run` SHALL print weir's report alone, as they
did.

#### Scenario: A branch named

- **WHEN** `millpond land --inbox ~/inbox.git --branch inbox` is asked
- **THEN** it is refused as a command line clap does not read, naming `--inbox`, and nothing is taken

### Requirement: Status gives each offer that waits

`millpond status --json` SHALL give each offer that waits, the oldest
first in the store's order, with its key, its member, its surface,
whether it marks a new intent, and its time. It SHALL take none of them
(`words-the-control-plane-takes-are-offered-to-the-inbox`).

#### Scenario: An offer that waits

- **WHEN** the store holds the palette's offer of `dlv-3f9c2a7e5b1d4c8a9e0f6b2d7a4c1e85` by `member-7f3a` at `2026-12-15T09:00:00Z`, not marked as a new intent, and status is asked
- **THEN** status's `offers` gives the key `palette/dlv-3f9c2a7e5b1d4c8a9e0f6b2d7a4c1e85`, the member `member-7f3a`, the surface `palette`, `new_intent` false and the time `2026-12-15T09:00:00Z`, and the store holds no event that it did not hold before

#### Scenario: No offer waits

- **WHEN** a tick took that offer, and status is asked
- **THEN** status's `offers` is empty

### Requirement: Items say where a closed item still starts work

For a closed item of a rule that names a place kind, `millpond items --json`
SHALL give `offered_to`, each repository that the item's versions name, and
`owed`, each repository where the item's work is still to start, an update
that waits by `update-limit` among them, by the function that the tick
starts work by. It SHALL give neither for any other item. An item of an
inbox whose items go to a planner SHALL owe none.

#### Scenario: What a closed item still starts

- **WHEN** `lodash` 4.17.21, offered to `acme/web`, `acme/api` and `acme/docs`, is in a closed item of a rule that names no repository, and flume refused `acme/api` alone
- **THEN** items gives `offered_to` as the three and `owed` as `acme/api`

#### Scenario: A repository that the rule leaves out

- **WHEN** the settings then name `acme/web` in that rule, and the policy's host ticks
- **THEN** the tick starts nothing and reports no error, and items gives `offered_to` as the three, no send to `acme/api`, and `owed` as empty

#### Scenario: A closed item that was never sent

- **WHEN** the item closed and no tick started any of its work
- **THEN** items gives `owed` as the three repositories
