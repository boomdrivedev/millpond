# Spec Delta

## MODIFIED Requirements

### Requirement: Every command takes its drive

`land`, `run`, `tick`, `status`, `items`, `updates` and `settings` SHALL
each take `--drive <id>`, and SHALL take neither `--inbox` nor `--branch`;
`tick`, `status`, `items`, `updates` and `settings` SHALL name the drive in
their answer, and `land` and `run` SHALL print weir's report alone, as they
did.

#### Scenario: A branch named

- **WHEN** `millpond land --inbox ~/inbox.git --branch inbox` is asked
- **THEN** it is refused as a command line clap does not read, naming `--inbox`, and nothing is taken
