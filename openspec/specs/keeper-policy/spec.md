# keeper-policy Specification

## Purpose
The keeper's policy as captures land (A.14): each capture's own signal
read by the policy in the write that brings it, a matched signal joined
into its rule's current item by the facts its offer stated, and a refused
policy running no rule (125 to 130).

## Requirements

### Requirement: The policy is read in each capture's write

Where the settings' policy stands and holds rules, each capture SHALL be
taken with it, so a rule that matches the capture's stated facts moves its
own signal in the same event as the capture, the move written as made by
`rule:<name>`; a signal no rule matches stays unmoved (127, 128, 129).

#### Scenario: The family's rule gathers a release

- **WHEN** the rule `family` matches the fact `identity` containing `pkg:github/boomdrivedev/` and the release `release/github/boomdrivedev/sluice/0.97.0` lands
- **THEN** the release's one `CaptureTaken` names its join to `family-20261119T101000Z`, the inbox's moves record the move by `rule:family`, and the item lists the signal `release/github/boomdrivedev/sluice/0.97.0#1`

### Requirement: A rule's item over its window

A rule SHALL gather what it matches into its current item, a proposed item
it made whose window has not closed, named for the rule and the window's
close; once that item is closed, the rule's next match SHALL make its next
item (130).

#### Scenario: The window of ten minutes

- **WHEN** the rule `family` has the window `*/10 * * * *` and a release lands at 10:03
- **THEN** it joins the proposed item `family-20261119T101000Z`, of priority `normal`

#### Scenario: A match after the close

- **WHEN** that item closed at 10:10 and timber's release lands at 10:13
- **THEN** it joins a new item, `family-20261119T102000Z`

### Requirement: A refused policy runs no rule

Where the policy is refused, millpond SHALL run no rule, every signal
SHALL stay unmoved for curation, and the inbox's status and each tick
SHALL say why the policy is refused (125).

#### Scenario: A level with no number

- **WHEN** the policy is refused and a release lands
- **THEN** the status names the refusal, counts one unmoved signal of source `release`, and lists no item

### Requirement: A join is read at its place in the store's order

Where the store's order brings a capture's event after the close of the
item its rule joined, the read SHALL lay the capture and its signals and
pass over the join, its move and its item's record, so the signal stays
unmoved for curation; where the item's record comes after another event
made the same item, the read SHALL keep the first record and lay the move
(4, 130).

#### Scenario: A join brought after the close

- **WHEN** the policy's host closes `family-20261119T101000Z`, and the store's order brings after that close another host's capture whose rule joined it to that item
- **THEN** the capture and its signal are in the inbox, the signal is unmoved, and status lists the join as passed over, its item closed

#### Scenario: One item made on two hosts

- **WHEN** two hosts each take a release that the rule `family` joins to `family-20261119T101000Z`, each making the item
- **THEN** the inbox holds one item `family-20261119T101000Z`, as the first event made it, with both releases' signals

### Requirement: A rule whose match holds later waits in place of its move

Where the first rule whose match holds does so only at a later instant,
as a rule's soak does before its time has passed, the take SHALL make
no move, and the capture and its own signal SHALL land. millpond SHALL
keep the rule's wait as its own row, which the capture's event names in
the capture's one write: the signal that waits, the rule and the
instant the rule holds at (127, 128;
`a-rules-soak-waits-as-a-row-in-millpond`,
`a-capture-its-own-signal-and-a-rules-move-land-in-one-write`).

#### Scenario: A point release before its soak has passed

- **WHEN** the rule `point-releases` matches the level `patch` once the installation `production` has run it for `1d`, and the intake lands `release/npm/zod/3.23.10` at `2026-12-14T09:05:00Z`, whose offer states the soak of `production` since `2026-12-14T09:00:00Z`
- **THEN** one write commits its `v5.CaptureTaken`, which carries the capture and its own signal `release/npm/zod/3.23.10#1` and names that signal's wait on `point-releases`, holding at `2026-12-15T09:00:00Z`; the inbox holds the capture, its moves record no move of that signal, and no item of `point-releases` lists it

### Requirement: A rule with no window makes an item for each capture

A rule with no window SHALL join each capture to an item of its own.
Where an item of the name `<rule>-<time>` stands, the next SHALL be named
`<rule>-<time>-2`, then `-3`
(`a-bump-holds-one-version-and-its-script-makes-it-again-on-a-conflict`).

#### Scenario: Two versions in one run

- **WHEN** one run offers `lodash` 4.17.21 and `zod` 3.23.10 at `2026-12-24T10:10:03Z`, and the rule `acme-bumps`, which has no window, matches both
- **THEN** the item `acme-bumps-20261224T101003Z` holds the first's signal alone, and `acme-bumps-20261224T101003Z-2` the second's

### Requirement: A version offered to no repository moves nothing

Where the rule that matches a capture names a place kind and no
repository, and the capture's facts name none in `offered_to`, the
capture SHALL land with its signal unmoved, and SHALL join no item
(`a-releases-work-runs-in-each-repository-that-takes-it`).

#### Scenario: A version that no repository uses

- **WHEN** `lodash` 4.17.21 lands with no `offered_to`, a rule with no repository matches it, and the policy's host ticks
- **THEN** `millpond status` counts its signal unmoved, `millpond items` lists no item, and flume is asked for no launch
