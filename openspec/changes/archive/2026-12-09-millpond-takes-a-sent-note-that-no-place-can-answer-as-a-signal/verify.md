# Verify: millpond-takes-a-sent-note-that-no-place-can-answer-as-a-signal

Verified on `change/millpond-takes-a-sent-note-that-no-place-can-answer-as-a-signal`
at `d577257`, 2026-12-09. Verdict: **the whole checks pass, every task
is done, the change validates strictly, and each requirement and
scenario of its three specs is met by the work; the change is
archived.**

## The whole checks

Run through sluice, as `CLAUDE.md` names them, once each:

| command | tasks | outcome |
|---|---|---|
| `sluice exec main` (the gate, `#check-static`) | `root:format`, `millpond:format`, `millpond:lint`, `millpond:typecheck`, `millpond:schema-generated`, `models:typecheck` | passed: 6 tasks (5 replayed from moon's cache), result recorded for `d577257` |
| `sluice exec main -- moon run :#check-fast` | the six above, `root:hooks`, `root:prose`, `millpond:test`, `site:install`, `site:prose`, `site:build` | 12 tasks completed (11 cached), exit 0 |

`millpond:test` gave 59 unit tests and 17 end-to-end tests, the seven
of `notes::` and weir's pack among them: all passed, none failed or
ignored. moon replayed it from its cache, since no input of the crate
changed after the commits that last ran it; the commits since touch
only the change's `drive-store` delta and `tasks.md`.
`models:typecheck` gave four diagnostics, all of severity `info`.
`site:build` built six pages with every internal link valid.

## OpenSpec

- `openspec instructions apply --change … --json`: `state: all_done`,
  14 of 14 tasks done.
- `openspec validate … --strict`: `Change '…' is valid`.
- Task 4.4's check, which archives a copy of `openspec/` and validates
  its specs: the archive applies `command-line` ~2, `drive-store` +2 ~2
  and `note-intake` +6, and `openspec validate --specs --strict` passes
  all nine specs (9 passed, 0 failed). The archive warns only on the
  proposal: its Why section is over 1000 characters, and the change has
  more than 10 deltas; both are non-blocking.

## Requirements and scenarios

Each test named below is in the crate, in `src/notes.rs`,
`src/store/read.rs`, `src/store/write.rs`, `src/status.rs` or
`tests/end_to_end/notes.rs`, and passes in `millpond:test`.

### note-intake

| requirement | scenario | met by |
|---|---|---|
| A tick reads Boom's sends after millpond's position | A first tick asks from the start | `notes::a_first_tick_asks_from_the_start` (end to end): `--drive local sends --after 0 --json` |
| | A later tick asks after the position | `notes::a_later_tick_asks_after_the_position`: `--after 41` |
| | (no store held while boom answers) | `notes::read_sends` reads the position by `Stores::read`, which shuts the store, before `ask`, and holds it only after boom answers |
| A note no elaboration made is taken as a capture | A note on a design moved from a file | `notes::tests::a_notes_line_keys_and_excerpt` (key, source, `event_at`, kind `ask`, asserted by, subjects, argues with); end to end `notes::a_note_no_elaboration_made_is_taken_once`, its signal holding the words and unmoved in status |
| | The selected words name the signal's position | `notes::tests::a_notes_line_names_its_selected_words`: `paragraph 3, "one worktree"` |
| A taken note's raw material is banked | The note banked | `notes::tests::a_notes_line_raw_holds_the_send_and_the_note`; end to end, `note.json` under the key in the host's bank naming the entry and the words; banked by weir's take before `commit_all` |
| A note an elaboration made is left to flume | A send of two notes | `notes::tests::a_notes_line_left_where_an_elaboration_made_it`; end to end `notes::a_note_an_elaboration_made_is_left`: one capture, `left: ["9a7e5c3b1d20"]` |
| Each send is one commit with its position | A send of notes all left | `notes::tests::a_send_of_notes_all_left_moves_the_position`: one `SendRead` of 57, no key, position 57 |
| | The same send read on two hosts | `notes::tests::a_send_at_the_position_writes_nothing`; `take_send` compares the entry with the head's position, whatever host wrote it |
| | A note refused stops its send | `notes::tests::a_send_with_a_refused_note_commits_nothing`: no event, position 0, the banked note let go, the message naming the entry, the note's key and why; `read_sends` puts it in the tick's errors and stops |
| A send not read leaves the position where it was | No boom on the host | `notes::tests::boom_none_found`; end to end `notes::no_boom_on_the_host_reads_nothing`: `not_read` says this host has no boom, no error, no event |
| | A position past the host's copy of Boom | `notes::tests::boom_failing_gives_its_words`; end to end `notes::a_refused_position_is_a_ticks_error`: boom's words in errors, no new event |

### drive-store

| requirement | scenario | met by |
|---|---|---|
| The store's events are one schema in millpond's repository | A schema changed and its Rust not | `millpond:schema-generated` in the gate, passing with `SendRead`'s Rust generated |
| | A send read written as its schema says | `schema/v1/SendRead.schema.json` (closed, `millpond.take`, entry 1 to 2^53 − 1); the generated check refuses entry 0 in `store::write::tests::several_events_commit_all_or_none` |
| An event the inbox before it settles is passed over | One key taken on two hosts | unchanged; `store::read::tests::a_capture_of_a_held_key_is_passed_over` passes |
| | One send read on two hosts | `store::read::tests::send_read_on_two_hosts_passes_over_the_second`: `deneb`'s capture alone, position 42, `vega`'s two events passed over, "its key is held" and "its send is read" |
| millpond's position in Boom's sends is read from the store | The position after two sends | `store::read::tests::send_read_the_position_is_the_greatest_entry` (57) and `send_read_none_is_position_zero`; the next tick's ask follows from it end to end |
| A send of Boom's read is one commit of its events | A send of two notes taken | `notes::tests::a_send_of_two_notes_is_one_commit`: `CaptureTaken`, `CaptureTaken`, `SendRead`, the second capture's join formed with the first laid on it; `store::write::tests::several_events_commit_all_or_none` holds the commit all or none |

The requirement "Each write is one event formed at the head of the
host's copy" is left as `openspec/specs/drive-store/spec.md` holds it,
and its scenario "A capture's event" passes as before.

### command-line

| requirement | scenario | met by |
|---|---|---|
| Every answer is JSON | A tick's answer | `tick.rs` adds `notes` beside `ran`, `landed`, `policy`, `closed`, `sent` and `errors` |
| | A tick's sends read | end to end `notes::a_note_an_elaboration_made_is_left` (entry 42, the key taken, the note left) and `notes::a_note_no_elaboration_made_is_taken_once` (position 42) |
| Status asks nothing and writes nothing | An adapter's cursor, A drive with no cloud | unchanged; `flow::` tests pass |
| | The position in Boom's sends | `status::tests::status_gives_the_position_in_booms_sends`; end to end `notes::status_gives_the_position_and_runs_no_boom`: position 42, last by the host at its time, the failing fake boom not run |

## The words and the claims

- `models/seams/millpond.allium` holds the external entity `Send`, the
  value `Note` and the rule `NotesOfASendRead`; `models:typecheck` passes.
- `README.md`, `how-it-fits.mdx` (Boom's card) and `how-it-works.mdx`
  ("A note sent through Boom", with design 3's capture-contract line)
  say where a sent note goes; `root:prose`, `site:prose` and
  `site:build` pass.
- Boom holds both claims as proposed by the code stage, in deneb's one
  store (`boom --drive 32eaa027-ca86-8bc8-aaa8-f77481c0a7c1 show …`):
  `millpond-reads-booms-sends-in-each-tick-with-its-position-in-its-store@d5d393fdeb6b`
  (entry 3674) and
  `millpond-takes-each-sent-note-whose-version-names-no-elaboration@29765fbb8b53`
  (entry 3675). No version of either is accepted; each waits on the
  person.
