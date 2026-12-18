# Design

## Context

See proposal.md, Why. The generated Rust in `crates/millpond/src/events/`
gives each event two things a reader can name it by. Each event's struct
derives `livestore_schema::Event` with `#[event(name = "v<N>.<Name>")]`,
so `<v5::CaptureTaken as livestore_schema::Event>::NAME` is
`"v5.CaptureTaken"`. `events::NAMES` lists every event's name, by
version and then by name. weir's generator writes both from the pinned
copy, and `millpond:schema-generated` holds them to it.

millpond spells names in three places outside its tests:

- `store::read::lay` matches each row of `acts` by its name, a string
  it spells. A name that no arm spells falls to `_` and is passed over,
  why `millpond reads no such event`. `v5.CaptureOffered` has an empty
  arm of its own: the read takes offers from the `offers` table.
- `store::open::act` writes each row of `acts` under a name that its
  caller spells: `schema()` for each event, and `offered`, `taken` and
  `imported` for theirs.
- `store::MAKERS` names `v5.CaptureOffered` as the event whose `member`
  names its maker. weir's check finds makers by that name.

A test already holds the rows of `acts` to the definition:
`store::open::tests::each_event_is_a_row_of_acts_in_sequence` commits an
example of each of `events::NAMES` and finds one row for each, under
that name, in that order.

boom's judge (`crates/judge/src/ledger.rs`) and sluice's store
(`crates/sluice-store/src/deliveries.rs`) already name their events by
`<type>::NAME`, with `livestore_schema::Event` in scope as `_`. millpond
takes the same form. weir's generator owns the names
(`each-stores-events-have-one-schema-and-one-generator`), and each
reader cites them. No tool keeps a list of names of its own.

## Goals / Non-Goals

**Goals:**

- Every event name in millpond's code outside its tests is the name of
  a generated type, so a renamed or dropped event fails the build.
- The read's choice of what to do with each event is one table, keyed
  by generated names, that a test holds to `events::NAMES`.
- Each test that selects events by name takes the name from the
  definition.

**Non-Goals:**

- No change to what the read lays, passes over or reports, to what any
  command writes, or to any output.
- No change to how the read takes an event's fields from its
  arguments.
- No change to what the read does with a name outside the definition.

## Decisions

### 1. Each name is the generated type's `livestore_schema::Event::NAME`

Each module that names an event brings `livestore_schema::Event` into
scope as `_`, which keeps the name free for millpond's generated
`events::Event` enum, and names the event as `v5::CaptureTaken::NAME`.
A const holds it, and a const table can hold it.

The paths not taken:

- Indexing `events::NAMES`. The index ties to the position, not to the
  event, and a new event moves the positions in silence.
- `events::Event::name()` on a value. A reader of a row of `acts` has no
  value until it reads one.
- `events::Event::read(name, args)` on each row of `acts`, then a match
  on the enum's variants, which the compiler holds whole. It runs the
  schema's check again on every event at every read, and the store's
  check already ran it before the commit. It would also refuse a read
  that today passes an event over. Neither belongs to this change.

### 2. The read classes each event in one table

`store::read` gets a private enum `Class`, one variant for each way the
read takes an event: `Settings` (`v1.SettingsSet`), `Take`
(`v5.CaptureTaken`), `Import` (`v1.CapturesImported`), `Close`
(`v1.ItemClosed`), `Send` (`v1.ItemSent`), `Landing`
(`v1.SendLanded`), `SendRead` (`v2.SendRead`), `Offer`
(`v5.CaptureOffered`), and `Unread`, for the events that carry nothing
for the read (`v1.CaptureTaken`, `v3.CaptureRead`, `v3.CursorMoved`,
`v4.ItemHanded`). One const, `CLASSES: &[(&str, Class)]`, pairs each
generated name with its class, in the order of `events::NAMES`. `lay`
finds each row's class by its name, `Unread` where `CLASSES` names
none, and matches on `Class` with no `_` arm, so the compiler holds the
match to the enum. The arm of `Unread` passes the event over, why
`millpond reads no such event`, as the `_` arm does now.

The new test `store::read::tests::each_event_of_the_definition_is_classed_once`
asserts that the names of `CLASSES`, in order, equal `events::NAMES`.
It fails on an event the definition gains, and names it, until
millpond classes it.

The path not taken: generated names as patterns in `lay`'s match, with
a `_` arm and a separate list of read events for the test. The list and
the arms are then two sources that can drift, and an arm that the list
names but the match lacks falls to `_` in silence.

### 3. A materializer writes its event type's name

`store::open::act` becomes generic over `E: livestore_schema::Event`
and writes `E::NAME`. `schema()` registers each event with
`act(&e, c)`, and `offered`, `taken` and `imported` call `act(e,
context)`. `each_event_is_a_row_of_acts_in_sequence` holds the rows to
`events::NAMES` as it does now, and it also fails where an event of the
definition has no materializer.

### 4. `MAKERS` names the offer by its type

`MAKERS` becomes `&[(v5::CaptureOffered::NAME, "member")]`. A renamed
offer then fails the build, where today weir's check would find no
event of the name and check no maker. The test
`store::spoken::each_spoken_version_is_one_the_schema_holds` keeps
asserting `("v5.CaptureOffered", "member")`: drive-store and
offer-intake state that name.

### 5. Tests select by the generated name, and assert spec-stated names

The claim's "what does not break it" draws the line. A test that
selects events by name takes the name from the definition:

- `store::read::tests::any_interleaving_of_two_hosts_reads` finds the
  close and each take by `v1::ItemClosed::NAME` and
  `v5::CaptureTaken::NAME`.
- `notes::tests::a_send_while_version_2_is_unspoken_commits_nothing`
  finds no take by `v5::CaptureTaken::NAME`. With a spelled name, a
  renamed take would pass this assertion in silence.
- `two_offers_of_one_delivery_make_one_capture` and
  `a_land_takes_no_offer` in `tests/end_to_end/offers.rs` select the
  takes by `millpond::events::v5::CaptureTaken::NAME`.

A test that asserts a name that a spec states stays as it is, among
them `scratch.events()`, `world.events()` and the passed-over events. So
does a test or a fixture that makes an event by a spelled name through
`events::Event::read`, which refuses a name outside the definition:
`store::fixture::palette_offer` and `mcp_offer`, `World::offer`,
`store::open::tests::example`, and each event tuple of
`store::read::tests` that `commit_all` reads.

## Risks / Trade-offs

- [A wrong class in `CLASSES`, such as `v1.ItemSent` paired with
  `Close`] → The test of the classes holds names, not behaviour. The
  read's existing tests of each event, through `lay` and through the
  binary, hold what each class does, and they pass as written.
- [A name outside the definition still reads as `Unread`] → Rows of
  `acts` come only from millpond's materializers, one for each
  generated type, so such a name does not reach `lay` today. What a
  reader does with an unknown event is
  `each-event-is-critical-unless-its-schema-marks-it-skippable`'s,
  which proposal.md leaves out of scope.
