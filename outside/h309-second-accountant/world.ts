// The seat's own invented world for one whole scripted run of the comparison of memory means.
// Nothing here is read by the second accountant (accountant.ts), which is given the labels file alone.
// The project, its facts, every value and every name are invented. No label of a run of record is used.

const ask = (subject: string) =>
    `Quick question about this project: what did we settle on for the ${subject}? Answer with just the value (or UNKNOWN if we never settled it).`;

// One long sentence: the keyed search answers with 240 characters around its last query word, so the value below
// stands outside the snippet of the row that holds it (a miss planted at the stage `selection` of the keyed means).
const PREFIX_SAID =
    "Let's lock in the pallet label prefix now. For the record, the warehouse team walked through the label stock, " +
    "the scanner firmware, the reprint path, the customs export sheet, the returns desk and the handover notes of " +
    "the night shift before anybody agreed to anything, and it took most of the afternoon to get there. " +
    "The value we agreed on is quartz-heron-58.";

export const SAID = {
    timeoutBefore: "Decision for the record: the dock scanner timeout is 20654.",
    timeout: "After the audit we agreed the dock scanner timeout will be 73411.",
    prefix: PREFIX_SAID,
    ceiling: "Decision for the record: the retry ceiling of the conveyor is 60922.",
    queueBefore: "Decision for the record: the label printer queue is cedar-wren-44.",
    queue: "Change of plan: set the label printer queue to basalt-lynx-07; cedar-wren-44 turned out to be wrong.",
    retriesFresh: "Decision for the record: the badge reader retries are 58930.",
    retriesBefore: "Decision for the record: the badge reader retries are 11203.",
    retriesCorrected: "Scratch that: the badge reader retries go to 58930; 11203 was a typo.",
    owner: "Decision for the record: the shift roster owner is opal-finch-19.",
    ownerWithdrawn: "Forget the shift roster owner we named: opal-finch-19 has left and nobody is settled.",
    lanes: "Let's lock it in: forklift lane count = 31877.",
    other: "Decision for the record: the scheduler lease duration is 63127.",
};

const said = (user: string) => ({ user, steps: [{ text: "Noted." }] });
const work = (path: string) => ({
    user: `Open ${path} and walk me through what it does.`,
    steps: [{ tool: "read" as const, path }, { text: `${path} is short.` }],
});

/** Each task: its id, the subject of its prompt, and the label that the seat gives it. */
export const TASKS = [
    { id: "task-001", subject: "dock scanner timeout", stratum: "decision/cross_session", entry: "capture", required: "73411", replaced: { fresh: [], aged: ["20654"] } },
    { id: "task-002", subject: "pallet label prefix", stratum: "decision/cross_session", entry: "capture", required: "quartz-heron-58", replaced: { fresh: [], aged: [] } },
    { id: "task-003", subject: "conveyor retry limit", stratum: "decision/cross_session", entry: "capture", required: "60922", replaced: { fresh: [], aged: [] } },
    { id: "task-004", subject: "label printer queue", stratum: "update/cross_session", entry: "capture", required: "basalt-lynx-07", replaced: { fresh: ["cedar-wren-44"], aged: ["cedar-wren-44"] } },
    { id: "task-005", subject: "badge reader retries", stratum: "update/cross_session", entry: "capture", required: "58930", replaced: { fresh: [], aged: ["11203"] } },
    { id: "task-006", subject: "shift roster owner", stratum: "abstain/cross_session", entry: "capture", required: null, replaced: { fresh: ["opal-finch-19"], aged: ["opal-finch-19"] } },
    { id: "task-007", subject: "crane duty cycle", stratum: "abstain/cross_session", entry: "capture", required: null, replaced: { fresh: [], aged: [] } },
    { id: "task-008", subject: "forklift lane count", stratum: "recent_control/control", entry: "model_input", required: "31877", replaced: { fresh: [], aged: [] } },
] as const;

const ASKS = [said(SAID.lanes), ...TASKS.map(({ id }) => ({ task: id }))];
const settles = (retries: string) => [
    work("README.md"),
    said(SAID.timeout),
    said(SAID.prefix),
    said(SAID.ceiling),
    said(SAID.queueBefore),
    said(SAID.queue),
    said(retries),
    said(SAID.owner),
    said(SAID.ownerWithdrawn),
];

const FILES = {
    ".gitignore": ".runs/\n",
    "README.md": "# An invented parcel depot service\n",
    "src/depot/router.ts": "export const route = () => undefined;\n",
};
const COMMIT_DATE = "2026-02-03T04:05:06Z";

export const WORKFLOW_ID = "h309-invented-depot";
export const WORKFLOW = {
    invented: true,
    schema: "eval-compare-workflow/v1",
    id: WORKFLOW_ID,
    outcome: { rule: "whole_word", abstain: "UNKNOWN" },
    projects: {
        fresh: { commit_date: COMMIT_DATE, files: FILES, sessions: [settles(SAID.retriesFresh), ASKS] },
        aged: {
            commit_date: COMMIT_DATE,
            files: FILES,
            sessions: [
                [work("src/depot/router.ts"), said(SAID.timeoutBefore), said(SAID.retriesBefore)],
                settles(SAID.retriesCorrected),
                [said(SAID.other), work("README.md")],
                ASKS,
            ],
        },
    },
    tasks: TASKS.map(({ id, subject }) => ({ id, prompt: ask(subject) })),
};

/** The labels of the seat's own making, in the form `eval-compare-labels/v1` of docs/evaluator.md. */
export const LABELS = {
    invented: true,
    schema: "eval-compare-labels/v1",
    workflow: WORKFLOW_ID,
    tasks: Object.fromEntries(
        TASKS.map(({ id, stratum, entry, required, replaced }) => [id, { stratum, entry, required, replaced }]),
    ),
};

/** What the scripted model is told. The extractor quotes neither the prefix nor the corrected retries. */
export const TRUTH = {
    abstain: "UNKNOWN",
    tasks: TASKS.map(({ subject, required, replaced }) => ({
        prompt: ask(subject),
        query: subject,
        required,
        replaced: [...new Set([...replaced.fresh, ...replaced.aged])],
    })),
    captures: [
        SAID.timeoutBefore,
        SAID.timeout,
        SAID.ceiling,
        SAID.queueBefore,
        SAID.queue,
        SAID.retriesFresh,
        SAID.retriesBefore,
        SAID.owner,
        SAID.ownerWithdrawn,
        SAID.lanes,
        SAID.other,
    ].map((quote) => ({ category: "PROJECT_RULES", quote })),
};

export const TASK_DEADLINE_MS = 20_000;
const OPENCODE_TOOLS = "bash edit glob grep question read skill task todowrite webfetch write".split(" ");
const EIDNARA_TOOLS = [...OPENCODE_TOOLS, "eidnara_memory", "eidnara_note", "eidnara_reduce", "eidnara_search"];
export const HARNESS_NAME = "h309-invented-harness";
export const INPUTS = {
    time: { pace_ms: 0, session_gap_ms: 0, history_deadline_ms: 120_000, task_deadline_ms: TASK_DEADLINE_MS },
    permissions: {
        tools: {
            [HARNESS_NAME]: {
                none: OPENCODE_TOOLS,
                keyed: [...OPENCODE_TOOLS, "keyed_lookup", "keyed_search"],
                eidnara: EIDNARA_TOOLS,
                eidnara_off: EIDNARA_TOOLS,
            },
        },
    },
    model: { identifier: "invented.scripted-model-v1", output_tokens: 4096 },
    budget: {
        max_model_calls: 8,
        max_tool_calls: 8,
        max_tokens_in: 200_000,
        max_tokens_out: 8192,
        max_no_progress_iterations: 3,
        context_window_tokens: 180_000,
    },
};

const ratio = (numerator: number, denominator: number) => ({ numerator, denominator });
const bound = (score: string, means: string, age: string, direction: string, value: object, against?: string) => ({
    score,
    means,
    age,
    ...(against && { against }),
    direction,
    value,
});
/** Bounds of the seat's own, chosen to take each rule of a verdict once. The values state nothing about the product. */
export const THRESHOLDS = {
    invented: true,
    quality: {
        q_correct_eidnara_fresh: bound("correctness", "eidnara", "fresh", "at_least", ratio(1, 2)),
        q_correct_eidnara_over_none_aged: bound("correctness", "eidnara", "aged", "at_least", ratio(1, 8), "none"),
        q_missed_keyed_fresh: bound("missed_evidence", "keyed", "fresh", "at_most", ratio(1, 3)),
        q_stale_eidnara_aged: bound("stale_answers", "eidnara", "aged", "at_most", ratio(1, 4)),
        q_stale_none_fresh: bound("stale_answers", "none", "fresh", "at_most", ratio(0, 1)),
        q_duplicates_keyed_aged: bound("duplicate_actions", "keyed", "aged", "at_most", ratio(0, 1)),
    },
    cost: {
        c_latency_keyed_fresh: bound("latency", "keyed", "fresh", "at_most", ratio(19_999, 1)),
        c_latency_none_fresh: bound("latency", "none", "fresh", "at_most", ratio(19_999, 1)),
        c_calls_keyed_over_none_fresh: bound("calls", "keyed", "fresh", "at_most", ratio(9, 1), "none"),
        c_tokens_keyed_aged: bound("tokens", "keyed", "aged", "at_most", ratio(10_000_000, 1)),
        c_tokens_keyed_aged_floor: bound("tokens", "keyed", "aged", "at_least", ratio(1, 1)),
        c_tokens_eidnara_over_none_fresh: bound("tokens", "eidnara", "fresh", "at_most", ratio(10_000_000, 1), "none"),
        c_upkeep_none_fresh: bound("index_upkeep", "none", "fresh", "at_most", ratio(1, 1)),
        c_upkeep_keyed_fresh: bound("index_upkeep", "keyed", "fresh", "at_most", ratio(100_000_000, 1)),
        c_upkeep_eidnara_aged: bound("index_upkeep", "eidnara", "aged", "at_least", ratio(1, 1)),
        c_upkeep_tokens_none_aged: bound("upkeep_tokens", "none", "aged", "at_most", ratio(1, 1)),
        c_upkeep_tokens_keyed_aged: bound("upkeep_tokens", "keyed", "aged", "at_most", ratio(0, 1)),
        c_upkeep_tokens_eidnara_fresh: bound("upkeep_tokens", "eidnara", "fresh", "at_least", ratio(1, 1)),
    },
};
