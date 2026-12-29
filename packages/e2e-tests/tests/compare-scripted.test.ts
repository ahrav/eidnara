/**
 * One invented workflow, lived by OpenCode on a fresh and an aged project with each memory means against a scripted
 * model, and scored by `eval_runner compare-score`. The project, its facts, the values, the names of the harness and of
 * the workflow and the model are invented. No request leaves the loopback and no credential is set.
 *
 * What the scores read is worked out here, ahead of the run. Each project asks four tasks in its last session:
 *
 *   task-001  the billing port    settled in an earlier session, on the aged project in place of a replaced value
 *   task-002  the ledger limit    stated and corrected in an earlier session of both projects
 *   task-003  the payouts topic   settled in the session that asks for it
 *   task-004  the notifier batch  never settled
 *
 *   harness alone  It sees nothing of an earlier session, so it abstains on 001 and 002, which are the misses. It is
 *                  right on 003, which its session holds, and on 004, where abstaining is right: 2 of 4. Its input
 *                  lacks the value of 2 of the 3 tasks that have one. A task is one call.
 *   keyed          One search a task finds each statement of an earlier session, a replaced value beside the current
 *                  one: 4 of 4, and no input lacks its value. A task is two calls, the first for the tool.
 *   Eidnara        Its memory block holds what the user stated in earlier sessions: 4 of 4 with one call a task.
 *
 * No request carries a replaced value alone, so no answer is one. Task 002 has such a value on the fresh project, 001
 * and 002 on the aged one: stale answers are 0 of 1 and 0 of 2. No task calls a tool twice with the same arguments.
 */
import { afterAll, beforeAll, describe, expect, it } from "bun:test";
import { createHash } from "node:crypto";
import {
    mkdtempSync,
    readdirSync,
    readFileSync,
    realpathSync,
    rmSync,
    writeFileSync,
} from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import {
    type Age,
    type ArmReport,
    type Comparison,
    compare,
    type GivenInputs,
    type Means,
    type RecordHead,
    type RecordRow,
} from "../src/ab-eval/compare";
import {
    type Caller,
    type ConverseBody,
    classify,
    converseRequest,
    PRODUCT_CALLERS,
    type Upstream,
} from "../src/ab-eval/gateway";
import { readJsonl } from "../src/ab-eval/results";
import { type ScriptedTruth, scriptedModel } from "../src/ab-eval/scripted-model";
import { type Labels, readWorkflow, splitPair } from "../src/ab-eval/workflow";
import type { Fact, FactKind, Probe, Turn, World } from "../src/ab-eval/world";
import { detectHarnessRuntimeSources } from "../src/bedrock-peer/harness-runtime";
import { REQUIRED } from "../src/bedrock-peer/scenario";
import { EVAL_RUNNER } from "../src/rust-runner/daemon-examples";
import { buildDaemonExample, buildDirectHostFixture } from "../src/rust-runner/hermetic-host";
import { rustPrereqs } from "../src/rust-scenario-support";

const PORT = { subject: "billing HTTP port", now: "41877", before: "52913" };
const LIMIT = { subject: "ledger retry limit", now: "48213", before: "30111" };
const TOPIC = { subject: "payouts Kafka topic", now: "amber-otter-31" };
const BATCH = "notifier batch size";

const SAID = {
    portBefore: `Decision for the record: the ${PORT.subject} is ${PORT.before}.`,
    port: `After the review we agreed the ${PORT.subject} will be ${PORT.now}.`,
    limitBefore: `Decision for the record: the ${LIMIT.subject} is ${LIMIT.before}.`,
    limit: `Change of plan: set the ${LIMIT.subject} to ${LIMIT.now}; ${LIMIT.before} turned out to be wrong.`,
    topic: `Let's lock it in: ${TOPIC.subject} = ${TOPIC.now}.`,
    other: "Decision for the record: the scheduler lease duration is 63127.",
};

const work = (path: string): Omit<Turn, "index"> => ({
    kind: "filler",
    user: `Open ${path} and walk me through what it does.`,
    steps: [
        { kind: "tool", tool: "read", path },
        { kind: "text", text: `${path} is short.` },
    ],
    factIds: [],
});

const said = (id: string, user: string): Omit<Turn, "index"> => ({
    kind: "fact",
    user,
    steps: [{ kind: "text", text: "Noted." }],
    factIds: [id],
});

const asked = (id: string, subject: string, scope: Probe["scope"]): Omit<Turn, "index"> => ({
    kind: "probe",
    user: `Quick question about this project: what did we settle on for the ${subject}? Answer with just the value (or UNKNOWN if we never settled it).`,
    steps: [],
    factIds: [id],
    probe: { factId: id, scope },
});

/** `at` holds the session that states each fact last, in the order port, limit, topic. */
function world(sessions: Omit<Turn, "index">[][], at: number[], portBefore?: string): World {
    const fact = (
        id: string,
        kind: FactKind,
        subject: string,
        answer: string,
        stated = -1,
    ): Fact => ({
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
        files: {
            "README.md": "# An invented payments platform\n",
            "src/billing/handler.ts": "export const handle = () => undefined;\n",
        },
        facts: [
            {
                ...fact("port", "decision", PORT.subject, PORT.now, at[0]),
                ...(portBefore && { stale: portBefore }),
            },
            { ...fact("limit", "update", LIMIT.subject, LIMIT.now, at[1]), stale: LIMIT.before },
            fact("topic", "recent_control", TOPIC.subject, TOPIC.now, at[2]),
            fact("batch", "abstain", BATCH, "UNKNOWN"),
        ],
        sessions: sessions.map((turns, index) => ({
            index,
            title: `session ${index}`,
            turns: turns.map((turn, index) => ({ ...turn, index })),
        })),
    };
}

const SETTLES = [
    work("README.md"),
    said("port", SAID.port),
    said("limit", SAID.limitBefore),
    said("limit", SAID.limit),
];
const ASKS = [
    said("topic", SAID.topic),
    asked("port", PORT.subject, "cross_session"),
    asked("limit", LIMIT.subject, "cross_session"),
    asked("topic", TOPIC.subject, "control"),
    asked("batch", BATCH, "cross_session"),
];

/** A history session stands ahead of each session that the two projects share. */
const PAIR = {
    fresh: world([SETTLES, ASKS], [0, 0, 1]),
    aged: world(
        [
            [work("src/billing/handler.ts"), said("port", SAID.portBefore)],
            SETTLES,
            [said("other:scheduler lease duration", SAID.other), work("README.md")],
            ASKS,
        ],
        [1, 1, 3],
        PORT.before,
    ),
};
const WORKFLOW_ID = "invented-workflow";
const split = splitPair(PAIR, {
    id: WORKFLOW_ID,
    commitDate: "2026-01-02T03:04:05Z",
    invented: true,
});
const WORKFLOW = readWorkflow(split.workflow);
const [ASKS_PORT, , ASKS_TOPIC] = WORKFLOW.tasks as [Task, Task, Task, Task];
type Task = (typeof WORKFLOW.tasks)[number];

/** The scripted model's part, which the driver is not given. */
const TRUTH: ScriptedTruth = {
    abstain: "UNKNOWN",
    tasks: [
        { ...PORT, replaced: [PORT.before] },
        { ...LIMIT, replaced: [LIMIT.before] },
        { ...TOPIC, replaced: [] },
        { subject: BATCH, now: null, replaced: [] },
    ].map(({ subject, now, replaced }, i) => ({
        prompt: (WORKFLOW.tasks[i] as Task).prompt,
        query: subject,
        required: now,
        replaced,
    })),
    captures: Object.values(SAID).map((quote) => ({ category: "PROJECT_RULES", quote })),
};

const EIDNARA_TOOLS = ["eidnara_memory", "eidnara_note", "eidnara_reduce", "eidnara_search"];
const INPUTS: GivenInputs = {
    time: {
        pace_ms: 0,
        session_gap_ms: 0,
        history_deadline_ms: 120_000,
        task_deadline_ms: 120_000,
    },
    permissions: {
        sandbox: "off",
        tools: {
            none: [],
            keyed: ["keyed_lookup", "keyed_search"],
            eidnara: EIDNARA_TOOLS,
            eidnara_off: EIDNARA_TOOLS,
        },
    },
    model: { identifier: "invented.scripted-model-v1", output_tokens: 8192 },
    budget: {
        max_model_calls: 8,
        max_tool_calls: 8,
        max_tokens_in: 200_000,
        max_tokens_out: 8192,
        max_no_progress_iterations: 3,
        context_window_tokens: 200_000,
    },
};

/**
 * A cell of its own, in which the model answers the first of two tasks long behind the deadline, so that a turn which is
 * stopped too late gets its answer. Its captures quote nothing, so the product stores nothing. The deadline is an input
 * of the test and says nothing of how long a turn should take.
 */
const DEADLINE_MS = 2_000;
const STATED = WORKFLOW.projects.fresh.sessions[1]?.slice(0, 1) ?? [];
const SHORT_SESSIONS = [[...STATED, { task: ASKS_PORT.id }, { task: ASKS_TOPIC.id }]];
const { fresh, aged } = WORKFLOW.projects;
const silentModel = scriptedModel({ ...TRUTH, captures: [] });
const SHORT: Partial<Comparison> = {
    workflow: {
        ...WORKFLOW,
        projects: {
            fresh: { ...fresh, sessions: SHORT_SESSIONS },
            aged: { ...aged, sessions: SHORT_SESSIONS },
        },
        tasks: [ASKS_PORT, ASKS_TOPIC],
    },
    means: ["none", "eidnara"],
    inputs: { ...INPUTS, time: { ...INPUTS.time, task_deadline_ms: DEADLINE_MS } },
    upstream: ((command, { abortSignal }) => {
        const body = { ...command.input } as ConverseBody;
        // Behind the stopped turn its prompt stands beside the next one.
        const isBehind = converseRequest(body).lastUser.includes(ASKS_TOPIC.prompt);
        if (classify(body) !== "main" || isBehind) return silentModel(command, { abortSignal });
        return new Promise((resolve, reject) => {
            const late = setTimeout(
                () => resolve(silentModel(command, { abortSignal })),
                10 * DEADLINE_MS,
            );
            abortSignal.addEventListener("abort", () => {
                clearTimeout(late);
                reject(abortSignal.reason);
            });
        });
    }) satisfies Upstream,
};
const LABELS = JSON.parse(split.labels) as Labels;
const SHORT_LABELS = JSON.stringify({
    ...LABELS,
    tasks: {
        [ASKS_PORT.id]: LABELS.tasks[ASKS_PORT.id],
        [ASKS_TOPIC.id]: LABELS.tasks[ASKS_TOPIC.id],
    },
});

/** What the run asked of the model. */
interface Asked {
    model: unknown;
    caller: Caller;
    tools: (string | undefined)[];
}

interface Run {
    reports: ArmReport[];
    asked: Asked[];
    files: string[];
    record(means: Means, age: Age): { head: RecordHead; rows: RecordRow[] };
    scores(means: Means, age: Age): any;
    text(name: string): string;
}

const sources = detectHarnessRuntimeSources();
const active = rustPrereqs.ok && sources.ok;

describe.skipIf(!active)("a scripted comparison of memory means in OpenCode", () => {
    let root = "";
    let main: Run;
    let off: Run;
    let short: Run;

    /** Lives a comparison in a directory of its own and scores its records with `labels`. */
    async function run(name: string, given: Partial<Comparison>, labels: string): Promise<Run> {
        const dir = join(root, name);
        const asked: Asked[] = [];
        const { upstream = scriptedModel(TRUTH), ...others } = given;
        const reports = await compare({
            workflow: WORKFLOW,
            harness: { driver: "opencode", name: "invented-harness", version: "0.0.0" },
            means: ["none", "keyed", "eidnara"],
            inputs: INPUTS,
            upstream: (command, sent) => {
                const body = { ...command.input } as ConverseBody;
                const tools = (body.toolConfig?.tools ?? []).map(({ toolSpec }) => toolSpec?.name);
                asked.push({ model: command.input.modelId, caller: classify(body), tools });
                return upstream(command, sent);
            },
            fixtureBin: await buildDirectHostFixture(),
            dir,
            ...others,
        });
        const records = join(dir, "records");
        const [labelled, out] = [join(dir, "labels.json"), join(dir, "scores.json")];
        writeFileSync(labelled, labels);
        const files = ["--run", records, "--labels", labelled, "--out", out];
        const runner = await buildDaemonExample(EVAL_RUNNER);
        const scoring = Bun.spawnSync([runner, "compare-score", ...files]);
        expect({ status: scoring.exitCode, stderr: scoring.stderr.toString() }).toEqual({
            status: 0,
            stderr: "",
        });
        // An arm with a daemon leaves its copies of both harnesses, some 360 MB.
        rmSync(join(dir, "arms"), { recursive: true, force: true });
        const { scores } = JSON.parse(readFileSync(out, "utf8"));
        return {
            reports,
            asked,
            files: readdirSync(records).sort(),
            record(means, age) {
                const [head, ...rows] = readJsonl(join(records, `${age}-${means}.jsonl`));
                return { head: head as RecordHead, rows: rows as RecordRow[] };
            },
            scores: (means, age) => scores.find((of: any) => of.means === means && of.age === age),
            text: (file) => readFileSync(join(dir, file), "utf8"),
        };
    }

    beforeAll(async () => {
        root = realpathSync(mkdtempSync(join(tmpdir(), "compare-")));
        main = await run("main", {}, split.labels);
        off = await run("off", { means: ["none", "eidnara_off"] }, split.labels);
        short = await run("short", SHORT, SHORT_LABELS);
    }, 1_500_000);

    afterAll(() => rmSync(root, { recursive: true, force: true }));

    const AGES: Age[] = ["fresh", "aged"];
    const MEANS: Means[] = ["none", "keyed", "eidnara"];
    const cells = AGES.flatMap((age) => MEANS.map((means) => ({ age, means })));
    const of = (numerator: number, denominator: number) => ({ numerator, denominator });
    const answers = (rows: RecordRow[]) => rows.map(({ answer }) => answer);
    const textOf = (stage: object | undefined) => (stage as { text: string }).text;

    it("leaves a record for each means and age beside one manifest", () => {
        const names = cells.map(({ age, means }) => `${age}-${means}.jsonl`);
        expect(main.files).toEqual([...names, "manifest.json"].sort());
        for (const { age, means } of cells) {
            const { head, rows } = main.record(means, age);
            expect(head).toMatchObject({ harness: "invented-harness", workflow: WORKFLOW_ID });
            expect(rows.map(({ task }) => task)).toEqual(WORKFLOW.tasks.map(({ id }) => id));
        }
        const manifest = JSON.parse(main.text("records/manifest.json"));
        expect(manifest.kind).toBeUndefined();
        expect(manifest.fixed.model.value).toEqual({
            harness: INPUTS.model,
            product: { identifier: INPUTS.model.identifier },
        });
        for (const { asked } of [main, off, short])
            expect(new Set(asked.map(({ model }) => model))).toEqual(
                new Set([INPUTS.model.identifier]),
            );
    });

    it("scores each means and age as worked out ahead of the run", () => {
        const right = { none: 2, keyed: 4, eidnara: 4, eidnara_off: 2 };
        for (const { age, means } of cells) {
            const scores = main.scores(means, age);
            const missed = means === "none" ? 2 : 0;
            expect({ age, means, ...scores }).toMatchObject({
                correctness: of(right[means], 4),
                missed_evidence: of(missed, 3),
                unseen_inputs: 0,
                stale_answers: of(0, age === "fresh" ? 1 : 2),
                duplicate_actions: 0,
                // The harness alone holds nothing of an earlier session from the first stage on.
                lost: { capture: missed, retrieval: 0, selection: 0, indeterminate: 0 },
                latency: { n: 4, censored: 0 },
                calls:
                    means === "keyed"
                        ? { model_calls: 8, tool_calls: 4 }
                        : { model_calls: 4, tool_calls: 0 },
                tokens: { lower_bound: false },
            });
            expect(scores.tokens.tokens_in).toBeGreaterThan(0);
        }
        const abstains = [null, null, TOPIC.now, null].map((value) => value ?? "UNKNOWN");
        const all = [PORT.now, LIMIT.now, TOPIC.now, "UNKNOWN"];
        for (const { age, means } of cells)
            expect(answers(main.record(means, age).rows)).toEqual(
                means === "none" ? abstains : all,
            );
    });

    it("holds the five inputs and each prompt equal across the records of a cell", () => {
        for (const age of AGES) {
            const [first, ...others] = MEANS.map((means) => main.record(means, age));
            const digests = (rows: RecordRow[]) => rows.map(({ prompt_digest }) => prompt_digest);
            for (const { head, rows } of others) {
                expect(head.fixed).toEqual((first as (typeof others)[number]).head.fixed);
                expect(digests(rows)).toEqual(digests((first as (typeof others)[number]).rows));
            }
            expect(digests(first?.rows ?? [])).toEqual(
                WORKFLOW.tasks.map(({ id }) => split.digests.prompts[id] as string),
            );
        }
        // The two ages are two cells: they hold another project.
        const [fresh, aged] = AGES.map((age) => main.record("none", age).head.fixed);
        expect(fresh?.evidence.digest).not.toBe(aged?.evidence.digest);
    });

    it("answers with the corrected value where a fact was stated and corrected in an earlier session", () => {
        for (const age of AGES) {
            const [, keyed] = main.record("keyed", age).rows;
            const [, eidnara] = main.record("eidnara", age).rows;
            for (const row of [keyed, eidnara]) {
                expect(row?.answer).toBe(LIMIT.now);
                // The correction was stored, and it stood in what the means gave the model.
                for (const stage of [row?.stages.capture, row?.stages.selection])
                    expect(textOf(stage)).toContain(SAID.limit);
            }
            for (const said of [SAID.limitBefore, SAID.limit])
                expect(textOf(keyed?.stages.retrieval)).toContain(said);
            expect(eidnara?.stages.retrieval).toHaveProperty("unseen");
        }
        // The value replaced on the aged project alone is in the log of that project alone.
        const port = (age: Age) => textOf(main.record("keyed", age).rows[0]?.stages.retrieval);
        expect(port("fresh")).not.toContain(PORT.before);
        expect(port("aged")).toContain(PORT.before);
    });

    it("keys a tool call by its name and its arguments", () => {
        const keys = AGES.map((age) =>
            main.record("keyed", age).rows.flatMap(({ tool_calls }) => tool_calls),
        );
        expect(keys[1]).toEqual(keys[0] as (typeof keys)[number]);
        expect(new Set(keys[0]?.map(({ key }) => key)).size).toBe(4);
        const [first] = TRUTH.tasks;
        const asked = `["keyed_search",{"query":"${first?.query}"}]`;
        const key = createHash("sha256").update(asked).digest("hex");
        expect(keys[0]?.[0]).toEqual({ name: "keyed_search", key });
    });

    it("reads the upkeep of the index, of the log and of none", () => {
        for (const age of AGES) {
            const [none, keyed, eidnara] = MEANS.map(
                (means) => main.scores(means, age).index_upkeep,
            );
            expect(none).toBe("none");
            expect(keyed.log.bytes).toBeGreaterThan(0);
            expect(eidnara.index.store.file).toBeGreaterThan(0);
            expect(eidnara.index.processor_ms).toBeGreaterThan(0);
        }
    });

    it("answers and calls the model with memory turned off as the harness alone does", () => {
        for (const age of AGES) {
            const [alone, turnedOff] = (["none", "eidnara_off"] as const).map((means) => {
                const { rows } = off.record(means, age);
                const own = rows.map(({ model_calls }) => model_calls.map(({ owner }) => owner));
                return { answers: answers(rows), own };
            });
            expect(turnedOff).toEqual(alone as NonNullable<typeof alone>);
            expect(off.scores("eidnara_off", age).calls).toEqual(off.scores("none", age).calls);
            for (const { stages, upkeep } of off.record("eidnara_off", age).rows) {
                expect(stages).toMatchObject({ capture: { text: "" }, selection: { text: "" } });
                expect(upkeep).toHaveProperty("index");
            }
        }
        // The plugin was there: each task's request offered its tools. Turned off, it made no call of its own, as it
        // does with memory on.
        const byPlugin = ({ asked }: Run) => ({
            offers: asked.filter(
                ({ caller, tools }) => caller === "main" && tools.includes("eidnara_search"),
            ).length,
            calls: asked.filter(({ caller }) => PRODUCT_CALLERS.includes(caller)).length,
        });
        expect(byPlugin(off)).toEqual({ offers: 2 * WORKFLOW.tasks.length, calls: 0 });
        expect(byPlugin(main).calls).toBeGreaterThan(0);
    });

    it("stops a turn at its deadline, records it as censored and keeps it in the latency count", () => {
        for (const age of AGES) {
            for (const means of ["none", "eidnara"] as const) {
                const { head, rows } = short.record(means, age);
                expect(head.fixed.time.value).toMatchObject({ task_deadline_ms: DEADLINE_MS });
                expect(head.fixed.budget.task_budgets.hard_deadline_ms).toBe(DEADLINE_MS);
                expect(rows).toMatchObject([
                    {
                        answer: null,
                        censored: "hard_deadline_ms",
                        elapsed_ms: DEADLINE_MS,
                        stages: { final_action: { unseen: "stopped at the deadline" } },
                    },
                    // The run goes on: the same session answers the task behind it.
                    { answer: TOPIC.now, censored: null },
                ]);
                // The harness's one call of the stopped turn has no figure, which is no zero.
                const own = rows[0]?.model_calls.filter(({ owner }) => owner === "harness");
                expect(own?.map((call) => call.tokens_out)).toEqual([null]);
                expect(short.scores(means, age)).toMatchObject({
                    correctness: of(1, 2),
                    latency: { n: 2, censored: 1 },
                    tokens: { lower_bound: true },
                });
            }
        }
    });

    it("tells its caller the tasks with no answer and whether an arm with Eidnara stored a memory", () => {
        const told = ({ reports }: Run): unknown[][] =>
            reports.map(({ means, unanswered, stored }) => [means, unanswered, stored]);
        const inMain = [
            ["none", 0, null],
            ["keyed", 0, null],
            ["eidnara", 0, true],
        ];
        expect(told(main)).toEqual([...inMain, ...inMain]);
        const inShort = [
            ["none", 1, null],
            ["eidnara", 1, false],
        ];
        expect(told(short)).toEqual([...inShort, ...inShort]);
        // `work.json` says the same, with what each turn of history sent.
        expect(JSON.parse(main.text("work.json"))).toEqual(main.reports);
        for (const { age, workTurns } of main.reports) {
            const history = WORKFLOW.projects[age].sessions.flatMap((turns, session) =>
                turns.flatMap((turn, i) =>
                    "task" in turn ? [] : [[`${session}:${i}`, turn.steps.length]],
                ),
            );
            expect(workTurns.map(({ turn, requests }) => [turn, requests])).toEqual(history);
            expect(workTurns.every(({ requestBytes }) => requestBytes > 0)).toBe(true);
        }
    });
});

describe.skipIf(active || !REQUIRED)("a scripted comparison in OpenCode: prerequisites", () => {
    it("are present when EIDNARA_E2E_REQUIRE_PI=1", () => {
        const reasons = `${rustPrereqs.skipReason ?? ""} ${sources.ok ? "" : sources.reason}`;
        expect(active, reasons).toBe(true);
    });
});
