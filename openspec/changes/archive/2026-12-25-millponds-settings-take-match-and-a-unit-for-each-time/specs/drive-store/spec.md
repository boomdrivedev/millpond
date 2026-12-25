# Spec Delta

## MODIFIED Requirements

### Requirement: A store speaks only the versions it lists, each marked stable

millpond SHALL open each store speaking the events it lists by name, each
event of versions 1 and 5, versions that the pinned copy's `marks.json`
marks stable, and no other. weir SHALL refuse a commit holding another
event, naming the store and the event, and the store SHALL hold nothing of
that commit
(`each-tool-offers-only-schema-versions-the-cloud-speaks`).

#### Scenario: A commit of a version the store does not speak

- **WHEN** a store that speaks versions 1 and 5 is given a `v1.SettingsSet` and a `v2.SendRead` in one commit
- **THEN** the commit is refused naming `millpond_local` and `v2.SendRead`, and the store holds neither

#### Scenario: The versions a build speaks

- **WHEN** a build of millpond opens a store
- **THEN** it speaks each event of versions 1 and 5 and no other, and the pinned copy's `marks.json` marks each of the two versions stable
