// Outside seat h373 (use, ergonomics), statement O5.1: "may it write that?" in real Pi 1.10.0.
//
// One Pi process a rule, started as the person's `pi` starts: Eidnara from the `packages` of Pi's settings, the
// person's own extension from `~/.pi/agent/extensions/`, Pi's own tool switches from its settings or its command
// line. The model is the repository's mock provider, scripted to call `eidnara_memory`. Each call records whether
// the tool stood among the tools sent to the model, each question Pi put to the person (the `extension_ui_request`
// lines of its RPC mode), what the model was told, and how many memories `eidnara-host workspace show` counts for
// the project before and behind the call.
//
//   cd packages/e2e-tests
//   EIDNARA_E2E_DIRECT_HOST_FIXTURE_BIN=$PWD/../../target/debug/examples/direct_host_fixture \
//     H373_RECORDS=<a file> bun test /abs/path/to/outside/h373/rig/say-pi.test.ts
import { describe, expect, it } from "bun:test";
import { spawnSync } from "node:child_process";
import { appendFileSync, mkdirSync, rmSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { PiTestHarness } from "../../../packages/e2e-tests/src/pi-harness";
import { awaitStore } from "../../../packages/e2e-tests/src/pi-runner/rust-fixture";
import {
    createPiIsolatedEnv,
    detectPiPrereqs,
    PI_CLI,
    type PiIsolatedEnv,
} from "../../../packages/e2e-tests/src/pi-runner/spawn";
import {
    buildDirectHostFixture,
    detectRustModePrereqs,
    HermeticHostStack,
} from "../../../packages/e2e-tests/src/rust-runner/hermetic-host";
import {
    DEFAULT_SCRIPTED_TOOL_USAGE,
    findToolResultText,
} from "../../../packages/e2e-tests/src/scripted-tool-call";

const rust = detectRustModePrereqs();
const pi = detectPiPrereqs();
const RECORDS = process.env.H373_RECORDS ?? "/dev/null";
const HOST_BIN = join(import.meta.dir, "../../../target/debug/eidnara-host");
const WRAPPER = join(import.meta.dir, "pi-with-args.mjs");

interface Asked {
    method: string;
    title: string;
    message: string;
}

interface Cell {
    rule: string;
    label: string;
    published: string[];
    /** How often the turn's first request names `eidnara_memory` outside that tool's own declaration. */
    mentions: number;
    forced: boolean;
    asked: Asked[];
    replied: string | null;
    status: string;
    told: string;
    toldProvider: string | null;
    before: string;
    after: string;
}

interface Rig {
    h: PiTestHarness;
    env: PiIsolatedEnv;
    dataDir: string;
    /** What Pi wrote for the person since this process started (`notify` lines of its RPC mode). */
    notices: string[];
}

function count(rig: Rig): string {
    const run = spawnSync(
        HOST_BIN,
        ["workspace", "show", "--workspace", "w", "--directory", rig.env.workdir],
        {
            encoding: "utf8",
            env: {
                PATH: process.env.PATH ?? "",
                HOME: rig.env.baseDir,
                XDG_DATA_HOME: rig.dataDir,
                XDG_CONFIG_HOME: rig.env.configDir,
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

/** The lines of the system text, and of the other tools' descriptions, that name `eidnara_memory`. */
function sentencesOutsideTheTool(body: Record<string, unknown>): string[] {
    const system = (Array.isArray(body.system) ? body.system : [body.system])
        .map((block) => (typeof block === "string" ? block : String((block as { text?: unknown } | null)?.text ?? "")))
        .join("\n");
    const tools = (Array.isArray(body.tools) ? body.tools : [])
        .map((tool) => tool as { name?: unknown; description?: unknown })
        .filter((tool) => tool.name !== "eidnara_memory")
        .flatMap((tool) => String(tool.description ?? "").split("\n").map((line) => `[${String(tool.name)}] ${line}`));
    // Pi carries Eidnara's guidance in the request's messages, so the text blocks of the first message count too.
    const first = (Array.isArray(body.messages) ? body.messages : [])[0] as { content?: unknown } | undefined;
    const opening = (Array.isArray(first?.content) ? first.content : [first?.content])
        .map((block) => (typeof block === "string" ? block : String((block as { text?: unknown } | null)?.text ?? "")))
        .join("\n");
    return [
        ...system.split("\n").map((line) => `[system] ${line}`),
        ...opening.split("\n").map((line) => `[first message] ${line}`),
        ...tools,
    ].filter((line) => line.includes("eidnara_memory"));
}

interface Step {
    label: string;
    tool?: string;
    input: Record<string, unknown>;
    /** The person's answer where Pi asks: yes or no. */
    reply?: boolean;
}

let calls = 0;

async function call(rig: Rig, rule: string, step: Step): Promise<Cell> {
    const { h } = rig;
    const tool = step.tool ?? "eidnara_memory";
    const callId = `toolu_h373_pi_${++calls}`;
    const before = count(rig);
    let published: string[] | null = null;
    let called = false;
    let forced = false;
    let mentions = 0;
    h.mock.reset();
    h.mock.addMatcher((body) => {
        if (!Array.isArray(body.messages)) return null;
        if (published === null) {
            published = eidnaraTools(body);
            const sentences = sentencesOutsideTheTool(body);
            mentions = sentences.join("\n").split("eidnara_memory").length - 1;
            if (process.env.H373_SENTENCES) {
                const whole = JSON.stringify(body);
                const line = {
                    rule,
                    call: step.label,
                    sentences,
                    wholeRequestMentions: whole.split("eidnara_memory").length - 1,
                    holdsSaveProactively: whole.includes("Save to memory proactively"),
                };
                appendFileSync(process.env.H373_SENTENCES, `${JSON.stringify(line)}\n`);
            }
        }
        if (called) return null;
        called = true;
        forced = !published.includes(tool);
        return {
            content: [{ type: "tool_use", id: callId, name: tool, input: step.input }],
            stop_reason: "tool_use" as const,
            usage: DEFAULT_SCRIPTED_TOOL_USAGE,
        };
    });
    h.mock.setDefault({ text: "scripted tool follow-up", usage: DEFAULT_SCRIPTED_TOOL_USAGE });
    const asked: Asked[] = [];
    let replied: string | null = null;
    const stdin = (
        h as unknown as { rpc: { process: { child: { stdin: NodeJS.WritableStream } } } }
    ).rpc.process.child.stdin;
    const off = h.onEvent((event) => {
        if (event.type !== "extension_ui_request") return;
        const method = String(event.method);
        if (!["confirm", "select", "input", "editor"].includes(method)) return;
        asked.push({ method, title: String(event.title ?? ""), message: String(event.message ?? "") });
        const confirmed = step.reply ?? false;
        replied = confirmed ? "yes" : step.reply === undefined ? "no (the rig's, no answer was scripted)" : "no";
        stdin.write(`${JSON.stringify({ type: "extension_ui_response", id: event.id, confirmed })}\n`);
    });
    let failure: string | null = null;
    let ended: { result?: { content?: { text?: string }[] }; isError?: boolean } | undefined;
    try {
        const turn = await h.sendPrompt("Remember this for the project.", { timeoutMs: 120_000 });
        ended = turn.events.find(
            (event) => event.type === "tool_execution_end" && event.toolCallId === callId,
        ) as typeof ended;
        if (turn.exitCode !== null || turn.signalCode !== null) {
            failure = `Pi exited during the turn (${turn.exitCode ?? turn.signalCode})`;
        }
    } catch (error) {
        failure = String(error).slice(0, 2_000);
    } finally {
        off();
    }
    const cell: Cell = {
        rule,
        label: step.label,
        published: published ?? [],
        mentions,
        forced,
        asked,
        replied,
        status: ended ? (ended.isError ? "error" : "completed") : called ? "no tool_execution_end" : "not called",
        told: failure ?? (ended?.result?.content ?? []).map((block) => block.text ?? "").join("\n"),
        toldProvider: called ? findToolResultText(h, callId) : null,
        before,
        after: count(rig),
    };
    appendFileSync(RECORDS, `${JSON.stringify(cell)}\n`);
    console.log(JSON.stringify(cell));
    return cell;
}

interface Start {
    /** The person's own extension, the text of `~/.pi/agent/extensions/gate.ts`. */
    gate?: string;
    /** Members the person adds to Pi's `settings.json`. */
    settings?: Record<string, unknown>;
    /** Words the person adds to Pi's command line. */
    args?: string[];
}

/** A daemon on a data root of its own and an isolated home with Eidnara in the `packages` of Pi's settings. */
async function withHost(body: (start: (how: Start) => Promise<Rig>) => Promise<void>): Promise<void> {
    const env = createPiIsolatedEnv();
    // Out of `extensions/`, where Pi would discover the package a second time.
    env.pluginDir = join(env.baseDir, "packages", "eidnara-pi");
    mkdirSync(join(env.baseDir, "packages"));
    const dataDir = join(env.baseDir, "host");
    mkdirSync(dataDir);
    const stack = await HermeticHostStack.start({ dataDir, fixtureBin: await buildDirectHostFixture() });
    let h: PiTestHarness | undefined;
    try {
        await awaitStore(stack, env.workdir);
        await body(async (how) => {
            await h?.dispose();
            const gate = join(env.agentDir, "extensions", "gate.ts");
            if (how.gate) writeFileSync(gate, how.gate);
            else rmSync(gate, { force: true });
            h = await PiTestHarness.create({
                env,
                eidnaraConfig: { host: { connection_file: stack.connectionFile } },
                piSettingsExtra: how.settings,
                command: WRAPPER,
                extraEnv: { H373_PI_CLI: PI_CLI ?? "", H373_PI_ARGS: JSON.stringify(how.args ?? []) },
            });
            const notices: string[] = [];
            h.onEvent((event) => {
                if (event.type === "extension_ui_request" && event.method === "notify") {
                    notices.push(String(event.message ?? ""));
                }
            });
            return { h, env, dataDir, notices };
        });
    } finally {
        await h?.dispose();
        await stack.stop();
        rmSync(env.baseDir, { recursive: true, force: true });
    }
}

const RULE_A = "Release notes are written in the present tense.";
const RULE_B = "The staging database is read-only on Fridays.";

/** The block that the README's last paragraph names: "an extension that blocks the call in Pi". */
const GATE_BLOCK = `export default function (pi) {
  pi.on("tool_call", async (event) => {
    if (event.toolName === "eidnara_memory") return { block: true, reason: "Memory is written by the user alone." };
  });
}
`;

/** After the first example of Pi's docs/extensions.md: ask, and block at a no. */
const GATE_ASK = `export default function (pi) {
  pi.on("tool_call", async (event, ctx) => {
    if (event.toolName !== "eidnara_memory") return;
    const ok = await ctx.ui.confirm("Eidnara memory", "Allow " + String(event.input.action) + "?");
    if (!ok) return { block: true, reason: "Blocked by user" };
  });
}
`;

/** The approval gate of Pi's docs/extensions.md (the section on tool annotations), word for word in its handler. */
const GATE_DOCS = `export default function (pi) {
  pi.on("tool_call", async (event, ctx) => {
    const hints = pi.getAllTools().find((tool) => tool.name === event.toolName)?.annotations;
    const needsApproval =
      hints?.destructiveHint === true ||
      (!hints?.readOnlyHint && ((hints?.destructiveHint ?? true) || (hints?.openWorldHint ?? true)));
    if (needsApproval && !(await ctx.ui.confirm("Allow tool call?", event.toolName))) {
      return { block: true, reason: event.toolName + " was not approved" };
    }
  });
}
`;

interface Rule extends Start {
    name: string;
    expects: "asked" | "no write" | "written";
    /** Reads are sent too, to see whether the gate tells a read from a write. */
    reads?: boolean;
}

const OFF_ALL = ["-eidnara_search", "-eidnara_memory", "-eidnara_note", "-eidnara_reduce"];

const RULES: Rule[] = [
    { name: "no rule", expects: "written" },
    { name: "an extension that blocks eidnara_memory", gate: GATE_BLOCK, expects: "no write" },
    { name: "an extension that asks before eidnara_memory", gate: GATE_ASK, expects: "asked" },
    { name: "the approval gate of Pi's documents", gate: GATE_DOCS, expects: "asked", reads: true },
    // Two records with no expectation of Eidnara: at Pi 1.10.0 a `-name` reaches a tool that Pi builds in and no tool of
    // an extension, as the control with another extension's tool shows (`greet`, below).
    {
        name: 'settings.json "defaultTools": ["-eidnara_memory"]',
        settings: { defaultTools: ["-eidnara_memory"] },
        expects: "written",
    },
    { name: "pi --tools -eidnara_memory", args: ["--tools", "-eidnara_memory"], expects: "written" },
    { name: "pi --exclude-tools eidnara_memory", args: ["--exclude-tools", "eidnara_memory"], expects: "no write" },
    { name: "pi --exclude-tools 'eidnara_*'", args: ["--exclude-tools", "eidnara_*"], expects: "no write" },
];

const only = process.env.H373_ONLY;
const create = (content: string) => ({ action: "create", category: "PROJECT_RULES", content });
const idOf = (cell: Cell | null) => /"objectId":"(mem_[0-9a-f]{32})"/.exec(cell?.told ?? "")?.[1];

async function walk(rig: Rig, rule: string, reads = false): Promise<Cell[]> {
    const first = await call(rig, rule, { label: "create A", input: create(RULE_A), reply: true });
    const again = await call(rig, rule, {
        label: "create A again, as the model repeats it",
        input: create(RULE_A),
        reply: true,
    });
    const second = await call(rig, rule, { label: "create B, answered no", input: create(RULE_B), reply: false });
    const id = idOf(first);
    const cells = [first, again, second];
    if (id) {
        const revised = await call(rig, rule, {
            label: "revise A",
            input: { action: "revise", objectId: id, content: `${RULE_A} Always.` },
            reply: true,
        });
        cells.push(revised);
        cells.push(
            await call(rig, rule, {
                label: "archive A",
                input: { action: "archive", objectId: idOf(revised) ?? id, reason: "no longer true" },
                reply: true,
            }),
        );
    }
    if (reads) {
        cells.push(
            await call(rig, rule, {
                label: "search, a read",
                tool: "eidnara_search",
                input: { query: "staging database" },
                reply: true,
            }),
        );
        const kept = idOf(again);
        if (kept) {
            cells.push(
                await call(rig, rule, {
                    label: "get, a read",
                    input: { action: "get", objectIds: [kept] },
                    reply: true,
                }),
            );
        }
    }
    return cells;
}

describe.skipIf(!(rust.ok && pi.ok))("the person's say over the agent's eidnara_memory call in Pi", () => {
    for (const rule of RULES.filter((candidate) => !only || candidate.name.includes(only))) {
        it(`${rule.name}: ${rule.expects}`, async () => {
            await withHost(async (start) => {
                const rig = await start(rule);
                const cells = await walk(rig, rule.name, rule.reads);
                const writes = cells.slice(0, 5);
                const applied = writes.map((cell) => cell.told.includes('"outcome":"applied"'));
                if (rule.expects === "asked") {
                    expect({ rule: rule.name, questions: writes.map((cell) => cell.asked.length) }).toEqual({
                        rule: rule.name,
                        questions: writes.map(() => 1),
                    });
                    // The write answered no is not made, and each write answered yes is made.
                    expect({ rule: rule.name, applied }).toEqual({
                        rule: rule.name,
                        applied: [true, true, false, true, true],
                    });
                    // A read is no write, and the person is asked for none.
                    expect({ rule: rule.name, reads: cells.slice(5).map((cell) => cell.asked.length) }).toEqual({
                        rule: rule.name,
                        reads: cells.slice(5).map(() => 0),
                    });
                } else if (rule.expects === "no write") {
                    expect({ rule: rule.name, applied }).toEqual({ rule: rule.name, applied: writes.map(() => false) });
                    expect(writes.at(-1)?.after).toBe(writes[0]?.before);
                } else {
                    expect(applied[0]).toBe(true);
                }
            });
        }, 600_000);
    }

    // The tools that the person switched off in Pi's settings, in a session that had them before. A record: the
    // `-name` reaches no tool of an extension in a new session either.
    it.skipIf(Boolean(only) && !"resumed".includes(only ?? ""))(
        'a session that had the tools, then settings.json "defaultTools" without them: a record',
        async () => {
            const rule = 'resumed session, settings.json "defaultTools": all four of Eidnara off';
            await withHost(async (start) => {
                const before = await start({});
                const first = await call(before, `${rule} (the first sitting, no rule)`, {
                    label: "create A",
                    input: create(RULE_A),
                });
                expect(first.told).toContain('"outcome":"applied"');
                const { sessionFile } = await before.h.getState();
                expect(typeof sessionFile).toBe("string");
                const rig = await start({
                    settings: { defaultTools: OFF_ALL },
                    args: ["--session", String(sessionFile)],
                });
                await call(rig, rule, { label: "create B", input: create(RULE_B) });
            });
        },
        600_000,
    );
});

/** A tool of the person's own, to tell what Pi's switches do with a tool of an extension from what Eidnara does. */
const GREET = `export default function (pi) {
  pi.registerTool({
    name: "greet",
    label: "Greet",
    description: "Greets.",
    parameters: { type: "object", properties: {} },
    async execute() {
      return { content: [{ type: "text", text: "hello" }] };
    },
  });
}
`;

/** Every tool that one plain turn's request names to the model, and what Pi wrote for the person meanwhile. */
async function declared(rig: Rig): Promise<{ tools: string[]; notices: string[] }> {
    rig.h.mock.reset();
    rig.h.mock.setDefault({ text: "ok", usage: DEFAULT_SCRIPTED_TOOL_USAGE });
    await rig.h.sendPrompt("Say ok.", { timeoutMs: 120_000 });
    const notices = [...rig.notices];
    const body = rig.h.mock.requests().at(-1)?.body ?? {};
    const tools = (Array.isArray(body.tools) ? body.tools : [])
        .map((tool) => String((tool as { name?: unknown } | null)?.name))
        .sort();
    return { tools, notices };
}

const CONTROLS: { name: string; start: Start }[] = [
    { name: "no switch", start: { gate: GREET } },
    { name: "pi --tools -bash", start: { gate: GREET, args: ["--tools", "-bash"] } },
    { name: "pi --tools -greet", start: { gate: GREET, args: ["--tools", "-greet"] } },
    { name: "pi --tools -eidnara_memory", start: { gate: GREET, args: ["--tools", "-eidnara_memory"] } },
    { name: "pi --tools -eidnara_memory,-greet", start: { gate: GREET, args: ["--tools", "-eidnara_memory,-greet"] } },
    { name: 'settings.json "defaultTools": ["-bash"]', start: { gate: GREET, settings: { defaultTools: ["-bash"] } } },
    { name: 'settings.json "defaultTools": ["-greet"]', start: { gate: GREET, settings: { defaultTools: ["-greet"] } } },
    {
        name: 'settings.json "defaultTools": ["-eidnara_memory"]',
        start: { gate: GREET, settings: { defaultTools: ["-eidnara_memory"] } },
    },
    { name: "pi --exclude-tools greet", start: { gate: GREET, args: ["--exclude-tools", "greet"] } },
];

describe.skipIf(!(rust.ok && pi.ok) || (Boolean(only) && only !== "controls"))(
    "what Pi's own tool switches leave declared, for a tool of Eidnara and for a tool of another extension",
    () => {
        it("records the declared tools under each switch", async () => {
            await withHost(async (start) => {
                for (const control of CONTROLS) {
                    const rig = await start(control.start);
                    const line = { control: control.name, ...(await declared(rig)) };
                    appendFileSync(RECORDS, `${JSON.stringify(line)}\n`);
                    console.log(JSON.stringify(line));
                }
            });
        }, 600_000);
    },
);

// The product's own advice on keeping one of its tools off in a Pi session: the notice "Eidnara's tools were off in
// this session and are on again: ... To keep one off, open the session with `--tools -<name>` each time.", and the
// README's paragraph on a session that was opened while Eidnara was off. A record of four openings of one session.
describe.skipIf(!(rust.ok && pi.ok) || (Boolean(only) && only !== "advice"))(
    "a session opened without Eidnara, then with it, then with --tools -eidnara_memory",
    () => {
        it("records the declared tools and the notices of each opening", async () => {
            await withHost(async (start) => {
                const lines: Record<string, unknown>[] = [];
                const note = (opening: string, seen: { tools: string[]; notices: string[] }) => {
                    const line = { advice: opening, ...seen };
                    lines.push(line);
                    appendFileSync(RECORDS, `${JSON.stringify(line)}\n`);
                    console.log(JSON.stringify(line));
                };
                const without = await start({ settings: { packages: [] } });
                note("1: a new session, Eidnara not among Pi's packages", await declared(without));
                const { sessionFile } = await without.h.getState();
                const file = String(sessionFile);
                const withIt = await start({ args: ["--session", file] });
                note("2: the same session, Eidnara on", await declared(withIt));
                const switched = await start({ args: ["--session", file, "--tools", "-eidnara_memory"] });
                note("3: the same session, Eidnara on, pi --tools -eidnara_memory", await declared(switched));
                const cell = await call(switched, "advice: the session opened with --tools -eidnara_memory", {
                    label: "create A",
                    input: create(RULE_A),
                });
                const again = await start({ args: ["--session", file] });
                note("4: the same session, Eidnara on, no switch", await declared(again));
                const plus = await start({ args: ["--session", file, "--tools", "+eidnara_memory"] });
                note("5: the same session, Eidnara on, pi --tools +eidnara_memory", await declared(plus));
                const behind = await start({ args: ["--session", file] });
                note("6: the same session, Eidnara on, no switch", await declared(behind));
                // The common case: a session that had Eidnara's tools from its first turn, continued with the switch.
                rmSync(file, { force: true });
                const fresh = await start({});
                note("a: a new session, Eidnara on", await declared(fresh));
                const second = String((await fresh.h.getState()).sessionFile);
                const off = await start({ args: ["--session", second, "--tools", "-eidnara_memory"] });
                note("b: that session, pi --tools -eidnara_memory", await declared(off));
                const later = await start({ args: ["--session", second] });
                note("c: that session, no switch", await declared(later));
                expect(lines).toHaveLength(9);
                expect(typeof cell.told).toBe("string");
            });
        }, 600_000);
    },
);
