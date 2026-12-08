## Context

See proposal.md for why. The design builds on two accepted claims,
`every-tools-records-for-a-drive-are-its-livestore-store@97ca19913d11`
and `a-drive-copies-one-inbox-whole@7c7176736328`, and makes millpond's
store as the family's tools make theirs: boom's, flume's, sluice's and
timber's (`a-tool-opens-its-store-for-a-drive-through-weir-resident`).

What millpond holds today, and where:

| Record | Today | Read by |
|---|---|---|
| Captures, signals, moves, items, briefs, sends | `inbox/` of a shared branch, weir's recutils layout, written by weir's shared-branch write (`store.rs`, `weir-branch`) | every command |
| The settings | `.config/millpond.toml` at the branch's tip | every command |
| Which inboxes a host keeps | `[[inbox]]` of the host's configuration, a repository and a branch | every command |
| A remote inbox's copy | a bare cache under `$XDG_CACHE_HOME/millpond/git/` | every command |
| Raw material | `$XDG_DATA_HOME/millpond/<inbox>/<key>/` | adapters' readers, curation |
| Each adapter's cursor, status and lock | `$XDG_STATE_HOME/millpond/<inbox>/` | run, tick, status |

Every rule of the inbox's records is weir's (section 9). `weir-signals`
reads an inbox whole from any set of paths and texts
(`InboxAt::read`), forms each operation's write as the new text of each
file it adds or replaces (`Write { files }`), and checks a write against
the inbox it was formed on (`InboxAt::check`). A write only adds: it
appends to `moves.rec`, a batch's file and `sends.rec`, writes
`capture.rec`, `signals.rec` and a new `item.rec` once, writes a rule's
`item.rec` again only to add its close, and writes `brief.md` whole
(`a-capture-a-signal-and-a-move-never-change`). None of it reads a
repository: only `weir-branch` does.

The statement's B.2 is the inbox store's contract, read (80) and write
(81), with the guarantee (82) that a write is all or nothing, no two
writes are applied to one version, and the store holds no raw material
and no per-host state. Its one profile, C.2, is a shared branch. This
change gives B.2 a new profile, millpond's store for the drive, in place
of C.2. Clauses 4, 81, 104 and C.2's branch, and C.3's inboxes, give way
to the two sources, which bind the whole system; no clause lands in
blueprints (`new-design-goes-into-boom-not-blueprints`).

How the family's tools open a store, at weir's main
`7660469906bc7b549767a5588cadc6bc7f32cb34`:

- `weir_resident::store::open(Opening::new(state, name, drive, schema, spoken), &tasks, stop)`
  opens `<state>/stores/<name>_<drive>/`, holds `leader.lock` with a try
  that does not block (a second opening is `OpenError::Held`), keeps
  `client-id`, and commits all or none after weir's check of each event:
  its size, its version among the spoken ones and its generated check.
- `opening.attached = Some(Attached { host_toml, tokens })` gives the
  cloud's backend, where that `host.toml` names the drive.
  `OpenStore::health()` answers the sync: connected, the events waiting,
  the last error, the cloud's refusal of a push.
- boom and timber take their drive from `--drive`, else a variable,
  else `local`, and find the account whose `host.toml` names it, the
  first in the order of its folder's name under flume's accounts folder.

## Goals / Non-Goals

**Goals:**

- Every record of a drive's inbox, and its settings, is one event of
  `millpond_<drive>`, and every command reads the inbox from there.
- weir keeps every rule of the records: each write is formed and checked
  by `weir-signals` as before, and the inbox is read by its read.
- millpond on one host with no cloud keeps working as it does, with
  `millpond_local`.

**Non-Goals:**

- Curation's events, the cloud's pin and store class of millpond's
  schema, and the object's check of a pushed event (proposal, Out of
  scope).
- A process that leads millpond's stores (decision 7).
- Reading the branch's records into the store.

## Decisions

### 1. The store `millpond`, through weir's resident

- Name `millpond`, id `millpond_<drive>`, folder
  `<state>/stores/millpond_<drive>/`, where `<state>` is
  `$XDG_STATE_HOME/millpond`, else `~/.local/state/millpond`
  (`a-store-of-a-drive-is-named-by-its-store-and-its-drive`).
- Opened by `weir_resident::store::open` with the generated schema,
  `SPOKEN` (version 1) and `MAKERS` (none: a host makes every event,
  and no event names a member). The client id is weir's own, random.
- One table, `acts`, made by one materializer for each event: the
  event's sequence, its name and its arguments as JSON. Every reader of
  the inbox reads `acts` in sequence (decision 6), so the host's one
  table is a LiveStore table made by a materializer
  (`tables-are-livestores-wherever-they-are-read`).
- Dependencies: `weir-resident`, `weir-schema` and `weir-attach` at
  weir's main revision above, every other weir crate moved to it with
  them; `livestore`, `livestore-schema` and `livestore-sync` at the
  source and revision weir's `Cargo.toml` names, `fc59ceea…` of the
  person's fork (`each-tool-takes-livestores-rust-crates-at-weirs-source-and-revision`);
  tokio as weir takes it. `weir-branch` goes. weir's crates that
  millpond keeps, `weir-capture`, `weir-signals`, `weir-policy`,
  `weir-cadence` and `weir-pack`, changed only in their comments
  between the two revisions.
- `main` builds one tokio runtime, choosing its flavour there
  (`the-runtime-flavour-is-chosen-in-main-and-tests-pause-tokios-clock`),
  and hands its handle to the store module; the store's calls block on
  it, so the rest of the crate stays synchronous.

Not taken: opening the store through LiveStore in millpond's own code.
Each tool's way to fix and to sync would then be two
(`a-tool-opens-its-store-for-a-drive-through-weir-resident`).

### 2. A command names its drive: `--drive`, else `MILLPOND_DRIVE`, else `local`

As boom and timber take theirs
(`boom-takes-its-drive-from-drive-boom-drive-or-local`,
`timber-takes-its-drive-from-drive-timber-drive-or-local`). An empty
value is passed over. weir's `DriveId` checks the drive before anything
is read, and a drive of no drive's form refuses the command, naming it.
`tick`, `status`, `items` and `settings` name the drive in their
answer; `land` and `run` print weir's report alone, as weir's pack reads
it. Proposed to Boom as
`millpond-takes-its-drive-from-drive-millpond-drive-or-local`.

- Not taken: `[[inbox]]` naming a drive in the host's configuration. A
  host serves several drives, and the caller names its drive, as for
  boom, sluice and timber.
- Not taken: the drive of the repository a rule names. A drive's inbox
  is one for all its repositories (`a-drive-copies-one-inbox-whole`).

### 3. The store syncs through the first account whose host.toml names the drive

The store has the cloud's backend where an account's `host.toml` names
the drive: the first, in the order of its folder's name under
`$XDG_CONFIG_HOME/flume/accounts/`, else `~/.config/flume/accounts/`,
whose file reads and names it
(`a-drives-store-syncs-through-the-first-accounts-host-toml-that-names-it`).
The drive `local` and a drive no account names have no backend. The
sync token comes from `weir-attach` with the host's key from the host's
credential store, asked only at each connection. millpond takes the
lookup and the credential store as timber's `open.rs` has them.

### 4. One schema, `schema/v1/`, and the Rust weir writes from it

The schema is at `schema/v1/` of the repository's root, as boom's,
sluice's and timber's are: one file for each event and
`shared.schema.json`
(`a-stores-schema-holds-one-file-for-each-event-with-its-permission`).
Every integer gives a maximum of at most 2^53 − 1, and the one format is
`date-time` (`a-stores-schema-gives-only-limits-both-ends-check`).

| Event | Permission | Fields |
|---|---|---|
| `v1.CaptureTaken` | `millpond.take` | `key`, `host`, `at`, `adapter` (the run's adapter, or null at the intake), `join` (`signal`, `item`, `rule`, or null), `records` |
| `v1.CapturesImported` | `millpond.import` | `keys` (one or more), `host`, `at`, `records` |
| `v1.ItemClosed` | `millpond.close` | `item`, `rule`, `host`, `at`, `records` |
| `v1.ItemSent` | `millpond.send` | `item`, `send` (from 1), `target`, `host`, `at`, `records` |
| `v1.SendLanded` | `millpond.land` | `item`, `send`, `branch`, `revision`, `host`, `at`, `records` |
| `v1.SettingsSet` | `millpond.settings` | `text`, `host`, `at` |

`records` is a list of `{place, text}`: `place` a path under `inbox/` as
weir's layout gives it, `text` weir's text for it (decision 5). `host`
is the host's name as the host's configuration gives it, the writer in
place of `millpond@<host>`. `at` is when the act was made; a close's
`at` is its `closed_at`.

The Rust is `crates/millpond/src/events/`, written by
`weir schema gen schema --rust crates/millpond/src/events`, with the
`weir` binary built at the workspace's weir revision, and declared
`#[rustfmt::skip] pub mod events;`. The task `millpond:schema-generated`,
tagged `check-fast` and `check-static`, runs `cargo run --quiet --locked
-p millpond --example schema-generated`, whose `check.rs` calls
`weir_schema::check` and names each file that differs, is missing or
names no version; a unit test includes the same `check.rs`
(`each-stores-events-have-one-schema-and-one-generator`). It builds in a
target folder of its own, as timber's does. The schema is JSON, a file
type the tree did not hold: treefmt formats it with Biome, as boom's and
timber's trees do, and `millpond:schema-generated` is its lint, since
weir reads the schema whole and refuses one it does not take. treefmt
excludes the generated folder by name, since the task compares it byte
for byte with what weir writes.

- Not taken: events whose fields are each record's fields in JSON. The
  schema would hold a second form of weir's records, which weir's read
  does not take, and the records would have two forms by the tool that
  wrote them (5).
- Not taken: one event for every write, `Written`. Each act needs its
  own permission, and the page reads a capture, a close, a send and a
  landing apart.

### 5. Each write is one event that carries weir's records by place

A write is formed as it was: weir's operation on the inbox read at the
head of the host's copy, checked there by `InboxAt::check`. millpond
turns the `Write` into the act's event: for each file, its place under
`inbox/`, and as its text the records added after the head's text where
weir appends there (`moves.rec`, a batch's file, `sends.rec`, which weir
checks begin with the head's text), and the file's whole text
elsewhere. The event is committed through the open store, all or none,
and the command holds the store from its read of the head to the
commit, so no other process of the host commits between them. A
capture's `join` is the rule's move weir's take made, read from the
`Taken` it hands over.

weir's take, import, close, send and landing operations are what millpond
calls; no record's text is formed by millpond. An event larger than weir
lets a commit hold is refused naming the limit, as any commit is.
Proposed to Boom, with decision 6, as
`millponds-inbox-is-weirs-records-laid-in-its-stores-order`.

### 6. The inbox is read in the store's order, passing over what the inbox before settles

Each read takes `acts` in sequence and lays each event's records: an
append place's text after the place's text, any other place's text in
place of it. It passes over an event, or part of one, whose act the
inbox laid before it already settles:

| Event | Passed over where | What is laid |
|---|---|---|
| `CaptureTaken` | its key's `capture.rec` is laid | nothing |
| `CaptureTaken` | its join's item is closed | the capture and its signals; not the join's move nor the item's record |
| `CaptureTaken` | its join's item's record is laid | all but the item's record |
| `CapturesImported` | any of its keys' `capture.rec` is laid | nothing |
| `ItemClosed` | the item is closed | nothing |
| `ItemSent` | the item holds a send | nothing |
| `SendLanded` | the send holds a landing | nothing |

The newest `SettingsSet` gives the settings. Then weir's read takes the
whole, `InboxAt::read`; where it refuses, the command refuses naming the
place and why. Each event passed over is kept with its name, what it
names and why, for status.

These are enough. A write's checks are of its own records and of
records before it that never change, which hold wherever the store's
order puts it, and of the absence of something another event can add:
the key's capture, the item, its close, its send, the send's landing.
The table makes each absence check again at the event's place, so two
hosts' writes leave the inbox as one after the other would have (4),
the second's conflicting part not applied (81, 82). A signal's
standing move is the one other absence weir checks; only a capture's own
event moves its signal until curation's events come.

On one host the leader orders the commits, and the cloud orders two
hosts' events once both are pushed; LiveStore rebases a host's events
not yet pushed onto the events it pulls, and each read lays them in the
order it then holds.

- Not taken: weir's check of each event again at its place,
  `InboxAt::check` per event. Each check reads the inbox whole, so a
  read grows with the square of the store's events.
- Not taken: the tables of the records made in SQL by the materializers,
  with the checks as SQL. The rules of weir's records would then be
  written a second time, in SQL, apart from weir's read.

### 7. A command holds the store only while it reads or writes it

A command opens the drive's store to read the inbox or to write one act
and shuts it after. A take opens it once for the lines of a run or of
the intake, after the adapter's process has ended; a tick opens it for
its read, for each run's take, for its landings once sluice has
answered, for its closes, and for each send once flume has launched,
the send formed again at the head then. No adapter, flume or sluice
runs while millpond holds the store. An opening that finds the store
held, `OpenError::Held`, tries again for up to 30 seconds, weir's limit
for a try (`no-try-of-weirs-call-to-a-remote-runs-past-the-familys-limit`),
and then refuses naming the store and that another process holds it.
Proposed to Boom, with decision 8, as
`a-millpond-command-opens-its-store-only-to-read-or-write-it`.

- Not taken: a serving process that leads millpond's stores, as boom
  host and timber's serving process do
  (`boom-host-leads-booms-store-and-a-command-opens-it-alone-where-none-answers`).
  millpond runs no process past a command, and the service manager runs
  its tick (`the-service-manager-ticks-millpond`); its writes are a few
  a minute, not a hook's on every call. A resident can take the store's
  lead later with no change to the events.
- Not taken: a command holding the store for its length. A run would
  hold the inbox from other writers for its length (104).

### 8. A write waits for its push; a read never waits

Where the store has a backend, a command that committed waits until
`health()` says no event waits, up to 30 seconds, before it shuts the
store; a tick waits so whether or not it wrote, so an event an earlier
command left on the host's copy reaches the cloud at the next tick. An
event still waiting then stays on the host's copy, and the command
answers as it would have. `status`, `items` and `settings` without
`--set` never wait. Status gives the sync as `health()` answers it.

- Not taken: no wait. A short command ends before its event leaves the
  host, and nothing pushes it until the next write.

### 9. The settings are the newest `SettingsSet`

`millpond settings --set <file>` reads the file as the settings are read
(C.2's checks) and records its text whole, naming the host, only where
it reads; settings refused whole record nothing. A policy that is
refused is recorded, the answer saying why, so a refused policy leaves
the rest standing as before (125). `millpond settings` answers the text,
who recorded it and when, and why the settings or the policy are
refused. Every command reads the settings from the same read of `acts`
as the inbox, so they are the settings at the version the inbox was read
at. millpond never records settings of its own (2). Proposed to Boom as
`millponds-settings-are-the-newest-settingsset-of-its-store`.

- Not taken: a settings file in a repository that millpond reads. The
  settings are the inbox's, one for the drive, and a file is read only
  by the hosts that hold the repository.

### 10. The raw bank and each adapter's state stay on their host

`every-tools-records-for-a-drive-are-its-livestore-store` asks a design
that keeps a tool's records outside its store to name it and say why.
Two things stay on the host:

- The raw bank, `$XDG_DATA_HOME/millpond/<drive>/<key>/`. Raw material
  is no record: a capture's pointer, which is in its event, names it,
  and the store holds no raw material (14, 82).
- Each adapter's cursor, status and lock,
  `$XDG_STATE_HOME/millpond/adapters/<drive>/`, in `adapters/` so that
  no drive's id meets `stores/`. They are the state of one host's runs
  of an adapter that runs on that host alone (3), which no other host
  reads, and the store holds no per-host state (82). A lost cursor costs
  a list again that the keys absorb (25).

Proposed to Boom as
`millponds-raw-bank-and-each-adapters-state-stay-on-their-host`. A later
change moves the cursor and status into the store once the page shows
an adapter's runs.

### 11. The host's configuration names no inbox

`[[inbox]]` goes from the host's configuration, which keeps `host`,
`secrets` and `declarations`; a file naming it is refused, naming it
and saying that a drive's inbox is its store, named by `--drive`.
`--inbox` and `--branch` go from every command. The bare cache, weir's
shared-branch write and `recfix` go, and the package puts neither
recutils nor git on the binary's path, since nothing millpond runs
calls them. The records keep weir's recutils form, inside the events
(`records-are-recutils-at-rest-and-json-in-flight` binds weir's own
write).

### 12. Status says where it read

Status answers the drive, the store's id, the sync (no backend; or the
backend's origin, whether it is connected, the events waiting, the last
error with its time, and the cloud's refusal of a push), each adapter
of this host, the policy, the unmoved signals, and `passed_over`: each
event the read passed over, with its event, what it names and why.

### 13. Tests by tier

- **Unit**, over a store in a scratch state folder through weir's
  resident and its test kit on a paused clock
  (`logic-is-tested-as-units-and-few-tests-run-the-binary`,
  `weir-residents-kit-makes-a-unit-test-the-easy-test`): the drive, the
  opening and its folder, the account found, the wait on a held store,
  a write's event and its places, the push's wait against a backend
  that never confirms, each pass-over of decision 6, the settings, and
  status's answer. A conflict between hosts is made by committing each
  host's event to one store in the order the case names.
- **Property**: any interleaving of two hosts' events, each formed by
  weir at its own host's head from captures of shared keys under one
  rule's window and that item's close, is read by weir's read with each
  key's capture once and no move into a closed item
  (`a-rule-over-every-input-is-one-property-test`).
- **Wrong input**: one table of cases for each input this change reads
  or changes, the drive, the host's configuration and the settings at
  `--set`, one case for each kind of refusal, each answer a snapshot
  (`wrong-input-is-one-table-of-cases-for-each-input`).
- **Binary**: one test binary, `tests/end_to_end/`, holding `flow` and
  `pack`, as the tier asks of a crate. `pack` runs each host case of
  weir's pack against `millpond land --drive local`, in a state folder
  of its own, its starting captures committed first through the crate's
  store as each capture's `CaptureTaken`, and compares the inbox read
  from the store with the pack's tip. `flow` runs each command's main
  path over `local`.

### 14. Three specs' Purposes

OpenSpec carries no delta for a Purpose. The Purposes of `intake`,
`inbox-settings` and `host-configuration` name the branch and the
inboxes of the host's file, so the change edits them in place in
`openspec/specs/`, as OpenSpec's own instructions edit a Purpose, in
the change's branch, beside the deltas that make them wrong.

## Risks / Trade-offs

- [The cloud does not yet speak millpond's version 1] → A synced
  store's events wait on the host's copy, and status shows the
  refusal; the drive `local` is not touched. No release of millpond
  offers version 1 before the cloud's mark
  (`each-tool-offers-only-schema-versions-the-cloud-speaks`).
- [A capture the store's order puts before a close that its host had
  not pulled] → The item lists its signal, and the brief written at the
  close lacks its excerpt. The object's check of a pushed event against
  its tables, a change of the cloud's, closes it.
- [Each read lays every event of the host's copy] → A read grows with
  the store's events, in one pass; the cloud's compaction bounds a new
  copy (`compaction-moves-old-events-to-the-archive`).
- [An import larger than an event weir lets a commit hold] → The import
  is refused naming the limit, and is imported again in parts.
- [Five tools find the account that names a drive, each in its own
  code] → millpond takes timber's lookup as it is; one owner in weir
  is the family's to choose.
- [The tests that open a store build LiveStore] → The crate's build
  grows, and moon caches its tasks by their inputs as before.

## Migration Plan

1. Land the change; the binary's version stays `0.0.0` on main.
2. On each host, remove `[[inbox]]` from millpond's configuration, and
   name each drive to the service manager's tick.
3. For each drive, record its settings once:
   `millpond settings --drive <id> --set <the branch's .config/millpond.toml>`.
4. Each drive's store starts empty, and each adapter starts with no
   cursor under `adapters/<drive>/`, so its next run lists again into
   the store. The branch and the old folders stay until a person removes
   them.
5. Rollback: the previous binary reads its branch, which this change
   leaves as it was; events recorded meanwhile are not seen by it.
