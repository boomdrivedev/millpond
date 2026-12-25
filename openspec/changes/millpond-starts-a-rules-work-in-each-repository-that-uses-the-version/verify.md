# Verify

The verify stage of
`millpond-starts-a-rules-work-in-each-repository-that-uses-the-version`, on
`change/millpond-starts-a-rules-work-in-each-repository-that-uses-the-version`
at `10bc619`, against `bolt/millpond-acts-as-soon-as-news-comes` at `4ee73b8`.

## Outcome

The work holds. The checks pass, each task is done, the change is valid, and
each requirement and scenario is met. The change is ready to archive.

## Checks

`sluice exec bolt/millpond-acts-as-soon-as-news-comes`, run once, exited 0:
`passed: 8 tasks (8 replayed)`, `recorded already under their keys for
10bc619`. Every result is a replay of a pass that was recorded for the same
inputs, so no check ran anew here.

| task | outcome |
|---|---|
| `root:format`, `millpond:format` | passed, replayed |
| `root:prose`, `site:prose` | passed, replayed |
| `root:openspec` | passed, replayed |
| `millpond:lint` | passed, replayed |
| `millpond:test` | passed, replayed: 138, 3 and 53 tests, none failed or ignored |
| `site:build` | passed, replayed |

sluice left out `site:archive`, which runs only in its pool, `forge`.

## OpenSpec

- `openspec instructions apply --change <the change> --json` reads the change,
  and each of the 16 tasks of `tasks.md` is ticked.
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
| The parameters and the mark | the same test, for the facts, the priority, the item and the rule; `repositories::a_place_is_recorded_for_the_repository_that_it_runs_in`, which reads the rule's repository back from the mark |
| A second tick | the first test; `repositories::each_one_that_uses_the_version_gets_one_place` |
| A version that three repositories use | `repositories::each_one_that_uses_the_version_gets_one_place`; the order in `starts::tests::one_start_for_each_repository_in_order` |
| The same version read again | `repositories::the_same_version_read_again_starts_nothing` |
| Two versions of one window | `repositories::two_versions_go_each_to_its_own`; `starts::tests::words_and_facts_of_the_repositorys_versions_alone` |
| One launch refused | `repositories::a_refused_launch_holds_up_no_other` |
| A version that comes to stand before the close | `repositories::a_number_stands_when_a_version_comes_before_the_close`; the same key with other facts in `a_number_stands_when_the_versions_facts_change` |
| Two places of one number | `repositories::a_place_whose_number_is_held_is_recorded_under_another`; the refusal of the write in `starts::tests::a_held_number_or_repository_is_refused` |
| A restart in the middle | `repositories::a_restart_at_any_point_starts_each_once`, at seven points; `a_restart_finds_a_tidied_place`; `a_restart_leaves_another_drives_place_alone` |
| flume makes the place and answers with an error | `repositories::a_place_made_under_an_error_is_found` |
| A rule whose repository changed before the record | `repositories::a_place_is_recorded_for_the_repository_that_it_runs_in` |
| flume does not answer | `repositories::flume_that_lists_nothing_starts_nothing` |
| A place whose mark flume does not give | `repositories::a_place_of_an_unknown_mark_holds_its_item` |
| No clone on this host | `repositories::one_with_no_clone_is_named_in_the_errors`; `send::tests::folder_of_an_address_is_flumes_clone`, `folder_under_the_home`, `folder_of_a_path_is_the_path` |
| The third place lands first | `repositories::the_third_place_lands_first` |
| A rule that drops its repository | `starts::tests::a_rule_that_dropped_its_repository_owes_nothing`; the other way in `a_rule_that_gained_a_repository_owes_nothing_more` |

`starts::tests::each_repository_gets_one_place_while_the_list_grows_and_moves`
holds one place, one send and one number for each repository over random orders
of takes, refusals and stops. It repeats the tick's loop in the test, over the
real `owed`, `unrecorded` and `Held`; the tick's own loop is held by the tests of
`repositories`.

The requirement that the change removes has no code or test left.

### drive-store

| scenario | shown by |
|---|---|
| One key taken on two hosts | `store::read::tests::a_capture_of_a_held_key_is_passed_over` |
| One send read on two hosts | `store::read::tests::send_read_on_two_hosts_passes_over_the_second` |
| One item sent to two repositories, and to one of them again | `store::read::tests::a_second_send_of_an_item_to_another_repository_is_kept` |

### keeper-policy

| scenario | shown by |
|---|---|
| Two versions in one run | `take::tests::own_items_for_two_captures_of_one_run`; a third in `own_items_take_the_first_free_name`; notes in `notes::tests::own_items_for_two_notes_of_one_send` |
| A version that no repository uses | `repositories::a_version_that_none_uses_stays_with_no_work` |

### command-line

| scenario | shown by |
|---|---|
| What a closed item still starts | `repositories::items_say_where_the_next_tick_starts_work` |
| A repository that the rule leaves out | the same test |
| A closed item that was never sent | the same test |

`repositories::items_that_go_to_a_planner_are_owed_no_start` holds the
requirement's last sentence.

## Limits

- flume is a fake in every test. Its answers have the forms that the design
  read in flume's code; this stage ran no launch by the real one.
- A mark that millpond at `4ee73b8` wrote names no repository. So a place that it
  launched and whose send it did not record is not found: flume refuses the
  launch of its name while the place stands, each tick says so, as that build
  does, and a second place is made once flume tidied the first. It needs a stop
  between a launch and its record under that build, before the new one's first
  tick.
- The Purpose of `rule-sends` says that an item is sent "to a place", "once".
  A delta changes no Purpose, so the archive leaves those words. The
  requirements say one place for each repository.
- A run whose store refuses a capture partway still counts as complete, since
  `Report::finish` does not look at `refused`, and `run.rs` then keeps the new
  cursor. That is so at `4ee73b8` too, and no requirement here speaks of it.
