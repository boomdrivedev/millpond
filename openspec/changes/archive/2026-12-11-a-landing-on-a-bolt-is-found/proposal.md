# Proposal

## Why

A place's send stays open forever when the place's branch lands on a
bolt's branch, `bolt/<name>`, and not on the repository's default
branch. `send::landed` reads `sluice status <default branch> --all
--json` alone, so a submission sluice landed on a bolt is never found
and no `SendLanded` is written. The statement asks for the landing
wherever it is: the merge queue's record names "the landing commit it
names on the branch it landed on" (55, 117; C.7). millpond's spec
narrowed that to the default branch. boomdrive-design's drawing of flow
1, "Something said becomes an intent", found it (its note 3).

## What Changes

- Each tick reads, once in each repository of an open send to a place,
  the branches sluice holds a record of, by `sluice overview --json`,
  and each branch's record, by `sluice status <branch> --all --json`. A
  landed submission whose head ends with `/<place name>` is the send's
  landing on whichever branch it stands, main or a bolt's, gone or not.
- A branch whose record sluice cannot read hides no landing another
  branch shows. Where no branch shows the send's landing and a branch
  could not be read, the send stays open and the tick's errors name
  that branch.
- millpond no longer asks git for the repository's default branch, so
  the flake's comment stops saying it does.

## Capabilities

### Modified Capabilities

- `rule-sends`: "The landing read from sluice's record, once" reads
  every branch sluice holds a record of, and a new requirement says what
  a branch sluice cannot read does to a send's landing.

## Out of scope

- One read of every submission across every target. sluice v0.125.0,
  the version the Boomdrive set pins, offers none: `sluice status --all`
  needs a branch, and `sluice overview --json` keeps the last ten
  landings of each branch alone. A sluice change that lists every
  branch's submissions in one read would let millpond make one call a
  tick; until then millpond reads each branch once a tick in each
  repository.
- A Boomdrive set that takes the release this change makes. The set
  keeps millpond v0.2.0 until the user says otherwise.

## Impact

- `crates/millpond/src/send.rs`: `landed` gives way to a reading of
  sluice's records in a repository, `Landings`, with each place's
  landing looked up in it; `default_branch` goes.
- `crates/millpond/src/tick.rs`: `read_landings` reads each repository's
  records once a tick.
- `crates/millpond/tests/end_to_end/`: the fake sluice answers
  `overview` and each branch's `status`, and records its calls.
- `flake.nix`: its comment.
- No schema, no event and no command-line change.
