## MODIFIED Requirements

### Requirement: The landing read from sluice's record, once

Each tick SHALL read, once in each repository of an open send to a
place, the branches `sluice overview --json` names and each one's record
by `sluice status <branch> --all --json`. Where a landed submission's
head ends with `/<place name>`, on whichever branch, it SHALL write the
send's landing, naming that branch and the revision, once, as one
`SendLanded`, a later landing of the send in the store's order being
passed over (55, 117; C.7).

#### Scenario: The place's work lands

- **WHEN** sluice's record shows `update/family-20261119T101000Z--1` landed on main as `abc1234`
- **THEN** the tick writes the landing as one `SendLanded`, the item's send shows `landing main abc1234`, and the next tick writes none

#### Scenario: The place's work lands on a bolt's branch

- **WHEN** sluice's overview names main and `bolt/the-set-takes-sluice-0-97`, and the bolt's record shows `update/family-20261119T101000Z--1` landed there as `def5678`
- **THEN** the tick asks sluice for the overview and each branch's record once, and writes the landing as one `SendLanded`, the item's send showing `landing bolt/the-set-takes-sluice-0-97 def5678`

## ADDED Requirements

### Requirement: A branch sluice cannot read hides no landing

Where sluice cannot read a branch's record, the tick SHALL still write a
send's landing that another branch's record shows. Where no branch read
shows it, the tick SHALL leave the send open and name the unread branch
and sluice's words among its errors (117).

#### Scenario: main unread, the landing on a bolt

- **WHEN** sluice cannot read main's record and no bolt's record shows the place's landing
- **THEN** the tick writes no landing and its errors give sluice's words for main; once the bolt's record shows the landing, the next tick writes it with no error
