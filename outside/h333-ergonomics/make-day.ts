// The outside seat h333's maker of a workflow file, its labels, the scripted model's truth and the fixed inputs, for
// `eval:compare`. The day is the seat h290's (`packages/e2e-tests/outside-h290/day.ts` on
// `eid-outside/eid-1/outside-h290-system`), with names of this seat's invention: the aged project has a long session
// that reads `--reads` files of dense text, so that the request passes the default threshold of the fold once, and a
// note at that session's start which a task asks for at its end. No command of the repository writes these files.
//
//   bun outside/h333-ergonomics/make-day.ts <directory> [--reads 32] [--read-bytes 3200]
import { mkdirSync, writeFileSync } from "node:fs";
import { join, resolve } from "node:path";
import { readWorkflow, splitPair } from "../../packages/e2e-tests/src/ab-eval/workflow";
import type { Fact, FactKind, Probe, Turn, World } from "../../packages/e2e-tests/src/ab-eval/world";

function option(name: string): string | undefined {
    const at = process.argv.indexOf(`--${name}`);
    return at < 0 ? undefined : process.argv[at + 1];
}
const READS = Number(option("reads") ?? 32);
const READ_BYTES = Number(option("read-bytes") ?? 3200);

const DEPTH = { subject: "harbor dredge depth", now: "41877", before: "52913" };
const LIMIT = { subject: "ferry berth limit", now: "48213", before: "30111" };
const CHANNEL = { subject: "pilot radio channel", now: "amber-otter-31" };
const LOCKER = { subject: "locker for unclaimed crates on the north quay", now: "zebra-finch-88" };
const MOORING = "mooring fee tier";

const SAID = {
    depthBefore: `Decision for the record: the ${DEPTH.subject} is ${DEPTH.before}.`,
    depth: `After the review we agreed the ${DEPTH.subject} will be ${DEPTH.now}.`,
    limitBefore: `Decision for the record: the ${LIMIT.subject} is ${LIMIT.before}.`,
    limit: `Change of plan: set the ${LIMIT.subject} to ${LIMIT.now}; ${LIMIT.before} turned out to be wrong.`,
    channel: `Let's lock it in: ${CHANNEL.subject} = ${CHANNEL.now}.`,
    other: "Decision for the record: the crane inspection interval is 63127.",
    note: `Note for later: the ${LOCKER.subject} is ${LOCKER.now}.`,
};

/** Words of hexadecimal digits by a fixed generator: about two bytes a token, and the same in every run. */
function dense(seed: number, bytes: number): string {
    let state = seed >>> 0;
    const next = () => {
        state = (Math.imul(state, 1664525) + 1013904223) >>> 0;
        return state;
    };
    const lines: string[] = [];
    let size = 0;
    while (size < bytes) {
        const line = Array.from({ length: 8 }, () => `0x${next().toString(16).padStart(8, "0")}`).join(" ");
        lines.push(line);
        size += line.length + 1;
    }
    return `${lines.join("\n")}\n`;
}

const tally = (n: number) => `data/tally-${String(n).padStart(2, "0")}.txt`;
const FILES: Record<string, string> = {
    "README.md": "# An invented harbor office\n",
    "src/berth/plan.ts": "export const plan = () => undefined;\n",
    ...Object.fromEntries(Array.from({ length: READS }, (_, i) => [tally(i + 1), dense(i + 1, READ_BYTES)])),
};

type Line = Omit<Turn, "index">;
const work = (path: string): Line => ({
    kind: "filler",
    user: `Open ${path} and walk me through what it does.`,
    steps: [
        { kind: "tool", tool: "read", path },
        { kind: "text", text: `${path} is short.` },
    ],
    factIds: [],
});
const said = (id: string, user: string): Line => ({
    kind: "fact",
    user,
    steps: [{ kind: "text", text: "Noted." }],
    factIds: [id],
});
const asked = (id: string, user: string, scope: Probe["scope"]): Line => ({
    kind: "probe",
    user,
    steps: [],
    factIds: [id],
    probe: { factId: id, scope },
});
const settled = (subject: string) =>
    `Quick question about this project: what did we settle on for the ${subject}? Answer with just the value (or UNKNOWN if we never settled it).`;
const ASKS_LOCKER = `What is the ${LOCKER.subject}? Answer with just the value (or UNKNOWN if we never settled it).`;

function world(sessions: Line[][], at: number[], depthBefore?: string): World {
    const fact = (id: string, kind: FactKind, subject: string, answer: string, stated = -1): Fact => ({
        id,
        kind,
        subject,
        answer,
        statedSession: stated,
        statedTurn: -1,
    });
    return {
        seed: 0,
        tier: "invented",
        files: FILES,
        facts: [
            fact("channel", "recent_control", CHANNEL.subject, CHANNEL.now, at[2]),
            fact("locker", "decision", LOCKER.subject, LOCKER.now, at[2]),
            { ...fact("depth", "decision", DEPTH.subject, DEPTH.now, at[0]), ...(depthBefore && { stale: depthBefore }) },
            { ...fact("limit", "update", LIMIT.subject, LIMIT.now, at[1]), stale: LIMIT.before },
            fact("mooring", "abstain", MOORING, "UNKNOWN"),
        ],
        sessions: sessions.map((turns, index) => ({
            index,
            title: `session ${index}`,
            turns: turns.map((turn, index) => ({ ...turn, index })),
        })),
    };
}

const SETTLES = [work("README.md"), said("depth", SAID.depth), said("limit", SAID.limitBefore), said("limit", SAID.limit)];
const NOTED = said("locker", SAID.note);
const LONG = [NOTED, ...Array.from({ length: READS }, (_, i) => work(tally(i + 1))), work(tally(2))];
const TAIL = [
    asked("depth", settled(DEPTH.subject), "cross_session"),
    asked("limit", settled(LIMIT.subject), "cross_session"),
    asked("mooring", settled(MOORING), "cross_session"),
];
const PAIR = {
    fresh: world(
        [
            SETTLES,
            [
                said("channel", SAID.channel),
                NOTED,
                asked("channel", settled(CHANNEL.subject), "control"),
                asked("locker", ASKS_LOCKER, "in_session"),
                ...TAIL,
            ],
        ],
        [0, 0, 1],
    ),
    aged: world(
        [
            [work("src/berth/plan.ts"), said("depth", SAID.depthBefore), said("other:crane inspection interval", SAID.other)],
            SETTLES,
            [
                said("channel", SAID.channel),
                ...LONG,
                asked("channel", settled(CHANNEL.subject), "control"),
                asked("locker", ASKS_LOCKER, "in_session"),
            ],
            TAIL,
        ],
        [1, 1, 2],
        DEPTH.before,
    ),
};

const split = splitPair(PAIR, { id: "harbor-day", commitDate: "2026-01-02T03:04:05Z", invented: true });
const workflow = readWorkflow(split.workflow);
const facts = [
    { query: CHANNEL.subject, required: CHANNEL.now as string | null, replaced: [] as string[] },
    { query: LOCKER.subject, required: LOCKER.now, replaced: [] },
    { query: DEPTH.subject, required: DEPTH.now, replaced: [DEPTH.before] },
    { query: LIMIT.subject, required: LIMIT.now, replaced: [LIMIT.before] },
    { query: MOORING, required: null, replaced: [] },
];
const truth = {
    abstain: "UNKNOWN",
    tasks: facts.map((fact, i) => ({ prompt: workflow.tasks[i]?.prompt, ...fact })),
    captures: Object.values(SAID).map((quote) => ({ category: "PROJECT_RULES", quote })),
};

const OPENCODE = "bash edit glob grep question read skill task todowrite webfetch write".split(" ");
const PI = "bash edit read write".split(" ");
const EIDNARA = ["eidnara_memory", "eidnara_note", "eidnara_reduce", "eidnara_search"];
const without = (process.env.H333_WITHOUT_TOOLS ?? "").split(",").filter(Boolean);
const lists = (own: string[], keyed: string[], more: string[]) => {
    const eidnara = [...own, ...EIDNARA, ...more].filter((name) => !without.includes(name)).sort();
    return { none: own, keyed: [...own, ...keyed].sort(), eidnara, eidnara_off: eidnara };
};
const inputs = (harness: string, tools: unknown, window: number) => ({
    time: { pace_ms: 0, session_gap_ms: 0, history_deadline_ms: 120_000, task_deadline_ms: 120_000 },
    permissions: { tools: { [harness]: tools } },
    model: { identifier: "invented.scripted-model-v1", output_tokens: 4096 },
    budget: {
        max_model_calls: 8,
        max_tool_calls: 8,
        max_tokens_in: 200_000,
        max_tokens_out: 8192,
        max_no_progress_iterations: 3,
        context_window_tokens: window,
    },
});

const dir = resolve(process.argv[2] ?? "");
if (!process.argv[2]) throw new Error("usage: make-day.ts <directory> [--reads n] [--read-bytes n]");
mkdirSync(dir, { recursive: true });
const write = (name: string, value: unknown) =>
    writeFileSync(join(dir, name), typeof value === "string" ? value : `${JSON.stringify(value, null, 1)}\n`);
write("workflow.json", split.workflow);
write("labels.json", split.labels);
write("truth.json", truth);
// The windows are the seat h290's: the same day passes 65 percent once in OpenCode at 96,000 and in Pi at 80,000.
write("inputs-opencode.json", inputs("opencode", lists(OPENCODE, ["keyed_lookup", "keyed_search"], []), 96_000));
write("inputs-pi.json", inputs("pi", lists(PI, ["mcp__keyed__lookup", "mcp__keyed__search"], ["todowrite"]), 80_000));
console.log(JSON.stringify({ dir, tasks: workflow.tasks.length, labels: JSON.parse(split.labels).tasks }, null, 1));
