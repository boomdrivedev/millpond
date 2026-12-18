# Verify

The verify stage of `millpond-reads-each-event-by-its-generated-name`,
on `change/millpond-reads-each-event-by-its-generated-name` at `7f32021`,
against `bolt/millpond-names-events-from-its-generated-events` at
`46bac75`.

## Checks

`sluice exec bolt/millpond-names-events-from-its-generated-events`, run
once, passed 4 tasks and recorded their results under their keys for
`7f32021`:

| task | outcome |
|---|---|
| `millpond:format` | passed |
| `root:format` | passed |
| `millpond:lint` (`cargo clippy -p millpond --all-targets -- -D warnings`) | passed |
| `millpond:typecheck` (`cargo check -p millpond --all-targets`) | passed |

The bolt requires `#check-static` alone, so this stage ran no test. The
lint and the typecheck build every target, the tests among them, on the
generated names.

## OpenSpec

- `openspec instructions apply --change millpond-reads-each-event-by-its-generated-name --json`:
  state `all_done`, 6 of 6 tasks complete.
- `openspec validate millpond-reads-each-event-by-its-generated-name --strict`:
  `Change 'millpond-reads-each-event-by-its-generated-name' is valid`.

## Tasks

| task | commit | holds |
|---|---|---|
| 1.1 `act` writes `E::NAME` | `ea7d4e9` | `act<E: livestore_schema::Event>` takes no name; `schema()`, `offered`, `taken` and `imported` call `act(e, c)`; the grep finds no spelled name above `#[cfg(test)]` in `store/open.rs` |
| 1.2 `MAKERS` by its type | `7c83364` | `MAKERS` is `&[(v5::CaptureOffered::NAME, "member")]`; the grep finds only the test's assertion in `store/mod.rs` |
| 2.1 the read's classes | `7b146af` | `Class` has the nine variants; `CLASSES` pairs the twelve generated names in the order of `events::NAMES`; `lay` matches on `class(name)` with no `_` arm, `Unread` passing over why `millpond reads no such event`; the test `each_event_of_the_definition_is_classed_once` asserts the names equal `events::NAMES`; the grep finds no spelled name above `#[cfg(test)]` in `store/read.rs` |
| 3.1 the property test | `7f9964e` | finds the close by `v1::ItemClosed::NAME` and each take by `v5::CaptureTaken::NAME` |
| 3.2 the note intake's test | `b0e3f48` | asserts no event is named `v5::CaptureTaken::NAME`; the `v2.SendRead` assertion stays |
| 3.3 the offers' tests | `7f32021` | both filter `world.acts()` by `millpond::events::v5::CaptureTaken::NAME`; the `world.events()` assertions stay |

Each commit cites
`a-reader-names-each-event-by-its-stores-generated-definition` and its
design decision.

## Spec: drive-store

Requirement "millpond names each event as its generated Rust names it":
outside its tests, millpond writes each row of `acts` under `E::NAME`,
names the maker by `v5::CaptureOffered::NAME`, and reads each row by
its class in `CLASSES`, keyed by generated names. No spelled event name
is left in `store/open.rs`, `store/read.rs` or `store/mod.rs` outside
their tests.

- **The read's classes of the pinned copy's events.** `CLASSES` holds
  the twelve names of `events::NAMES`, in its order, each once:
  `v5.CaptureOffered` is `Offer`, which lays nothing (the read takes
  offers from the `offers` table); `v1.CaptureTaken`, `v3.CaptureRead`,
  `v3.CursorMoved` and `v4.ItemHanded` are `Unread`, passed over why
  `millpond reads no such event`; each other event has the arm that
  reads it. Met.
- **An event the generated Rust gains.** `each_event_of_the_definition_is_classed_once`
  compares the names of `CLASSES` with `events::NAMES` by `assert_eq!`,
  whose failure prints both lists, the new name among them. Met.
- **An event the generated Rust no longer holds.** Every name millpond
  reads or writes is a path to a generated type, `v<N>::<Name>::NAME`,
  so a type the generator drops fails `millpond:typecheck` naming it.
  Met.

## Outcome

The checks pass, OpenSpec's tasks are done and the change is valid, and
the work meets the requirement and its three scenarios. The change is
archived.
