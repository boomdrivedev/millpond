# Verify

The change `millponds-tick-takes-each-offered-capture`, on
`change/millponds-tick-takes-each-offered-capture` at `fe6045f`, against
`bolt/millpond-writes-weir-capture-2`. The work holds: the checks pass,
every task is done, the change is valid, and every requirement and
scenario of its specs is met.

## Checks

`sluice exec bolt/millpond-writes-weir-capture-2`, once, with no
command: passed, 4 tasks, recorded under their keys for `fe6045f`.

| task | outcome |
|---|---|
| `millpond:format` | passed |
| `root:format` | passed |
| `millpond:typecheck` | passed |
| `millpond:lint` | passed |

The bolt's gate requires `#check-static` alone, so the run held no test.
This stage ran no other suite.

## OpenSpec

- `openspec instructions apply --change millponds-tick-takes-each-offered-capture --json`:
  `state` `all_done`, the 13 tasks of `tasks.md` each done.
- `openspec validate millponds-tick-takes-each-offered-capture --strict`:
  `Change 'millponds-tick-takes-each-offered-capture' is valid`.

## Requirements and scenarios

Each requirement of the delta specs, the code that meets it, and the
tests that hold each of its scenarios.

### offer-intake

| requirement | met by | scenarios held by |
|---|---|---|
| A tick takes each offer that waits | `tick::tick` calls `offers::take_waiting` after `run_due` and before `read_landings`, `notes::read_sends` and the policy's closes; its answer gives `offers` after `ran` | "An offer from the palette taken": `offers::a_tick_takes_a_palette_offer_once`; "Two offers taken in the store's order": `offers::a_tick_takes_two_offers_in_the_stores_order`, `offers::tests::each_offer_that_waits_is_taken_once` |
| An offer's capture is keyed by its surface and its delivery | `offers::form`: key `<surface>/<delivery>`, source the surface, `event_at` the offer's `at`, no `title` or `url`; taken by `CameIn::Intake` | "The capture's record": `offers::tests::a_palette_offer_forms_its_line`, `offers::tests::the_take_is_one_event_of_the_host_with_no_adapter` (`machine: deneb`), `offers::a_tick_takes_a_palette_offer_once` |
| An offer's own signal is the member's ask | `offers::form` and `assertion`: the words whole, `ask`, the member, subjects the surface, no `argues_with`, position `words`; the palette, a client, or the MCP server; the taker's limit cuts the excerpt | "The palette's words": `offers::tests::a_palette_offer_forms_its_line`, `offers::tests::the_take_is_one_event_of_the_host_with_no_adapter`; "Words through the MCP server": `offers::tests::an_mcp_offer_names_its_client_and_its_mark`, `offers::a_tick_takes_two_offers_in_the_stores_order`; no client: `offers::tests::an_mcp_offer_with_no_client_names_the_mcp_server` |
| An offer's capture states whether it marks a new intent | `offers::form` states `facts` `{"new_intent": <mark>}` from the offer's field alone | "An offer marked as a new intent", "An offer not marked": `offers::tests::an_offer_marked_as_a_new_intent_states_the_fact`, `offers::a_tick_takes_a_palette_offer_once`, `offers::a_tick_takes_two_offers_in_the_stores_order` |
| An offer's take is one event that names the host | each offer taken alone through `Taker::take_lines_in`, by the intake, with the head's policy | "The take's event": `offers::tests::the_take_is_one_event_of_the_host_with_no_adapter`; "A rule gathers an offer's capture": `offers::tests::a_rule_gathers_an_offers_capture` |
| A taken offer's raw material is banked | `offers::form` writes `offer.json`, the offer's fields, in its own raw place; weir's take banks it before the commit | "The offer banked": `offers::tests::the_offer_is_banked_as_offer_json` (the pointer names the host, the event holds no field of the offer), `offers::a_tick_takes_a_palette_offer_once` |
| A delivery makes one capture | `Read::waiting` gives the first offer of each key the inbox does not hold | "A later tick": `offers::a_tick_takes_a_palette_offer_once`, `offers::tests::each_offer_that_waits_is_taken_once`; "Two offers of one delivery": `offers::two_offers_of_one_delivery_make_one_capture` |
| A refused offer waits | `offers::take_waiting` names a refusal as `<key>'s offer: <why>` in the tick's errors, commits nothing for it, and takes the next | "A bank the host cannot write", "The next tick takes it": `offers::a_refused_offer_waits_for_the_next_tick`, `offers::tests::a_refused_offer_waits_and_the_next_is_taken` |
| Only the tick takes an offer | `tick::tick` is the one caller of `offers::take_waiting` in the crate; `land`, `run`, `status`, `items` and `settings` do not call it | "A land while an offer waits": `offers::a_land_takes_no_offer`; status commits nothing: `offers::status_gives_an_offer_that_waits` |

### drive-store

| requirement | met by | scenarios held by |
|---|---|---|
| The read keeps each offer, which waits until its key is held | `store::read::lay`'s arm for `v5.CaptureOffered` keeps an `Offered` with each field in `Read::offers`, lays no record and passes nothing over; `Read::waiting` | "An offer that no take answers": `store::read::tests::an_offer_no_take_answers_waits`, `offers::status_gives_an_offer_that_waits`; "An offer that a take answers": `store::read::tests::an_offer_a_take_answers_does_not_wait`; "A take on each of two hosts": `store::read::tests::a_take_on_each_of_two_hosts_answers_the_offer`; two of one key: `store::read::tests::two_offers_of_one_delivery_wait_as_one` |

### command-line

| requirement | met by | scenarios held by |
|---|---|---|
| Every answer is JSON (modified) | the tick's answer gains `offers`, the key of each offer taken | "A tick's answer", "A tick's offers taken": `offers::a_tick_takes_a_palette_offer_once`; "A tick's sends read": unchanged |
| Status gives each offer that waits | `status::answer` gives `offers`, each of `Read::waiting` with its key, member, surface, `new_intent` and time | "An offer that waits": `status::tests::status_gives_each_offer_that_waits`, `offers::status_gives_an_offer_that_waits`; "No offer waits": `offers::a_tick_takes_a_palette_offer_once`, `offers::two_offers_of_one_delivery_make_one_capture` |

## Docs

- `site/src/content/docs/how-it-works.mdx` gains "Words a member
  offers" after "A note sent through Boom", with each point of task 3.6
  and the palette's capture-contract line, which matches what
  `offers::form` forms.
- `README.md`'s paragraph of the family says millpond takes each offer
  of a member's words from the palette or the cloud's MCP server.

## Findings

None. The change is ready to archive.
