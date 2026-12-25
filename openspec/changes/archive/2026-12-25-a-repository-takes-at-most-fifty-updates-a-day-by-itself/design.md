# Design

## Context

See proposal.md for why. What stands today, in millpond at `4ee73b8`:

- Every start of a rule's work passes `tick::send_closed`. It reads the inbox
  once, and for each closed item with a brief and no send it asks flume for a
  place and then commits one `v1.ItemSent`. Only the policy's host does it.
- `v1.ItemSent` is the event that marks a start. It holds the item, the time
  `at` in UTC, and the target `place:<kind>:<name>:<repository>`, with the
  repository as the rule names it. The read lays it as the item's `SendRecord`,
  with `sent_at` and `target`, and passes over a second send of an item.
- An item whose rule names no repository is passed over (`tick.rs:266`).
- The cloud's Inbox page lists captures by their titles, the newest first, each
  with its signals and their words, and what became of each signal.

What headwater states of a version, read in its code at `53b672178e`: a
capture of the source `release` with the facts `identity`, `version` and
`advisories`. That last fact is a list of advisories' names, or one of the words
`none`, `unread`, `known to no lookup` and `pin unknown`
(`crates/headwater-core/src/report.rs`, `drive.rs`). Its default rules read the
same four words as "no advisory" (`plugins/boomdrive/rules.toml`).

This change needs nothing of a trigger and nothing of a program that stays up. A
later piece brings the function of what is due, which says why a drive needs a
tick now. The limit's place is before the launch in `tick::send_closed`, on one
host, in one tick of the drive at a time, and it counts the store's own events.

## Goals / Non-Goals

**Goals:**

- One function judges each start. The tick and the listing ask it, and so does
  whatever later asks whether a closed item is due.
- Everything it judges by is an event of the store.

**Non-Goals:**

- A bound on how often a source runs, or on places that a person launches.
- An order among versions. headwater alone compares them.

## Decisions

### 1. No new event: a line and an act are captures

The line that waits and the act that takes it are each a `v5.CaptureTaken`,
which millpond writes today and the cloud speaks. So nothing is needed first of
the cloud, the published schemas, weir or headwater, and no store takes a new
version. Checked on 2026-12-25 in the cloud's code at `14df96a7da`:

- `packages/store-tables/src/millpond.ts` makes a row of a capture, of its
  signals, and of each record of `moves.rec` that a `v5.CaptureTaken` carries,
  whichever signal the move is of.
- `packages/ui/src/views/inbox.tsx` lists the capture by its title and shows the
  signal's quote whole, with what became of it.

| | The line | The act |
|---|---|---|
| Key | `updates/waits/<time>/<item>` | `updates/taken/<time>/<item>`, the line's own time and item |
| Source | `millpond` | `millpond` |
| Title | `Updates of <repository> wait for you` | `Updates of <repository> taken` |
| Facts | `repository` | `repository`, and `starts`, the items, left out where none waits |
| Own signal | an `ask` by `millpond`, unmoved | a `commitment` by the host, `answered` |
| Moves carried | none | the line's signal and its own, each `answered` by the other's key |

`<time>` is the instant in UTC as `20261219T101030Z`, and `<item>` the first
item held. A line is open while the inbox holds no capture under its act's key.
Nothing reads the moves to judge: they are there so that no signal of an ended
line waits for curation, and a move that curation made of the line's signal
changes nothing. Where that signal has a move already, the act leaves it.

An act's own signal is needed: a capture with none is shown as one that waits
for a reader.

- Not taken: an event of its own in version 6, such as `v6.UpdatesTaken`. The
  cloud leads the schema, so the limit would wait on a change of the cloud's and
  one of the schemas, and the page would need a change to show the line.
- Not taken: a field of the settings that says what was taken. A drive's owner
  sets the settings, and any member may take what waits.
- Not taken: the command launches the places itself. Two hosts would then send,
  and `v1.ItemSent` has no field that tells a person's start from a rule's.

With no new event, no reader can go wrong by passing one over. A millpond of
before this change reads both as ordinary captures.

### 2. What counts

An **update** is an item of a rule that launches a kind in a repository, with at
least one signal whose capture's source is `release`. The kind's name is not
read, since each drive names its own.

A repository's **starts of a day** are its updates whose send's `sent_at` falls
on that day by UTC, less each item that an act's `starts` names.

- **UTC**, because two computers in two time zones must count the same, and
  `sent_at` is already in it. The line names the day and says UTC.
- The repository is the send's target's, `~/` read as the home folder, so that
  two rules that spell one folder in two ways share one count.
- An update that answers an advisory counts, since no person started it. So 45
  others and 5 of those reach 50.
- Curation's items and items of a person's turn are no rule's start: they are
  neither counted nor held.
- An item is one start, however many versions its window gathered.

The tick reads the inbox once, as today, and adds each place that flume made for
it, even where the store then refuses the send. One host sends, and one tick of a
drive after another, so nobody else adds a start meanwhile.

The tick takes items in the order that they closed. A tick that stopped between
flume's launch and the commit of its send left an item that closed before any
later one, so the next tick asks for that same place first and no other update
takes its turn of the day.

- Not taken: the 24 hours before now. A person cannot say when it lets go.
- Not taken: the drive's or the computer's own time zone. The store holds none.

### 3. The one judgement

`updates::judge` is pure, over the inbox, the keeper's policy, the number and the
instant. For one closed item it answers, in this order:

1. no update: **start**;
2. named by the `starts` of an act of its repository: **start**, uncounted;
3. it answers an advisory: **start**, counted, with words where 4 or 5 would
   have held it;
4. its repository's line is open: **wait** on that line;
5. the starts of the day are at the number or above: **wait**, and a line opens;
6. else **start**, counted.

`tick::send_closed` asks it right before `launch.run()`, and nowhere else is
anything counted. `updates::to_send` gives the closed items that a rule would
send, which the tick and `millpond updates` share.

An item that waits is not due. There is no function of what is due yet. The piece
that brings it, with its reason for a closed item to send, asks `judge` for that
reason, so an update that waits is no reason for a tick.

A version is judged by the capture's facts alone. A capture that states no
`advisories`, or one of the four words, counts as a normal one. A word that
headwater adds later would be read as an advisory's name, as headwater's own
rules would read it, until both are changed.

### 4. The day's turn: a line stays until it is taken

At the day's turn nothing starts by itself. What waits goes on waiting, and each
new update of that repository joins it, until a person takes the line. Other
repositories go on. This is the way that the decision's consequence asks: "a
bump without end stops after 50, whatever its cause". A repository in a circle
would otherwise take 50 more each day with nobody asked.

The cost: a repository that had one busy day takes no update by itself until a
person acts. The line stands in the Inbox all that time, and a version that
answers an advisory still starts.

- Not taken: each day starts afresh, and only the updates of the day that
  reached the number wait. No burst, but a circle runs 50 a day for good.
- Not taken: what waits starts at the turn, up to the number. That is the burst.

A higher number opens no line that stands. It holds off the next one, and the
line is taken with its own act.

### 5. The act

`millpond updates` lists and `millpond updates --take <repository>` writes, as
`settings` and `settings --set` do. The act:

1. finds the repository's open line, comparing folders as design 2 does, since a
   shell writes `~/` out; where none is open it refuses;
2. forms its capture with weir's take and no policy, on the head;
3. makes the two `answered` moves on the inbox which that take gives
   (`InboxAt::check`, then `make_move` twice), and joins the three writes into
   the one event.

Two hosts that take one line write one key, so the read lays the first and
passes over the second whole. An update that reaches the store between the
listing and the act is not in `starts`; the day's count judges it next.

An act frees an update only in the act's own repository. Where the rule names
another one by the next tick, that one's day and line decide. An update whose
rule is gone starts nothing, as any item of a rule that is gone: `millpond items`
lists it as proposed, and an act that named it still stands if the rule returns.

It records the host and no person, as `settings --set` does: a host's event
names no member (`an-event-that-names-its-maker-is-pushed-by-its-maker`).

Every update that waits is started, older versions of one package among them.
millpond does not leave out the older, since only headwater can say which is
older. The kind ends by itself where the pin already holds a newer version.

### 6. millpond's own keys

The facts of a capture come from its source, so a source could say that an
update was taken. `take_lines_in`'s inbox and bank refuse a key whose first
segment is `updates` in any case of its letters, and `import` does too. A disk
that folds case keeps `Updates/` and `updates/` as one folder of the bank. The line and the act go through a
function of their own, `Taker::take_own`, with no policy, since a rule that
matches every capture would move the line's signal into an item.

A capture that another host pushed cannot be refused: it is in the store when this
host reads it, and a millpond of before this change refuses no key. So the read
takes a line and an act only from a capture of the source `millpond` that came by
no run and no import. What stands after that:

- A person or program that can write to the drive's store can write such a capture
  by hand through an older millpond, or an event of its own. No event is signed by
  its host, so no reader can tell. That party can launch work and change the
  settings already.
- A capture of any source under the key of a line's act still ends that line,
  since the act's key is then held. It starts nothing: the day's count judges each
  update that waited, and a new line opens where the number is reached.

### 7. What each surface says

`millpond updates --drive d1 --json`:

```json
{"drive": "d1", "updates_a_day": 50, "repositories": [
  {"repository": "~/Code/web", "started_today": 50,
   "line": "updates/waits/20261219T101030Z/web-bumps-20261219T101000Z",
   "since": "2026-12-19T10:10:30Z",
   "waiting": [{"item": "web-bumps-20261219T101000Z",
                "versions": [{"identity": "pkg:npm/lodash", "version": "4.17.21"}]}],
   "taken": []}]}
```

The tick's answer gains `waiting`: `[{"repository", "line", "updates"}]`. An
entry of `sent` gains `said` where an advisory let it start. A line that the
store refuses is an error of the tick, the update is not started, and the next
tick tries again.

The Inbox shows, with no change to the page, a capture titled
`Updates of ~/Code/web wait for you`, one unmoved signal and its quote:

```text
~/Code/web reached 50 updates on 2026-12-19 (UTC) that no person started. Each later one waits here until you take it.
To start them all: millpond updates --drive d1 --take '~/Code/web'
To see them: millpond updates --drive d1
To change the number: updates_a_day in the drive's settings
```

The repository's name is a person's text. The command writes it as one word in
quotes, each `'` and each backslash outside them, which sh, bash, zsh and fish
read alike. A name with a control character, which could end the line or the paste,
is written as `$'...'` with that character by its number, in the command and
wherever else the line and the act name it. A name that begins with `-` follows
`--take=`.

Once taken it reads as answered, and the act stands beside it:
`Taken: 1 update of ~/Code/web that waited: pkg:npm/lodash 4.17.21.`

### 8. The settings' field

`updates_a_day` is a top-level whole number beside `limit`, `items` and
`lock_stale`. `limit` is taken: it is the bytes of an excerpt. 0 means that no
update starts by itself, and each waits for a person. There is no word for "no
limit"; a high number says it.

## Risks / Trade-offs

- [A repository's updates stop for days where nobody reads the Inbox] → The line
  is unmoved and counted there, and advisories still go through.
- [A take of many versions starts as many places] → `millpond updates` shows them
  first, and flume starts each as it has room.
- [A stop between flume's launch and the commit of its send] → The next tick asks
  flume for the same place again, first, and counts it then. Over the day's turn it
  counts on the day that its send is recorded.
- [Two names of one repository that are not one folder, such as `acme/web` and
  `~/Code/web`, have two counts] → One drive's rules name a repository in one way.
- [An agent on the host can run the act] → As it can run `settings --set`. The
  store says which host did.
- [A policy's host behind on its sync misses an act] → The next tick has it.

## Migration Plan

Nothing is switched on: a host ticks only the drives that its settings name. The
number is 50 from the first tick of the new build, and the sends of that day by
the older build count, since they are the same events.

A millpond of before this change refuses settings that hold `updates_a_day` as an
unknown field, whole. So a drive's owner sets it once every computer that keeps
the drive has this version. The site says so. To go back, record settings
without the field first; the older build then sends whatever waits.
