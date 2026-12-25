# Spec Delta

## MODIFIED Requirements

### Requirement: The settings and their defaults

The settings SHALL be read from the newest `SettingsSet` in the drive's
store's order, with a limit of 8192 bytes, items going to sends and a
lock stale after one hour where they give none or the store holds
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

### Requirement: A lock's age is a length of time with its unit

The settings' `lock_stale` SHALL be a text that holds a whole number and one
unit, `s`, `m`, `h`, `d` or `w`, of at least `1s`, read by weir's one reader.
Any other value SHALL refuse the settings, naming `lock_stale` and saying what
to write in its place
(`a-length-of-time-is-a-whole-number-and-one-unit`).

#### Scenario: A length of time

- **WHEN** settings with `lock_stale = "90m"` are recorded
- **THEN** an adapter's lock is broken once it is older than 90 minutes, and not before

#### Scenario: A number with no unit

- **WHEN** `millpond settings --set` is given `lock_stale = 3600`
- **THEN** it is refused, naming `lock_stale` and giving `3600s` to write, in quotes, and the store holds no new `SettingsSet`

#### Scenario: No time at all

- **WHEN** `millpond settings --set` is given `lock_stale = "0s"`
- **THEN** it is refused, naming `lock_stale` and its least time, `1s`

#### Scenario: A value that is no text

- **WHEN** `millpond settings --set` is given `lock_stale = true`
- **THEN** it is refused, naming `lock_stale` and giving `"1h"` as an example

### Requirement: A rule's condition is under match

Each rule of the settings SHALL write its condition under `match`, read by
weir's one reader. A rule that writes it under `when`, or that names a fact by
the key `fact`, SHALL refuse the policy, naming the path of the key and what to
write in its place. No condition in the old form SHALL be read
(`every-condition-is-a-match-in-one-form`).

#### Scenario: A condition under match

- **WHEN** the rule `family` has `match = { identity = { contains = "pkg:github/boomdrivedev/" } }`, and the release `release/github/boomdrivedev/sluice/0.97.0` lands
- **THEN** its signal joins the current item of `family`

#### Scenario: A condition under when

- **WHEN** `millpond settings --set` is given a rule with `when = { fact = "level", is = "patch" }`
- **THEN** the settings are recorded, and the answer says that the policy is refused, naming `rules[0].when` and saying to write the condition under `match`

#### Scenario: A fact named by the key fact

- **WHEN** `millpond settings --set` is given a rule with `match = { fact = "level", is = "patch" }`
- **THEN** the settings are recorded, and the answer says that the policy is refused, naming `rules[0].match.fact` and giving `level = "patch"`

### Requirement: Recorded settings in an old form stand refused until a person saves new ones

Where the newest `SettingsSet` holds an old form, millpond SHALL refuse it as
it refuses the same text at a save, and SHALL read no older `SettingsSet` in its
place. `millpond settings` SHALL still answer the text as recorded and why it is
refused, and a save of settings that read SHALL end the refusal
(`until-an-outside-account-holds-data-each-tool-reads-only-the-newest-format`).

#### Scenario: A lock's age recorded as a number

- **WHEN** the newest `SettingsSet` of the drive's store holds `lock_stale = 3600`, and an older one reads
- **THEN** a tick fails naming `lock_stale` and `3600s`, and `millpond settings` answers the newest text and the same refusal

#### Scenario: The settings saved again

- **WHEN** a person then records the same text with `lock_stale = "3600s"`
- **THEN** `millpond settings` answers that text with no refusal, and the next tick reads the settings

### Requirement: The answer names the unit of the lock's age

`millpond settings` SHALL answer the age at which a lock is stale as a number
of seconds in the field `lock_stale_seconds`, and SHALL answer no field
`lock_stale` (`a-length-of-time-is-a-whole-number-and-one-unit`).

#### Scenario: The age that stands

- **WHEN** settings with `lock_stale = "90m"` are recorded
- **THEN** the answer's settings hold `lock_stale_seconds` 5400 and no `lock_stale`

#### Scenario: The default age

- **WHEN** `millpond settings` is asked of a drive whose store holds no `SettingsSet`
- **THEN** the answer's settings hold `lock_stale_seconds` 3600
