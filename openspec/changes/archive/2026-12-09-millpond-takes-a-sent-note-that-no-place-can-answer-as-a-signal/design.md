## Context

See proposal.md for why. The design builds on four accepted claims:
`the-person-sends-the-notes-written-outside-a-round-in-one-act@f92003b6f51e`,
`a-note-on-a-narrative-reopens-the-elaboration-that-made-it@d4a41b852ef9`,
`an-elaboration-is-a-flume-kind-that-proposes-claims-to-boom@a1ba8984e178`
and `a-reader-keeps-its-own-position@17a93cd4be84`. No clause lands in
blueprints (`new-design-goes-into-boom-not-blueprints@2f848ee7d788`).

What Boom 0.38.0 gives a reader, `boom --drive <drive> sends --after
<entry> --json`:

```json
{"format": "boom-sends/1", "after": 41, "head": 63,
 "sends": [{"entry": 42, "person": "chuck", "at": 1765281600,
   "notes": [{"note": "3f0c2a9b71de", "claim": "capture-design",
     "version": "5d1e09a2b3c4", "paragraph": 2,
     "selected": {"words": "one worktree", "before": "…", "after": "…"},
     "words": "…the person's words…", "person": "chuck",
     "elaboration": null}]}]}
```

- `sends` holds each counted send after `--after`, the oldest first,
  each note whole. `head` is the log's last entry Boom read. `at` is
  Unix seconds.
- A note's `elaboration` is null where its version's origin names no
  elaboration (a file, or a file in a commit), and otherwise
  `{"repository", "name", "reference"}`, `reference` being
  `elaboration:<repository>/<name>`, the origin flume names for each of
  its places.
- `--after` past the log's last entry is refused: that reader reads
  another store, or a copy ahead of this host's.
- A note is sent once: a send names only the person's notes not yet
  sent (`the-person-sends-the-notes-written-outside-a-round-in-one-act`).

What millpond has to build on:

- `tick.rs` already reads another tool's record, sluice's, for each
  open send's landing (`read_landings`), holding the store only to read
  and to write, the program from `PATH` or `MILLPOND_SLUICE`.
- `take.rs` runs weir's seven steps over capture-contract lines through
  `StoreInbox`, which commits each capture as one `CaptureTaken`, formed
  and checked at the head, the keeper's policy read in its write.
- `store/write.rs` commits through `OpenStore::commit(Vec<Input>)`,
  which takes several events all or none; millpond passes it one today.
- `store/read.rs` lays each event in the store's order and passes over
  one the inbox before it settles, and one it does not know, saying
  "millpond reads no such event".

## Goals / Non-Goals

**Goals:**

- Every note a person sends whose version no elaboration made becomes
  exactly one capture of the drive's inbox, with its own signal, and no
  note is read twice or lost when a tick stops partway or two hosts
  tick at once.
- millpond and flume split each send's notes between them from the
  send alone, so a note reaches one of them and never both.

**Non-Goals:**

- Curation's events and its join of the signal to an intent, flume's
  reading of sends, and each adapter's cursor in the store (proposal,
  Out of scope).
- A note's answer: the elaboration that curation's intent starts.

## Decisions

### 1. The tick reads the sends; no adapter does

`tick.rs` calls a new module, `notes.rs`, after the landings and before
the policy's closes, so a note a rule gathers can close in the same
tick. It reads the position from the drive's store, shuts the store,
runs boom, and then writes one commit per send.

- Not taken: an adapter, declared in the settings with a host and a
  schedule, whose cursor is a file of its host. Its cursor is saved
  apart from the commit of the captures it covers, which
  `a-reader-keeps-its-own-position` names as breaking it, and an
  adapter moved to another host would read every send again. flume
  reads the same feed with its position in its own store; one way to
  read Boom's sends serves both readers.
- Not taken: an adapter in Boom's plugin, as headwater's lives in its
  own. The same cursor, and the split of each send's notes between
  millpond and flume would sit in a third program.
- millpond lists no source (the statement's roles): Boom's sends are
  deliveries to their readers, which the source claim addresses to
  millpond's intake, as sluice's record of a branch is a delivery to
  millpond for its landings.

### 2. A note whose version names no elaboration is millpond's

millpond takes a note where its `elaboration` is null, and leaves it
where it names one. Every elaboration is a flume kind's place, the
origin of each claim it proposes
(`an-elaboration-is-a-flume-kind-that-proposes-claims-to-boom`), so
flume answers each note whose version names one
(`flume-launches-an-elaboration-again-for-the-notes-sent-on-its-work`),
and millpond each other.

- Not taken: asking flume whether one of its places made the version.
  A place ends and its folder goes, so flume's status no longer names
  it, and millpond would call flume for what the send already says.
- A note left is named in its send's `SendRead`, so millpond's store
  shows the whole send, and a note that reaches neither tool can be
  found from it.

### 3. The capture a note becomes

The module writes, for each note it takes, one capture-contract line
and the note's raw file into a fresh raw place, and runs weir's steps
over them as the intake runs any line (9 to 11, 14 to 18):

| Field | Value |
|---|---|
| `key` | `note/<claim>/<note>`: claim names are lowercase words and hyphens, and a note's name is 12 hexadecimal characters, so the key keeps weir's rule |
| `source` | `note` |
| `event_at` | the send's `at`, in RFC 3339, UTC |
| `title` | `A note on <claim>, paragraph <n>` |
| `raw` | `note.json`: `{"send": {"entry", "person", "at"}, "note": <the note as Boom gave it>}` |
| `excerpt.text` | the note's `words`, whole; weir cuts it to the limit and banks the whole as `_excerpt`, as for any own excerpt |
| `excerpt.kind` | `ask` |
| `excerpt.asserted_by` | the note's `person` |
| `excerpt.assertion` | `A note on paragraph <n> of <claim>@<version> waits for a version that answers it.` |
| `excerpt.subjects` | `["note", "<claim>"]` |
| `excerpt.argues_with` | `["<claim>@<version>"]` |
| `excerpt.position` | `paragraph <n>`, and `, "<selected words>"` where the note holds some |

- `ask`: a note asks its author for a version that answers it
  (`a-note-on-a-narrative-reopens-the-elaboration-that-made-it`). Not
  taken: `reaction`, which says nothing of the version the note waits
  for, and `question`, which fits only some notes.
- An own excerpt, so the signal arrives at once (17). Not taken: an
  unread capture for a reader session, which would add nothing to the
  person's own words.
- The keeper's policy reads it as any capture's write (127): a rule
  that matches the source `note` joins it, and otherwise it waits
  unmoved for curation.

### 4. One commit per send, and the position in it

A new `TakeInbox`, `SendInbox`, forms each capture's write at the head
with the writes before it in the same send laid on it, checks it there,
and keeps it rather than committing it. Once weir's steps end with
nothing refused, the module commits, in one `OpenStore::commit`, each
`CaptureTaken` and then one `SendRead`:

```json
{"entry": 42, "person": "chuck", "host": "deneb", "at": "2026-12-09T12:00:00Z",
 "keys": ["note/capture-design/3f0c2a9b71de"],
 "left": ["9a7e5c3b1d20"]}
```

- The position is the greatest `entry` of a `SendRead` the read did not
  pass over, 0 where none. Each send is formed at the head: where the
  head's position is at or after its entry, the send writes nothing.
- Its permission is `millpond.take`, the intake's.
- Not taken: saving Boom's `head` after each read. `head` moves with
  every act of Boom's, so the store would gain an event each tick for
  entries that hold no send; the next read from the last send's entry
  finds the same sends.
- Not taken: one event holding every capture of a send, as
  `CapturesImported` holds an import's. Each capture stays a
  `CaptureTaken`, so the read's rules for a capture, its key held and
  its rule's join after its item's close, hold for a note unchanged.
- Not taken: the position in each `CaptureTaken`. A send whose every
  note is left takes no capture, and its position must still move.

### 5. Every host that ticks reads; no setting names one

The read is safe on any number of hosts: each send is formed at the
head of the host's copy, and a second host's events for a send the
store already read are passed over by the read, the captures by their
keys and the `SendRead` by its entry.

- Not taken: reading on the policy's host alone. A drive with no rule
  has no `[policy] host`, and its notes would reach no one.
- Not taken: a new `[notes] host`. A setting for what the keys and the
  position already make safe, and one more way for notes to be lost
  when it names a host that no longer ticks.

### 6. How boom runs, and what a read that fails leaves

- The program is `MILLPOND_BOOM`, else `boom` on `PATH`, as
  `MILLPOND_FLUME` and `MILLPOND_SLUICE` name theirs. It runs as
  `boom --drive <drive> sends --after <position> --json`, its standard
  input closed, with `BOOM_DRIVE` and `BOOM_REPOSITORY` removed from
  its environment, so `--drive` alone decides its store, as flume's
  claims profile runs it. millpond's drive is boom's: both name a drive
  by its id, `local` with no cloud.
- No boom found: the tick's `notes` says this host has no boom, and it
  is no error. millpond on its own runs with no Boom.
- boom fails, refuses the position, or answers what is not
  `boom-sends/1`: the tick's errors give boom's words, and nothing is
  written. A boom older than 0.38.0 fails `sends` in its own words.
  Not taken: reading `boom --version` first, as flume's claims profile
  does; it is one more process each tick for what boom's refusal
  already says.
- A note weir refuses stops its send: nothing of the send is committed,
  the position stays before it, and each later tick names it in its
  errors. A send stopped is found and fixed; a note skipped is lost.

### 7. The answers

- The tick's answer gains `notes`: `{"read": [{"entry", "keys",
  "left"}], "position"}`, or `{"not_read": "<why>"}`.
- Status gains `notes`: `{"position", "last": {"entry", "host", "at"}}`,
  read from the store, asking boom nothing; `last` is null where no
  send was read.

### 8. The words

- `models/seams/millpond.allium` gains what millpond reads of Boom, an
  external `Send` with its notes and each note's elaboration, and the
  rule that takes a note whose elaboration is null.
- The site's `how-it-fits.mdx` gains Boom's card, `how-it-works.mdx`
  says where a sent note goes with an example of a note's capture, and
  the README names Boom among the family.
- Two claims go to Boom as proposed, this design their provenance:
  `millpond-reads-booms-sends-in-each-tick-with-its-position-in-its-store`
  (decisions 1, 4, 5, 6) and
  `millpond-takes-each-sent-note-whose-version-names-no-elaboration`
  (decisions 2, 3).

## Risks / Trade-offs

- [A note weir refuses holds back every later send] → weir refuses
  only an offer that breaks the contract, and millpond forms each
  field from names Boom checked; each tick's errors name the note.
- [This host's copy of Boom lags the position another host read] →
  boom refuses `--after`, the tick names it, and a later tick reads
  once Boom's copy catches up.
- [Two hosts read the same send at once] → both may commit; the read
  passes over the later events, and status lists them.
- [Adapters keep their cursors on their hosts while this reader keeps
  its position in the store] → the store's first change already named
  the cursors' move into the store as a later change.

## Migration Plan

- The first tick after this lands reads from entry 0, so every note
  sent before it whose version names no elaboration becomes a capture
  once. Nothing is migrated.
- Rollback: a millpond built before this change passes over a
  `SendRead` as an event it does not know, keeps each note's capture,
  and reads no send; a millpond with this change resumes from the
  position.
