## MODIFIED Requirements

### Requirement: The store's events are one schema in millpond's repository

The store's events SHALL be `schema/v1/` of millpond's repository,
closed JSON Schema in weir's form: `CaptureTaken`, `CapturesImported`,
`ItemClosed`, `ItemSent`, `SendLanded`, `SendRead` and `SettingsSet`,
each with its one permission and each integer at most 2^53 − 1; the
Rust that reads and writes them SHALL be what weir's generator writes
from that schema
(`each-stores-events-have-one-schema-and-one-generator`).

#### Scenario: A schema changed and its Rust not

- **WHEN** a property is added to `schema/v1/ItemSent.schema.json` and its Rust is not written again
- **THEN** `moon run millpond:schema-generated` fails naming the generated file that differs

#### Scenario: A send read written as its schema says

- **WHEN** a tick reads a send of Boom's
- **THEN** the store holds a `SendRead` naming the send's entry, its person, the host, the time, the keys taken and the notes left, which `schema/v1/SendRead.schema.json` holds to its form

### Requirement: Each write is one event formed at the head of the host's copy

Each write SHALL be formed by weir's operation from the inbox read at
the head of the host's copy, checked there, and committed as one event,
all or nothing, carrying the records weir formed, in weir's text, each
by its place under `inbox/`: the records added after the place's text
where weir appends there, and the place's whole text elsewhere (4, 81,
82). A send of Boom's read SHALL be one commit of its notes' events and
its `SendRead`, all or nothing, each capture formed at the head with the
captures before it in that commit laid on it.

#### Scenario: A capture's event

- **WHEN** the release `release/github/boomdrivedev/sluice/0.97.0` is landed with no rule matching it
- **THEN** the store holds one `CaptureTaken` naming that key and the host, carrying its `capture.rec` and its `signals.rec`, and no other event

#### Scenario: A send of two notes taken

- **WHEN** a tick reads a send naming two notes whose `elaboration` is null
- **THEN** one commit adds two `CaptureTaken`, one for each note, then one `SendRead` naming both keys

### Requirement: An event the inbox before it settles is passed over

The read SHALL pass over, laying none of its records: a capture whose
key the inbox holds before it; an import any of whose keys it holds; a
close of an item closed before it; a send of an item that holds a send;
a landing of a send that holds a landing; a `SendRead` whose entry is
at or before the greatest entry of a `SendRead` before it. Status SHALL
list each event passed over with its event, what it names and why (4,
9, 115).

#### Scenario: One key taken on two hosts

- **WHEN** the store holds two `CaptureTaken` of `release/github/boomdrivedev/sluice/0.97.0`, from the hosts `deneb` and `vega`, `deneb`'s first in the store's order
- **THEN** the inbox holds `deneb`'s capture alone, and status lists `vega`'s event as passed over, its key held

#### Scenario: One send read on two hosts

- **WHEN** the store holds two `SendRead` of the entry 42, from the hosts `deneb` and `vega`, `deneb`'s first in the store's order, each after the `CaptureTaken` of the same note
- **THEN** the inbox holds `deneb`'s capture alone, the position is 42, and status lists `vega`'s two events as passed over, its key held and its send read

## ADDED Requirements

### Requirement: millpond's position in Boom's sends is read from the store

millpond's position in Boom's sends for a drive SHALL be the greatest
entry of a `SendRead` the read did not pass over, and 0 where the store
holds none; no file, cursor or state of a host SHALL hold it
(`a-reader-keeps-its-own-position`).

#### Scenario: The position after two sends

- **WHEN** a tick reads the sends of the entries 42 and 57
- **THEN** the drive's position is 57, and the next tick asks `sends --after 57`
