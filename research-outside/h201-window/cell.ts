// Seat h201 (outside, explore, fields): one cell of "memory against the model's context window".
// One process holds the scripted model with its meter (the seat's proxy end), the fixture daemon, and one
// harness (Pi over RPC or `opencode serve`) with the built plugin, a model of a stated window, a project memory
// of a stated number of rules, and a session of a stated number of turns.
//   bun research-outside/h201-window/cell.ts --harness pi|opencode --arm on|off|none --window 8000 --rules 30 \
//       --turns 300 --out <dir> [--enforce 1] [--budget 4000] [--model-switch <turn>:<window>]
// Arms: on = the product with memory on; off = the product with memory.enabled false; none = the harness alone.
// Tokens are counted with ai-tokenizer 1.0.6, encoding `claude` (the count the repository's own tests use).
import { spawn } from "node:child_process";
import { appendFileSync, mkdirSync, readFileSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import Tokenizer from "../../node_modules/ai-tokenizer/dist/index.js";
import * as claudeEncoding from "../../node_modules/ai-tokenizer/dist/encoding/claude.js";
import { createIsolatedEnv, spawnOpencode } from "../../packages/e2e-tests/src/opencode-runner/spawn";
import { PiRpcProcess } from "../../packages/e2e-tests/src/pi-runner/rpc-client";
import { awaitStore, memoryId } from "../../packages/e2e-tests/src/pi-runner/rust-fixture";
import { childEnv, createPiIsolatedEnv, PI_CLI, writeConfigs } from "../../packages/e2e-tests/src/pi-runner/spawn";
import { HermeticHostStack } from "../../packages/e2e-tests/src/rust-runner/hermetic-host";

const arg = (name: string, fallback?: string): string => {
    const at = process.argv.indexOf(`--${name}`);
    const value = at < 0 ? fallback : process.argv[at + 1];
    if (value === undefined) throw new Error(`--${name} is needed`);
    return value;
};
const harness = arg("harness") as "pi" | "opencode";
const arm = arg("arm") as "on" | "off" | "none";
const windowTokens = Number(arg("window"));
const ruleCount = Number(arg("rules", "0"));
const turns = Number(arg("turns", "5"));
const out = arg("out");
const enforce = arg("enforce", "1") === "1";
const budget = arg("budget", "");
const ruleKind = arg("rule-kind", "prose");
const [switchTurn, switchWindow] = arg("model-switch", "0:0").split(":").map(Number);
const noteCount = Number(arg("notes", "0"));
// A cell ends at so many turns in a row with no answer.
const giveUp = Number(arg("give-up", "5"));
// Pi's `compaction.reserveTokens` for a small window, where the output limit is not what is wanted.
const piReserve = Number(arg("pi-reserve", "0"));
const todoCount = Number(arg("todos", "0"));
const toolPlan = new Map<number, { name: string; input: Record<string, unknown> }>();
const todoList = (done: number) =>
    Array.from({ length: todoCount }, (_, n) => ({
        content: `Step ${n + 1}: read the call sites of batch ${n + 1}, write down which of them owns the lock, and ask before the order changes.`,
        status: n < done ? "completed" : n === done ? "in_progress" : "pending",
        priority: n % 3 === 0 ? "high" : "medium",
    }));
if (todoCount > 0) for (const [turn, done] of [[2, 0], [20, 3], [60, 6]] as const) toolPlan.set(turn, { name: "todowrite", input: { todos: todoList(done) } });
for (let n = 1; n <= noteCount; n += 1)
    toolPlan.set(2 + n, { name: "eidnara_note", input: { action: "write", content: `Note ${n}: the handler of batch ${n} holds the lock while the queue drains, so the order of the two calls may not change before the migration of that batch has run.` } });
const switchOutput = (switchWindow ?? 0) <= 8_000 ? 1_024 : (switchWindow ?? 0) <= 32_000 ? 4_096 : 8_192;
const ocModel = { providerID: "mock-anthropic", modelID: "mock-sonnet" };
const extraConfig = JSON.parse(arg("config-extra", "{}")) as Record<string, unknown>;
const outputLimit = windowTokens <= 8_000 ? 1_024 : windowTokens <= 32_000 ? 4_096 : 8_192;
const fixtureBin = arg("fixture", join(import.meta.dir, "../../target/release/examples/direct_host_fixture"));
mkdirSync(join(out, "requests"), { recursive: true });
const cell = `${harness}-${arm}-w${windowTokens}-r${ruleCount}`;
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

// Made-up text. A rule of ordinary length is one sentence of 95 to 150 bytes.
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
export function rule(n: number): string {
    if (ruleKind === "paths")
        return `Rule ${n}: keep crates/${pick(AREAS, n)}-${pick(NOUNS, n * 7)}/src/${pick(VERBS, n * 3)}_${n}.rs, tests/${pick(AREAS, n * 5)}_${n}_spec.rs and fixtures/${n.toString(16)}/${pick(NOUNS, n)}.json in step.`;
    if (ruleKind === "cjk")
        return `規則${n}：${pick(AREAS, n)}モジュールの${pick(NOUNS, n * 7)}は必ず変更前に確認し、結果を記録してから統合すること。例外は担当者の承認が必要。`;
    return `Rule ${n}: in the ${pick(AREAS, n)} module, ${pick(VERBS, n * 3)} every ${pick(NOUNS, n * 7)} of batch ${n} ${pick(ENDS, n * 11)}.`;
}
const QUESTION =
    "Look at the next step of the plan for the module we are in, say which file you would open first and why, " +
    "and tell me what could go wrong if we change the order of the two calls that we talked about before. " +
    "Keep to what the project's rules say, name the rule that you used, and do not start on the change yet.";
const ANSWER =
    "I would open the handler of the module first, since the order of the two calls is decided there and the " +
    "queue behind it only sees what the handler hands on. If the second call runs before the first, the worker " +
    "reads a record that the migration has not written yet, and the report shows a total that is one batch " +
    "short until the next run. The rule on naming holds here as well: the new file takes the agreed prefix. " +
    "I have changed nothing. The next step is to read the two call sites side by side and to write down which " +
    "of them owns the lock, and then to ask you whether the order may change at all in this release. " +
    "Two further places read the same record: the audit export and the nightly report, and both go through " +
    "the cache, so a change of the order has to clear the cache key that the parser writes as well.";
// The same turn in Japanese, for a session whose text is not English prose (`--text-kind cjk`).
const textKind = arg("text-kind", "prose");
const QUESTION_CJK =
    "いま作業しているモジュールについて、計画の次の手順を確認してください。最初にどのファイルを開くか、その理由は何か、" +
    "そして前に話した二つの呼び出しの順序を変えた場合に何が起こり得るかを教えてください。プロジェクトの規則に従い、" +
    "使った規則の名前を挙げ、変更にはまだ着手しないでください。";
const ANSWER_CJK =
    "まずモジュールのハンドラを開きます。二つの呼び出しの順序はそこで決まり、後ろのキューはハンドラが渡したものしか見ないからです。" +
    "二番目の呼び出しが先に走ると、ワーカーは移行がまだ書いていないレコードを読み、次の実行までレポートの合計が一バッチ分少なく表示されます。" +
    "命名の規則はここにも当てはまり、新しいファイルには合意した接頭辞を付けます。まだ何も変更していません。" +
    "次の手順は、二つの呼び出し箇所を並べて読み、どちらがロックを持つかを書き留め、このリリースで順序を変えてよいかをあなたに確認することです。" +
    "同じレコードを読む場所がさらに二つあります。監査エクスポートと夜間レポートで、どちらもキャッシュを通るため、順序の変更ではパーサが書くキャッシュキーも消す必要があります。";
const marker = (turn: number) => `[turn-${String(turn).padStart(4, "0")}]`;

// The scripted model and its meter.
type Json = Record<string, unknown>;
const control = {
    phase: "seed" as "seed" | "session",
    turn: 0,
    window: windowTokens,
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
    turnFull: false,
    turnMinMax: Number.POSITIVE_INFINITY,
    keep: new Set<number>([1, 2, 5, 30, 50, 100, 300]),
};
const blockText = (block: unknown): string => {
    const b = block as Json;
    if (typeof b?.text === "string") return b.text;
    if (b?.type === "tool_use") return JSON.stringify(b.input ?? {});
    if (b?.type === "tool_result") return typeof b.content === "string" ? b.content : (b.content as unknown[] | undefined ?? []).map(blockText).join("\n");
    if (typeof b?.thinking === "string") return b.thinking;
    return "";
};
const contentText = (content: unknown): string =>
    typeof content === "string" ? content : Array.isArray(content) ? content.map(blockText).join("\n") : "";
const TAG = /<([a-z][a-z0-9_-]*)>[\s\S]*?<\/\1>/g;
function measure(body: Json) {
    const system = contentText(body.system);
    const tools = Array.isArray(body.tools) ? (body.tools as Json[]) : [];
    const messages = Array.isArray(body.messages) ? (body.messages as Json[]) : [];
    const messageTexts = messages.map((m) => contentText(m.content));
    const messagesText = messageTexts.join("\n");
    const toolRows = tools.map((t) => {
        const text = JSON.stringify(t);
        return { name: String(t.name), bytes: bytes(text), tokens: tok(text), description: bytes(String(t.description ?? "")) };
    });
    const tags: Record<string, { count: number; bytes: number; tokens: number; where: string }> = {};
    for (const [where, text] of [["system", system], ["messages", messagesText]] as const) {
        for (const match of text.matchAll(TAG)) {
            const name = match[1] as string;
            const row = (tags[name] ??= { count: 0, bytes: 0, tokens: 0, where });
            row.count += 1;
            row.bytes += bytes(match[0]);
            row.tokens += tok(match[0]);
        }
    }
    const systemTokens = tok(system);
    const toolsTokens = toolRows.reduce((s, t) => s + t.tokens, 0);
    const messagesTokens = tok(messagesText);
    return {
        systemBytes: bytes(system), systemTokens,
        toolsBytes: toolRows.reduce((s, t) => s + t.bytes, 0), toolsTokens,
        messagesBytes: bytes(messagesText), messagesTokens,
        firstMessageBytes: bytes(messageTexts[0] ?? ""), firstMessageTokens: tok(messageTexts[0] ?? ""),
        messageCount: messages.length,
        tokens: systemTokens + toolsTokens + messagesTokens,
        tools: toolRows, tags, messagesText,
    };
}
function sse(text: string | undefined, toolUse: Json | undefined, usage: Json, model: string, stop = "end_turn"): Response {
    const frames: string[] = [];
    const send = (event: string, data: Json) => frames.push(`event: ${event}\ndata: ${JSON.stringify(data)}\n\n`);
    send("message_start", { type: "message_start", message: { id: `msg_h201_${control.requests}`, type: "message", role: "assistant", model, content: [], stop_reason: null, stop_sequence: null, usage: { ...usage, output_tokens: 0 } } });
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
        const m = measure(body);
        const kind = m.tools.length > 0 ? "main" : "aux";
        const model = String(body.model ?? "model");
        const latest = control.phase === "session" && m.messagesText.includes(marker(control.turn));
        const over = enforce && m.tokens > control.window;
        const row = {
            i: index, phase: control.phase, turn: control.turn, kind, window: control.window,
            bodyBytes: bytes(bodyText), tokens: m.tokens, maxTokens: body.max_tokens,
            systemBytes: m.systemBytes, systemTokens: m.systemTokens,
            toolsBytes: m.toolsBytes, toolsTokens: m.toolsTokens,
            messagesBytes: m.messagesBytes, messagesTokens: m.messagesTokens,
            firstMessageBytes: m.firstMessageBytes, firstMessageTokens: m.firstMessageTokens,
            messageCount: m.messageCount, latest, status: over ? 400 : 200,
            systemHead: kind === "aux" ? contentText(body.system).slice(0, 90) : undefined,
            tags: m.tags, tools: m.tools,
        };
        appendFileSync(join(out, "requests.jsonl"), `${JSON.stringify(row)}\n`);
        const firstRefusal = over && control.refused === 0;
        if (control.phase === "session") {
            control.turnRequests += 1;
            if (kind === "main" && latest && !over) control.turnLatestSeen = true;
            if (kind === "main" && !over) control.turnOk += 1;
            if (over) control.turnRefused += 1;
        }
        if (over) control.refused += 1;
        if (control.phase === "session" && kind === "main") control.turnMain += 1;
        if (firstRefusal || (control.phase === "session" && kind === "main" && control.keep.has(control.turn) && control.turnMain === 1))
            writeFileSync(join(out, "requests", `turn-${control.turn}-request-${index}${over ? "-refused" : ""}.json`), bodyText);
        if (over)
            return new Response(
                JSON.stringify({ type: "error", error: { type: "invalid_request_error", message: `prompt is too long: ${m.tokens} tokens > ${control.window} maximum` } }),
                { status: 400, headers: { "content-type": "application/json" } },
            );
        const usage = { input_tokens: m.tokens, output_tokens: 0, cache_creation_input_tokens: 0, cache_read_input_tokens: 0 };
        // A session with notes and a to-do list: in the turns of the plan the model calls the tool once and answers behind its result.
        const planned = control.phase === "session" && kind === "main" ? toolPlan.get(control.turn) : undefined;
        if (planned && m.tools.some((t) => t.name === planned.name)) {
            toolPlan.delete(control.turn);
            return sse(undefined, { id: `toolu_h201_plan_${index}`, name: planned.name, input: planned.input }, { ...usage, output_tokens: 60 }, model);
        }
        if (control.seedCall && m.tools.some((t) => t.name === "eidnara_memory")) {
            const input = control.seedCall;
            control.seedCall = undefined;
            control.seedCallId = `toolu_h201_seed_${index}`;
            return sse(undefined, { id: control.seedCallId, name: "eidnara_memory", input }, { ...usage, output_tokens: 30 }, model);
        }
        if (control.seedCallId && control.seedResult === undefined) {
            for (const message of (body.messages as Json[]) ?? [])
                for (const block of Array.isArray(message.content) ? (message.content as Json[]) : [])
                    if (block.type === "tool_result" && block.tool_use_id === control.seedCallId) control.seedResult = blockText(block);
        }
        const full = kind === "aux" ? "Order of two calls in the module" : `${marker(control.turn)} ${textKind === "cjk" ? ANSWER_CJK : ANSWER}`;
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
        const cut = answer.length < full.length;
        if (control.phase === "session" && kind === "main") {
            control.turnMinMax = Math.min(control.turnMinMax, limit);
            if (latest && !cut) control.turnFull = true;
        }
        appendFileSync(join(out, "answers.jsonl"), `${JSON.stringify({ i: index, turn: control.turn, kind, maxTokens: body.max_tokens, answerTokens: tok(answer), cut })}\n`);
        const stop = cut ? "max_tokens" : "end_turn";
        if (body.stream !== true)
            return new Response(JSON.stringify({ id: `msg_h201_${index}`, type: "message", role: "assistant", model, content: [{ type: "text", text: answer }], stop_reason: stop, stop_sequence: null, usage: { ...usage, output_tokens: tok(answer) } }), { headers: { "content-type": "application/json" } });
        return sse(answer, undefined, { ...usage, output_tokens: tok(answer) }, model, stop);
    },
});
const modelURL = `http://127.0.0.1:${server.port}`;
note(`scripted model at ${modelURL}, window ${windowTokens}, enforce ${enforce}`);

// The daemon, the harness and the session.
interface Session {
    id: string;
    prompt(text: string): Promise<string | undefined>;
    command?(name: string): Promise<void>;
    switchModel?(): Promise<string>;
    close(): Promise<void>;
}
const memory = { enabled: arm === "on", auto_capture: false, auto_search: { enabled: false }, git_commit_indexing: { enabled: false }, ...(budget ? { injection_budget_tokens: Number(budget) } : {}) };
const productConfig = { execute_threshold_percentage: 65, history_summarizer: { model: "fixture/deterministic" }, memory, ...extraConfig };
const ui = (row: Json) => appendFileSync(join(out, "ui.jsonl"), `${JSON.stringify({ turn: control.turn, phase: control.phase, ...row })}\n`);
let stack: HermeticHostStack | undefined;
const startHost = async (dataDir: string, workdir: string) => {
    stack = await HermeticHostStack.start({
        dataDir,
        fixtureBin,
        startTimeoutMs: 120_000,
        daemonConfig: { history_summarizer: { module_model: "fixture/deterministic" }, memory, ...extraConfig },
    });
    await awaitStore(stack, workdir);
    note(`daemon up, data root ${dataDir} (${dataDir.length} bytes)`);
    return stack;
};
const smallWindow = (w: number) => w <= 32_000;
const piEnv = harness === "pi" ? createPiIsolatedEnv() : undefined;
async function startPi(window: number): Promise<Session> {
    const env = piEnv as NonNullable<typeof piEnv>;
    const compaction = smallWindow(window)
        ? { enabled: true, reserveTokens: piReserve || outputLimit, keepRecentTokens: Math.floor(window / 4) }
        : { enabled: true };
    const opts = {
        mockProviderURL: modelURL,
        env,
        modelContextLimit: window,
        piSettingsExtra: { compaction, retry: { enabled: false }, ...(arm === "none" ? { packages: [] } : {}), ...(switchTurn ? { enabledModels: ["anthropic/claude-haiku-4-5", "anthropic/claude-haiku-5-5"] } : {}) },
        eidnaraConfig: arm === "none" ? {} : { host: { connection_file: stack?.connectionFile }, ...productConfig },
    };
    writeConfigs(env, opts);
    const modelsPath = join(env.agentDir, "models.json");
    const models = JSON.parse(readFileSync(modelsPath, "utf8"));
    models.providers.anthropic.modelOverrides["claude-haiku-4-5"].maxTokens = outputLimit;
    if (switchTurn) models.providers.anthropic.modelOverrides["claude-haiku-5-5"] = { contextWindow: switchWindow, maxTokens: switchOutput, reasoning: false };
    writeFileSync(modelsPath, JSON.stringify(models, null, 2));
    const child = spawn(
        "node",
        [PI_CLI as string, "--mode", "rpc", "--no-extensions", ...(arm === "none" ? [] : ["--extension", env.pluginDir]),
            "--no-skills", "--no-prompt-templates", "--no-themes", "--model", "anthropic/claude-haiku-4-5", "--api-key", "test-key-not-real"],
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
        switchModel: async () => {
            const response = await rpc.sendCommand("set_model", { provider: "anthropic", modelId: "claude-haiku-5-5" }, { timeoutMs: 30_000 });
            return response.success ? "set_model answered" : `set_model refused: ${JSON.stringify(response).slice(0, 200)}`;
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
async function startOpencode(window: number): Promise<void> {
    opencode = await spawnOpencode({
        mockProviderURL: modelURL,
        existingEnv: ocEnv,
        ...(arm === "none" ? { provisionHost: false } : { userHostConnectionFile: stack?.connectionFile }),
        modelContextLimit: window,
        modelOutputLimit: outputLimit,
        eidnaraConfig: arm === "none" ? {} : productConfig,
        openCodeConfigExtra: {
            ...(arm === "none" ? { plugin: [], compaction: { auto: true, prune: true } } : {}),
            ...(switchTurn ? { provider: { "mock-small": { api: "@ai-sdk/anthropic", name: "Mock small", npm: "@ai-sdk/anthropic", env: [], options: { baseURL: modelURL }, models: { "mock-small": { id: "mock-small", name: "Mock small", cost: { input: 0, output: 0 }, limit: { context: switchWindow, output: switchOutput }, options: {} } } } } } : {}),
        },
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
                body: { model: { providerID: ocModel.providerID, modelID: ocModel.modelID }, parts: [{ type: "text", text }] },
            });
            if (result.error) return `prompt error: ${JSON.stringify(result.error).slice(0, 300)}`;
            const error = result.data?.info?.error;
            return error ? JSON.stringify(error).slice(0, 300) : undefined;
        },
        command: async (name) => {
            await client.session.command({ path: { id }, body: { command: name, arguments: "" } });
            await Bun.sleep(2_500);
        },
        switchModel: async () => {
            ocModel.providerID = "mock-small";
            ocModel.modelID = "mock-small";
            return "the next prompt names mock-small/mock-small";
        },
        close: async () => undefined,
    };
}
const workdir = (piEnv ?? ocEnv)?.workdir as string;
const dataDir = harness === "pi" ? join((piEnv as NonNullable<typeof piEnv>).baseDir, "host") : (ocEnv as NonNullable<typeof ocEnv>).dataDir;
if (harness === "pi") mkdirSync(dataDir, { recursive: true });
// A project document of a stated size in the work directory (`--doc-kb`), English prose or Japanese (`--doc-kind cjk`).
const docKb = Number(arg("doc-kb", "0"));
if (docKb > 0) {
    const cjk = arg("doc-kind", "prose") === "cjk";
    const paragraph = (n: number) =>
        cjk
            ? `## 第${n}節\n\nこのモジュールはバッチ${n}のレコードを受け取り、ハンドラがロックを取得してからキューに渡します。移行が終わるまで順序を変えてはいけません。監査エクスポートと夜間レポートは同じレコードをキャッシュ経由で読みます。\n\n`
            : `## Section ${n}\n\nThis module takes the records of batch ${n}; the handler takes the lock before it hands them to the queue, and the order may not change until the migration has run. The audit export and the nightly report read the same records through the cache.\n\n`;
    let doc = "# Architecture\n\n";
    for (let n = 1; bytes(doc) + bytes(paragraph(n)) <= docKb * 1024; n += 1) doc += paragraph(n);
    writeFileSync(join(workdir, "ARCHITECTURE.md"), doc);
    note(`ARCHITECTURE.md: ${bytes(doc)} bytes, ${tok(doc)} tokens`);
}
if (arm !== "none") await startHost(dataDir, workdir);
if (harness === "opencode") await startOpencode(windowTokens);
const open = () => (harness === "pi" ? startPi(windowTokens) : opencodeSession());

// A project memory of `ruleCount` rules: the first through the product's own tool in a session of its own, the
// others through the fixture's control door, which commits a verified project memory beside the first.
if (arm === "on" && ruleCount > 0) {
    const started = performance.now();
    control.window = 10_000_000;
    control.seedCall = { action: "create", content: rule(1), category: "PROJECT_RULES" };
    const seeding = await open();
    const error = await seeding.prompt("Record this rule as project memory.");
    await seeding.close();
    const anchor = /"objectId":"(mem_[0-9a-f]{32})"/.exec(control.seedResult ?? "")?.[1];
    if (!anchor) throw new Error(`no anchor memory: ${error} ${control.seedResult}`);
    for (let n = 2; n <= ruleCount; n += 1) await stack?.memorySeed(anchor, memoryId(`h201-rule-${n}`), "PROJECT_RULES", rule(n));
    note(`seeded ${ruleCount} rules in ${Math.round(performance.now() - started)} ms; rule 1 has ${bytes(rule(1))} bytes, ${tok(rule(1))} tokens`);
}
control.window = windowTokens;
control.phase = "session";

const session = await open();
note(`session ${session.id}; ${turns} turns`);
let firstFailed: number | undefined;
let firstLost: number | undefined;
let firstCut: number | undefined;
let firstRefused: number | undefined;
let failures = 0;
let done = 0;
for (let turn = 1; turn <= turns; turn += 1) {
    control.turn = turn;
    control.turnRequests = 0;
    control.turnRefused = 0;
    control.turnLatestSeen = false;
    control.turnOk = 0;
    control.turnMain = 0;
    control.turnFull = false;
    control.turnMinMax = Number.POSITIVE_INFINITY;
    if (turn === switchTurn) {
        control.window = switchWindow as number;
        note(`turn ${turn}: the model changes to one of ${switchWindow} tokens: ${await session.switchModel?.()}`);
    }
    const started = performance.now();
    let error: string | undefined;
    try {
        error = await session.prompt(`${marker(turn)} ${textKind === "cjk" ? QUESTION_CJK : QUESTION}`);
    } catch (thrown) {
        error = `thrown: ${String(thrown).slice(0, 300)}`;
    }
    const row = {
        turn, answered: control.turnOk > 0, latestSeen: control.turnLatestSeen, requests: control.turnRequests,
        full: control.turnFull, minMaxTokens: Number.isFinite(control.turnMinMax) ? control.turnMinMax : undefined,
        refused: control.turnRefused, ms: Math.round(performance.now() - started), error,
    };
    appendFileSync(join(out, "turns.jsonl"), `${JSON.stringify(row)}\n`);
    done = turn;
    if (!row.latestSeen) {
        failures += 1;
        firstFailed ??= row.answered ? undefined : turn;
        firstLost ??= row.answered ? turn : undefined;
        if (failures === 1) note(`turn ${turn}: ${row.answered ? "answered without the latest message" : "not answered"} (${row.refused} refused of ${row.requests}) ${error ?? ""}`);
    } else failures = 0;
    if (row.latestSeen && !row.full) firstCut ??= turn;
    if (row.refused > 0) firstRefused ??= turn;
    if (failures >= giveUp) break;
    if (turn % 50 === 0) note(`turn ${turn} done`);
}
control.turn = 9999;
try {
    if (arm !== "none") await session.command?.("eidnara-status");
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
    JSON.stringify({ cell, harness, arm, window: windowTokens, rules: ruleCount, turns, done, enforce, outputLimit, firstFailed, firstLost, firstCut, firstRefused, requests: control.requests, refused: control.refused, base: (piEnv?.baseDir ?? ocEnv?.workdir) }, null, 2),
);
note(`done ${done} of ${turns} turns; first failed ${firstFailed ?? "none"}; first lost ${firstLost ?? "none"}; first cut ${firstCut ?? "none"}; first refused ${firstRefused ?? "none"}; ${control.refused} refused of ${control.requests}`);
server.stop(true);
process.exit(0);
