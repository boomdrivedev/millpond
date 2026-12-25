# Verify

**Outcome: one fault, so the change is not archived.** The gate and OpenSpec's checks pass, and each requirement of the change's specs is met. The new weir's read of the host's key leaves its record in `children/` after most commands whose read hung.

## Checks

| Check | Head | Outcome |
|---|---|---|
| `sluice exec bolt/millponds-settings-have-their-lasting-form` | `7a3e8fc1` | passed, 10 tasks, replayed from an earlier run |
| the same, once more after the test added below | `fe5e5ef2` | passed, 10 tasks, 6 replayed; millpond's 117, 3 and 36 tests pass |
| `openspec instructions apply --json` | `fe5e5ef2` | `all_done`, 11 of 11 tasks |
| `openspec validate --strict` | `fe5e5ef2` | valid |

`site:archive` is left out on a host: it runs only in the forge.

## The specs

| Requirement | Held by |
|---|---|
| The settings and their defaults | `each_settings_answers_as_its_snapshot`, `a_locks_age_is_answered_in_seconds` |
| A lock's age is a length of time with its unit | the snapshots for `3600`, `"0s"` and `true`. No test holds the first scenario; run by hand with `"90m"`, a lock 80 minutes old refused the run and one 100 minutes old was broken |
| A rule's condition is under match | `a_release_lands_once_and_its_rule_gathers_it`, `a_refused_policy_is_recorded_and_says_why`, the snapshot of `a-rule-with-the-old-condition.toml` |
| Recorded settings in an old form stand refused | `an_old_form_recorded_stands_refused_until_saved_again`, through `Taker::settings`, which a tick reads first |
| The answer names the unit of the lock's age | `a_locks_age_is_answered_in_seconds` |
| A store speaks only the versions it lists | `each_spoken_version_is_one_the_schema_holds`, `a_commit_of_an_unspoken_version_commits_nothing` |
| A send waits while millpond does not speak version 2 | `a_send_while_version_2_is_unspoken_is_not_read`, `a_send_while_version_2_is_unspoken_commits_nothing` |
| The intake; every run leaves its status | `millpond_passes_every_host_case_of_the_pack`, `a_configured_adapter_runs_and_keeps_its_cursor` |

The site's example of the settings, given whole to `millpond settings --set`, is recorded with one rule and no refusal.

## The read of the host's key

Method: a copy of the binary built at `7a3e8fc1`, with weir's constant `/usr/bin/security` changed to a stand-in of the same length and nothing else changed. The stand-in hangs and starts a child of its own. State, configuration and home were scratch folders, the cloud's origin was a closed port of this host, and an event waited to be pushed, so the sync asked for a token. No real key and no computer's store was read.

| Asked | Found |
|---|---|
| A read that hangs ends at weir's limit | Yes. Each read was sent `SIGTERM` 10 seconds after its start (`KEY_READ_FOR`). One that ignores `SIGTERM` was replaced 12 seconds after its start |
| `millpond tick` leaves no process | Yes. Eight ticks started 56 processes, and none was left |
| `millpond tick` leaves no record in `children/` | **No.** Three of four ticks whose stand-in takes `SIGTERM` left one record. The four whose stand-in ignores it left none. `millpond settings --set` left one as well |
| Two processes on one state folder do not end each other's child | Yes. `tick --drive d1` and `settings --drive d2 --set` ran side by side, both records present. Each read ran its own 10 seconds, under its own parent. Each process left one record at its end |

An idle tick with nothing to push ended before any read began.

**Cause.** `HostCredentials::children` (`crates/millpond/src/store/open.rs`) owns its children under a `Tasks::new()` that nothing keeps, stops or waits for. When the store shuts, the read is dropped or halted, and weir's owner task is still to reap the child and remove its record. `main` returns first. The drop of the runtime kills the group but does not remove the record. A later read of a key by another process sweeps such a record, so it does not pile up while reads go on, but a command leaves it behind.

**The mend.** Keep the `Tasks` that the children are owned under where `main` can reach it, and before `main` returns, after a success and a failure alike, stop it and wait for its end (`Tasks::stop`, with a bound longer than a child's grace). Hold it with a test on a stand-in program: after a hung read and the command's end, `children/` is empty and no process is left.

## A fact named by a word of a condition

weir refuses a stated fact named `all`, `any`, `not`, `older`, `soak_time`, `contains`, `exists`, `fact`, `is` or `in`.

- **`millpond land`**: the line is refused and the others are taken. The report's `refused` gives the line, the key and `` `facts.any` is a word of a condition, which names no fact: give the fact another name ``. The command exits 0.
- **An adapter's capture**: the same, in the tick's `ran[].report` and in the adapter's status, which `millpond status` answers.
- **A signal**: a refused capture is not recorded, so it has no signal and no rule sees it. A line states facts on its capture alone.
- **An import**: it records no fact of any name, so weir takes the capture and leaves the fact out, saying nothing. That is weir's design of the import.
- **A capture recorded before**: weir reads such a fact back as written (`a_recorded_fact_under_a_word_of_a_condition`, weir's test).

No test of millpond held this. `flow::a_capture_with_a_fact_named_by_a_word_of_a_condition_is_refused_by_name` (`fe5e5ef2`) now does, for `land`, the tick and the status.

One limit, which holds for every refused line and is weir's rule: a run with a refused line still counts as complete, so its cursor moves on. An adapter that lists from its cursor does not offer that capture again, and the next run's status replaces the one that names it. The refusal is not in the tick's `errors`.
