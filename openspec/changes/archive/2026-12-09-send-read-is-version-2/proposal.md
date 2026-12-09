# Proposal

## Why

millpond's main changed a version of its store's schema that the cloud
speaks. `6dc5d5e`, landed with `bolt/millpond-takes-sent-notes-no-place-answers`
(#6), added `schema/v1/SendRead.schema.json`. boomdrive-cloud's
`stores/millpond/pin.json` on main marks version 1 spoken at the tree
`4a42ca35`, and millpond's main holds `schema/v1` at the tree `233a0904`.
That breaks
`a-tools-store-schema-is-spoken-once-the-clouds-pin-on-main-marks-it@37ee35a78192`,
whose spoken version keeps its tree and stays in every later pin, and
the cloud refuses a push of `v1.SendRead`. The design's ruling: `SendRead`
goes in a new version 2 of the schema, and version 1 returns to its
spoken tree. Re-pinning version 1 is ruled out by the same claim.

## What Changes

- `schema/v2/` holds `SendRead.schema.json`, unchanged but for its
  folder, and a `shared.schema.json` of the definitions it uses: the
  host, the time and a capture's key. `schema/v1/` loses
  `SendRead.schema.json`, so its tree is `4a42ca35` again.
- The generated Rust is written again: `events/v1.rs` goes back to its
  text before `SendRead`, and `events/v2.rs` holds `SendRead`. millpond
  writes a send's read as `v2.SendRead` and reads it back by that name.
- `SPOKEN` still lists version 1 alone. weir's commit checks each event
  against the versions a store opens speaking, so it refuses each
  `v2.SendRead`, naming the store, the event and version 2, and takes
  nothing of its commit. A tick answered a send names that refusal in
  its errors; nothing of the send is committed, what was banked for its
  notes goes, and the position stays.
- `Stores` carries the versions each store opens speaking: `SPOKEN` in
  every build, and others only where `Stores::speaking`, which only the
  crate's unit tests reach, gives them. Each unit test that commits a
  `v2.SendRead` opens its store speaking versions 1 and 2, so a send's
  read stays proved; new unit tests show a store speaking version 1
  alone refusing it.
- Each test through the binary that needs a send read moves to the
  change that lists version 2 in `SPOKEN`. tasks.md names each one. A
  test through the binary proves what a tick does while millpond speaks
  version 1 alone.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `drive-store`: the schema is one folder for each version, version 2
  holding `SendRead`; a store opens speaking only the versions the
  cloud's pin on main marks spoken, and a commit of any other is
  refused whole.
- `note-intake`: a send is committed only where millpond speaks version
  2; otherwise the tick names the refusal and moves nothing.

## Out of scope

- Listing version 2 in `SPOKEN`, and each step through the binary that
  needs a send read: a later change of millpond, which waits on
  boomdrive-cloud's pin of millpond at a revision that holds
  `schema/v2/` and its mark of version 2 as spoken.
- The cloud's pin. It moves to a revision of millpond's main that holds
  `schema/v2/`, with version 1 at `4a42ca35`, through boomdrive-cloud's
  own change.
- A migration of a store. No release of millpond writes `v1.SendRead`:
  v0.1.0, the one tag, predates `6dc5d5e`.
- A tick that skips asking boom while version 2 is unspoken. design.md
  gives why.

## Impact

- `schema/v1/`, `schema/v2/`, `crates/millpond/src/events/`.
- `crates/millpond/src/store/`: `SPOKEN`'s comment, `open`, `hold` and
  `Stores` carrying the versions spoken, and the unit tests that commit
  a `v2.SendRead`.
- `crates/millpond/src/notes.rs` and `status.rs`: their unit tests.
- `crates/millpond/tests/end_to_end/notes.rs`.
- `site/src/content/docs/how-it-works.mdx`: when a release reads Boom's
  sends.
