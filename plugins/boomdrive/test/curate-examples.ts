// One file of a sort, as the agent of millpond/curate@1 hands it on: a
// signal joined into a new intent whose brief quotes it, a chore and a
// drop, in the six lists that `millpond curate` takes.

/** The drive whose inbox is sorted, as a launch's parameters name it. */
export const drive = "0b8f1c2e-5a7d-4e3f-9c1b-2d4e6f8a0b1c";

/** The place that sorts it, as flume names it in FLUME_PLACE_ID. */
export const place = "0123456789ab/curate--sort-3f9c2a7e";

/** The signal that states a rule for the shop. */
export const signal = "palette/dlv-3f9c2a7e5b1d4c8a9e0f6b2d7a4c1e85#1";

/** The new intent's brief: the signal whole, then who said it, when, and its id. */
export const quoted = `> The shop has one page with its name and one line.

<@mbr-01jz8q4x>, 2026-01-05 09:00 UTC, ${signal}
`;

/** The sort's file, whose new intent has the brief given. */
export const sorted = (brief: string) => ({
  joins: [{ signal, intent: "the-shop-has-one-page" }],
  attaches: [],
  chores: [
    {
      signal: "palette/dlv-7b1e4d2c9a8f4c3b8d6e5f0a1b2c3d4e#1",
      repository: "acme/shop",
      subject: "Bump the framework by one version.",
      why: "The words name one bump of one version.",
      questions: [],
    },
  ],
  others: [
    {
      signal: "palette/dlv-5c4b3a2f1e0d4f9e8a7b6c5d4e3f2a1b#1",
      move: "drop",
      claim: null,
      why: "The words ask for nothing.",
    },
  ],
  intents: [{ name: "the-shop-has-one-page", subject: "The shop has one page.", brief }],
  elaborations: [
    {
      kind: "ruling",
      intents: ["the-shop-has-one-page"],
      why: "The words state the whole rule: one page, with a name and one line.",
      questions: [],
    },
  ],
});

const byEmail = "palette/dlv-9d2e6b1f4a7c4e0d8b3a5f6c7e1d2b40#1";

/** The file of the words "Visitors can reach the shop by email", which say what must hold and leave the address out: a ruling that asks for it. */
export const addressMissing = {
  joins: [{ signal: byEmail, intent: "visitors-reach-the-shop-by-email" }],
  attaches: [],
  chores: [],
  others: [],
  intents: [
    {
      name: "visitors-reach-the-shop-by-email",
      subject: "Visitors can reach the shop by email.",
      brief: `> Visitors can reach the shop by email

<@mbr-01jz8q4x>, 2026-01-05 09:30 UTC, ${byEmail}
`,
    },
  ],
  elaborations: [
    {
      kind: "ruling",
      intents: ["visitors-reach-the-shop-by-email"],
      why: "The words say what must hold, and only the address is missing.",
      questions: [{ text: "Which address do visitors write to?" }],
    },
  ],
};
