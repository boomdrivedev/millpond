# Verify

The change `millpond-writes-weir-capture-2-into-its-store`, on
`change/millpond-writes-weir-capture-2-into-its-store` at `44ed757`,
against `bolt/millpond-writes-weir-capture-2`.

## Checks

`sluice exec bolt/millpond-writes-weir-capture-2`, run once with no
command: **passed, 7 tasks**, among them `root:licenses`, `root:format`,
`millpond:typecheck`, `millpond:lint` and `millpond:schema-generated`.
sluice recorded the 7 results under their keys for `44ed757`.
`root:licenses` warned only that weir's and LiveStore's crates name no
license, and answered `licenses ok`.

## OpenSpec

- `openspec instructions apply --change millpond-writes-weir-capture-2-into-its-store --json`:
  `state: all_done`, each of the 17 tasks done.
- `openspec validate millpond-writes-weir-capture-2-into-its-store --strict`:
  `Change 'millpond-writes-weir-capture-2-into-its-store' is valid`.

## Requirements and scenarios

Each scenario was read against the code and the test that holds it. No
test was run beyond the gate's checks.

### drive-store

| Scenario | Met by |
|---|---|
| No account names the drive | `store::open::tests::a_drive_no_account_names_has_no_backend` |
| An account names the drive and the cloud does not answer | `store::open::tests::attach` writes each drive with `stores = ["millpond"]` |
| An account names the drive and lists no store of millpond's | `store::open::tests::a_drive_whose_stores_list_no_millpond_has_no_backend`: `Backend::None`, `SyncHealth::NoBackend` |
| The pinned copy and its Rust | `devenv.yaml` pins `schemas` at `ac3cdcf11df06eff7eb14e14e7c8a3bf4425d736`; `devenv.nix` sets `MILLPOND_PUBLISHED_SCHEMAS`; `millpond:schema-generated` passed in the gate; `src/events/` holds `v1` to `v5`, and `v5` holds `CaptureTaken` and `CaptureOffered` |
| A schema changed and its Rust not | `examples/schema-generated/check.rs` reads the pinned copy and names the generated file that differs |
| A schema folder of millpond's own | `schema/` is gone, and the tree tracks no `.schema.json` |
| A send read written as its schema says | `v2.SendRead` is unchanged, held to the pinned copy's `v2/SendRead.schema.json` by the generated Rust |
| A capture's event | `take::tests::a_take_with_no_rule_is_version_5_with_no_join_wait_or_answer`; through the binary, `flow::a_release_lands_once_and_its_rule_gathers_it` finds `v5.CaptureTaken` whose `capture.rec` is `weir-capture/2` |
| A send of two notes taken | `notes::tests` find two `v5.CaptureTaken`, then `v2.SendRead` |
| A commit of a version the store does not speak | `store::open::tests::a_commit_of_an_unspoken_version_commits_nothing`, over `spoken()` of `[1, 5]` |
| The versions a build speaks | `SPOKEN` is `&[1, 5]`; `store::spoken::each_spoken_version_is_one_the_schema_holds` finds each marked stable in `marks.json` |
| A take with no rule | `take::tests::a_take_with_no_rule_is_version_5_with_no_join_wait_or_answer` |
| A take whose rule joins | `take::tests::a_take_whose_rule_joins_names_its_own_signal` |
| A take whose rule waits | `take::tests::a_take_whose_rule_waits_names_its_wait_and_no_move` |
| A store that holds a take of version 1 | `store::read::tests::a_take_of_version_1_is_passed_over`: the inbox holds `0.97.0` alone, and the `v1.CaptureTaken` is passed over, `millpond reads no such event` |
| An import of a record of weir-capture/1 | `store::read::tests::an_import_of_a_weir_capture_1_record_is_refused`: the read refuses naming the place and `weir-capture/1` |

`store::write::event` forms only `v5.CaptureTaken` for a take. No code
outside the generated events writes or reads a `v1.CaptureTaken`.

### keeper-policy

| Scenario | Met by |
|---|---|
| A point release before its soak has passed | `take::tests::a_take_whose_rule_waits_names_its_wait_and_no_move`, with `point-releases` matching `patch` after `production`'s `1d`, and zod 3.23.10's soak since `2026-12-14T09:00:00Z`, taken at `09:05`: one `v5.CaptureTaken` carries the capture, `signals.rec` with `#1` and the wait until `2026-12-15T09:00:00Z`, with no move and no item |

### note-intake

| Scenario | Met by |
|---|---|
| A send while millpond does not speak version 2 | `notes::tests::a_send_while_version_2_is_unspoken_commits_nothing`: spoken `[1, 5]`, refused naming the entry 42, `millpond_local`, `v2.SendRead` and version 2; no event, no `v5.CaptureTaken`, position 0, nothing banked |

### rule-sends

| Scenario | Met by |
|---|---|
| A rule of kind update that names no repository | `tick::send_closed` takes only a `Launch` with `repository: Some(_)`; `flow::an_item_of_a_rule_naming_no_repository_is_not_sent` finds flume asked nothing, no `ItemSent`, and the item closed with no send |

### The site

`site/src/content/docs/how-it-works.mdx` says that the store syncs where
`host.toml` names the drive and lists millpond's store, and that a
capture taken is one event carrying `weir-capture/2` with its rule's
join or wait.

## Verdict

The checks pass, every task is done, the change validates strictly, and
each requirement and scenario is met by the work. The change is ready to
archive.
