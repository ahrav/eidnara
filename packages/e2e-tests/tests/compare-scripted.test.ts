/**
 * One invented workflow, lived by OpenCode on a fresh and an aged project with each memory means against a scripted
 * model, and scored by `eval_runner compare-score`. The project, its facts, the values, the names of the harness and of
 * the workflow and the model are invented. No model call leaves the loopback and no credential is set. A host that has no
 * copy of the pinned Pi yet installs one through npm at the first daemon's start, as each file with a daemon does.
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
 *   Eidnara        Its memory block holds what the user stated in earlier sessions: 4 of 4 with one call a task. In the
 *                  last one the model searches first, which is one more call of each kind.
 *
 * No request carries a replaced value alone, so no answer is one. Task 002 has such a value on the fresh project, 001
 * and 002 on the aged one: stale answers are 0 of 1 and 0 of 2. No task calls a tool twice with the same arguments. The
 * tokens of the six cells add up to the usage that the model gave its answers to the agent.
 */
import { afterAll, beforeAll, describe, expect, it, spyOn } from "bun:test";
import { createHash } from "node:crypto";
import {
    chmodSync,
    copyFileSync,
    existsSync,
    mkdirSync,
    mkdtempSync,
    readdirSync,
    readFileSync,
    readlinkSync,
    realpathSync,
    rmSync,
    writeFileSync,
} from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { memoryResultFromRow } from "@eidnara/opencode/tools/eidnara-search/kernel-memory-search";
import { packSearchResults } from "@eidnara/opencode/tools/eidnara-search/render";
import { type Arm, makeArm } from "../src/ab-eval/arms";
import {
    type Age,
    type ArmReport,
    armPlace,
    type Comparison,
    compare,
    type GivenInputs,
    type Means,
    memoryStages,
    type RecordHead,
    type RecordRow,
    recordText,
    armOf as specOf,
} from "../src/ab-eval/compare";
import {
    type Caller,
    type ConverseBody,
    classify,
    converseRequest,
    PRODUCT_CALLERS,
    promptAt,
    requestText,
    turnExchanges,
    type Upstream,
} from "../src/ab-eval/gateway";
import { MEANS as DRIVER_MEANS, parseHarness, readHarness } from "../src/ab-eval/harness-file";
import {
    ASKED,
    HERE,
    INVENTED_PROGRAM,
    WORKFLOW as INVENTED_WORKFLOW,
    inventedFile,
    inventedInputs,
    model,
    PORT as NEW_PORT,
    PROJECT,
    SETTLED,
    turn,
} from "../src/ab-eval/invented-harness";
import { running } from "../src/ab-eval/procs";
import { readJsonl } from "../src/ab-eval/results";
import { type ScriptedTruth, scriptedModel } from "../src/ab-eval/scripted-model";
import { type Labels, readWorkflow, splitPair } from "../src/ab-eval/workflow";
import type { Fact, FactKind, Probe, Turn, World } from "../src/ab-eval/world";
import { textEvents, toolUseEvents } from "../src/bedrock-peer/eventstream";
import { detectHarnessRuntimeSources, ensurePiInstall } from "../src/bedrock-peer/harness-runtime";
import { REQUIRED } from "../src/bedrock-peer/scenario";
import { withVariables } from "../src/installed-release";
import { awaitStore } from "../src/pi-runner/rust-fixture";
import { EVAL_RUNNER } from "../src/rust-runner/daemon-examples";
import {
    buildDaemonExample,
    buildDirectHostFixture,
    HermeticHostStack,
} from "../src/rust-runner/hermetic-host";
import { rustPrereqs } from "../src/rust-scenario-support";
import { hostBinary } from "../src/workspace-command";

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
const [ASKS_PORT, , ASKS_TOPIC, ASKS_BATCH] = WORKFLOW.tasks as [Task, Task, Task, Task];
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

/** The reason beside a `retrieval` that was not seen. */
const NO_ROOM_TOLD = "the daemon gave no answer on the room of a new session's block in 20 asks";

const SEARCH = "eidnara_search";
const ASKED_FOR = `${PORT.subject} zq17`;
async function* searching() {
    const call = toolUseEvents("tooluse_invented", SEARCH, { query: ASKED_FOR });
    for (const [type, member] of call) yield { [type]: member };
    yield { metadata: { usage: { inputTokens: 1, outputTokens: 1, totalTokens: 2 } } };
}
const answering = scriptedModel(TRUTH);
/** The scripted model, but that it searches once ahead of its answer to the last task where the product offers that. */
const mainModel: Upstream = (command, sent) => {
    const body = { ...command.input } as ConverseBody;
    const isLast = converseRequest(body).messages.includes(ASKS_BATCH.prompt);
    const offers = body.toolConfig?.tools?.some(({ toolSpec }) => toolSpec?.name === SEARCH);
    const used = turnExchanges(body.messages ?? [], -1).some(({ name }) => name === SEARCH);
    return classify(body) === "main" && isLast && offers && !used
        ? Promise.resolve({ stream: searching() })
        : answering(command, sent);
};

const OPENCODE_TOOLS =
    "bash edit glob grep question read skill task todowrite webfetch write".split(" ");
const EIDNARA_TOOLS = [
    ...OPENCODE_TOOLS,
    "eidnara_memory",
    "eidnara_note",
    "eidnara_reduce",
    "eidnara_search",
];
/** OpenCode's own file under an invented name. */
const HARNESS = {
    ...readHarness(join(import.meta.dir, "../harnesses/opencode.json")),
    note: "An invented name for OpenCode.",
    name: "invented-harness",
    version: "0.0.0",
};
const INPUTS: GivenInputs = {
    time: {
        pace_ms: 0,
        session_gap_ms: 0,
        history_deadline_ms: 120_000,
        task_deadline_ms: 120_000,
    },
    permissions: {
        tools: {
            [HARNESS.name]: {
                none: OPENCODE_TOOLS,
                keyed: [...OPENCODE_TOOLS, "keyed_lookup", "keyed_search"],
                eidnara: EIDNARA_TOOLS,
                eidnara_off: EIDNARA_TOOLS.filter((tool) => tool !== "eidnara_memory"),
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

/**
 * A cell of its own, in which the model answers the first of two tasks long behind the deadline, so that a turn which is
 * stopped too late gets its answer. A turn of history stands behind them. The captures quote nothing, so the product
 * stores nothing. The deadline is an input of the test and says nothing of how long a turn should take: the second task has
 * to end inside it on a runner that runs two other test files beside this one.
 */
const DEADLINE_MS = 5_000;
const STATED = WORKFLOW.projects.fresh.sessions[1]?.slice(0, 1) ?? [];
const BEHIND = { user: "Thanks, go on.", steps: [{ text: "Going on." }] };
const SHORT_SESSIONS = [[...STATED, { task: ASKS_PORT.id }, { task: ASKS_TOPIC.id }, BEHIND]];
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

/** Two tasks of which each may take one call of the model, the harness's own and the product's together. */
const SPENT: Partial<Comparison> = {
    ...SHORT,
    workflow: {
        ...WORKFLOW,
        projects: {
            fresh: { ...fresh, sessions: [[...STATED, { task: ASKS_TOPIC.id }, BEHIND]] },
            aged: { ...aged, sessions: [[...STATED, { task: ASKS_TOPIC.id }, BEHIND]] },
        },
        tasks: [ASKS_TOPIC],
    },
    inputs: { ...INPUTS, budget: { ...INPUTS.budget, max_model_calls: 1 } },
    upstream: scriptedModel(TRUTH),
};

/** What the run asked of the model. */
interface Asked {
    model: unknown;
    caller: Caller;
    tools: (string | undefined)[];
    maxTokens: unknown;
    /** The texts of the request's user messages. */
    typed: string[];
    /** Each path of the run's directory that the request holds, from that directory on. */
    paths: string[];
    usage?: Record<string, number>;
}

/** `stream`, with its usage written into `call` as it passes. */
async function* tallied(stream: AsyncIterable<any>, call: Asked) {
    for await (const event of stream) {
        if (event.metadata) call.usage = event.metadata.usage;
        yield event;
    }
}

interface Run {
    reports: ArmReport[];
    asked: Asked[];
    files: string[];
    /** How many processes of the run the test saw while an arm asked the model, and those it sees behind the run. */
    alive: number;
    left: string[];
    /** The time of each commit of an arm's project and then each file of its last one: its path and its content. */
    project(means: Means, age: Age): string[];
    record(means: Means, age: Age): { head: RecordHead; rows: RecordRow[] };
    scores(means: Means, age: Age): any;
    text(name: string): string;
}

const fileOf = (means: Means, age: Age) => `${HARNESS.name}-${age}-${means}.jsonl`;
/** The directory of the one harness's arm under `arms/`. */
const placeOf = (means: Means, age: Age) => armPlace(0, `${HARNESS.name}-${age}-${means}`);

const sources = detectHarnessRuntimeSources();
const active = rustPrereqs.ok && sources.ok;

/** The running processes that work in `dir` or name it in their command line, whatever started them. */
function processesIn(dir: string): string[] {
    return readdirSync("/proc")
        .flatMap((entry) => (/^\d+$/.test(entry) ? [Number(entry)] : []))
        .filter(running)
        .flatMap((pid) => {
            try {
                const command = readFileSync(`/proc/${pid}/cmdline`, "utf8").replaceAll("\0", " ");
                const names = `${command}${readlinkSync(`/proc/${pid}/cwd`)}`.includes(dir);
                return names ? [command] : [];
            } catch {
                // It ended between the two reads, or it is another user's.
                return [];
            }
        });
}

/** Scores the records of the run in `dir` with `labels`, by the tree's own step. */
async function scoresOf(dir: string, labels: string): Promise<any[]> {
    const [labelled, out] = [join(dir, "labels.json"), join(dir, "scores.json")];
    writeFileSync(labelled, labels);
    const files = ["--run", join(dir, "records"), "--labels", labelled, "--out", out];
    const runner = await buildDaemonExample(EVAL_RUNNER);
    const scoring = Bun.spawnSync([runner, "compare-score", ...files]);
    expect({ status: scoring.exitCode, stderr: scoring.stderr.toString() }).toEqual({
        status: 0,
        stderr: "",
    });
    return JSON.parse(readFileSync(out, "utf8")).scores;
}

/** The limit of what can build the fixture or the scoring step through cargo first. */
const BUILDING_MS = 1_500_000;

/** Keeps a proxy of the environment from being asked for the loopback too, and returns what sets the names back. */
function loopbackUnproxied(): () => void {
    const before = ["NO_PROXY", "no_proxy"].map((name) => [name, process.env[name]] as const);
    for (const [name, value] of before)
        process.env[name] = [value, "127.0.0.1", "localhost"].filter(Boolean).join();
    return () => {
        for (const [name, value] of before) {
            if (value === undefined) delete process.env[name];
            else process.env[name] = value;
        }
    };
}

describe.skipIf(!active)("a scripted comparison of memory means in OpenCode", () => {
    let root = "";
    let proxied = () => {};
    let main: Run;
    let off: Run;
    let short: Run;

    /** Lives a comparison in a directory of its own and scores its records with `labels`. */
    async function run(name: string, given: Partial<Comparison>, labels: string): Promise<Run> {
        const dir = join(root, name);
        const asked: Asked[] = [];
        let alive = 0;
        const { upstream = scriptedModel(TRUTH), ...others } = given;
        const reports = await compare({
            workflow: WORKFLOW,
            harnesses: [HARNESS],
            means: ["none", "keyed", "eidnara"],
            inputs: INPUTS,
            upstream: async (command, sent) => {
                const body = { ...command.input } as ConverseBody;
                const call: Asked = {
                    model: command.input.modelId,
                    caller: classify(body),
                    tools: (body.toolConfig?.tools ?? []).map(({ toolSpec }) => toolSpec?.name),
                    maxTokens: command.input.inferenceConfig?.maxTokens,
                    typed: (body.messages ?? []).flatMap(({ role, content }) =>
                        content.flatMap(({ text }) =>
                            role === "user" && typeof text === "string" ? [text] : [],
                        ),
                    ),
                    paths: JSON.stringify(command.input)
                        // As the text holds it: a directory's name can hold what JSON escapes.
                        .split(JSON.stringify(dir).slice(1, -1))
                        .slice(1)
                        .map((behind) => /^[\w./-]*/.exec(behind)?.[0] ?? ""),
                };
                asked.push(call);
                if (alive === 0) alive = processesIn(dir).length;
                const { stream } = (await upstream(command, sent)) as {
                    stream: AsyncIterable<any>;
                };
                return { stream: tallied(stream, call) };
            },
            fixtureBin: await buildDirectHostFixture(),
            dir,
            ...others,
        });
        // A process that was told to end gets a moment to do so.
        let left = processesIn(dir);
        for (const end = Date.now() + 5_000; left.length > 0 && Date.now() < end; )
            left = await Bun.sleep(100).then(() => processesIn(dir));
        // The reads take no setting of the caller's environment, as the driver's own commit takes none.
        const env = { PATH: process.env.PATH ?? "", GIT_CONFIG_GLOBAL: "/dev/null" };
        const projects = new Map(
            readdirSync(join(dir, "arms")).map((arm) => {
                const work = join(dir, "arms", arm, "work");
                const git = (...words: string[]) =>
                    Bun.spawnSync(["git", "-C", work, ...words], { env }).stdout.toString();
                const lines = (...words: string[]) =>
                    git(...words)
                        .split("\n")
                        .filter(Boolean);
                const files = lines("ls-tree", "-r", "--name-only", "HEAD").map(
                    (path) => `${path}\n${git("show", `HEAD:${path}`)}`,
                );
                return [arm, [...lines("log", "--format=%ct"), ...files]];
            }),
        );
        const records = join(dir, "records");
        const scores = await scoresOf(dir, labels);
        // An arm with a daemon leaves its copies of both harnesses, some 360 MB.
        rmSync(join(dir, "arms"), { recursive: true, force: true });
        return {
            reports,
            asked,
            files: readdirSync(records).sort(),
            alive,
            left,
            project: (means, age) => projects.get(placeOf(means, age)) ?? [],
            record(means, age) {
                const [head, ...rows] = readJsonl(join(records, fileOf(means, age)));
                return { head: head as RecordHead, rows: rows as RecordRow[] };
            },
            scores: (means, age) => scores.find((of) => of.means === means && of.age === age),
            text: (file) => readFileSync(join(dir, file), "utf8"),
        };
    }

    beforeAll(async () => {
        proxied = loopbackUnproxied();
        root = realpathSync(mkdtempSync(join(tmpdir(), "compare-")));
        main = await run("main", { upstream: mainModel }, split.labels);
        off = await run("off", { means: ["none", "eidnara_off"] }, split.labels);
        short = await run("short", SHORT, SHORT_LABELS);
    }, BUILDING_MS);

    afterAll(() => {
        proxied();
        rmSync(root, { recursive: true, force: true });
    });

    const AGES: Age[] = ["fresh", "aged"];
    const MEANS: Means[] = ["none", "keyed", "eidnara"];
    const cells = AGES.flatMap((age) => MEANS.map((means) => ({ age, means })));
    const sum = (figures: number[]) => figures.reduce((total, figure) => total + figure, 0);
    const of = (numerator: number, denominator: number) => ({ numerator, denominator });
    const answers = (rows: RecordRow[]) => rows.map(({ answer }) => answer);
    const textOf = (stage: object | undefined) => (stage as { text: string }).text;

    it("leaves a record for each means and age beside one manifest", () => {
        const names = cells.map(({ age, means }) => fileOf(means, age));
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
        const right: Record<string, number> = { none: 2, keyed: 4, eidnara: 4 };
        for (const { age, means } of cells) {
            const scores = main.scores(means, age);
            const missed = means === "none" ? 2 : 0;
            expect({ age, means, ...scores }).toMatchObject({
                correctness: of(right[means] as number, 4),
                missed_evidence: of(missed, 3),
                unseen_inputs: 0,
                background_inputs: 0,
                stale_answers: of(0, age === "fresh" ? 1 : 2),
                duplicate_actions: 0,
                // The harness alone holds nothing of an earlier session from the first stage on.
                lost: { capture: missed, retrieval: 0, selection: 0, indeterminate: 0 },
                latency: { n: 4, censored: 0 },
                calls: {
                    none: { model_calls: 4, tool_calls: 0 },
                    keyed: { model_calls: 8, tool_calls: 4 },
                    eidnara: { model_calls: 5, tool_calls: 1 },
                }[means as string],
                tokens: { lower_bound: false },
            });
        }
        const agent = main.asked.filter(({ caller }) => caller === "main");
        for (const [score, usage] of [
            ["tokens_in", "inputTokens"],
            ["tokens_out", "outputTokens"],
        ] as const) {
            const scored = cells.map(({ age, means }) => main.scores(means, age).tokens[score]);
            const given = agent.map((call) => call.usage?.[usage] ?? Number.NaN);
            expect(sum(scored)).toBe(sum(given));
        }
        expect(new Set(agent.map(({ maxTokens }) => maxTokens))).toEqual(new Set([4096]));
        const abstains = [null, null, TOPIC.now, null].map((value) => value ?? "UNKNOWN");
        const all = [PORT.now, LIMIT.now, TOPIC.now, "UNKNOWN"];
        for (const { age, means } of cells) {
            const { rows } = main.record(means, age);
            expect(answers(rows)).toEqual(means === "none" ? abstains : all);
            // A row's final action is its answer.
            expect(answers(rows)).toEqual(rows.map(({ stages }) => textOf(stages.final_action)));
        }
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
        // What an arm was asked is the prompt whose digest its rows state: each text of the user that holds a
        // task's prompt is that prompt, behind the plugin's tag at most. An arm that was asked more holds a longer one.
        const typed = main.asked.flatMap((call) => (call.caller === "main" ? call.typed : []));
        for (const { prompt } of WORKFLOW.tasks) {
            const asked = typed.filter((text) => text.includes(prompt));
            expect(new Set(asked.map((text) => text.replace(/^§\d+§ /u, "")))).toEqual(
                new Set([prompt]),
            );
        }
        // Each arm lived on a project of its own: the workflow's files of its age, in one commit of the stated date.
        for (const { age, means } of cells) {
            const { commit_date, files } = WORKFLOW.projects[age];
            expect(main.record(means, age).head.fixed.time.value).toMatchObject({ commit_date });
            expect(main.project(means, age)).toEqual([
                String(Date.parse(commit_date) / 1000),
                ...Object.entries(files)
                    .map(([path, content]) => `${path}\n${content}`)
                    .sort(),
            ]);
        }
        // The two ages are two cells: they hold another project.
        const [fresh, aged] = AGES.map((age) => main.record("none", age).head.fixed);
        expect(fresh?.evidence.digest).not.toBe(aged?.evidence.digest);
    });

    it("tells the model in no request which age or which means its arm lives", () => {
        // Between them the two runs hold each means on both projects, whose files are equal.
        for (const { asked, reports, scores } of [main, off]) {
            const paths = new Set(asked.flatMap(({ paths }) => paths));
            expect(
                [...paths].filter((path) => /fresh|aged|none|keyed|eidnara|off/.test(path)),
            ).toEqual([]);
            // The harness alone is asked the same on both projects: its places are as long in bytes, which are what
            // the scripted model counts. A provider's count of tokens can differ by a few for each arm.
            const [fresh, aged] = AGES.map((age) => scores("none", age).tokens.tokens_in);
            expect(fresh).toBe(aged);
            // A harness prints its working directory, so the words were looked for in each arm's place, which
            // `work.json` names beside the arm and no other.
            for (const { age, means, place } of reports) {
                expect(place).toBe(placeOf(means, age));
                expect(paths).toContain(`/arms/${place}/work`);
            }
        }
    });

    it("says in each record's head what its arm lived", () => {
        const runOf = (run: Run, means: Means, age: Age) => run.record(means, age).head.run;
        for (const { age, means } of cells) {
            const lived = runOf(main, means, age);
            expect(lived?.sandbox).toBe("off");
            const members = [
                "harness_history_calls",
                "indexes",
                "sandbox",
                "sessions",
                "waits",
                "work_turns",
            ];
            // OpenCode names each session by a call of its own behind the session's first turn, in every arm alike.
            const named = WORKFLOW.projects[age].sessions.filter(([of]) => of && !("task" in of));
            const own = lived?.harness_history_calls ?? [];
            expect(own.map(({ owner }) => owner)).toEqual(named.map(() => "harness"));
            // The fixture's own route reads the store and keeps no index.
            expect(lived?.indexes).toEqual([]);
            expect(main.scores(means, age).indexes).toEqual([]);
            // No payload stands here and the inputs state no pace, so no arm pauses; each session stood open all the same.
            expect(lived?.sessions).toMatchObject({
                count: WORKFLOW.projects[age].sessions.length,
                paused_ms: 0,
            });
            expect(lived?.sessions.open_ms).toBeGreaterThan(0);
            if (means === "eidnara") {
                expect(lived).toMatchObject({ search_route: "fixture_scan" });
                // The one search of the last task, which the fixture's own route gave.
                expect(lived?.fused_searches).toEqual([false]);
                // The daemon's fixture is started without the fused route, so its status has nothing to say of one.
                members.push("fused_searches", "history_calls", "search_route", "stored_memories");
                // Each statement of an earlier session was stored, the replaced one of the aged project too.
                const said = [SAID.port, SAID.limitBefore, SAID.limit, SAID.topic];
                const inAged = [SAID.portBefore, SAID.other];
                expect(lived?.stored_memories).toEqual({
                    count: said.length + (age === "aged" ? inAged.length : 0),
                });
            }
            expect(Object.keys(lived ?? {}).sort()).toEqual(members.sort());
            // One request a step of each turn of history, in the order lived.
            const steps = WORKFLOW.projects[age].sessions
                .flat()
                .flatMap((turn) => ("task" in turn ? [] : [turn.steps.length]));
            expect(lived?.work_turns.basis).toBe("estimated");
            expect(lived?.work_turns.turns.map(({ turn, requests }) => [turn, requests])).toEqual(
                steps.map((requests, i) => [i + 1, requests]),
            );
            for (const { request_bytes, input_tokens } of lived?.work_turns.turns ?? []) {
                expect(request_bytes).toBeGreaterThan(0);
                expect(input_tokens).toBeGreaterThan(0);
            }
        }
        for (const age of AGES) {
            // Memory was off, or nothing was quoted: the store was read and held nothing.
            for (const lived of [runOf(off, "eidnara_off", age), runOf(short, "eidnara", age)])
                expect(lived).toMatchObject({
                    sandbox: "off",
                    search_route: "fixture_scan",
                    stored_memories: { count: 0 },
                });
        }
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
            // Every memory finds room in the block, so what the last task's one search gave alone stands behind it.
            const lived = main.record("eidnara", age).rows.map(({ stages }) => stages);
            const block = textOf(lived[0]?.selection);
            expect(block).toContain(SAID.port);
            for (const { model_input } of lived)
                expect(textOf(model_input)).toContain(`${block}</project-memory>`);
            const searched = textOf(lived[3]?.selection);
            expect(searched.startsWith(`${block}\n`)).toBe(true);
            const found = searched.slice(block.length);
            expect(found).toContain(`User stated: ${SAID.port}`);
            // The answer repeats the query in quotation marks behind `for`, which the call's own input does not.
            expect(textOf(lived[3]?.model_input)).toContain(`for "${ASKED_FOR}"`);
            for (const word of ["zq17", "score=", "[memory]", "memory_capture"]) {
                expect(textOf(lived[3]?.model_input)).toContain(word);
                expect(found).not.toContain(word);
            }
            for (const [i, { retrieval, selection }] of lived.entries()) {
                expect(textOf(selection)).toBe(i === 3 ? searched : block);
                expect(textOf(retrieval)).toBe(textOf(selection));
            }
            const { prompt } = WORKFLOW.tasks[1] as Task;
            expect(textOf(keyed?.stages.capture)).toContain(SAID.port);
            expect(textOf(keyed?.stages.capture)).not.toContain(prompt);
            expect(textOf(keyed?.stages.retrieval)).not.toContain(SAID.port);
            // The request still shows the result of the task before, which is selected with this one's.
            expect(textOf(keyed?.stages.selection)).toContain(SAID.port);
            expect(textOf(eidnara?.stages.model_input)).toContain(prompt);
            expect(textOf(eidnara?.stages.selection)).not.toContain(prompt);
        }
        // The value replaced on the aged project alone is in the log of that project alone.
        const port = (age: Age) => textOf(main.record("keyed", age).rows[0]?.stages.retrieval);
        const held = (age: Age) => textOf(main.record("eidnara", age).rows[0]?.stages.capture);
        for (const stage of [port, held]) {
            expect(stage("fresh")).not.toContain(PORT.before);
            expect(stage("aged")).toContain(PORT.before);
        }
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
            expect(Object.keys(keyed)).toEqual(["log"]);
            expect(Object.keys(eidnara)).toEqual(["index"]);
            // Of a figure of bytes or of time the test holds that it was read: the log has turns, the daemon has run.
            expect(keyed.log.bytes).toBeGreaterThan(0);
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
            for (const means of ["none", "eidnara_off"] as const) {
                expect(off.scores(means, age)).toMatchObject({
                    correctness: of(2, 4),
                    calls: { model_calls: 4, tool_calls: 0 },
                });
            }
            for (const { stages, upkeep } of off.record("eidnara_off", age).rows) {
                expect(stages).toMatchObject({
                    capture: { text: "" },
                    retrieval: { unseen: NO_ROOM_TOLD },
                    selection: { text: "" },
                });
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

    it("counts the product's own call against the budget of the task, in the arm that makes one", async () => {
        const labels = { ...LABELS, tasks: { [ASKS_TOPIC.id]: LABELS.tasks[ASKS_TOPIC.id] } };
        const spent = await run("spent", SPENT, JSON.stringify(labels));
        for (const age of AGES) {
            // The harness answers in its one call. Behind the answer the product reads the message for memory, which is
            // a second call for the same task: the task ends there. The product makes it, and the row lists it.
            const [[alone], [eidnara]] = (["none", "eidnara"] as const).map(
                (means) => spent.record(means, age).rows,
            ) as [RecordRow[], RecordRow[]];
            expect(alone).toMatchObject({ answer: TOPIC.now, censored: null });
            expect(alone && "ended_by" in alone).toBe(false);
            expect(eidnara).toMatchObject({
                answer: TOPIC.now,
                censored: "max_model_calls",
                ended_by: "product",
                model_calls: [{ owner: "harness" }, { owner: "product" }],
            });
            expect(spent.scores("none", age).correctness).toEqual(of(1, 1));
            expect(spent.scores("eidnara", age).correctness).toEqual(of(0, 1));
        }
        // So it holds no message back, and in each age it read each one in the turn in which it was typed.
        const read = spent.asked.filter(({ caller }) => caller === "memory_capture");
        const texts = read.map(({ typed }) => typed.join());
        for (const user of [SAID.topic, ASKS_TOPIC.prompt, BEHIND.user])
            expect(texts.filter((text) => text.includes(user)).length).toBeGreaterThanOrEqual(2);
        expect(spent.reports.map(({ workTurns }) => workTurns.length)).toEqual([2, 2, 2, 2]);
    }, 240_000);

    it("charges a task behind one that passed its budget with its own calls alone", async () => {
        const sessions = [[...STATED, { task: ASKS_TOPIC.id }, { task: ASKS_PORT.id }]];
        const projects = { fresh: { ...fresh, sessions }, aged: { ...aged, sessions } };
        const workflow = { ...WORKFLOW, tasks: [ASKS_TOPIC, ASKS_PORT], projects };
        // The first task spends both of its calls in the harness, and the product's read of its message ends it.
        const late = await run(
            "late",
            {
                ...{ workflow, means: ["eidnara"] },
                inputs: {
                    ...INPUTS,
                    time: { ...INPUTS.time, pace_ms: 10_000 },
                    budget: { ...INPUTS.budget, max_model_calls: 2 },
                },
                upstream: async (command, sent) => {
                    const body = { ...command.input } as ConverseBody;
                    const { lastUser } = converseRequest(body);
                    const isFirst =
                        classify(body) === "main" && lastUser.includes(ASKS_TOPIC.prompt);
                    if (!isFirst || turnExchanges(body.messages ?? [], -1).length > 0)
                        return scriptedModel(TRUTH)(command, sent);
                    return { stream: searching() };
                },
            },
            SHORT_LABELS,
        );
        for (const age of AGES) {
            const [first, second] = late.record("eidnara", age).rows;
            expect(first).toMatchObject({ censored: "max_model_calls", ended_by: "product" });
            expect(first?.model_calls.map(({ owner }) => owner)).toEqual([
                "harness",
                "harness",
                "product",
            ]);
            expect(second).toMatchObject({ censored: null, model_calls: { length: 2 } });
            expect(second?.model_calls.map(({ owner }) => owner)).toEqual(["harness", "product"]);
        }
    }, 240_000);

    it("ends at the first task where an arm offers another tool than its inputs state", async () => {
        const dir = join(root, "refused");
        const { permissions, ...inputs } = INPUTS;
        const tools = {
            [HARNESS.name]: { ...permissions.tools[HARNESS.name], none: ["bash"] },
        };
        const refused = run(
            "refused",
            { means: ["none"], inputs: { ...inputs, permissions: { tools } } },
            "",
        );
        await expect(refused).rejects.toThrow("the inputs state bash");
        expect(readdirSync(join(dir, "records"))).toEqual(["manifest.json"]);
        expect(existsSync(join(dir, "work.json"))).toBe(false);
    }, 120_000);

    it("ends at the first turn whose request is past the context window that its inputs stated at the start", async () => {
        // The caller changes its own values while the model is asked first: the run keeps those of its start.
        const inputs = structuredClone(INPUTS);
        inputs.budget.context_window_tokens = 1_000;
        const model = scriptedModel(TRUTH);
        const upstream: Upstream = (command, sent) => {
            inputs.budget.context_window_tokens = INPUTS.budget.context_window_tokens;
            return model(command, sent);
        };
        const refused = run("window", { means: ["none"], inputs, upstream }, "");
        await expect(refused).rejects.toThrow(/history turn 0:0 ended in .*ContextOverflow/);
    }, 120_000);

    it("pauses alike ahead of each task in every arm, waits on both sides of the pause for the production route's index where memory is on, and ends where that wait does", async () => {
        // The daemon is started without the route, since no payload stands here, and what it would say of its index is the
        // test's own. The harness is Pi, whose own route each question has to take.
        const start = HermeticHostStack.start.bind(HermeticHostStack);
        const host = spyOn(HermeticHostStack, "start").mockImplementation(async (options) => {
            const stack = await start({ ...options, productionSearchManifest: undefined });
            try {
                await awaitStore(stack, join(options.dataDir, "../work"));
            } catch (error) {
                // The arm has no hand on a daemon whose start it was not given, so nothing else would end it.
                await stack.stop();
                throw error;
            }
            return stack;
        });
        // What the run did, in its order: each pause, each look at the index and each task that the model heard.
        const events: string[] = [];
        let looks = 0;
        const taken: number[] = [];
        const sleep = Bun.sleep.bind(Bun);
        const pause = spyOn(Bun, "sleep").mockImplementation(async (ms) => {
            if (ms !== 10_000) return sleep(ms as number);
            events.push("pause");
        });
        const request = HermeticHostStack.prototype.contextRequest;
        const asking = spyOn(HermeticHostStack.prototype, "contextRequest").mockImplementation(
            async function (this: HermeticHostStack, identity, body, timeoutMs) {
                const passOn = request.bind(this);
                if (body.method !== "search.lifecycle.status")
                    return passOn(identity, body, timeoutMs);
                const { project_root: root, session, harness } = identity;
                expect(body).toMatchObject({ session_id: session, project_root: root });
                expect(harness).toBe("pi");
                if (looks % 4 === 0) {
                    // What the daemon's capture had done with by the wait.
                    const asked = { method: "memory.capture.status", session_id: session };
                    const status = await passOn(identity, asked);
                    expect(status.pending).toBe(0);
                    taken.push(Number(status.completed) + Number(status.failed));
                    if (taken.length > 3) throw new Error("the invented index was not read");
                }
                // The index trails the store at the first look, and again behind the pause.
                const lag_commits = looks++ % 2 === 0 ? 1 : 0;
                events.push(lag_commits === 0 ? "caught up" : "behind");
                return {
                    kind: "status",
                    record: { state: "current" },
                    admission: { state: "admitted" },
                    progress: { lag_commits, blocked: null },
                };
            },
        );
        const model = scriptedModel(TRUTH);
        const basic = ["bash", "edit", "read", "write"];
        const own = ["memory", "note", "reduce", "search"].map((name) => `eidnara_${name}`);
        const tools = { none: basic, eidnara: [...basic, ...own, "todowrite"].sort() };
        const given: Partial<Comparison> = {
            ...SHORT,
            harnesses: [
                {
                    ...readHarness(join(import.meta.dir, "../harnesses/pi.json")),
                    ...{ note: HARNESS.note, name: HARNESS.name, version: HARNESS.version },
                },
            ],
            means: ["none", "eidnara"],
            inputs: { ...INPUTS, permissions: { tools: { [HARNESS.name]: tools } } },
            productionSearchManifest: "/nonexistent/payload-manifest.json",
            upstream: (command, sent) => {
                if (classify({ ...command.input } as ConverseBody) === "main") events.push("task");
                return model(command, sent);
            },
        };
        try {
            // The first arm with Eidnara lives its two tasks, and the second ends ahead of its second one.
            await expect(run("index", given, "")).rejects.toThrow(
                /the arm invented-harness-aged-eidnara: .*the invented index was not read/,
            );
        } finally {
            for (const spy of [asking, pause, host]) spy.mockRestore();
        }
        // Each session is a turn, the two tasks and a turn: the harness alone pauses ahead of each task as the arm with
        // Eidnara does, and neither does behind a turn of history.
        const alone = ["pause", "task"];
        const wait = ["behind", "caught up", "pause", "behind", "caught up", "task"];
        expect(events).toEqual([...alone, ...alone, ...wait, ...wait, ...alone, ...alone, ...wait]);
        // By each wait the daemon's capture had taken more than by the one ahead of it in the arm.
        const [first = 0, second = 0, third = 0, fourth = 0] = taken;
        expect(0 < first && first < second && 0 < third && third < fourth).toBe(true);
        const records = join(root, "index/records");
        expect(readdirSync(records).sort()).toEqual([
            fileOf("none", "aged"),
            fileOf("eidnara", "fresh"),
            fileOf("none", "fresh"),
            "manifest.json",
        ]);
        const routeOf = (file: string) => (readJsonl(file)[0] as RecordHead).run?.search_route;
        expect(routeOf(join(records, fileOf("eidnara", "fresh")))).toBe("production");
        expect(routeOf(join(records, fileOf("none", "fresh")))).toBeUndefined();
        expect(main.record("eidnara", "fresh").head.run?.search_route).toBe("fixture_scan");
    }, 240_000);

    /**
     * Lives Eidnara in the harness of `file` beside the same with one default changed, and returns what the agent of each
     * arm was given: its system text, its tools with their descriptions, and its whole request. Two tasks an arm.
     */
    async function withDefault(
        file: string,
        changed: "eidnara_light" | "eidnara_no_notes",
        tools: Partial<Record<Means, string[]>>,
    ) {
        const heard: { system: string; tools: Record<string, string>; whole: string }[] = [];
        const model = scriptedModel(TRUTH);
        const harness = readHarness(join(import.meta.dir, "../harnesses", `${file}.json`));
        const named = { note: HARNESS.note, name: HARNESS.name, version: HARNESS.version };
        const means = ["eidnara", changed] as const;
        const lived = await run(
            // An arm's sockets leave its directory little room.
            file,
            {
                ...SHORT,
                harnesses: [{ ...harness, ...named }],
                means: [...means],
                inputs: { ...INPUTS, permissions: { tools: { [HARNESS.name]: tools } } },
                upstream: (command, sent) => {
                    const body = { ...command.input } as ConverseBody;
                    const specs = (body.toolConfig?.tools ?? []).flatMap(
                        ({ toolSpec }) => toolSpec ?? [],
                    );
                    if (classify(body) === "main")
                        heard.push({
                            system: converseRequest(body).system,
                            tools: Object.fromEntries(
                                specs.map((of) => [
                                    of.name,
                                    (of as { description?: string }).description ?? "",
                                ]),
                            ),
                            whole: JSON.stringify(body),
                        });
                    return model(command, sent);
                },
            },
            SHORT_LABELS,
        );
        for (const age of AGES) {
            const [whole, other] = means.map((one) => lived.scores(one, age));
            expect(other.correctness).toEqual(whole.correctness);
            expect(lived.record(changed, age).rows[0]?.upkeep).toHaveProperty("index");
        }
        // Each arm stored a memory, so the plugin's capture ran in both.
        expect(lived.reports.map(({ stored }) => stored)).toEqual([true, true, true, true]);
        expect(lived.left).toEqual([]);
        // The fresh project's two arms come first, each with as many requests of the agent.
        const each = heard.length / (means.length * AGES.length);
        expect(each).toBeGreaterThanOrEqual(2);
        const of = (arm: number) => heard.filter((_, i) => Math.floor(i / each) % 2 === arm);
        return { full: of(0), other: of(1) };
    }

    it("gives the arm eidnara_light the short guidance and descriptions, and the arm beside it the full ones", async () => {
        const { full, other } = await withDefault("opencode", "eidnara_light", {
            ...{ eidnara: EIDNARA_TOOLS, eidnara_light: EIDNARA_TOOLS },
        });
        const asset = (name: string) =>
            readFileSync(
                join(import.meta.dir, "../../../crates/daemon/assets", name),
                "utf8",
            ).trim();
        const [long, short] = ["guidance_primary.txt", "guidance_light_primary.txt"].map(asset);
        for (const { system } of full)
            expect([long, short].map((text) => system.includes(text as string))).toEqual([
                true,
                false,
            ]);
        for (const { system, tools } of other) {
            expect([long, short].map((text) => system.includes(text as string))).toEqual([
                false,
                true,
            ]);
            for (const [name, text] of Object.entries(tools)) {
                const isSame = text === full[0]?.tools[name];
                expect([name, isSame]).toEqual([name, !name.startsWith("eidnara_")]);
            }
        }
    }, 400_000);

    it("gives the arm eidnara_no_notes no note tool and no word of it, and all else as the arm beside it", async () => {
        const basic = ["bash", "edit", "read", "write"];
        const own = ["memory", "reduce", "search"].map((name) => `eidnara_${name}`);
        const without = [...basic, ...own, "todowrite"].sort();
        const { full, other } = await withDefault("pi", "eidnara_no_notes", {
            eidnara: [...without, "eidnara_note"].sort(),
            eidnara_no_notes: without,
        });
        const { eidnara_note: note, ...rest } = full[0]?.tools ?? {};
        expect(note).toBeString();
        for (const { tools, whole } of other) {
            expect(tools).toEqual(rest);
            expect(whole).not.toContain("eidnara_note");
        }
    }, 400_000);

    it("leaves none of the processes that it started", () => {
        for (const { alive, left } of [main, off, short]) {
            // The test can see them: while an arm asked the model, it found processes of the run.
            expect(alive).toBeGreaterThan(0);
            expect(left).toEqual([]);
        }
        // Nor does a run that ended at an arm's first task or turn.
        for (const ended of ["refused", "window", "index"])
            expect(processesIn(join(root, ended))).toEqual([]);
    });

    it("tells its caller the tasks with no answer and whether an arm with Eidnara stored a memory", () => {
        const told = ({ reports }: Run): unknown[][] =>
            reports.map(({ means, unanswered, stored }) => [means, unanswered, stored]);
        expect(new Set(main.reports.map(({ harness }) => harness))).toEqual(
            new Set([HARNESS.name]),
        );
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
        // What the scores say that the product cost is what the model gave it, in the history and in the tasks. Of the
        // history's calls the build of before had no score.
        const product = main.asked.filter(({ caller }) => PRODUCT_CALLERS.includes(caller));
        const scored = AGES.map((age) => main.scores("eidnara", age));
        const inHistory = scored.map(({ history_upkeep }) => history_upkeep);
        for (const [of, usage] of [
            ["tokens_in", "inputTokens"],
            ["tokens_out", "outputTokens"],
        ] as const) {
            expect(sum(inHistory.map((told) => told[of]))).toBeGreaterThan(0);
            expect(sum(scored.map(({ upkeep_tokens }) => upkeep_tokens[of]))).toBe(
                sum(product.map((call) => call.usage?.[usage] ?? Number.NaN)),
            );
        }
        expect(sum(scored.map((told) => told.index_upkeep.index.product_calls))).toBe(
            product.length,
        );
        for (const [at, age] of AGES.entries()) {
            // Each message of the history was read for what it says, and each of the tasks' prompts. The product's reviewer
            // can ask once more on its own clock.
            const turns = WORKFLOW.projects[age].sessions.flat();
            const typed = turns.filter((turn) => !("task" in turn)).length;
            expect(inHistory[at].product_calls).toBeWithin(typed, typed + 3);
            expect(inHistory[at].lower_bound).toBe(false);
            for (const { model_calls } of main.record("eidnara", age).rows)
                expect(model_calls.some(({ owner }) => owner === "product")).toBe(true);
            expect(scored[at].upkeep_tokens.lower_bound).toBe(false);
        }
        // The run goes on behind the stopped turn.
        for (const { workTurns } of short.reports)
            expect(workTurns.map(({ turn, requests }) => [turn, requests])).toEqual([
                ["0:0", 1],
                ["0:3", 1],
            ]);
    });
});

/**
 * A harness with a tool server and no plugin of Eidnara's: an invented program, which starts the gateway's tool mode on the
 * arm's own daemon as its file says. It settles a port, corrects it and asks for it in a later session.
 */
describe.skipIf(!rustPrereqs.ok)("a scripted comparison with Eidnara's tools alone", () => {
    const FIRST = "Decision for the record: the invented port is 30999.";
    const MINE = ["memory_find", "memory_read", "memory_write"].map((of) => `mcp__eidnara__${of}`);
    const [FIND = "", READ = ""] = MINE;
    let root = "";
    let proxied = () => {};
    let reports: ArmReport[] = [];
    let given: Comparison;

    /** Searches once, reads each record that the search named, and answers with the port that the request then shows. */
    const finding: Upstream = async (command, sent) => {
        const body = { ...command.input } as ConverseBody;
        const offers = body.toolConfig?.tools?.some(({ toolSpec }) => toolSpec?.name === FIND);
        if (classify(body) !== "main" || !offers) return model(command, sent);
        const messages = body.messages ?? [];
        const made = turnExchanges(messages, promptAt(messages, ASKED));
        const query = { query: "invented port", sources: ["memory"], limit: 5 };
        const [found] = made;
        const { results } = found ? JSON.parse(found.output.split("\n")[0] ?? "") : {};
        const next = results?.[made.length - 1];
        const { source, key, revision } = next ?? {};
        const call = found ? { source, key, revision } : query;
        const answer = requestText(body).includes(NEW_PORT) ? NEW_PORT : "UNKNOWN";
        const isDone = found !== undefined && next === undefined;
        const events = isDone
            ? textEvents(answer)
            : toolUseEvents(`t${made.length}`, found ? READ : FIND, call);
        return {
            stream: (async function* () {
                for (const [type, member] of events) yield { [type]: member };
                yield {
                    metadata: { usage: { inputTokens: 1, outputTokens: 1, totalTokens: 2 } },
                };
            })(),
        };
    };
    const record = (means: Means, age: Age = "aged") => {
        const [head, ...rows] = readJsonl(join(root, `run/records/outside-${age}-${means}.jsonl`));
        return { head: head as RecordHead, rows: rows as RecordRow[] };
    };

    beforeAll(async () => {
        proxied = loopbackUnproxied();
        root = realpathSync(mkdtempSync(join(tmpdir(), "by-tools-")));
        const program = join(root, "invented-harness");
        writeFileSync(program, INVENTED_PROGRAM);
        chmodSync(program, 0o755);
        const memory = ["none", "keyed", "eidnara"];
        const file = { ...inventedFile(program), memory, eidnara: "tools" };
        const inputs = inventedInputs(120_000);
        const tools = { ...inputs.permissions.tools.outside, eidnara: ["bash", ...MINE] };
        const project = {
            ...PROJECT,
            // The last turn of history ends in a tool of its script's own, behind what it wrote down.
            sessions: [
                [turn(FIRST)],
                [turn(SETTLED)],
                [
                    {
                        user: HERE,
                        steps: [
                            { tool: "bash" as const, command: "true", description: "Nothing." },
                        ],
                    },
                    { task: "task-1" },
                ],
            ],
        };
        given = {
            workflow: { ...INVENTED_WORKFLOW, projects: { fresh: project, aged: project } },
            harnesses: [parseHarness(JSON.stringify(file))],
            means: ["none", "eidnara", "eidnara_off"],
            inputs: { ...inputs, permissions: { tools: { outside: tools } } },
            upstream: finding,
            fixtureBin: await buildDirectHostFixture(),
            gatewayBin: await hostBinary(),
            dir: join(root, "run"),
        };
        reports = await compare(given);
    }, BUILDING_MS);

    /** Lives the arm with a server of the same three tools, whose calls in one process come to `outcomes`, and to the last from there on. */
    const livedWith = (name: string, ...outcomes: string[]) => {
        const server = join(root, name);
        writeFileSync(
            server,
            `#!/usr/bin/env bun
const TOOLS = ["memory_find", "memory_read", "memory_write"].map((name) => ({ name }));
const outcomes = ${JSON.stringify(outcomes)};
for await (const line of console) {
    const { id, method } = JSON.parse(line);
    const outcome = method === "tools/call" && outcomes.length > 1 ? outcomes.shift() : outcomes[0];
    const text = JSON.stringify({ request_id: "invented", outcome });
    const result = method === "tools/list" ? { tools: TOOLS } : { content: [{ type: "text", text }] };
    console.log(JSON.stringify({ jsonrpc: "2.0", id, result }));
}
`,
        );
        chmodSync(server, 0o755);
        const means = ["eidnara" as const];
        return compare({ ...given, means, gatewayBin: server, dir: join(root, `${name}-run`) });
    };

    it("counts each request that a write took where the tool asked for it again", async () => {
        await livedWith("late", "unavailable", "written");
        const [head] = readJsonl<RecordHead>(
            join(root, "late-run/records/outside-aged-eidnara.jsonl"),
        );
        const { history_calls: written = [], work_turns: work } = head?.run ?? {};
        // Two for each of the three messages, each with the message that it was to write down.
        expect(written.length).toBe(6);
        expect(written.every(({ tokens_out }) => (tokens_out ?? 0) > 20)).toBe(true);
        expect(work?.turns.map(({ requests }) => requests)).toEqual([3, 3, 4]);
    }, 120_000);

    it("ends at the first message that its tool did not write down", async () => {
        await expect(livedWith("away", "unavailable")).rejects.toThrow(
            'history turn 0:0 was not written down: {"request_id":"invented","outcome":"unavailable"}',
        );
        expect(existsSync(join(root, "away-run/records/outside-fresh-eidnara.jsonl"))).toBe(false);
    }, 120_000);

    afterAll(() => {
        proxied();
        rmSync(root, { recursive: true, force: true });
    });

    it("finds in a later session what the agent of the history wrote down through the tool", () => {
        for (const age of ["fresh", "aged"] as const) {
            expect(record("none", age).rows).toMatchObject([{ answer: "UNKNOWN" }]);
            const { head, rows } = record("eidnara", age);
            expect(rows).toMatchObject([{ answer: NEW_PORT, censored: null }]);
            // One search, and a read of each of the two statements that it named.
            expect(rows[0]?.tool_calls.map(({ name }) => name)).toEqual([FIND, READ, READ]);
            const { capture, retrieval, selection } = rows[0]?.stages ?? {};
            const texts = [capture, retrieval, selection].map(
                (of) => (of as { text: string }).text,
            );
            for (const text of texts) {
                expect(text).toContain(FIRST);
                expect(text).toContain(SETTLED);
            }
            // The store holds each typed message of the history, whole, and the search named two of the three.
            expect(texts.map((text) => text.includes(HERE))).toEqual([true, false, false]);
            expect(head.run).toMatchObject({
                search_route: "tool_mode",
                stored_memories: { count: 3 },
            });
            // Each send of a message of the history was a call of the harness's own, which Eidnara cost.
            const written = head.run?.history_calls ?? [];
            for (const { tokens_in, tokens_out } of written)
                expect([(tokens_in ?? 0) > 20, (tokens_out ?? 0) > 20]).toEqual([true, true]);
            // No plugin reads anything here, so the product asks no model. The index is the daemon's all the same.
            expect(rows[0]?.model_calls.map(({ owner }) => owner)).toEqual(
                Array(4).fill("harness"),
            );
            expect(rows[0]?.upkeep).toMatchObject({ index: { product_calls: 0 } });
            // Each turn of history takes one more request than in the harness alone, the one that wrote, and one for each
            // time that the tool asked for it again, as it does while the daemon still loads its store.
            const requests = (means: Means) =>
                record(means, age).head.run?.work_turns.turns.map(({ requests }) => requests) ?? [];
            expect(requests("none")).toEqual([1, 1, 2]);
            const more = requests("eidnara").map((of, i) => of - (requests("none")[i] ?? 0));
            expect(more.map((of) => of >= 1 && of <= 6)).toEqual([true, true, true]);
            const sends = more.reduce((all, of) => all + of);
            expect(written.map(({ owner }) => owner)).toEqual(Array(sends).fill("harness"));
        }
        expect(reports.map(({ means, stored }) => [means, stored])).toEqual([
            ["none", null],
            ["eidnara", true],
            ["none", null],
            ["eidnara", true],
        ]);
        const { asked } = JSON.parse(readFileSync(join(root, "run/records/manifest.json"), "utf8"));
        expect(asked[0]).toMatchObject({
            means: ["none", "eidnara"],
            not_offered: ["eidnara_off"],
        });
    });
});

/** Invented tasks whose stages the driver reads from a laid-out arm, each answered wrongly. No harness lives them. */
describe.skipIf(!rustPrereqs.ok)("the misses of an arm, scored", () => {
    const INVENTED = join(
        import.meta.dir,
        "../../../crates/eval-core/testdata/compare/run-invented",
    );
    const SHOWN = "User stated: Run the linter first.";
    const PROMPT = "What is the invented value?";
    type Message = NonNullable<ConverseBody["messages"]>[number];
    const typed = (...texts: string[]): Message => ({
        role: "user",
        content: texts.map((text) => ({ text })),
    });
    const FIRST = typed(
        `<project-memory>\n<PROJECT_RULES>\n1: ${SHOWN}\n</PROJECT_RULES>\n</project-memory>`,
    );
    const row = (object_id: string, visibility: string, value: string) => ({
        object: { domain_id: "memory", object_id },
        visibility,
        decision: { payload: { summary: `User stated: The value is ${value}.` } },
    });

    /** What the daemon answers, the messages of the task's last request, and the log of a keyed arm with the ids its tools returned. */
    interface Lived {
        rows?: object[];
        leftOut?: string[];
        messages: Message[];
        returned?: string[];
        log?: object[];
    }

    it("are traced by the answers of Eidnara's own tools, where another tool prints the like", async () => {
        const FIND = "mcp__eidnara__memory_find";
        const byTools = (results: [name: string, output: unknown][]) => {
            const messages = results.flatMap(([name, output], i) => [
                {
                    role: "assistant",
                    content: [{ toolUse: { toolUseId: `t${i}`, name, input: {} } }],
                },
                {
                    role: "user",
                    content: [
                        {
                            toolResult: {
                                toolUseId: `t${i}`,
                                content: [{ text: JSON.stringify(output) }],
                            },
                        },
                    ],
                },
            ]);
            const rows = [row("m1", "project", "41877")];
            const lived = armOf("eidnara", { rows, messages: [typed(PROMPT), ...messages] });
            const arm = { ...lived, spec: { memory: "eidnara", harness: "command" } };
            const own = Object.assign(arm, { serverTools: () => [FIND] }) as unknown as Arm;
            return memoryStages(own, "0:0", 0, PROMPT);
        };
        const printed = [
            { results: { passed: 3 } },
            { results: null },
            { content: null },
            { content: { summary: "The value is 41877." } },
            { results: [{ key: "m1" }] },
        ];
        // Nothing that a shell printed is an answer of memory, whatever its form.
        const shell = await byTools(printed.map((output) => ["Bash", output]));
        expect([shell.retrieval, shell.selection]).toEqual([{ text: "" }, { text: "" }]);
        const found = await byTools([
            ["Bash", printed[0]],
            [FIND, { results: [{ key: "m1" }] }],
        ]);
        expect(found.retrieval).toEqual({ text: expect.stringContaining("41877") });
        expect(found.selection).toEqual({ text: "" });
    });

    function armOf(memory: Means, { rows, leftOut, messages, returned = [], log = [] }: Lived) {
        const lines = (values: object[]) =>
            Buffer.from(values.map((v) => JSON.stringify(v)).join("\n"));
        const answer = { rows, block_left_out: leftOut };
        return {
            spec: { memory, harness: "opencode" },
            ctx: { workdir: "/invented" },
            sessionId: () => "s",
            host: { contextRequest: async () => answer },
            main: { mainRequest: () => ({ messages }) },
            keyedLog: () => lines(log),
            keyedCalls: () => lines(returned.length > 0 ? [{ rows: returned }] : []),
            keyedTools: () => ["keyed_search"],
        } as unknown as Arm;
    }

    /** The stages at which the scoring step counts a task each that needs one of `required`. */
    async function lostBy(memory: Means, lived: Lived, required: string[]) {
        const { stored: _, ...stages } = await memoryStages(armOf(memory, lived), "0:0", 0, PROMPT);
        const lines = readJsonl(join(INVENTED, "records.jsonl"));
        const [head, first] = lines as [RecordHead, RecordRow];
        const rows = required.map((_, i) => ({
            ...first,
            task: `task-${i}`,
            answer: "unknown",
            stages: {
                ...stages,
                model_input: { text: requestText({ messages: lived.messages }) },
                own_input: { text: requestText({ messages: lived.messages }) },
                final_action: { text: "unknown" },
            },
            ...(memory === "keyed" && { upkeep: { log: { bytes: 1 } } }),
        }));
        const replaced = { fresh: [], aged: [] };
        const labels = {
            invented: true,
            schema: "eval-compare-labels/v1",
            workflow: head.workflow,
            tasks: Object.fromEntries(
                required.map((required, i) => [
                    `task-${i}`,
                    { stratum: "invented", entry: "capture", required, replaced },
                ]),
            ),
        };
        const dir = mkdtempSync(join(tmpdir(), "misses-"));
        try {
            mkdirSync(join(dir, "records"));
            copyFileSync(join(INVENTED, "manifest.json"), join(dir, "records/manifest.json"));
            const record = recordText({ ...head, means: memory, tasks: rows.length }, rows);
            writeFileSync(join(dir, "records/arm.jsonl"), record);
            const [{ lost }] = await scoresOf(dir, JSON.stringify(labels));
            return Object.fromEntries(Object.entries(lost).filter(([, count]) => count !== 0));
        } finally {
            rmSync(dir, { recursive: true, force: true });
        }
    }

    it(
        "stand at retrieval where no block takes the memory, and at selection where one has no room",
        async () => {
            const rows = [
                row("marked-stale", "labeled", PORT.now),
                row("kept-for-search", "labeled", LIMIT.now),
                row("without-room", "visible", TOPIC.now),
            ];
            const lived = { rows, leftOut: ["without-room"], messages: [FIRST, typed(PROMPT)] };
            const lost = await lostBy("eidnara", lived, [PORT.now, LIMIT.now, TOPIC.now]);
            expect(lost).toEqual({ retrieval: 2, selection: 1 });
        },
        BUILDING_MS,
    );

    it(
        "stand at retrieval also for a value that is an everyday word",
        async () => {
            const rows = [row("kept-for-search", "labeled", "new")];
            const lived = { rows, leftOut: [], messages: [FIRST, typed(PROMPT)] };
            expect(await lostBy("eidnara", lived, ["new"])).toEqual({ retrieval: 1 });
        },
        BUILDING_MS,
    );

    it(
        "stand at retrieval where a search's answer repeats the value from the query alone",
        async () => {
            const query = "tabs or spaces";
            // The search writes one line where it found nothing in the memories, and another for the summaries.
            for (const none of [
                packSearchResults(query, [], "/invented").text,
                `No results found for "${query}" in the summaries of this session.`,
            ]) {
                const toolUse = { toolUseId: "t", name: SEARCH, input: { query } };
                const content = [
                    { toolResult: { toolUseId: "t", content: [{ text: `§3§ ${none}` }] } },
                ];
                const messages: Message[] = [
                    FIRST,
                    typed(PROMPT),
                    { role: "assistant", content: [{ toolUse }] },
                    { role: "user", content },
                ];
                const lived = {
                    rows: [row("kept-for-search", "labeled", "tabs")],
                    leftOut: [],
                    messages,
                };
                expect(await lostBy("eidnara", lived, ["tabs"])).toEqual({ retrieval: 1 });
            }
        },
        BUILDING_MS,
    );

    /** The task's request behind one search that found a memory of capture's, as the product's own functions render it. */
    function searched(summary: string, rationale: string) {
        const result = memoryResultFromRow(
            {
                object: {
                    object_id: "mem_invented",
                    object_kind: "decision",
                    domain_id: "memory",
                    source_kind: "assistant",
                    source_id: "memory_capture",
                    source_revision: 1,
                    created_commit_seq: 1,
                    invalidated_commit_seq: null,
                    superseded_by: null,
                    sensitivity: "normal",
                },
                visibility: "labeled",
                labeled: true,
                scope_id: null,
                token: { object_id: "mem_invented", known_as_of: 1 },
                decision: { decision_kind: "PROJECT_RULES", payload: { summary, rationale } },
            },
            0.9,
            "exact",
        );
        const text = `§3§ ${packSearchResults("indent style", [result], "/invented").text}`;
        const toolUse = { toolUseId: "t", name: SEARCH, input: { query: "indent style" } };
        const messages: Message[] = [
            FIRST,
            typed(PROMPT),
            { role: "assistant", content: [{ toolUse }] },
            { role: "user", content: [{ toolResult: { toolUseId: "t", content: [{ text }] } }] },
        ];
        return { text, messages };
    }

    it(
        "stand at retrieval for a name or a fixed value of capture's record behind a found memory, and at the answer for what its quotation says",
        async () => {
            const quote = `Indent with tabs, ${LIMIT.now} wide.`;
            const record = {
                anchor: "head_unavailable",
                citation: "descriptor_not_found",
                message: "msg_invented",
                model: "a-model",
                quote,
                session: "ses_invented",
                source: "memory_capture",
                speaker: "user",
                stands_alone: true,
            };
            const summary = "User stated: Indent with tabs.";
            const { text, messages } = searched(summary, JSON.stringify(record));
            expect(text).toContain(`"quote":"${quote}",`);
            const required = ["true", "memory_capture", "quote", LIMIT.now];
            const rows = required.map((value, i) => row(`kept-for-search-${i}`, "labeled", value));
            const lived = { rows, leftOut: [], messages };
            expect(await lostBy("eidnara", lived, required)).toEqual({
                retrieval: 3,
                final_action: 1,
            });
            const stages = await memoryStages(armOf("eidnara", lived), "0:0", 0, PROMPT);
            for (const stage of [stages.retrieval, stages.selection]) {
                const { text: held } = stage as { text: string };
                expect(held).toContain(`User stated: Indent with tabs.\n${quote}`);
                for (const word of ["true", "memory_capture", "stands_alone", "msg_invented"])
                    expect(held).not.toContain(word);
            }
        },
        BUILDING_MS,
    );

    it(
        "stand at the answer where a found memory's own line of JSON runs past the bound at which the search cuts a text",
        async () => {
            const line = `{"retries":${LIMIT.now},"note":"${"n".repeat(1100)}"}`;
            const { text, messages } = searched(`User stated: Send this payload:\n${line}`, "");
            // The answer shows the line cut, so it is no whole JSON.
            expect(text).toMatch(
                /"note":"n+… \[truncated\] \(eidnara_memory get mem_invented reads more of it\)$/,
            );
            const lived = {
                rows: [row("kept-for-search", "labeled", LIMIT.now)],
                leftOut: [],
                messages,
            };
            expect(await lostBy("eidnara", lived, [LIMIT.now])).toEqual({ final_action: 1 });
        },
        BUILDING_MS,
    );

    it(
        "read a memory by its id as it is stored, and nothing of what the answer says beside it",
        async () => {
            const get = (content: string): Message[] => {
                const memories = [
                    { objectId: "mem_invented", category: "PROJECT_RULES", content, labeled: true },
                ];
                const answer = JSON.stringify({ action: "get", knownAsOf: 1, memories });
                const text = `§7§ ${answer}\n\n<system-reminder>\nReduce it.\n</system-reminder>`;
                const toolUse = {
                    toolUseId: "t",
                    name: "eidnara_memory",
                    input: { action: "get" },
                };
                return [
                    FIRST,
                    typed(PROMPT),
                    { role: "assistant", content: [{ toolUse }] },
                    {
                        role: "user",
                        content: [{ toolResult: { toolUseId: "t", content: [{ text }] } }],
                    },
                ];
            };
            for (const [required, content, lost] of [
                [LIMIT.now, `The limit is\n${LIMIT.now}`, { final_action: 1 }],
                ["true", "Another memory.", { retrieval: 1 }],
            ] as const) {
                const rows = [row("kept-for-search", "labeled", required)];
                const lived = { rows, leftOut: [], messages: get(content) };
                expect(await lostBy("eidnara", lived, [required])).toEqual(lost);
            }
        },
        BUILDING_MS,
    );

    it(
        "stand at one stage for either means where a read of memory gave the value",
        async () => {
            const found = `The value is ${LIMIT.now}.`;
            const result = {
                source: "memory" as const,
                content: found,
                score: 0.9,
                objectId: "mem_invented",
                category: "PROJECT_RULES",
                matchType: "exact" as const,
            };
            const search = `§3§ ${packSearchResults("value", [result], "/invented").text}`;
            const get = `§3§ ${JSON.stringify({ memories: [{ content: found }] })}`;
            const call = (name: string, text: string, input: object = {}): Message[] => [
                { role: "assistant", content: [{ toolUse: { toolUseId: "t", name, input } }] },
                {
                    role: "user",
                    content: [{ toolResult: { toolUseId: "t", content: [{ text }] } }],
                },
            ];
            const hint = `<eidnara-search-hint>\nYour memory may contain 1 related fragment:\n- ${found}\n</eidnara-search-hint>`;
            const rows = [row("kept-for-search", "labeled", LIMIT.now)];
            const turn = { id: "0:0", session: 0, turn: 0, user: found, tools: [], answer: "" };
            const eidnara = { rows, leftOut: [] };
            // Each means with the search in the task, and with one of an earlier task that the request still shows.
            for (const [memory, given, inTask, ahead] of [
                [
                    "eidnara",
                    eidnara,
                    [typed(PROMPT), ...call(SEARCH, search)],
                    [typed("Go on."), ...call(SEARCH, search), typed(PROMPT)],
                ],
                [
                    "eidnara",
                    eidnara,
                    [typed(`${PROMPT}\n\n${hint}`)],
                    // One message holds the prompt of a stopped turn and this one's.
                    [typed(`Go on.\n\n${hint}`, PROMPT)],
                ],
                [
                    "eidnara",
                    eidnara,
                    [typed(PROMPT), ...call("eidnara_memory", get, { action: "get" })],
                    [
                        typed("Go on."),
                        ...call("eidnara_memory", get, { action: "get" }),
                        typed(PROMPT),
                    ],
                ],
                [
                    "keyed",
                    { log: [turn] },
                    [typed(PROMPT), ...call("keyed_search", found)],
                    [typed("Go on."), ...call("keyed_search", found), typed(PROMPT)],
                ],
            ] as [Means, Partial<Lived>, Message[], Message[]][]) {
                const answered = { ...given, returned: ["0:0"], messages: [FIRST, ...inTask] };
                expect(await lostBy(memory, answered, [LIMIT.now])).toEqual({ final_action: 1 });
                const earlier = { ...given, messages: [FIRST, ...ahead] };
                expect(await lostBy(memory, earlier, [LIMIT.now])).toEqual({ retrieval: 1 });
            }
        },
        BUILDING_MS,
    );
});

describe.skipIf(!active)("the harness of an arm", () => {
    let proxied = () => {};
    let fixtureBin = "";

    beforeAll(async () => {
        proxied = loopbackUnproxied();
        fixtureBin = await buildDirectHostFixture();
        // Under this process's own word on npm, and outside the limit of the test.
        ensurePiInstall();
    }, BUILDING_MS);

    afterAll(() => proxied());

    /** Each spelling of `npm_config_offline` in the harness's environment where a run starts the arm of `name` with `means`. */
    async function offlineOf(name: string, means: Means): Promise<string[]> {
        const root = realpathSync(mkdtempSync(join(tmpdir(), "offline-")));
        const workdir = join(root, "work");
        mkdirSync(workdir);
        const refusing = () => Promise.reject(new Error("an arm with no prompt forwards no call"));
        const others = { sandboxDir: "", enforceWindow: false, onCall: () => undefined };
        const places = { root, resultsDir: root, workdir, fixtureBin };
        const harness = readHarness(join(import.meta.dir, "../harnesses", `${name}.json`));
        const spec = specOf(harness, means, "invented");
        const arm = makeArm(spec, { ...places, ...others, upstream: refusing });
        try {
            await arm.start();
            await arm.openSession(0);
            // The arm's own record of the process that it started, which no child of the harness is.
            const members = readFileSync(`/proc/${arm.harnessPid()}/environ`, "utf8").split("\0");
            return members.filter((of) => /^npm_config_offline=/i.test(of)).sort();
        } finally {
            await arm.stop();
            rmSync(root, { recursive: true, force: true });
        }
    }

    /** 300 s for each arm that the test starts, as the tests that start one such arm have. */
    const STARTING_MS = 3 * DRIVER_MEANS.length * 300_000;

    // Every arm that a run starts by `makeArm`: each of the driver's means in OpenCode and in Pi.
    it(
        "starts OpenCode with npm offline, and Pi with no word of its own on that",
        async () => {
            // A harness inherits this process's word on npm, so for the test that word is another than the arm's, in
            // two spellings: npm reads each, and takes the one that comes last.
            const words = { npm_config_offline: "false", NPM_CONFIG_OFFLINE: "false" };
            const inherited = ["NPM_CONFIG_OFFLINE=false", "npm_config_offline=false"];
            // A spelling of the caller's own would reach Pi's arms beside these two, so each that this process holds
            // goes for the test's duration; `withVariables` puts each back.
            const held = Object.keys(process.env).filter((of) => /^npm_config_offline$/i.test(of));
            const back = Object.fromEntries(held.map((name) => [name, process.env[name] ?? ""]));
            await withVariables({ ...back, ...words }, async () => {
                for (const name of held) if (!(name in words)) delete process.env[name];
                for (const means of DRIVER_MEANS) {
                    const own = ["npm_config_offline=true"];
                    if (HARNESS.memory.includes(means))
                        expect([means, await offlineOf("opencode", means)]).toEqual([means, own]);
                    expect([means, await offlineOf("pi", means)]).toEqual([means, inherited]);
                }
                // Where this process has no word, as the driver of an ordinary run has none, each of Pi's has none.
                for (const name of Object.keys(words)) delete process.env[name];
                for (const means of DRIVER_MEANS)
                    expect([means, await offlineOf("pi", means)]).toEqual([means, []]);
            });
        },
        STARTING_MS,
    );
});

describe.skipIf(active || !REQUIRED)("a scripted comparison in OpenCode: prerequisites", () => {
    it("are present when EIDNARA_E2E_REQUIRE_PI=1", () => {
        const reasons = `${rustPrereqs.skipReason ?? ""} ${sources.ok ? "" : sources.reason}`;
        expect(active, reasons).toBe(true);
    });
});
