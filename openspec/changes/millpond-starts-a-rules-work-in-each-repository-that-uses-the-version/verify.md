# Verify

The verify stage of
`millpond-starts-a-rules-work-in-each-repository-that-uses-the-version`, on
`change/millpond-starts-a-rules-work-in-each-repository-that-uses-the-version`
at `10bc619`, against `bolt/millpond-acts-as-soon-as-news-comes` at `4ee73b8`.

## Outcome

The work falls short. The checks pass, each task is done and the change is
valid, but a second read of what changed since `ea83c99` found three things
open, under "Second read". The change is not archived.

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

## Second read

It covers `ea83c99` to `10bc619`. Temporary probes ran through sluice, over the
real tick with the fake flume and sluice, and were then removed; the tree holds
none of them. What they showed is marked "probed". The gate, run again at
`9c308f7`, whose code is that of `10bc619`, exited 0: `passed: 8 tasks (6
replayed)`, with `root:openspec` and `root:format` run anew.

### Open

**1. A second landing of one number is written again at every tick.** Probed: an
item holds two sends of the number 1, to `acme/api` and to `acme/web`, and both
places landed. The first tick writes both landings. The read keeps the first in
the store's order and passes over the other, since it keys a landing by item and
number. So the send to `acme/web` stays `open`, and each tick after finds its
landing again, says it under `landed` with no error, and writes one more
`v1.SendLanded`: five ticks made five events that are passed over. It ends only
when sluice no longer shows the landing. A tick of any host reads landings, so
each host adds its own. The person sees a landed place as open for good, and
`passed_over` in status grows by one a tick.

A drive comes to it with one host sending at a time. The first host closes the
item and sends to `acme/web` as 1 while the cloud is out of reach, and stops with
those events unsent. A person names another host in `[policy]`. That host sees no
send, has a clone of `acme/api` alone, and sends there as 1. The first host's
events then reach the cloud. The two hosts never act for the policy at once.
Where both have the same clones, each sends to `acme/web` as 1, the read keeps
one of the two, and this does not arise.

design.md's risk of two sends of the number 1 says that the second landing is
passed over. It does not say that it is written at each tick.

**2. A place that stands with no send is said nowhere, and the spec and the page
say otherwise.** Probed, with a stop between the launch and its record and the
rule changed before the next tick:

| the rule then | the next tick | `millpond items` |
|---|---|---|
| named none, web sent, api's place cut off; now names `acme/web` | no error, nothing recorded | `sent`, `offered_to` both, `owed` empty, no send to api |
| is a person's turn, or is gone | no error, nothing recorded | `proposed`, no send, neither `offered_to` nor `owed` |
| names a repository with no clone here | the error of the missing clone alone | `proposed`, no send, `owed` that repository |

The place runs in flume, its landing is never read, and neither the tick,
`items` nor `status` names it. `send_closed` asks flume only for an item that
owes a start whose folder is known.

- rule-sends, "A place is known by its item and its repository", says that its
  send SHALL be recorded for its repository "whatever the rule names by then".
  The code does not do that here.
- The site's page says that a repository in `offered_to` with no send and not in
  `owed` "was left out by the rule". In the first row, work runs there.
- design.md gives this as a risk that it accepts. So either the code records such
  a place, or the requirement and the page say when it is not recorded and that
  `flume list` shows it.

**3. Each tick goes over every send for every item.** `send_closed` calls
`starts::unrecorded` and `Held::of` for each item, those that owe nothing and have
no found place among them, and `Held::of` goes over the numbers of the whole
store. Probed in memory, a release build on a busy host, each capture in a
closed item of its own with two sends, and nothing to start:

| captures | the read | `items` without `offered_to` and `owed` | `items` with them | the tick: `owed` | the tick: `unrecorded` and `Held::of` |
|---|---|---|---|---|---|
| 2,500 | 0.04 s | 0.08 s | 0.12 s | 0.03 s | 0.06 s |
| 5,000 | 0.08 s | 0.34 s | 0.49 s | 0.11 s | 0.30 s |
| 10,000 | 0.15 s | 1.49 s | 2.26 s | 0.49 s | 1.60 s |

So a tick with nothing to do spends 2.1 s on this at ten thousand, and four times
that at twice as many. An item that owes nothing and has no found place needs
neither call. `items` was of this order before, since weir's `item_signals` goes
over every signal; the two new fields add half again. No spec gives a limit of
time, so this is the smallest of the three.

### Holds

- **The first report's probes, over the real tick.** docs gets its own place as 3
  and api no second one, whether another version comes to stand before the close
  or the same version's facts change:
  `repositories::a_number_stands_when_a_version_comes_before_the_close` and
  `a_number_stands_when_the_versions_facts_change`.
- **A rule whose repository changed before the record.** The place is recorded for
  the repository that it runs in, and nothing starts in the new one, where that
  one has a folder here:
  `repositories::a_place_is_recorded_for_the_repository_that_it_runs_in`.
- **A place recorded under another number than its name ends with.** Its landing is
  read by the place's name in its own repository's record and laid on its own
  send: `repositories::a_place_whose_number_is_held_is_recorded_under_another`.
- **`named_for` and `marked`.** Probed: an item whose name ends another's is told
  apart by the mark, as is a kind with `--` in it, since the kind is all that
  stands before the item. A repository that holds ` in ` or ` asked by rule:`
  reads back whole: a rule's name holds lowercase letters, digits and `-` alone,
  so the first of each is the mark's own. flume keeps the mark as given.
- **`millpond items`.** Probed: `owed` is the same on a host that is not the
  policy's, whose tick starts nothing. A repository with no clone here stays in
  `owed`, since a read asks flume nothing; the tick tries it, names the error and
  starts the others. Where the items go to a planner, `owed` is empty.
- **The specs, the design and the page** say what the code does, but for 1 and 2.
