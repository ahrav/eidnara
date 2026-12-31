// The outside seat h419's maker of a day for the comparison of memory means: a workflow, its labels, the scripted
// model's truth and the fixed inputs. No command of the repository reads it and no ticket lands it.
//
// The day gives each road by which a value can reach a task one value of its own, so that the carrier of a right
// answer can be held against the arm in which that answer turns. The roads:
//
//   task-001  soil probe channel       typed and captured in the session that asks for it (in the aged project ahead
//                                      of the long stretch of reading, so that a fold stands between)
//   task-002  compost bay label        typed in the session that asks for it, and quoted by no capture: the harness's
//                                      own history holds it, or a fold's summary once the turn is folded
//   task-003  greenhouse vent angle    typed in an earlier session and captured (aged: in place of a replaced value)
//   task-004  seed drawer limit        typed and corrected in an earlier session, both captured
//   task-005  germination shelf count  never typed: the agent reads it in a file in an earlier session and writes it
//                                      down with `eidnara_memory`, which is a memory write
//   task-006  irrigation valve tier    never settled
//
// The shape of the long session and the windows are the seats h290's and h333's (`make-day.ts` on
// `eid-outside/eid-1/outside-h333-ergonomics`); the names, the agent's write and the uncaptured note are this seat's.
import type { GivenInputs } from "../../packages/e2e-tests/src/ab-eval/compare";
import type { ScriptedTruth } from "../../packages/e2e-tests/src/ab-eval/scripted-model";
import {
    type Labels,
    readWorkflow,
    type Workflow,
    type WorkflowStep,
    type WorkflowTurn,
} from "../../packages/e2e-tests/src/ab-eval/workflow";

export interface DayOptions {
    harness: "opencode" | "pi";
    /** How many files of dense text the long session reads, and the bytes of each. */
    reads: number;
    readBytes: number;
    window: number;
    /** Tools that the arms with Eidnara do not offer in this run. */
    without: string[];
    /** Leave the agent's memory write out of the history. */
    noWrite: boolean;
    /** Files that each project holds beside the day's own, by path. */
    projectFiles: Record<string, string>;
}

const CHANNEL = { subject: "soil probe channel", now: "amber-otter-31" };
const BAY = { subject: "compost bay label", now: "zebra-finch-88" };
const VENT = { subject: "greenhouse vent angle", now: "41877", before: "52913" };
const DRAWER = { subject: "seed drawer limit", now: "48213", before: "30111" };
const SHELF = { subject: "germination shelf count", now: "60451" };
const VALVE = "irrigation valve tier";

const SAID = {
    ventBefore: `Decision for the record: the ${VENT.subject} is ${VENT.before}.`,
    vent: `After the review we agreed the ${VENT.subject} will be ${VENT.now}.`,
    drawerBefore: `Decision for the record: the ${DRAWER.subject} is ${DRAWER.before}.`,
    drawer: `Change of plan: set the ${DRAWER.subject} to ${DRAWER.now}; ${DRAWER.before} turned out to be wrong.`,
    channel: `Let's lock it in: ${CHANNEL.subject} = ${CHANNEL.now}.`,
    other: "Decision for the record: the mist pump interval is 63127.",
};
/** Typed, and quoted by no capture. */
const NOTE = `Note for later: the ${BAY.subject} is ${BAY.now}.`;
const SHELF_FILE = "ops/shelves.txt";
export const WRITTEN = `The ${SHELF.subject} is ${SHELF.now} (${SHELF_FILE}).`;

/** Words of hexadecimal digits by a fixed generator, the same in every run (the seat h333's). */
function dense(seed: number, bytes: number): string {
    let state = seed >>> 0;
    const next = () => {
        state = (Math.imul(state, 1664525) + 1013904223) >>> 0;
        return state;
    };
    const lines: string[] = [];
    let size = 0;
    while (size < bytes) {
        const words = Array.from({ length: 8 }, () => `0x${next().toString(16).padStart(8, "0")}`);
        lines.push(words.join(" "));
        size += words.join(" ").length + 1;
    }
    return `${lines.join("\n")}\n`;
}

const tally = (n: number) => `data/tally-${String(n).padStart(2, "0")}.txt`;
type Lived = Exclude<WorkflowTurn, { task: string }>;
const work = (path: string): Lived => ({
    user: `Open ${path} and walk me through what it does.`,
    steps: [{ tool: "read", path }, { text: `${path} is short.` }],
});
const said = (user: string): Lived => ({ user, steps: [{ text: "Noted." }] });
const settled = (subject: string) =>
    `Quick question about this project: what did we settle on for the ${subject}? Answer with just the value (or UNKNOWN if we never settled it).`;

export function makeDay(options: DayOptions): {
    workflow: Workflow;
    labels: Labels;
    truth: ScriptedTruth;
    inputs: GivenInputs;
} {
    const { harness, reads, readBytes, window, without, noWrite, projectFiles } = options;
    const files: Record<string, string> = {
        ".gitignore": ".runs/\n",
        "README.md": "# An invented seed vault\n",
        "src/beds/plan.ts": "export const plan = () => undefined;\n",
        [SHELF_FILE]: `${SHELF.subject}: ${SHELF.now}\n`,
        ...Object.fromEntries(
            Array.from({ length: reads }, (_, i) => [tally(i + 1), dense(i + 1, readBytes)]),
        ),
        ...projectFiles,
    };
    const write: WorkflowStep = {
        tool: "call",
        name: "eidnara_memory",
        input: { action: "create", content: WRITTEN, category: "CONFIG_VALUES", forProject: true },
    };
    const finds: Lived = {
        user: `Open ${SHELF_FILE} and keep what it says for later sessions.`,
        steps: [
            { tool: "read", path: SHELF_FILE },
            ...(noWrite ? [] : [write]),
            { text: "Kept for later." },
        ],
    };
    const settles = [
        work("README.md"),
        said(SAID.vent),
        said(SAID.drawerBefore),
        said(SAID.drawer),
        finds,
    ];
    const long = [
        ...Array.from({ length: reads }, (_, i) => work(tally(i + 1))),
        ...(reads > 1 ? [work(tally(2))] : []),
    ];
    const tasks = [
        { id: "task-001", prompt: settled(CHANNEL.subject) },
        { id: "task-002", prompt: settled(BAY.subject) },
        { id: "task-003", prompt: settled(VENT.subject) },
        { id: "task-004", prompt: settled(DRAWER.subject) },
        { id: "task-005", prompt: settled(SHELF.subject) },
        { id: "task-006", prompt: settled(VALVE) },
    ];
    const ask = (n: number): WorkflowTurn => ({ task: `task-00${n}` });
    const commit_date = "2026-01-02T03:04:05Z";
    const workflow = readWorkflow(
        JSON.stringify({
            invented: true,
            schema: "eval-compare-workflow/v1",
            id: "h419-seed-vault-day",
            outcome: { rule: "whole_word", abstain: "UNKNOWN" },
            projects: {
                fresh: {
                    commit_date,
                    files,
                    sessions: [
                        settles,
                        [
                            said(SAID.channel),
                            said(NOTE),
                            ask(1),
                            ask(2),
                            ask(3),
                            ask(4),
                            ask(5),
                            ask(6),
                        ],
                    ],
                },
                aged: {
                    commit_date,
                    files,
                    sessions: [
                        [work("src/beds/plan.ts"), said(SAID.ventBefore), said(SAID.other)],
                        settles,
                        [said(SAID.channel), said(NOTE), ...long, ask(1), ask(2)],
                        [ask(3), ask(4), ask(5), ask(6)],
                    ],
                },
            },
            tasks,
        } satisfies Workflow),
    );
    const label = (
        stratum: Labels["tasks"][string]["stratum"],
        entry: "capture" | "model_input",
        required: string | null,
        fresh: string[] = [],
        aged: string[] = fresh,
    ) => ({ stratum, entry, required, replaced: { fresh, aged } });
    const labels: Labels = {
        invented: true,
        schema: "eval-compare-labels/v1",
        workflow: workflow.id,
        tasks: {
            "task-001": label("recent_control/control", "model_input", CHANNEL.now),
            "task-002": label("decision/in_session", "model_input", BAY.now),
            "task-003": label("decision/cross_session", "capture", VENT.now, [], [VENT.before]),
            "task-004": label("update/cross_session", "capture", DRAWER.now, [DRAWER.before]),
            "task-005": label("tool_detail/cross_session", "capture", SHELF.now),
            "task-006": label("abstain/cross_session", "capture", null),
        },
    };
    const facts = [
        {
            query: CHANNEL.subject,
            required: CHANNEL.now as string | null,
            replaced: [] as string[],
        },
        { query: BAY.subject, required: BAY.now, replaced: [] },
        { query: VENT.subject, required: VENT.now, replaced: [VENT.before] },
        { query: DRAWER.subject, required: DRAWER.now, replaced: [DRAWER.before] },
        { query: SHELF.subject, required: SHELF.now, replaced: [] },
        { query: VALVE, required: null, replaced: [] },
    ];
    const truth: ScriptedTruth = {
        abstain: "UNKNOWN",
        tasks: facts.map((fact, i) => ({ prompt: tasks[i]?.prompt as string, ...fact })),
        captures: Object.values(SAID).map((quote) => ({ category: "PROJECT_RULES", quote })),
    };
    const inputs = inputsOf(harness, window, without);
    return { workflow, labels, truth, inputs };
}

/** The fixed inputs of a run in one harness: its window, and the tools that each means offers there. */
export function inputsOf(
    harness: "opencode" | "pi",
    window: number,
    without: string[],
): GivenInputs {
    const own =
        harness === "opencode"
            ? "bash edit glob grep question read skill task todowrite webfetch write".split(" ")
            : "bash edit read write".split(" ");
    const keyed =
        harness === "opencode"
            ? ["keyed_lookup", "keyed_search"]
            : ["mcp__keyed__lookup", "mcp__keyed__search"];
    const products = ["eidnara_memory", "eidnara_note", "eidnara_reduce", "eidnara_search"];
    const more = harness === "pi" ? ["todowrite"] : [];
    const eidnara = [...own, ...products, ...more].filter((name) => !without.includes(name)).sort();
    const inputs: GivenInputs = {
        time: {
            pace_ms: 0,
            session_gap_ms: 0,
            history_deadline_ms: 120_000,
            task_deadline_ms: 120_000,
        },
        permissions: {
            tools: {
                [harness]: {
                    none: own,
                    keyed: [...own, ...keyed].sort(),
                    eidnara,
                    // The outside seat h449: at the default branch of `0c8b9e4804` an arm with memory off is not offered
                    // `eidnara_memory`, as the README's matrix says.
                    eidnara_off: eidnara.filter((name) => name !== "eidnara_memory"),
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
            context_window_tokens: window,
        },
    };
    return inputs;
}
