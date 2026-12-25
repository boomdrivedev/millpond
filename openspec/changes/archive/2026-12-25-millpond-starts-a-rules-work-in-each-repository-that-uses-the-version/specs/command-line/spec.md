# Spec Delta

## ADDED Requirements

### Requirement: Items say where a closed item still starts work

For a closed item of a rule that names a place kind, `millpond items
--json` SHALL give `offered_to`, each repository that the item's versions
name, and `owed`, each repository where the next tick starts work, by the
function that the tick starts work by. It SHALL give neither for any other
item. An item of an inbox whose items go to a planner SHALL owe none.

#### Scenario: What a closed item still starts

- **WHEN** `lodash` 4.17.21, offered to `acme/web`, `acme/api` and `acme/docs`, is in a closed item of a rule that names no repository, and flume refused `acme/api` alone
- **THEN** items gives `offered_to` as the three and `owed` as `acme/api`

#### Scenario: A repository that the rule leaves out

- **WHEN** the settings then name `acme/web` in that rule, and the policy's host ticks
- **THEN** the tick starts nothing and reports no error, and items gives `offered_to` as the three, no send to `acme/api`, and `owed` as empty

#### Scenario: A closed item that was never sent

- **WHEN** the item closed and no tick started any of its work
- **THEN** items gives `owed` as the three repositories
