# Spec Delta

## ADDED Requirements

### Requirement: The settings give the number of updates in a day

The settings' top-level field `updates_a_day` SHALL give how many updates of
each repository start in a day with no person's act, 50 where the settings give
none. 0 SHALL let none start by itself. A value that is not a whole number of 0
or more SHALL refuse the settings, naming the field. `millpond settings` SHALL
answer the number that stands.

#### Scenario: No number given

- **WHEN** settings with no `updates_a_day` are recorded
- **THEN** `millpond settings` answers `updates_a_day` 50

#### Scenario: Another number

- **WHEN** settings with `updates_a_day = 200` are recorded
- **THEN** `millpond settings` answers `updates_a_day` 200

#### Scenario: A number below none

- **WHEN** `millpond settings --set` is given `updates_a_day = -1`
- **THEN** it is refused, saying that `updates_a_day` is not a count of updates, and the store holds no new `SettingsSet`
