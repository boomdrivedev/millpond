# Design

## Context

See proposal.md for why. millpond's `Cargo.toml` takes weir's crates at
`7660469`, the landing #21 of weir's main. weir's landing #62,
`d63eec2e`, first writes `weir-capture/2`. weir's main is at `7f6a3467`,
landing #90. LiveStore's crates stay at `fc59ceea` through all of them.

A build of millpond's crate against `7f6a3467`, made in a scratch copy
before this design, failed in the library with five errors and in no
other place:

| Where | What weir changed |
|---|---|
| `store/drive.rs` | `weir_resident::store::LOCAL` is gone: no drive is weir's `local` (`a-drive-is-the-same-with-or-without-the-cloud`) |
| `store/open.rs`, `Accounts::naming` | `DriveId::is_local` is gone, for the same reason |
| `store/open.rs`, `open` | `Opening::new` takes the tool's `Folders`, data and state, and its `Build` (`a-history-that-only-its-host-holds-lives-in-the-data-folder`, `every-copy-of-a-stores-tables-names-the-build-that-filled-them`) |
| `status.rs`, `sync` | `Backend::Given`, a tool's own sync in place of `host.toml` |
| `tick.rs`, `send_closed` | a rule's `Launch` names its repository as an option (`a-releases-work-runs-in-each-repository-that-takes-it`) |

The test targets did not build, since the library did not. weir's pack,
which `tests/end_to_end/pack.rs` runs, now writes `weir-capture/2` in
each case.

weir's take at `7f6a3467` keeps no rule's wait in the inbox's layout:
`InboxAt::take` refuses a `Taken` handed with a rule's wait, naming
`wait`. It refuses a capture that answers a wait, naming `wait_signal`,
and a rule's move of any signal but the capture's own `<key>#1`. weir's
`src/tests/rules.rs` holds it to each refusal.

`boomdrivedev/schemas` holds `stores/millpond/` with versions 1 to 5 and
`marks.json`. `c2cb046e` first holds version 5 and marks it beta.
`ac3cdcf1`, which production speaks, marks versions 1 to 5 stable. Its
`v1/` and `v2/` are the trees `4a42ca35` and `0a4304b1`, which millpond's
`schema/v1/` and `schema/v2/` are too. Its `v5/` is the tree `443ef8b9`,
the cloud's `stores/millpond/schema/v5/` on main byte for byte. weir
pins this repository as a devenv input, `inputs.schemas`, and reads it
through `WEIR_PUBLISHED_SCHEMAS`.

## Goals / Non-Goals

**Goals:**

- Each take is one `v5.CaptureTaken`, formed from what weir's take
  hands, with no field formed by millpond's own rule.
- A rule's wait is millpond's own row, which the take's event names in
  the one write of the capture and its own signal.
- No code of millpond's reads `v1.CaptureTaken` or `weir-capture/1`.
- Each other behavior of millpond stays as its specs give it, through
  weir's move.

**Non-Goals:**

- Using the wait that the event holds. See proposal.md, Out of scope.
- Taking a capture that answers a wait (decision 4).
- Taking weir's data folder for millpond's stores (decision 6).

## Decisions

### 1. weir at its main, `7f6a3467`

millpond takes every crate of weir's at `7f6a3467`, the newest landing
of weir's main when this design was written. The build above shows what
the move costs. The other path is `d63eec2e`, the first landing that
writes `weir-capture/2`. It already holds the folders and the drives
that cost most of the move. It lacks the build's name that keeps each
copy's tables to its own build, and each fix after #62. A later change
would then pay for the same move again.

### 2. The events come from the pinned published copy

millpond's devenv shell pins `boomdrivedev/schemas` at
`ac3cdcf11df06eff7eb14e14e7c8a3bf4425d736` as the input `schemas`, with
`flake: false`. It names the copy's folder in
`MILLPOND_PUBLISHED_SCHEMAS`, which is read only in the Nix store, as
weir's shell does. `examples/schema-generated/check.rs` reads
`$MILLPOND_PUBLISHED_SCHEMAS/stores/millpond`, with `marks.json` beside
its versions. `schema/` goes from the tree. `src/events/` is what weir's
generator writes from the copy
(`a-tool-builds-each-schema-only-from-its-pinned-set`).

- The pin is `ac3cdcf1`, not `c2cb046e`. `c2cb046e` marks version 5
  beta, and a tool's main writes only the versions that production
  speaks (`each-tool-offers-only-schema-versions-the-cloud-speaks`). The
  repository has no `stable` branch yet. The commit that production
  speaks stands in for it, as weir's own pin does.
- The generator writes versions 3 and 4 too, since the copy holds them.
  millpond writes none of their events. Its store does not speak them,
  so weir refuses a commit of one.
- The build takes nothing from outside its tree. The Rust is committed,
  and only the check and the store's unit test read the copy, so each
  of them fails outside the devenv shell, as weir's tests do
  (`a-build-names-its-revision-and-takes-nothing-from-outside-its-tree`).

Another path is a byte copy of `v5/` in `schema/v5/`, as Rollway took
its versions. That adds a schema file to the tool's repository, which
`a-tool-builds-each-schema-only-from-its-pinned-set` forbids since
2026-12-15. A git submodule, or a crate that carries the schemas, would
be a second way to pin the copy beside weir's.

### 3. A store speaks versions 1 and 5

`SPOKEN` lists 1 and 5. `MAKERS` names `member` as the field of
`v5.CaptureOffered` that names its maker, as the cloud's definition
does. millpond never commits that event. Version 2 stays unlisted, as
`send-read-is-version-2` left it, though the copy marks it stable.
Listing it turns on the reading of Boom's sends, which is the note
intake's own change. The unit tests' store speaks each version that
`events::VERSIONS` holds, so a test commits any event's example.

### 4. The take's event is formed from weir's take, and the wait is millpond's row

`take::act` makes the act of a take from what weir's `Taken` hands:

- `join`: where the rule's move is a join, the move's own signal, its
  item and its rule. millpond forms no `<key>#1` itself.
- `wait`: weir's `rule_wait`, its signal, its rule and its `until`.
- `answers`: null.

weir's take keeps no rule's wait in the inbox's layout, and millpond
keeps the wait as its own row
(`a-rules-soak-waits-as-a-row-in-millpond@e248caaace2b`). So
`take::write_of` hands weir's take the capture with its `rule_wait`
taken off, and the store's inbox, the inbox of Boom's sends and the
store's fixtures each take through it. A soak not yet passed lands the
capture and its own signal with no move, and the one write that carries
them is the `v5.CaptureTaken` that names the wait
(`a-capture-its-own-signal-and-a-rules-move-land-in-one-write@52c1b4ad9c93`).
boomdrive-design ruled this on 2026-12-17.

A capture that answers a wait is not this change's work. Moving the
signal that a capture answers is weir's take's, and millpond does not
stand in for it (`a-rule-two-tools-apply-has-one-owner@9141538ac2c2`).
Two units are queued for it, in order:
`weirs-take-moves-the-signal-a-capture-answers` in weir, then
`a-capture-that-answers-a-soak-is-read-by-its-rule-alone` in millpond.
An offer that answers a wait reaches weir's take, which refuses it.

`store::write` commits that act as `v5.CaptureTaken`. Each version's
generated Rust has its own records type, so `records` yields each
place's text, and each event puts the list in its own version's type.
A send of Boom's read takes each note as a `v5.CaptureTaken` too.

### 5. The read passes over a take of version 1

`store::read::lay` lays a `v5.CaptureTaken` as it laid a
`v1.CaptureTaken`. It passes over a capture whose key it holds, and a
join into a closed item. It keeps the first record of an item that two
events made. `v1.CaptureTaken` loses its arm and falls to the arm for
an event that millpond does not read: it is passed over, and status
lists it with why. A `weir-capture/1` record in another event, such as
an import, reaches weir's read, which refuses it, and the command names
the place.

- Keeping a reader of `v1.CaptureTaken` is code for an older version,
  which
  `until-an-outside-account-holds-data-each-tool-reads-only-the-newest-format`
  forbids.
- Stopping the read at it, as
  `each-event-is-critical-unless-its-schema-marks-it-skippable` stops
  at an unknown newer event, would stop every command on such a store.
  The event is one that a start-over removes, and the log keeps it
  whole.
- No store is known to hold one. On deneb, on 2026-12-17,
  `millpond_local` and `millpond_32eaa027-ca86-8bc8-aaa8-f77481c0a7c1`
  each answered status with no adapter, no unmoved signal and nothing
  passed over. A store of another host that holds a take of v0.2.1 or
  v0.2.2 shows it in status, and starts over by a linked epoch once
  weir offers one (`a-store-starts-over-by-a-linked-epoch`).

### 6. Both folders are millpond's state folder

millpond gives weir its state folder as both the data folder and the
state folder. Each store lies where the `drive-store` spec puts it,
`stores/millpond_<drive>/` of the state folder, whatever its backend.
`a-history-that-only-its-host-holds-lives-in-the-data-folder` binds
flume, sluice, timber and weir, and not millpond. Taking it is a change
of its own, which moves where a new store with no backend is made, and
it starts with a claim that binds millpond. weir opens a store where it
lies, so that change moves nothing that this one makes. The other path,
`$XDG_DATA_HOME/millpond` as the data folder now, changes the spec of
each store's place in a change about a record's format.

### 7. What else the move asks of millpond

- **The build**: each opening gives `Build` the revision and the build
  that `build.rs` already names for `millpond --version`,
  `MILLPOND_REVISION` and `MILLPOND_BUILD`. A host's first opening
  after the release builds its tables again from the store's own log.
- **The drive `local`**: `store::drive::LOCAL` is millpond's own
  `"local"`, and `Accounts::naming` keeps its case for it by that
  constant, so the drive `local` has no backend whatever an account
  names, as the `drive-store` spec gives it. Dropping the case, as
  `a-drive-is-the-same-with-or-without-the-cloud` would have it, changes
  that spec, and is the change that takes the data folder's. weir now
  syncs a store only where `host.toml` also lists it among the drive's
  stores, and the `drive-store` spec says so.
- **`Backend::Given`**: status answers it with its origin as `backend`
  and its principal as `as`, as it answers the cloud's. millpond gives
  no sync of its own, so no store of millpond's has it.
- **A rule whose kind names no repository**: `send_closed` passes its
  item over, as it passes over an item of a person's turn. The other
  path, an error in each tick, repeats at every tick until the later
  change sends the item, while `millpond items` already lists it closed
  with no send.
- **The pack**: `tests/end_to_end/pack.rs` seeds each starting capture
  as a `v5.CaptureTaken` with no join, wait or answer.

## Risks / Trade-offs

- [A signal that waits on a rule counts among the unmoved in status] →
  The count that leaves it out is the row change's (proposal.md, Out of
  scope). The event names each wait, so that change reads them from the
  store.
- [The test targets break in ways the probe build could not show] →
  The tasks fix the library first, then each test target in turn, and
  each task names the test that shows it fixed.
- [deneb's `host.toml` lists no store for any of its drives, so
  `millpond_32eaa027-…` stops syncing once the release lands] → That is
  `a-store-syncs-with-its-object-while-host-toml-names-its-drive` as
  accepted, which binds every tool's store. Status shows
  `backend: null`. flume writes each drive's stores as the cloud lists
  them.
- [A store of another host holds a take of version 1] → Its capture is
  not in the inbox, and status lists the event. No event is deleted.
- [The pin of `boomdrivedev/schemas` is a new input of the devenv
  shell] → It is a public repository at a fixed commit in
  `devenv.lock`, as weir's shell takes it.
- [A host whose cloud runs an older build refuses `v5.CaptureTaken`] →
  Production speaks version 5 at `ac3cdcf1`, and a host takes a release
  only once its cloud speaks the versions that the release writes
  (`a-host-takes-a-release-only-once-its-cloud-speaks-its-versions`).

## Migration Plan

The change lands through sluice, and timber releases it. A host that
takes the release opens each store where it lies, builds its tables
again from the store's log, and writes each new take as
`v5.CaptureTaken`. No store is moved, rewritten or reset. A rollback is
the release before, which does not know a `v5.CaptureTaken` that a
store took in the meantime.
