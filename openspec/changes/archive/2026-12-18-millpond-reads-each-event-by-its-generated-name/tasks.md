# Tasks

Work in the place on `change/millpond-reads-each-event-by-its-generated-name`,
cut from `bolt/millpond-names-events-from-its-generated-events`. Every
command runs inside the devenv shell, as written. Each commit cites
`a-reader-names-each-event-by-its-stores-generated-definition` and the
design decision its task names. Each module that names an event by its
type brings `livestore_schema::Event` into scope as `_` (design 1). No
site page, README or record of `docs/` describes how millpond names an
event, so no task changes one.

## 1. The store writes each event's name from its type

- [x] 1.1 Write each row of `acts` under its event type's name (drive-store, "millpond names each event as its generated Rust names it"; design 3). `store::open::act` becomes generic over `E: livestore_schema::Event`, takes no name, and writes `E::NAME`. `schema()` registers each event with `act(&e, c)`, and `offered`, `taken` and `imported` call `act(e, context)`. The doc comments of `act` and `schema()` say that each row's name is its type's generated name. Check: `devenv shell -- moon run millpond:test-files -- --lib store::open::tests::each_event_is_a_row_of_acts_in_sequence` passes, and `grep -nE '"v[0-9]+\.[A-Z]' crates/millpond/src/store/open.rs` finds no line above the file's `#[cfg(test)]` module.
- [x] 1.2 Name the offer's maker by its type (design 4). `store::MAKERS` becomes `&[(v5::CaptureOffered::NAME, "member")]`, with `crate::events::v5` in scope, and its doc comment says that the name is the generated one. The test's assertion of `("v5.CaptureOffered", "member")` stays. Check: `devenv shell -- moon run millpond:test-files -- --lib store::spoken::each_spoken_version_is_one_the_schema_holds` passes, and `grep -nE '"v[0-9]+\.[A-Z]' crates/millpond/src/store/mod.rs` finds only the line of that assertion.

## 2. The read classes each event by its generated name

- [x] 2.1 Class each event of the definition once, in one table (drive-store, "millpond names each event as its generated Rust names it", "The read's classes of the pinned copy's events"; design 2). `store::read` gets the private enum `Class`, with the variants `Settings`, `Take`, `Import`, `Close`, `Send`, `Landing`, `SendRead`, `Offer` and `Unread`, and the const `CLASSES: &[(&str, Class)]`, which pairs each generated name, as `v1::CaptureTaken::NAME`, with its class in the order of `events::NAMES`: `v1.CaptureTaken`, `v3.CaptureRead`, `v3.CursorMoved` and `v4.ItemHanded` are `Unread`, and `v5.CaptureOffered` is `Offer`. `lay` finds each row's class by its name, `Unread` where `CLASSES` names none, and matches on `Class` with no `_` arm. `Offer` does nothing, and `Unread` passes the event over, why `millpond reads no such event`. Each other arm does what its arm of today's match does. The doc comments of `lay` and the module say that the read classes each event of the generated definition, and cite the claim. New test: `store::read::tests::each_event_of_the_definition_is_classed_once`, which asserts that the names of `CLASSES`, in order, equal `events::NAMES`. Check: `devenv shell -- moon run millpond:test-files -- --lib store::read::tests` passes, `a_take_of_version_1_is_passed_over` among them as written, and `grep -nE '"v[0-9]+\.[A-Z]' crates/millpond/src/store/read.rs` finds no line above the file's `#[cfg(test)]` module.

## 3. Each test that selects events by name takes the generated name

- [x] 3.1 Select the close and each take by their generated names in the read's property test (design 5). `store::read::tests::any_interleaving_of_two_hosts_reads` finds the close by `v1::ItemClosed::NAME` and each take by `v5::CaptureTaken::NAME`. Check: `devenv shell -- moon run millpond:test-files -- --lib store::read::tests::any_interleaving_of_two_hosts_reads` passes.
- [x] 3.2 Select the takes by the generated name in the note intake's test of an unspoken version (design 5). `notes::tests::a_send_while_version_2_is_unspoken_commits_nothing` asserts that no event is named `v5::CaptureTaken::NAME`. Its assertion that the refusal names `v2.SendRead` stays, as drive-store states it. Check: `devenv shell -- moon run millpond:test-files -- --lib notes::tests::a_send_while_version_2_is_unspoken_commits_nothing` passes.
- [x] 3.3 Select the takes by the generated name in the offers' tests through the binary (design 5). `two_offers_of_one_delivery_make_one_capture` and `a_land_takes_no_offer` in `tests/end_to_end/offers.rs` filter `world.acts()` by `millpond::events::v5::CaptureTaken::NAME`. Their assertions of `world.events()` stay, as drive-store and offer-intake state those names. Check: `devenv shell -- moon run millpond:test-files -- --test end_to_end offers::` passes.
