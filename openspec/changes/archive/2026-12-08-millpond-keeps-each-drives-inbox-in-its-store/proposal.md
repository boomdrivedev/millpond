## Why

millpond keeps each inbox on a shared branch of a git repository: its
captures and signals, their moves, its items, briefs and sends, and its
settings in `.config/millpond.toml` at the branch's root. Each record
that a tool keeps for a drive is an event of that tool's LiveStore store
for the drive, made with weir and synced through the cloud, and never a
git branch (`every-tools-records-for-a-drive-are-its-livestore-store`).
A drive syncs one inbox, millpond's store for the drive, whatever the
number of its repositories, and the drive's grants read it whole or not
at all (`a-drive-copies-one-inbox-whole`). The page reads and moves the
inbox only from that store, so the store comes first.

Sources: `every-tools-records-for-a-drive-are-its-livestore-store@97ca19913d11`
and `a-drive-copies-one-inbox-whole@7c7176736328`.

## What Changes

- **millpond's store for each drive.** millpond opens the store
  `millpond` for a drive through weir-resident, `millpond_<drive>` in
  `stores/` of millpond's state folder
  (`a-tool-opens-its-store-for-a-drive-through-weir-resident`,
  `a-store-of-a-drive-is-named-by-its-store-and-its-drive`). A command
  names its drive with `--drive`, else `MILLPOND_DRIVE`, else `local`,
  as boom and timber take theirs
  (`boom-takes-its-drive-from-drive-boom-drive-or-local`). The store
  syncs while an account's `host.toml` names the drive, and has no
  backend otherwise
  (`a-store-syncs-with-its-object-while-host-toml-names-its-drive`).
- **One schema in millpond's repository.** `schema/v1/` holds six
  events in weir's form, `CaptureTaken`, `CapturesImported`,
  `ItemClosed`, `ItemSent`, `SendLanded` and `SettingsSet`, each with
  its permission
  (`a-stores-schema-holds-one-file-for-each-event-with-its-permission`).
  The Rust is what weir's generator writes, and a `check-static` task
  holds it to the schema
  (`each-stores-events-have-one-schema-and-one-generator`).
- **Each write is one event, and weir keeps every rule.** Each
  operation of weir's inbox forms its write from the inbox read at the
  head of the host's copy and checks it there, as it did at the
  branch's tip. millpond commits the write as one event that carries
  the records weir formed, in weir's text, by where each lies. The
  inbox is read by laying each event's records in the store's order,
  passing over an event whose act the inbox before it already settles,
  and then reading the whole by weir's read.
- **A command holds the store only while it reads or writes it.** No
  run, launch or call to sluice holds the store. A write to a synced
  store waits up to 30 seconds for its event to reach the cloud, and a
  tick waits so for every event of the host's copy.
- **The settings are events.** `millpond settings --set <file>` records
  the settings whole as `SettingsSet`, once they read, and the newest
  stands. `millpond settings` answers them as recorded.
- **BREAKING: no inbox is a branch.** `--inbox` and `--branch` go, and
  so do the host configuration's `[[inbox]]`, the bare cache of a
  remote inbox, weir's shared-branch write and `.config/millpond.toml`
  on a branch. A host configuration that names `[[inbox]]` is refused
  naming it, and a branch that held an inbox is no longer read.
- **What stays on the host.** The raw bank and each adapter's cursor,
  status and lock stay on the host that takes the capture or runs the
  adapter, under the drive's id, which names them in place of the
  inbox's name.
- **Status says where it read.** `millpond status` answers the drive,
  its store, the store's sync, and each event the read passed over,
  with why.
- **weir's conformance pack runs over the store.** Each host case runs
  against `millpond land --drive local`, and its inbox is compared as
  read from the store.

Out of scope:

- Curation's moves, reading, intents and their routes (A.6, A.7,
  A.12): a later change of millpond, whose events join `schema/`.
- The page's reading and moving of the inbox, the cloud's pin of
  millpond's schema with its spoken mark, and the store's object
  checking a pushed event against its tables: changes of
  boomdrive-cloud. Until the cloud speaks version 1, a synced store's
  events wait on the host's copy, and status shows the refusal.
- The service manager's tick of each drive with its `--drive`: a change
  of boomdrive (`the-service-manager-ticks-millpond`).
- Each adapter's cursor and status as events of the store: a later
  change of millpond, once the page shows an adapter's runs.
- Reading a branch's inbox into a store: no later change is planned.
  Each drive's store starts empty, and the branch stays in git as it
  was.

## Capabilities

### New Capabilities

- `drive-store`: millpond's store for a drive: its name, folder and
  sync, its schema and generated events, how a write is formed and
  committed, how the inbox and the settings are read from the store's
  order, and how long a command holds and waits on it.

### Modified Capabilities

- `intake`: each capture is one event of the drive's store, and the
  bank lies under the drive's id; the pack runs against `--drive`.
- `inbox-settings`: the settings are the newest `SettingsSet` of the
  drive's store, recorded by `millpond settings --set`.
- `host-configuration`: the file names no inbox; a command reaches a
  drive; no remote inbox; the host's folders are named for the drive.
- `keeper-policy`: a rule's move is made in the event that takes the
  capture, and a join the store's order brings after its item's close
  is passed over.
- `rule-sends`: a close, a send and a landing are each one event, and
  a second send of an item or landing of a send is passed over.
- `command-line`: `--drive` on every command, `millpond settings`, and
  status's drive, store, sync and passed-over events.

## Impact

- `crates/millpond`: the store's opening, events, read and write in
  place of `store.rs`'s branch; `host.rs`, `main.rs`, `take.rs`,
  `tick.rs`, `items.rs` and `settings.rs` brought to the drive; the
  tests `flow.rs` and `pack.rs` over a store in a scratch state folder.
- New: `schema/v1/`, the generated Rust in `crates/millpond/src/events/`,
  `crates/millpond/examples/schema-generated.rs` and its check, and the
  moon task `millpond:schema-generated`.
- Dependencies: weir's pin moves to weir's main for `weir-resident`,
  `weir-schema` and `weir-attach`, with LiveStore's crates at the
  source and revision weir names
  (`each-tool-takes-livestores-rust-crates-at-weirs-source-and-revision`);
  `weir-branch` goes.
- Tooling: treefmt formats JSON with Biome and leaves the generated
  Rust as weir writes it; the flake's package takes bindgen's libclang
  on Linux and puts no recutils or git on the binary's path.
- Words: the README and the site's pages say the inbox is millpond's
  store for the drive.
- The statement's clauses on the shared branch (4, 81, 104) and on
  the settings and inboxes a branch and a host's file hold (C.2, C.3)
  give way to the two sources, which bind the whole system; no new
  clause lands in blueprints (`new-design-goes-into-boom-not-blueprints`).
