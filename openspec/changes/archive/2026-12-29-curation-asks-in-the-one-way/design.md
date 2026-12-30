# Design

## Context

See proposal.md for why. What stands today:

- `millpond curate` holds a file's `questions` to the form, three parts at the most (`crates/millpond/src/questions.rs`; curation, "Each elaboration and chore gives the questions that only a member can answer").
- Millpond's version 0.6.0 gave `millpond/curate@1` at `plugins/boomdrive/kinds/curate@1`. This tree has no plugin. The kind's words have grown since.
- `sort.md`, in this change's folder, is the whole text of the agent's instructions, finished. It is the kind's newest words, with 0.6.0's way to read the inbox and with the shared text on how to ask.

## Goals / Non-Goals

**Goals:**

- The instructions and the check of what they produce lie in one repository, and a test joins them.
- What is shared on how to ask stands here as it stands in each other kind, so a person meets one way of asking.

**Non-Goals:**

- No new part of the form.
- No test of what a model writes. The scenarios of the agent's judgment are met by its instructions, and read by whoever verifies the change.

## Decisions

1. **The package is `millpond/curate@2`.** Version 0.6.0 gave other bytes as number 1, and a lock records a kind by its hash. Not taken: `millpond/curate@1`, the decision's example of an identity.
2. **The kind lies in `flume/kinds/`.** The accepted layout gives each tool's part in a folder named for the tool (`a-plugin-gives-each-part-under-a-name-one-tool-owns@b214b1b9f6c2`). Not taken: `kinds/` at the plugin's root, where 0.6.0 had it.
3. **The instructions are part of this change, and the build moves them.** `sort.md` goes to `prompts/sort.md` of the package with `git mv`, so one copy exists at any time. The text was played once on a made-up signal before it was committed, so the build changes no word of it.
4. **The shared text stands under its own headings, "How to ask" and the table of answers.** The kind's own text says what a sort asks, with an example of each way to answer, and repeats no line of the shared text. Left out are the line that sends an agent to `flume needs`, since a sort asks through its file, and the lines on `advice` and `view`, which `millpond curate` refuses.
5. **More than three missing facts make a `research`.** Three questions are the most that a sort gives, and a talk is the place for more. Not taken: a ruling with the three most important ones, since whoever does the work would ask the rest again (`an-elaboration-asks-what-its-rules-leave-open-and-a-plan-only-what-nobody-could-know@f2c35b9123c5`).
6. **The program checks nothing of the file.** It is 0.6.0's `hand-over.sh`. `millpond curate` already refuses a brief that does not quote its signals, so a second check would be a second owner of one rule (`a-rule-two-tools-apply-has-one-owner@9141538ac2c2`).
7. **The plugin's tests are Rust.** The crate `millpond-boomdrive` reads the package through `weir-kinds`, at weir's one revision in `Cargo.toml`, and runs `hand-over.sh` with a stand-in for `millpond` on its PATH. Not taken: 0.6.0's TypeScript tests, which brought Bun packages, Biome and a second pin of weir into the shell.
8. **One test of `millpond` reads the plugin's examples.** `plugins/boomdrive/tests/examples/` holds whole files of a sort, and the test calls `File::read` on each. `millpond:test` names that folder as an input, and nothing else of the plugin, so an edit of the instructions runs no test of the crate (`a-test-tasks-key-changes-only-with-what-its-tests-read`). Not taken: a dependency of the plugin's crate on `millpond`, since each edit of the crate would then build and run the plugin's tests too.
9. **No test reads the instructions** (`no-task-reads-markdown`). Whoever writes them keeps each example there equal to its file in `tests/examples/`.
10. **The plugin is public, and so is each word in it.** Every example is of the made-up shop `acme/shop`, with ids and times that are plainly made up. No file names a person, a client, a computer, a branch, a commit or a repository that is private (`public-design-names-no-client`).

## The play

The instructions were played once, by a fresh agent, on one made-up signal marked as a new intent: `The shop reminds a buyer whose order waits too long at the counter.` Stand-ins answered for `millpond` and `boom`, and the shop's folder said that its order form asks for an email address and a phone number. The agent read with `--take`, looked in Boom and in the folder, and wrote this file:

```json
{
  "joins": [
    {
      "signal": "palette/dlv-3f9c2a7e5b1d4c8a9e0f6b2d7a4c1e85#1",
      "intent": "the-shop-reminds-a-buyer-whose-order-waits"
    }
  ],
  "attaches": [],
  "chores": [],
  "others": [],
  "intents": [
    {
      "name": "the-shop-reminds-a-buyer-whose-order-waits",
      "subject": "The shop reminds a buyer whose order waits too long at the counter",
      "brief": "> The shop reminds a buyer whose order waits too long at the counter.\n\n<@mbr-01jz8q4x>, 2026-01-05 09:00 UTC, palette/dlv-3f9c2a7e5b1d4c8a9e0f6b2d7a4c1e85#1"
    }
  ],
  "elaborations": [
    {
      "subject": "Reminders for waiting orders",
      "kind": "ruling",
      "intents": ["the-shop-reminds-a-buyer-whose-order-waits"],
      "claims": [],
      "why": "The words say what must hold, and leave open how long is too long and how the reminder reaches the buyer.",
      "questions": [
        {
          "id": "days",
          "text": "After how many days at the counter should the shop remind the buyer?",
          "answer": "number",
          "unit": "days",
          "least": 1,
          "most": 30,
          "start": 3
        },
        {
          "id": "channel",
          "text": "The order form asks for an email address and a phone number.\nHow should the reminder reach the buyer?",
          "answer": "several",
          "least": 1,
          "most": 2,
          "options": [
            { "id": "email", "label": "By email", "detail": "The buyer finds the reminder in their mail." },
            { "id": "text-message", "label": "By text message", "detail": "The buyer gets the reminder on their phone." }
          ]
        }
      ]
    }
  ]
}
```

## Risks / Trade-offs

- [An example in the instructions drifts from its file] → Decision 9's rule, stated at the head of the plugin's `lib.rs`. A drifted example that is wrong comes back from `millpond curate` once, with why.
- [The shared text changes] → The kind takes it whole in its next version.
- [A flume that does not read `context` starts the agent with no brief] → The comment in `kind.toml` says so.

## Migration Plan

The kind runs nowhere until the set gives it and a person locks it, so its landing changes no drive. To go back, revert the commit.
