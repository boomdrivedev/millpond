# new-intents Specification

## Purpose
How millpond proposes to curation each capture that a member marked as
a new intent: one intent for each marked capture, with its unmoved
signals, which curation proposes and a person answers, while the mark
starts no work (`intent-marks-a-capture-as-a-new-intent`,
`every-source-reaches-the-inbox-as-a-capture`).

## Requirements

### Requirement: Items gives each capture marked as a new intent as one intent

`millpond items --json` SHALL give `new_intents`, one entry for each
capture of the inbox that states the fact `new_intent` as `true` and
holds a signal with no standing move. Each entry SHALL give the
capture's key, its source and its event time, and each of its signals
with no standing move, with who asserted it and its excerpt
(`intent-marks-a-capture-as-a-new-intent`).

#### Scenario: A marked offer taken

- **WHEN** a tick took the offer of `dlv-8b2e4d6f0a1c3e5b7d9f2a4c6e8b0d13` by `member-7f3a` from `mcp`, marked as a new intent, at `2026-12-15T09:05:00Z`, whose words are `Globex wants orders exported as CSV`, with no policy, and `millpond items --drive local --json` is asked
- **THEN** its `new_intents` gives one entry: the capture `mcp/dlv-8b2e4d6f0a1c3e5b7d9f2a4c6e8b0d13`, the source `mcp`, the event time `2026-12-15T09:05:00Z`, and the one signal `mcp/dlv-8b2e4d6f0a1c3e5b7d9f2a4c6e8b0d13#1`, asserted by `member-7f3a`, its excerpt those words

#### Scenario: An inbox with no marked capture

- **WHEN** the inbox holds no capture that states `new_intent`, and `millpond items --drive local --json` is asked
- **THEN** its `new_intents` is empty

### Requirement: New intents are listed oldest first

`new_intents` SHALL list its captures by their event times, compared as
instants, the oldest first, and by key where two are at one instant. It
SHALL read the event time alone, never when a capture was taken (42).

#### Scenario: Two marked offers

- **WHEN** a tick took the offer of `dlv-8b2e4d6f0a1c3e5b7d9f2a4c6e8b0d13` from `mcp` at `2026-12-15T09:05:00Z`, marked, and then the palette's offer of `dlv-5c1e9a3f7b2d4e6a8c0f1b3d5e7a9c24` at `2026-12-15T08:30:00Z`, marked
- **THEN** `new_intents` gives `palette/dlv-5c1e9a3f7b2d4e6a8c0f1b3d5e7a9c24`, then `mcp/dlv-8b2e4d6f0a1c3e5b7d9f2a4c6e8b0d13`

### Requirement: Only the stated mark proposes a new intent

A capture SHALL be in `new_intents` only where it states the fact
`new_intent` as `true`. A capture that states it as `false`, or states
no `new_intent`, SHALL be in none, whatever its words say. The mark is
a fact of the offer that the capture states, never a word read from the
text (`intent-marks-a-capture-as-a-new-intent`).

#### Scenario: An offer not marked

- **WHEN** a tick took the palette's offer of `dlv-3f9c2a7e5b1d4c8a9e0f6b2d7a4c1e85`, not marked, whose words are `Globex asked whether exports can run nightly`
- **THEN** `new_intents` is empty, and status's `unmoved` counts its signal under `palette`

#### Scenario: Words that name an intent

- **WHEN** a tick took the palette's offer of `dlv-9d4f2b6a8c1e3f5a7b9d0c2e4f6a8b31`, not marked, whose words are `/intent Exports run nightly`
- **THEN** `new_intents` is empty

#### Scenario: A release

- **WHEN** `millpond land --drive local` took the release `release/github/boomdrivedev/sluice/0.97.0`, whose capture states no `new_intent`
- **THEN** `new_intents` is empty

### Requirement: A moved signal is proposed no more

`new_intents` SHALL give only signals with no standing move. A marked
capture whose signals all stand moved, by a rule's move or the
operator's, SHALL be in none, since curation never judges a moved
signal again (35, 129).

#### Scenario: A keeper's rule that matches the mark

- **WHEN** the policy's rule `marked` matches the fact `new_intent` that is `true`, and a tick takes the offer of `dlv-8b2e4d6f0a1c3e5b7d9f2a4c6e8b0d13` from `mcp`, marked
- **THEN** its signal `mcp/dlv-8b2e4d6f0a1c3e5b7d9f2a4c6e8b0d13#1` stands joined into the item of `marked`, `items` lists that item with that signal, and `new_intents` is empty

### Requirement: The mark starts no work

A capture's mark SHALL start no work. A tick that takes a marked offer
SHALL close, send and hand nothing for the mark, and launch no place,
but as a rule of the keeper's policy that matches the capture does.
`millpond items` SHALL commit nothing and ask no adapter, flume, sluice
or boom (`every-source-reaches-the-inbox-as-a-capture`).

#### Scenario: A tick takes a marked offer with no policy

- **WHEN** the store holds the offer of `dlv-8b2e4d6f0a1c3e5b7d9f2a4c6e8b0d13` from `mcp`, marked, and no other event, and `millpond tick --drive local` runs with a fake flume
- **THEN** the store's events are that `v5.CaptureOffered`, then one `v5.CaptureTaken` of `mcp/dlv-8b2e4d6f0a1c3e5b7d9f2a4c6e8b0d13`, the tick's answer closes and sends no item, and the fake flume was not run

#### Scenario: Items asked

- **WHEN** a tick took that offer, and `millpond items --drive local --json` is asked
- **THEN** the store holds no event that it did not hold before
