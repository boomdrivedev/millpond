# Verify

The change `millpond-proposes-each-new-intent-capture-to-curation`, on
`change/millpond-proposes-each-new-intent-capture-to-curation` at
`0385943`, against `bolt/millpond-writes-weir-capture-2`. The work falls
short: the bolt's gate fails on `millpond:lint`. Every task is done, the
change is valid, and the code and tests meet each requirement and
scenario of its specs as written. This stage archived nothing.

## Checks

`sluice exec bolt/millpond-writes-weir-capture-2`, once, with no
command: failed, 3 tasks completed and 1 failed, recorded under their
keys for `0385943`.

| task | outcome |
|---|---|
| `millpond:format` | passed |
| `root:format` | passed |
| `millpond:typecheck` | passed |
| `millpond:lint` | failed |

`millpond:lint` fails in clippy, on a line that this branch adds in
`d12cf08` (task 1.1):

```text
error: casting to the same type is unnecessary (`i64` -> `i64`)
   --> crates/millpond/src/store/open.rs:280:31
    |
280 |             SqlValue::Integer(seq as i64),
    |                               ^^^^^^^^^^ help: try: `seq`
    |
    = note: `-D clippy::unnecessary-cast` implied by `-D warnings`

error: could not compile `millpond` (lib) due to 1 previous error
error: could not compile `millpond` (lib test) due to 1 previous error
```

The bolt's gate requires `#check-static` alone, so the run held no test.
This stage ran no other suite, and fixed nothing.

## OpenSpec

- `openspec instructions apply --change millpond-proposes-each-new-intent-capture-to-curation --json`:
  `state` `all_done`, the 12 tasks of `tasks.md` each done.
- `openspec validate millpond-proposes-each-new-intent-capture-to-curation --strict`:
  `Change 'millpond-proposes-each-new-intent-capture-to-curation' is valid`.

## Requirements and scenarios

Each requirement of the delta specs, the code that meets it, and the
tests that hold each of its scenarios. These tests exist as the tasks
name them. This stage read them and did not run them, since the gate
runs no test and the lint failure stops the crate's build under clippy.

### new-intents

| requirement | met by | scenarios held by |
|---|---|---|
| Items gives each capture marked as a new intent as one intent | `items::new_intents` gives one entry for each capture with `offers::FACT` true and a signal of `InboxAt::unmoved`: `capture`, `source`, `event_at`, and `signals`, each with `signal`, `asserted_by` and `excerpt`. `items::answer` gives `new_intents` after `items` | "A marked offer taken": `items::tests::a_marked_capture_is_one_new_intent`, `offers::a_marked_offer_is_one_new_intent`. "An inbox with no marked capture": `items::tests::an_unmarked_capture_is_no_new_intent`, `items::tests::a_capture_with_no_mark_is_no_new_intent` |
| New intents are listed oldest first | entries sorted by `event_at` parsed as a `Timestamp`, then by key; the take time is never read | "Two marked offers": `items::tests::new_intents_are_listed_oldest_first`, `offers::items_gives_each_marked_offer_oldest_first` |
| Only the stated mark proposes a new intent | the stated fact alone selects; the words are never read | "An offer not marked", "Words that name an intent": `items::tests::an_unmarked_capture_is_no_new_intent`, `offers::items_gives_each_marked_offer_oldest_first` (status's `unmoved` counts 3 under `palette`). "A release": `items::tests::a_capture_with_no_mark_is_no_new_intent` |
| A moved signal is proposed no more | only `InboxAt::unmoved` signals are read | "A keeper's rule that matches the mark": `items::tests::a_moved_signal_is_no_new_intent`, `offers::a_rule_that_matches_the_mark_leaves_no_new_intent` |
| The mark starts no work | `new_intents` reads the inbox and writes nothing; the tick has no path that acts on the mark | "A tick takes a marked offer with no policy", "Items asked": `offers::a_marked_offer_is_one_new_intent` (no close, no send, no `out/flume`, the store's events unchanged by `items`) |

### drive-store

| requirement | met by | scenarios held by |
|---|---|---|
| The store keeps each offer in its offers table | `store::open::OFFERS`, registered by `schema()` beside `ACTS`. The materializer of `v5.CaptureOffered` inserts the row and ignores a conflict on `key` | "An offer's row": `store::open::tests::an_offer_is_a_row_of_offers`. "Two offers of one delivery": `store::open::tests::two_offers_of_one_delivery_are_one_row` |
| The first take of an offer's key answers its row | the take's materializer answers the key's row whose `taken_as` is null. The offer's materializer answers its row from the first take that `acts` already holds | "A take answers the row": `store::open::tests::the_first_take_of_its_key_answers_the_row`. "A take on each of two hosts": `store::open::tests::a_later_take_leaves_the_row`. "A take before its offer": `store::open::tests::a_take_before_its_offer_answers_the_row`, `offers::a_take_before_its_offer_answers_it` |
| The read keeps each offer, which waits until its key is held (modified) | `store::read::read` fills `Read::offers` from `open::offers`. `lay` keeps no offer. `Read::waiting` filters `taken_as` none, in the order of `seq` | `store::read::tests::an_offer_no_take_answers_waits`, `an_offer_a_take_answers_does_not_wait`, `a_take_on_each_of_two_hosts_answers_the_offer`, `two_offers_of_one_delivery_wait_as_one` |

## Docs and claims

- `site/src/content/docs/how-it-works.mdx`, in "Words a member offers",
  says that the store keeps each offer in its table `offers` (task 1.5).
  It also says that `millpond items` gives `new_intents` with `mcp`'s
  entry, that a moved capture is no new intent, and that the mark
  starts no work (task 2.5).
- `README.md`'s paragraph of the family says millpond gives curation
  each marked capture as one intent (task 2.6).
- `boom show millponds-store-for-each-drive` gives `f21bdcf691f2`,
  proposed by an agent. It amends `3b49ce6e4a45` and names this change
  and task 1.6 (task 1.6).

## Findings

- `millpond:lint` fails at `crates/millpond/src/store/open.rs:280`:
  `SqlValue::Integer(seq as i64)` casts an `i64` to `i64`, which
  `clippy::unnecessary_cast` denies under `-D warnings`. The bolt's gate
  requires this task, so the branch cannot land. The apply stage fixes
  it in task 1.1's code and runs the gate again.

The change is not archived.
