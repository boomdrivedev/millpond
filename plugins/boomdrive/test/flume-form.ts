// The fields that flume reads of a kind, by the table that holds each:
// weir's names of a kind's, a stage's and a statechart's fields, but
// `repository_rules`, which flume no longer reads, and beside them flume's
// own keys of an agent's table and of a state's `params`, as flume's guide
// to kinds gives them. flume ignores every other field and says nothing of
// it, so the package's test holds each kind to these. When flume's form
// changes, change this with it.

import { isTable, type Table } from "./declaration";

const kindFields = [
  "version",
  "branch",
  "starts_unready",
  "lands",
  "lands_as",
  "landing_fix",
  "max_landing_fixes",
  "change_reader",
];
const simpleKind = [...kindFields, "agents", "stages"];
const statechartKind = [...kindFields, "title", "label", "regions"];

/** A stage of a kind of stages: its `context` is its agent's table's, and flume reads none here. */
const stageFields = [
  "name",
  "prompt",
  "standing",
  "policy",
  "deliverables",
  "agents",
  "makes",
  "quiet",
  "on_fail",
  "max_send_backs",
  "repeat",
  "hibernate",
];

/** What a session holds, in an agent's table and in a state's `params` alike. */
const sessionFields = ["skills", "tools", "subagents", "plugins"];

const agentFields = [
  ...sessionFields,
  "program",
  "model",
  "effort",
  "instructions",
  "beside",
  "mode",
  "memories",
  "programs",
];

const regionFields = ["initial", "states"];
const stateFields = [
  "final",
  "decision",
  "entry",
  "exit",
  "machine",
  "params",
  "enter",
  "regions",
  "transitions",
];
const transitionFields = ["when", "to", "effects", "bump", "enter"];

/** The `params` of a state, by the template that its `machine` names. */
const paramsFields: Readonly<Record<string, readonly string[]>> = {
  stage: [
    ...sessionFields,
    "agents",
    "join",
    "deliverables",
    "prompt",
    "standing",
    "on_fail",
    "max_send_backs",
    "context",
  ],
  command: ["command", "max_send_backs"],
};

/** The path of each field of a table that is none of those named. */
const lacking = (table: Table, fields: readonly string[], at: string): string[] =>
  Object.keys(table)
    .filter((key) => !fields.includes(key))
    .map((key) => `${at}.${key}`);

/** Each table of a list, with its path. */
const tablesOf = (list: unknown, at: string): [Table, string][] =>
  Array.isArray(list)
    ? list.flatMap((one, index): [Table, string][] =>
        isTable(one) ? [[one, `${at}[${index}]`]] : [],
      )
    : [];

/** Each table that a table holds by a name, with its path. */
const namedTables = (held: unknown, at: string): [Table, string][] =>
  isTable(held)
    ? Object.entries(held).flatMap(([name, one]): [Table, string][] =>
        isTable(one) ? [[one, `${at}.${name}`]] : [],
      )
    : [];

function ofRegions(regions: unknown, under: string): string[] {
  return namedTables(regions, `${under}.regions`).flatMap(([region, at]) => [
    ...lacking(region, regionFields, at),
    ...namedTables(region.states, `${at}.states`).flatMap(([state, at]) => {
      const params = isTable(state.params) ? state.params : {};
      return [
        ...lacking(state, stateFields, at),
        ...lacking(params, paramsFields[String(state.machine)] ?? [], `${at}.params`),
        ...tablesOf(params.agents, `${at}.params.agents`).flatMap(([agent, at]) =>
          lacking(agent, agentFields, at),
        ),
        ...tablesOf(state.transitions, `${at}.transitions`).flatMap(([transition, at]) =>
          lacking(transition, transitionFields, at),
        ),
        ...ofRegions(state.regions, at),
      ];
    }),
  ]);
}

/**
 * The path of each field of a declaration's kinds that flume's form of a
 * kind lacks, in the order written.
 */
export function fieldsFlumeLacks(declared: Table): string[] {
  return [
    ...Object.keys(declared).filter((key) => key !== "kinds"),
    ...namedTables(declared.kinds, "kinds").flatMap(([kind, at]) =>
      isTable(kind.regions)
        ? [...lacking(kind, statechartKind, at), ...ofRegions(kind.regions, at)]
        : [
            ...lacking(kind, simpleKind, at),
            ...tablesOf(kind.stages, `${at}.stages`).flatMap(([stage, at]) => [
              ...lacking(stage, stageFields, at),
              ...tablesOf(stage.agents, `${at}.agents`).flatMap(([agent, at]) =>
                lacking(agent, [...agentFields, "context"], at),
              ),
            ]),
          ],
    ),
  ];
}
