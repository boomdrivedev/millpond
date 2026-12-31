# update-limit Specification

## Purpose
How many updates of one repository a drive's rules start in a day with no
person's act, what waits past that number, how the Inbox says so in one line,
and the one act by which a person starts what waits
(`instant-updates-have-brakes-alerts-and-an-off-switch`).

## Requirements

### Requirement: A repository takes a set number of updates in a day

An update is an item that a rule sends to a place in a repository and that
holds news, whether its rule names a repository or none. The tick SHALL send
no update of a repository that has had as many starts that day as the
settings' `updates_a_day` says. It SHALL hold no other item, and no update
of another repository, for that. It SHALL take closed items in the order
that they closed, and those of one time by name.

#### Scenario: The fifty-first in a day

- **WHEN** 50 updates of `~/Code/web` were sent on 2026-12-19, and a tick closes one more update of `~/Code/web` and one of `~/Code/api`
- **THEN** the tick sends the update of `~/Code/api`, asks flume for no launch of the other, and records no send of it

#### Scenario: One tick that passes the number

- **WHEN** 49 updates of `~/Code/web` were sent on 2026-12-19, and one tick closes five more
- **THEN** it sends one, four wait, and one line opens

#### Scenario: A rule that names no repository

- **WHEN** `updates_a_day` is 1, a rule with no repository started work in `acme/web` that day, and a version offered to `acme/web` and `acme/api` closes
- **THEN** the tick starts it in `acme/api` alone, and it waits in `acme/web`

### Requirement: News is a release or what a source brought

A capture SHALL be news where its source is `release`, or where a run of an
adapter brought it, whatever its source. A member's words SHALL be none, since
a person started them.

#### Scenario: News that is no version

- **WHEN** `updates_a_day` is 0, and a rule's item closes that holds a capture of the source `feed` that a run brought
- **THEN** the tick holds it on the repository's line

#### Scenario: A rule's work on something else

- **WHEN** the settings give `updates_a_day = 0`, and a rule's item that holds only a member's words closes
- **THEN** the tick sends it

### Requirement: An item for several repositories is an update of each

An item that a rule sends to several repositories SHALL be one update of
each. Each SHALL be judged, counted and taken in its own repository, and one
that waits SHALL hold up no other.

#### Scenario: One version in three repositories

- **WHEN** `lodash` 4.17.21 is offered to `acme/web`, `acme/api` and `acme/docs`, a rule with no repository closes its item, and `acme/web` has had its number of the day
- **THEN** the tick starts the update in `acme/api` and `acme/docs`, each counted there, and the one of `acme/web` waits on a line of `acme/web`

### Requirement: The count is read from the store's events

The starts of a repository in a day SHALL be the sends of its updates that the
drive's store records with a time on that day by UTC, save each that a person
took, which has a count of its own. No count SHALL be kept anywhere else. A landing, a failed launch and an
event that the read passes over SHALL count for nothing. A launch that flume
made and whose send the store refuses SHALL count for the rest of its tick.

#### Scenario: A restart between

- **WHEN** 50 updates of `~/Code/web` were sent on 2026-12-19, each by a tick of its own process, and millpond's per-host state is then removed
- **THEN** the next tick that day holds the next update of `~/Code/web`

#### Scenario: A second computer

- **WHEN** the policy's host becomes `vega`, whose copy of the store holds the 50 sends that `deneb` recorded that day
- **THEN** `vega`'s tick holds the next update of `~/Code/web`

#### Scenario: A launch that flume refuses

- **WHEN** `updates_a_day` is 1 and flume refuses the day's first update of `~/Code/web`
- **THEN** the store records no send of it, and the tick a minute later asks flume for it again

#### Scenario: A stop between the launch and its send

- **WHEN** `updates_a_day` is 1, a tick ends after flume launched the update `zod-bumps-20261219T100000Z` and before its send is recorded, and `astro-bumps-20261219T100100Z` of the same repository then closes
- **THEN** the next tick finds the place `zod-bumps-20261219T100000Z--1` in flume's list and records its send, launching nothing, and the other waits

#### Scenario: A send that the store refuses

- **WHEN** `updates_a_day` is 1, two updates of `~/Code/web` closed, and the store refuses the send of the first after flume launched it
- **THEN** the tick asks flume for no launch of the second

### Requirement: What waits is one line in the Inbox

When the tick first holds an update of a repository with no open line, it
SHALL take one capture of the source `millpond`, keyed
`updates/waits/<time>/<item>`, whose own signal stays unmoved while the line
is open. Later updates of the repository SHALL join that line and make no
capture. The keeper's policy SHALL not read the capture. A line is open
until an act takes it. The tick SHALL read a line and an act only from a
capture of the source `millpond` that came by no run and no import.

#### Scenario: Three that wait

- **WHEN** `updates_a_day` is 2, and five updates of `~/Code/web` close on one day, two of them of one package's versions `4.17.20` and `4.17.21`
- **THEN** two are sent, three wait, and the inbox holds one capture of the source `millpond`

#### Scenario: Ticks with nothing new

- **WHEN** an update waits and three ticks run with nothing else to do
- **THEN** the store holds no event that it did not hold before them

#### Scenario: A rule that matches every capture

- **WHEN** the policy holds a rule that matches the source `millpond`, and a line is written
- **THEN** the line's signal stands unmoved, and no item lists it

#### Scenario: An act that a source wrote

- **WHEN** `updates_a_day` is 0, an update of `~/Code/web` closed, and another host pushes a capture of the source `feed` keyed as an act and naming that update
- **THEN** the tick holds the update

### Requirement: Each repository's line has a key of its own

Where another repository's line of the same item and second holds a line's
key, the line SHALL be keyed `updates/waits/<time>/<item>-2`, then `-3`.

#### Scenario: One version that waits in two repositories

- **WHEN** `updates_a_day` is 0, and one item is offered to `acme/web` and `acme/api`
- **THEN** one tick opens a line of each, and an act that takes the line of `acme/web` starts the update there alone

### Requirement: The line says what waits and what a person can do

The line's capture SHALL be titled `Updates of <repository> wait for you`. Its
words SHALL say that they wait until a person takes them, name the command that
takes them and the one that lists them, each with its drive, and give the number
together with the field of the settings that changes it. It SHALL name no
version, since more can join. The command SHALL hand a shell the repository's
whole name as one word, on one line that holds no control character.

#### Scenario: The words of a line

- **WHEN** the drive `d1`'s `updates_a_day` is 50 and the fifty-first update of `~/Code/web` on 2026-12-19 is held
- **THEN** the line's words are `~/Code/web reached 50 updates on 2026-12-19 (UTC) that no person started. Each later one waits here until you take it.` and then `To start them, at most 50 a day: millpond updates --drive d1 --take '~/Code/web'`, `To see them: millpond updates --drive d1` and `To change the number: updates_a_day in the drive's settings`, each on its line

#### Scenario: A drive that lets none start by itself

- **WHEN** `updates_a_day` is 0 and an update of `~/Code/web` is held
- **THEN** the line's words begin `The drive's settings let no update of ~/Code/web start by itself.`

#### Scenario: A name that a shell would read

- **WHEN** a rule's repository is named `~/it's $(id)`, and another's name holds a newline and then `rm -rf x`
- **THEN** the first line's command ends `--take '~/it'\''s $(id)'`, the second's writes the newline as `\x0a` inside `$'...'`, and each line's words are four lines

### Requirement: What waits stays waiting at the day's turn

While a repository's line is open, the tick SHALL hold each update of it, of
that day or a later one, whatever the count or the settings' number. Once the
line is taken, the count of the day SHALL decide again.

#### Scenario: The next day

- **WHEN** three updates of `~/Code/web` wait since 2026-12-19, and on 2026-12-20 a tick closes a fourth
- **THEN** the tick sends none of the four, and the line of 2026-12-19 is the one line

#### Scenario: Taken the next day

- **WHEN** a person takes those four on 2026-12-20, and a fifth closes after that
- **THEN** the tick sends all five, and the day's count of `~/Code/web` is 1, where the number is 4 or more

#### Scenario: More on the day of the act

- **WHEN** a person takes what waits on the day that the number was reached, and one more update of the repository closes that day
- **THEN** the tick holds that one and writes a second line

### Requirement: One act takes all that waits of a repository

`millpond updates --take <repository>` SHALL take one capture that names
each update of the repository that waits then, and in the same event answer
the line's signal and its own. It SHALL work on any host that keeps the
drive, and SHALL launch nothing itself: the ticks on the policy's host SHALL
send each update named. An act SHALL free an update only while its rule sends
to the act's repository.

#### Scenario: Taken on another computer

- **WHEN** three updates of `~/Code/web` wait, `millpond updates --take '~/Code/web'` runs on `vega`, and then the policy's host `deneb` ticks
- **THEN** `vega` commits one `v1.CaptureTaken` and asks flume nothing, `deneb` sends the three by the day's number, and no signal of the source `millpond` is unmoved

#### Scenario: Taken twice

- **WHEN** two hosts each take one line before either has the other's event
- **THEN** the read passes over the later event, its key held, and each update is sent once

#### Scenario: Nothing waits

- **WHEN** `millpond updates --take '~/Code/api'` is asked and no line of that repository is open
- **THEN** it exits 1 saying that no update of `~/Code/api` waits, and commits nothing

#### Scenario: The home folder written out

- **WHEN** a rule names `~/Code/web` and a shell hands `--take` the whole path of that folder
- **THEN** the act takes the line of `~/Code/web`

#### Scenario: A rule changed after the act

- **WHEN** an act of `~/Code/web` names an update, and before the next tick its rule's repository becomes `~/Code/api`, which has had its number of the day
- **THEN** the tick holds the update on a line of `~/Code/api`

#### Scenario: A rule removed after the act

- **WHEN** an act names an update, and its rule is removed before the next tick and later recorded again
- **THEN** the update stays in the inbox with no send while the rule is gone, and the first tick after its return sends it, uncounted

### Requirement: What a person takes starts by the same number

The ticks SHALL send as many taken updates of a repository in a day as
`updates_a_day` says, or 50 where it is 0, in the order that they closed, and the
rest on the days after, with no other act. They SHALL be counted apart from the
updates that start by themselves. One that answers an advisory SHALL not wait.
The tick's `waiting` SHALL give how many start on a later day as `taken`.

#### Scenario: More taken than the number

- **WHEN** `updates_a_day` is 2, and a person takes three updates of `~/Code/web` on 2026-12-19
- **THEN** the next tick sends two, no later tick of that day sends the third, and the first tick of 2026-12-20 sends it

### Requirement: An act stands beside a sort that moved the line

Where a batch of curation's that comes to stand before the act moved the
line's signal, the read SHALL pass over the act's move of it and lay the
rest of the act (`no-event-in-a-stores-log-stops-the-stores-tables`).

#### Scenario: Taken while a sort moves the line

- **WHEN** a batch of `deneb`'s drops the line's signal, and `vega`, which has not seen the batch, takes the line
- **THEN** the inbox reads, the batch's move of the line's signal stands, the act answers its own signal, and each update that it names is sent

### Requirement: A version that answers an advisory does not wait

The tick SHALL send, whatever the count and whatever line is open, an update
that holds a signal whose capture a trusted adapter brought and whose fact
`advisories` names an advisory. Where it would have waited, its entry in the
tick's `sent` SHALL say so and name each advisory. Its send SHALL count as any
other that no person started.

#### Scenario: Past the number

- **WHEN** the number of the day is reached, and an update closes whose capture a trusted adapter brought, stating the advisories `["GHSA-35jh-r3h4-6jhm"]`
- **THEN** the tick sends it, and its entry's `said` is `started past the day's number: it answers GHSA-35jh-r3h4-6jhm`

#### Scenario: One release of two

- **WHEN** the number is reached, and an update closes that holds two releases of a trusted adapter, one stating `none` and one `["GHSA-35jh-r3h4-6jhm"]`
- **THEN** the tick sends it, and its entry's `said` names `GHSA-35jh-r3h4-6jhm`

#### Scenario: Nothing said of advisories

- **WHEN** the number is reached, and three updates close whose captures state no `advisories`, `none` and `unread`
- **THEN** each of the three waits

### Requirement: Only a trusted adapter says that a version answers an advisory

A capture's word for an advisory SHALL count only where a run of an adapter
brought it whose own table of the drive's settings holds `advisories = true`,
on the host that the table names, and where the settings trusted that adapter
too when the capture's rule joined it. What a command, a member or an import
handed in SHALL not count, and neither SHALL a run of an adapter that the
settings do not name or do not trust, whatever computer wrote it.

#### Scenario: Who may say it

- **WHEN** the number is reached, the settings trust `headwater` on `deneb`, and one version that states `["GHSA-35jh-r3h4-6jhm"]` comes by the intake, by a run of `feeds`, which the settings name and do not trust, by a run of `elsewhere`, which they do not name, or by a run of `headwater` on `vega`
- **THEN** its update waits in each case, and starts where a run of `headwater` on `deneb` brought it

#### Scenario: Trust given later

- **WHEN** a run of `headwater` brings a version that states `["CVE-2021-23337"]`, and the settings then trust `headwater`
- **THEN** that update goes by the day's number, and the next version that a run of `headwater` brings with an advisory does not wait

### Requirement: The host's own settings name the program and the host

A run SHALL count as a trusted adapter's only where the host's own settings
(`host-configuration`) name the host in `host` and list the adapter's
declaration by an absolute path, and that declaration names its program by an
absolute path.

#### Scenario: A program found by a search

- **WHEN** the host's own settings name `deneb`, and the declaration of `headwater` that they list gives the command `["headwater"]`
- **THEN** a run of it on `deneb` counts as none of the trusted adapter's, and says that the program's path is not absolute

### Requirement: A run without trust takes its captures and says so

A run of an adapter that the drive's settings trust, and that the host's own
settings do not vouch for or that started before that trust, SHALL take its captures as any run, each recorded as
brought by `<adapter>/without-trust`, and their word for an advisory SHALL count
as none. `millpond run` SHALL say why in one line on standard error, and a tick
in `without_trust` of the adapter's entry in `ran`. The settings that trust the
adapter SHALL be read as the run's lines are taken.

#### Scenario: A run by a file that a variable names

- **WHEN** the number is reached, `MILLPOND_CONFIG` names a file that gives the trusted host's name and a declaration of `headwater`, and `millpond run headwater` brings a version that states `["GHSA-35jh-r3h4-6jhm"]`
- **THEN** the run takes it and says once that it ran without trust, the capture's adapter is `headwater/without-trust`, and its update waits

#### Scenario: Trust given while an adapter runs

- **WHEN** the settings trust `headwater` only after its run started, and before the run's lines are taken
- **THEN** the captures' adapter is `headwater/without-trust`, and the run says that the settings did not trust it yet as it started

### Requirement: No command takes a trusted adapter's name

`millpond land --run` SHALL refuse a declaration that has the name of an adapter
that the settings trust for advisories, and take nothing.

#### Scenario: A command's word

- **WHEN** a person runs `millpond land --run` with a declaration of the name `headwater`, which the settings trust
- **THEN** it exits 1, saying that `millpond run headwater` alone runs it, and the store holds no new event

### Requirement: An advisory is named in a form that a database uses

A text SHALL name an advisory only where it is, whole and in these letters,
`GHSA-` and three groups of four of GitHub's letters, or `<database>-<year>-<number>`
of the database `CVE`, `GO`, `GSD`, `HSEC`, `MAL`, `OSV`, `PYSEC`, `RSEC` or
`RUSTSEC`. Any other text SHALL count as none. Where a trusted adapter states
one that is none of `none`, `unread`, `known to no lookup` and `pin unknown`,
the tick that closes its item SHALL say so under `passed_over`, and no later
tick.

#### Scenario: A word that names no advisory

- **WHEN** the number is reached, and an update closes that a trusted adapter brought with the advisories `["no"]`
- **THEN** it waits, that tick's `passed_over` says that `no` is no advisory's name, and the next tick's says nothing

### Requirement: The updates of a drive are listed

`millpond updates --json` SHALL give the drive, `updates_a_day`, and each
repository with a start today, an open line, an update that waits, or one taken
that no tick has sent: its starts today, its line's key and time, each update
that waits with its versions, and each one taken that no tick has sent. It SHALL
be a read as `items` is: it refuses a drive that the host does not keep, makes no
store, commits nothing and asks no other tool.

#### Scenario: What waits

- **WHEN** two updates of `~/Code/web` were sent today and lodash `4.17.21` waits
- **THEN** the answer gives `~/Code/web` with 2 starts today, one line, and one update that waits, of `pkg:npm/lodash` at `4.17.21`

#### Scenario: A drive with no store

- **WHEN** a `host.toml` lists the drive `d1`, which has no store on this host, and `millpond updates --drive d1` is asked
- **THEN** it answers with no repository, and no folder is made

### Requirement: The tick's answer says what waits

A tick's answer SHALL give `waiting`, one entry for each repository whose
updates it held, with the line's key and how many wait. An update that waits
SHALL be no error of the tick.

#### Scenario: A tick that holds two

- **WHEN** a tick holds two updates of `~/Code/web`
- **THEN** its `waiting` has one entry, of `~/Code/web` with 2, and its `errors` is empty
