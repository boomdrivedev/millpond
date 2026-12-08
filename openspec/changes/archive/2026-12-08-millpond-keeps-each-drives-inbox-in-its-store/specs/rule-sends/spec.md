## MODIFIED Requirements

### Requirement: A rule's item closes at its window with its brief

The policy's host's tick SHALL close each open item of a rule whose window
has come since the item was made, or at once for a rule with no window,
by weir's close, which writes the item's brief of its signals' excerpts in
the order of their event times, committed as one `ItemClosed` carrying
the item's record and its brief (130, 131; weir 129).

#### Scenario: A window not yet closed

- **WHEN** the item of a ten-minute window made at 10:03 is ticked at 10:05
- **THEN** nothing is closed and nothing is sent

#### Scenario: The first tick after the window

- **WHEN** the same item, holding sluice 0.97.0's and flume 0.30.0's signals, is ticked at 10:10:30
- **THEN** it is closed by one `ItemClosed`, and its brief is sluice's notes then flume's

### Requirement: One send per item, recorded after the launch

A send SHALL be recorded on the item, as the target
`place:<kind>:<name>:<repository>`, in one `ItemSent`, only after flume
launched the place, the store shut while flume launches; a launch flume
refuses SHALL be named in the tick's errors and record nothing; and an
item that holds a send SHALL never be sent again, a later send of it in
the store's order being passed over (53, 115).

#### Scenario: A second tick

- **WHEN** the item was sent and the next tick runs
- **THEN** nothing is sent, flume was called once, the store holds one `ItemSent`, and the item is listed as sent with its send open

### Requirement: The landing read from sluice's record, once

Each tick SHALL read, for each open send to a place, `sluice status <base>
--all --json` in the send's repository, `<base>` its default branch, and
where a landed submission's head ends with `/<place name>`, write the
send's landing, naming the branch it landed onto and the revision, once,
as one `SendLanded`, a later landing of the send in the store's order
being passed over (55, 117; C.7).

#### Scenario: The place's work lands

- **WHEN** sluice's record shows `update/family-20261119T101000Z--1` landed on main as `abc1234`
- **THEN** the tick writes the landing as one `SendLanded`, the item's send shows `landing main abc1234`, and the next tick writes none
