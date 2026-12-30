# inbox-settings Specification

## Purpose
A drive's inbox's settings, the newest `SettingsSet` of millpond's store
for the drive, recorded whole by a person, signed by an owner where an
account holds the drive, read at the version the inbox was read at, and
never recorded by millpond on its own: the limit, where items go, the lock's staleness, the adapters, and the keeper's
policy with the checks C.2 gives it (2, 125; C.2).

## Requirements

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

### Requirement: Each adapter names its host and schedule

Each `[adapters.<name>]` table SHALL name the one `host` the adapter runs
on and its `schedule`, and MAY give its `config` and `advisories`; a table
missing a host or a schedule is refused naming it, and a schedule that does not parse leaves that
adapter not run, saying why (3, 28; C.2, C.4).

#### Scenario: An adapter with no host

- **WHEN** `[adapters.releases]` names a schedule and no host
- **THEN** the settings are refused, saying `adapters.releases.host` is missing

### Requirement: The policy is read by weir's crates with C.2's checks

The rules and the people list SHALL be read as weir's crates read them.
The policy SHALL be refused, with why, where a rule names a priority level
`[priorities]` gives no number, or where `[policy]` or `[priorities]`
holds what they do not define. A refused policy SHALL leave the rest of
the settings standing (125, 130, 131; C.2).

#### Scenario: A rule with no host named

- **WHEN** a rule gathers items, and the settings hold no `[policy] host`
- **THEN** the policy stands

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

### Requirement: A save in a drive of an account carries its owner's signature

In a drive of an account, a save SHALL carry a signature, in the namespace
`millpond`, over the RFC 8785 JSON of every field of its `SettingsSet` but the
signature. It SHALL name the drive, the settings that it replaces, the store's
head as the cloud confirmed it, and the signer's save before it by any key that
the ledger ever held for them. A drive with no account SHALL take the save with
no signature
(`millponds-settings-are-the-newest-settingsset-of-its-store`).

#### Scenario: An owner's second key

- **WHEN** an owner saves settings with one of their keys, and then others with their second key
- **THEN** the second save names the first as the settings that it replaces and as its signer's last act

#### Scenario: A save after another owner's

- **WHEN** one owner saves settings, and then another owner does for the first time
- **THEN** the second save names the first as the settings that it replaces, and no act of its signer

#### Scenario: A drive with no account

- **WHEN** settings are saved in the drive `local`
- **THEN** no key is asked for, and the save's `signature` is null

### Requirement: The key that signs a save is the one that timber names

`millpond settings --set` SHALL sign with the key that `timber keys signing`
names, or with the file that `--key` names for one save, and SHALL keep neither.
It SHALL refuse, before the key signs, a key that signs with no touch and one
that the account's ledger holds for no member or as revoked
(`a-person-names-their-key-once-and-timber-asks-for-it`).

#### Scenario: timber names no key

- **WHEN** timber says that this computer holds no key of the person's, and no `--key` is given
- **THEN** the save is refused with timber's words, saying to name a key with `--key`

#### Scenario: A key with no touch

- **WHEN** the key is a plain SSH key
- **THEN** the save is refused, saying that an owner saves the settings with a touch, and the key signs nothing

### Requirement: A signed save is kept only once the cloud took it

A signed save SHALL reach the host's copy of the store only as an event that the
cloud took. Where the cloud refuses it, the command SHALL fail with the cloud's
reason, and no event of it SHALL wait on the host. Where the cloud does not
answer within 30 seconds, the command SHALL fail saying that it is not known
whether the settings stand. No store SHALL be open while the key signs
(`a-tool-holds-no-store-or-connection-while-it-waits-on-a-person`).

#### Scenario: The cloud refuses a save

- **WHEN** the cloud refuses the push of a signed save
- **THEN** the command fails with the cloud's reason, the host's copy holds no new `SettingsSet`, and no event waits

#### Scenario: Another save meanwhile

- **WHEN** other settings are saved while the owner's key waits for its touch
- **THEN** the command fails saying so, and sends nothing

#### Scenario: A computer that is offline

- **WHEN** the copy does not catch up with the cloud within 30 seconds
- **THEN** the command fails saying why, and the key signs nothing

### Requirement: No save is signed over an empty store

Where a store of an account's drive holds no event, a signed save SHALL be
refused before the key signs, saying to capture something first. A save signed
over an empty store would hold in any store of the drive that starts over.

#### Scenario: A new drive

- **WHEN** settings are saved in a drive of an account whose inbox holds nothing yet
- **THEN** the save is refused, saying to capture something first

### Requirement: Work starts only by settings that a member signed

In a drive of an account, a tick SHALL launch a place only where the newest
settings carry a member's signature, made with a touch, whose key counts for
them in the account's ledger as this host holds it. It SHALL look right before
its first launch. A drive with no account SHALL be free of it
(`an-act-counts-for-good-once-its-head-is-in-the-ledger-before-any-revocation`).

#### Scenario: Unsigned settings

- **WHEN** a rule's item closes in a drive of an account whose newest settings nobody signed
- **THEN** flume is asked for no launch, and no send is recorded

#### Scenario: Settings signed again

- **WHEN** an owner then saves the settings with a touch
- **THEN** the next tick launches the item's place

#### Scenario: Work in a drive with no account

- **WHEN** a rule's item closes in the drive `local`, whose settings are unsigned
- **THEN** its place is launched, and no ledger is read

#### Scenario: A key that was revoked

- **WHEN** the key that signed the newest settings was revoked before a head of the store that holds the save entered the ledger
- **THEN** no place is launched

#### Scenario: A key that was revoked later

- **WHEN** the key was revoked after such a head entered the ledger
- **THEN** the place is launched

### Requirement: An old signature starts no work

A signature SHALL start work only where its save names the drive and replaces
the settings before it. A save from before the signed form SHALL count as
unsigned.

#### Scenario: Settings of the earlier form

- **WHEN** an earlier millpond saved the newest settings, with no signature, in a drive of an account
- **THEN** no place is launched

#### Scenario: A signature of another drive

- **WHEN** the newest settings hold a signed save that names another drive
- **THEN** no place is launched

### Requirement: Settings that start no work stop nothing else

Where the settings may start no work, or the ledger does not say who signed
them, the tick's errors SHALL say so once, and in the first case that an owner
saves the settings again. The starts SHALL count in no number of a day and as
no refusal of flume's, and stay owed. The tick SHALL do everything else that it
does.

#### Scenario: Two starts by unsigned settings

- **WHEN** two items are to start by settings that nobody signed, and two offers wait
- **THEN** the tick takes both offers and closes the items, and gives one error, which names `millpond settings --set`

### Requirement: The settings are answered as recorded

`millpond settings` SHALL answer, from the drive's store, the newest
settings' text as recorded, the host that recorded them and when, and
why the settings or the policy are refused where they are, and SHALL
answer that none are recorded where the store holds none (64, 67).

#### Scenario: Asking a drive with no settings

- **WHEN** `millpond settings` is asked of a drive whose store holds no `SettingsSet`
- **THEN** it answers that no settings are recorded, with the defaults that stand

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

### Requirement: An adapter's table says whether its word for an advisory counts

`advisories = true` in an adapter's table SHALL make it trusted for
advisories, which `update-limit` reads. It SHALL be trusted by nothing else,
and `false` SHALL stand where the table gives none. A value that is not true or
false SHALL refuse the settings, naming the field.

#### Scenario: An adapter that is trusted for advisories

- **WHEN** settings are recorded whose `[adapters.headwater]` holds `advisories = true`, and whose `[adapters.feeds]` holds no such key
- **THEN** `headwater` alone is trusted

#### Scenario: A value that is no yes or no

- **WHEN** `millpond settings --set` is given `advisories = "yes"` in `[adapters.headwater]`
- **THEN** it is refused, saying that `adapters.headwater.advisories` is not true or false, and the store holds no new `SettingsSet`
