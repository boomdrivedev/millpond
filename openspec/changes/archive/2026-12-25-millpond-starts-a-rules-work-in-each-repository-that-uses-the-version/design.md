# Design

## Context

See proposal.md for why. What stands today, in millpond at `4ee73b8`, which is
main's newest and the bolt's:

- weir's take reads the policy in the capture's write. For a rule with a kind and
  no repository it makes no move where `offered_to` names none, and a join
  otherwise (weir at `d9d6029e`, `crates/weir-capture/src/take.rs`, `rule_move`).
- `weir_policy::Outcome::repositories` gives the repositories where a rule's
  outcome runs for a capture's facts: the rule's own, else each text of
  `offered_to`, once, in order. millpond never calls it.
- `tick::send_closed` passes over an item whose rule names no repository, and an
  item that holds a send. It names each place `<item>--1`.
- `store::read` lays the first `v1.ItemSent` of an item and passes over the rest.
- `v1.ItemSent` holds the item, a number and the target, so one item can have
  many sends with no new event.

What headwater states, read in its code at `09d07ba3`: `offered_to` lists each
repository whose pin is older and whose `[updates] ignore` leaves the package
out, as `<owner>/<name>` from its clone's `origin`
(`crates/headwater-core/src/drive.rs`, `plugins/boomdrive/src/lib.rs`). Its rule
`release-channel-bump` names no repository and has no window. Its script reads
only each version's identity, version and steps from the parameters, and takes
the pin from its own checkout, so facts stated for several repositories mislead
none of them.

What flume does, read in its code at `993407c2` and checked on 2026-12-25 by
asking the installed one, `14d68be9`, from a folder outside any repository:

- `flume launch` takes a folder, and finds no clone by an address.
- `flume clone <owner>/<name> --json` gives the host's clone as `clone.folder`,
  or null with exit 0 where `[host] clones` is not set or no clone stands.
- `flume list --all --json` gives each place that flume keeps, with `place`,
  `name` as `<kind>--<name>` and `repository`, the tidied ones among them.
- `flume status <place> --json` gives a place's `mark`, a tidied one's too.
- A second launch of a repository, kind and name is refused while the place or
  its branch stands, and is taken again once flume tidied it.

The rules that bind:
`a-rules-item-sends-a-place-to-each-repository-that-takes-its-releases@cb717293239a`,
`a-releases-work-runs-in-each-repository-that-takes-it@f37018c316e4`,
`a-bump-holds-one-version-and-its-script-makes-it-again-on-a-conflict@1318b128211e`,
`headwaters-plugin-carries-the-whole-update-path-as-one-package@b9608965aa55`,
`flume-hosts-clone-is-the-hosts-one-clone-of-a-repository@687b55780d3a`,
`a-launch-carries-its-callers-settings-holds-recipients-and-mark@a29d9c4bb2e4` and
`a-millpond-command-opens-its-store-only-to-read-or-write-it@234c174a8eae`.

## Goals / Non-Goals

**Goals:**

- One pure function says which starts an item still owes. The tick asks it, and so
  does whatever later asks whether a closed item is due.
- What was started is read from the store and from flume. millpond keeps no note
  of its own on the host.

**Non-Goals:**

- Finding who uses a version. headwater states it, and weir reads the fact.
- A start for a repository that began to use the package after the version landed.
  A capture is held once with its facts. The next version names that repository.

## Decisions

### 1. What an item owes

`starts::owed(inbox, keeper, item)` is pure. It answers a list of `Start`: the
item, its rule, the kind, the repository as written, the signals that it starts on,
the brief, the parameters and the priority. A `Start` has no number (design 4). It
answers none where the item is open, has no brief, is a person's turn, or its rule
is gone or has no number for its level.

- **A rule that names its repository** owes one start, with the item's whole brief,
  where the item holds no send. This is today's behaviour.
- **A rule that names none** owes one for each repository. The list is built from
  the item's signals in the order of their event times, then of their names, each
  signal's capture giving `rule.outcome.repositories(&facts)`, each repository
  once. One that the item was already sent to is owed no more.

**The list can grow and move after the item's first send.** A host that closes and
sends while the cloud is out of reach has its events laid after those that another
host pushed meanwhile. So another version's take can come to stand before the close,
and another host's take of the same key, with other facts, before the one that was
held. Each changes which repositories the item names and in what order. So the
order gives no number, and what was started is known by its repository alone.

**A changed rule.** Where the item holds a send to a repository that is not in the
list, it owes nothing. Without this, leaving the repository out of a rule would
send every old item of that rule again.

- Not taken: the number as the place in the list. The list moves, so a repository
  could get the number, and with it the name, of another's place.
- Not taken: `--1` in every repository. A send's number is one within its item, in
  the event and in the cloud's table.

### 2. What each place holds

For one repository, the signals are those whose capture names it. The brief is
their excerpts, joined by a blank line as weir's close joins them, and the
parameters are their facts. Where every signal of the item names the repository,
the brief is the item's to the byte, which a test holds.

weir's `InboxAt::send` writes the item's whole brief on the send's record. For a
window whose versions go to different repositories, the record so holds more than
the place got. What the place got can be read again at any time from the item and
its facts, since neither changes.

- Not taken: a brief of its own in the record. It needs a change of weir's, for a
  text that can be made again.

### 3. The folder of a repository

`send::folder(repository)` answers a folder or why there is none:

- `<owner>/<name>`, two parts that are not empty, with neither `~`, `.` nor `..`
  as the first: `clone.folder` of `flume clone <owner>/<name> --json`. Null is
  `this host has no clone of acme/docs, read as <owner>/<name>; write a folder as
  ~/Code/web or /srv/web`, since a folder written `Code/web` has an address's form.
- `~/…`: under the home folder, as today.
- anything else: the path as written.

`Launch::args` and `Landings::read` both go through it. A rule may so name
`repository = "acme/web"` too, which weir's own example does and which reads today
as a folder beside the tick's working directory.

A repository is its text as written. An adapter gives each one in a single spelling:
`acme/web` and `Acme/Web` in `offered_to` are two starts. That is the adapter's
fault and millpond joins no spellings, as the site says where it describes
`offered_to`.

The target keeps the address as written, since a folder is one host's, and the
store is read on every host.

- Not taken: millpond reads `[host] clones` or the folders under it. The rule for
  where a clone lies is flume's.
- Not taken: the checkouts that headwater's configuration lists. They are one
  adapter's settings, and a capture of another adapter states `offered_to` too.

### 4. A restart in the middle

The store is shut while flume launches, so a stop between flume's launch and the
commit of its `ItemSent` leaves a place that no send names. Today the next tick
asks for it again, flume refuses, and so does each tick after, with the landing
never read. Were the place tidied by then, a second one would be made.

**A place is known by its item and its repository, never by its number.** The mark
names both: `millpond <drive> <item> send <n> asked by rule:<rule> in <repository>`,
the repository as written and last, so one with a space in it still reads. The
number is only what the place's name ends with.

So the tick asks before it launches, for each item that owes a start. A start in an
`<owner>/<name>` does not count while this host has no clone of it. A path always
counts, since millpond does not look for the folder. Until a start counts, millpond
does not know a place that a stopped tick left with no send, and `flume list` shows
it. For each such item:

1. It asks `flume list --all --json`, once for the tick.
2. It takes each listed place whose `name` is `<kind>--<item>--<n>`, whatever the
   kind and the number, and asks `flume status <place> --json` for its mark. A mark
   of this drive and this item makes it a place of the item. Two drives can each
   have an item of one name, and the mark names the drive.
3. It records each such place that no send names, with no launch: in the repository
   that its mark gives, of the kind and with the number that its name gives. Its
   entry of the tick's `sent` holds `found`, the place, in place of `params`,
   `launch` and `flume`. A place in a repository that the item holds a send to is
   not recorded, since that send stands for the work there.
4. It reads the inbox and asks `starts::owed` again. A place that was made under an
   earlier form of the rule is so recorded for the repository that it runs in, and
   an item that such a place settles owes nothing more.

**A start takes its number only as it is launched** (`starts::Held`): the lowest that
no recorded send of the item holds, no found place of it, and no start that this
tick already asked flume for. The last is needed since a refusal does not say that
no place was made: were flume to make api's place as 2 and answer with an error,
docs would take 2 too, and one of the two could not be recorded under its number.
So a repository that flume refused gets the lowest free number at the next tick.

Where the list cannot be read, nothing is launched. Where flume does not give the
mark of a place that is named for an item, nothing of that item is launched or
recorded, and the error says so. A place that a person dropped was started, so it is
recorded and not made again.

The points where a stop can fall, each with a test (tasks 3.3 and 3.8):

| The stop | What the next tick finds | What it does |
|---|---|---|
| after the close, before any launch | no send, no place | launches all |
| while flume is asked, before the place is made | no send, no place | launches that one and the rest |
| after the place is made, before its send is recorded | no send, a place with the mark | records it, launches the rest |
| flume made the place and answered with an error | no send, a place with the mark | records it, launches the rest |
| after a send is recorded | that send | launches the rest |

The commit forms the send at the head again and refuses where the item holds a send
to that repository there, or one of that number. So two ticks at once record one,
and flume refuses the second of two launches of one name in one repository.

**After such a refusal** the place stands and no send names it, or a send stands for
its repository. The tick names the refusal in its errors and starts nothing there.
The next tick finds the place by its item and its repository, and settles it once:

- The item holds a send to that repository: there is nothing to record or to start,
  and nothing is said.
- Another send holds its number: the place is recorded under the lowest number that
  is free. Its target still names the place as flume does, so its landing is read
  from its own branch and recorded under the send's number (design 5).

Neither is refused again for the same reason, so no tick repeats it.

- Not taken: asking flume only after it refuses a launch. It says so in words
  alone, and it takes the launch again once the place was tidied.
- Not taken: a note on the host before each launch. It says that a launch was
  asked for, never that it was made, so flume must be asked all the same.
- Not taken: an event before the launch. No version of the store has one.

### 5. The read keeps one send for each repository

`store::read` passes over a send where the item holds one whose target names the
same repository, by `send::place_of`; a target of another form is compared whole.
The words become `the item holds a send to acme/web`.

`Read` gives the number of each send as its `ItemSent` records it, by item and then
target, since weir's record of a send holds none. The landing of an open send is
written under that number. So sends that were recorded out of order settle by their
own number, and so does one whose number is not the one that its place's name ends
with (design 4).

**A landing is laid on the send that it is of.** Its event holds the item and the
number, and two sends can both be 1 (Risks). Its records name the send as weir does,
by its target and its time. So the read finds the send there, in what it laid of the
item's sends. It passes the landing over where that send holds one, or where the item
holds no such send, as where the send itself was passed over. weir's read would refuse
the whole inbox for a landing of a send that it does not hold.

**A landing is written once.** Before it commits a landing, `store::write` lays the
store's events with the new one after them, and refuses the write where the read
passes it over, whatever the reason. The tick then names the landing in its errors and
writes nothing. This is one more lay of the store for each landing written, and none
for any other tick.

An older millpond that reads such a store passes over each send but the first. It
shows less, and starts nothing by it, since it sends no such item.

### 6. One item for each version

A rule with no window closes its item at the next tick. weir's take joins a capture
into the rule's open item, whatever name it is handed, so all that one run brings,
and all that lands before the next tick, is one item, and a repository gets one
place for two versions. The decision asks for one each.

`take::own_item(inbox, taken, windowless)` gives the take back with its join
renamed where the rule has no window and the inbox holds an item of that name:
`-2`, then `-3`, the first that is free. `take::own_write` then forms weir's take on
the tip that the inbox leaves once each open item of that rule is closed, so weir
makes the new item. The write holds none of those closes, and the head takes it: it
adds a capture, a signal, a move and an item. The earlier items stay open for the
tick, which closes each. Both inboxes that weir's take writes through go through
it: `take::StoreInbox` and `notes::SendInbox`.

- Not taken: one place for each version at the send. The item would then have
  sends by repository and by version, and one item is one start in a repository to
  the count of a day's updates.
- Not taken: a finer time in weir's name. It moves the name of every item, for a
  rule that millpond's own write can keep.

Two hosts that each take a capture for one rule in the same second, neither having
seen the other's, still make one item, as the read keeps the first record and lays
both moves. The one place then holds both versions, and loses neither.

### 7. What a tick says

`sent` has an entry for each repository, as today for each item. `errors` names the
item and the repository: `acme-patches-20261224T101000Z in acme/docs: this host has
no clone of acme/docs, read as <owner>/<name>; write a folder as ~/Code/web or
/srv/web`.

`millpond items` lists each send with its target and its outcome. For a closed item
of a rule that names a kind it also gives what is still to come, by
`starts::to_come`:

- `offered_to`: each repository that the item's versions name, read from their facts
  whatever the rule says now.
- `owed`: each repository where the next tick starts work, by `starts::owed`, the
  tick's own function, and none where the settings hand the items to a planner.

A repository in the first with no send and not in `owed` was left out by its rule. The
tick reports no error for it, since a person changed the rule. A place that was made
and not yet recorded is still in `owed` while its item has work to start there: only
flume knows of it, and a read asks flume nothing. Where the rule changed before a tick
recorded it, and leaves its repository out, that is not in `owed`. `offered_to` can
still hold it, since that is read from the versions. The next tick with a start of the
item that counts, as design 4 says, records the place. Until then millpond does not
know it, and `flume list` shows it.

### 8. The other planned changes

**The program that stays up** (`millpond-host-runs-each-source-when-news-of-it-comes`,
read at `71c2dc08`). This change needs nothing of it. It takes no
`TriggerReceived`, no end of a run, no socket and no newer weir, and it works under
the tick that a timer starts each minute. So it can be built first. That plan's
design 12 expects this change to use its read of triggers and to name the row that
marks work as started. The row is `v1.ItemSent`, one for each repository, and
nothing else is needed, since a tick starts work from the inbox's rows alone. Its
function of what is due asks `starts::owed` for its reason of a closed item to send,
as `millpond items` does.

**The most updates in a day**
(`a-repository-takes-at-most-fifty-updates-a-day-by-itself`, built and read at
`fa88d8dc`, on another branch than this one). It judges one item, which has one
repository. Here one item has many starts, and each `Start` is a value with its own
item and repository. Whoever joins the two does this:

- `tick.rs`, `send_closed`: go over the `Start`s of `starts::owed` in place of
  `updates::to_send`, the items in the order of `closed_at` and then of name. Call
  `updates::judge` with the `Start` in the loop over what is still owed once the
  found places are recorded, before `Held::take` gives it a number and `launch.run`,
  the one launch of the tick. A place that is found was made already: it is recorded
  and never held.
- `tick.rs`, `send_closed`: call `Standing::count` with the start's repository for
  each place that flume made, launched or found, by the repository that its launch
  or its mark names, whether or not the store then takes its send. The count is by
  repository and never by number, so a number that changes moves no count.
- `updates.rs`: `Standing::read` counts each send of an item, where it now takes the
  first, so a rule that names no repository counts in each one that it starts in.
  `judge`, `open_line`, `Listed` and `take` take a `Start`, whose `signals` name
  the releases that it brings. An act still frees the pair of repository and item.
- `send.rs`: nothing. `expand`, `place_of` and `target` keep their forms. `Standing`
  keeps its key by `expand`, which leaves an address as written, so the listing asks
  no other tool and each host counts the same. A drive whose rules name one
  repository both by its address and by a path then has a count for each.
- `take.rs`, `StoreInbox::write`: refuse a key that is millpond's own first, then
  form the write by `own_write`. A capture of millpond's own joins no rule's item,
  so `OwnInbox` keeps `write_of`.

Both plans and this one change `rule-sends`, "The send through flume launch". The
one that lands later takes in the other's words.

**The drive's page.** The cloud's table `sends` keeps the first send of an item
(`packages/store-tables/src/millpond.ts:492` in boomdrive-cloud), so the page shows
one repository of several, and never the others' landings. The store holds them all,
so the table shows them once it compares the repository too
(`the-inbox-keeps-each-repository-that-an-items-work-was-sent-to`).

## Risks / Trade-offs

- [A host with no `[host] clones` starts none of this work] → The tick names each
  repository and why. The two pieces of work in proposal.md set the folder.
- [A repository that this host never clones is an error of every tick] → As with a
  refused launch today. The item's other repositories start.
- [A place that was made, landed and forgotten by flume before the next tick is
  made again] → It needs millpond to be down for all of that time. headwater's
  script then finds the version in the pin and submits nothing.
- [Leaving out a rule's `<owner>/<name>` can start an old item in the other
  repositories that its versions were offered to] → Only where the named one is
  offered them too. The kind ends by itself where the pin holds a newer version.
- [One window's close starts many places] → The decision accepts it. flume starts
  each as it has room, and the limit of a day's updates bounds each repository.
- [Two hosts that both send for the policy while neither sees the other can each
  record a send of the number 1] → One host acts for the policy, so it needs a
  change of that host while the cloud is out of reach. The read then keeps
  both sends where they are to two repositories, and each takes its own landing. The
  cloud's table keys a send and its landing by the item and the number.
- [A place that was made and not recorded stays unrecorded while no work of its item
  can start on this host, as where a person changed the rule so that nothing is owed,
  or only a repository with no clone here] → Nothing is started twice. Its landing is
  not read, and `flume list` shows it. To find it, each tick would ask flume for all
  its places, for as long as the clone is missing or the rule leaves nothing to
  start.
- [An inbox of many items] → An item that owes nothing asks neither for its places nor
  for its numbers, and `Read` keeps the numbers under each item.
- [More processes for a tick] → A tick that owes nothing asks flume for no places.
  One that starts something asks for them once, and for the status of each place
  that is named for the item. Each repository that is an address
  is one `flume clone`, for its starts and again for the landings of its open sends.

## Migration Plan

Nothing is switched on: a drive starts this work only where its settings hold a
rule with a kind and no repository.

Where a drive has such a rule today, its closed items with no send start at the
first tick of the new build, each version that waited in each repository that it
was offered to. `millpond items` lists them before, with their repositories in
`owed`, and the site's page and the README say so to a user. A
version that a newer one has passed ends by itself with nothing to do.

The policy's host takes the new build first. To go back, the older build reads the
same store, shows the first send of each item and starts nothing more.
