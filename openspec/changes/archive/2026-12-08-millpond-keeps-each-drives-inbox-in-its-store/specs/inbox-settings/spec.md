## MODIFIED Requirements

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

## ADDED Requirements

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
