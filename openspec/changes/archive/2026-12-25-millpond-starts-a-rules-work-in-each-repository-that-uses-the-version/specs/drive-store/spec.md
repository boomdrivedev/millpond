# Spec Delta

## MODIFIED Requirements

### Requirement: An event the inbox before it settles is passed over

The read SHALL pass over, laying none of its records: a capture whose
key the inbox holds before it; an import any of whose keys it holds; a
close of an item closed before it; a send of an item that holds a send
to the same repository; a landing of a send that holds a landing; a
`SendRead` whose entry is at or before the greatest entry of a
`SendRead` before it. Status SHALL list each event passed over with its
event, what it names and why (4, 9, 115).

#### Scenario: One key taken on two hosts

- **WHEN** the store holds two `CaptureTaken` of `release/github/boomdrivedev/sluice/0.97.0`, from the hosts `deneb` and `vega`, `deneb`'s first in the store's order
- **THEN** the inbox holds `deneb`'s capture alone, and status lists `vega`'s event as passed over, its key held

#### Scenario: One send read on two hosts

- **WHEN** the store holds two `SendRead` of the entry 42, from the hosts `deneb` and `vega`, `deneb`'s first in the store's order, each after the `CaptureTaken` of the same note
- **THEN** the inbox holds `deneb`'s capture alone, the position is 42, and status lists `vega`'s two events as passed over, its key held and its send read

#### Scenario: One item sent to two repositories, and to one of them again

- **WHEN** the store holds three `ItemSent` of one item, to `acme/web`, to `acme/api` and to `acme/web` again
- **THEN** the item holds the first two sends, and status lists the third as passed over, the item holding a send to `acme/web`
