# Spec Delta

## MODIFIED Requirements

### Requirement: The send through flume launch

A closed item with a brief and no send, of a rule that names a place kind
and a repository and whose level has a number, SHALL be sent by `flume
launch --json` with `--kind` the rule's kind, `--name <item>--1`, and
`--repository` the rule's repository, `~/` read as the home folder (52;
C.5), unless it is an update that waits by `update-limit`.

#### Scenario: The family's item launched

- **WHEN** the item `family-20261119T101000Z` of the rule `family`, of kind `boomdrive-update`, closes
- **THEN** flume is asked to launch `boomdrive-update` named `family-20261119T101000Z--1` in the rule's repository

#### Scenario: An update past the day's number

- **WHEN** the same item closes on a day when its repository has had its number of updates
- **THEN** flume is asked nothing for it, and the item stays closed with no send
