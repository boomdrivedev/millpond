# Verify

The verify stage of
`millpond-starts-a-rules-work-in-each-repository-that-uses-the-version`, on
`change/millpond-starts-a-rules-work-in-each-repository-that-uses-the-version`
at `fe04a2f`, against `bolt/millpond-acts-as-soon-as-news-comes` at `4ee73b8`.

## Outcome

The work holds. The checks pass, the tasks are done, the change is valid,
and every requirement and scenario of its specs is met.

## Checks

`sluice exec bolt/millpond-acts-as-soon-as-news-comes` exited 0:
`passed: 8 tasks (8 replayed)`, `recorded already under their keys for
fe04a2f`. Every result is a replay of a pass that was recorded for the same
inputs, so no task ran anew here. A first call, from the change's own folder,
was refused before any check, since sluice opens a repository at its root.

| task | outcome |
|---|---|
| `root:format`, `millpond:format` | passed, replayed |
| `root:prose`, `site:prose` | passed, replayed |
| `root:openspec` | passed, replayed |
| `millpond:lint` | passed, replayed |
| `millpond:test` | passed, replayed: 134, 3 and 45 tests, none failed or ignored |
| `site:build` | passed, replayed |

sluice left out `site:archive`, which runs only in its pool, `forge`.

## OpenSpec

- `openspec instructions apply --change <the change> --json`: 12 of 12 tasks
  complete, none remaining.
- `openspec validate <the change> --strict`: `Change
  'millpond-starts-a-rules-work-in-each-repository-that-uses-the-version' is
  valid`.

## Scenarios

Each test named here is among those that passed in `millpond:test`. The code
that each requirement names was read beside its tests.

### rule-sends

| scenario | shown by |
|---|---|
| The family's item launched | `flow::the_first_tick_after_the_window_launches_the_rules_kind` |
| The parameters and the mark | the same test |
| A second tick | the same test; `repositories::each_one_that_uses_the_version_gets_one_place` |
| A version that three repositories use | `repositories::each_one_that_uses_the_version_gets_one_place`; the order in `starts::tests::one_start_for_each_repository_in_order` |
| The same version read again | `repositories::the_same_version_read_again_starts_nothing` |
| Two versions of one window | `repositories::two_versions_go_each_to_its_own`; `starts::tests::words_and_facts_of_the_repositorys_versions_alone` |
| One launch refused | `repositories::a_refused_launch_holds_up_no_other` |
| A restart in the middle | `repositories::a_restart_at_any_point_starts_each_once`, at seven points; `repositories::a_restart_finds_a_tidied_place`; `repositories::a_restart_leaves_another_drives_place_alone` |
| flume does not answer | `repositories::flume_that_lists_nothing_starts_nothing` |
| No clone on this host | `repositories::one_with_no_clone_is_named_in_the_errors`; `send::tests::folder_of_an_address_is_flumes_clone`, `folder_under_the_home`, `folder_of_a_path_is_the_path` |
| The third place lands first | `repositories::the_third_place_lands_first`, which reads the landing in the clone of `acme/docs` |
| A rule that drops its repository | `starts::tests::a_rule_that_dropped_its_repository_owes_nothing`; the other way in `a_rule_that_gained_a_repository_owes_nothing_more` |

The requirement that the change removes has no code or test left:
`flow::an_item_of_a_rule_naming_no_repository_is_not_sent` is gone.

### drive-store

| scenario | shown by |
|---|---|
| One key taken on two hosts | `store::read::tests::a_capture_of_a_held_key_is_passed_over` |
| One send read on two hosts | `store::read::tests::send_read_on_two_hosts_passes_over_the_second` |
| One item sent to two repositories, and to one of them again | `store::read::tests::a_second_send_of_an_item_to_another_repository_is_kept`; status lists what the read passes over, as `status::tests::a_capture_passed_over_is_listed` shows |

### keeper-policy

| scenario | shown by |
|---|---|
| Two versions in one run | `take::tests::own_items_for_two_captures_of_one_run`; a third in `own_items_take_the_first_free_name`; notes in `notes::tests::own_items_for_two_notes_of_one_send` |
| A version that no repository uses | `repositories::a_version_that_none_uses_stays_with_no_work` |

## Limits

- flume is a fake in every test. Its answers have the forms that the design
  read in flume's code; this stage ran no launch by the real one.
- The Purpose of `rule-sends` says that an item is sent "to a place", "once".
  A delta changes no Purpose, so the archive leaves those words. The
  requirements say one place for each repository.
