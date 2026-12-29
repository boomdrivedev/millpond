# Verify

Read at `0d946ac5` against `bolt/news-starts-an-update-within-a-minute` at
`4ee73b80`.

**Outcome: the checks pass and the work holds, and the change is archived.**

## The checks

`sluice exec bolt/news-starts-an-update-within-a-minute`, run once on `0d946ac5`:
exit 0, "passed: 8 tasks (6 replayed)". The crate's format, lint and tests are
among the replayed: 147, 3 and 49 tests passed, none failed or ignored. It left
out `site:archive`, which "runs only in forge".

## OpenSpec

- `openspec instructions apply --json`: 19 of 19 tasks complete, none remaining.
- `openspec validate --strict`: "is valid".
- `check-openspec`, in the checks: "changes: 2 open, each valid under openspec
  validate --strict and archiving to specs that pass it".
- `openspec archive --yes`: archived, with 11 requirements added and 3 modified over
  six specs, `update-limit` new among them.
- The three modified requirements keep each scenario that stands today.

## The second reading

"Failed first" names a test that failed on the code of `ca374b07`. The others
hold what that code did already.

| Point | Found | Test |
|---|---|---|
| Many in one tick, and the day's turn by UTC | held | `one_tick_with_many_starts_only_up_to_the_number`, `the_days_turn_by_utc_counts_from_none` |
| A stop between the launch and its send | open: a later update with an earlier name took the turn | `a_launch_whose_send_was_not_recorded_goes_first`, failed first |
| A send that the store refuses | open: the place did not count in its tick | `a_launch_whose_send_is_refused_counts_in_its_tick`, failed first |
| The next update after a take | held | `a_second_line_opens_on_the_day_of_the_act` |
| Between the listing and the act, and a rule removed since | held: the update stays, and starts once the rule is back | `no_update_is_lost_around_an_act` |
| A rule whose repository changed since | open: an act of one repository freed an update of another | `a_taken_update_whose_rule_moved_is_judged_in_its_new_repository`, failed first |
| An advisory in one release of two, none stated, the four words | held; headwater's main at `bb8544dc` writes the same four | `one_release_of_two_that_names_an_advisory_is_enough`, `each_word_for_no_advisory_waits` |
| A key under `updates/` in another case | open: `Updates/` was taken | `a_key_under_updates_in_any_case_is_millponds_own`, failed first |
| A line or an act that another host pushed | open: read whatever its source | `a_line_and_an_act_of_another_source_are_not_read`, failed first |
| A repository's name in a command | open: a newline and other control characters stood raw, and a backslash broke the quotes in fish | `the_command_of_a_line_is_safe_to_paste`, `a_quoted_name_keeps_its_backslashes_out_of_the_quotes`, `a_repository_of_any_name_has_a_line_and_an_act`, failed first |
| The words a person reads | held | read by eye |
| `updates` among the reads in `drive-store` and `command-line` | open in the specs, held in the code | `reads.rs` |

What no reader can refuse is in design 6: a capture that says it is millpond's
own, written by hand into the store by someone who can write there.

## The change's requirements

Read in the code and matched to the tests that the checks above report as passed.
Two scenarios are tested in a part each: a restart by opening the store again on its
folder, and a second computer's judgement by a second host's copy of the events.

| Requirement | Met | By |
|---|---|---|
| update-limit: a set number of updates in a day | yes | `updates::judge`; `fifty_one_in_a_day_hold_the_last_after_a_restart`, `another_repository_is_not_held`, `a_members_words_are_no_update` |
| update-limit: the count is read from the store's events | yes | `Standing::read`; the same test for a restart and a second host, `a_refused_launch_counts_for_nothing` |
| update-limit: what waits is one line in the Inbox | yes | `open_line`; `the_third_update_of_a_day_waits_as_one_line`, `an_own_capture_is_read_by_no_rule` |
| update-limit: what the line says | yes | `the_words_of_a_line`, `the_words_of_a_line_at_0` |
| update-limit: what waits stays waiting at the day's turn | yes | `the_next_day_starts_nothing_that_waits`, `what_a_person_takes_counts_for_nothing`, `a_second_line_opens_on_the_day_of_the_act` |
| update-limit: one act takes all that waits | yes | `one_act_starts_all_that_waits`, `two_acts_of_one_line_are_one`, `a_take_of_nothing_exits_1`, `the_whole_path_takes_the_line` |
| update-limit: an advisory does not wait | yes | `an_advisory_does_not_wait_and_the_tick_says_so`, `each_word_for_no_advisory_waits` |
| update-limit: the updates of a drive are listed | yes | `the_list_gives_what_waits_and_what_is_taken`, `a_drive_with_no_store_lists_no_repository`; the refusal of an unkept drive by hand |
| update-limit: the tick's answer says what waits | yes | the end-to-end tests of `waiting`, each with `errors` empty |
| rule-sends: the send through flume launch | yes | `tick::send_closed`; the delta keeps the standing scenario |
| inbox-settings: the number of updates in a day | yes | `the_updates_of_a_day_are_answered` and the two snapshots of `wrong/` |
| intake: the keys under `updates` | yes | `a_line_under_updates_is_refused_and_banks_nothing`, `an_import_under_updates_is_refused` |
| drive-store: a command names its drive | yes | `a_drive_is_read_by_a_name_with_a_space`, `an_unknown_name_with_a_space_is_refused_with_the_hosts_drives`, which holds `--take` to an id's form |
| command-line: every command takes its drive | yes | `reads.rs`, and the act's answer in `the_act_names_each_update_that_waits_and_answers_both_signals` |
