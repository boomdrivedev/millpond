# Proposal

## Why

A member marks words as the start of a new intent with `/intent` in the
palette or `intent` on the cloud's MCP tool, and curation proposes the
marked capture as one intent
(`intent-marks-a-capture-as-a-new-intent@73d384de6ab3`). A tick already
takes each offer as a capture that states `new_intent`. But nothing that
millpond gives curation tells a marked capture from any other, so the
member's new intent can be lost among the other unmoved signals. Each
offer also exists only as a row of `acts` that each read scans whole,
while every table of a work store is a LiveStore table made by a
materializer (`tables-are-livestores-wherever-they-are-read@d591d82419d0`).
No table holds an offer or the take that answered it.

## What Changes

- millpond's store gets a second table, `offers`: one row for each key,
  `<surface>/<delivery>`, from the first `v5.CaptureOffered` of the key
  in the store's order. The row holds the offer's fields and its
  sequence. The first `v5.CaptureTaken` of the key, before or after the
  offer, fills `taken_as`, `taken_by` and `taken_at`.
- The read takes the offers from that table, in the order of their
  sequences. An offer waits while its row names no take. The tick and
  status read the waiting offers from the table and act as before.
- `millpond items --json` gives `new_intents`: each capture that states
  `new_intent` as `true` and holds an unmoved signal. Each one is listed
  as one intent for curation to propose, with its key, source, event
  time and unmoved signals, the oldest first.
- A capture whose signals all stand moved, a rule's move among them, is
  in no `new_intents` (35). The mark is read from the capture's stated
  fact alone, never from its words. A capture of any source that states
  it is read alike (`every-source-reaches-the-inbox-as-a-capture@78304cfc8130`).
- The mark starts no work. The listing writes nothing, and no tick,
  rule, close or send acts on the mark.

## Capabilities

### New Capabilities

- `new-intents`: how millpond proposes to curation each capture marked
  as a new intent, as one intent. It covers which captures it gives,
  with which signals and in what order, what leaves them out, and that
  the mark starts no work.

### Modified Capabilities

- `drive-store`: the store keeps each offer in its `offers` table, with
  the take that answered it. The read takes its offers from that table,
  and an offer waits while its row names no take.

## Out of scope

- Curation's own proposal of the intent in Boom, by
  `boom intent propose` on Boom's `bolt/boom-keeps-each-intent`, and
  the join that records it as curation's move. These wait on millpond's
  session tools, `signals` and `moves` over `millpond mcp` (plan step
  P4). They also wait on the version of millpond's store schema that
  holds curation's moves and batches, which boomdrive-cloud leads. No
  version from 1 to 5 holds a batch or a move by curation.
- The person's accept, reject or split of the proposed intent. Boom
  keeps these (`a-person-accepts-rejects-or-splits-an-intents-version`).
- The page's `offers` table and the cloud's own tables of the store.
  boomdrive-cloud builds them in its change to the page's tables of
  millpond's store.
- `/intent` in the palette and `intent` on the MCP tool, which set
  `new_intent` on the offer. These are boomdrive-cloud's changes to the
  palette and to the MCP tool `capture`.
- The item that the words were said on, which `v5.CaptureOffered` does
  not name. This waits on the version of the store's schema that adds it.

## Impact

- `crates/millpond/src/store/open.rs`: the `offers` table, its
  materializers for `v5.CaptureOffered` and `v5.CaptureTaken`, and a
  read of its rows.
- `crates/millpond/src/store/read.rs`: `Read::offers` comes from the
  table, `Read::waiting` from its rows with no take, and `lay` keeps no
  offer.
- `crates/millpond/src/offers.rs` and `status.rs`: the offers that wait
  come from the table, with no other change.
- `crates/millpond/src/items.rs`: `new_intents` in the answer of
  `millpond items`.
- `crates/millpond/tests/end_to_end/offers.rs`: a marked offer taken by
  a tick and listed as a new intent.
- `site/src/content/docs/how-it-works.mdx` and `README.md`: the
  `offers` table and the new intents that `items` gives.
- Boom: a proposed version of the narrative
  `millponds-store-for-each-drive`, which says today that millpond on a
  host builds no table and that no table holds an offer.
- No dependency and no schema change. The store speaks versions 1 and
  5 as before. A host's first opening by the new build fills `offers`
  from the store's events
  (`every-copy-of-a-stores-tables-names-the-build-that-filled-them`).
