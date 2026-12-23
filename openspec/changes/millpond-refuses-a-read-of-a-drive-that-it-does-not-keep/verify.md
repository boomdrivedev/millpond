# Verify

The verify stage of
`millpond-refuses-a-read-of-a-drive-that-it-does-not-keep`, on
`change/millpond-refuses-a-read-of-a-drive-that-it-does-not-keep` at
`b4fa819`, against `bolt/millpond-keeps-stores-for-known-drives-alone` at
`aa6e0b8`.

## Outcome

The work falls short of one requirement, so the change is not archived. A
read refuses a listed drive's name that is not of an id's form. The checks
pass, the tasks are done, the change is valid, and every scenario is met.

## What falls short

Spec drive-store, "A read takes a listed drive by its id or its name": a
read SHALL take "the drive that a `host.toml` of the host lists by that
id; else the one that it lists by that name". The proposal says "so each
name that the refusal lists can be asked".

weir takes any text as a drive's name. `reach_read` in
`crates/millpond/src/main.rs` calls `command_drive` first, which makes a
`DriveId` of the text, so a name with a space, a dot or a letter outside
ASCII is refused before `Stores::kept` looks for it. Asked of the built
binary, on a host with no store whose own `host.toml` lists `d1` named
`Boomdrive Ops` and `d2` named `work`:

```console
$ millpond status --drive wrok
millpond: this host keeps no drive `wrok`: it has no store here, and no host.toml of the host lists it. The host's drives: Boomdrive Ops (d1), work (d2)
$ millpond status --drive "Boomdrive Ops"
millpond: the drive `Boomdrive Ops` is not a drive's id: letters, digits, `-` and `_`, and not empty
```

`--drive work` answers for `d2`. The tests ask by the name `work` alone.

The standing requirement "A command names its drive", which the delta does
not modify, refuses such a text before anything is read, and design.md
makes a change of `command_drive` a non-goal.

## The ruling, for the apply stage

boomdrive-design, 2026-12-22, by
`every-tool-takes-its-drive-through-weirs-one-reading-of-host-toml@8cda179f9303`:
weir's `take_drive` takes any text as an id, else as a name, so millpond
may not refuse a listed name for its form first. For the three reads:

1. A text that has the form of an id goes as now: the store's folder
   first, then `take_drive`.
2. Any other text goes straight to `take_drive`, as a name. No path is
   ever made from it, so it never reaches the state folder.
3. Where no `host.toml` lists it, the refusal is the new one, with the
   list of the host's drives. A read has no second refusal for the form.
4. The same holds for a text from `MILLPOND_DRIVE`.

What the ruling asks of the change:

- The delta modifies "A command names its drive": the form is refused for
  each command but these three reads, and its scenario with `my drive`
  names a write, such as `land`.
- A new scenario: `status --drive "Boomdrive Ops"`, with `d1` listed under
  that name, answers for `d1` and its store.
- A new scenario: `status --drive "my drive"`, which no file lists, is
  refused with the list, and makes no folder.
- The refusal's test takes a drive name with a space, so that each name
  the refusal lists is one that a read takes.
- design.md's non-goal on `command_drive` says writes alone. Writes stay
  as they are: the change that writes wait on ends that difference.

In the pinned weir, `take_drive` answers an unlisted text of no id's form
with `DriveError::NotADrive`, not with `kept: None`, so `Stores::kept`
has to turn that error into the refusal with the list.

## Checks

`sluice exec bolt/millpond-keeps-stores-for-known-drives-alone`, run once,
exited 0: `passed: 8 tasks`, recorded for `b4fa819`.

| task | outcome |
|---|---|
| `root:format`, `millpond:format` | passed |
| `root:prose`, `site:prose` | passed |
| `millpond:lint`, `millpond:typecheck` | passed |
| `millpond:test` | passed: 114, 3 and 33 tests, none failed or ignored |
| `site:build` | passed |

sluice left out `site:archive`, which runs only in its pool, `forge`.

## OpenSpec

- `openspec instructions apply --change millpond-refuses-a-read-of-a-drive-that-it-does-not-keep --json`:
  11 of 11 tasks complete.
- `openspec validate millpond-refuses-a-read-of-a-drive-that-it-does-not-keep --strict`:
  `Change 'millpond-refuses-a-read-of-a-drive-that-it-does-not-keep' is valid`.

## Scenarios

Each test named here passed in `millpond:test`.

| scenario | shown by |
|---|---|
| A status of an unknown name | `store::kept::tests::an_unlisted_drive_is_refused_with_the_hosts_drives`; exit 1 in `reads::a_read_of_an_unknown_name_leaves_the_state_folder_as_it_was` |
| Each read is refused | the same `reads` test, over the three reads |
| A host that lists no drive | `store::kept::tests::a_host_that_lists_no_drive_says_so`; `flow::an_inbox_named_on_the_command_line_is_refused` |
| A drive with a store that no host.toml lists | `reads::a_write_makes_the_store_of_an_unlisted_drive`, with the drive `d3` |
| An unknown name leaves the state folder as it was | `reads::a_read_of_an_unknown_name_leaves_the_state_folder_as_it_was` |
| A host with no state folder | the same test's first half |
| A listed drive with no store yet | `reads::a_listed_drive_with_no_store_reads_as_empty` |
| A write makes the store | `reads::a_write_makes_the_store_of_an_unlisted_drive` |
| A drive asked by its name | `reads::a_drive_is_read_by_its_name` |
| A name of two drives | `store::kept::tests::a_name_of_two_drives_is_refused` |
| An unknown name beside a broken file | `store::kept::tests::an_unlisted_drive_beside_a_broken_file_is_refused_naming_it` |
| A drive with a store beside a broken file | `store::kept::tests::a_drive_with_a_store_reads_beside_a_broken_file` |
| No account names the drive | `store::open::tests::a_drive_no_account_names_has_no_backend`, `a_drive_of_the_hosts_own_file_has_no_backend` |
| An account names the drive and the cloud does not answer | `status::tests::a_backend_that_does_not_answer_counts_its_events_waiting` |
| An account names the drive and lists no store of millpond's | `store::open::tests::a_drive_whose_stores_list_no_millpond_has_no_backend` |
| The sync of a drive with no store yet | `status::tests::a_drive_with_no_store_says_so`; `reads::a_listed_drive_with_no_store_reads_as_empty` |
| A capture passed over | `status::tests::a_capture_passed_over_is_listed` |

"The sync of a drive with no cloud" is met by `status::status`, which the
change leaves as it was for a drive with a store.
