## ADDED Requirements

### Requirement: An item of a rule whose kind names no repository is not sent

A closed item of a rule that names a place kind and no repository SHALL
not be sent: the tick SHALL ask flume nothing for it and record no send,
and the item SHALL stay closed with no send.

#### Scenario: A rule of kind update that names no repository

- **WHEN** the policy's host ticks after the window of the rule `acme-patches`, of kind `update` and no repository, has closed its item
- **THEN** flume is asked nothing, the store holds no `ItemSent`, and `millpond items` lists the item closed with no send
