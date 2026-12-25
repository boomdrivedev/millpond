# inbox-settings Specification

## Purpose
A drive's inbox's settings, the newest `SettingsSet` of millpond's store
for the drive, recorded whole by a person and read at the version the
inbox was read at, never recorded by millpond on its own: the limit,
where items go, the lock's staleness, the adapters, and the keeper's
policy with the checks C.2 gives it (2, 125; C.2).

## Requirements

### Requirement: The settings and their defaults

The settings SHALL be read from the newest `SettingsSet` in the drive's
store's order, with a limit of 8192 bytes, items going to sends and a
lock stale after 3600 seconds where they give none or the store holds
none, and SHALL be refused, naming the field, where a top-level field is
not one millpond or weir's policy defines or a value is not of its kind
(2; C.2, C.4).

#### Scenario: An unknown field

- **WHEN** the settings recorded hold a top-level field `colour`
- **THEN** the settings are refused, saying `colour` is no field of the settings

#### Scenario: No settings recorded

- **WHEN** a drive's store holds no `SettingsSet` and a release is landed
- **THEN** it is taken under the limit of 8192 bytes, and status names no adapter and no rule

### Requirement: Each adapter names its host and schedule

Each `[adapters.<name>]` table SHALL name the one `host` the adapter runs
on and its `schedule`, and MAY give its `config`; a table missing either
is refused naming it, and a schedule that does not parse leaves that
adapter not run, saying why (3, 28; C.2, C.4).

#### Scenario: An adapter with no host

- **WHEN** `[adapters.releases]` names a schedule and no host
- **THEN** the settings are refused, saying `adapters.releases.host` is missing

### Requirement: The policy is read by weir's crates with C.2's checks

The rules and the people list SHALL be read as weir's crates read them.
The policy SHALL be refused, with why, where a rule names a priority level
`[priorities]` gives no number, where a rule that gathers items has no
`[policy] host` to close them, or where `[policy]` or `[priorities]`
holds what they do not define. A refused policy SHALL leave the rest of
the settings standing (125, 130, 131; C.2).

#### Scenario: A level with no number

- **WHEN** the rule `family` asks for priority `normal` and `[priorities]` gives `normal` no number
- **THEN** the policy is refused naming `rules[0].priority`, and the adapters and limit still stand

### Requirement: The settings are recorded whole by the person

`millpond settings --set <file>` SHALL record the file's text whole as
one `SettingsSet` of the drive's store, naming the host, only where the
settings read; settings that do not read SHALL be refused, naming the
field, and record nothing. A refused policy SHALL be recorded, and the
answer SHALL say why it is refused. millpond SHALL never write settings
of its own (2, 125).

#### Scenario: Settings that do not read

- **WHEN** `millpond settings --set` is given a file whose `[adapters.releases]` names a schedule and no host
- **THEN** it is refused, saying `adapters.releases.host` is missing, and the store holds no new `SettingsSet`

#### Scenario: The newest settings stand

- **WHEN** settings with the limit 4096 are recorded, and then settings with the limit 2048
- **THEN** `millpond settings` answers the second text, and a command that names no `--limit` takes its captures under the limit 2048

### Requirement: The settings are answered as recorded

`millpond settings` SHALL answer, from the drive's store, the newest
settings' text as recorded, the host that recorded them and when, and
why the settings or the policy are refused where they are, and SHALL
answer that none are recorded where the store holds none (64, 67).

#### Scenario: Asking a drive with no settings

- **WHEN** `millpond settings` is asked of a drive whose store holds no `SettingsSet`
- **THEN** it answers that no settings are recorded, with the defaults that stand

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
