# intake Specification

## Purpose
How millpond takes capture-contract lines into a drive's inbox: each
offer by weir's steps, each capture landed once by its key as one event
of millpond's store for the drive, its raw material banked on the host
that took it, and what was taken, held and refused reported in weir's
report (A.2 to A.5, A.11; C.1, C.3).

## Requirements

### Requirement: Each capture lands once by its key

millpond SHALL take each offer by weir's capture steps, and an offer
whose key the inbox holds SHALL write nothing, bank nothing and be
counted as held (9, 10, 11; C.1).

#### Scenario: The same release landed twice

- **WHEN** the line offering `release/github/boomdrivedev/sluice/0.97.0` is landed, and landed again a minute later
- **THEN** the first landing takes that key, and the second takes none and counts one held

### Requirement: Each capture is a write of its own

Each capture taken SHALL be one event of the drive's store, formed from
the inbox read at the head of the host's copy and checked there, naming
the host that took it, and no run SHALL hold the store from other
writers for its length (4, 81, 104).

#### Scenario: Fourteen offers in one run

- **WHEN** a run offers fourteen captures, one keyed under `moves`
- **THEN** thirteen are taken, the store holds thirteen `CaptureTaken`, and the fourteenth is refused naming its line, its key and why (weir's pack, `fourteen-offers-one-under-moves`)

### Requirement: Raw material is banked on the host that took it

A capture's raw files SHALL be banked whole on the host that took it,
under `<data>/millpond/<drive>/<key>/`, with a cut excerpt's whole text
beside them as `_excerpt`, before the capture's event is committed;
millpond SHALL never delete what a taken capture names, and no event of
the store SHALL hold raw material (14 to 16, 19, 82, 103; C.3).

#### Scenario: The notes banked

- **WHEN** the release `release/github/boomdrivedev/sluice/0.97.0` is landed from a raw place holding its `notes.md`
- **THEN** the host's bank for the drive holds that `notes.md` under the capture's key, and the capture's event holds the capture's pointer to it and not its text

### Requirement: The intake

`millpond land` SHALL take capture-contract lines on standard input, with
`--raw-dir` naming the folder their raw files are in, and print weir's
report, `weir-report/1`, of what it took, held and refused, keeping no
cursor and no adapter's status (27, 106; C.1).

#### Scenario: Weir's conformance pack as a host

- **WHEN** every host case of weir's conformance pack is run against the binary, as `millpond land --drive local --limit <bytes>` with each step's flags, each case in a state folder of its own and its starting captures committed to that drive's store first
- **THEN** each printed report, and the inbox as read from the store, are what the pack expects

### Requirement: The import

`millpond land --import` SHALL take weir's import lines on standard input
as one event of the drive's store, refusing a line that is no import line
by its number and each capture the import refuses by its line (60 to 63,
119, 120; C.11).

#### Scenario: An import written, and again

- **WHEN** three import lines are imported, the third's key beginning with `moves`, and the same lines are imported again
- **THEN** the first import takes two captures in one `CapturesImported` and refuses line 3 with why, and the second takes none, counts two held and commits no event (weir's pack, `an-import-written-as-read-and-again`)

### Requirement: The keys under updates are millpond's own

A run, the intake and an import SHALL refuse a capture whose key's first segment
is `updates` in any case of its letters, naming the key and that millpond alone
writes there. It SHALL stop no other line. So no source says that an update was taken.

#### Scenario: An adapter offers an act

- **WHEN** a run offers a capture keyed `updates/taken/20261219T101030Z/family-20261219T101000Z` and then a release
- **THEN** its report refuses the first, naming its key, and takes the release

#### Scenario: An import of a line

- **WHEN** `millpond land --import` is given a capture keyed `updates/waits/20261219T101030Z/family-20261219T101000Z`
- **THEN** its report refuses it, and the store holds no capture under that key

#### Scenario: Another case of letters

- **WHEN** the intake is given a capture keyed `Updates/taken/20261219T101030Z/family-20261219T101000Z`
- **THEN** its report refuses it, and nothing is banked
