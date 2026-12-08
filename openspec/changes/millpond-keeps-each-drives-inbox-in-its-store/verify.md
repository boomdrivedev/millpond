# Verify: millpond-keeps-each-drives-inbox-in-its-store

Verified on `change/millpond-keeps-each-drives-inbox-in-its-store` at
`066d6b4`, 2026-12-08. The whole checks pass, the tasks are done, the
change validates strictly and every requirement and scenario of its
specs is met by the work, so the change is archived.

## The whole checks

Each was run once, through sluice, as `CLAUDE.md` names them.

| run | outcome |
|---|---|
| `devenv shell -- sluice exec main` (the gate, `#check-static`) | passed: 6 tasks (`root:format`, `millpond:format`, `millpond:lint`, `millpond:typecheck`, `millpond:schema-generated`, `models:typecheck`), recorded for `066d6b4` |
| `devenv shell -- sluice exec main -- moon run :#check-fast` | passed: 12 tasks (`root:format`, `root:prose`, `root:hooks`, `millpond:format`, `millpond:lint`, `millpond:typecheck`, `millpond:schema-generated`, `millpond:test`, `models:typecheck`, `site:install`, `site:prose`, `site:build`) |

`millpond:test` ran the library's 41 unit tests and the binary tier,
`end_to_end`, 10 tests (`flow`'s nine and `pack`'s one), all passing.

## OpenSpec

| command | outcome |
|---|---|
| `openspec instructions apply --change millpond-keeps-each-drives-inbox-in-its-store --json` | `state: all_done`, 24 of 24 tasks done |
| `openspec validate millpond-keeps-each-drives-inbox-in-its-store --strict` | `Change 'millpond-keeps-each-drives-inbox-in-its-store' is valid` |

The five claims tasks 2.6 and 3.10 propose each answer `boom show` as
proposed, no version accepted, as their checks ask:
`millponds-inbox-is-weirs-records-laid-in-its-stores-order`,
`a-millpond-command-opens-its-store-only-to-read-or-write-it`,
`millpond-takes-its-drive-from-drive-millpond-drive-or-local`,
`millponds-settings-are-the-newest-settingsset-of-its-store` and
`millponds-raw-bank-and-each-adapters-state-stay-on-their-host`.

## The requirements against the work

Each scenario is met by the tests named, all of which passed in the run
above.

### drive-store

- *The local drive's store*: `flow::a_landed_release_reads_back_in_items_and_status`
  (the folder `stores/millpond_local/`, status naming `local` and
  `millpond_local`), `store::open::the_store_of_a_drive_is_its_folder_of_millponds_state`.
- *The drive from the environment*, *A drive of no drive's form*:
  `store::drive`'s table, `crates/millpond/src/store/wrong/drive/`.
- *No account names the drive*, *An account names the drive and the
  cloud does not answer*: `store::open`'s backend tests,
  `status::the_drive_local_has_no_backend`,
  `status::a_backend_that_does_not_answer_counts_its_events_waiting`.
- *A schema changed and its Rust not*: `millpond:schema-generated`,
  `store::generated::the_generated_events_are_what_weir_writes`.
- *A capture's event*: `store::write::a_takes_event_carries_its_capture_and_its_signals`,
  `take::a_capture_lands_once_by_key_in_one_event`.
- *Read back as written*: `flow::a_landed_release_reads_back_in_items_and_status`.
- *One key taken on two hosts*: `store::read::a_capture_of_a_held_key_is_passed_over`,
  `status::a_capture_passed_over_is_listed`.
- *Two landings at once*: `store::hold::a_second_take_lands_once_the_first_shuts_and_the_inbox_holds_both`,
  the second take waiting until the first shuts, then the inbox holding
  both keys with nothing passed over.
- *A store held past the wait*: `store::hold::a_store_held_past_the_wait_is_refused_naming_it`.
- *A landing while the cloud does not answer*:
  `store::write::a_write_whose_backend_never_confirms_returns_after_the_wait`,
  `status::a_backend_that_does_not_answer_counts_its_events_waiting`.
- *An event the inbox before it settles is passed over*: one test of
  `store::read` for each kind of event passed over, and
  `store::write::a_sends_event_carries_only_the_record_it_adds`, whose
  second `ItemSent` carries only its own record and is passed over as
  "the item holds a send".

### command-line

- *A tick's answer*: `tick`'s answer names `drive`, `host`, `at`, `ran`,
  `landed`, `policy`, `closed`, `sent` and `errors`
  (`crates/millpond/src/tick.rs`); `flow`'s ticks read them.
- *An adapter's cursor*: `flow::a_configured_adapter_runs_and_keeps_its_cursor`.
- *A drive with no cloud*, *The sync of a drive with no cloud*:
  `status::the_drive_local_has_no_backend`,
  `flow::a_landed_release_reads_back_in_items_and_status`.
- *A capture passed over*: `status::a_capture_passed_over_is_listed`.
- *Every command takes its drive*: `land`, `run`, `tick`, `status` and
  `items` take `--drive` through `Which`, and `settings` its own
  `--drive` (`crates/millpond/src/main.rs`); `tick`, `status`, `items`
  and `settings` name the drive, `items` by
  `items::the_answer_names_the_drive_and_lists_its_items` and `flow`'s
  reads of `items`.
- *A branch named*: `flow::an_inbox_named_on_the_command_line_is_refused`.

### intake

- *Fourteen offers in one run*, *An import written, and again*, *Weir's
  conformance pack as a host*: `pack::millpond_passes_every_host_case_of_the_pack`,
  each case's report and its inbox read from the store compared with
  the pack's; each capture one `CaptureTaken` and each import one
  `CapturesImported` by `take`'s unit tests, a held key or import
  committing nothing.
- *The notes banked*: `flow::a_release_lands_once_and_its_rule_gathers_it`
  (the bank holds `notes.md` under the capture's key);
  `store::write::a_takes_event_carries_its_capture_and_its_signals`
  (the event carries `capture.rec` and `signals.rec`, no raw file).

### keeper-policy

- *The family's rule gathers a release*: `flow::a_release_lands_once_and_its_rule_gathers_it`
  (the item, its signal and the move by `rule:family`).
- *A join brought after the close*, *One item made on two hosts*:
  `store::read`'s tests of each, and the property test
  `store::read::any_interleaving_of_two_hosts_reads`.

### rule-sends

- *A window not yet closed*: `flow::a_window_not_closed_sends_nothing`.
- *The first tick after the window*: `flow::the_first_tick_after_the_window_launches_the_rules_kind`,
  the item closed once with sluice's notes then flume's.
- *A second tick*: the same test, flume called once, nothing closed or
  sent again, the item sent with its send open.
- *The place's work lands*: `flow::a_tick_records_the_places_landing_from_sluice`,
  the landing read once and none at the next tick.

Each close, send and landing is committed as one event of its act by
`store::write::write` and `store::write::event`; `flow` proves each act
made once through the binary's answers, and no test counts those three
events in the binary's store.

### host-configuration

- *No configured name*, *A configuration that names an inbox*: `host`'s
  table, `crates/millpond/src/host/wrong/`.
- *The family inbox's bank*: `host::a_drives_inbox_has_its_folders_under_xdgs`.
- *An adapter's cursor*: `flow::a_configured_adapter_runs_and_keeps_its_cursor`,
  the cursor under `adapters/local/`; the schema has no event that
  holds a cursor.

### inbox-settings

- *An unknown field*, *Settings that do not read*, *No settings
  recorded*, *Asking a drive with no settings*: `settings`'s table and
  unit tests.
- *The newest settings stand*: `settings::the_newest_settings_stand`,
  `flow::the_newest_settings_stand_and_set_the_limit`, a 3000-byte
  excerpt cut under the limit 2048.
