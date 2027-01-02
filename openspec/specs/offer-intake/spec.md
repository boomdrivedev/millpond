# offer-intake Specification

## Purpose
How a tick takes the words that a member offers to a drive's inbox from
the palette or through the cloud's MCP server: each `v1.CaptureOffered`
of the drive's store that no take answers becomes one capture with its
own signal, of the kind `ask`, asserted by the member
(`words-the-control-plane-takes-are-offered-to-the-inbox`,
`every-source-reaches-the-inbox-as-a-capture`).

## Requirements

### Requirement: A tick takes each offer that waits

Each tick of a drive, on any host that ticks it, SHALL take each offer
of the drive's store that waits, the oldest first in the store's order,
after the adapters' runs and before the landings, Boom's sends and the
policy's closes. The tick's answer SHALL give the key of each offer it
took (`the-service-manager-ticks-millpond`, `a-host-has-no-runner`; 27).

#### Scenario: An offer from the palette taken

- **WHEN** the drive `local`'s store holds the `v1.CaptureOffered` of the delivery `dlv-3f9c2a7e5b1d4c8a9e0f6b2d7a4c1e85` by `member-7f3a` from the palette, and `millpond tick --drive local` runs on `deneb`
- **THEN** the inbox holds the capture `palette/dlv-3f9c2a7e5b1d4c8a9e0f6b2d7a4c1e85`, and the tick's answer's `offers` names that key

#### Scenario: Two offers taken in the store's order

- **WHEN** the store holds the offer of `dlv-3f9c2a7e5b1d4c8a9e0f6b2d7a4c1e85` from the palette, then the offer of `dlv-8b2e4d6f0a1c3e5b7d9f2a4c6e8b0d13` from `mcp`, and a tick runs
- **THEN** the tick's `offers` names `palette/dlv-3f9c2a7e5b1d4c8a9e0f6b2d7a4c1e85`, then `mcp/dlv-8b2e4d6f0a1c3e5b7d9f2a4c6e8b0d13`

#### Scenario: An offer that only the cloud holds

- **WHEN** the drive's object in the cloud holds the palette's offer of `dlv-3f9c2a7e5b1d4c8a9e0f6b2d7a4c1e85`, and the first tick of a host that keeps no copy of the store runs
- **THEN** the tick's `offers` names `palette/dlv-3f9c2a7e5b1d4c8a9e0f6b2d7a4c1e85`

### Requirement: An offer's capture is keyed by its surface and its delivery

An offer's capture SHALL be keyed `<surface>/<delivery>`, of the source
that is the offer's surface, `palette` or `mcp`, with the offer's `at`
as its event time. It SHALL have no title and no link, since the offer
gives none, and it SHALL come in through the intake, taken by the host
that ticked (7, 12, 13).

#### Scenario: The capture's record

- **WHEN** a tick on `deneb` takes the palette's offer of `dlv-3f9c2a7e5b1d4c8a9e0f6b2d7a4c1e85` made at `2026-12-15T09:00:00Z`
- **THEN** the `capture.rec` of `palette/dlv-3f9c2a7e5b1d4c8a9e0f6b2d7a4c1e85` names the source `palette`, the event time `2026-12-15T09:00:00Z`, `came_in: intake` and the machine `deneb`, and holds no `title` and no `url`

### Requirement: An offer's own signal is the member's ask

An offer's capture SHALL have one own signal: its excerpt the offer's
words whole, of the kind `ask`, asserted by the offer's member, its
subjects the surface, arguing with nothing, at the position `words`. Its
assertion SHALL be `<member> asks this in the palette.` for `palette`,
and `<member> asks this through <client>.` for `mcp`, or `through the
MCP server.` where the offer names no client. The inbox's limit SHALL
cut the excerpt as it cuts any (17, 18, 19).

#### Scenario: The palette's words

- **WHEN** a tick takes the palette's offer of `dlv-3f9c2a7e5b1d4c8a9e0f6b2d7a4c1e85` by `member-7f3a`, whose words are `Globex asked whether exports can run nightly`, with no policy
- **THEN** the inbox holds the one signal `palette/dlv-3f9c2a7e5b1d4c8a9e0f6b2d7a4c1e85#1`, unmoved, of the kind `ask`, asserted by `member-7f3a`, asserting `member-7f3a asks this in the palette.`, its excerpt those words, its subject `palette`, at the position `words`

#### Scenario: Words through the MCP server

- **WHEN** a tick takes the offer of `dlv-8b2e4d6f0a1c3e5b7d9f2a4c6e8b0d13` by `member-7f3a` from `mcp`, whose client is `Claude Code`
- **THEN** the signal `mcp/dlv-8b2e4d6f0a1c3e5b7d9f2a4c6e8b0d13#1` asserts `member-7f3a asks this through Claude Code.`, and its subject is `mcp`

### Requirement: An offer's capture states whether it marks a new intent

An offer's capture SHALL state the fact `new_intent`: `true` where the
offer marks the words as a new intent, and `false` where it does not.
The mark SHALL be read from the offer alone, never from its words
(`intent-marks-a-capture-as-a-new-intent`).

#### Scenario: An offer marked as a new intent

- **WHEN** a tick takes the offer of `dlv-8b2e4d6f0a1c3e5b7d9f2a4c6e8b0d13`, whose `new_intent` is true
- **THEN** its `capture.rec` holds `fact: new_intent true`

#### Scenario: An offer not marked

- **WHEN** a tick takes the offer of `dlv-3f9c2a7e5b1d4c8a9e0f6b2d7a4c1e85`, whose `new_intent` is false
- **THEN** its `capture.rec` holds `fact: new_intent false`

### Requirement: An offer's take is one event that names the host

Each offer's take SHALL be one `v1.CaptureTaken` of its own, keyed
`<surface>/<delivery>`, naming the host that took it, with no adapter,
which marks the offer taken. It SHALL be taken as the intake takes any
capture, so a rule that matches it moves or waits on its own signal in
that event (4, 104, 127).

#### Scenario: The take's event

- **WHEN** the store holds the palette's offer of `dlv-3f9c2a7e5b1d4c8a9e0f6b2d7a4c1e85` and no other event, and a tick on `deneb` takes it
- **THEN** the store's events are that `v1.CaptureOffered`, then one `v1.CaptureTaken` of `palette/dlv-3f9c2a7e5b1d4c8a9e0f6b2d7a4c1e85` by `deneb`, whose `adapter`, `join`, `wait` and `answers` are null

#### Scenario: A rule gathers an offer's capture

- **WHEN** the policy's rule `palette-asks` matches the fact `source` that is `palette`, and a tick takes the palette's offer of `dlv-3f9c2a7e5b1d4c8a9e0f6b2d7a4c1e85`
- **THEN** the capture's `v1.CaptureTaken` names the join of `palette/dlv-3f9c2a7e5b1d4c8a9e0f6b2d7a4c1e85#1` into the item of `palette-asks`, and the inbox's moves record the move by `rule:palette-asks`

### Requirement: A taken offer's raw material is banked

A taken offer's raw material SHALL be the offer as the store holds it,
whole, as `offer.json`, banked on the host that took it under the
capture's key before its event is committed. The capture's event SHALL
hold no words of it but its excerpt (14 to 16).

#### Scenario: The offer banked

- **WHEN** a tick takes the palette's offer of `dlv-3f9c2a7e5b1d4c8a9e0f6b2d7a4c1e85`
- **THEN** the host's bank for the drive holds `palette/dlv-3f9c2a7e5b1d4c8a9e0f6b2d7a4c1e85/offer.json`, naming the delivery, the member, the surface, the client, the words, the mark and the time

### Requirement: A delivery makes one capture

A delivery SHALL make one capture, however often a tick reads its offer:
a tick SHALL take no offer whose key the inbox holds, and of two offers
of one key it SHALL take one (9, 10, 11).

#### Scenario: A later tick

- **WHEN** a tick took the palette's offer of `dlv-3f9c2a7e5b1d4c8a9e0f6b2d7a4c1e85`, and a second tick runs
- **THEN** the second tick's `offers` names none, and the store holds no event that it did not hold before

#### Scenario: Two offers of one delivery

- **WHEN** the store holds two `v1.CaptureOffered` of the delivery `dlv-3f9c2a7e5b1d4c8a9e0f6b2d7a4c1e85` from the palette, and a tick runs
- **THEN** the store holds one `v1.CaptureTaken` of `palette/dlv-3f9c2a7e5b1d4c8a9e0f6b2d7a4c1e85`, and no offer waits

### Requirement: A refused offer waits

Where weir refuses an offer's capture, the tick SHALL name the offer's
key and weir's words in its errors, SHALL commit nothing for it and SHALL
still take each other offer. The refused offer SHALL wait, so the next
tick takes it again (8).

#### Scenario: A bank the host cannot write

- **WHEN** the store holds the palette's offer of `dlv-3f9c2a7e5b1d4c8a9e0f6b2d7a4c1e85`, the drive's bank on the host cannot be written, and a tick runs
- **THEN** the tick's errors name `palette/dlv-3f9c2a7e5b1d4c8a9e0f6b2d7a4c1e85` and why, the store holds no `v1.CaptureTaken`, and status gives the offer as waiting

#### Scenario: The next tick takes it

- **WHEN** that bank can be written again, and the next tick runs
- **THEN** the tick's `offers` names `palette/dlv-3f9c2a7e5b1d4c8a9e0f6b2d7a4c1e85`, and its errors name none

### Requirement: An offer that holds a secret is refused by its place

An offer that holds a secret SHALL be refused as the intake refuses one,
before anything of it is banked. Its error SHALL name the offer's key, the
field of the offer, the line and the form, and no part of the words. It waits
as any refused offer does.

#### Scenario: An offer that holds a secret

- **WHEN** the store holds the palette's offer whose words hold a made-up token on their second line, and it is taken
- **THEN** the refusal names `/words`, line 2 and the form, nothing is banked, and no eight letters of the token stand in it

### Requirement: Only a tick and a run's reading take an offer

No command of millpond's but `tick` and a curation run's reading, `signals
--unmoved --take`, SHALL take an offer: `land`, `run`, `status`, `items`,
`settings` and `signals` without `--take` SHALL each leave every offer
waiting. The reading SHALL take it in a tick's turn, so no two takes of
one offer run at once on a host (`the-service-manager-ticks-millpond`).

#### Scenario: A land while an offer waits

- **WHEN** the store holds the palette's offer of `dlv-3f9c2a7e5b1d4c8a9e0f6b2d7a4c1e85`, and `millpond land --drive local` lands the release `release/github/boomdrivedev/sluice/0.97.0`
- **THEN** the inbox holds the release's capture and no capture of the offer, and status gives the offer as waiting
