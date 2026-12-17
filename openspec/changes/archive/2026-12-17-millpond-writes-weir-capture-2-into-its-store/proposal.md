# Proposal

## Why

weir now writes each capture's record as `weir-capture/2`, with the
soaks its offer stated and the wait it answers, and refuses
`weir-capture/1`
(`every-record-names-its-format-and-major@cc7eaffb9dda`). millpond
takes weir at `7660469`, which writes `weir-capture/1`, and commits each
take as `v1.CaptureTaken`, which holds no wait. The cloud defines
version 5 of millpond's store for this
(`the-cloud-leads-each-stores-schema@a39b25c328db`): `v5.CaptureTaken`
carries the capture's record as `weir-capture/2`, the rule's wait that
the take handed and the wait that the capture answers
(`a-rules-soak-waits-as-a-row-in-millpond@e248caaace2b`). Production
speaks it, and `boomdrivedev/schemas` publishes it marked stable at
`ac3cdcf1`. While no outside account holds data, millpond reads and
writes only the newest version of each event and format
(`until-an-outside-account-holds-data-each-tool-reads-only-the-newest-format@9e84887c6f29`).

## What Changes

- millpond takes weir's crates at weir's main `7f6a3467`, which writes
  `weir-capture/2`. The move brings weir-resident's opening as it now
  stands: both of the tool's folders, the tool's build, no `local`
  drive of weir's own, and a sync only where `host.toml` names the
  drive and lists the store. It also brings weir-policy's rule whose
  kind names no repository.
- millpond builds its store's events from `boomdrivedev/schemas`, which
  the devenv shell pins at `ac3cdcf1`, as weir builds its calls. The
  repository's own `schema/` goes
  (`a-tool-builds-each-schema-only-from-its-pinned-set@1efdfff8b3be`).
  weir's generator writes the Rust of versions 1 to 5 from the pinned
  copy.
- **BREAKING** millpond writes each take as `v5.CaptureTaken`: its
  join, its rule's wait, and its records, with the capture's record as
  `weir-capture/2`, and `answers` null. It writes no `v1.CaptureTaken`.
  A store speaks versions 1 and 5.
- weir's take keeps no rule's wait in the inbox's layout, and millpond
  keeps the wait as its own row
  (`a-rules-soak-waits-as-a-row-in-millpond@e248caaace2b`). millpond
  hands weir's take each capture with its rule's wait taken off, so a
  soak not yet passed lands the capture and its own signal with no move,
  in one write with the `v5.CaptureTaken` that names the wait
  (`a-capture-its-own-signal-and-a-rules-move-land-in-one-write@52c1b4ad9c93`).
- **BREAKING** The read passes over each `v1.CaptureTaken`, and lays
  none of its records. A `weir-capture/1` record in any other event is
  refused by weir's read, and the command names its place.
- A closed item of a rule whose kind names no repository is not sent.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `drive-store`: the events are the pinned published copy's; a take is
  `v5.CaptureTaken` with its wait, in the one write of the capture and
  its own signal; the read
  lays no capture of an earlier version or format; a store speaks
  versions 1 and 5; the store syncs only where `host.toml` lists it.
- `keeper-policy`: a rule whose match holds at a later instant makes
  no move; the capture and its own signal land, and the capture's event
  names the rule's wait.
- `note-intake`: a send's commit still waits on version 2. millpond now
  speaks versions 1 and 5.
- `rule-sends`: an item of a rule whose kind names no repository is not
  sent.

## Out of scope

- Keeping a rule's wait as a row: the tick's run of a wait that is
  due, and the count of unmoved signals that leaves out a signal that
  waits. This waits on the change that builds millpond's part of
  `a-rules-soak-waits-as-a-row-in-millpond`. This change writes each
  wait in its event, so that change reads them from the store.
- A capture that answers a wait. Moving the signal that it answers is
  weir's take's, and millpond does not stand in for it
  (`a-rule-two-tools-apply-has-one-owner@9141538ac2c2`). Two units are
  queued for it, in order: `weirs-take-moves-the-signal-a-capture-answers`
  in weir, then `a-capture-that-answers-a-soak-is-read-by-its-rule-alone`
  in millpond.
- Sending a rule's item to each repository that its releases are
  offered to. This waits on the change that builds
  `a-rules-item-sends-a-place-to-each-repository-that-takes-its-releases`.
- Taking a `v5.CaptureOffered` as a capture. This waits on the change
  that builds millpond's intake of
  `words-the-control-plane-takes-are-offered-to-the-inbox`. The read
  passes the event over, as it passes over every event that it does not
  read.
- Listing version 2 as spoken. This waits on the note intake's own
  change, as `send-read-is-version-2` left it.
- Starting a store over by a linked epoch
  (`a-store-starts-over-by-a-linked-epoch`). weir offers no start-over,
  and millpond's schema has no event that opens one. Neither of deneb's
  two stores holds a capture. design.md gives what a store that holds
  one shows.
- The tool's data folder. millpond gives weir its state folder as both
  of its folders, so each store stays where the spec puts it. design.md
  gives why.

## Impact

- `Cargo.toml`, `Cargo.lock`: weir's crates at `7f6a3467`, LiveStore's
  at the same `fc59ceea`.
- `devenv.yaml`, `devenv.lock`, `devenv.nix`: the published schemas'
  input and `MILLPOND_PUBLISHED_SCHEMAS`.
- `schema/` removed. `treefmt.nix` and `crates/millpond/moon.yml` stop
  naming it.
- `crates/millpond/src/events/`, written again by weir's generator.
- `crates/millpond/examples/schema-generated/`: the check reads the
  pinned copy.
- `crates/millpond/src/store/`: `SPOKEN`, `MAKERS`, the opening,
  `drive`, `write`, `read`.
- `crates/millpond/src/take.rs`, `notes.rs`, `tick.rs`, `status.rs`,
  `items.rs`, `store/fixture.rs`, and `tests/end_to_end/pack.rs`.
- `site/src/content/docs/how-it-works.mdx`: the store's sync and the
  take's event.
