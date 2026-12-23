# Verify

The verify stage of
`millpond-refuses-a-read-of-a-drive-that-it-does-not-keep`, on
`change/millpond-refuses-a-read-of-a-drive-that-it-does-not-keep` at
`53b2edb`, against `bolt/millpond-keeps-stores-for-known-drives-alone` at
`aa6e0b8`.

## Outcome

The work holds. The checks pass, the tasks are done, the change is valid,
and every requirement and scenario of its specs is met.

## Checks

`sluice exec bolt/millpond-keeps-stores-for-known-drives-alone`, run once,
exited 0: `passed: 8 tasks (3 replayed)`, recorded for `53b2edb`.

| task | outcome |
|---|---|
| `root:format`, `millpond:format` | passed |
| `root:prose`, `site:prose` | passed, replayed |
| `millpond:lint`, `millpond:typecheck` | passed |
| `millpond:test` | passed: 115, 3 and 35 tests, none failed or ignored |
| `site:build` | passed, replayed |

sluice left out `site:archive`, which runs only in its pool, `forge`.

## OpenSpec

- `openspec instructions apply --change millpond-refuses-a-read-of-a-drive-that-it-does-not-keep --json`:
  `all_done`, 13 of 13 tasks complete.
- `openspec validate millpond-refuses-a-read-of-a-drive-that-it-does-not-keep --strict`:
  `Change 'millpond-refuses-a-read-of-a-drive-that-it-does-not-keep' is valid`.

## A listed name of any form

design's ruling (boomdrive-design, 2026-12-22, by
`every-tool-takes-its-drive-through-weirs-one-reading-of-host-toml@8cda179f9303`)
is that a read may not refuse a listed name for its form. The work follows
it:

- `Stores::kept` looks for a store's folder only for a text of an id's
  form. Any other text goes straight to weir's `take_drive`, and no path
  is made from it.
- weir's `NotADrive` becomes the one refusal, with the list of the host's
  drives. weir answers a file that does not read before it answers
  `NotADrive`, so a text of any form is refused naming that file.
- `MILLPOND_DRIVE` is taken as `--drive` is. Writes still go through
  `command_drive`, which refuses such a text for its form.

## Scenarios

Each test named here passed in `millpond:test`.

### drive-store

| scenario | shown by |
|---|---|
| A status of an unknown name | `store::kept::tests::an_unlisted_drive_is_refused_with_the_hosts_drives`; exit 1 in `reads::a_read_of_an_unknown_name_leaves_the_state_folder_as_it_was` |
| Each read is refused | the same `reads` test, over the three reads |
| An unknown name of no id's form | `reads::an_unknown_name_with_a_space_is_refused_with_the_hosts_drives` |
| A host that lists no drive | `store::kept::tests::a_host_that_lists_no_drive_says_so`; `flow::an_inbox_named_on_the_command_line_is_refused` |
| A drive with a store that no host.toml lists | `reads::a_write_makes_the_store_of_an_unlisted_drive`, with the drive `d3` |
| An unknown name leaves the state folder as it was | `reads::a_read_of_an_unknown_name_leaves_the_state_folder_as_it_was` |
| A host with no state folder | the same test's first half |
| A listed drive with no store yet | `reads::a_listed_drive_with_no_store_reads_as_empty` |
| A write makes the store | `reads::a_write_makes_the_store_of_an_unlisted_drive` |
| A drive asked by its name | `reads::a_drive_is_read_by_its_name` |
| A drive asked by a name of no id's form | `reads::a_drive_is_read_by_a_name_with_a_space` |
| A name from the environment | the same test, over the three reads |
| A name of two drives | `store::kept::tests::a_name_of_two_drives_is_refused` |
| An unknown name beside a broken file | `store::kept::tests::an_unlisted_drive_beside_a_broken_file_is_refused_naming_it` |
| A drive with a store beside a broken file | `store::kept::tests::a_drive_with_a_store_reads_beside_a_broken_file` |
| The drive from the environment | `store::drive::tests::each_drive_answers_as_its_snapshot`, the case `a-drive-from-the-variable`, whose code `land` takes its drive by |
| A drive of no drive's form | `reads::an_unknown_name_with_a_space_is_refused_with_the_hosts_drives`, which asks `land` too |
| No account names the drive | `store::open::tests::a_drive_no_account_names_has_no_backend`, `a_drive_of_the_hosts_own_file_has_no_backend` |
| An account names the drive and the cloud does not answer | `status::tests::a_backend_that_does_not_answer_counts_its_events_waiting` |
| An account names the drive and lists no store of millpond's | `store::open::tests::a_drive_whose_stores_list_no_millpond_has_no_backend` |

### command-line

| scenario | shown by |
|---|---|
| The sync of a drive with no cloud | `status::tests::the_drive_local_has_no_backend`; `flow::a_landed_release_reads_back_in_items_and_status` |
| The sync of a drive with no store yet | `status::tests::a_drive_with_no_store_says_so`; `reads::a_listed_drive_with_no_store_reads_as_empty` |
| A capture passed over | `status::tests::a_capture_passed_over_is_listed` |
