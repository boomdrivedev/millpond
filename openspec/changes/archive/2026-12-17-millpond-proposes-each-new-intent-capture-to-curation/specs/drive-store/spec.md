# Spec Delta

## ADDED Requirements

### Requirement: The store keeps each offer in its offers table

millpond's store SHALL keep a LiveStore table `offers`, which its
materializers make from the store's events alone. It SHALL hold one row
for each key, `<surface>/<delivery>`, from the first `v5.CaptureOffered`
of the key in the store's order. The row SHALL hold that offer's
sequence, delivery, member, surface, client, words, mark and time
(`tables-are-livestores-wherever-they-are-read`; 9, 10).

#### Scenario: An offer's row

- **WHEN** the store holds the `v5.CaptureOffered` of `dlv-8b2e4d6f0a1c3e5b7d9f2a4c6e8b0d13` by `member-7f3a` from `mcp`, whose client is `Claude Code`, marked as a new intent, at `2026-12-15T09:05:00Z`, and no other event
- **THEN** `offers` holds one row, keyed `mcp/dlv-8b2e4d6f0a1c3e5b7d9f2a4c6e8b0d13`, of the sequence 1, with that delivery, member, surface, client, words, `new_intent` true and time, and no take

#### Scenario: Two offers of one delivery

- **WHEN** the store holds two `v5.CaptureOffered` of the delivery `dlv-3f9c2a7e5b1d4c8a9e0f6b2d7a4c1e85` from the palette, whose words differ
- **THEN** `offers` holds one row, keyed `palette/dlv-3f9c2a7e5b1d4c8a9e0f6b2d7a4c1e85`, with the first offer's sequence and words

### Requirement: The first take of an offer's key answers its row

The first `v5.CaptureTaken` of an offer's key in the store's order SHALL
answer the offer's row, before or after the offer. The row SHALL name
the key as `taken_as`, the take's host as `taken_by` and its time as
`taken_at`. A later take of the key SHALL leave the row as it is, and a
row that no take answers SHALL name none of the three.

#### Scenario: A take answers the row

- **WHEN** the store holds the offer of `dlv-8b2e4d6f0a1c3e5b7d9f2a4c6e8b0d13` from `mcp`, then a `v5.CaptureTaken` of `mcp/dlv-8b2e4d6f0a1c3e5b7d9f2a4c6e8b0d13` by `deneb` at `2026-12-15T09:10:00Z`
- **THEN** its row's `taken_as` is `mcp/dlv-8b2e4d6f0a1c3e5b7d9f2a4c6e8b0d13`, its `taken_by` is `deneb`, and its `taken_at` is `2026-12-15T09:10:00Z`

#### Scenario: A take on each of two hosts

- **WHEN** the store holds that offer, then `deneb`'s take of its key, then a `v5.CaptureTaken` of the same key by `vega`
- **THEN** its row names `deneb`'s take, and `vega`'s changes nothing of it

#### Scenario: A take before its offer

- **WHEN** the store holds a `v5.CaptureTaken` of `palette/dlv-3f9c2a7e5b1d4c8a9e0f6b2d7a4c1e85` by `deneb`, then the palette's offer of `dlv-3f9c2a7e5b1d4c8a9e0f6b2d7a4c1e85`
- **THEN** the offer's row names `deneb`'s take, and status gives no offer as waiting

## MODIFIED Requirements

### Requirement: The read keeps each offer, which waits until its key is held

The read SHALL take each offer from the store's `offers` table, in the
order of its row's sequence, with its delivery, member, surface,
client, words, mark and time. It SHALL lay no record of a
`v5.CaptureOffered` and pass none over. An offer SHALL wait while its
row names no take; of two offers of one key, only the row's SHALL wait
(`words-the-control-plane-takes-are-offered-to-the-inbox`; 9, 10).

#### Scenario: An offer that no take answers

- **WHEN** the store holds the palette's `v5.CaptureOffered` of `dlv-3f9c2a7e5b1d4c8a9e0f6b2d7a4c1e85` and no other event, and `millpond status` is asked
- **THEN** status gives the offer of `palette/dlv-3f9c2a7e5b1d4c8a9e0f6b2d7a4c1e85` as waiting, and lists no event as passed over

#### Scenario: An offer that a take answers

- **WHEN** the store holds that offer, then a `v5.CaptureTaken` of `palette/dlv-3f9c2a7e5b1d4c8a9e0f6b2d7a4c1e85`
- **THEN** status gives no offer as waiting, and lists no event as passed over

#### Scenario: A take on each of two hosts

- **WHEN** the store holds that offer, then a `v5.CaptureTaken` of its key from `deneb`, then one from `vega`
- **THEN** the inbox holds `deneb`'s capture alone, no offer waits, and status lists `vega`'s event as passed over, its key held

#### Scenario: Two offers of one delivery wait as one

- **WHEN** the store holds two `v5.CaptureOffered` of the delivery `dlv-3f9c2a7e5b1d4c8a9e0f6b2d7a4c1e85` from the palette, then the offer of `dlv-8b2e4d6f0a1c3e5b7d9f2a4c6e8b0d13` from `mcp`, and `millpond status` is asked
- **THEN** status's `offers` gives `palette/dlv-3f9c2a7e5b1d4c8a9e0f6b2d7a4c1e85`, with the first offer's time, then `mcp/dlv-8b2e4d6f0a1c3e5b7d9f2a4c6e8b0d13`
