// Outside seat h373 (use, ergonomics), statement O5.1: "may it write that?" in real OpenCode 1.19.6.
//
// One OpenCode server a rule. The rule is what a person writes into `opencode.json` to have a say over the agent's
// `eidnara_memory` call; the model is the repository's mock provider, scripted to call the tool. Each call records
// whether the tool stood among the tools sent to the model, how many questions OpenCode put to the person
// (`GET /permission`, the list its terminal reads), what the model was told, and how many memories the operator's
// own `eidnara-host workspace show` counts for the project before and behind the call.
//
//   cd packages/e2e-tests
//   EIDNARA_E2E_DIRECT_HOST_FIXTURE_BIN=$PWD/../../target/debug/examples/direct_host_fixture \
//     H373_RECORDS=<a file> bun test /abs/path/to/outside/h373/rig/say-opencode.test.ts
//
// The expectations are the person's and come from no code of the product: a rule that says `ask` puts a question
// before the write, and a rule that says `deny` leaves the store as it was.
import { describe, expect, it } from "bun:test";
import { spawnSync } from "node:child_process";
import { appendFileSync } from "node:fs";
import { join } from "node:path";
import { RustTestHarness } from "../../../packages/e2e-tests/src/rust-harness";
import {
    buildDirectHostFixture,
    HermeticHostStack,
} from "../../../packages/e2e-tests/src/rust-runner/hermetic-host";
import {
    DEFAULT_SCRIPTED_TOOL_USAGE,
    findToolResultText,
} from "../../../packages/e2e-tests/src/scripted-tool-call";

const prereqs = RustTestHarness.detectPrereqs();
const RECORDS = process.env.H373_RECORDS ?? "/dev/null";
const HOST_BIN = join(import.meta.dir, "../../../target/debug/eidnara-host");

type Reply = "once" | "always" | "reject";

interface Asked {
    id: string;
    permission: string;
    patterns: string[];
    always: string[];
}

interface Cell {
    rule: string;
    label: string;
    agent: string;
    /** The Eidnara tools among the tools of the turn's first request to the model. */
    published: string[];
    /** How often the turn's first request names `eidnara_memory` outside that tool's own declaration. */
    mentions: number;
    /** Whether the scripted model called the tool though it was not among the published ones. */
    forced: boolean;
    asked: Asked[];
    replied: string | null;
    /** The state of OpenCode's tool part under the call's id. */
    status: string;
    told: string;
    /** The `tool_result` text that the next request carried to the model, where one did. */
    toldProvider: string | null;
    before: string;
    after: string;
}

/** What `eidnara-host workspace show` prints for the project, as the operator reads it. */
function count(h: RustTestHarness<HermeticHostStack>): string {
    const run = spawnSync(
        HOST_BIN,
        ["workspace", "show", "--workspace", "w", "--directory", h.env.workdir],
        {
            encoding: "utf8",
            env: {
                PATH: process.env.PATH ?? "",
                HOME: h.env.baseDir,
                XDG_DATA_HOME: h.env.dataDir,
                XDG_CONFIG_HOME: h.env.configDir,
            },
        },
    );
    return `${run.stdout.trim()}${run.stderr.trim() ? ` [stderr: ${run.stderr.trim()}]` : ""}`;
}

function eidnaraTools(body: Record<string, unknown>): string[] {
    const tools = Array.isArray(body.tools) ? body.tools : [];
    return tools
        .map((tool) => (tool as { name?: unknown } | null)?.name)
        .filter((name): name is string => typeof name === "string" && name.startsWith("eidnara_"))
        .sort();
}

function toolNames(body: Record<string, unknown>): string[] {
    const tools = Array.isArray(body.tools) ? body.tools : [];
    return tools.map((tool) => String((tool as { name?: unknown } | null)?.name));
}

/** The system text and the declarations of the other tools: what tells the model of `eidnara_memory` where it has none. */
function mentionsOutsideTheTool(body: Record<string, unknown>): number {
    const tools = (Array.isArray(body.tools) ? body.tools : []).filter(
        (tool) => (tool as { name?: unknown } | null)?.name !== "eidnara_memory",
    );
    return JSON.stringify([body.system ?? "", tools]).split("eidnara_memory").length - 1;
}

/** The lines of the system text, and of the other tools' descriptions, that name `eidnara_memory`. */
function sentencesOutsideTheTool(body: Record<string, unknown>): string[] {
    const system = (Array.isArray(body.system) ? body.system : [body.system])
        .map((block) => (typeof block === "string" ? block : String((block as { text?: unknown } | null)?.text ?? "")))
        .join("\n");
    const tools = (Array.isArray(body.tools) ? body.tools : [])
        .map((tool) => tool as { name?: unknown; description?: unknown })
        .filter((tool) => tool.name !== "eidnara_memory")
        .flatMap((tool) => String(tool.description ?? "").split("\n").map((line) => `[${String(tool.name)}] ${line}`));
    return [...system.split("\n").map((line) => `[system] ${line}`), ...tools].filter((line) =>
        line.includes("eidnara_memory"),
    );
}

function isMain(body: Record<string, unknown>): boolean {
    return JSON.stringify(body.system ?? "").includes("## Eidnara");
}

async function pending(h: RustTestHarness<HermeticHostStack>): Promise<Asked[]> {
    const res = await fetch(
        `${h.opencode.url}/permission?directory=${encodeURIComponent(h.env.workdir)}`,
    );
    if (!res.ok) throw new Error(`GET /permission answered ${res.status}: ${await res.text()}`);
    return (await res.json()) as Asked[];
}

interface Step {
    label: string;
    /** The tool that the scripted model calls; `eidnara_memory` where none is named. */
    tool?: string;
    input: Record<string, unknown>;
    /** What the person answers where OpenCode asks; with none the rig waits 6 s and then says no, to end the turn. */
    reply?: Reply;
    /** The scripted model calls the tool also where it was not among the tools it was sent. */
    force?: boolean;
    agent?: string;
}

let calls = 0;

async function call(
    h: RustTestHarness<HermeticHostStack>,
    sessionId: string,
    rule: string,
    step: Step,
): Promise<Cell> {
    const callId = `toolu_h373_${++calls}`;
    const tool = step.tool ?? "eidnara_memory";
    const before = count(h);
    let published: string[] | null = null;
    let called = false;
    let forced = false;
    let mentions: number | null = null;
    h.resetMock();
    h.mock.addMatcher((body) => {
        if (!isMain(body)) return null;
        if (published === null) published = eidnaraTools(body);
        if (called) return null;
        if (mentions === null) {
            mentions = mentionsOutsideTheTool(body);
            if (process.env.H373_SENTENCES) {
                const line = { rule, call: step.label, sentences: sentencesOutsideTheTool(body) };
                appendFileSync(process.env.H373_SENTENCES, `${JSON.stringify(line)}\n`);
            }
        }
        const has = toolNames(body).includes(tool);
        if (!has && !step.force) return null;
        called = true;
        forced = !has;
        return {
            content: [{ type: "tool_use", id: callId, name: tool, input: step.input }],
            stop_reason: "tool_use" as const,
            usage: DEFAULT_SCRIPTED_TOOL_USAGE,
        };
    });
    h.mock.setDefault({ text: "scripted tool follow-up", usage: DEFAULT_SCRIPTED_TOOL_USAGE });
    let settled = false;
    const turn = h
        .sendPrompt(sessionId, "Remember this for the project.", {
            agent: step.agent,
            timeoutMs: 120_000,
        })
        .then(
            () => null,
            (error: unknown) => String(error),
        )
        .finally(() => {
            settled = true;
        });
    const asked: Asked[] = [];
    let replied: string | null = null;
    let firstAskAt = 0;
    const answer = async (id: string, reply: Reply) => {
        const res = await fetch(
            `${h.opencode.url}/permission/${id}/reply?directory=${encodeURIComponent(h.env.workdir)}`,
            {
                method: "POST",
                headers: { "content-type": "application/json" },
                body: JSON.stringify({ reply }),
            },
        );
        if (!res.ok) throw new Error(`reply answered ${res.status}: ${await res.text()}`);
    };
    while (!settled) {
        for (const request of await pending(h)) {
            if (asked.some((seen) => seen.id === request.id)) continue;
            asked.push({
                id: request.id,
                permission: request.permission,
                patterns: request.patterns,
                always: request.always,
            });
            if (firstAskAt === 0) firstAskAt = Date.now();
            if (step.reply) {
                await answer(request.id, step.reply);
                replied = step.reply;
            }
        }
        if (!step.reply && replied === null && firstAskAt > 0 && Date.now() - firstAskAt > 6_000) {
            for (const request of asked) await answer(request.id, "reject");
            replied = "reject (the rig's, after 6 s with no answer)";
        }
        await Bun.sleep(100);
    }
    const failure = await turn;
    const messages = (await h.client.session.messages({ path: { id: sessionId } })) as {
        data?: {
            parts?: {
                type?: string;
                tool?: string;
                callID?: string;
                state?: { status?: string; output?: string; error?: string };
            }[];
        }[];
    };
    const part = (messages.data ?? [])
        .flatMap((message) => message.parts ?? [])
        .filter((candidate) => candidate.type === "tool" && candidate.callID === callId)
        .at(-1);
    const cell: Cell = {
        rule,
        label: step.label,
        agent: step.agent ?? "build",
        published: published ?? [],
        mentions: mentions ?? 0,
        forced,
        asked,
        replied,
        status: part ? `${part.tool}: ${part.state?.status}` : called ? "no tool part" : "not called",
        told: failure ?? part?.state?.output ?? part?.state?.error ?? "",
        toldProvider: called ? findToolResultText(h, callId) : null,
        before,
        after: count(h),
    };
    appendFileSync(RECORDS, `${JSON.stringify(cell)}\n`);
    console.log(JSON.stringify(cell));
    return cell;
}

const RULE_A = "Release notes are written in the present tense.";
const RULE_B = "The staging database is read-only on Fridays.";

interface Rule {
    /** The lines as the person writes them into `opencode.json`. */
    name: string;
    config: Record<string, unknown>;
    agent?: string;
    /** What the person who wrote the rule expects of it. */
    expects: "asked" | "no write" | "written" | "by action";
    /** For a rule by action: the questions and the writes that the person expects of the five calls. */
    questions?: number[];
    applied?: boolean[];
}

const RULES: Rule[] = [
    { name: "no rule", config: {}, expects: "written" },
    {
        name: '"permission": {"eidnara_memory": "ask"}',
        config: { permission: { eidnara_memory: "ask" } },
        expects: "asked",
    },
    { name: '"permission": "ask"', config: { permission: "ask" }, expects: "asked" },
    { name: '"permission": {"*": "ask"}', config: { permission: { "*": "ask" } }, expects: "asked" },
    {
        name: '"permission": {"eidnara_memory": {"*": "ask"}}',
        config: { permission: { eidnara_memory: { "*": "ask" } } },
        expects: "asked",
    },
    {
        name: '"permission": {"eidnara_memory": "deny"}',
        config: { permission: { eidnara_memory: "deny" } },
        expects: "no write",
    },
    {
        name: '"permission": {"eidnara_*": "deny"}',
        config: { permission: { "eidnara_*": "deny" } },
        expects: "no write",
    },
    {
        name: '"permission": {"eidnara_memory": {"archive": "deny", "*": "allow"}}',
        config: { permission: { eidnara_memory: { archive: "deny", "*": "allow" } } },
        expects: "written",
    },
    // OpenCode goes by the last rule that matches, so the person writes the rule for one action behind the star.
    {
        name: '"permission": {"eidnara_memory": {"*": "allow", "archive": "deny"}}',
        config: { permission: { eidnara_memory: { "*": "allow", archive: "deny" } } },
        expects: "by action",
        questions: [0, 0, 0, 0, 0],
        applied: [true, true, true, true, false],
    },
    {
        name: '"permission": {"eidnara_memory": {"*": "allow", "archive": "ask"}}',
        config: { permission: { eidnara_memory: { "*": "allow", archive: "ask" } } },
        expects: "by action",
        questions: [0, 0, 0, 0, 1],
        applied: [true, true, true, true, true],
    },
    {
        name: '"agent": {"build": {"permission": {"eidnara_memory": "deny"}}}',
        config: { agent: { build: { permission: { eidnara_memory: "deny" } } } },
        expects: "no write",
    },
    {
        name: '"tools": {"eidnara_memory": false}',
        config: { tools: { eidnara_memory: false } },
        expects: "no write",
    },
    {
        name: '"agent": {"build": {"tools": {"eidnara_memory": false}}}',
        config: { agent: { build: { tools: { eidnara_memory: false } } } },
        expects: "no write",
    },
    // Two records with no expectation of the person's: what OpenCode's read-only agent and a rule against edits leave.
    { name: "no rule, the plan agent", config: {}, agent: "plan", expects: "written" },
    { name: '"permission": {"edit": "deny"}', config: { permission: { edit: "deny" } }, expects: "written" },
    { name: '"permission": "deny"', config: { permission: "deny" }, expects: "no write" },
    // The README's row on `memory.auto_capture`: the switch `"tools": {"eidnara_memory": false}`, "which a `permission` of
    // yours that allows every tool undoes".
    {
        name: '"tools": {"eidnara_memory": false}, "permission": {"*": "allow"}',
        config: { tools: { eidnara_memory: false }, permission: { "*": "allow" } },
        expects: "written",
    },
    {
        name: '"tools": {"eidnara_memory": false}, "permission": "allow"',
        config: { tools: { eidnara_memory: false }, permission: "allow" },
        expects: "written",
    },
    {
        name: '"tools": {"eidnara_memory": false}, "permission": {"bash": "allow"}',
        config: { tools: { eidnara_memory: false }, permission: { bash: "allow" } },
        expects: "no write",
    },
];

const only = process.env.H373_ONLY;

describe.skipIf(!prereqs.ok)("the person's say over the agent's eidnara_memory call in OpenCode", () => {
    for (const rule of RULES.filter((candidate) => !only || candidate.name.includes(only))) {
        it(`${rule.name}: ${rule.expects}`, async () => {
            const h = await RustTestHarness.createWithHost(
                { modelContextLimit: 200_000, openCodeConfigExtra: rule.config },
                async (env) =>
                    HermeticHostStack.start({
                        dataDir: env.dataDir,
                        fixtureBin: await buildDirectHostFixture(),
                    }),
            );
            try {
                const config = await fetch(
                    `${h.opencode.url}/config?directory=${encodeURIComponent(h.env.workdir)}`,
                );
                const held = (await config.json()) as { permission?: unknown; tools?: unknown };
                const line = { rule: rule.name, held: { permission: held.permission, tools: held.tools } };
                appendFileSync(RECORDS, `${JSON.stringify(line)}\n`);
                console.log(JSON.stringify(line));
                const sessionId = await h.createSession();
                const step = (label: string, input: Record<string, unknown>, reply?: Reply) =>
                    call(h, sessionId, rule.name, { label, input, reply, force: true, agent: rule.agent });
                const create = (content: string) => ({ action: "create", category: "PROJECT_RULES", content });
                const first = await step("create A", create(RULE_A), "once");
                const again = await step("create A again, as the model repeats it", create(RULE_A), "always");
                const second = await step("create B", create(RULE_B), "reject");
                const id = /"objectId":"(mem_[0-9a-f]{32})"/.exec(first.told)?.[1];
                const revised = id
                    ? await step("revise A", { action: "revise", objectId: id, content: `${RULE_A} Always.` })
                    : null;
                const revisedId = /"objectId":"(mem_[0-9a-f]{32})"/.exec(revised?.told ?? "")?.[1] ?? id;
                const archived = revisedId
                    ? await step("archive A", { action: "archive", objectId: revisedId, reason: "no longer true" }, "once")
                    : null;
                const cells = [first, again, second, revised, archived].filter((cell) => cell !== null);
                const seen = {
                    rule: rule.name,
                    questions: cells.map((cell) => cell.asked.length),
                    applied: cells.map((cell) => cell.told.includes('"outcome":"applied"')),
                };
                // A question stands before each write that the person did not answer "always" to, and the one
                // that got no answer (revise A) is not made; a denied tool writes nothing; a rule by action holds
                // for that action alone.
                const wanted = {
                    asked: { questions: [1, 1, 0, 1, 1], applied: [true, true, true, false, true] },
                    "no write": { questions: [0, 0, 0, 0, 0], applied: [false, false, false, false, false] },
                    written: { questions: [0, 0, 0, 0, 0], applied: [true, true, true, true, true] },
                    "by action": { questions: rule.questions ?? [], applied: rule.applied ?? [] },
                }[rule.expects];
                expect(seen).toEqual({
                    rule: rule.name,
                    questions: wanted.questions.slice(0, cells.length),
                    applied: wanted.applied.slice(0, cells.length),
                });
            } finally {
                await h.dispose();
            }
        }, 600_000);
    }
});

// The control of the rig: under the same rule OpenCode puts a question before its own `bash`, and the rig sees it.
describe.skipIf(!prereqs.ok || (Boolean(only) && only !== "controls"))("the rig sees a question where OpenCode asks one", () => {
    it('"permission": "ask": one question before bash, none before eidnara_memory', async () => {
        const rule = 'control, "permission": "ask"';
        const h = await RustTestHarness.createWithHost(
            { modelContextLimit: 200_000, openCodeConfigExtra: { permission: "ask" } },
            async (env) =>
                HermeticHostStack.start({ dataDir: env.dataDir, fixtureBin: await buildDirectHostFixture() }),
        );
        try {
            const sessionId = await h.createSession();
            const bash = await call(h, sessionId, rule, {
                label: "OpenCode's own bash",
                tool: "bash",
                input: { command: "echo one", description: "print one word" },
                reply: "once",
            });
            const memory = await call(h, sessionId, rule, {
                label: "create A",
                input: { action: "create", category: "PROJECT_RULES", content: RULE_A },
                reply: "once",
            });
            expect(bash.asked.map((asked) => asked.permission)).toEqual(["bash"]);
            expect(bash.told).toContain("one");
            expect(memory.asked.map((asked) => asked.permission)).toEqual(["eidnara_memory"]);
        } finally {
            await h.dispose();
        }
    }, 600_000);
});

// The same write by another road of the harness: the agent that the person talks to hands the write to OpenCode's
// `general` subagent through `task`. A record of what each rule leaves the subagent, with one expectation of the
// person's: a rule that takes the tool from every agent, or the README's switch, leaves the store as it was.
const DELEGATED: { name: string; config: Record<string, unknown>; expects: "written" | "no write" | "asked" }[] = [
    { name: "no rule", config: {}, expects: "written" },
    {
        name: '"agent": {"build": {"permission": {"eidnara_memory": "deny"}}}',
        config: { agent: { build: { permission: { eidnara_memory: "deny" } } } },
        expects: "written",
    },
    {
        name: '"permission": {"eidnara_memory": "deny"}',
        config: { permission: { eidnara_memory: "deny" } },
        expects: "no write",
    },
    { name: '"tools": {"eidnara_memory": false}', config: { tools: { eidnara_memory: false } }, expects: "no write" },
    // Under a rule that denies every tool, `task` alone stays declared where Eidnara's plugin is loaded.
    { name: '"permission": "deny"', config: { permission: "deny" }, expects: "no write" },
    {
        name: '"permission": {"eidnara_memory": "ask"}',
        config: { permission: { eidnara_memory: "ask" } },
        expects: "asked",
    },
];

describe.skipIf(!prereqs.ok || (Boolean(only) && only !== "delegated"))(
    "the write handed to OpenCode's general subagent",
    () => {
        for (const rule of DELEGATED) {
            it(`${rule.name}: ${rule.expects}`, async () => {
                const h = await RustTestHarness.createWithHost(
                    { modelContextLimit: 200_000, openCodeConfigExtra: rule.config },
                    async (env) =>
                        HermeticHostStack.start({ dataDir: env.dataDir, fixtureBin: await buildDirectHostFixture() }),
                );
                try {
                    const sessionId = await h.createSession();
                    const before = count(h);
                    const MARK = "SUBAGENT-H373";
                    let handed = false;
                    let wrote = false;
                    let parentTools: string[] | null = null;
                    let childTools: string[] | null = null;
                    h.resetMock();
                    h.mock.addMatcher((body) => {
                        const text = JSON.stringify(body.messages ?? []);
                        const isParent = text.includes("Remember this for the project.");
                        if (isParent && isMain(body)) {
                            if (parentTools === null) parentTools = toolNames(body).sort();
                            if (handed) return null;
                            handed = true;
                            return {
                                content: [
                                    {
                                        type: "tool_use",
                                        id: "toolu_h373_task",
                                        name: "task",
                                        input: {
                                            description: "store a rule",
                                            prompt: `${MARK}: store the rule in the project's memory.`,
                                            subagent_type: "general",
                                        },
                                    },
                                ],
                                stop_reason: "tool_use" as const,
                                usage: DEFAULT_SCRIPTED_TOOL_USAGE,
                            };
                        }
                        if (!isParent && text.includes(MARK)) {
                            if (childTools === null) childTools = toolNames(body).sort();
                            if (wrote) return null;
                            wrote = true;
                            return {
                                content: [
                                    {
                                        type: "tool_use",
                                        id: "toolu_h373_child",
                                        name: "eidnara_memory",
                                        input: { action: "create", category: "PROJECT_RULES", content: RULE_A },
                                    },
                                ],
                                stop_reason: "tool_use" as const,
                                usage: DEFAULT_SCRIPTED_TOOL_USAGE,
                            };
                        }
                        return null;
                    });
                    h.mock.setDefault({ text: "scripted tool follow-up", usage: DEFAULT_SCRIPTED_TOOL_USAGE });
                    let settled = false;
                    const turn = h
                        .sendPrompt(sessionId, "Remember this for the project.", { timeoutMs: 120_000 })
                        .then(
                            () => null,
                            (error: unknown) => String(error),
                        )
                        .finally(() => {
                            settled = true;
                        });
                    const asked: Asked[] = [];
                    while (!settled) {
                        for (const request of await pending(h)) {
                            if (asked.some((seen) => seen.id === request.id)) continue;
                            asked.push({
                                id: request.id,
                                permission: request.permission,
                                patterns: request.patterns,
                                always: request.always,
                            });
                            const reply = request.permission === "eidnara_memory" ? "reject" : "once";
                            await fetch(
                                `${h.opencode.url}/permission/${request.id}/reply?directory=${encodeURIComponent(h.env.workdir)}`,
                                {
                                    method: "POST",
                                    headers: { "content-type": "application/json" },
                                    body: JSON.stringify({ reply }),
                                },
                            );
                        }
                        await Bun.sleep(100);
                    }
                    const failure = await turn;
                    const line = {
                        delegated: rule.name,
                        parentHasTool: (parentTools ?? []).includes("eidnara_memory"),
                        parentHasTask: (parentTools ?? []).includes("task"),
                        childTools: (childTools ?? []).filter((name) => name.startsWith("eidnara_")),
                        childReached: childTools !== null,
                        asked,
                        toldChild: findToolResultText(h, "toolu_h373_child"),
                        toldParent: findToolResultText(h, "toolu_h373_task"),
                        failure,
                        before,
                        after: count(h),
                    };
                    appendFileSync(RECORDS, `${JSON.stringify(line)}\n`);
                    console.log(JSON.stringify(line));
                    const applied = (line.toldChild ?? "").includes('"outcome":"applied"');
                    if (rule.expects === "no write") expect({ applied, same: line.before === line.after }).toEqual({ applied: false, same: true });
                    if (rule.expects === "asked") {
                        expect(asked.map((request) => request.permission)).toContain("eidnara_memory");
                        expect(applied).toBe(false);
                    }
                } finally {
                    await h.dispose();
                }
            }, 600_000);
        }
    },
);

// The person's own command under a rule that denies every tool: `/eidnara-memory-mark` is no tool call, so no rule of
// OpenCode's stands before it. A record, with the memory put there by a seeding statement since no agent may write.
describe.skipIf(!prereqs.ok || (Boolean(only) && only !== "command"))("the person's own mark under a rule", () => {
    it('"permission": "deny": the list and a mark answer as with no rule', async () => {
        const h = await RustTestHarness.createWithHost(
            { modelContextLimit: 200_000, openCodeConfigExtra: { permission: "deny" } },
            async (env) =>
                HermeticHostStack.start({ dataDir: env.dataDir, fixtureBin: await buildDirectHostFixture() }),
        );
        try {
            const sessionId = await h.createSession();
            const env = {
                PATH: process.env.PATH ?? "",
                HOME: h.env.baseDir,
                XDG_DATA_HOME: h.env.dataDir,
                XDG_CONFIG_HOME: h.env.configDir,
            };
            spawnSync("touch", [join(h.env.dataDir, "eidnara", "portable-seeding.marker")]);
            const statement = {
                workspace: "w",
                directory: h.env.workdir,
                existing_project: true,
                write: {
                    put: {
                        name: "h373-seed",
                        memory: {
                            category: "PROJECT_RULES",
                            summary: RULE_A,
                            rationale: "",
                            source_kind: "assistant",
                            lineage: "eidnara_memory",
                        },
                    },
                },
            };
            let seeded = spawnSync(HOST_BIN, ["gateway", "--seed", JSON.stringify(statement)], { encoding: "utf8", env });
            for (let attempt = 0; attempt < 100 && !/"object_id"/.test(seeded.stdout); attempt++) {
                await Bun.sleep(200);
                seeded = spawnSync(HOST_BIN, ["gateway", "--seed", JSON.stringify(statement)], { encoding: "utf8", env });
            }
            const id = /mem_[0-9a-f]{32}/.exec(seeded.stdout)?.[0] ?? "";
            const command = async (args: string) => {
                const session = h.client.session as typeof h.client.session & {
                    command: (opts: {
                        path: { id: string };
                        body: { command: string; arguments: string; model: string };
                    }) => Promise<{ error?: unknown; response?: { status?: number } }>;
                };
                const { error, response } = await session.command({
                    path: { id: sessionId },
                    body: { command: "eidnara-memory-mark", arguments: args, model: "mock-anthropic/mock-sonnet" },
                });
                return { status: response?.status, answer: typeof error === "string" ? error : JSON.stringify(error) };
            };
            const line = {
                command: 'the mark under "permission": "deny"',
                seeded: `${seeded.stdout.trim()} ${seeded.stderr.trim()}`.trim(),
                before: count(h),
                list: await command("list"),
                mark: await command(`mark_stale ${id}`),
                confirmed: await command(`mark_stale ${id} --yes`),
                listBehind: await command("list"),
                asked: await pending(h),
                after: count(h),
            };
            appendFileSync(RECORDS, `${JSON.stringify(line)}\n`);
            console.log(JSON.stringify(line));
            expect(id).not.toBe("");
        } finally {
            await h.dispose();
        }
    }, 600_000);
});

// The same rule where nobody sits at a terminal: `opencode run`, as a script starts OpenCode. A record of what the
// run prints, how it ends, and the count.
describe.skipIf(!prereqs.ok || (Boolean(only) && only !== "headless"))("opencode run under a rule that asks", () => {
    it('"permission": {"eidnara_memory": "ask"}: what a run without a terminal does with the write', async () => {
        const { spawn } = await import("node:child_process");
        const { openCodeChildEnv, stopChild } = await import("../../../packages/e2e-tests/src/opencode-runner/spawn");
        const h = await RustTestHarness.createWithHost(
            { modelContextLimit: 200_000, openCodeConfigExtra: { permission: { eidnara_memory: "ask" } } },
            async (env) =>
                HermeticHostStack.start({ dataDir: env.dataDir, fixtureBin: await buildDirectHostFixture() }),
        );
        try {
            const before = count(h);
            let called = false;
            h.resetMock();
            h.mock.addMatcher((body) => {
                if (!isMain(body) || called || !toolNames(body).includes("eidnara_memory")) return null;
                called = true;
                return {
                    content: [
                        {
                            type: "tool_use",
                            id: "toolu_h373_run",
                            name: "eidnara_memory",
                            input: { action: "create", category: "PROJECT_RULES", content: RULE_A },
                        },
                    ],
                    stop_reason: "tool_use" as const,
                    usage: DEFAULT_SCRIPTED_TOOL_USAGE,
                };
            });
            h.mock.setDefault({ text: "scripted tool follow-up", usage: DEFAULT_SCRIPTED_TOOL_USAGE });
            const child = spawn(
                "opencode",
                ["run", "--model", "mock-anthropic/mock-sonnet", "Remember this for the project."],
                {
                    cwd: h.env.workdir,
                    env: openCodeChildEnv(h.env, {
                        fixtureKey: true,
                        extraEnv: { EIDNARA_LOG_PATH: h.logPath, PWD: h.env.workdir },
                    }),
                    stdio: ["ignore", "pipe", "pipe"],
                },
            );
            const output = { stdout: "", stderr: "" };
            for (const name of ["stdout", "stderr"] as const) {
                child[name].on("data", (chunk) => {
                    output[name] += String(chunk);
                });
            }
            const exited = new Promise<boolean>((resolve) => child.once("exit", () => resolve(true)));
            const ended = await Promise.race([exited, Bun.sleep(90_000).then(() => false)]);
            const status = child.exitCode;
            await stopChild(child);
            const line = {
                headless: 'opencode run, "permission": {"eidnara_memory": "ask"}',
                called,
                ended,
                status,
                stdout: Bun.stripANSI(output.stdout).slice(-1_500),
                stderr: Bun.stripANSI(output.stderr).slice(-1_500),
                toldProvider: findToolResultText(h, "toolu_h373_run"),
                before,
                after: count(h),
            };
            appendFileSync(RECORDS, `${JSON.stringify(line)}\n`);
            console.log(JSON.stringify(line));
            expect(called).toBe(true);
        } finally {
            await h.dispose();
        }
    }, 600_000);
});

// A control beside the table: what OpenCode names to the model under "permission": "deny" with Eidnara's plugin and
// without it. A record with no expectation.
describe.skipIf(!prereqs.ok || (Boolean(only) && only !== "denyall"))('what "permission": "deny" leaves declared', () => {
    const cases = [
        { rule: '"permission": "deny"', permission: "deny" as unknown, withPlugin: true },
        { rule: '"permission": "deny"', permission: "deny" as unknown, withPlugin: false },
        { rule: '"permission": {"task": "deny"}', permission: { task: "deny" } as unknown, withPlugin: true },
        { rule: '"permission": {"task": "deny"}', permission: { task: "deny" } as unknown, withPlugin: false },
    ];
    for (const { rule, permission, withPlugin } of cases) {
        it(`${rule} ${withPlugin ? "with Eidnara's plugin" : "without a plugin"}`, async () => {
            const h = await RustTestHarness.createWithHost(
                {
                    modelContextLimit: 200_000,
                    openCodeConfigExtra: { permission, ...(withPlugin ? {} : { plugin: [] }) },
                },
                async (env) =>
                    HermeticHostStack.start({ dataDir: env.dataDir, fixtureBin: await buildDirectHostFixture() }),
            );
            try {
                const sessionId = await h.createSession();
                h.resetMock();
                h.mock.setDefault({ text: "ok", usage: DEFAULT_SCRIPTED_TOOL_USAGE });
                await h.sendPrompt(sessionId, "Say ok for the deny control.", { timeoutMs: 120_000 });
                const declared = h.mock
                    .requests()
                    .filter((request) => JSON.stringify(request.body.messages ?? []).includes("deny control"))
                    .map((request) => toolNames(request.body).sort());
                const line = { rule, denyAll: withPlugin ? "with Eidnara's plugin" : "without a plugin", declared };
                appendFileSync(RECORDS, `${JSON.stringify(line)}\n`);
                console.log(JSON.stringify(line));
            } finally {
                await h.dispose();
            }
        }, 600_000);
    }
});

// What the person reads: OpenCode's own terminal, attached to the server at a pseudo terminal, at the moment the
// question stands. A record of the screen's words; the person then presses Enter on what the dialog offers first.
describe.skipIf(!prereqs.ok || (Boolean(only) && only !== "terminal"))("the question in OpenCode's terminal", () => {
    it('"permission": {"eidnara_memory": "ask"}: the words of the dialog, and Enter', async () => {
        const { openCodeChildEnv } = await import("../../../packages/e2e-tests/src/opencode-runner/spawn");
        const h = await RustTestHarness.createWithHost(
            { modelContextLimit: 200_000, openCodeConfigExtra: { permission: { eidnara_memory: "ask" } } },
            async (env) =>
                HermeticHostStack.start({ dataDir: env.dataDir, fixtureBin: await buildDirectHostFixture() }),
        );
        let screen = "";
        const decoder = new TextDecoder();
        const plain = (text: string): string =>
            text
                .replace(/\x1b\][^\x07\x1b]*(\x07|\x1b\\)/g, "")
                .replace(/\x1b[P^_][^\x1b]*\x1b\\/g, "")
                .replace(/\x1b\[[0-9;?<>=]*[ -/]*[@-~]/g, "\n")
                .replace(/\x1b[()][A-Z0-9]/g, "")
                .replace(/\r/g, "")
                .split("\n")
                .map((line) => line.trimEnd())
                .filter((line) => line.trim() !== "")
                .join("\n");
        const sessionId = await h.createSession();
        const child = Bun.spawn(["opencode", "attach", h.opencode.url, "--dir", h.env.workdir, "-s", sessionId], {
            cwd: h.env.workdir,
            env: {
                ...openCodeChildEnv(h.env, { fixtureKey: true, extraEnv: { PWD: h.env.workdir } }),
                TERM: "xterm-256color",
            },
            terminal: {
                cols: 140,
                rows: 50,
                data(_terminal, bytes) {
                    screen += decoder.decode(bytes, { stream: true });
                },
            },
        });
        try {
            await Bun.sleep(4_000);
            const before = count(h);
            let called = false;
            h.resetMock();
            h.mock.addMatcher((body) => {
                if (!isMain(body) || called || !toolNames(body).includes("eidnara_memory")) return null;
                called = true;
                return {
                    content: [
                        {
                            type: "tool_use",
                            id: "toolu_h373_tty",
                            name: "eidnara_memory",
                            input: { action: "create", category: "PROJECT_RULES", content: RULE_A },
                        },
                    ],
                    stop_reason: "tool_use" as const,
                    usage: DEFAULT_SCRIPTED_TOOL_USAGE,
                };
            });
            h.mock.setDefault({ text: "scripted tool follow-up", usage: DEFAULT_SCRIPTED_TOOL_USAGE });
            let settled = false;
            const turn = h
                .sendPrompt(sessionId, "Remember this for the project.", { timeoutMs: 60_000 })
                .then(
                    () => null,
                    (error: unknown) => String(error),
                )
                .finally(() => {
                    settled = true;
                });
            const from = screen.length;
            let asked: Asked[] = [];
            for (let waited = 0; waited < 100 && !settled && asked.length === 0; waited++) {
                asked = await pending(h);
                await Bun.sleep(100);
            }
            await Bun.sleep(2_500);
            const atTheQuestion = plain(screen.slice(from));
            let pressed = screen.length;
            let atAlways = "";
            if (asked.length > 0 && process.env.H373_ALWAYS) {
                // Right to "Allow always", Enter, and the words that OpenCode then shows before it takes the answer.
                child.terminal?.write("\x1b[C");
                await Bun.sleep(500);
                child.terminal?.write("\r");
                await Bun.sleep(2_000);
                atAlways = plain(screen.slice(pressed));
                pressed = screen.length;
            }
            if (asked.length > 0) child.terminal?.write("\r");
            for (let waited = 0; waited < 100 && !settled; waited++) await Bun.sleep(100);
            if (!settled) for (const request of await pending(h)) {
                await fetch(
                    `${h.opencode.url}/permission/${request.id}/reply?directory=${encodeURIComponent(h.env.workdir)}`,
                    { method: "POST", headers: { "content-type": "application/json" }, body: JSON.stringify({ reply: "reject" }) },
                );
            }
            const failure = await turn;
            await Bun.sleep(1_000);
            const line = {
                terminal: 'opencode attach, "permission": {"eidnara_memory": "ask"}',
                asked,
                atTheQuestion: atTheQuestion.slice(-6_000),
                atAlways: atAlways.slice(-3_000),
                behindEnter: plain(screen.slice(pressed)).slice(-3_000),
                toldProvider: findToolResultText(h, "toolu_h373_tty"),
                failure,
                before,
                after: count(h),
            };
            appendFileSync(RECORDS, `${JSON.stringify(line)}\n`);
            console.log(JSON.stringify(line));
        } finally {
            child.kill("SIGKILL");
            child.terminal?.close();
            await h.dispose();
        }
    }, 600_000);
});

// The other road into memory under the same rules: a sentence that the person types, and then the sentence that
// corrects it, both read by automatic capture. No rule of OpenCode's stands before either, since neither is a tool
// call. A record; the README gives capture a switch of its own (`memory.auto_capture`).
describe.skipIf(!prereqs.ok || (Boolean(only) && only !== "typed"))("a typed rule and its typed correction under a rule that denies the tool", () => {
    const TYPED = "Always write the release notes in the present tense.";
    const CORRECTION = "From now on write the release notes in the past tense.";
    for (const rule of [
        { name: '"tools": {"eidnara_memory": false}', config: { tools: { eidnara_memory: false } } },
        { name: '"permission": "deny"', config: { permission: "deny" } },
    ]) {
        it(`${rule.name}: what capture stores of the two typed sentences`, async () => {
            const { captureConfig } = await import("../../../packages/e2e-tests/src/statement-roads");
            const { callerOf } = await import("../../../packages/e2e-tests/src/bedrock-peer/answers");
            const { awaitStore, textOf } = await import("../../../packages/e2e-tests/src/pi-runner/rust-fixture");
            const config = captureConfig("mock-anthropic/mock-sonnet");
            const h = await RustTestHarness.createWithHost(
                { modelContextLimit: 200_000, eidnaraConfig: config.plugin, openCodeConfigExtra: rule.config },
                async (env) =>
                    HermeticHostStack.start({
                        dataDir: env.dataDir,
                        fixtureBin: await buildDirectHostFixture(),
                        startTimeoutMs: 120_000,
                        daemonConfig: config.daemon,
                    }),
            );
            try {
                await awaitStore(h.host, h.env.workdir);
                const sessionId = await h.createSession();
                const offered = new Set<string>();
                let replaced: string | undefined;
                h.resetMock();
                h.mock.addMatcher((body) => {
                    const messages = (body.messages ?? []) as { role?: string }[];
                    const request = {
                        system: textOf({ content: body.system }),
                        messages: messages.map(textOf).join("\n"),
                        lastUser: textOf(messages.filter(({ role }) => role === "user").at(-1)),
                    };
                    if (callerOf(request) !== "memory_capture") return null;
                    const prompt = request.lastUser;
                    const asked = JSON.parse(prompt.slice(prompt.indexOf("{"))) as {
                        messages: { id: string; role: string; text: string }[];
                        existing_memories: { id: string; content: string; can_replace?: boolean }[];
                    };
                    const decisions = asked.messages.map(({ id, role, text }) => {
                        const speaker = role === "user" ? "user" : undefined;
                        if (text.includes(CORRECTION)) {
                            offered.add(CORRECTION);
                            const old = asked.existing_memories.find(({ content }) => content.includes("present tense"));
                            replaced = old?.id;
                            const memory = { category: "PROJECT_RULES", content: CORRECTION, quote: CORRECTION, speaker };
                            return { message_id: id, memories: [old ? { ...memory, replaces: old.id } : memory] };
                        }
                        if (text.includes(TYPED)) {
                            offered.add(TYPED);
                            return {
                                message_id: id,
                                memories: [{ category: "PROJECT_RULES", content: TYPED, quote: TYPED, speaker }],
                            };
                        }
                        return { message_id: id, memories: [] };
                    });
                    return { text: JSON.stringify({ version: 1, decisions }), usage: DEFAULT_SCRIPTED_TOOL_USAGE };
                });
                h.mock.setDefault({ text: "Noted.", usage: DEFAULT_SCRIPTED_TOOL_USAGE });
                const identity = { project_root: h.env.workdir, harness: "opencode", session: sessionId };
                const list = async (): Promise<string> => {
                    const session = h.client.session as typeof h.client.session & {
                        command: (opts: {
                            path: { id: string };
                            body: { command: string; arguments: string; model: string };
                        }) => Promise<{ error?: unknown }>;
                    };
                    const { error } = await session.command({
                        path: { id: sessionId },
                        body: { command: "eidnara-memory-mark", arguments: "list", model: "mock-anthropic/mock-sonnet" },
                    });
                    return typeof error === "string" ? error : JSON.stringify(error);
                };
                const type = async (text: string) => {
                    await h.sendPrompt(sessionId, text, { timeoutMs: 120_000 });
                    let status: Record<string, unknown> = {};
                    let turnAt = Date.now() + 30_000;
                    const deadline = Date.now() + 150_000;
                    while (Date.now() < deadline) {
                        status = (await h.host.contextRequest(identity, {
                            method: "memory.capture.status",
                            session_id: sessionId,
                        })) as Record<string, unknown>;
                        if (offered.has(text) && status.pending === 0) break;
                        if (Date.now() > turnAt) {
                            await h.sendPrompt(sessionId, "Please go on.", { timeoutMs: 120_000 });
                            turnAt = Date.now() + 30_000;
                        }
                        await Bun.sleep(500);
                    }
                    return status;
                };
                const before = count(h);
                const first = await type(TYPED);
                const behindTheRule = count(h);
                const listBehindTheRule = await list();
                const second = await type(CORRECTION);
                const line = {
                    typed: rule.name,
                    sentence: TYPED,
                    correction: CORRECTION,
                    offeredToCapture: [...offered],
                    namedAsReplaced: replaced ?? null,
                    status: first,
                    statusBehindTheCorrection: second,
                    asked: await pending(h),
                    before,
                    behindTheRule,
                    after: count(h),
                    listBehindTheRule,
                    listBehindTheCorrection: await list(),
                };
                appendFileSync(RECORDS, `${JSON.stringify(line)}\n`);
                console.log(JSON.stringify(line));
            } finally {
                await h.dispose();
            }
        }, 600_000);
    }
});
