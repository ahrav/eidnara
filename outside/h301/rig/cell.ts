// Seat h301 (outside, explore, system): one cell of "the small window".
// One process holds the scripted model with its meter, the fixture daemon, and one harness (Pi over RPC or
// `opencode serve`) with the built plugin, a model that declares a stated window, and one scripted day of
// `--turns` turns in which the scripted model reads a file of the work directory in every turn.
//   bun outside/h301/rig/cell.ts --harness pi|opencode --arm bare|none|T|W|C|H|all --window 8000 --turns 100 \
//       --rules 30 --out <dir> [--config-extra <json>] [--fixture <binary>] [--plugin-variant <dir>]
// Arms: bare = the harness alone. none = the product with the four capabilities off. T = tool access alone
// (`eidnara_search`). W = memory writes alone (`eidnara_memory`, `eidnara_note`). C = automatic capture alone
// (`memory.auto_capture` with the `<project-memory>` block). H = history editing alone (the fold with
// `eidnara_reduce`). all = the four together. A tool that an arm leaves out is taken out at the harness
// (`pi --exclude-tools`, `"tools": {"<name>": false}` in `opencode.json`), since the product names no switch.
// The base is seat h201's `research-outside/h201-window/cell.ts` (branch eid-outside/eid-1/outside-h201-fields).
import { spawn } from "node:child_process";
import { appendFileSync, mkdirSync, readFileSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { createIsolatedEnv, spawnOpencode } from "../../../packages/e2e-tests/src/opencode-runner/spawn";
import { PiRpcProcess } from "../../../packages/e2e-tests/src/pi-runner/rpc-client";
import { awaitStore, memoryId } from "../../../packages/e2e-tests/src/pi-runner/rust-fixture";
import { childEnv, createPiIsolatedEnv, PI_CLI, writeConfigs } from "../../../packages/e2e-tests/src/pi-runner/spawn";
import { HermeticHostStack } from "../../../packages/e2e-tests/src/rust-runner/hermetic-host";
import { bytes, fileBegin, fileEnd, type Json, marker, measure, tok } from "./meter";

const arg = (name: string, fallback?: string): string => {
    const at = process.argv.indexOf(`--${name}`);
    const value = at < 0 ? fallback : process.argv[at + 1];
    if (value === undefined) throw new Error(`--${name} is needed`);
    return value;
};
const harness = arg("harness") as "pi" | "opencode";
const armName = arg("arm");
const windowTokens = Number(arg("window"));
const turns = Number(arg("turns", "100"));
const ruleCount = Number(arg("rules", "30"));
const out = arg("out");
const giveUp = Number(arg("give-up", "5"));
// Keys of the product's configuration laid over the arm's: `--config-extra <json>` or `--config-file <path>`.
const configFile = arg("config-file", "");
const extraConfig = JSON.parse(configFile ? readFileSync(configFile, "utf8") : arg("config-extra", "{}")) as Record<string, unknown>;
// An executable that answers the fixture daemon's summarizer prompts in place of its own, which repeats its input.
const summarizer = arg("summarizer", "");
if (summarizer) process.env.EIDNARA_FIXTURE_SUMMARIZER_COMMAND = summarizer;
const fixtureBin = arg("fixture", join(import.meta.dir, "../../../target/release/examples/direct_host_fixture"));
// Tools of the product that the scripted model does not call though they are listed (`--plan-skip a,b`).
const planSkip = arg("plan-skip", "").split(",").filter((name) => name.length > 0);
const EIDNARA_TOOLS = ["eidnara_search", "eidnara_memory", "eidnara_note", "eidnara_reduce"];
const ARMS: Record<string, { plugin: boolean; tools: string[]; capture: boolean; fold: boolean }> = {
    bare: { plugin: false, tools: [], capture: false, fold: false },
    none: { plugin: true, tools: [], capture: false, fold: false },
    T: { plugin: true, tools: ["eidnara_search"], capture: false, fold: false },
    W: { plugin: true, tools: ["eidnara_memory", "eidnara_note"], capture: false, fold: false },
    C: { plugin: true, tools: [], capture: true, fold: false },
    H: { plugin: true, tools: ["eidnara_reduce"], capture: false, fold: true },
    all: { plugin: true, tools: EIDNARA_TOOLS, capture: true, fold: true },
};
const arm = ARMS[armName];
if (!arm) throw new Error(`no arm ${armName}`);
const excluded = EIDNARA_TOOLS.filter((name) => !arm.tools.includes(name));
const outputLimit = windowTokens <= 8_000 ? 1_024 : windowTokens <= 32_000 ? 4_096 : 8_192;
mkdirSync(join(out, "requests"), { recursive: true });
const cell = `${harness}-${armName}-w${windowTokens}`;
const note = (line: string) => {
    const text = `[${cell}] ${new Date().toISOString()} ${line}`;
    console.log(text);
    appendFileSync(join(out, "driver.log"), `${text}\n`);
};

// Made-up text: the rules of the project's memory, the person's message, the model's answer, the files.
const AREAS = ["billing", "ledger", "import", "export", "search", "report", "invoice", "session", "upload", "audit"];
const NOUNS = ["handler", "migration", "fixture", "endpoint", "worker", "schema", "queue", "cache", "parser", "client"];
const VERBS = ["name", "keep", "write", "check", "close", "log", "test", "review", "order", "wrap"];
const ENDS = [
    "before the change is merged",
    "and say so in the commit message",
    "unless the owner of the module signs it off",
    "with the prefix that the team agreed on in March",
    "and never by hand on the shared machine",
];
const pick = <T>(list: readonly T[], n: number): T => list[n % list.length] as T;
const rule = (n: number) => `Rule ${n}: in the ${pick(AREAS, n)} module, ${pick(VERBS, n * 3)} every ${pick(NOUNS, n * 7)} of batch ${n} ${pick(ENDS, n * 11)}.`;
const QUESTION =
    "Read the next file of the module we are in, say which call you would change first and why, " +
    "and tell me what could go wrong if we change the order of the two calls that we talked about before. " +
    "Keep to what the project's rules say, name the rule that you used, and do not start on the change yet.";
const ANSWER =
    "I read the file. I would change the handler's call first, since the order of the two calls is decided there and " +
    "the queue behind it only sees what the handler hands on. If the second call runs before the first, the worker " +
    "reads a record that the migration has not written yet, and the report shows a total that is one batch " +
    "short until the next run. The rule on naming holds here as well: the new file takes the agreed prefix. " +
    "I have changed nothing. The next step is to read the two call sites side by side and to write down which " +
    "of them owns the lock, and then to ask you whether the order may change at all in this release.";
const SUMMARY =
    "Summary of the work so far. The person and the agent are walking through the module's files one by one to decide " +
    "which of two calls may change its place. The handler decides the order; the queue only sees what the handler hands " +
    "on; the worker must not read a record before the migration has written it; the audit export and the nightly report " +
    "read the same record through the cache. Nothing has been changed yet. Open: which call site owns the lock, and " +
    "whether the order may change in this release at all. The project's rules on naming and on asking first hold.";

// The files of the day: one a turn, of 1, 2, 3 and 6 KB in turn, each between a first and a last line of its own.
const FILE_BYTES = [1024, 2048, 3072, 6144];
const fileName = (turn: number) => `notes/part-${String(turn).padStart(3, "0")}.txt`;
function fileText(turn: number): string {
    const size = pick(FILE_BYTES, turn);
    let text = `${fileBegin(turn)}\n`;
    for (let n = 1; bytes(text) + 96 < size; n += 1)
        text += `line ${n}: the ${pick(NOUNS, turn + n)} of batch ${turn} took the lock, wrote record ${turn * 1000 + n}, and left ${(n * 7) % 13} in the ${pick(AREAS, n)} queue\n`;
    return `${text}${fileEnd(turn)}\n`;
}
// The calls of the product's own tools that the scripted model makes where the tool is listed: ten searches, five
// memories, five notes and nine drops of spent tool output in a day of a hundred turns.
function planned(turn: number, resultTags: number[]): { name: string; input: Json } | undefined {
    if (turn % 10 === 5) return { name: "eidnara_search", input: { query: `${pick(AREAS, turn)} ${pick(NOUNS, turn * 7)} batch ${turn}` } };
    if (turn % 20 === 7)
        return { name: "eidnara_memory", input: { action: "create", category: "PROJECT_RULES", content: `Decision ${turn}: the ${pick(NOUNS, turn)} of the ${pick(AREAS, turn)} module keeps its place in the order of calls until the migration of batch ${turn} has run.` } };
    if (turn % 20 === 9)
        return { name: "eidnara_note", input: { action: "write", content: `Note ${turn}: the handler of batch ${turn} holds the lock while the queue drains, so ask before the order of the two calls changes.` } };
    if (turn % 10 === 2 && turn > 10 && resultTags.length > 5) return { name: "eidnara_reduce", input: { drop: resultTags.slice(0, -5).join(",") } };
    return undefined;
}

// The scripted model and its meter.
const RUNAWAY = 60;
const control = {
    phase: "seed" as "seed" | "session",
    turn: 0,
    window: windowTokens,
    seedCall: undefined as Json | undefined,
    seedCallId: "",
    seedResult: undefined as string | undefined,
    requests: 0,
    refused: 0,
    read: false,
    extra: false,
    turnRequests: 0,
    turnRefused: 0,
    turnOk: 0,
    turnAnswered: false,
    turnLatestSeen: false,
    turnCut: false,
    turnRunaway: false,
    toolCalls: {} as Record<string, number>,
    keep: new Set<number>([1, 2, 10, 50, 100]),
    keptHistory: false,
    keptUntyped: 0,
};
function sse(text: string | undefined, toolUse: Json | undefined, usage: Json, model: string, stop = "end_turn"): Response {
    const frames: string[] = [];
    const send = (event: string, data: Json) => frames.push(`event: ${event}\ndata: ${JSON.stringify(data)}\n\n`);
    send("message_start", { type: "message_start", message: { id: `msg_h301_${control.requests}`, type: "message", role: "assistant", model, content: [], stop_reason: null, stop_sequence: null, usage: { ...usage, output_tokens: 0 } } });
    if (toolUse) {
        send("content_block_start", { type: "content_block_start", index: 0, content_block: { type: "tool_use", id: toolUse.id, name: toolUse.name, input: {} } });
        send("content_block_delta", { type: "content_block_delta", index: 0, delta: { type: "input_json_delta", partial_json: JSON.stringify(toolUse.input) } });
    } else {
        send("content_block_start", { type: "content_block_start", index: 0, content_block: { type: "text", text: "" } });
        send("content_block_delta", { type: "content_block_delta", index: 0, delta: { type: "text_delta", text: text ?? "" } });
    }
    send("content_block_stop", { type: "content_block_stop", index: 0 });
    send("message_delta", { type: "message_delta", delta: { stop_reason: toolUse ? "tool_use" : stop, stop_sequence: null }, usage });
    send("message_stop", { type: "message_stop" });
    return new Response(frames.join(""), { headers: { "content-type": "text/event-stream", "cache-control": "no-cache" } });
}
const cutTo = (full: string, limit: number): string => {
    if (tok(full) <= limit) return full;
    let low = 0;
    let high = full.length;
    while (low < high) {
        const middle = Math.ceil((low + high) / 2);
        if (tok(full.slice(0, middle)) <= limit) low = middle;
        else high = middle - 1;
    }
    return full.slice(0, Math.max(1, low));
};
let workdir = "";
const server = Bun.serve({
    port: 0,
    hostname: "127.0.0.1",
    idleTimeout: 120,
    async fetch(req) {
        const url = new URL(req.url);
        if (req.method !== "POST" || !url.pathname.endsWith("/messages"))
            return new Response(JSON.stringify({ type: "error", error: { type: "not_found_error", message: url.pathname } }), { status: 404 });
        const bodyText = await req.text();
        const body = JSON.parse(bodyText) as Json;
        control.requests += 1;
        const index = control.requests;
        const m = measure(body);
        const kind = m.toolNames.length > 0 ? "main" : "aux";
        const model = String(body.model ?? "model");
        const session = control.phase === "session";
        const latest = session && m.typedKept.includes(control.turn);
        const over = m.tokens > control.window;
        // A harness that compacts and asks again without end is stopped at the turn's sixty-first request.
        const runaway = session && control.turnRequests >= RUNAWAY;
        const { lastUserText: _last, ...counts } = m;
        const row = { i: index, phase: control.phase, turn: control.turn, kind, window: control.window, status: runaway ? 499 : over ? 400 : 200, maxTokens: body.max_tokens, bodyBytes: bytes(bodyText), latest, ...counts };
        appendFileSync(join(out, "requests.jsonl"), `${JSON.stringify(row)}\n`);
        if (runaway) {
            control.turnRequests += 1;
            control.turnRunaway = true;
            return new Response(JSON.stringify({ type: "error", error: { type: "invalid_request_error", message: `h301 rig: this turn has made more than ${RUNAWAY} requests` } }), { status: 400, headers: { "content-type": "application/json" } });
        }
        const firstRefusal = over && control.refused === 0;
        const firstHistory = session && !control.keptHistory && kind === "main" && (m.messageTags["session-history"] ?? 0) + (m.systemTags["session-history"] ?? 0) > 50;
        if (firstHistory) control.keptHistory = true;
        if (session) {
            control.turnRequests += 1;
            if (over) control.turnRefused += 1;
            else if (kind === "main") {
                control.turnOk += 1;
                if (latest) control.turnLatestSeen = true;
            }
        }
        // The first three requests of the day that hold a file result and no typed word of the person's are kept whole.
        const untyped = session && kind === "main" && !over && m.typed === 0 && m.results > 0 && control.keptUntyped < 3;
        if (untyped) control.keptUntyped += 1;
        if (untyped) writeFileSync(join(out, "requests", `turn-${control.turn}-request-${index}-untyped.json`), bodyText);
        if (firstRefusal || firstHistory || (session && kind === "main" && control.keep.has(control.turn) && control.turnOk + control.turnRefused === 1))
            writeFileSync(join(out, "requests", `turn-${control.turn}-request-${index}${over ? "-refused" : ""}${firstHistory ? "-history" : ""}.json`), bodyText);
        if (over) {
            control.refused += 1;
            return new Response(
                JSON.stringify({ type: "error", error: { type: "invalid_request_error", message: `prompt is too long: ${m.tokens} tokens > ${control.window} maximum` } }),
                { status: 400, headers: { "content-type": "application/json" } },
            );
        }
        const usage = { input_tokens: m.tokens, output_tokens: 0, cache_creation_input_tokens: 0, cache_read_input_tokens: 0 };
        const limit = typeof body.max_tokens === "number" ? body.max_tokens : Number.POSITIVE_INFINITY;
        const call = (name: string, input: Json) => sse(undefined, { id: `toolu_h301_${control.turn}_${index}`, name, input }, { ...usage, output_tokens: 40 }, model);
        const say = (full: string) => {
            const answer = cutTo(full, limit);
            const cut = answer.length < full.length;
            if (session && kind === "main") {
                if (latest && !cut) control.turnAnswered = true;
                if (cut) control.turnCut = true;
            }
            const stop = cut ? "max_tokens" : "end_turn";
            if (body.stream !== true)
                return new Response(JSON.stringify({ id: `msg_h301_${index}`, type: "message", role: "assistant", model, content: [{ type: "text", text: answer }], stop_reason: stop, stop_sequence: null, usage: { ...usage, output_tokens: tok(answer) } }), { headers: { "content-type": "application/json" } });
            return sse(answer, undefined, { ...usage, output_tokens: tok(answer) }, model, stop);
        };
        // A request with no tool is the harness's own: a title, or the summary of its own compaction.
        if (kind === "aux") return say(m.tokens > 1_500 ? SUMMARY : "Order of two calls in the module");
        if (!session) {
            if (control.seedCall && m.toolNames.includes("eidnara_memory")) {
                const input = control.seedCall;
                control.seedCall = undefined;
                control.seedCallId = `toolu_h301_seed_${index}`;
                return sse(undefined, { id: control.seedCallId, name: "eidnara_memory", input }, { ...usage, output_tokens: 30 }, model);
            }
            if (control.seedCallId && control.seedResult === undefined)
                for (const message of (body.messages as Json[]) ?? [])
                    for (const block of Array.isArray(message.content) ? (message.content as Json[]) : [])
                        if (block.type === "tool_result" && block.tool_use_id === control.seedCallId)
                            control.seedResult = typeof block.content === "string" ? block.content : JSON.stringify(block.content);
            return say("Recorded.");
        }
        if (!control.read && m.toolNames.includes("read")) {
            control.read = true;
            return call("read", harness === "pi" ? { path: fileName(control.turn) } : { filePath: join(workdir, fileName(control.turn)) });
        }
        if (!control.extra) {
            const plan = planned(control.turn, m.resultTags);
            if (plan && !planSkip.includes(plan.name) && m.toolNames.includes(plan.name)) {
                control.extra = true;
                control.toolCalls[plan.name] = (control.toolCalls[plan.name] ?? 0) + 1;
                return call(plan.name, plan.input);
            }
        }
        return say(`[answer-${String(control.turn).padStart(4, "0")}] ${ANSWER}`);
    },
});
const modelURL = `http://127.0.0.1:${server.port}`;
note(`scripted model at ${modelURL}, window ${windowTokens}, output limit ${outputLimit}, arm ${armName}, tools left out: ${excluded.join(",") || "none"}`);

// The daemon, the harness and the session.
interface Session {
    id: string;
    prompt(text: string): Promise<string | undefined>;
    command?(name: string): Promise<void>;
    close(): Promise<void>;
}
const extraMemory = (extraConfig.memory ?? {}) as Record<string, unknown>;
const memory = {
    enabled: true,
    // The fixture has no extractor: with capture on it answers the extraction with a fixed word and the product tells
    // the person that it could not read the messages. Capture stands in a request by its block alone.
    auto_capture: false,
    auto_inject: { enabled: arm.capture },
    auto_search: { enabled: arm.fold && arm.tools.includes("eidnara_search") },
    git_commit_indexing: { enabled: false },
    ...extraMemory,
};
// The shipped defaults where the repository's runners set test values (threshold 40, one protected tag).
const productConfig = {
    protected_tags: 20,
    execute_threshold_percentage: 65,
    history_summarizer: { model: "fixture/deterministic" },
    compaction: { enabled: arm.fold },
    ...extraConfig,
    memory,
};
const ui = (row: Json) => appendFileSync(join(out, "ui.jsonl"), `${JSON.stringify({ turn: control.turn, phase: control.phase, ...row })}\n`);
let stack: HermeticHostStack | undefined;
const startHost = async (dataDir: string) => {
    stack = await HermeticHostStack.start({
        dataDir,
        fixtureBin,
        startTimeoutMs: 120_000,
        daemonConfig: { ...productConfig, history_summarizer: { module_model: "fixture/deterministic" } },
    });
    await awaitStore(stack, workdir);
    note(`daemon up, data root ${dataDir} (${dataDir.length} bytes)`);
};
const piEnv = harness === "pi" ? createPiIsolatedEnv() : undefined;
async function startPi(window: number, leftOut: string[]): Promise<Session> {
    const env = piEnv as NonNullable<typeof piEnv>;
    // Pi's own compaction keeps 16,384 tokens free and 20,000 recent ones by default, more than a small window holds.
    const compaction = window <= 32_000 ? { enabled: true, reserveTokens: outputLimit, keepRecentTokens: Math.floor(window / 4) } : { enabled: true };
    const opts = {
        mockProviderURL: modelURL,
        env,
        modelContextLimit: window,
        piSettingsExtra: { compaction, retry: { enabled: false }, ...(arm.plugin ? {} : { packages: [] }) },
        eidnaraConfig: arm.plugin ? { host: { connection_file: stack?.connectionFile }, ...productConfig } : {},
    };
    writeConfigs(env, opts);
    const modelsPath = join(env.agentDir, "models.json");
    const models = JSON.parse(readFileSync(modelsPath, "utf8"));
    models.providers.anthropic.modelOverrides["claude-haiku-4-5"].maxTokens = outputLimit;
    writeFileSync(modelsPath, JSON.stringify(models, null, 2));
    const child = spawn(
        "node",
        [PI_CLI as string, "--mode", "rpc", "--no-extensions", ...(arm.plugin ? ["--extension", env.pluginDir] : []),
            "--no-skills", "--no-prompt-templates", "--no-themes", "--model", "anthropic/claude-haiku-4-5", "--api-key", "test-key-not-real",
            ...(arm.plugin && leftOut.length > 0 ? ["--exclude-tools", leftOut.join(",")] : [])],
        { cwd: env.workdir, env: childEnv(env, opts), stdio: ["pipe", "pipe", "pipe"] },
    );
    const rpc = new PiRpcProcess(child);
    let lastEvent = performance.now();
    let lastAssistantError: string | undefined;
    rpc.onEvent((event) => {
        lastEvent = performance.now();
        const type = String(event.type);
        if (type === "extension_ui_request") {
            ui({ method: event.method, title: event.title, message: event.message, text: event.statusText ?? event.text, key: event.statusKey ?? event.widgetKey, lines: event.widgetLines });
            if (["select", "confirm", "input", "editor"].includes(String(event.method)))
                child.stdin?.write(`${JSON.stringify({ type: "extension_ui_response", id: event.id, cancelled: true })}\n`);
        } else if (/compaction|retry|error/.test(type)) {
            ui({ event: type, reason: event.reason, errorMessage: event.errorMessage ?? event.error, aborted: event.aborted, willRetry: event.willRetry });
        } else if (type === "message_end") {
            const message = event.message as Json | undefined;
            if (message?.role === "assistant") lastAssistantError = message.stopReason === "error" ? String(message.errorMessage).slice(0, 300) : undefined;
        }
    });
    await Bun.sleep(300);
    if (child.exitCode !== null) throw new Error(`Pi exited at its start: ${rpc.getStderr().slice(-2000)}`);
    const state = await rpc.sendCommand<{ sessionId?: string }>("get_state", {}, { timeoutMs: 60_000 });
    const idle = async () => {
        for (let quiet = 0; quiet < 3; ) {
            await Bun.sleep(120);
            const s = (await rpc.sendCommand<Json>("get_state", {}, { timeoutMs: 60_000 })).data ?? {};
            const busy = s.isStreaming === true || s.isCompacting === true || performance.now() - lastEvent < 100;
            quiet = busy ? 0 : quiet + 1;
        }
    };
    return {
        id: String(state.data?.sessionId),
        prompt: async (text) => {
            lastAssistantError = undefined;
            const end = rpc.waitForEvent((event) => event.type === "agent_end", { timeoutMs: 240_000, label: "agent_end" });
            const response = await rpc.sendCommand("prompt", { message: text }, { timeoutMs: 240_000 });
            if (response.success === false) return `prompt refused: ${JSON.stringify(response).slice(0, 300)}`;
            await end;
            await idle();
            return lastAssistantError;
        },
        command: async (name) => {
            await rpc.sendCommand("prompt", { message: `/${name}` }, { timeoutMs: 30_000 });
            await Bun.sleep(2_500);
        },
        close: async () => {
            writeFileSync(join(out, `pi-stderr-${control.phase}.txt`), rpc.getStderr());
            await rpc.shutdown();
        },
    };
}

const ocEnv = harness === "opencode" ? createIsolatedEnv() : undefined;
let opencode: Awaited<ReturnType<typeof spawnOpencode>> | undefined;
// biome-ignore lint/suspicious/noExplicitAny: the SDK's types are not needed for a handful of calls.
let client: any;
async function startOpencode(window: number, leftOut: string[]): Promise<void> {
    opencode = await spawnOpencode({
        mockProviderURL: modelURL,
        existingEnv: ocEnv,
        ...(arm.plugin ? { userHostConnectionFile: stack?.connectionFile } : { provisionHost: false }),
        modelContextLimit: window,
        modelOutputLimit: outputLimit,
        eidnaraConfig: arm.plugin ? productConfig : {},
        openCodeConfigExtra: {
            ...(arm.plugin ? {} : { plugin: [] }),
            // With the product's fold off the harness's own compaction runs as its settings stand; setup had turned it off.
            ...(arm.fold ? {} : { compaction: { auto: true, prune: true } }),
            ...(arm.plugin && leftOut.length > 0 ? { tools: Object.fromEntries(leftOut.map((name) => [name, false])) } : {}),
        },
        extraEnv: { EIDNARA_LOG_PATH: join(out, "plugin.log") },
    });
    const sdk = await import("../../../packages/e2e-tests/node_modules/@opencode-ai/sdk/dist/index.js");
    client = sdk.createOpencodeClient({ baseUrl: opencode.url });
    void (async () => {
        try {
            const events = await client.event.subscribe();
            for await (const event of events.stream) {
                const type = String(event?.type);
                if (/toast|session\.error|compact/.test(type)) ui({ event: type, properties: JSON.stringify(event.properties ?? {}).slice(0, 1200) });
            }
        } catch (error) {
            ui({ event: "event stream ended", error: String(error).slice(0, 200) });
        }
    })();
}
async function opencodeSession(): Promise<Session> {
    const env = ocEnv as NonNullable<typeof ocEnv>;
    const created = await client.session.create({ query: { directory: env.workdir } });
    const id = String(created.data?.id);
    return {
        id,
        prompt: async (text) => {
            const result = await client.session.prompt({
                path: { id },
                body: { model: { providerID: "mock-anthropic", modelID: "mock-sonnet" }, parts: [{ type: "text", text }] },
                signal: AbortSignal.timeout(240_000),
            });
            if (result.error) return `prompt error: ${JSON.stringify(result.error).slice(0, 300)}`;
            const error = result.data?.info?.error;
            return error ? JSON.stringify(error).slice(0, 300) : undefined;
        },
        command: async (name) => {
            await client.session.command({ path: { id }, body: { command: name, arguments: "" } });
            await Bun.sleep(2_500);
        },
        close: async () => undefined,
    };
}
workdir = ((piEnv ?? ocEnv) as { workdir: string }).workdir;
const dataDir = harness === "pi" ? join((piEnv as NonNullable<typeof piEnv>).baseDir, "host") : (ocEnv as NonNullable<typeof ocEnv>).dataDir;
const baseDir = harness === "pi" ? (piEnv as NonNullable<typeof piEnv>).baseDir : join(dataDir, "..");
if (harness === "pi") mkdirSync(dataDir, { recursive: true });
mkdirSync(join(workdir, "notes"), { recursive: true });
let dayBytes = 0;
for (let turn = 1; turn <= turns; turn += 1) {
    const text = fileText(turn);
    dayBytes += bytes(text);
    writeFileSync(join(workdir, fileName(turn)), text);
}
note(`${turns} files in ${workdir}/notes, ${dayBytes} bytes`);
if (arm.plugin) await startHost(dataDir);

// The project's memory: `ruleCount` rules, the first through the product's own tool in a session of its own with
// every tool listed and a window of 200,000 tokens, the others through the fixture's control door.
if (arm.plugin && ruleCount > 0) {
    const started = performance.now();
    control.window = 10_000_000;
    control.seedCall = { action: "create", content: rule(1), category: "PROJECT_RULES" };
    if (harness === "opencode") await startOpencode(200_000, []);
    const seeding = harness === "pi" ? await startPi(200_000, []) : await opencodeSession();
    const error = await seeding.prompt("Record this rule as project memory.");
    await seeding.close();
    if (harness === "opencode") await opencode?.kill();
    const anchor = /"objectId":"(mem_[0-9a-f]{32})"/.exec(control.seedResult ?? "")?.[1] ?? /(mem_[0-9a-f]{32})/.exec(control.seedResult ?? "")?.[1];
    if (!anchor) throw new Error(`no anchor memory: ${error} ${control.seedResult}`);
    for (let n = 2; n <= ruleCount; n += 1) await stack?.memorySeed(anchor, memoryId(`h301-rule-${n}`), "PROJECT_RULES", rule(n));
    note(`seeded ${ruleCount} rules in ${Math.round(performance.now() - started)} ms; rule 1 has ${bytes(rule(1))} bytes, ${tok(rule(1))} tokens`);
}
control.window = windowTokens;
control.phase = "session";
if (harness === "opencode") await startOpencode(windowTokens, excluded);
const session = harness === "pi" ? await startPi(windowTokens, excluded) : await opencodeSession();
note(`session ${session.id}; ${turns} turns`);

let firstUnanswered: number | undefined;
let firstRefused: number | undefined;
let firstCut: number | undefined;
let failures = 0;
let answeredTurns = 0;
let done = 0;
for (let turn = 1; turn <= turns; turn += 1) {
    Object.assign(control, { turn, read: false, extra: false, turnRequests: 0, turnRefused: 0, turnOk: 0, turnAnswered: false, turnLatestSeen: false, turnCut: false, turnRunaway: false });
    const started = performance.now();
    let error: string | undefined;
    try {
        error = await Promise.race([
            session.prompt(`${marker(turn)} ${QUESTION}`),
            Bun.sleep(300_000).then(() => "the driver waited 300 s for the turn"),
        ]);
    } catch (thrown) {
        error = `thrown: ${String(thrown).slice(0, 300)}`;
    }
    const row = {
        turn, answered: control.turnAnswered, latestSeen: control.turnLatestSeen, requests: control.turnRequests, refused: control.turnRefused,
        cut: control.turnCut, runaway: control.turnRunaway, read: control.read, extra: control.extra, ms: Math.round(performance.now() - started), error,
    };
    appendFileSync(join(out, "turns.jsonl"), `${JSON.stringify(row)}\n`);
    done = turn;
    if (row.answered) {
        failures = 0;
        answeredTurns += 1;
    } else {
        failures += 1;
        firstUnanswered ??= turn;
        if (failures === 1) note(`turn ${turn}: not answered (${row.refused} refused of ${row.requests}; latest message seen: ${row.latestSeen}; cut: ${row.cut}) ${error ?? ""}`);
    }
    if (row.refused > 0) firstRefused ??= turn;
    if (row.cut) firstCut ??= turn;
    if (failures >= giveUp) break;
    if (turn % 25 === 0) note(`turn ${turn} done`);
}
control.turn = 9999;
try {
    if (arm.plugin) await session.command?.("eidnara-status");
} catch (error) {
    note(`status: ${String(error).slice(0, 200)}`);
}
await session.close();
await opencode?.kill().catch((error: unknown) => note(`opencode stop: ${String(error).slice(0, 200)}`));
if (stack) {
    writeFileSync(join(out, "host.log"), stack.hostLog());
    await stack.stop().catch((error: unknown) => note(`daemon stop: ${String(error).slice(0, 200)}`));
}
if (piEnv) {
    try {
        writeFileSync(join(out, "plugin.log"), readFileSync(join(piEnv.baseDir, "eidnara.log")));
    } catch {}
}
writeFileSync(
    join(out, "summary.json"),
    JSON.stringify({ cell, harness, arm: armName, window: windowTokens, rules: ruleCount, turns, done, answeredTurns, outputLimit, firstUnanswered, firstRefused, firstCut, requests: control.requests, refused: control.refused, toolCalls: control.toolCalls, dayBytes, base: baseDir, extraConfig, summarizer: summarizer || "the fixture's own", planSkip }, null, 2),
);
note(`done ${done} of ${turns} turns, ${answeredTurns} answered; first unanswered ${firstUnanswered ?? "none"}; first refused ${firstRefused ?? "none"}; first cut ${firstCut ?? "none"}; ${control.refused} refused of ${control.requests}; calls ${JSON.stringify(control.toolCalls)}`);
server.stop(true);
// The case has ended: its data root, its configuration home and its work directory go; the records in `out` stay.
if (arg("keep-base", "0") !== "1") {
    const { rmSync } = await import("node:fs");
    rmSync(baseDir, { recursive: true, force: true });
}
process.exit(0);
