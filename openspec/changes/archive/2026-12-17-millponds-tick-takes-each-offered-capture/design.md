# Design

## Context

See proposal.md for why. millpond's store speaks versions 1 and 5
(`store::SPOKEN`), and `store::open::schema` already materializes
`v5.CaptureOffered` into the `acts` table. `MAKERS` names `member` as
the field that names its maker, so a store with a principal takes the
event only from that member. A store with no principal checks no maker.
millpond commits no `v5.CaptureOffered`. The cloud writes it by
millpond's store's own method
(boomdrive-cloud's `the-cloud-writes-each-offered-capture-to-millpond`).

The event, as the pinned `boomdrivedev/schemas` at `ac3cdcf1` gives it:

```text
v5.CaptureOffered  delivery "dlv-3f9c2a7e5b1d4c8a9e0f6b2d7a4c1e85"
                   member "member-7f3a", surface "palette" | "mcp",
                   client "Claude Code" | null, words "…",
                   new_intent true | false, at "2026-12-15T09:00:00Z"
```

`delivery` matches `^dlv-[0-9a-f]{32}$`. `words` holds 1 to 16,384 code
points. The event names no item.

`store::read::lay` falls to its last arm for the event: it is passed
over, why `millpond reads no such event`, and status lists it. The
read's other arms, the take of `take.rs` through the store's own inbox
(`StoreInbox`), and the note intake of `notes.rs` are the paths this
change follows. The note intake forms a capture-contract line for each
note, with its raw file in a raw place of its own, and hands it to
weir's `take`.

weir's capture contract at `7f6a3467`, which millpond pins, has no field
for a new intent. An offer states facts, each a name with a text, a
number, true or false, or a date. A stated fact's name is lowercase
letters, digits, `_` and `-`
(`a-fact-is-a-name-with-values-of-one-of-three-sorts`). weir writes
each fact in the capture's record as `fact: <name> <value as JSON>`, and
a rule reads it, as in `{ fact = "speaker.client", is = true }`. The
offer's own `source` is a fact that a rule reads too.

The accepted invariant
`words-the-control-plane-takes-are-offered-to-the-inbox@8af367163ae0`
ends: "the inbox's copy gains a capture only from what a runner
reports". Since `a-host-has-no-runner@01104ae2c7cf`, what the host runs
is the service manager's tick of millpond
(`the-service-manager-ticks-millpond@86b51d9868a6`), and its take is
that report.

## Goals / Non-Goals

**Goals:**

- Each offer becomes one capture, keyed by its surface and its
  delivery, taken by whichever host ticks first. The tick takes it as
  the intake takes any capture.
- The capture says whether the member marked the words as a new intent,
  in a form that curation and a keeper's rule both read.
- No new event, version or position: the take's own key answers the
  offer.

**Non-Goals:**

- Writing an offer. millpond commits no `v5.CaptureOffered`.
- Taking an offer anywhere but in the tick.

## Decisions

### 1. A take answers its offer by its key

An offer waits while the inbox holds no capture under
`<surface>/<delivery>`. The take's `v5.CaptureTaken` holds that key, so
it marks the offer taken, and nothing else records it. The inbox holds
at most one capture for each key (9, 10), so a second tick, a second
host, or a second offer of one delivery takes nothing more. Of two
`v5.CaptureTaken` of one key from two hosts, the read lays the first
and passes the second over, as it does for any key.

- Not taken: a reader's position in the store, as Boom's sends keep in
  `v2.SendRead` (`a-reader-keeps-its-own-position`). The offer is an
  event of millpond's own store, and the key already holds the fact
  that a position would hold a second time.
- Not taken: an event or a field that names the offer that a take
  answers. Each needs a version of the store's schema, which the cloud
  leads, and the key says the same.

### 2. The read keeps each offer

`store::read::lay` gets an arm for `v5.CaptureOffered`. It lays no
record and passes nothing over. It keeps the offer, with its sequence
and every field, in `Read::offers`, in the store's order. `Read`
answers the offers that wait: those whose key the inbox does not hold,
one for each key, the first in the store's order. The tick takes them,
and status gives them as `offers`, with the key, the member, the
surface, the mark and the time.

### 3. The capture's key, source, title and time

The key is `<surface>/<delivery>`, as the claim gives it. The source is
the surface, `palette` or `mcp`. A capture's key then starts with its
source, as `release/…` and `note/…` do. A rule or a report can tell
the palette from the MCP server by the source alone. The event time is
the offer's `at`. The capture has no title and no link, since the offer
gives none (12). It comes in through the intake (`CameIn::Intake`), so
its event names no adapter (13).

- Not taken: one source, such as `offer`, for both surfaces. A rule
  could then tell the surfaces apart only by a fact of its own.
- Not taken: a title from the words' first line. millpond reads no
  meaning into what a capture says, and statement 12 gives the title
  as the offer gives it.

### 4. The own signal

The own excerpt holds the words whole, of the kind `ask`, asserted by
the member's id, at the position `words`, which is the field of
`offer.json` where they stand. Its subjects are the surface, and it
argues with no claim. Its assertion says who asks, and where:

| surface | client | assertion |
|---|---|---|
| `palette` | any | `<member> asks this in the palette.` |
| `mcp` | `Claude Code` | `<member> asks this through Claude Code.` |
| `mcp` | null | `<member> asks this through the MCP server.` |

The note intake's assertion also says where the words stand. The excerpt
is the words, so the assertion does not repeat them. weir cuts the
excerpt by the inbox's limit as it cuts any excerpt, and banks the whole
text as `_excerpt` (18, 19).

### 5. The mark is the stated fact `new_intent`

The capture states `new_intent` as `true` or `false`, the offer's own
field and its own name: `fact: new_intent true`. The claim
`intent-marks-a-capture-as-a-new-intent@73d384de6ab3` says: "The mark
is a fact of the offer that the capture states, never a word read from
the text". A stated fact is that, in weir's contract as it stands.
Curation reads it with the capture's other facts, and a keeper's rule
can match it, as in `{ fact = "new_intent", is = true }`.

- `false` is stated too, so a capture that is not marked is told apart
  from one that came from a source with no mark.
- Not taken: a field of weir's capture record. That is a change of
  weir's capture contract and a new major of its format, for a fact
  that the contract already carries.

### 6. The offer, whole, is the raw material

The capture's raw material is `offer.json`: the offer's fields as the
store holds them, pretty-printed with a closing newline, as the note
intake banks `note.json`. Each offer is formed in a raw place of its
own, under a temporary folder, at the folder of its key. weir's take
banks it under `<bank>/<surface>/<delivery>/` before the capture's
write, and the capture's pointer names the host (14 to 16). The member,
the client and the time then stand in the material, beside the excerpt.

- Not taken: no raw material. The capture would then hold no pointer,
  and the offer's fields would stand only in the store's event, which
  no reader of the capture reads.

### 7. Where the tick takes them, and how

`tick::tick` takes the offers after `run_due` and before
`read_landings`. Taking them asks no other tool. Because they come
before `close_due`, a rule whose window has come closes an item that
gathered an offer in the same tick. The tick's answer gives `offers`,
the key of each offer taken, after `ran`.

`offers::take_waiting` holds the store once for every offer. Within
that hold no adapter, flume, sluice or boom runs
(`a-millpond-command-opens-its-store-only-to-read-or-write-it`). It
reads the head, forms each offer that waits, and hands each to weir's
`take` alone, with its own raw place, through the store's own inbox.
Each offer is then one write of its own, formed at the head (104), with
the keeper's policy at the head read in it (127). `Taker::take_lines`
is split into a part that holds the store and one that takes lines
through a store that is held already. The offers' take calls the second
part.

A refusal of weir's, in the take's report, goes to the tick's errors as
`<key>'s offer: <why>`. weir's take discards what it banked for the
offer, nothing is committed, and the next offer is taken. The offer
still waits, so the next tick tries it again (8).

- Not taken: one commit of every offer, as a send of Boom's is one
  commit. A refused offer would then stop the others, which statement 8
  forbids, and no position moves with them.
- Not taken: taking offers on the policy's host alone. Every host that
  ticks the drive takes them, as it reads Boom's sends, so an offer
  waits only while no host ticks.

### 8. Only the tick takes an offer

`land`, `run`, `status`, `items` and `settings` each read the store as
they do now. None of them calls `offers::take_waiting`. This is the
`the-service-manager-ticks-millpond` rule as millpond holds it. The
tick that the service manager runs is the one place that takes an
offer.

## Risks / Trade-offs

- [An offer that weir refuses repeats its error at every tick] → The
  tick names its key and why each time, until the host's cause, such as
  a bank that cannot be written, is fixed. The offer stays in the store,
  so nothing is lost.
- [Two hosts each take one offer while neither syncs] → Each commits a
  `v5.CaptureTaken`. The read lays the first and passes the second over,
  and the second host's bank keeps an `offer.json` that no capture
  names. millpond never deletes banked material (103). This is the same
  as any key that two hosts take.
- [The words are longer than the inbox's limit] → weir cuts the excerpt
  and banks its whole text as `_excerpt`, and `offer.json` holds the
  words whole.
- [A drive whose store has no backend] → Only the cloud writes an
  offer, so such a store holds none, and its tick takes none.
- [Tests need an offer in the store] → The tests commit
  `v5.CaptureOffered` to a store with no principal, which checks no
  maker. The end-to-end tests commit it to the drive `local`'s store
  before they run the binary.

## Migration Plan

The change lands through sluice, and timber releases it. A host that
takes the release takes, at its next tick, each offer that waits in its
store's copy, offers written before the release among them. No event is
rewritten. A rollback is the release before, whose read passes each
offer over and keeps each capture that was already taken.
