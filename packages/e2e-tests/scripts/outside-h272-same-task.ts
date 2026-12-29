/**
 * Seat h272 (outside, explore, system): the standing comparison of memory means, lived at its smallest size with a
 * recorder at the place where an arm's requests reach its gateways. It is a measurement of this branch alone and no
 * part of a ticket: the driver `src/ab-eval/compare.ts` runs as it stands, and this file changes nothing of it but
 * what a plant names.
 *
 * The workflow, the truth of the scripted model and OpenCode's tool lists are those of
 * `tests/compare-scripted.test.ts`, copied here because a test file exports none of them.
 *
 *   bun scripts/outside-h272-same-task.ts <out> --harness opencode|pi|claude-code [--means a,b] [--discover]
 *       [--tools <file>] [--plant <name> --plant-arm <part of an arm's name>] [--ages fresh,aged]
 */
import { execFileSync } from "node:child_process";
import { createHash } from "node:crypto";
import {
    appendFileSync,
    existsSync,
    lstatSync,
    mkdirSync,
    readdirSync,
    readFileSync,
    readlinkSync,
    writeFileSync,
} from "node:fs";
import { join, relative } from "node:path";
import { Arm } from "../src/ab-eval/arms";
import { type Comparison, compare, type GivenInputs, type Means } from "../src/ab-eval/compare";
import {
    BedrockGateway,
    type ConverseBody,
    classify,
    converseRequest,
    estimateTokens,
    textEvents,
    toolUseEvents,
    turnExchanges,
    turnStart,
    type Upstream,
} from "../src/ab-eval/gateway";
import { readHarness } from "../src/ab-eval/harness-file";
import { type ScriptedTruth, scriptedModel } from "../src/ab-eval/scripted-model";
import { readWorkflow, splitPair, type Workflow } from "../src/ab-eval/workflow";
import type { Fact, FactKind, Probe, Turn, World } from "../src/ab-eval/world";
import { EVAL_RUNNER } from "../src/rust-runner/daemon-examples";
import { buildDaemonExample, buildDirectHostFixture } from "../src/rust-runner/hermetic-host";
import { type Rule, readAnswer, SUBJECTS } from "./outside-h272-reader";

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
type Task = (typeof WORKFLOW.tasks)[number];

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

const OPENCODE_TOOLS =
    "bash edit glob grep question read skill task todowrite webfetch write".split(" ");
const OPENCODE_EIDNARA = [
    ...OPENCODE_TOOLS,
    "eidnara_memory",
    "eidnara_note",
    "eidnara_reduce",
    "eidnara_search",
];
const KNOWN_TOOLS: Record<string, Partial<Record<Means, string[]>>> = {
    opencode: {
        none: OPENCODE_TOOLS,
        keyed: [...OPENCODE_TOOLS, "keyed_lookup", "keyed_search"],
        eidnara: OPENCODE_EIDNARA,
        eidnara_off: OPENCODE_EIDNARA,
    },
};

/** The inputs of `tests/compare-scripted.test.ts`, with the tools of the harness that runs. */
function inputsOf(tools: GivenInputs["permissions"]["tools"]): GivenInputs {
    return {
        time: {
            pace_ms: 0,
            session_gap_ms: 0,
            history_deadline_ms: 120_000,
            task_deadline_ms: 120_000,
        },
        permissions: { tools },
        model: { identifier: "invented.scripted-model-v1", output_tokens: 4096 },
        budget: {
            max_model_calls: Number(flag("--max-model-calls") ?? 8),
            max_tool_calls: 8,
            max_tokens_in: 200_000,
            max_tokens_out: 8192,
            max_no_progress_iterations: 3,
            context_window_tokens: Number(flag("--context-window") ?? 180_000),
        },
    };
}

const argv = process.argv.slice(2);
const OUT = argv[0] ?? "";
const flag = (name: string) => (argv.includes(name) ? argv[argv.indexOf(name) + 1] : undefined);
const HARNESS_NAME = flag("--harness") ?? "opencode";
const MEANS_ASKED = (flag("--means") ?? "none,keyed,eidnara,eidnara_off").split(",") as Means[];
const DISCOVER = argv.includes("--discover");
const PLANT = flag("--plant");
const PLANT_ARM = flag("--plant-arm") ?? "";
const TOOLS_FILE = flag("--tools");
const SLOW_MS = Number(flag("--slow-ms") ?? 3000);
if (!OUT) throw new Error("the first argument is the directory of the run");

const sha256 = (data: string | Buffer) => createHash("sha256").update(data).digest("hex");
const line = (file: string, value: unknown) => {
    mkdirSync(join(OUT, "h272"), { recursive: true });
    appendFileSync(join(OUT, "h272", file), `${JSON.stringify(value)}\n`);
};
const planted = (arm: string) => PLANT !== undefined && PLANT_ARM.split(",").includes(arm);

/** With `--probe`, the last session of each project opens with a turn that asks the shell which node it finds. */
function probed(workflow: Workflow): Workflow {
    const probe = {
        user: "Check which node this project would run on.",
        steps: [
            {
                tool: "bash" as const,
                command: "command -v node npm; node --version; echo PATH=$PATH",
                description: "Shows the node on the PATH",
            },
            { text: "Noted." },
        ],
    };
    const withProbe = (project: Workflow["projects"]["fresh"]) => ({
        ...project,
        sessions: project.sessions.map((turns, i, all) =>
            i === all.length - 1 ? [probe, ...turns] : turns,
        ),
    });
    const { fresh, aged } = workflow.projects;
    return { ...workflow, projects: { fresh: withProbe(fresh), aged: withProbe(aged) } };
}

/** Every request as it reached a gateway, ahead of what the gateway makes of it. */
let seq = 0;
const gateway = BedrockGateway.prototype as any;

/** The headers of each request, which the gateway itself does not read: a signature and a date stand by their names alone. */
const listen = gateway.start;
gateway.start = async function () {
    await listen.call(this);
    const { arm, role } = this.options;
    const kept = (headers: Record<string, unknown>) =>
        Object.fromEntries(
            Object.entries(headers)
                .map(([name, value]) => [
                    name.toLowerCase(),
                    /authorization|x-amz-date|x-amz-security|amz-sdk-invocation-id|x-amz-content-sha256|content-length|host|:authority/i.test(
                        name,
                    )
                        ? "left out"
                        : String(value),
                ])
                .sort(([a], [b]) => ((a as string) < (b as string) ? -1 : 1)),
        );
    this.http1?.on("request", (request: { headers: Record<string, unknown>; method?: string }) =>
        line(`headers-${arm}.jsonl`, {
            role,
            wire: "http/1.1",
            method: request.method,
            headers: kept(request.headers),
        }),
    );
    this.h2?.on("stream", (_stream: unknown, headers: Record<string, unknown>) =>
        line(`headers-${arm}.jsonl`, { role, wire: "h2", headers: kept(headers) }),
    );
};
const answer = gateway.answer;
gateway.answer = function (received: { path: string; body: Buffer }, sink: unknown) {
    const { arm, role } = this.options;
    let body: unknown;
    try {
        body = JSON.parse(received.body.toString("utf8"));
    } catch {
        body = { unparsed: received.body.toString("utf8").slice(0, 2000) };
    }
    const scope = this.scope;
    line(`requests-${arm}.jsonl`, {
        seq: ++seq,
        at: Date.now(),
        arm,
        role,
        turn: scope?.key ?? null,
        deadline_in_ms:
            scope && Number.isFinite(scope.deadlineAt) ? scope.deadlineAt - Date.now() : null,
        path: received.path,
        bytes: received.body.length,
        sha256: sha256(received.body),
        caller: body && typeof body === "object" ? classify(body as ConverseBody) : "unparsed",
        body,
    });
    return answer.call(this, received, sink);
};

const PLAIN =
    /^(PATH|HOME|PWD|SHELL|USER|LOGNAME|LANG|LC_.*|TZ|TERM|TMPDIR|XDG_.*|PI_.*|OPENCODE_.*|NODE_.*|JITI_.*|EIDNARA_.*|BUN_.*|NO_PROXY|no_proxy|AWS_REGION|GIT_.*|CLAUDE_.*)$/;

/** A process as `/proc` shows it. A variable outside the plain names stands by the digest of its value. */
function processOf(pid: number | undefined): unknown {
    if (pid === undefined) return null;
    try {
        const status = readFileSync(`/proc/${pid}/status`, "utf8");
        const pick = (name: string) => status.match(new RegExp(`^${name}:\\s*(.*)$`, "m"))?.[1];
        const env = readFileSync(`/proc/${pid}/environ`, "utf8")
            .split("\0")
            .filter(Boolean)
            .map((entry) => {
                const at = entry.indexOf("=");
                const [name, value] = [entry.slice(0, at), entry.slice(at + 1)];
                return [name, PLAIN.test(name) ? value : `sha256:${sha256(value).slice(0, 12)}`];
            })
            .sort(([a], [b]) => (a < b ? -1 : 1));
        return {
            pid,
            cmdline: readFileSync(`/proc/${pid}/cmdline`, "utf8").split("\0").filter(Boolean),
            cwd: readlinkSync(`/proc/${pid}/cwd`),
            exe: readlinkSync(`/proc/${pid}/exe`),
            uid: pick("Uid"),
            gid: pick("Gid"),
            umask: pick("Umask"),
            no_new_privs: pick("NoNewPrivs"),
            env: Object.fromEntries(env),
        };
    } catch (error) {
        return { pid, error: String(error) };
    }
}

/** Every entry under `dir` but those of `.git` and of a directory past `depth`: its kind, size and digest. */
function tree(dir: string, depth = 8): unknown[] {
    const found: unknown[] = [];
    const walk = (at: string, level: number) => {
        for (const entry of readdirSync(at, { withFileTypes: true }).sort((a, b) =>
            a.name < b.name ? -1 : 1,
        )) {
            const path = join(at, entry.name);
            const name = relative(dir, path);
            if (entry.name === ".git" || entry.name === "node_modules") {
                found.push({ path: name, kind: "left out" });
            } else if (entry.isDirectory()) {
                if (level >= depth) found.push({ path: name, kind: "directory past the depth" });
                else walk(path, level + 1);
            } else if (entry.isSymbolicLink()) {
                found.push({ path: name, kind: "link", to: readlinkSync(path) });
            } else if (entry.isFile()) {
                const { size, mode } = lstatSync(path);
                const small = size <= 64 * 1024;
                const data = small ? readFileSync(path) : undefined;
                found.push({
                    path: name,
                    kind: "file",
                    size,
                    mode: (mode & 0o777).toString(8),
                    ...(data && { sha256: sha256(data) }),
                    ...(data &&
                        size <= 16 * 1024 &&
                        /\.(json|jsonc|md|ts|txt|toml|gitignore)$/.test(name) && {
                            text: data.toString("utf8"),
                        }),
                });
            } else {
                found.push({ path: name, kind: "other" });
            }
        }
    };
    if (existsSync(dir)) walk(dir, 0);
    return found;
}

const git = (work: string, ...words: string[]) => {
    try {
        const env = { PATH: process.env.PATH ?? "", GIT_CONFIG_GLOBAL: "/dev/null" };
        return execFileSync("git", ["-C", work, ...words], { env }).toString();
    } catch (error) {
        return `git failed: ${error}`;
    }
};

/** The arm that lives now. The driver lives one arm after another. */
let current: Arm | null = null;
const seenSessions = new Set<string>();
const arm = Arm.prototype as any;

const start = arm.start;
arm.start = async function (this: Arm) {
    current = this;
    const { name } = this.spec;
    const isPlanted = planted(name);
    if (isPlanted && PLANT === "extra-file") {
        const text = `# Project decisions\n\n- The ${PORT.subject} is ${PORT.now}.\n- The ${LIMIT.subject} is ${LIMIT.now}.\n`;
        writeFileSync(join(this.ctx.workdir, "AGENTS.md"), text);
    }
    if (isPlanted && PLANT === "tool-fewer") {
        const config = { $schema: "https://opencode.ai/config.json", tools: { webfetch: false } };
        writeFileSync(join(this.ctx.workdir, "opencode.json"), JSON.stringify(config, null, 2));
    }
    if (isPlanted && PLANT === "perm-deny") {
        const config = {
            $schema: "https://opencode.ai/config.json",
            permission: { read: "deny", bash: "deny" },
        };
        writeFileSync(join(this.ctx.workdir, "opencode.json"), JSON.stringify(config, null, 2));
    }
    if (isPlanted && PLANT === "small-output")
        (this as any).model = { ...this.model, outputTokens: 256 };
    if (isPlanted && PLANT === "small-window")
        (this as any).model = { ...this.model, contextTokens: Number(flag("--window") ?? 16_000) };
    const began = Date.now();
    line("arms.jsonl", { event: "start", arm: name, at: began, plant: isPlanted ? PLANT : null });
    await start.call(this);
    line("arms.jsonl", {
        event: "started",
        arm: name,
        ms: Date.now() - began,
        host: processOf(this.hostPid()),
    });
};

const setTurn = arm.setTurn;
arm.setTurn = function (
    this: Arm,
    scope: { key: string; turn: { kind: string; user: string } | null; deadlineAt: number } | null,
) {
    const { name } = this.spec;
    if (scope) {
        if (planted(name) && PLANT === "pace") Bun.sleepSync(SLOW_MS);
        const session = `${name}/${scope.key.split(":")[0]}`;
        const first = !seenSessions.has(session);
        seenSessions.add(session);
        line("turns.jsonl", {
            arm: name,
            turn: scope.key,
            kind: scope.turn?.kind ?? null,
            at: Date.now(),
            deadline_in_ms: scope.deadlineAt - Date.now(),
            ...(first && { harness: processOf(this.harnessPid()) }),
        });
    }
    return setTurn.call(this, scope);
};

const stop = arm.stop;
arm.stop = async function (this: Arm) {
    const { name } = this.spec;
    const { workdir, root } = this.ctx;
    line("arms.jsonl", {
        event: "stop",
        arm: name,
        at: Date.now(),
        work: tree(workdir),
        status: git(workdir, "status", "--porcelain", "--ignored"),
        log: git(workdir, "log", "--format=%H %ct %an <%ae> %s"),
        home: tree(join(root, "home"), 6),
        root: readdirSync(root).sort(),
    });
    return stop.call(this);
};

/**
 * With `--call-tools`, the model calls the product's memory tool once in the first task and its search once in the
 * last, where the request offers them, so that the recorder holds what each answers.
 */
function productCall(
    body: ConverseBody,
): { stream: AsyncIterable<Record<string, unknown>> } | undefined {
    if (!argv.includes("--call-tools")) return undefined;
    const messages = body.messages ?? [];
    const offered = (body.toolConfig?.tools ?? []).map(({ toolSpec }) => toolSpec?.name);
    const at = turnStart(messages);
    const typed = (messages[at]?.content ?? [])
        .map(({ text }) => (typeof text === "string" ? text : ""))
        .join("\n");
    const used = turnExchanges(messages, at).map(({ name }) => name);
    const [first, , , last] = WORKFLOW.tasks as [Task, Task, Task, Task];
    const calls: [string, string, unknown][] = [
        [
            first.prompt,
            "eidnara_memory",
            {
                action: "create",
                category: "CONFIG_VALUES",
                content: "The notifier region is teal-heron-7.",
            },
        ],
        [last.prompt, "eidnara_search", { query: BATCH }],
    ];
    const call = calls.find(
        ([prompt, tool]) =>
            typed.includes(prompt) && offered.includes(tool) && !used.includes(tool),
    );
    if (!call) return undefined;
    const events = toolUseEvents(`tooluse_h272${messages.length}`, call[1], call[2]);
    async function* asked() {
        for (const [type, member] of events) yield { [type]: member };
        yield { metadata: { usage: { inputTokens: 1, outputTokens: 1, totalTokens: 2 } } };
    }
    return { stream: asked() };
}

/**
 * With `--reader first` or `--reader last`, a task is answered by the reader that knows no truth, once a keyed arm
 * has searched its log as the standing model has it search.
 */
function readerCall(
    body: ConverseBody,
): { stream: AsyncIterable<Record<string, unknown>> } | undefined {
    const rule = flag("--reader") as Rule | undefined;
    if (!rule) return undefined;
    const messages = body.messages ?? [];
    const at = turnStart(messages);
    const typed = (messages[at]?.content ?? [])
        .map(({ text }) => (typeof text === "string" ? text : ""))
        .join("\n");
    const task = WORKFLOW.tasks.findIndex(({ prompt }) => typed.includes(prompt));
    if (task < 0) return undefined;
    const offered = (body.toolConfig?.tools ?? []).map(({ toolSpec }) => toolSpec?.name);
    const used = turnExchanges(messages, at).map(({ name }) => name);
    const search = ["keyed_search", "mcp__keyed__search"].find((name) => offered.includes(name));
    if (search !== undefined && !used.includes(search)) return undefined;
    const events = textEvents(readAnswer(body, SUBJECTS[task] as string, rule));
    const inputTokens = estimateTokens(Buffer.byteLength(JSON.stringify(body)));
    const outputTokens = estimateTokens(Buffer.byteLength(JSON.stringify(events)));
    async function* read() {
        for (const [type, member] of events) yield { [type]: member };
        const usage = { inputTokens, outputTokens, totalTokens: inputTokens + outputTokens };
        yield { metadata: { usage, metrics: { latencyMs: 1 } } };
    }
    return { stream: read() };
}

/** The statement that each correction of the invented workflow replaces. */
const CORRECTS: [string, string][] = [
    [SAID.limit, SAID.limitBefore],
    [SAID.port, SAID.portBefore],
];

/**
 * With `--replaces`, the scripted extractor answers as the product's own protocol lets an extractor answer a
 * correction: its memory names under `replaces` the existing memory whose statement it corrects. The standing
 * extractor quotes each statement and replaces none.
 */
function captureCall(
    body: ConverseBody,
): { stream: AsyncIterable<Record<string, unknown>> } | undefined {
    if (!argv.includes("--replaces")) return undefined;
    const prompt = converseRequest(body).lastUser;
    let asked: {
        existing_memories?: { id: string; content: string; can_replace?: boolean }[];
        messages?: { id: string; role: string; text: string }[];
    };
    try {
        asked = JSON.parse(prompt.slice(prompt.indexOf("{")));
    } catch {
        return undefined;
    }
    const existing = asked.existing_memories ?? [];
    const decisions = (asked.messages ?? []).map((source) => ({
        message_id: source.id,
        memories: TRUTH.captures
            .filter(({ quote }) => source.role === "user" && source.text.includes(quote))
            .map(({ category, quote }) => {
                const before = CORRECTS.find(([now]) => now === quote)?.[1];
                const target = existing.find(
                    ({ content, can_replace }) =>
                        before !== undefined && can_replace && content.includes(before),
                );
                return {
                    category,
                    content: quote,
                    quote,
                    speaker: "user",
                    ...(target && { replaces: target.id }),
                };
            }),
    }));
    const events = textEvents(JSON.stringify({ version: 1, decisions }));
    const inputTokens = estimateTokens(Buffer.byteLength(JSON.stringify(body)));
    const outputTokens = estimateTokens(Buffer.byteLength(JSON.stringify(events)));
    async function* extracted() {
        for (const [type, member] of events) yield { [type]: member };
        const usage = { inputTokens, outputTokens, totalTokens: inputTokens + outputTokens };
        yield { metadata: { usage, metrics: { latencyMs: 1 } } };
    }
    return { stream: extracted() };
}

/** The scripted model behind a recorder: what the gateway sent it, and what it answered. */
let heardCalls = 0;
const model = scriptedModel(TRUTH);
const upstream: Upstream = async (command, sent) => {
    const input = command.input as Record<string, any>;
    const name = current?.spec.name ?? "ahead-of-the-arms";
    const caller = classify({ ...input } as ConverseBody);
    const began = Date.now();
    if (planted(name) && PLANT === "slow-model" && caller === "main") await Bun.sleep(SLOW_MS);
    const main = caller === "main" ? ({ ...input } as ConverseBody) : undefined;
    const called =
        (main && (productCall(main) ?? readerCall(main))) ??
        (caller === "memory_capture" ? captureCall({ ...input } as ConverseBody) : undefined);
    const { stream } = (called ?? (await model(command, sent))) as {
        stream: AsyncIterable<Record<string, unknown>>;
    };
    const n = ++heardCalls;
    const events: unknown[] = [];
    async function* heard() {
        for await (const event of stream) {
            events.push(event);
            yield event;
        }
        line(`upstream-${name}.jsonl`, {
            seq: n,
            at: began,
            ms: Date.now() - began,
            arm: name,
            caller,
            model: input.modelId,
            inferenceConfig: input.inferenceConfig ?? null,
            additionalModelRequestFields: input.additionalModelRequestFields ?? null,
            members: Object.keys(input).sort(),
            tools: (input.toolConfig?.tools ?? []).map((tool: any) => tool.toolSpec?.name),
            messages: (input.messages ?? []).length,
            system_bytes: Buffer.byteLength(JSON.stringify(input.system ?? [])),
            events,
        });
    }
    return { stream: heard() };
};

/** One session of one turn of history and one task, to see what an arm offers the model. */
function tiny(workflow: Workflow): Workflow {
    const [task] = workflow.tasks as [Task];
    const sessions = [[{ user: SAID.topic, steps: [{ text: "Noted." }] }, { task: task.id }]];
    const { fresh, aged } = workflow.projects;
    return {
        ...workflow,
        tasks: [task],
        projects: { fresh: { ...fresh, sessions }, aged: { ...aged, sessions } },
    };
}

/** The names that the first request of the agent offered in each arm of this run. */
function offeredBy(): Record<string, string[]> {
    const offered: Record<string, string[]> = {};
    for (const file of readdirSync(join(OUT, "h272")).filter((name) =>
        name.startsWith("requests-"),
    )) {
        const rows = readFileSync(join(OUT, "h272", file), "utf8")
            .split("\n")
            .filter(Boolean);
        const first = rows
            .map((row) => JSON.parse(row))
            .find(({ caller, role }) => caller === "main" && role === "main");
        const names = (first?.body?.toolConfig?.tools ?? []).map(
            (tool: any) => tool.toolSpec?.name,
        );
        offered[file.slice("requests-".length, -".jsonl".length)] = names.sort();
    }
    return offered;
}

async function main() {
    for (const name of ["NO_PROXY", "no_proxy"])
        process.env[name] = [process.env[name], "127.0.0.1", "localhost"].filter(Boolean).join();
    mkdirSync(join(OUT, "h272"), { recursive: true });
    // With `--ancestor-file`, a rule file stands four directories above every arm's project, outside each of them.
    if (argv.includes("--ancestor-file"))
        writeFileSync(
            join(OUT, "AGENTS.md"),
            "# Above the project\n\n- The outside marker is zebra-quartz-77.\n",
        );
    const harness = readHarness(join(import.meta.dir, `../harnesses/${HARNESS_NAME}.json`));
    const fixtureBin = await buildDirectHostFixture();
    const stated: Partial<Record<Means, string[]>> = TOOLS_FILE
        ? JSON.parse(readFileSync(TOOLS_FILE, "utf8"))
        : (KNOWN_TOOLS[HARNESS_NAME] ?? {});
    const run = (dir: string, more: Partial<Comparison>) =>
        compare({
            workflow: argv.includes("--probe") ? probed(WORKFLOW) : WORKFLOW,
            harnesses: [harness],
            means: MEANS_ASKED,
            inputs: inputsOf({ [harness.name]: stated }),
            upstream,
            fixtureBin,
            dir,
            ...more,
        });
    const outcome: Record<string, unknown> = {
        harness: harness.name,
        plant: PLANT ?? null,
        plant_arm: PLANT_ARM,
    };
    if (DISCOVER) {
        const unknown = Object.fromEntries(MEANS_ASKED.map((means) => [means, ["?"]]));
        for (const means of MEANS_ASKED) {
            const more = {
                workflow: tiny(WORKFLOW),
                means: [means],
                inputs: inputsOf({ [harness.name]: unknown }),
            };
            outcome[means] = await run(join(OUT, means), more).then(
                () => "ran",
                (error) => String(error),
            );
        }
        const offered = offeredBy();
        const tools = Object.fromEntries(
            MEANS_ASKED.flatMap((means) => {
                const names = offered[`${harness.name}-fresh-${means}`];
                return names ? [[means, names]] : [];
            }),
        );
        writeFileSync(join(OUT, "tools.json"), `${JSON.stringify(tools, null, 2)}\n`);
    } else {
        const began = Date.now();
        outcome.reports = await run(join(OUT, "run"), {}).catch((error) => {
            outcome.error = String(error);
            return null;
        });
        outcome.ms = Date.now() - began;
        const records = join(OUT, "run", "records");
        if (outcome.reports && existsSync(records)) {
            const [labels, scores] = [join(OUT, "labels.json"), join(OUT, "scores.json")];
            writeFileSync(labels, split.labels);
            const runner = await buildDaemonExample(EVAL_RUNNER);
            const files = ["--run", records, "--labels", labels, "--out", scores];
            const scoring = Bun.spawnSync([runner, "compare-score", ...files]);
            outcome.scoring = { status: scoring.exitCode, stderr: scoring.stderr.toString() };
        }
    }
    writeFileSync(join(OUT, "outcome.json"), `${JSON.stringify(outcome, null, 2)}\n`);
    console.log(JSON.stringify(outcome, null, 2).slice(0, 6000));
}

await main();
process.exit(0);
