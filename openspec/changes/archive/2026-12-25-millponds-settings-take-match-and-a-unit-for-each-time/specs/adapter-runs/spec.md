# Spec Delta

## MODIFIED Requirements

### Requirement: Every run leaves its status on its host

Each run SHALL leave, in one file per adapter in the inbox's per-host
state written whole by replacing it, when it ran, whether it was complete,
why it was not run where it was not, its `weir-report/2`, and for a
failed run the last twenty lines its adapter reported, each secret's value
replaced by its name (26, 75, 86 to 88; C.3).

#### Scenario: A failed run's report

- **WHEN** an adapter holding a secret prints that secret's value on its standard error and exits with failure
- **THEN** its status is not complete, and its last report names the secret in place of its value
