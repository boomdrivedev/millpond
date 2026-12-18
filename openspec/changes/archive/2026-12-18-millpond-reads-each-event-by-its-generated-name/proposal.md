# Proposal

## Why

A reader of a store's events takes each event's name from the
definition that weir generates from the store's schema, and a test holds
its selection of events by name to that definition's list of names
(`a-reader-names-each-event-by-its-stores-generated-definition@0f28ed886071`,
on `each-stores-events-have-one-schema-and-one-generator@fdb635162496`).
millpond spells the names itself: the read matches each event by a
string it spells (`store/read.rs`, the match of `lay`), each
materializer writes its row of `acts` under a name it spells
(`store/open.rs`, `act` and `schema()`), and `MAKERS` names the offer by
a string. A renamed event then reads as one millpond does not read, or
loses its maker's check, and no build or test fails. The adversarial
review of 2026-12-18 that the claim cites found millpond among the
readers that spell names.

## What Changes

- Each name millpond uses to read or write an event is the name that
  the event's generated type carries, `livestore_schema::Event::NAME`,
  as weir's generator derives it, and millpond spells none. A renamed
  or dropped event fails millpond's build.
- The read classes each event of the store's definition once, in one
  table keyed by the generated names: one it lays, one it takes from
  the `offers` table, or one that carries nothing for it, which it
  passes over, why `millpond reads no such event`. A test holds the
  table to the definition's list of names, so an event the definition
  gains fails a test until millpond classes it.
- Each materializer writes its row of `acts` under its event type's
  name, and `MAKERS` names the offer by its type's name.
- Each test that selects events by name takes the name from the
  definition. A test that asserts a name a spec states, or that makes
  an event through the generated `Event::read`, which refuses a name
  outside the definition, stays as it is.
- What millpond reads, writes, passes over and reports does not change.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `drive-store`: the Rust that reads and writes the store's events is
  weir's generated Rust, and millpond takes each event's name from it,
  spells none, and classes each event of it for the read, held to its
  list of names by a test.

## Out of scope

- What a reader does with an event of a version its definition lacks
  (`each-event-is-critical-unless-its-schema-marks-it-skippable`). The
  read keeps passing such an event over as one millpond does not read,
  as it does now. It waits on a change of its own under that claim.
- Reading each event's fields through its generated type in place of
  the JSON of its arguments. The fields' names are not events' names,
  and the store's check holds each event to its schema before it is
  committed. It waits on no change.
- The other readers the review found, in boom, flume, rollway, weir
  and the cloud. Each is its own repository's change.

## Impact

- `crates/millpond/src/store/read.rs`: the read's classes and its
  match, and the test of the classes; the property test's selection of
  events by name.
- `crates/millpond/src/store/open.rs`: `act`, `offered`, `taken`,
  `imported` and `schema()`.
- `crates/millpond/src/store/mod.rs`: `MAKERS`.
- `crates/millpond/src/notes.rs`: one test's selection of events by
  name.
- `crates/millpond/tests/end_to_end/offers.rs`: two tests' selection of
  events by name.
- No site page, README or record of `docs/` describes how millpond
  names an event, so none changes.
