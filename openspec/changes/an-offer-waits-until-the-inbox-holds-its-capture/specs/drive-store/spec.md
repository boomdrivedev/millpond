## RENAMED Requirements

- FROM: `### Requirement: The first take of an offer's key answers its row`
- TO: `### Requirement: The write that holds a capture of an offer's key answers its row`

## MODIFIED Requirements

### Requirement: The read keeps each offer, which waits until its key is held

The read SHALL take each offer from the store's `offers` table, in the
order of its row's sequence, with its delivery, member, surface,
client, words, mark and time. It SHALL lay no record of a
`v5.CaptureOffered` and pass none over. An offer SHALL wait while its
row names no capture of its key; of two offers of one key, only the
row's SHALL wait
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

#### Scenario: An offer whose key an import holds

- **WHEN** the store holds the palette's offer of `dlv-3f9c2a7e5b1d4c8a9e0f6b2d7a4c1e85`, then a `v1.CapturesImported` of `palette/dlv-3f9c2a7e5b1d4c8a9e0f6b2d7a4c1e85`, and `millpond status` is asked, then a tick runs
- **THEN** status gives no offer as waiting, the tick's `offers` names none, and the tick commits no event

#### Scenario: An import that the read passes over

- **WHEN** the store holds `deneb`'s `v5.CaptureTaken` of `release/github/boomdrivedev/sluice/0.97.0`, then the palette's offer of `dlv-3f9c2a7e5b1d4c8a9e0f6b2d7a4c1e85`, then `vega`'s `v1.CapturesImported` of `release/github/boomdrivedev/sluice/0.97.0` and `palette/dlv-3f9c2a7e5b1d4c8a9e0f6b2d7a4c1e85`
- **THEN** status lists `vega`'s import as passed over, its key `release/github/boomdrivedev/sluice/0.97.0` held, and gives the offer of `palette/dlv-3f9c2a7e5b1d4c8a9e0f6b2d7a4c1e85` as waiting

### Requirement: The write that holds a capture of an offer's key answers its row

Only the write that holds a capture of an offer's key SHALL answer the
offer's row: the row of `held` of that key, before or after the offer.
The row SHALL name the key as `taken_as`, the write's host as
`taken_by` and its time as `taken_at`. A later write of the key, a
write that the read passes over, and any other event SHALL leave the
row as it is, and a row that no capture of its key answers SHALL name
none of the three
(`words-the-control-plane-takes-are-offered-to-the-inbox`; 9, 10).

#### Scenario: A take answers the row

- **WHEN** the store holds the offer of `dlv-8b2e4d6f0a1c3e5b7d9f2a4c6e8b0d13` from `mcp`, then a `v5.CaptureTaken` of `mcp/dlv-8b2e4d6f0a1c3e5b7d9f2a4c6e8b0d13` by `deneb` at `2026-12-15T09:10:00Z`
- **THEN** its row's `taken_as` is `mcp/dlv-8b2e4d6f0a1c3e5b7d9f2a4c6e8b0d13`, its `taken_by` is `deneb`, and its `taken_at` is `2026-12-15T09:10:00Z`

#### Scenario: A take on each of two hosts

- **WHEN** the store holds that offer, then `deneb`'s take of its key, then a `v5.CaptureTaken` of the same key by `vega`
- **THEN** its row names `deneb`'s take, and `vega`'s changes nothing of it

#### Scenario: A take before its offer

- **WHEN** the store holds a `v5.CaptureTaken` of `palette/dlv-3f9c2a7e5b1d4c8a9e0f6b2d7a4c1e85` by `deneb`, then the palette's offer of `dlv-3f9c2a7e5b1d4c8a9e0f6b2d7a4c1e85`
- **THEN** the offer's row names `deneb`'s take, and status gives no offer as waiting

#### Scenario: An import answers the row

- **WHEN** the store holds the palette's offer of `dlv-3f9c2a7e5b1d4c8a9e0f6b2d7a4c1e85`, then a `v1.CapturesImported` of `palette/dlv-3f9c2a7e5b1d4c8a9e0f6b2d7a4c1e85` by `deneb` at `2026-12-15T09:10:00Z`
- **THEN** the offer's row's `taken_as` is `palette/dlv-3f9c2a7e5b1d4c8a9e0f6b2d7a4c1e85`, its `taken_by` is `deneb`, and its `taken_at` is `2026-12-15T09:10:00Z`

#### Scenario: An import before its offer

- **WHEN** the store holds a `v1.CapturesImported` of `palette/dlv-3f9c2a7e5b1d4c8a9e0f6b2d7a4c1e85` by `deneb`, then the palette's offer of `dlv-3f9c2a7e5b1d4c8a9e0f6b2d7a4c1e85`
- **THEN** the offer's row names `deneb`'s import

#### Scenario: An import that the read passes over answers no row

- **WHEN** the store holds `deneb`'s take of `release/github/boomdrivedev/sluice/0.97.0`, then the palette's offer of `dlv-3f9c2a7e5b1d4c8a9e0f6b2d7a4c1e85`, then `vega`'s import of `release/github/boomdrivedev/sluice/0.97.0` and `palette/dlv-3f9c2a7e5b1d4c8a9e0f6b2d7a4c1e85`
- **THEN** the offer's row names none of the three

## ADDED Requirements

### Requirement: The store keeps each key its inbox holds in its held table

millpond's store SHALL keep a LiveStore table `held`, made from its
events alone, with one row for each key whose capture the read lays.
The row SHALL come from the first write that lays it, a take or an
import, and hold that write's sequence, host and time. A write that the
read passes over SHALL add no row
(`tables-are-livestores-wherever-they-are-read`; 9, 10).

#### Scenario: A take on each of two hosts holds one row

- **WHEN** the store holds `deneb`'s take of `release/github/boomdrivedev/sluice/0.97.0` at `2026-11-19T10:03:00Z`, then `vega`'s take of the same key
- **THEN** `held` holds one row, keyed `release/github/boomdrivedev/sluice/0.97.0`, of the sequence 1, by `deneb` at `2026-11-19T10:03:00Z`

#### Scenario: An import of two keys holds both

- **WHEN** the store holds `deneb`'s import of `release/github/boomdrivedev/sluice/0.97.0` and `palette/dlv-3f9c2a7e5b1d4c8a9e0f6b2d7a4c1e85`, and no other event
- **THEN** `held` holds a row of each key, of the sequence 1, by `deneb`

#### Scenario: An import that the read passes over holds none of its keys

- **WHEN** the store holds `deneb`'s take of `release/github/boomdrivedev/sluice/0.97.0`, then `vega`'s import of that key and `palette/dlv-3f9c2a7e5b1d4c8a9e0f6b2d7a4c1e85`
- **THEN** `held` holds the row of `deneb`'s take alone
