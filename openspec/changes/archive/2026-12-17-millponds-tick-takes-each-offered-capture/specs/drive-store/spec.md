## ADDED Requirements

### Requirement: The read keeps each offer, which waits until its key is held

The read SHALL keep each `v5.CaptureOffered` in the store's order, with
its delivery, member, surface, client, words, mark and time, laying no
record of it and passing none over. An offer SHALL wait while the inbox
holds no capture under its key, `<surface>/<delivery>`; of two offers of
one key, the first in the store's order SHALL wait, and no other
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
