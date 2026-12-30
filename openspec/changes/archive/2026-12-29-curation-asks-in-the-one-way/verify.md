# Verify

**Outcome: the work holds by reading, and the change is archived. Its tests were not run: they are owed on the newest head of `bolt/millpond-next`.**

## Checks

All at the head `0d32a4fa`, before the mends below.

| Check | Outcome |
|---|---|
| `sluice exec bolt/millpond-next` | Stopped on instruction before its end, so sluice recorded no pass. Its first pass had completed all 10 tasks with none failing: `format` and `lint` of `millpond` and of `plugin` (these four from the cache), `millpond:schema-generated`, `models:typecheck`, and the root's `format`, `licenses`, `commits` and `openspec`. sluice was waiting to run the four cached ones again. No test is among these tasks |
| `openspec instructions apply --json` | 9 of 9 tasks done |
| `openspec validate --strict` | valid |

## Runs that are owed

- `plugin:test`: `tests/kind.rs` and `tests/hand_over.rs`.
- `millpond:test`: `each_example_of_the_sort_is_read` among them.

The tasks 1.3, 1.4 and 2.1 name these tests as their checks. This stage read the tests and ran none.

## The specs

| Requirement | Held by, as read |
|---|---|
| Millpond's plugin gives the kind that sorts an inbox | `the_package_reads_as_flume_reads_it`, `the_folder_holds_no_other_package`; the folder lists `curate@2` alone |
| One agent sorts, and a command hands over | `kind.toml`, which differs from 0.6.0's in its version alone; `the_statechart_is_as_stated` compares the agent, the report, the context and each transition |
| The sort reads by the run's own reading | The instructions, "Read the inbox"; `signals`, `untaken`, `next` and `behind` are the fields that `crates/millpond/src/cut.rs` gives, and `--pressed-at` needs `--take` |
| The sort asks as every agent asks | The instructions, "How to ask": no line on `flume needs`, `advice` or `view` there, and no part whose fields curation's form does not hold. See the limit below |
| The sort asks through its file alone | The instructions; the 11 examples, read against `questions.rs` with nothing found that it refuses; `each_example_of_the_sort_is_read` |
| The sort asks three questions at the most | The instructions send more than three missing facts to research; `MOST_PARTS` is 3 |
| The sort asks whether to do a thing with a yes and a no | The instructions; `yes-or-no.json`, whose number waits on `yes` |
| The sort offers each side of notes that disagree | The instructions; `two-notes.json` |
| The kind's program hands the file to curate | `hand-over.sh`, the same bytes as 0.6.0's; the three tests of `hand_over.rs`, one for each scenario |
| The component's paths (versioning) | `nix eval` gives the seven paths in order; `git ls-files` lists the files that the scenarios name and no other |

A script compared each JSON example in the instructions with the files in `tests/examples/curate@2/`: each is in one of them, field for field. `played.json` equals the file of the design's play. The build moved `sort.md` with no word changed; the mends below then changed two lines of it.

## Mends after the archive

A second reader read the whole branch before it goes out, and four things were mended in one commit:

- **The instructions:** the ruling, and no longer the plan, asks for what only the building needs. The entry on a ruling ends with its full stop.
- **Who takes the plugin:** `README.md`, the comment in `.config/timber.toml` and the versioning spec say that the version's tag holds the plugin, and no longer that a host takes it. The archived delta and task 3.1 say the same.
- **The site:** no release of Flume up to v0.73.0 reads `context`. The agent runs in the mode `full` and can read the web.
- **The proposal:** it names no part of a form that is not published.

After the mends, the script found each example of the instructions in its file again, field for field. No example, test, `kind.toml` or program changed, and no test reads the two lines of the instructions. So the tests and the examples hold what they said, by reading. No test was run.

## Limits

- No other copy of the shared text on how to ask was found, in the kinds' prompts on this computer or by a search of the family's repositories. So "word for word" was not compared with another kind. What was checked is that the text under "How to ask" is the change's own, unchanged, and that the lines to leave out are out.
- The scenarios of the agent's judgment were read in its instructions. No agent was run on them.
