# Proposal

## Why

Words that a member offers are never dropped, and one delivery makes one
capture (`words-the-control-plane-takes-are-offered-to-the-inbox@8af367163ae0`;
9, 10). The change `millponds-tick-takes-each-offered-capture` kept that
rule: an offer waited while the inbox held no capture of its key. The
change `millpond-proposes-each-new-intent-capture-to-curation` moved the
offer into the table `offers`, and answered its row by the first
`v5.CaptureTaken` of its key alone. Two things then break the rule:

- A key that an import holds, by `v1.CapturesImported`, answers no row.
  The offer waits for ever, and each tick hands it to weir's take, which
  counts it as held and writes nothing (9, 10).
- A take that the read does not lay as the inbox's capture still
  answers the row. The offer no longer waits, while the inbox holds no
  capture of its key, so its words are lost.

The design's ruling on batch 279: an offer is marked taken only in the
write that holds a capture of its key, or when the inbox already holds a
capture of that key. A take that weir refuses for any other reason leaves
the offer waiting, names the reason, and is tried again at each tick (8).

## What Changes

- millpond's store gets a third table, `held`: one row for each key
  whose capture the read lays, from the first write in the store's order
  that lays it, a `v5.CaptureTaken` or a `v1.CapturesImported`, with that
  write's sequence, host and time. A write that the read passes over, as
  its key or one of its keys is held already, adds no row, as the read
  lays nothing of it.
- The row of `offers` of a key is answered by the row of `held` of that
  key, before or after the offer: `taken_as` the key, `taken_by` the
  write's host and `taken_at` its time. No other event answers it.
- An offer waits while its row names no capture of its key. The tick and
  status read the waiting offers from the table as before.
- A refused take is unchanged: the offer waits, the tick names its key
  and why in its errors, and the next tick tries it again (8).
- The site says that the row is answered by the write that holds the
  capture of the key, a take or an import, and that an offer waits while
  the inbox holds no capture of its key.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `drive-store`: the store keeps each key that its inbox holds in its
  table `held`. The row of `offers` is answered by the write that holds
  a capture of its key, and an offer waits while its row names none.

## Out of scope

- A record in the store of an offer's refused take, and the attention
  line that the drive's page raises for an offer whose take no retry can
  pass (`an-unreadable-capture-is-an-attention-line@c837d36d271a`). The
  page reads only the store, and versions 1 to 5 of the store's schema
  hold no refusal. The record waits on a version of the schema, which
  boomdrive-cloud leads, and the attention line on boomdrive-cloud's
  page. Until then the tick names each refusal in its errors at each
  tick, as statement 8 asks of its report.
- The page's own tables of millpond's store, which boomdrive-cloud
  builds.

## Impact

- `crates/millpond/src/store/open.rs`: the table `held`, the
  materializers of `v5.CaptureTaken`, `v1.CapturesImported` and
  `v5.CaptureOffered` that fill it and answer `offers` from it, and their
  tests.
- `crates/millpond/src/store/read.rs` and `offers.rs`: comments, and
  tests of an offer whose key an import holds.
- `crates/millpond/src/store/fixture.rs`: an import of several keys.
- `crates/millpond/tests/end_to_end/offers.rs`: an import of an offer's
  key, through the binary.
- `site/src/content/docs/how-it-works.mdx`: the paragraph of the table
  `offers`. `README.md` names no taken state and does not change.
- Boom: the next version of the narrative
  `millponds-store-for-each-drive`, with each claim that it includes at
  its accepted version, and its tables as they are.
- No dependency and no schema change. A host's first opening by the new
  build fills `held` and `offers` again from the store's events
  (`every-copy-of-a-stores-tables-names-the-build-that-filled-them`).
