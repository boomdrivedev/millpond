# Proposal

## Why

A member's words from the drive's palette, or from their agent through
the cloud's MCP server, reach the drive's inbox as an offer: a
`v5.CaptureOffered` of millpond's store, which the cloud writes for the
member, keyed by its delivery
(`words-the-control-plane-takes-are-offered-to-the-inbox@8af367163ae0`,
`every-source-reaches-the-inbox-as-a-capture@78304cfc8130`). A host has
no runner (`a-host-has-no-runner@01104ae2c7cf`), and the host's service
manager runs millpond's tick of each drive that the host names
(`the-service-manager-ticks-millpond@86b51d9868a6`), so the tick is
where a host takes an offer. millpond's store already speaks version 5,
but its read passes each offer over as an event that millpond does not
read. Status lists it as passed over, and the words never become a
capture that curation, the rules and the reports read.

## What Changes

- Each tick of a drive, on any host that ticks it, takes each
  `v5.CaptureOffered` of the drive's store that no take answers, the
  oldest first. It takes them after the adapters' runs, and before the
  landings, Boom's sends and the policy's closes.
- A take answers an offer by its key, `<surface>/<delivery>`. The take
  is one `v5.CaptureTaken` that names the host, with no adapter, taken
  as the intake takes any capture: one write of its own, with a rule's
  move or wait (27, 104, 127).
- The capture is keyed `<surface>/<delivery>`. Its source is the
  surface, its event time is the offer's time, and it has no title and
  no link (12). Its own signal is the words whole, of the kind `ask`,
  asserted by the offer's member. It states the fact `new_intent`,
  `true` or `false`, as the offer marks it
  (`intent-marks-a-capture-as-a-new-intent@73d384de6ab3`).
- The host that takes the offer banks it, as the store holds it, as
  the capture's raw material `offer.json` (14 to 16).
- A delivery makes one capture, however often a tick reads its offer.
  An offer whose key the inbox holds no longer waits, and two offers of
  one key make one capture (9 to 11).
- An offer that weir refuses is named in the tick's errors with why.
  Nothing is committed for it, and it waits for the next tick (8).
- The read keeps each offer and passes none over. Status gives each
  offer that waits, and the tick's answer gives the key of each offer
  it took.
- Only millpond's tick takes an offer: no other command of millpond's,
  and no resident of another tool.

## Capabilities

### New Capabilities

- `offer-intake`: how a tick takes each offer of the drive's store that
  no take answers, as a capture with its own signal: its key, its
  source, its signal, its mark, its raw material, its one event, and
  what a refusal leaves.

### Modified Capabilities

- `drive-store`: the read keeps each `v5.CaptureOffered` and passes
  none over, and an offer waits while the inbox holds no capture under
  its key.
- `command-line`: the tick's answer names the offers it took, and
  status gives each offer that waits.

## Out of scope

- The cloud's write of each offer, by its delivery, and its Inbox
  page's offer that waits for a host. These are boomdrive-cloud's
  change `the-cloud-writes-each-offered-capture-to-millpond`.
- The item that the words were said on, and a channel's text, a
  non-member's ask or a forwarded message. `v5.CaptureOffered` names no
  item, and its surface is `palette` or `mcp` alone. Each waits on the
  version of millpond's store schema that adds it to the offer, and on
  the change that takes that version.
- Curation's proposal of a marked capture as a new intent. Curation
  reads the fact `new_intent` that this change states; its proposal is
  curation's own change.
- The service manager's timer, which boomdrive's set owns
  (`the-service-manager-ticks-millpond`).

## Impact

- `crates/millpond/src/offers.rs` (new), and `lib.rs`, which names it.
- `crates/millpond/src/store/read.rs`: the read keeps each offer, and
  gives each that waits.
- `crates/millpond/src/take.rs`: a take of one line through the store
  that a caller holds, from a raw place of its own.
- `crates/millpond/src/tick.rs` and `status.rs`: the tick takes the
  offers, and status gives each that waits.
- `crates/millpond/tests/end_to_end/`: a new `offers.rs`, and a helper
  in `common.rs` that commits an offer to the drive's store.
- `site/src/content/docs/how-it-works.mdx`: words that a member
  offers.
- No dependency and no schema change: the store speaks version 5
  already, and millpond commits no `v5.CaptureOffered`.
