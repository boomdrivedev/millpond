## Why

A person writes notes on the versions of claims they read in Boom's
book, and sends them with Send or `boom send`, in one act that changes
no claim. Each tool reads the sends from Boom's log after its own
position: flume takes each note on a version one of its places made,
and millpond's intake takes each other note as a signal
(`the-person-sends-the-notes-written-outside-a-round-in-one-act@f92003b6f51e`).
A note on a version that no elaboration made, such as a design moved
into Boom from a file, has no place to reopen, so it goes to millpond,
and curation joins it to an intent whose elaboration answers it
(`a-note-on-a-narrative-reopens-the-elaboration-that-made-it@d4a41b852ef9`).
millpond reads no send today, so such a note reaches no one, which that
claim names as breaking it. Boom 0.38.0 gives the sends after a
reader's position, `boom sends --after <entry> --json`.

Sources: `the-person-sends-the-notes-written-outside-a-round-in-one-act@f92003b6f51e`
and `a-note-on-a-narrative-reopens-the-elaboration-that-made-it@d4a41b852ef9`.

## What Changes

- **A tick reads Boom's sends.** Each tick, on each host that ticks
  the drive, asks `boom --drive <drive> sends --after <position>
  --json` for the sends after millpond's position for the drive. It
  holds the drive's store only to read it and to write, and never
  while boom answers.
- **A note no elaboration made is a capture with its own signal.**
  Each note of a send whose version names no elaboration is taken as
  one capture, keyed `note/<claim>/<note>`, of the source `note`, its
  own excerpt the note's words whole, kind `ask`, asserted by the
  note's person, arguing with the version it is on. Its signal arrives
  unmoved for curation, unless a rule of the keeper's policy matches
  it, as for any capture (127). Its raw material, the note as Boom
  gave it with its send, is banked on the host that took it.
- **A note an elaboration made is left to flume.** No capture is taken
  for it, and the send's event names it as left
  (`an-elaboration-is-a-flume-kind-that-proposes-claims-to-boom@a1ba8984e178`).
- **Each send is read in one commit with its position.** Each send,
  the oldest first, is one commit of millpond's store: a
  `CaptureTaken` for each note taken, and one new event, `SendRead`,
  naming the send's entry in Boom's log, which is millpond's new
  position (`a-reader-keeps-its-own-position@17a93cd4be84`). A send at
  or before the position writes nothing, and the read passes over a
  `SendRead` at or before the position before it.
- **The answers say what was read.** The tick's answer gives the sends
  it read, the keys taken and the notes left, or why it read none.
  `millpond status --json` gives the position and the last send read,
  asking Boom nothing.
- **Words.** millpond's model of its seams states what it reads of a
  send, and the site says where a sent note goes.

Out of scope:

- flume's reading of the same sends, and its launch of each noted
  version's place again: a change of flume
  (`flume-launches-an-elaboration-again-for-the-notes-sent-on-its-work`).
- Curation's join of a note's signal to an intent, and the intent's
  elaboration that answers the note (A.6, A.7): a later change of
  millpond, whose curation events join `schema/`.
- Each adapter's cursor as an event of the store, which the reader
  rule asks of every reader: the later change of millpond that the
  store's first change named, once the page shows an adapter's runs.
- A note sent back in a round, which flume resumes in the stage's own
  session (`a-stage-that-proposes-waits-on-the-persons-round-in-boom`):
  no send reaches millpond for it.
- Putting boom 0.38.0 on each host's path: the host's own setup. The
  crate's tests run a fake boom.

## Capabilities

### New Capabilities

- `note-intake`: how millpond takes the notes a person sends through
  Boom that no elaboration made: reading the sends after its position,
  which notes it takes and which it leaves, the capture and own signal
  each taken note becomes, and the one commit of each send with the
  position it moves to.

### Modified Capabilities

- `drive-store`: the schema gains `SendRead`; a send read is one commit
  of several events; the read passes over a `SendRead` at or before the
  position before it.
- `command-line`: the tick's answer gives the notes it read; status
  gives the position and asks Boom nothing.

## Impact

- `crates/millpond`: a new module reading Boom's sends and taking their
  notes, called by `tick.rs`; `store/write.rs` and `store/hold.rs`
  commit several events at once; `store/read.rs` lays and passes over
  `SendRead` and gives the position; `status.rs` gives it.
- New: `schema/v1/SendRead.schema.json` and its generated Rust under
  `crates/millpond/src/events/`.
- The program `boom` on `PATH`, or the one `MILLPOND_BOOM` names, as
  `MILLPOND_FLUME` and `MILLPOND_SLUICE` name theirs; the end-to-end
  tests run a fake boom printing `boom-sends/1`.
- `models/seams/millpond.allium`, and the site's `how-it-fits.mdx` and
  `how-it-works.mdx`.
- No clause lands in blueprints: the sources bind the whole system
  (`new-design-goes-into-boom-not-blueprints`).
