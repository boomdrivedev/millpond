# Design

## Context

See proposal.md for why. The change `millponds-tick-takes-each-offered-capture`
made each tick take each `v5.CaptureOffered` that waits, as a capture
keyed `<surface>/<delivery>` with one own signal of the kind `ask`. That
capture states the fact `new_intent`, `true` or `false`, as the offer
marks it (offer-intake). How things stand now:

- `store::open::schema` has one table, `acts`: each event by its
  sequence, with its name and arguments. Every event's materializer
  writes its row there.
- `store::read::lay` lays the inbox from `acts`. Its arm for
  `v5.CaptureOffered` keeps each offer in `Read::offers`, in memory, in
  the store's order. `Read::waiting` gives the first offer of each key
  that the inbox does not hold. The tick's `offers::take_waiting` and
  `status` read the offers that wait from it.
- `millpond items --json` gives `{"drive", "items"}` from
  `items::answer`, read at one head. `items::unmoved` counts unmoved
  signals by source for status.
- weir's `InboxAt` gives each capture with its stated facts
  (`Facts::get`), its signals, and each signal's standing move.
  `InboxAt::unmoved` gives each signal with no standing move and its
  capture's event time.
- millpond holds no curation tool. The session tools `signals` and
  `moves` over `millpond mcp` are plan step P4, and none is built. The
  store's schema, versions 1 to 5, holds no curation move, no batch and
  no proposed intent. Boom keeps each intent and its versions, on Boom's
  `bolt/boom-keeps-each-intent`: `boom intent propose`, then a person's
  accept, reject or split.
- The research talk of 2026-12-14 asks millpond for this:
  "A capture marked as a new intent is proposed to curation as one; the
  `offers` table". Its drawing of the store gives `offers` the columns
  delivery, member, surface and client, words, new_intent, offered_at
  and taken_as. It shows `CaptureOffered` filling the table, with
  `CaptureTaken` marking a row taken
  (blueprints `design/research/2026-12-14-reports-and-updates.html`,
  section 10).
- Boom's narrative `millponds-store-for-each-drive@3b49ce6e4a45` says
  that millpond on a host builds no table. It also says that no table
  holds an offer.

## Goals / Non-Goals

**Goals:**

- Each offer, and the take that answered it, is a row of a LiveStore
  table of millpond's store, made from the events alone.
- Curation gets each marked capture as one intent that is ready to
  propose, apart from the other unmoved signals, from the inbox alone.
- The mark changes no take, no rule's move and no send.

**Non-Goals:**

- Writing a move, a batch or an intent. millpond judges nothing (I2),
  and the store has no event that holds curation's act.
- A new command or a new surface.

## Decisions

### 1. Each offer is a row of `offers`, one for each key

`store::open` gets the table `OFFERS`, beside `ACTS`, and `schema()`
registers it. Its columns, each named as the event names its field
(`names-use-the-domains-terms`):

| column | from |
|---|---|
| `key` (primary key) | `<surface>/<delivery>` |
| `seq` | the offer's sequence in the store |
| `delivery`, `member`, `surface`, `client`, `words`, `new_intent`, `at` | the `v5.CaptureOffered` |
| `taken_as`, `taken_by`, `taken_at` | the first `v5.CaptureTaken` of the key: its `key`, `host` and `at`; null while none |

The materializer of `v5.CaptureOffered` writes its `acts` row as now,
and inserts the offer's row, ignoring a conflict on `key`. The first
offer of a key in the store's order keeps the row, so a second offer of
one delivery changes nothing (9, 10). The research names the offer's
time `offered_at`. The column takes the event's own name, `at`, since a
concept has one word in events and columns alike.

- Not taken: the offers kept only in the read's memory, as now. Each
  read scans every event for them, and no reader of the tables, a page's
  or a curation tool's, can find an offer or its take
  (`tables-are-livestores-wherever-they-are-read`).
- Not taken: tables of the inbox's records, such as captures and
  signals, made in SQL. An offer is an event of millpond's store, never
  a record of weir's. The read keeps laying weir's records, as
  `millponds-inbox-is-weirs-records-laid-in-its-stores-order` decides,
  so no rule of weir's records is written a second time.

### 2. The first take of the key answers the row, in either order

The materializer of `v5.CaptureTaken` writes its `acts` row and updates
the row of its key where `taken_as` is null, to its `key`, `host` and
`at`. A later take of the key, from another host, finds the row
answered and changes nothing, as the read passes that take over.

A take can come before its offer: a caller may land a line keyed
`palette/<delivery>` before the cloud's offer of that delivery reaches
the store. So the materializer of `v5.CaptureOffered` also answers its
new row from the first `v5.CaptureTaken` of its key that `acts` already
holds. It does this in SQL over `acts` within its own statements, so it
needs no query of the materializer's context. Then the row says what
the inbox says: the key is taken.

- Not taken: a row answered only by a take after its offer. An offer
  whose key a caller landed first would wait for ever. Each tick would
  hand it to weir's take, which writes nothing for a key it holds.
- Not taken: an event or a field that names the offer that a take
  answers. That needs a version of the store's schema, which the cloud
  leads, and the key says the same.

### 3. The read takes its offers from the table

`store::open` gets `offers(store)`, which reads each row of `offers` in
the order of `seq`, as `acts(store)` reads `acts`. `store::read::read`
reads them beside the laid inbox and fills `Read::offers`. `lay`'s arm
for `v5.CaptureOffered` lays nothing, passes nothing over and keeps no
offer. `Read::waiting` gives each row whose `taken_as` is null.
`Offered` gains the take's three fields. `offers::take_waiting`, the
tick and `status` keep their code and their answers.

Each read still holds the store for its own act alone
(`a-millpond-command-opens-its-store-only-to-read-or-write-it`). The
table and `acts` come from one leader, so they agree at one head.

### 4. `millpond items` proposes each marked capture as one intent

`items::new_intents(inbox)` gives one entry for each capture of the
inbox whose stated fact `new_intent` holds the value `true`, and that
holds a signal of `InboxAt::unmoved`:

```json
{"drive": "local", "items": [], "new_intents": [
  {"capture": "mcp/dlv-8b2e4d6f0a1c3e5b7d9f2a4c6e8b0d13",
   "source": "mcp", "event_at": "2026-12-15T09:05:00Z",
   "signals": [{"signal": "mcp/dlv-8b2e4d6f0a1c3e5b7d9f2a4c6e8b0d13#1",
                "asserted_by": "member-7f3a",
                "excerpt": "Globex wants orders exported as CSV"}]}
]}
```

`items::answer` gives it after `items`. The entries are ordered by
event time, compared as instants, then by key (42). Each one is one
intent: curation proposes it whole, with no other signal joined, and a
person answers it in Boom with accept, reject or split
(`intent-marks-a-capture-as-a-new-intent`,
`a-person-accepts-rejects-or-splits-an-intents-version`). The function
reads the inbox alone. So the session tools of plan step P4 can serve
the same entries over MCP from the same core (64).

- Not taken: millpond writes curation's proposal, a proposed batch of
  one join, at the take. The store holds no batch or move by curation,
  and only a new version of its schema could. Which signals join into
  which intent is also curation's to decide, by the actors of section 2.
- Not taken: millpond proposes the intent in Boom. Boom keeps each
  intent, and curation proposes it (`boom-keeps-each-intent`). A tick
  that ran boom to propose would also judge what the words are worth
  (I2).
- Not taken: a built-in rule of millpond's that matches the mark. A
  rule is the keeper's (128), and its outcome is a launch, a person's
  turn or a drop. It gathers many captures into one item over its
  window, where the mark asks for one intent for each capture.
- Not taken: the entries in `millpond status`. Status says how the
  inbox stands on this host, and `items` lists the work that curation
  and the operator read.
- Not taken: a new command, `millpond intents`. It would be a second
  listing of the same read, and the session tools will serve the entries
  over MCP.

### 5. The mark is the capture's stated fact

A capture is in `new_intents` where its stated fact `new_intent` holds
`true`. The listing reads the capture's facts, never its words or its
source. So the palette's and the MCP server's captures are read alike,
and so is a capture that any caller's line states the mark on
(`every-source-reaches-the-inbox-as-a-capture`). Curation reads the
fact with the capture's other facts, as the offer-intake decided.

- Not taken: the marked rows of `offers`. Curation reads captures, and
  a reader of the inbox would then read the palette's and the MCP
  server's words in a way that it reads no other capture.

### 6. Only unmoved signals, and no work

An entry holds only signals with no standing move. A capture whose
signals all stand moved is in no entry (35, 129). A keeper's rule can
still match the mark, as in `{ fact = "new_intent", is = true }`. Its
move at the take then stands, and the capture is the rule's work, never
a new intent. The mark starts no work: the take, the tick's closes and
sends, and `items` act on no mark. `items` reads the store once and
commits nothing (`every-source-reaches-the-inbox-as-a-capture`).

## Risks / Trade-offs

- [A signal stays a new intent after curation proposes it in Boom] →
  Until curation's join is written to the store, which waits on the
  schema version and on plan step P4, the capture stays in
  `new_intents`. Curation reads Boom's intents before it proposes again
  (`one-proposal-of-an-intent-waits-on-a-person-at-a-time`). The listing
  never moves a signal, so nothing is lost.
- [A take that weir's read refuses to lay] → The row still names the
  take, while the inbox does not hold the capture, so the offer no
  longer waits. A `v5.CaptureTaken` holds the records that weir formed
  at the head. The read lays it or passes it over as a key held, and
  either way the key is taken.
- [Hosts on the older build] → They keep their in-memory offers and
  their answers, since the events are the same. Each host's tables are
  its own, and its build names them.
- [A materializer's SQL over `acts`] → It reads only rows that came
  before it in the store's order. LiveStore runs the materializers again
  in that order when it rebases or builds the tables again, so the row
  comes out the same.

## Migration Plan

The change lands through sluice, and timber releases it. On each host,
the first opening by the new build finds its tables filled by another
build. It builds them again from the store's events before anything
reads them, `offers` among them
(`every-copy-of-a-stores-tables-names-the-build-that-filled-them`). No
event is written or rewritten. A rollback is the release before, which
builds its own tables again, keeps no use of `offers`, and reads the
offers from `acts` as it did.
