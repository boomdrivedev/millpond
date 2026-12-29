# Spec Delta

## ADDED Requirements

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
