# Verify

Read at `ca374b07`, against `bolt/news-starts-an-update-within-a-minute`.

**Outcome: falls short on one point, in the specs. Not archived.** The code meets
each requirement of the change. The change leaves a standing requirement of
`drive-store` that the built command breaks.

## To do again

**`drive-store`, "A command names its drive", is no longer true, and the change
holds no delta for it.** The standing text:

> Each command but `status`, `items` and `settings` without `--set` SHALL
> refuse, naming it, a drive that is not letters, digits, `-` and `_`, before it
> reads or writes anything.

`millpond updates` without `--take` is a fourth read, as `update-limit`, "The
updates of a drive are listed", asks ("a read as `items` is"). It takes a drive
by its name, so it does not refuse such a text. Run with the built binary, on a
host whose own `host.toml` lists `d1` named `Boomdrive Ops`:

| Command | Answer |
|---|---|
| `millpond updates --drive 'Boomdrive Ops' --json` | exit 0, `{"drive":"d1","updates_a_day":50,"repositories":[]}` |
| `millpond updates --drive 'Boomdrive Ops' --take '~/Code/web'` | exit 1, "is not a drive's id" |

The code is right and the spec is what must change. An archive now would leave
`drive-store` and `update-limit` in contradiction. What closes it:

1. A delta `specs/drive-store/spec.md` that modifies "A command names its drive",
   so that `updates` without `--take` is among the commands excepted. It keeps
   the requirement's two scenarios.

In the same pass, since they have the same cause (the new read is missing from
the lists of commands), though neither is a contradiction:

2. `command-line`, "Every command takes its drive", lists the commands that take
   `--drive` and those that name the drive in their answer. `updates` does both
   and is in neither list.
3. `tests/end_to_end/reads.rs` holds each read to the refusal of an unknown
   drive, to making no folder, and to a drive's name, by its list `READS`.
   `updates` is not in it. By hand it does all three; no test through the binary
   holds it to them.

## The checks

`sluice exec bolt/news-starts-an-update-within-a-minute`, run once on `ca374b07`:
exit 0, "passed: 8 tasks (8 replayed)", "recorded already under their keys for
ca374b0". The results are replays of an earlier run on the same inputs.

## OpenSpec

- `openspec instructions apply --json`: 13 of 13 tasks done.
- `openspec validate --strict`: "is valid".
- `openspec archive`: not run.

## The change's requirements

Read in the code and matched to the tests, which the checks above ran.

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
