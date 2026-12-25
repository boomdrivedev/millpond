# Verify

**Outcome: the work holds, and the change is archived.** The gate and OpenSpec's checks pass, and each requirement and scenario of the change's specs is met.

## Checks

| Check | Head | Outcome |
|---|---|---|
| `sluice exec bolt/millponds-settings-have-their-lasting-form` | `2190a3ca` | passed, 10 tasks, all replayed from an earlier run of the same inputs; that run's log shows millpond's 120, 3 and 36 tests passing |
| `openspec instructions apply --json` | `2190a3ca` | `all_done`, 12 of 12 tasks |
| `openspec validate --strict` | `2190a3ca` | valid |

## The specs

| Requirement | Held by |
|---|---|
| The settings and their defaults | `each_settings_answers_as_its_snapshot`, `a_locks_age_is_answered_in_seconds` |
| A lock's age is a length of time with its unit | the snapshots for `3600`, `"0s"` and `true`; the first scenario by hand, below |
| A rule's condition is under match | `a_release_lands_once_and_its_rule_gathers_it`, `a_refused_policy_is_recorded_and_says_why`, the snapshot of `a-rule-with-the-old-condition.toml` |
| Recorded settings in an old form stand refused | `an_old_form_recorded_stands_refused_until_saved_again`, through `Taker::settings`, which a tick reads first |
| The answer names the unit of the lock's age | `a_locks_age_is_answered_in_seconds` |
| A store speaks only the versions it lists | `each_spoken_version_is_one_the_schema_holds`, `a_commit_of_an_unspoken_version_commits_nothing` |
| A send waits while millpond does not speak version 2 | `a_send_while_version_2_is_unspoken_is_not_read`, `a_send_while_version_2_is_unspoken_commits_nothing` |
| The intake; every run leaves its status | `millpond_passes_every_host_case_of_the_pack`, `a_configured_adapter_runs_and_keeps_its_cursor` |

No test of the crate holds the scenario "A length of time". The binary built at `2190a3ca`, on scratch folders with `lock_stale = "90m"` recorded, refused `millpond run` beside a lock 80 minutes old, and broke a lock 100 minutes old and ran.

## The read of the host's key

`main` calls `Stores::end` after every command, whatever it answered, and before it prints the answer and returns. That stops the tasks that own the reads and waits at most 10 seconds for their end.

- `a_hung_read_that_takes_sigterm_is_gone_at_the_commands_end` and `a_hung_read_that_ignores_sigterm_is_gone_at_the_commands_end`: after a hung read, `children/` is empty and no process is left.
- `a_command_that_read_no_key_ends_with_nothing_to_wait_for`: such a command waits for nothing and makes no `children/`.

These tests call `Stores::end` themselves. That `main` calls it was read in the code, and not run with a hung read through the whole binary.

## A fact named by a word of a condition

`a_capture_with_a_fact_named_by_a_word_of_a_condition_is_refused_by_name` holds that such a capture is refused by its key and its fact, in the report of `land`, in the tick's and in the adapter's status. As with every refused line, the run still counts as complete, so its cursor moves on.
