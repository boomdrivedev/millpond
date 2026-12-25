# Verify

The verify stage of
`millpond-starts-a-rules-work-in-each-repository-that-uses-the-version`, on
`change/millpond-starts-a-rules-work-in-each-repository-that-uses-the-version`
at `0afd7e3`, against `bolt/millpond-acts-as-soon-as-news-comes` at `4ee73b8`.

## Outcome

The work falls short of one requirement of `rule-sends`, "A place is known by its
item and its repository", as "Open" says. The checks pass, each task is done, the
change is valid, and each scenario is met. The change is not archived.

## Open

**A place with no send is not recorded while the item's only work is in a
repository with no clone here.** The requirement says that where a stopped tick
left a place with no send, "the next tick that still has work of that item to start
SHALL record its send". Probed over the real tick, with the fake flume, by a
temporary test that was then removed:

1. The rule names `acme/web`. flume makes the place `--1` there, and millpond is
   ended before its send is recorded.
2. The settings then name `acme/api` in that rule, and this host has no clone of it.
3. The next two ticks each give the one error, `acme-patches-20261224T101000Z in
   acme/api: this host has no clone of acme/api, read as <owner>/<name>; write a
   folder as ~/Code/web or /srv/web`. They record nothing and do not name the place.
   `millpond items` gives `owed` as `acme/api`, so the item still has work to start.

The place in `acme/web` stands with no send, and its landing is not read, until a
clone of `acme/api` stands or the rule changes. No second place was made in the
probe. `tick::send_closed` asks flume for its places only where a start that is owed
has a folder (`folders.of(..).is_ok()`), and design 4 says the same: "for each item
that owes a start whose folder is known". The site's page gives as the one case of
such a place that "nothing of the item is left to start".

So either the tick asks flume for the places of each item that owes a start, with a
folder or not, or the requirement, the page and the comments of `starts::ToCome` and
`send_closed` say that a start with no folder here does not count. A test holds
whichever it is.

**Design 7 says "its repository is in neither" of a place whose rule changed before
its record.** `offered_to` is read from the versions' facts whatever the rule says,
so in the probe above it does hold `acme/web`; `owed` alone does not. The page says
this rightly. Only the design's words are wrong.

## Checks

`sluice exec bolt/millpond-acts-as-soon-as-news-comes`, run once, exited 0:
`passed: 8 tasks (8 replayed)`, `recorded already under their keys for 0afd7e3`.
Every result is a replay of a pass that was recorded for the same inputs, so no
check ran anew here.

| task | outcome |
|---|---|
| `root:format`, `millpond:format` | passed, replayed |
| `root:prose`, `site:prose` | passed, replayed |
| `root:openspec` | passed, replayed |
| `millpond:lint` | passed, replayed |
| `millpond:test` | passed, replayed: 141, 3 and 56 tests, none failed or ignored |
| `site:build` | passed, replayed |

sluice left out `site:archive`, which runs only in its pool, `forge`.

## OpenSpec

- `openspec instructions apply --change <the change> --json` reads the change,
  and gives `all_done`, 19 of 19 tasks.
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
| A rule that leaves nothing to start | `repositories::a_place_is_not_known_once_its_rule_leaves_nothing_to_start` |
| flume does not answer | `repositories::flume_that_lists_nothing_starts_nothing` |
| A place whose mark flume does not give | `repositories::a_place_of_an_unknown_mark_holds_its_item` |
| No clone on this host | `repositories::one_with_no_clone_is_named_in_the_errors`; `send::tests::folder_of_an_address_is_flumes_clone`, `folder_under_the_home`, `folder_of_a_path_is_the_path` |
| The third place lands first | `repositories::the_third_place_lands_first` |
| Two sends of one number that both landed | `repositories::two_sends_of_one_number_each_land_once`, over five ticks |
| A landing that the read passed over | `repositories::a_landing_that_the_read_passed_over_is_written_once_more`, over five ticks |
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
| Two sends of one number, each landed | `store::read::tests::a_landing_is_laid_on_the_send_of_its_target` |
| A landing of a send that was passed over | `store::read::tests::a_landing_of_a_send_not_held_is_passed_over` |

`store::write::tests::a_landing_that_the_read_would_pass_over_is_not_written` holds
that a landing which the read would pass over is refused.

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

## The findings of the read before this one

- **A second landing of one number was written at each tick.** Settled: the read
  finds a landing's send by its target and time, and the write refuses a landing
  that the read would pass over.
- **A place that stands with no send was said nowhere.** Settled where the rule
  leaves nothing to start: the requirement, the page and a test say so. Not settled
  where the rule names a repository with no clone here ("Open").
- **Each tick went over every send for every item.** Settled by reading the code:
  `send_closed` passes an item that owes nothing by before `unrecorded` and
  `Held::of`, and `Read::numbers` is kept by item. No time was measured here.

## The mend since `90b47032`, read again

Temporary tests ran through sluice and were then removed. "main" is the read at
`4ee73b8`: its path, which lays one landing for each item and number as it stands,
was made again in the test over weir's own read.

**1. What the read does with each shape of a landing.** weir compares a target and a
time as text, and its read refuses the whole inbox for a landing that names no send.

| the landing | main | now |
|---|---|---|
| as millpond writes it, its target a folder `~/Code/web` | laid on its send | the same |
| written twice | the first laid | the same |
| its target the same folder in other words | the whole inbox refused | passed over, the send open |
| its time of another precision, or another offset | the whole inbox refused | passed over, the send open |
| before its send in the store's order | the whole inbox refused | passed over, the send open |
| records that are not recutils, or of a later format | the whole inbox refused | passed over, the send open |
| of another item, or two landings of one send | the whole inbox refused | the same |
| the send beside it, and an `ItemSent` of that send | the whole inbox refused | the same |
| the send beside it, and no `ItemSent` of it | both laid | passed over, so the item holds no send |

The last row is the one landing that main lays and this read does not. No millpond
writes it: `store::write::records` has left out what the head holds since the
first commit that writes a landing (`47b5c33c`), so a landing's event holds the
landing alone, and its send has an event of its own. The stores on this host hold no
event, so no real landing was read.

**2. Another host's landing between the read and the write.** `is_laid` reads the
store's events again and not those that the write was formed over. So a landing that a
sync brought before it is seen, and the write is refused: `the send holds a landing`.
One that comes between `is_laid` and the commit leaves two events, and the read passes
over the later. In both the send is settled, so no later tick writes again.

**3. The error of a landing that was not written.** Both cases over five ticks write
what they say, with no error. The refusal needs the store to change under the write.
The next tick reads the changed store, where the send is settled or is another host's,
so it does not give that error again. By reading: `lands` and `settle_send` find a send
by the same text, so no landing is formed for ever that the read then passes over.

**4. An item that owes nothing.** Passed by with nothing lost. `starts::owed` gives a
start for each item that main's tick launched, and main's tick recorded no found place.
At `90b47032` flume was asked only where a start was owed, so nothing was recorded for
such an item there either.

**5. The words.** They say what the code does, but for the two under "Open".
