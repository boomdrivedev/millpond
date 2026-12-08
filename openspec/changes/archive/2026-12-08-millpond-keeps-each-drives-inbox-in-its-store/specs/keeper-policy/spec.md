## MODIFIED Requirements

### Requirement: The policy is read in each capture's write

Where the settings' policy stands and holds rules, each capture SHALL be
taken with it, so a rule that matches the capture's stated facts moves its
own signal in the same event as the capture, the move written as made by
`rule:<name>`; a signal no rule matches stays unmoved (127, 128, 129).

#### Scenario: The family's rule gathers a release

- **WHEN** the rule `family` matches the fact `identity` containing `pkg:github/boomdrivedev/` and the release `release/github/boomdrivedev/sluice/0.97.0` lands
- **THEN** the release's one `CaptureTaken` names its join to `family-20261119T101000Z`, the inbox's moves record the move by `rule:family`, and the item lists the signal `release/github/boomdrivedev/sluice/0.97.0#1`

## ADDED Requirements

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
