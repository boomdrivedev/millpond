## MODIFIED Requirements

### Requirement: The store's events are one schema in millpond's repository

The store's events SHALL be `schema/` of millpond's repository, one
folder for each version, closed JSON Schema in weir's form: version 1,
`CaptureTaken`, `CapturesImported`, `ItemClosed`, `ItemSent`,
`SendLanded` and `SettingsSet`, and version 2, `SendRead`; each with its
one permission and each integer at most 2^53 − 1. The Rust that reads
and writes them SHALL be what weir's generator writes from that schema
(`each-stores-events-have-one-schema-and-one-generator`).

#### Scenario: A schema changed and its Rust not

- **WHEN** a property is added to `schema/v1/ItemSent.schema.json` and its Rust is not written again
- **THEN** `moon run millpond:schema-generated` fails naming the generated file that differs

#### Scenario: A send read written as its schema says

- **WHEN** a tick on a host whose store speaks version 2 reads a send of Boom's
- **THEN** the store holds a `v2.SendRead` naming the send's entry, its person, the host, the time, the keys taken and the notes left, which `schema/v2/SendRead.schema.json` holds to its form

### Requirement: A send of Boom's read is one commit of its events

A send of Boom's read SHALL be one commit of its notes' events and its
`v2.SendRead`, all or nothing, each capture formed at the head of the
host's copy with the captures before it in that commit laid on it.

#### Scenario: A send of two notes taken

- **WHEN** a tick on a host whose store speaks version 2 reads a send naming two notes whose `elaboration` is null
- **THEN** one commit adds two `v1.CaptureTaken`, one for each note, then one `v2.SendRead` naming both keys

## ADDED Requirements

### Requirement: A store speaks only the versions the cloud's pin marks spoken

millpond SHALL open each store speaking the versions it lists as
spoken, each one that boomdrive-cloud's pin of millpond on main marks
spoken, and no other. weir SHALL refuse a commit holding an event of
another version, naming the store, the event and its version, and the
store SHALL hold nothing of that commit
(`each-tool-offers-only-schema-versions-the-cloud-speaks`,
`a-tools-store-schema-is-spoken-once-the-clouds-pin-on-main-marks-it`).

#### Scenario: A commit of a version the store does not speak

- **WHEN** a store that speaks version 1 alone is given a `v1.SettingsSet` and a `v2.SendRead` in one commit
- **THEN** the commit is refused naming `millpond_local`, `v2.SendRead` and version 2, and the store holds neither
