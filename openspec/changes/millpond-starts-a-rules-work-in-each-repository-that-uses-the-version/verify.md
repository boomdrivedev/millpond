# Verify

The verify stage of
`millpond-starts-a-rules-work-in-each-repository-that-uses-the-version`, on
`change/millpond-starts-a-rules-work-in-each-repository-that-uses-the-version`
at `fe04a2f`, against `bolt/millpond-acts-as-soon-as-news-comes` at `4ee73b8`.

## Outcome

The work falls short. The checks pass, the tasks are done, the change is valid
and each scenario has its test, but a second read of the code found four things
open, under "Second read". The change is not archived.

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

## Second read

Three probe tests were run through sluice and then removed; the tree holds none
of them. What they showed is marked "probed". The rest was read in the code of
millpond, of weir at `d9d6029e`, of flume at `14d68be9` and of headwater at
`09d07ba3`.

### Open

**1. A start's number can change after its item's first send.** `starts`
numbers the repositories afresh from the item's signals at each read, and design
1 rests on "a closed item takes no more signals and a capture's facts never
change". Neither holds over a sync. A host that closes and sends while the cloud
is out of reach (`store::write::settle` stops waiting after `PUSH_WAIT`) has its
events laid after those that another host pushed meanwhile.

- Probed, another version: an item holds a version offered to `acme/web` and
  `acme/api`, and web was sent as 1. A take of a version with an earlier event
  time, offered to `acme/docs`, then comes to stand before the close. The item
  owed api as 2; it now owes docs as 1 and api as 3.
- Probed, the same key: another host's take of the same version, offered to docs,
  web and api, comes to stand first, so its facts are the ones held. The result
  is the same.
- docs as 1 has the name and the mark of web's place (probed), so `Places::find`
  gives web's place, and the tick records docs as sent with nothing started
  there. No error says so.
- Where api's place was made as 2 and its send not recorded, the next tick looks
  for 3, finds none and makes a second place in api.
- Two sends of one item then have the number 1. The read keys a landing by item
  and number, so it passes over the second one's.

The mark names no repository. So a rule whose repository is changed between a
launch and its record also has the place of the old repository recorded as the
new one's. `flume list` gives each place's `repository`, which nothing compares.

A take that stands after the close is no such case: the read leaves its signal
unmoved and lists the join as passed over. A person's move is none today either:
no command makes one, no event but an import holds one, and an imported capture
has no facts, so it names no repository.

**2. Starts that a changed rule ends are said nowhere.** Probed: `acme/api`
refused at the first tick, then the rule given `repository = "acme/web"`. The next
tick answers `errors: []` and `sent: []`. `millpond items` gives the item the
state `sent` with its two sends, and nothing names `acme/api`. Taking the
repository out of a rule after its send is as silent, by the same return of none
in `starts`.

**4. A path such as `Code/web` is read as an address, and the error does not say
so.** weir takes any text that is not empty as a rule's `repository`, so whoever
records the drive's settings can have written one, and so can an adapter in
`offered_to`. The error is `this host has no clone of Code/web`. It does not say
that the text was read as `<owner>/<name>`, nor that a folder is written
`~/Code/web` or `./Code/web`. The site does not give the forms.

**8. What the first tick after an upgrade starts is not said to a user.** Each
closed item with no send of a rule that names no repository starts then. The
design says so; the site's page and the README do not. `millpond items` shows
`closed_at` with no `sends`, but not the repositories, so a person cannot read
the number of starts from it.

### Smaller

- Two spellings of one repository. headwater lowercases the address and takes
  `.git` off, so its facts hold one spelling. Another adapter can state
  `acme/web` and `Acme/Web`: those are two starts with two names, and on a file
  system that ignores case flume finds the one clone for both, so it is two
  places in one clone. Where case counts, the second has no clone and is an
  error. `acme/web.git` has no clone on either.
- The fifth stop holds and has no test. Probed: flume made the place and answered
  with an error. The first tick named the error and recorded nothing, the next
  found the place and recorded it, and each repository had one place.
- Older than this change, by reading alone: a run whose store refuses a capture
  partway still counts as complete, since `Report::finish` does not look at
  `refused`, and `run.rs` then keeps the new cursor. An adapter that lists from
  its cursor does not offer that capture again.

### Holds

- **3, `Places::find`.** The name's end only picks candidates and the mark, equal
  to the byte, decides. So a kind or a rule with `--` in its name and another
  drive's item of the same name are told apart. A place launched by hand under
  the name has no such mark: flume refuses the launch while it stands, and each
  tick says so. An older millpond wrote the same form of mark.
- **5, names from a capture.** `Command` takes each as one argument, with no
  shell. An owner that begins with `-` is no address, so it never reaches
  `flume clone`. As a path it reaches `flume launch --repository`, where flume
  refuses `-x/y` and `--json` and takes neither as the folder.
- **6, takes with no window.** A send of many notes lays each on the one before,
  so each gets its own item, and all are one commit with the position: a failed
  one is read whole again. A take that was half done finds its keys held. A store
  that does not open fails the run before its cursor moves. A signal has one
  standing move, so it stands in one item. The one gap is the cursor above.
- **7, the four stops.** `repositories::a_restart_at_any_point_starts_each_once`
  covers each: `list`; `before 1` to `before 3`, which are also the stops after a
  send is recorded; and `after 1` to `after 3`.
