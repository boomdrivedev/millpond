# Design

## Context

See proposal.md for why. How things stand now:

- `store::open::schema` has two tables. `acts` holds each event by its
  sequence. `offers` holds one row for each key, `<surface>/<delivery>`,
  from the first `v5.CaptureOffered` of the key.
- The materializer of `v5.CaptureTaken` answers the row of its key,
  `args.key`, where `taken_as` is null. The materializer of
  `v5.CaptureOffered` answers its new row from the first
  `v5.CaptureTaken` of its key that `acts` holds before it.
  `v1.CapturesImported` answers no row.
- `store::read::lay` lays the inbox from `acts`. It passes over a
  `v5.CaptureTaken` whose key the inbox holds, and a
  `v1.CapturesImported` of which any key is held, and lays nothing of
  either. It passes over each `v1.CaptureTaken`. So a capture of a key
  comes into the inbox only from a `v5.CaptureTaken` or a
  `v1.CapturesImported` that the read lays, by its record
  `inbox/captures/<key>/capture.rec`.
- `Read::waiting` gives each row of `offers` whose `taken_as` is null.
  `offers::take_waiting` hands each to weir's take, one write each. weir
  counts an offer whose key the inbox holds as held, and writes nothing
  (9).

## Goals / Non-Goals

**Goals:**

- The row of `offers` names a take exactly when the inbox holds a
  capture of its key, as the read lays it.
- The table comes from the events alone, by LiveStore's materializers
  (`tables-are-livestores-wherever-they-are-read`).

**Non-Goals:**

- A record of a refused take in the store, and the page's attention line
  for it. Both wait on boomdrive-cloud (proposal, Out of scope).
- A change of the read, of weir's take, or of the tick's errors.

## Decisions

### 1. The table `held` holds each key whose capture the read lays

`store::open` gets the table `HELD`, beside `ACTS` and `OFFERS`, with the
columns `key` (primary key), `seq`, `host` and `at`. The materializers
of the two events that lay a capture fill it, by the read's own rule:

| event | the read lays it when | rows of `held` |
|---|---|---|
| `v5.CaptureTaken` | no row of `held` names its `key` | each key whose `capture.rec` its records hold |
| `v1.CapturesImported` | no row of `held` names any of its `keys` | each key whose `capture.rec` its records hold |

Each row names the write's sequence, its host and its time. The key of a
capture comes from the place of its record, as weir's `Place::of` reads
it, so the row says that the write holds the capture. One statement
inserts the rows: an `INSERT … SELECT` over `json_each` of the keys,
whose `NOT EXISTS` reads `held` before it writes, and which ignores a
conflict on `key`. A later write of a held key adds no row.

- Not taken: answering `offers` in SQL over `acts` alone. An import is
  laid only while none of its keys is held, and that depends on each
  import before it. SQLite's recursive query can not read its own rows
  in a `NOT EXISTS`, so `acts` alone can not give it.
- Not taken: the read's held keys put into `offers` at each read. The
  taken state is then in no table, and no other reader of the tables
  can find it.
- Not taken: each record of `capture.rec` in any event counted as held.
  An import that the read passes over holds records of keys that the
  inbox does not hold. Their offers would no longer wait, and their
  words would be lost.

### 2. The row of `held` answers the row of `offers`, in either order

The materializers of `v5.CaptureTaken` and `v1.CapturesImported`, after
their rows of `held`, update each row of `offers` whose key a row of
`held` of their own sequence names, and whose `taken_as` is null. The
materializer of `v5.CaptureOffered`, after its row, answers it from the
row of `held` of its key, where one is. The row takes `taken_as` the
key, `taken_by` the host and `taken_at` the time of that row of `held`.
No other event answers a row.

So an offer whose key a take or an import holds, before or after the
offer, waits no more. A take or an import that the read passes over
writes no row of `held`, and answers no row of `offers`.

### 3. A refused take waits, unchanged

weir's take refuses an offer, such as one whose bank the host can not
write, and commits nothing. No row of `held` is written, so the offer
still waits. `offers::take_waiting` names its key and why in the tick's
errors, and the next tick takes it again (8). An offer that weir counts
as held is not waiting, since the row of `held` of its key answers it.

## Risks / Trade-offs

- [A third table on each host] → It holds one short row for each
  captured key. LiveStore fills it from the events at each build's first
  opening, as it fills the others.
- [The insert reads the table that it writes] → SQLite computes the
  `SELECT` of an `INSERT` that reads its own table before it writes any
  row, so an import of two keys writes both. The test of an import of
  two keys holds it.
- [Hosts on the older build] → Their tables are their own, and their
  build names them. A host on the older build keeps an offer whose key
  only an import holds waiting, as before.

## Migration Plan

The change lands through sluice, and timber releases it. On each host,
the first opening by the new build finds its tables filled by another
build, and builds them again from the store's events, `held` among them
(`every-copy-of-a-stores-tables-names-the-build-that-filled-them`). No
event is written or rewritten. A rollback is the release before, which
builds its own tables again.
