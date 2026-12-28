// Seat h213 (outside, explore, fields): one cell of "the model changes under an open session".
// One process holds the scripted models with their meter (the seat's proxy end), the fixture daemon and one
// harness (Pi over RPC or `opencode serve`) with the built plugin, a project memory of a stated number of rules
// and a session of a stated number of turns whose model changes at the turns of a plan. The frame of the driver
// (the isolated homes, the fixture daemon, the seeding, the turn loop) is seat h201's `cell.ts`.
//   bun research-outside/h213-switch/cell.ts --harness pi|opencode --plan 0:A/m200,40:A/m32,80:A/m200 \
//       --rules 300 --turns 120 --out <dir> [--turn-tokens 1000] [--config-plan <turn>:<json>,...]
// A plan entry is `<turn>:<provider>/<model>`; the entry of turn 0 is the session's first model. Provider `A` is
// the harness's Anthropic provider at the proxy (`anthropic` in Pi, `pa` in OpenCode), `G` a second provider
// (`gateway`) at the proxy's `/gw` door. Tokens are counted with ai-tokenizer 1.0.6, encoding `claude`, times the
// model's own factor: that product is the model's "own way of counting".
import { spawn } from "node:child_process";
import { createHash } from "node:crypto";
import { appendFileSync, mkdirSync, readFileSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import Tokenizer from "../../node_modules/ai-tokenizer/dist/index.js";
import * as claudeEncoding from "../../node_modules/ai-tokenizer/dist/encoding/claude.js";
import { createIsolatedEnv, spawnOpencode, writeConfigs as writeOpencodeConfigs } from "../../packages/e2e-tests/src/opencode-runner/spawn";
import { PiRpcProcess } from "../../packages/e2e-tests/src/pi-runner/rpc-client";
import { awaitStore, memoryId } from "../../packages/e2e-tests/src/pi-runner/rust-fixture";
import { childEnv, createPiIsolatedEnv, PI_CLI, writeConfigs } from "../../packages/e2e-tests/src/pi-runner/spawn";
import { HermeticHostStack } from "../../packages/e2e-tests/src/rust-runner/hermetic-host";

type Json = Record<string, unknown>;
const arg = (name: string, fallback?: string): string => {
    const at = process.argv.indexOf(`--${name}`);
    const value = at < 0 ? fallback : process.argv[at + 1];
    if (value === undefined) throw new Error(`--${name} is needed`);
    return value;
};
const harness = arg("harness") as "pi" | "opencode";
const ruleCount = Number(arg("rules", "300"));
const turns = Number(arg("turns", "120"));
const out = arg("out");
const turnTokens = Number(arg("turn-tokens", "1000"));
const giveUp = Number(arg("give-up", "12"));
const extraConfig = JSON.parse(arg("config-extra", "{}")) as Json;
const fixtureBin = arg("fixture", join(import.meta.dir, "../../target/release/examples/direct_host_fixture"));
const autoCapture = arg("capture", "0") === "1";
// The daemon's model refuses each call it is asked from the first of these turns up to the second.
const refuseFrom = Number(arg("refuse-from", "0")) || Number.POSITIVE_INFINITY;
const refuseUntil = Number(arg("refuse-until", "0")) || Number.POSITIVE_INFINITY;
// A summarizer that takes time: each call of the daemon's own model is held for so many seconds before the fixture
// answers it (0: the fixture answers at once, in about 25 ms).
const summarySeconds = Number(arg("summary-seconds", "0"));
const pauseFrom = Number(arg("pause-from", "0"));
const pauseSeconds = Number(arg("pause-seconds", "0"));
// Notes of the agent (`eidnara_note`), one a turn from turn 3 on, as seat h201's driver wrote them.
const noteCount = Number(arg("notes", "0"));
const toolPlan = new Map<number, { name: string; input: Json }>();
for (let n = 1; n <= noteCount; n += 1)
    toolPlan.set(2 + n, { name: "eidnara_note", input: { action: "write", content: `Note ${n}: the handler of batch ${n} holds the lock while the queue drains, so the order of the two calls may not change before the migration of that batch has run.` } });
// The fixture's control door takes one call at a time.
let controlQueue: Promise<unknown> = Promise.resolve();
const ctl = <T>(call: () => Promise<T>): Promise<T> => {
    const next = controlQueue.then(call, call);
    controlQueue = next.catch(() => undefined);
    return next;
};

// The scripted models. `window` is what the model takes, `stated` what the harness is told (undefined: the
// harness is told no window), `factor` the model's count of a text over the `claude` count, `cache` the name
// under which the provider keeps its prompt cache (two names of one model share it).
interface Model { provider: "A" | "G"; id: string; window: number; stated?: number; output: number; factor: number; cache: string }
const MODELS: Model[] = [
    { provider: "A", id: "m200", window: 200_000, stated: 200_000, output: 8_192, factor: 1, cache: "A/m200" },
    { provider: "A", id: "m32", window: 32_000, stated: 32_000, output: 4_096, factor: 1, cache: "A/m32" },
    { provider: "A", id: "m32-20261101", window: 32_000, stated: 32_000, output: 4_096, factor: 1, cache: "A/m32" },
    { provider: "A", id: "m16", window: 16_000, stated: 16_000, output: 4_096, factor: 1, cache: "A/m16" },
    { provider: "A", id: "m12", window: 12_000, stated: 12_000, output: 4_096, factor: 1, cache: "A/m12" },
    { provider: "G", id: "m32", window: 32_000, stated: 32_000, output: 4_096, factor: 1, cache: "G/m32" },
    { provider: "G", id: "x32", window: 32_000, stated: 32_000, output: 4_096, factor: 1.35, cache: "G/x32" },
    { provider: "G", id: "x200", window: 200_000, stated: 200_000, output: 8_192, factor: 1.35, cache: "G/x200" },
    { provider: "G", id: "nowin", window: 32_000, stated: undefined, output: 4_096, factor: 1, cache: "G/nowin" },
];
const modelOf = (key: string): Model => {
    const found = MODELS.find((m) => `${m.provider}/${m.id}` === key);
    if (!found) throw new Error(`no model ${key}`);
    return found;
};
const plan = new Map<number, Model>(arg("plan").split(",").map((entry) => {
    const at = entry.indexOf(":");
    return [Number(entry.slice(0, at)), modelOf(entry.slice(at + 1))] as const;
}));
const first = plan.get(0);
if (!first) throw new Error("the plan needs an entry of turn 0");
// A plan of the daemon's user configuration: at the turn, the keys of the JSON are merged into the file's top.
const configPlan = new Map<number, Json>();
for (const entry of arg("config-plan", "").split(";").filter(Boolean)) {
    const at = entry.indexOf(":");
    configPlan.set(Number(entry.slice(0, at)), JSON.parse(entry.slice(at + 1)) as Json);
}
const providerName = (p: "A" | "G") => (p === "G" ? "gateway" : harness === "pi" ? "anthropic" : "pa");
mkdirSync(join(out, "requests"), { recursive: true });
const cell = arg("name", `${harness}-${arg("plan").replaceAll("/", ".").replaceAll(":", "-").replaceAll(",", "_")}`);
const note = (line: string) => {
    const text = `[${cell}] ${new Date().toISOString()} ${line}`;
    console.log(text);
    appendFileSync(join(out, "driver.log"), `${text}\n`);
};

const tokenizer = new Tokenizer({
    ...claudeEncoding,
    stringEncoder: Object.assign(Object.create(null) as Record<string, number>, claudeEncoding.stringEncoder),
});
const tok = (text: string): number => (text.length === 0 ? 0 : tokenizer.encode(text, "all").length);
const bytes = (text: string): number => Buffer.byteLength(text, "utf8");
const sha = (text: string): string => createHash("sha256").update(text).digest("hex").slice(0, 12);

// Made-up text. A rule of ordinary length is one sentence of 95 to 150 bytes (seat h201's rules).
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
const rule = (n: number): string =>
    `Rule ${n}: in the ${pick(AREAS, n)} module, ${pick(VERBS, n * 3)} every ${pick(NOUNS, n * 7)} of batch ${n} ${pick(ENDS, n * 11)}.`;
const QUESTION =
    "Look at the next step of the plan for the module we are in, say which file you would open first and why, " +
    "and tell me what could go wrong if we change the order of the two calls that we talked about before. " +
    "Keep to what the project's rules say, name the rule that you used, and do not start on the change yet.";
const marker = (turn: number) => `[turn-${String(turn).padStart(4, "0")}]`;
// An answer of about `turnTokens` tokens in the `claude` count, different in each turn.
const answerOf = (turn: number): string => {
    let text = `${marker(turn)} I would open the handler of the module first, since the order of the two calls is decided there.`;
    for (let n = 1; tok(text) < turnTokens - 70; n += 1)
        text += ` In step ${n} of turn ${turn} the ${pick(NOUNS, turn + n)} of the ${pick(AREAS, turn * 3 + n)} module reads the record of batch ${turn * 100 + n} that the ${pick(NOUNS, turn + n * 7)} wrote, so I would ${pick(VERBS, turn + n * 3)} it ${pick(ENDS, turn + n)} and leave the ${pick(AREAS, n)} ${pick(NOUNS, n * 3)} as it is.`;
    return text;
};

// The scripted models and their meter.
const control = {
    phase: "seed" as "seed" | "session",
    turn: 0,
    seedCall: undefined as Json | undefined,
    seedCallId: "",
    seedResult: undefined as string | undefined,
    requests: 0,
    refused: 0,
    turnRequests: 0,
    turnRefused: 0,
    turnLatestSeen: false,
    turnOk: 0,
    turnMain: 0,
    keep: new Set<number>([1, 2, 39, 40, 41, 42, 79, 80, 81, 82, 120]),
    caches: new Map<string, string>(),
    previousMain: "",
    previousBlock: "",
    previousHistory: "",
};
const blockText = (block: unknown): string => {
    const b = block as Json;
    if (typeof b?.text === "string") return b.text;
    if (b?.type === "tool_use") return JSON.stringify(b.input ?? {});
    if (b?.type === "tool_result") return typeof b.content === "string" ? b.content : ((b.content as unknown[] | undefined) ?? []).map(blockText).join("\n");
    if (typeof b?.thinking === "string") return b.thinking;
    return "";
};
const contentText = (content: unknown): string =>
    typeof content === "string" ? content : Array.isArray(content) ? content.map(blockText).join("\n") : "";
const TAG = /<([a-z][a-z0-9_-]*)>[\s\S]*?<\/\1>/g;
// The prompt as the provider's cache reads it: tools, system, messages, without the cache marks themselves.
const promptOf = (body: Json): string =>
    JSON.stringify([body.tools ?? [], body.system ?? "", body.messages ?? []], (key, value) => (key === "cache_control" ? undefined : value));
const commonPrefix = (a: string, b: string): number => {
    const x = Buffer.from(a, "utf8");
    const y = Buffer.from(b, "utf8");
    const end = Math.min(x.length, y.length);
    let at = 0;
    while (at < end && x[at] === y[at]) at += 1;
    return at;
};
function measure(body: Json, factor: number) {
    const count = (text: string) => Math.ceil(tok(text) * factor);
    const system = contentText(body.system);
    const tools = Array.isArray(body.tools) ? (body.tools as Json[]) : [];
    const messages = Array.isArray(body.messages) ? (body.messages as Json[]) : [];
    const messageTexts = messages.map((m) => contentText(m.content));
    const messagesText = messageTexts.join("\n");
    const toolsText = tools.map((t) => JSON.stringify(t)).join("\n");
    const tags: Record<string, { count: number; bytes: number; tokens: number; where: string; sha: string }> = {};
    for (const [where, text] of [["system", system], ["messages", messagesText]] as const) {
        for (const match of text.matchAll(TAG)) {
            const name = match[1] as string;
            const row = (tags[name] ??= { count: 0, bytes: 0, tokens: 0, where, sha: "" });
            row.count += 1;
            row.bytes += bytes(match[0]);
            row.tokens += count(match[0]);
            row.sha = sha(row.sha + match[0]);
        }
    }
    const systemTokens = count(system);
    const toolsTokens = count(toolsText);
    const messagesTokens = count(messagesText);
    return {
        systemBytes: bytes(system), systemTokens, toolsBytes: bytes(toolsText), toolsTokens, toolCount: tools.length,
        toolNames: tools.map((t) => String(t.name)),
        messagesBytes: bytes(messagesText), messagesTokens,
        firstMessageBytes: bytes(messageTexts[0] ?? ""), firstMessageSha: sha(messageTexts[0] ?? ""),
        messageCount: messages.length,
        tokens: systemTokens + toolsTokens + messagesTokens,
        tags, messagesText,
        cacheMarks: (JSON.stringify(body).match(/"cache_control"/g) ?? []).length,
    };
}
function sse(text: string | undefined, toolUse: Json | undefined, usage: Json, model: string, stop = "end_turn"): Response {
    const frames: string[] = [];
    const send = (event: string, data: Json) => frames.push(`event: ${event}\ndata: ${JSON.stringify(data)}\n\n`);
    send("message_start", { type: "message_start", message: { id: `msg_h213_${control.requests}`, type: "message", role: "assistant", model, content: [], stop_reason: null, stop_sequence: null, usage: { ...usage, output_tokens: 0 } } });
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
        const door = url.pathname.startsWith("/gw") ? "G" : "A";
        const name = String(body.model ?? "");
        const model = MODELS.find((candidate) => candidate.provider === door && candidate.id === name);
        const window = control.phase === "seed" ? 10_000_000 : (model?.window ?? 10_000_000);
        const m = measure(body, model?.factor ?? 1);
        const kind = m.toolCount > 0 ? "main" : "aux";
        const latest = control.phase === "session" && m.messagesText.includes(marker(control.turn));
        const over = m.tokens > window;
        const prompt = promptOf(body);
        const promptBytes = bytes(prompt);
        const cacheName = model?.cache ?? `${door}/${name}`;
        const cacheRead = m.cacheMarks > 0 ? commonPrefix(control.caches.get(cacheName) ?? "", prompt) : 0;
        const block = m.tags["project-memory"];
        const history = m.tags["session-history"];
        const row = {
            i: index, phase: control.phase, turn: control.turn, kind, door, model: name, known: model !== undefined, window,
            bodyBytes: bytes(bodyText), tokens: m.tokens, maxTokens: body.max_tokens, status: over ? 400 : 200, latest,
            systemBytes: m.systemBytes, systemTokens: m.systemTokens, toolsBytes: m.toolsBytes, toolsTokens: m.toolsTokens,
            messagesBytes: m.messagesBytes, messagesTokens: m.messagesTokens, messageCount: m.messageCount,
            firstMessageBytes: m.firstMessageBytes, firstMessageSha: m.firstMessageSha,
            promptBytes, cacheMarks: m.cacheMarks, cacheName, cacheReadBytes: cacheRead, cacheWriteBytes: promptBytes - cacheRead,
            sameAsPreviousMain: kind === "main" ? commonPrefix(control.previousMain, prompt) : undefined,
            blockBytes: block?.bytes ?? 0, blockTokens: block?.tokens ?? 0, blockSha: block?.sha ?? "",
            blockChanged: kind === "main" ? (block?.sha ?? "") !== control.previousBlock : undefined,
            historyBytes: history?.bytes ?? 0, historyTokens: history?.tokens ?? 0, historyCount: history?.count ?? 0, historySha: history?.sha ?? "",
            historyChanged: kind === "main" ? (history?.sha ?? "") !== control.previousHistory : undefined,
            systemHead: kind === "aux" ? contentText(body.system).slice(0, 90) : undefined,
            tags: Object.fromEntries(Object.entries(m.tags).map(([tag, value]) => [tag, { count: value.count, bytes: value.bytes, tokens: value.tokens, where: value.where }])),
        };
        appendFileSync(join(out, "requests.jsonl"), `${JSON.stringify(row)}\n`);
        if (control.phase === "session") {
            control.turnRequests += 1;
            if (kind === "main" && latest && !over) control.turnLatestSeen = true;
            if (kind === "main" && !over) control.turnOk += 1;
            if (over) control.turnRefused += 1;
            if (kind === "main") {
                control.turnMain += 1;
                control.previousMain = prompt;
                control.previousBlock = block?.sha ?? "";
                control.previousHistory = history?.sha ?? "";
            }
        }
        const firstRefusal = over && control.refused === 0;
        if (over) control.refused += 1;
        if (firstRefusal || (control.phase === "session" && kind === "main" && control.keep.has(control.turn) && control.turnMain === 1))
            writeFileSync(join(out, "requests", `turn-${control.turn}-request-${index}${over ? "-refused" : ""}.json`), bodyText);
        if (over)
            return new Response(
                JSON.stringify({ type: "error", error: { type: "invalid_request_error", message: `prompt is too long: ${m.tokens} tokens > ${window} maximum` } }),
                { status: 400, headers: { "content-type": "application/json" } },
            );
        if (m.cacheMarks > 0) control.caches.set(cacheName, prompt);
        const readTokens = promptBytes > 0 ? Math.floor((m.tokens * cacheRead) / promptBytes) : 0;
        const plain = m.cacheMarks > 0 ? Math.min(8, m.tokens - readTokens) : m.tokens;
        const usage = { input_tokens: plain, output_tokens: 0, cache_creation_input_tokens: m.tokens - readTokens - plain, cache_read_input_tokens: readTokens };
        if (control.seedCall && m.toolNames.includes("eidnara_memory")) {
            const input = control.seedCall;
            control.seedCall = undefined;
            control.seedCallId = `toolu_h213_seed_${index}`;
            return sse(undefined, { id: control.seedCallId, name: "eidnara_memory", input }, { ...usage, output_tokens: 30 }, name);
        }
        const planned = control.phase === "session" && kind === "main" ? toolPlan.get(control.turn) : undefined;
        if (planned && m.toolNames.includes(planned.name)) {
            toolPlan.delete(control.turn);
            return sse(undefined, { id: `toolu_h213_plan_${index}`, name: planned.name, input: planned.input }, { ...usage, output_tokens: 60 }, name);
        }
        if (control.seedCallId && control.seedResult === undefined) {
            for (const message of (body.messages as Json[]) ?? [])
                for (const part of Array.isArray(message.content) ? (message.content as Json[]) : [])
                    if (part.type === "tool_result" && part.tool_use_id === control.seedCallId) control.seedResult = blockText(part);
        }
        const full = kind === "aux" ? "Order of two calls in the module" : control.phase === "seed" ? "Recorded." : answerOf(control.turn);
        const limit = typeof body.max_tokens === "number" ? body.max_tokens : Number.POSITIVE_INFINITY;
        let answer = full;
        if (tok(full) > limit) {
            let low = 0;
            let high = full.length;
            while (low < high) {
                const middle = Math.ceil((low + high) / 2);
                if (tok(full.slice(0, middle)) <= limit) low = middle;
                else high = middle - 1;
            }
            answer = full.slice(0, Math.max(1, low));
        }
        const stop = answer.length < full.length ? "max_tokens" : "end_turn";
        const outTokens = Math.ceil(tok(answer) * (model?.factor ?? 1));
        if (body.stream !== true)
            return new Response(JSON.stringify({ id: `msg_h213_${index}`, type: "message", role: "assistant", model: name, content: [{ type: "text", text: answer }], stop_reason: stop, stop_sequence: null, usage: { ...usage, output_tokens: outTokens } }), { headers: { "content-type": "application/json" } });
        return sse(answer, undefined, { ...usage, output_tokens: outTokens }, name, stop);
    },
});
const modelURL = `http://127.0.0.1:${server.port}`;
note(`scripted models at ${modelURL}; plan ${arg("plan")}; ${turns} turns of about ${turnTokens} tokens; ${ruleCount} rules`);

// The daemon, the harness and the session.
interface Session {
    id: string;
    prompt(text: string): Promise<string | undefined>;
    command?(name: string): Promise<void>;
    switchModel(model: Model): Promise<string>;
    close(): Promise<void>;
}
const memory = { enabled: true, auto_capture: autoCapture, auto_search: { enabled: false }, git_commit_indexing: { enabled: false } };
const productConfig = { execute_threshold_percentage: 65, history_summarizer: { model: "fixture/deterministic" }, memory, ...extraConfig };
const daemonConfig = { history_summarizer: { module_model: "fixture/deterministic" }, memory, ...extraConfig };
const ui = (row: Json) => appendFileSync(join(out, "ui.jsonl"), `${JSON.stringify({ turn: control.turn, phase: control.phase, ...row })}\n`);
let stack: HermeticHostStack | undefined;
const startHost = async (dataDir: string, workdir: string) => {
    stack = await HermeticHostStack.start({ dataDir, fixtureBin, startTimeoutMs: 120_000, daemonConfig });
    await awaitStore(stack, workdir);
    note(`daemon up, data root ${dataDir} (${dataDir.length} bytes)`);
    return stack;
};
const smallest = Math.min(...[...plan.values()].map((m) => m.stated ?? 128_000));
const piEnv = harness === "pi" ? createPiIsolatedEnv() : undefined;
async function startPi(): Promise<Session> {
    const env = piEnv as NonNullable<typeof piEnv>;
    // Pi's own compaction as a person has it; where a model of the plan states 16,000 tokens or fewer, Pi's default
    // reserve of 16,384 is the whole window, so the reserve is the output limit there (seat h201's setting).
    const compaction = smallest <= 16_000 ? { enabled: true, reserveTokens: 4_096, keepRecentTokens: 4_000 } : { enabled: true };
    const opts = {
        mockProviderURL: modelURL,
        env,
        piSettingsExtra: {
            compaction,
            retry: { enabled: false },
            defaultProvider: providerName(first.provider),
            defaultModel: first.id,
            enabledModels: MODELS.map((m) => `${providerName(m.provider)}/${m.id}`),
        },
        eidnaraConfig: { host: { connection_file: stack?.connectionFile }, ...productConfig },
    };
    writeConfigs(env, opts);
    const piModel = (m: Model) => ({
        id: m.id, name: m.id, ...(m.stated ? { contextWindow: m.stated } : {}), maxTokens: m.output, reasoning: false,
        input: ["text"], cost: { input: 0, output: 0, cacheRead: 0, cacheWrite: 0 },
    });
    const models = {
        providers: {
            anthropic: { baseUrl: modelURL, apiKey: "test-key-not-real", models: MODELS.filter((m) => m.provider === "A").map(piModel) },
            gateway: { baseUrl: `${modelURL}/gw`, api: "anthropic-messages", apiKey: "test-key-not-real", models: MODELS.filter((m) => m.provider === "G").map(piModel) },
        },
    };
    writeFileSync(join(env.agentDir, "models.json"), JSON.stringify(models, null, 2));
    const child = spawn(
        "node",
        [PI_CLI as string, "--mode", "rpc", "--no-extensions", "--extension", env.pluginDir, "--no-skills", "--no-prompt-templates", "--no-themes",
            "--model", `${providerName(first.provider)}/${first.id}`, "--api-key", "test-key-not-real"],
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
        } else if (/compaction|retry|error|model/.test(type)) {
            ui({ event: type, reason: event.reason, errorMessage: event.errorMessage ?? event.error, aborted: event.aborted, willRetry: event.willRetry });
        } else if (type === "message_end") {
            const message = event.message as Json | undefined;
            if (message?.role === "assistant") lastAssistantError = message.stopReason === "error" ? String(message.errorMessage).slice(0, 300) : undefined;
        }
    });
    await Bun.sleep(300);
    if (child.exitCode !== null) throw new Error(`Pi exited at its start: ${rpc.getStderr().slice(-2000)}`);
    const state = await rpc.sendCommand<{ sessionId?: string; model?: Json }>("get_state", {}, { timeoutMs: 60_000 });
    note(`Pi's first model: ${JSON.stringify(state.data?.model ?? null).slice(0, 200)}`);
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
        switchModel: async (model) => {
            const response = await rpc.sendCommand<Json>("set_model", { provider: providerName(model.provider), modelId: model.id }, { timeoutMs: 30_000 });
            return response.success ? `set_model answered (contextWindow ${String(response.data?.contextWindow)})` : `set_model refused: ${JSON.stringify(response).slice(0, 200)}`;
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
const current = { model: first };
async function startOpencode(): Promise<void> {
    const ocModel = (m: Model) => ({
        id: m.id, name: m.id, cost: { input: 0, output: 0 }, ...(m.stated ? { limit: { context: m.stated, output: m.output } } : {}),
        modalities: { input: ["text"], output: ["text"] }, options: {},
    });
    const ocProvider = (p: "A" | "G") => ({
        api: "@ai-sdk/anthropic", name: p === "A" ? "PA" : "Gateway", npm: "@ai-sdk/anthropic", env: [],
        options: { baseURL: p === "A" ? modelURL : `${modelURL}/gw` },
        models: Object.fromEntries(MODELS.filter((m) => m.provider === p).map((m) => [m.id, ocModel(m)])),
    });
    opencode = await spawnOpencode({
        mockProviderURL: modelURL,
        existingEnv: ocEnv,
        userHostConnectionFile: stack?.connectionFile,
        eidnaraConfig: productConfig,
        openCodeConfigExtra: { provider: { pa: ocProvider("A"), gateway: ocProvider("G") }, model: `${providerName(first.provider)}/${first.id}` },
        extraEnv: { EIDNARA_LOG_PATH: join(out, "plugin.log") },
    });
    const sdk = await import("../../packages/e2e-tests/node_modules/@opencode-ai/sdk/dist/index.js");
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
                body: { model: { providerID: providerName(current.model.provider), modelID: current.model.id }, parts: [{ type: "text", text }] },
            });
            if (result.error) return `prompt error: ${JSON.stringify(result.error).slice(0, 300)}`;
            const error = result.data?.info?.error;
            return error ? JSON.stringify(error).slice(0, 300) : undefined;
        },
        command: async (name) => {
            await client.session.command({ path: { id }, body: { command: name, arguments: "" } });
            await Bun.sleep(2_500);
        },
        switchModel: async (model) => {
            current.model = model;
            return `the next prompt names ${providerName(model.provider)}/${model.id}`;
        },
        close: async () => undefined,
    };
}
const workdir = (piEnv ?? ocEnv)?.workdir as string;
const dataDir = harness === "pi" ? join((piEnv as NonNullable<typeof piEnv>).baseDir, "host") : (ocEnv as NonNullable<typeof ocEnv>).dataDir;
if (harness === "pi") mkdirSync(dataDir, { recursive: true });
await startHost(dataDir, workdir);
if (harness === "opencode") await startOpencode();
const open = () => (harness === "pi" ? startPi() : opencodeSession());

// A project memory of `ruleCount` rules: the first through the product's own tool in a session of its own, the
// others through the fixture's control door, which commits a verified project memory beside the first.
if (ruleCount > 0) {
    const started = performance.now();
    control.seedCall = { action: "create", content: rule(1), category: "PROJECT_RULES" };
    const seeding = await open();
    const error = await seeding.prompt("Record this rule as project memory.");
    await seeding.close();
    const anchor = /"objectId":"(mem_[0-9a-f]{32})"/.exec(control.seedResult ?? "")?.[1];
    if (!anchor) throw new Error(`no anchor memory: ${error} ${control.seedResult}`);
    for (let n = 2; n <= ruleCount; n += 1) await stack?.memorySeed(anchor, memoryId(`h213-rule-${n}`), "PROJECT_RULES", rule(n));
    note(`seeded ${ruleCount} rules in ${Math.round(performance.now() - started)} ms`);
}
control.phase = "session";
control.caches.clear();

const session = await open();
note(`session ${session.id}`);
let sessionOver = false;
if (summarySeconds > 0) {
    void (async () => {
        let seen = (await ctl(async () => stack?.backendCounters()))?.blocked ?? 0;
        await ctl(async () => stack?.blockNextBackendCall());
        while (!sessionOver) {
            await Bun.sleep(100);
            const blocked = (await ctl(async () => stack?.backendCounters()))?.blocked ?? 0;
            if (blocked === seen) continue;
            seen = blocked;
            await Bun.sleep(summarySeconds * 1000);
            await ctl(async () => stack?.blockNextBackendCall());
            await ctl(async () => stack?.releaseBlockedBackendCall());
        }
    })().catch((error: unknown) => note(`slow summarizer: ${String(error).slice(0, 200)}`));
}
let failures = 0;
let done = 0;
let firstRefused: number | undefined;
let firstUnanswered: number | undefined;
let model = first;
for (let turn = 1; turn <= turns; turn += 1) {
    control.turn = turn;
    control.turnRequests = 0;
    control.turnRefused = 0;
    control.turnLatestSeen = false;
    control.turnOk = 0;
    control.turnMain = 0;
    // A person reads and types between two turns: from the turn behind `--pause-from` on, so many seconds.
    if (pauseSeconds > 0 && turn > pauseFrom) await Bun.sleep(pauseSeconds * 1000);
    const next = plan.get(turn);
    if (next) {
        model = next;
        note(`turn ${turn}: the model changes to ${next.provider}/${next.id} (takes ${next.window}, states ${next.stated ?? "no window"}, factor ${next.factor}): ${await session.switchModel(next)}`);
    }
    const change = configPlan.get(turn);
    if (change) {
        // The summarizer's keys in the two files a person has: the harness's own (`plugin`) and the daemon's (`daemon`).
        const files = { plugin: join(workdir, "..", "config", "eidnara", "eidnara.jsonc"), daemon: join(dataDir, "fixture-config", "eidnara", "eidnara.jsonc") };
        for (const [side, path] of Object.entries(files)) {
            const keys = change[side] as Json | undefined;
            if (!keys) continue;
            const file = JSON.parse(readFileSync(path, "utf8")) as Json;
            const summarizer = { ...((file.history_summarizer as Json | undefined) ?? {}) };
            for (const [key, value] of Object.entries(keys)) {
                if (value === null) delete summarizer[key];
                else summarizer[key] = value;
            }
            writeFileSync(path, JSON.stringify({ ...file, history_summarizer: summarizer }, null, 2));
            note(`turn ${turn}: ${side} file, history_summarizer is now ${JSON.stringify(summarizer)}`);
        }
    }
    if (turn === refuseUntil) await ctl(async () => stack?.backendSuccess());
    if (turn >= refuseFrom && turn < refuseUntil) await ctl(async () => stack?.failNextBackendCall());
    const backendBefore = await ctl(async () => stack?.backendCounters());
    const started = performance.now();
    let error: string | undefined;
    try {
        error = await session.prompt(`${marker(turn)} ${QUESTION}`);
    } catch (thrown) {
        error = `thrown: ${String(thrown).slice(0, 300)}`;
    }
    const backendAfter = await ctl(async () => stack?.backendCounters());
    const row = {
        turn, model: `${model.provider}/${model.id}`, answered: control.turnOk > 0, latestSeen: control.turnLatestSeen,
        requests: control.turnRequests, refused: control.turnRefused, ms: Math.round(performance.now() - started), error,
        backendStarted: (backendAfter?.started ?? 0) - (backendBefore?.started ?? 0),
        backendCompleted: (backendAfter?.completed ?? 0) - (backendBefore?.completed ?? 0),
        backendFailed: (backendAfter?.failed ?? 0) - (backendBefore?.failed ?? 0),
    };
    appendFileSync(join(out, "turns.jsonl"), `${JSON.stringify(row)}\n`);
    done = turn;
    if (row.refused > 0) firstRefused ??= turn;
    if (!row.latestSeen) {
        failures += 1;
        firstUnanswered ??= turn;
        if (failures === 1) note(`turn ${turn}: ${row.answered ? "answered without the latest message" : "not answered"} (${row.refused} refused of ${row.requests}) ${error ?? ""}`);
    } else failures = 0;
    if (failures >= giveUp) break;
    if (turn % 20 === 0) note(`turn ${turn} done`);
}
control.turn = 9999;
sessionOver = true;
if (summarySeconds > 0) {
    await ctl(async () => stack?.backendSuccess());
    await ctl(async () => stack?.releaseBlockedBackendCall());
}
try {
    await session.command?.("eidnara-status");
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
writeFileSync(join(out, "summary.json"), JSON.stringify({ cell, harness, plan: arg("plan"), rules: ruleCount, turns, turnTokens, done, firstRefused, firstUnanswered, requests: control.requests, refused: control.refused, base: piEnv?.baseDir ?? ocEnv?.workdir }, null, 2));
note(`done ${done} of ${turns} turns; first refused ${firstRefused ?? "none"}; first unanswered ${firstUnanswered ?? "none"}; ${control.refused} refused of ${control.requests}`);
server.stop(true);
process.exit(0);
