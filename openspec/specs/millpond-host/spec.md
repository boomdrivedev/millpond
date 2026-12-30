# millpond-host Specification

## Purpose
The program `millpond host`, one for a computer and its user: it holds each
drive's inbox open and in step with the cloud, starts a tick of a drive when
something is due there, bounds each tick, and answers millpond's other
commands on one socket.

## Requirements

### Requirement: One program holds the inbox of each drive of the host

`millpond host` SHALL run in the foreground, and SHALL hold open the inbox of each drive that a `host.toml` of the host lists, read through weir, and of no other, each in step with the cloud where the drive has one. One SHALL run for a user on a host (`millpond-has-a-resident-millpond-host`, `the-service-manager-ticks-millpond`).

#### Scenario: Two drives listed

- **WHEN** the `host.toml` files list `d1` and `d2`, and `millpond host` starts
- **THEN** it holds the stores `millpond_d1` and `millpond_d2`, and not `millpond_local`

#### Scenario: A second program

- **WHEN** `millpond host` runs as the process 4711, and a second one starts
- **THEN** the second says that one runs already, pid 4711, changes nothing and exits 1, and the first goes on

### Requirement: The program tells the cloud which computer it is

At each connect of a drive's store to the cloud, `millpond host` SHALL say which computer is connected, by the name that the settings' `[policy] host` and each event's `host` give it, and that it offers no room for work. A command that opens a store itself SHALL say no name. Where the cloud refuses the name, `millpond host` SHALL sync the drive without it from its next look, and write one line to its log with the cloud's words.

#### Scenario: The policy's host is connected

- **WHEN** `millpond host` runs on `vega`, and the cloud is asked which hosts are connected to `millpond_d1`
- **THEN** its answer names `vega`

#### Scenario: A name that the cloud refuses

- **WHEN** the cloud refuses the connect of `d1` for the name `vega`
- **THEN** within a minute the drive syncs without the name, and one line of the log gives the cloud's words

### Requirement: The program follows the host.toml files

`millpond host` SHALL read the `host.toml` files again once each minute, open the inbox of a drive that a file lists since, and shut that of a drive that none lists any more. While one of the files does not read, it SHALL shut none (`host-toml-lists-every-drive-the-host-keeps`).

#### Scenario: A drive that leaves the files

- **WHEN** `d1` leaves the `host.toml` files while `millpond host` runs
- **THEN** within a minute it shuts the inbox of `d1`, and ticks `d1` no more

### Requirement: What comes starts a tick at once

For each drive, `millpond host` SHALL look at what is due at its start, at each `v1.CaptureOffered`, `v1.TriggerReceived` and `v1.BatchPassed` that enters the drive's store. An offer that waits and a trigger that no tick has followed SHALL each be due. The tick SHALL be `millpond tick --drive <drive>`, run as its child (`millpond-has-a-resident-millpond-host`).

#### Scenario: A member's words

- **WHEN** an offer of a member's words enters the store of `d1`
- **THEN** a tick of `d1` starts at once and takes it

#### Scenario: Words offered while no program ran

- **WHEN** an offer entered the store while `millpond host` did not run, and it starts
- **THEN** its first look starts a tick, which takes the offer

### Requirement: A batch starts one tick once the cloud holds it

A batch that stands SHALL be due once, when the cloud holds its event, and again only where the tick that followed it had an error, or where this host has become the policy's since (curation, "One host carries out the policy"). While one waits on the host's copy, `millpond host` SHALL look again within seconds of the cloud's order.

#### Scenario: A batch that waits on the cloud

- **WHEN** a `v1.BatchPassed` is written on the host, and the cloud orders it two seconds later
- **THEN** one tick starts within seconds of the cloud's order, and none starts for the batch before it or after that tick

#### Scenario: A host that becomes the policy's

- **WHEN** a tick of `vega` followed a batch while `altair` was the policy's host, and the settings then name `vega`
- **THEN** the next look of `vega` starts one tick, which proposes the batch's new intents that Boom lacks

### Requirement: The look each minute starts a process only where something is due

At least once a minute `millpond host` SHALL look at each drive, and SHALL start a tick only where a source of this host is due by its schedule, an offer waits, a send waits for its landing, a rule's item is to close or to be sent here or opens its repository's line of updates that wait, a trigger or a batch has had no tick, or Boom's sends are due to be read. The look SHALL start no process and ask the cloud nothing.

#### Scenario: Nothing due

- **WHEN** a drive's sources are not due, nothing waits in its inbox, the host has no boom, and ten looks pass
- **THEN** no process is started

#### Scenario: An update that waits

- **WHEN** a closed update of `~/Code/web` waits on that repository's open line, and nothing else is due
- **THEN** no look starts a tick, and the first look after a person takes the line starts one

#### Scenario: An update that a person took for a later day

- **WHEN** a taken update of `~/Code/web` waits for the next day by UTC, and nothing else is due
- **THEN** no look of that day starts a tick, and the first look of the next day starts one

#### Scenario: A repository with no clone here

- **WHEN** a tick passed over work in `acme/docs`, which this host has no clone of, and nothing else is due
- **THEN** no look starts a tick for it within the hour, and one an hour later does

#### Scenario: A start that flume refused

- **WHEN** flume refused a start for the second time at 10:11:30, and nothing else is due
- **THEN** no look starts a tick for it before 10:13:30, and the first look from then on starts one

#### Scenario: A schedule's time comes

- **WHEN** `releases` has the schedule `0 * * * *`, last ran at 09:00, and the look after 10:00 comes
- **THEN** a tick starts, and runs `releases`

### Requirement: Boom's sends are read at their trigger

Where the host has a boom, a tick SHALL be due for Boom's sends at the program's start and an hour after the last tick with no error. In a drive with no cloud, which no trigger tells of a send, it SHALL be due at each look.

#### Scenario: A drive with no cloud

- **WHEN** the host's own `host.toml` lists `d2`, which has no cloud, and a minute passes
- **THEN** a tick of `d2` asks boom for its sends

### Requirement: One tick of a drive runs at a time

At most one tick of a drive SHALL run on a host at a time, whoever starts it: a second one SHALL wait for the first to end. A curation run's reading SHALL take offers only in that same turn. Ticks of two drives SHALL run beside each other. What is due once a tick has ended, and came during it, SHALL start one more.

#### Scenario: Two offers during a tick

- **WHEN** two offers enter the store while a tick of the drive runs, and it does not take them
- **THEN** one more tick starts, once that one has ended

#### Scenario: A tick by hand

- **WHEN** `millpond tick --drive d1` is asked while the program runs a tick of `d1`
- **THEN** it begins once that tick has ended

### Requirement: A tick that passes ten minutes is ended

`millpond host` SHALL end a tick that has run for 600 seconds, with each process that the tick started, and SHALL write one line to its log that names the drive and each source that was running. The lock of such a source SHALL hold up no later run (`no-wait-on-another-tool-holds-a-resident-past-its-bounds`).

#### Scenario: A source that hangs

- **WHEN** `releases` hangs in a tick of `d1` for 600 seconds
- **THEN** the tick and `releases` are ended, one line of the log names `d1` and `releases`, and the next look starts a tick that runs `releases` with no lock in its way

### Requirement: A failure of one drive holds no other and is written once

A drive whose store does not open or whose tick fails SHALL hold no other drive, and SHALL be tried again the next minute. Each failure SHALL be one line of the log, on standard error, for as long as its cause stands, whatever time or temporary folder its words name.

#### Scenario: One drive fails

- **WHEN** each tick of `d1` fails for one cause, and those of `d2` do not
- **THEN** `d2` is ticked as before, and the log holds one line of the failure, naming `d1`

#### Scenario: A cause that comes back

- **WHEN** a tick of `d1` passes after that failure, and a later one fails for the same cause
- **THEN** the log holds a second line

### Requirement: A tick that did nothing writes no line

`millpond host` SHALL write one line for a tick that took, wrote, closed, sent or proposed something, saying what, and none for a tick that did none of these.

#### Scenario: A drive at rest

- **WHEN** an hour of looks and ticks finds nothing to do
- **THEN** the log gains no line

### Requirement: The program answers millpond's commands on one socket

`millpond host` SHALL answer on one Unix socket in millpond's state folder, open to its own user alone: the events of a store it holds, a subscription and a commit, as weir's residents do; and the whole read of a drive's inbox, its sync, a wait until the copy has caught up, a wait until its events reached the cloud, the store's head, and who the cloud shows connected to the store (`each-resident-serves-its-stores-to-a-caller-on-the-host`).

#### Scenario: A read while the program runs

- **WHEN** `millpond host` holds `d1`, and `millpond status --drive d1` is asked
- **THEN** the program answers with the inbox that it holds

#### Scenario: Who is connected

- **WHEN** `millpond host` holds `d1`, the cloud shows `vega` connected to it, and a command asks who is connected
- **THEN** the program names `vega`, and the command opens no store

#### Scenario: A program that does not know the ask

- **WHEN** the program is of an older build, which does not know the ask who is connected
- **THEN** the command says that the program is of an older build and is to be started again, and each other ask is answered as before

### Requirement: The program says why it ends

At SIGTERM, SIGINT or SIGHUP `millpond host` SHALL start no more ticks, wait up to 8 seconds for those that run, end what is left, shut its stores, write one line to its log that says why it ends, and exit 0 within 20 seconds, whatever another tool or the cloud does. It SHALL keep nothing that its next start needs outside the stores and the adapters' files (`a-resident-writes-why-it-ends`).

#### Scenario: Ended and started again

- **WHEN** `millpond host` ends at SIGTERM, an offer enters the store, and it starts again
- **THEN** its first tick takes the offer, and it takes no earlier offer again
