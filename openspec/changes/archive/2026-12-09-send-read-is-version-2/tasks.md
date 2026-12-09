# Tasks

Work in the place on `fix/main--send-read-is-version-2`, cut from
`main`, the base every `sluice exec` below names. Every command runs
inside the devenv shell. Each commit cites
`each-tool-offers-only-schema-versions-the-cloud-speaks@91d76824b72e`
and `a-tools-store-schema-is-spoken-once-the-clouds-pin-on-main-marks-it@37ee35a78192`.

## 1. Version 2 holds `SendRead`

- [x] 1.1 Move `schema/v1/SendRead.schema.json` to `schema/v2/`, its text unchanged, and write `schema/v2/shared.schema.json` with the definitions it uses, `host`, `at` and `key`, as version 1's give them (drive-store, The store's events are one schema in millpond's repository; design 1, 2). Check: `git rev-parse HEAD:schema/v1` answers `4a42ca356a120eff4231904ad36b316a3984f0ea`.
- [x] 1.2 Write the Rust again from `schema/` with weir's generator at the pinned revision, `weir_schema::generate` into `crates/millpond/src/events/`: `v1.rs` is its text before `316e875`, and `v2.rs` holds `SendRead` (design 1, 2). Check: `moon run millpond:schema-generated`.
- [x] 1.3 Write and read a send's read as `v2.SendRead`: `store::write::SendRead` makes `v2::SendRead`, `store::open::schema` materializes it under that name, and `store::read` lays it under that name (drive-store, A send of Boom's read is one commit of its events). Check: `moon run millpond:typecheck`.

## 2. millpond speaks version 1 alone

- [x] 2.1 `SPOKEN` in `crates/millpond/src/store/mod.rs` lists version 1 alone, and its comment says it lists each version boomdrive-cloud's pin on main marks spoken, and that version 2 is in the schema and refused until the cloud marks it. `open::open`, `hold::hold` and `hold::holding` take the `Spoken` a store opens with; `Stores` carries it, `open::spoken()` unless `Stores::speaking`, compiled for the unit tests alone, gives another (drive-store, A store speaks only the versions the cloud's pin marks spoken; design 3, 4). Check: `moon run millpond:lint`.
- [x] 2.2 The unit tests that commit a `v2.SendRead` speak `store::SPEAKS_1_AND_2`: the `opened` of the tests of `store/open.rs` and `store/write.rs`, and through `Scratch::speaking` the `a_send_` tests of `notes.rs` and `status_gives_the_position_in_booms_sends`. `each_event_is_a_row_of_acts_in_sequence` commits the example of each name of `events::NAMES`. `the_generated_events_are_what_weir_writes` copies `v2.rs` with `mod.rs` and `v1.rs`. `each_spoken_version_is_one_the_schema_holds` holds `events::VERSIONS` to 1 and 2 and `SPOKEN` to 1. New: `store::open::tests::a_commit_of_an_unspoken_version_commits_nothing` (drive-store, "A commit of a version the store does not speak") and `notes::tests::a_send_while_version_2_is_unspoken_commits_nothing`, each over a store speaking what a build speaks (design 4). Check: `sluice exec main -- moon run millpond:test`.

## 3. The binary shows a tick that speaks version 1 alone

- [x] 3.1 In `crates/millpond/tests/end_to_end/notes.rs`, `a_send_while_version_2_is_unspoken_is_not_read` runs two ticks answered the send of the entry 42: the first tick's one error names the send, `millpond_local`, `v2.SendRead` and version 2, its `notes` give no send read and the position 0, the store holds no event and the bank nothing under the note's key; the second asks `sends --after 0` again (note-intake, "A send while millpond does not speak version 2"). `a_failing_boom_is_a_ticks_error` shows boom's words in a tick's errors with no send read, and `status_gives_the_position_and_runs_no_boom` the position 0 with no boom run. Check: `sluice exec main -- moon run millpond:test`.
- [x] 3.2 The steps through the binary that need a send read move to the change that lists version 2 in `SPOKEN`, which brings them back from `3555390`: in `crates/millpond/tests/end_to_end/notes.rs`, `a_note_no_elaboration_made_is_taken_once`, `a_note_an_elaboration_made_is_left`, `a_later_tick_asks_after_the_position`, `a_refused_position_is_a_ticks_error`, and the read of a send in `status_gives_the_position_and_runs_no_boom`. Each step stays proved over a store speaking version 2 by the unit tests of `notes.rs`, `status.rs` and `store/read.rs`. Check: `sluice exec main -- moon run millpond:test`.

## 4. The words

- [x] 4.1 Say in `site/src/content/docs/how-it-works.mdx` that a send's record is an event of version 2, committed once the cloud speaks it, with the tick's answer until then (design 3). Check: `sluice exec main -- moon run site:prose site:build`.
- [x] 4.2 The specs: `drive-store` and `note-intake` as this change gives them. Check: `openspec validate send-read-is-version-2 --strict`.
