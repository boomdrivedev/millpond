# Spec Delta

## ADDED Requirements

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
