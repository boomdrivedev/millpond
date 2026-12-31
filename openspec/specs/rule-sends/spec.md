# rule-sends Specification

## Purpose
What the tick on the policy's host does with a rule's items: closes each
whose window has come with its brief, sends each closed item of a rule
naming a place kind to a place of that kind through `flume launch`, once,
and writes the place's landing once, read from sluice's record (A.9;
52, 55, 115, 117, 130, 131; C.5, C.7).

## Requirements

### Requirement: Only the policy's host closes and sends

Only a tick on the policy's host SHALL close or send a rule's items: the
host that `[policy] host` names, else the one that ran the newest curation
(curation, "One host carries out the policy"). A tick on any other host
SHALL run its adapters and read landings alone (3, 130).

#### Scenario: A tick on another host

- **WHEN** a tick runs on a host that is not the policy's
- **THEN** it closes and sends nothing

### Requirement: A rule's item closes at its window with its brief

The policy's host's tick SHALL close each open item of a rule whose window
has come since the item was made, or at once for a rule with no window,
by weir's close, which writes the item's brief of its signals' excerpts in
the order of their event times, committed as one `WindowClosed` that
names the window and its rule and carries the item's record and its brief (130, 131; weir 129).

#### Scenario: A window not yet closed

- **WHEN** the item of a ten-minute window made at 10:03 is ticked at 10:05
- **THEN** nothing is closed and nothing is sent

#### Scenario: The first tick after the window

- **WHEN** the same item, holding sluice 0.97.0's and flume 0.30.0's signals, is ticked at 10:10:30
- **THEN** it is closed by one `WindowClosed`, and its brief is sluice's notes then flume's

### Requirement: The send through flume launch

A closed item with a brief and no send, of a rule that names a place kind
and a repository and whose level has a number, SHALL be sent by `flume
launch --json` with `--kind` the rule's kind, `--name <item>--1`, and
`--repository` the folder of the rule's repository (52; C.5), unless it is
an update that waits by `update-limit`, or the settings may start no work by
`inbox-settings`.

#### Scenario: The family's item launched

- **WHEN** the item `family-20261119T101000Z` of the rule `family`, of kind `boomdrive-update`, closes
- **THEN** flume is asked to launch `boomdrive-update` named `family-20261119T101000Z--1` in the rule's repository

#### Scenario: An update past the day's number

- **WHEN** the same item closes on a day when its repository has had its number of updates
- **THEN** flume is asked for no launch of it, and the item stays closed with no send

### Requirement: What the launch carries

The launch SHALL carry the brief of the signals that it starts on by
`--brief-file`, each such signal's stated facts in event-time order by
`--params-file`, the number the settings give the rule's level by
`--priority`, and by `--mark` the inbox, the item, the send's number,
`rule:<name>` and, last, the repository as written (51, 131; C.5). A rule
that names its repository starts on every signal of the item.

#### Scenario: The parameters and the mark

- **WHEN** the item `family-20261119T101000Z` holds sluice 0.97.0's signal and then flume 0.30.0's
- **THEN** the parameters file lists sluice's facts, identity, version `0.97.0` and pin `0.95.1`, then flume's, the priority is 20, the number `[priorities]` gives `normal`, and the mark names the item, `rule:family` and the rule's repository

### Requirement: One send per item and repository, recorded after the launch

A send SHALL be recorded on the item, as the target
`place:<kind>:<name>:<repository>`, in one `WindowSent` that names in `by`
who asked for it, `rule:<rule>`, only after flume launched the place, the
store shut while flume launches; a launch flume refuses SHALL be named in
the tick's errors and record nothing; and an item SHALL never be sent twice
to one repository, a later send of it there in the store's order being
passed over (53, 115).

#### Scenario: A second tick

- **WHEN** the item was sent and the next tick runs
- **THEN** nothing is sent, flume was asked for one launch, the store holds one `WindowSent` by `rule:family`, and the item is listed as sent with its send open

### Requirement: The landing read from sluice's record, once

Each tick SHALL take, once in each repository of an open send to a place,
sluice's record of each branch that its overview names, read or kept. Where a
submission landed, on whichever branch, and the branch it came from, its
`from.head`, else its `from.worktree`, ends with `/<place name>`, the tick
SHALL write the send's landing, naming the branch that it landed on and the
revision, once, as one `SendLanded`, a later landing of the send in the
store's order being passed over (55, 117; C.7).

#### Scenario: The place's work lands

- **WHEN** sluice's record shows `update/family-20261119T101000Z--1` landed on main as `abc1234`
- **THEN** the tick writes the landing as one `SendLanded`, the item's send shows `landing main abc1234`, and the next tick writes none

#### Scenario: The place's work lands on a bolt's branch

- **WHEN** sluice's overview names main and `bolt/the-set-takes-sluice-0-97`, and the bolt's record shows `update/family-20261119T101000Z--1` landed there as `def5678`
- **THEN** the tick asks sluice for the overview and each branch's record once, and writes the landing as one `SendLanded`, the item's send showing `landing bolt/the-set-takes-sluice-0-97 def5678`

#### Scenario: Each sort of submission

- **WHEN** sluice's records hold one landing from the place's own worktree, which names `from.worktree` alone, one of a pull request, whose `from.worktree` is `pull/348` and whose `from.head` is the place's branch, and one of a branch submitted by its name
- **THEN** each is its place's landing

#### Scenario: Work that did not land

- **WHEN** sluice's record shows the place's submission sent back or withdrawn
- **THEN** the tick writes no landing and the send stays open

### Requirement: Records that did not change are not read again

A tick SHALL keep each branch's landings in the drive's per-host state, with
the version of its records that sluice's overview gave. A later tick SHALL ask
sluice for a branch's record only where the version is another, where none is
kept, or where sluice could not read the branch, and SHALL look for each open
send in what is kept too. Where that state is lost, the next tick SHALL read
each branch once.

#### Scenario: A send that waits

- **WHEN** a send waits for its landing, two ticks run, and sluice wrote nothing of `main` between them
- **THEN** the first asks for the overview and for main's record, and the second for the overview alone

#### Scenario: One branch of two moves

- **WHEN** a tick read `main` and `bolt/web-next`, and sluice then lands a place's work on `main`
- **THEN** the next tick asks for main's record and not for the bolt's, and writes the landing

### Requirement: An inbox whose items go to a planner sends nothing

Where the settings say items go to a planner, the policy's host's tick
SHALL close a rule's items and SHALL send none to a place (50, 132).

#### Scenario: Items to the planner

- **WHEN** the settings give `items = "planner"` and a rule's item closes
- **THEN** the tick sends nothing

### Requirement: A branch sluice cannot read hides no landing

Where sluice cannot read a branch's record, the tick SHALL still write a
send's landing that another branch's record shows. Where no branch read
shows it, the tick SHALL leave the send open and name the unread branch
and sluice's words among its errors (117).

#### Scenario: main unread, the landing on a bolt

- **WHEN** sluice cannot read main's record and no bolt's record shows the place's landing
- **THEN** the tick writes no landing and its errors give sluice's words for main; once the bolt's record shows the landing, the next tick writes it with no error

### Requirement: A rule that names no repository starts its work in each one

A closed item of a rule that names a place kind and no repository SHALL be
sent once to each repository that `offered_to` of its signals' captures
names, in the order of their event times and then as stated, save each that
waits by `update-limit`, which judges each repository by itself. A place
SHALL be named `<item>--<n>`, n the number of its start, and its target
SHALL name the repository as stated
(`a-rules-item-sends-a-place-to-each-repository-that-takes-its-releases`).

#### Scenario: A version that three repositories use

- **WHEN** `lodash` 4.17.21, offered to `acme/web`, `acme/api` and `acme/docs`, joins the item `acme-patches-20261224T101000Z` of a rule of kind `update` with no repository, and the policy's host ticks after its window
- **THEN** flume launches one `update` in each of the three, named with `--1`, `--2` and `--3`, and the store holds three `WindowSent`

#### Scenario: The same version read again

- **WHEN** the adapter offers `lodash` 4.17.21 again, and the next tick runs
- **THEN** the capture is held, flume is asked for no launch, and the store holds no new event

### Requirement: Each place holds only the versions offered to its repository

The launch in a repository that a version's facts name SHALL carry the
excerpts and the facts of the item's versions offered to that repository,
and of no other, in the order of their event times
(`a-rules-item-sends-a-place-to-each-repository-that-takes-its-releases`).

#### Scenario: Two versions of one window

- **WHEN** an item holds `lodash` 4.17.21, offered to `acme/web` and `acme/api`, and then `zod` 3.23.10, offered to `acme/web`
- **THEN** the place in `acme/web` holds the words and the facts of both, and the place in `acme/api` those of `lodash` alone

### Requirement: A repository that cannot start holds up no other

Where flume refuses the launch in one repository, the tick SHALL name the
repository and why in its errors, record no send there, and go on with the
item's other repositories. A later tick SHALL try that repository again, at
growing distances.

#### Scenario: One launch refused

- **WHEN** flume refuses the launch in `acme/api`, the second of three, and takes it at the next tick
- **THEN** the first tick sends to `acme/web` and `acme/docs` and names `acme/api` in its errors, and the second sends to `acme/api` alone, named with `--2`

### Requirement: A start that flume refuses is tried again at growing distances

A start that flume refused SHALL be tried again no sooner than a minute after
the first refusal, and after each later one no sooner than twice as long as the
time before, up to an hour. Until then no tick SHALL ask flume for it, and none
SHALL name it in its errors. The host SHALL keep the refusals in the drive's
per-host state, and where that is lost the next tick SHALL try at once.

#### Scenario: A refusal that lasts

- **WHEN** flume refuses the launch in `acme/api` at 10:10:30 and at each time after it, and a tick runs each minute
- **THEN** the ticks at 10:11:30 and 10:13:30 ask flume for it again, and those at 10:12:30, 10:14:30, 10:15:30 and 10:16:30 do not and give no error

### Requirement: The Inbox says why a repository's work does not start

The tick in which flume first refuses a start of a repository with no open line
of refused work SHALL take one capture of the source `millpond`, keyed
`updates/refused/<time>/<item>`, or `-2`, then `-3` after it where that key is
held. It SHALL be titled `Work in <repository> does not start` and SHALL give
flume's words, on one line and cut at 500 characters. Later refusals in the
repository SHALL make no capture while that line is open.

#### Scenario: Each repository has one line

- **WHEN** flume refuses the launches of one item in `acme/api` and `acme/docs` at three ticks
- **THEN** the Inbox holds one line for each of the two, with flume's words

### Requirement: A repository that refuses and accepts in turn gets one line in a day

Within 24 hours of the opening of the repository's last line of refused work, a
refusal SHALL open another only from the seventh refusal of one start on, a
little over an hour after its first.

#### Scenario: A repository that refuses and accepts in turn

- **WHEN** flume refuses a start in `acme/api` at 10:10 and takes it at 10:11, and does the same with a next item at 11:10 and 11:11
- **THEN** the Inbox holds one line of `acme/api`, answered, and the tick at 11:10 names the refusal in its errors

### Requirement: The line of refused work is answered once none stands refused

Once no start of the repository stands refused, because flume took it or because
it is owed no more, the tick SHALL take one capture keyed
`updates/resumed/<time>/<item>`, and in the same event answer the line's signal
and its own. While a tick cannot tell, since the host has no copy of the
repository or flume does not list its places, the line SHALL stay open.

#### Scenario: Two repositories refused

- **WHEN** flume refuses the launches of one item in `acme/api` and `acme/docs` at three ticks, and then takes the one in `acme/api`
- **THEN** the Inbox holds one line for each repository, and only the line of `acme/api` is answered

### Requirement: A start takes its number as it is launched

A start SHALL take, as it is launched, the lowest number that no recorded
send of the item holds, no place that flume holds for the item, and no
start of the item that the tick already asked flume for. The write of a
send SHALL be refused where the item holds a send of that number or to
that repository.

#### Scenario: A version that comes to stand before the close

- **WHEN** `lodash` 4.17.21, offered to `acme/web` and `acme/api`, was sent to `acme/web` as `--1`, the place `--2` was made in `acme/api` and its send not recorded, and another host's take of `zod` 3.23.10 of an earlier time, offered to `acme/docs`, then comes to stand before the item's close
- **THEN** the next tick records the place in `acme/api` with the number 2 and launches one in `acme/docs` named with `--3`, and each of the three repositories has one place

#### Scenario: Two places of one number

- **WHEN** the item holds the send 1 to `acme/web`, and flume holds a place of the item in `acme/docs` that is named with `--1` and that no send names
- **THEN** the next tick records the send 2 to `acme/docs`, whose target names that place, launches nothing there, and says no error, and the tick after it records nothing

### Requirement: A start that was cut off is found and not made again

Before a tick launches a place for an item, it SHALL ask flume for the
places that it holds, the tidied ones among them. It SHALL record the send
of each place of the item in a repository that the item holds no send to,
launch nothing there, and then ask again what the item owes. The places of
every item SHALL be recorded before the first launch, whatever a
repository's number of the day, and each update among them SHALL count in
it.

#### Scenario: A restart in the middle

- **WHEN** millpond is ended after flume made the second of three places and before its send was recorded, and then ticks again
- **THEN** the second place's send is recorded, flume is asked to launch the third alone, and across both ticks flume made one place in each repository

#### Scenario: flume makes the place and answers with an error

- **WHEN** flume makes the place `--2` in `acme/api`, the second of three, and answers its launch with an error
- **THEN** the tick names the error, sends to `acme/docs` as `--3`, and the next tick records the place in `acme/api` and launches nothing

### Requirement: A place is known by its item and its repository

A place named for the item, whatever its number, whose mark is of the drive
and the item, SHALL be the item's place in the repository that its mark
names. Where a stopped tick left it with no send, the next tick with work of
that item to start SHALL record its send, for that repository alone. Work in
an `<owner>/<name>` does not count while this host has no clone of it. Until
some counts, millpond does not know the place, and `flume list` shows it.

#### Scenario: A rule whose repository changed before the record

- **WHEN** the rule names `acme/web`, millpond is ended after flume made the place there and before its send was recorded, and the settings then name `acme/api` in that rule
- **THEN** the next tick records the send to `acme/web`, and no tick launches a place in `acme/api` for the item

#### Scenario: A rule whose new repository has no clone here

- **WHEN** the rule names `acme/web`, millpond is ended after flume made the place there and before its send was recorded, and the settings then name `acme/api` in that rule, of which this host has no clone
- **THEN** the next tick says once that work in `acme/api` is passed over, gives no error and records nothing, the first tick after that clone stands records the send to `acme/web` and launches nothing in `acme/api`, and the tick after it does nothing

#### Scenario: A rule that leaves nothing to start

- **WHEN** millpond is ended after flume made the item's place and before its send was recorded, and the item's rule is then a person's turn
- **THEN** no tick asks flume for its places or records a send of the item, and `flume list` shows the place

### Requirement: Nothing is launched while flume's places are not known

Where flume does not list its places, the tick SHALL launch nothing. Where
it does not give the mark of a place that is named for an item, the tick
SHALL launch nothing of that item. The tick's errors SHALL say so.

#### Scenario: flume does not answer

- **WHEN** flume fails to list its places
- **THEN** the tick launches nothing, its errors give flume's words, and the next tick starts the work

#### Scenario: A place whose mark flume does not give

- **WHEN** flume lists a place that is named for the item and fails to give its status
- **THEN** the tick launches nothing of the item and its errors name the place, and the next tick that reads the status starts the work

### Requirement: A repository's address is the host's clone of it

Where a repository is written `<owner>/<name>`, millpond SHALL take the
folder that `flume clone <owner>/<name> --json` answers, for a launch and
for the read of a landing. `~/` SHALL be read as the home folder, and any
other text as a path. The target SHALL keep the repository as written
(`flume-hosts-clone-is-the-hosts-one-clone-of-a-repository`).

#### Scenario: An address and a folder

- **WHEN** a rule names `acme/web`, whose clone flume says is `/srv/clones/acme/web`, and another names `~/Code/api`
- **THEN** the first's place is launched in `/srv/clones/acme/web`, and the second's in `Code/api` of the home folder

### Requirement: A repository with no copy on this computer is passed over

Where this host has no clone of a repository, or no folder at its path, the
tick SHALL pass over its work and its landings, with no error, and go on with
every other repository. The first tick that finds so SHALL say it under
`passed_over`, and no later one until a copy has stood. Once a copy stands,
the next tick that asks SHALL start the work.

#### Scenario: No clone on this host

- **WHEN** an item goes to `acme/web`, `acme/api` and `acme/docs`, and flume answers no folder for `acme/docs`
- **THEN** the first tick sends to the other two, its errors are empty, and its `passed_over` says that this host has no clone of `acme/docs`, read as `<owner>/<name>`, and how a folder is written; the second says nothing; and the first tick after a clone stands sends to `acme/docs`

### Requirement: A rule starts work for news alone

The tick SHALL start a closed item of a rule that names no repository only
where one of its captures was taken since this host began to start the drive's
work, and only where its rule started work when it joined that capture. An item
that lay in the inbox before SHALL stay there, owed no start. An item that a
person's act names SHALL start whatever its age.

#### Scenario: The first run after an update

- **WHEN** an earlier millpond left the closed item of `lodash` 4.17.21 with no send, this millpond ticks for the first time, and `zod` 3.23.10 is then taken
- **THEN** no tick starts work for `lodash`, `millpond items` gives its `owed` as empty, and the work of `zod` starts

#### Scenario: A rule that did not start work before

- **WHEN** a rule that was a person's turn gathered and closed an item, and the settings then give it a `kind`
- **THEN** no tick starts that item's work, and the next version's work starts

### Requirement: When a host began is kept on the host

A host SHALL keep the time when it began to start a drive's work in the drive's
per-host state, written once, before the first capture that it takes. Where a
send or a line of a rule's item stands in the store, the rule SHALL count as in
effect from that item's newest capture on, so a host whose state is lost goes on.

#### Scenario: A computer whose state is lost

- **WHEN** an item was sent to `acme/web` and `acme/docs`, flume refused `acme/api`, and the drive's per-host state is then removed
- **THEN** the next tick sends to `acme/api`

### Requirement: Each repository's landing is its own send's

A landing SHALL be recorded under the number of the send whose target
names the place, whatever the order the sends were recorded in, and SHALL
leave the item's other sends open (55, 117). It SHALL be laid on the send of
the target and the time that its records name, so two sends of one number
each take their own. A tick SHALL write a landing only where the inbox, with
it laid, holds that send landed.

#### Scenario: The third place lands first

- **WHEN** an item was sent to `acme/web` and `acme/docs` as `--1` and `--3`, then to `acme/api` as `--2`, and sluice's record in `acme/docs` shows its place landed on main as `abc1234`
- **THEN** the tick writes one `SendLanded` with the number 3, and the sends to `acme/web` and `acme/api` stay open

#### Scenario: Two sends of one number that both landed

- **WHEN** the item holds two sends of the number 1, to `acme/api` and to `acme/web`, and sluice's records show both places landed
- **THEN** the next tick writes two `SendLanded`, each send shows its own landing, and no later tick writes another

#### Scenario: A landing that the read passed over

- **WHEN** two hosts each sent the item to `acme/web` as 1, the read passed over the second host's send and its landing, and sluice's record shows the place landed
- **THEN** the next tick writes one `SendLanded` of the send that the item holds, and no later tick writes another

### Requirement: A rule's changed repository starts no old item again

An item that holds a send SHALL be sent on only while its rule names no
repository and each repository that it was sent to is one that its
versions are offered to. A version that a rule joined while the rule named one
repository SHALL start no work in another once the rule names none: where it
still has to start, it starts in that repository alone, and only if it is
offered there. A send of that time SHALL not say that the rule was in effect in
the others.

#### Scenario: A rule that drops its repository

- **WHEN** an item was sent to `~/Code/web` by its rule, and the settings then leave the repository out of that rule
- **THEN** no tick sends the item again

#### Scenario: A rule that then names none

- **WHEN** a rule names `acme/web`, one item that is offered to `acme/web` and `acme/api` is sent there and another still waits, and the settings then leave the repository out of that rule
- **THEN** the first starts nowhere, the second starts in `acme/web` alone, and the next version starts in both

### Requirement: A folder that a rule named is the repository of its origin

Where a rule that named a folder names none, a version that it joined before
SHALL start in the repository that git's `origin` in that folder names, as in
the folder itself.

#### Scenario: A folder's rule that then names none

- **WHEN** a rule names `~/Code/web`, whose git `origin` is `git@github.com:acme/web.git`, an item that is offered to `acme/web` and `acme/api` still waits, and the settings then leave the folder out of that rule
- **THEN** the item starts in `acme/web` alone
