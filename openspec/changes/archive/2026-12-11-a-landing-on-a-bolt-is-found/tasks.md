# Tasks

Every command runs through sluice, as written. A test check runs
through `millpond:test-files`, which passes what follows `--` to `cargo
test -p millpond`.

## 1. The tests, failing on main

- [x] 1.1 Give the end-to-end tests a fake sluice of every branch: `crates/millpond/tests/end_to_end/common.rs` writes `fake/sluice`, which appends its arguments to `out/sluice/calls`, prints `out/sluice/overview.json` for `overview`, else no branch, and for `status <branch>` prints `out/sluice/status/<branch>.json`, else no submission, or fails where `out/sluice/status/<branch>.unreadable` stands; `World::sluice_records` and `World::sluice_unreadable` write them (rule-sends, The landing read from sluice's record, once; design 1). Check: `sluice exec main -- moon run millpond:test-files -- --test end_to_end flow::a_tick_records_the_places_landing_from_sluice`.
- [x] 1.2 Add the end-to-end tests `flow::a_tick_records_a_landing_on_a_bolts_branch`, which also holds the fake's calls to the overview and each branch's status once, and `flow::a_branch_sluice_cannot_read_hides_no_landing_on_another`, and see both fail on main's code (rule-sends, both requirements; design 1, 3). Check: `sluice exec main -- moon run millpond:test-files -- --test end_to_end flow::` fails those two alone.

## 2. Every branch's record

- [x] 2.1 In `crates/millpond/src/send.rs`, read a repository's records as `Landings`: `sluice overview --json`'s `branches[].branch`, then `sluice status <branch> --all --json` of each, keeping each branch's refusal; `Landings::of(name)` gives the first landed submission whose `from.head` ends with `/<name>`, its `branch` and `landed_as`, or an error naming each unread branch where none is found; `default_branch` goes, and the module's head comment says what it reads (design 1, 3). Check: `sluice exec main -- moon run millpond:test-files -- --test end_to_end flow::`.
- [x] 2.2 In `crates/millpond/src/tick.rs`, `read_landings` reads each repository's `Landings` once a tick, the store let go, and looks up each open send in it (design 2). Check: `sluice exec main -- moon run millpond:test-files -- --test end_to_end flow::a_tick_records_a_landing_on_a_bolts_branch`.
- [x] 2.3 Bring `flake.nix`'s comment to a millpond that asks git nothing. Check: `sluice exec main -- moon run root:format`.

## 3. The change whole

- [x] 3.1 Validate the change. Check: `devenv shell -- openspec validate a-landing-on-a-bolt-is-found --strict`.
- [x] 3.2 Run the crate's whole suite and the gate's checks. Check: `sluice exec main -- moon run millpond:test` and `sluice exec main`.
