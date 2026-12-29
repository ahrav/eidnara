// Seat h241 (outside, explore, system): the rig shared by the generator (age.ts) and the asker (ask.ts).
// Bun 1.3.14; run from packages/e2e-tests of the checkout with the environment of env.sh.
// It changes no code of the product: real Pi (RPC mode) and real `opencode serve` with the installed plugins, the
// daemon that the first OpenCode message starts from the installed payload, and the repository's scripted Bedrock
// peer (packages/e2e-tests/src/bedrock-peer) behind its TLS front as the only model. The peer's wiring and the two
// session functions follow seat h203's week.ts.
import { Database } from "bun:sqlite";
import { type ChildProcessWithoutNullStreams, spawn, spawnSync } from "node:child_process";
import { appendFileSync, existsSync, lstatSync, mkdirSync, readdirSync, readFileSync, statSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { conversation, extraction, review, summary } from "./grammar";

export const SRC = process.env.H241_SRC ?? "/data/tsw/checkout";
const E2E = `${SRC}/packages/e2e-tests/src`;
const { BedrockPeer } = await import(`${E2E}/bedrock-peer/server.ts`);
const { startTlsFront } = await import(`${E2E}/bedrock-peer/tls-front.ts`);
const { AWS_ENV, CREDENTIALS, MODEL, MODEL_REF } = await import(`${E2E}/bedrock-peer/scenario.ts`);
const { encodeEvent } = await import(`${E2E}/bedrock-peer/eventstream.ts`);
const { ensurePiInstall, piClosureEntrypoint } = await import(`${E2E}/bedrock-peer/harness-runtime.ts`);
const { spawnOpencode } = await import(`${E2E}/opencode-runner/spawn.ts`);
const { PiRpcClient, attachStrictJsonlReader } = await import(`${E2E}/pi-runner/rpc-client.ts`);
const { dialDaemon } = await import(`${E2E}/rust-runner/dial.ts`);
const { connectionFilePath } = await import(`${SRC}/packages/opencode-plugin/src/shared/host-lifecycle/paths.ts`);
const { createOpencodeClient } = await import(`${SRC}/packages/e2e-tests/node_modules/@opencode-ai/sdk/dist/index.js`);

const need = (name: string): string => {
    const value = process.env[name];
    if (!value) throw new Error(`${name} is not set`);
    return value;
};
/** The run's root: the project, the data root `d`, the harness homes and `out` stand under it. */
export const W = need("H241_ROOT");
export const INST = need("H241_INST");
export const WINDOW = 30_000;
const TURN_MS = 300_000;
export const OUT = join(W, "out");
export const DATA = join(W, "d");
export const PROJECT = join(W, "project");
const pkg = (name: string): string => join(INST, "node_modules/@eidnara", name);
export const HOST_BIN = join(pkg("host-linux-x64-gnu"), "payload/bin/eidnara-host");
for (const dir of [OUT, DATA, PROJECT, join(W, "oc/config"), join(W, "oc/cache"), join(W, "logs")])
    mkdirSync(dir, { recursive: true });
if (!existsSync(join(PROJECT, ".git"))) {
    spawnSync("git", ["init", "-q"], { cwd: PROJECT });
    writeFileSync(join(PROJECT, "README.md"), "# project\nA made-up harbour ledger.\n");
}
export const note = (text: string): void => {
    const line = `${new Date().toISOString()} ${text}`;
    console.log(line);
    appendFileSync(join(OUT, "driver.log"), `${line}\n`);
};
export const record = (file: string, row: unknown): void => appendFileSync(join(OUT, file), `${JSON.stringify(row)}\n`);

/** The user settings of every session; `reviewer` turns the review switch on for the sessions opened behind it. */
export const settings = { reviewer: false, extra: JSON.parse(process.env.H241_CONFIG_EXTRA ?? "{}") as Record<string, unknown> };
const eidnaraConfig = (): Record<string, unknown> => ({
    execute_threshold_percentage: 25,
    protected_tags: 1,
    history_summarizer: { model: MODEL_REF },
    memory: { enabled: true, auto_capture: true, auto_search: { enabled: false }, git_commit_indexing: { enabled: false } },
    ...(settings.reviewer ? { memory_reviewer: { enabled: true } } : {}),
    ...settings.extra,
});

// ---- the scripted model ---------------------------------------------------------------------------------------------
const peer = new BedrockPeer(CREDENTIALS);
await peer.start();
const front = await startTlsFront(peer);
const PROXY_ENV: Record<string, string> = {
    ...AWS_ENV,
    AWS_BEDROCK_FORCE_HTTP1: "1",
    HTTPS_PROXY: front.env.HTTPS_PROXY as string,
    https_proxy: front.env.HTTPS_PROXY as string,
    NO_PROXY: "127.0.0.1,localhost,::1",
    no_proxy: "127.0.0.1,localhost,::1",
    NODE_EXTRA_CA_CERTS: front.env.NODE_EXTRA_CA_CERTS as string,
};
export const calls: Record<string, number> = {};
/** The summarizer's prompts and what the script answered. */
export const summaries: { prompt: string; answer: string }[] = [];
/** The newest request of a conversation, whole, as the model was sent it. */
/** Every conversation request of the run, whole, in the order the model was sent them. */
export const requests: { n: number; text: string; tools: string }[] = [];
export const sent: { system: string; messages: string; at: number; bytes: number }[] = [];
/** The review requests and answers of the run. */
export const reviews: { prompt: string; answer: string }[] = [];
let answers = 0;
peer.says = (caller: string, request: { system: string; messages: string; lastUser: string }) => {
    const reviewer = request.system.startsWith("You check whether the stored statements");
    const name = reviewer ? "session_review" : caller;
    calls[name] = (calls[name] ?? 0) + 1;
    if (reviewer) {
        const answer = review(request.lastUser);
        reviews.push({ prompt: request.lastUser, answer });
        return answer;
    }
    if (caller === "conversation") {
        if (request.system.includes("You are a title generator")) return "A harbour ledger";
        peer.conversationInputTokens = Math.ceil(Buffer.byteLength(request.system + request.messages) / 4);
        sent.push({ system: request.system, messages: request.messages, at: performance.now(), bytes: Buffer.byteLength(request.system + request.messages) });
        requests.push({ n: requests.length + 1, text: `${request.system}\n${request.messages}`, tools: "" });
        if (sent.length > 8) sent.shift();
        answers += 1;
        return conversation(request.lastUser, answers);
    }
    if (caller === "memory_capture") return extraction(request.lastUser);
    if (caller === "history_summarizer") {
        const made = summary(request.messages);
        summaries.push({ prompt: request.messages, answer: made ?? "(the peer's own)" });
        return made;
    }
    return undefined;
};
peer.holds = () => {
    if (peer.requests.length > 64) peer.requests.length = 0;
    return undefined;
};

// A typed line `TOOLCALL <name> <json>` has the scripted model call that tool with that input (the hook of seat h203's
// peer), and the tool's result, as the next request carries it, is kept under the call's own text.
const handle = peer.handle.bind(peer);
let toolCalls = 0;
const asked = new Map<string, { key: string; at: number }>();
export const toolResults = new Map<string, { text: string; ms: number; bytes: number }>();
const TOOLCALL = /TOOLCALL (\w+) (\{.*\}) ENDCALL/;
peer.handle = (transport: string, received: { body: Buffer }) => {
    const out = handle(transport, received);
    try {
        const body = JSON.parse(received.body.toString("utf8"));
        const last = (body.messages ?? []).at(-1) ?? {};
        const blocks: { text?: string; toolResult?: { toolUseId?: string; content?: { text?: string; json?: unknown }[] } }[] =
            last.content ?? [];
        const results = blocks.filter((block) => block.toolResult !== undefined);
        for (const { toolResult } of results) {
            const call = asked.get(toolResult?.toolUseId ?? "");
            if (call === undefined) continue;
            const text = (toolResult?.content ?? [])
                .map((part) => part.text ?? (part.json === undefined ? "" : JSON.stringify(part.json)))
                .join("\n");
            toolResults.set(call.key, { text, ms: performance.now() - call.at, bytes: Buffer.byteLength(text) });
            asked.delete(toolResult?.toolUseId ?? "");
        }
        const text = blocks.map((block) => block.text ?? "").join("\n");
        const call = TOOLCALL.exec(text);
        if (process.env.H241_DEBUG && text.includes("TOOLCALL")) console.log(`debug toolcall: matched ${call !== null} role ${last.role} results ${results.length} caller ${out.capture.caller} last ${JSON.stringify(last).slice(0, 700)}`);
        const system = (body.system ?? []).map((part: { text?: string }) => part.text ?? "").join("\n");
        // What the tools answered earlier in the conversation stands in each later request: kept beside the request's text.
        if (out.capture.caller === "conversation" && !system.includes("You are a title generator") && out.reply.status === 200) {
            const kept = requests.at(-1);
            if (kept)
                kept.tools = (body.messages ?? [])
                    .flatMap((message: { content?: { toolResult?: { content?: { text?: string; json?: unknown }[] } }[] }) => message.content ?? [])
                    .flatMap((block: { toolResult?: { content?: { text?: string; json?: unknown }[] } }) => block.toolResult?.content ?? [])
                    .map((part: { text?: string; json?: unknown }) => part.text ?? (part.json === undefined ? "" : JSON.stringify(part.json)))
                    .join("\n");
        }
        if (
            call &&
            results.length === 0 &&
            last.role === "user" &&
            out.capture.caller === "conversation" &&
            !system.includes("You are a title generator") &&
            out.reply.status === 200
        ) {
            toolCalls += 1;
            const toolUseId = `tooluse_h241_${toolCalls}`;
            asked.set(toolUseId, { key: `${call[1]} ${call[2]}`, at: performance.now() });
            out.reply = {
                status: 200,
                headers: { "content-type": "application/vnd.amazon.eventstream" },
                body: Buffer.concat([
                    encodeEvent("messageStart", { role: "assistant" }),
                    encodeEvent("contentBlockStart", { contentBlockIndex: 0, start: { toolUse: { toolUseId, name: call[1] } } }),
                    encodeEvent("contentBlockDelta", { contentBlockIndex: 0, delta: { toolUse: { input: call[2] } } }),
                    encodeEvent("contentBlockStop", { contentBlockIndex: 0 }),
                    encodeEvent("messageStop", { stopReason: "tool_use" }),
                    encodeEvent("metadata", { usage: { inputTokens: 3000, outputTokens: 10, totalTokens: 3010 }, metrics: { latencyMs: 1 } }),
                ]),
            };
        }
    } catch {
        // a body that is no JSON was answered by the peer already
    }
    return out;
};

// ---- the harnesses ----------------------------------------------------------------------------------------------------
const piCommand: string = piClosureEntrypoint(ensurePiInstall());
const PI_LOG = join(W, "logs/plugin-pi.log");
const OC_LOG = join(W, "logs/plugin-oc.log");
/** Each lane's Pi has a home of its own, so two Pi starts never write one settings file at once. */
function piEnv(lane: number) {
    const baseDir = join(W, `pi-${lane}`);
    const env = {
        baseDir,
        configDir: join(baseDir, "config"),
        dataDir: DATA,
        cacheDir: join(baseDir, "cache"),
        workdir: PROJECT,
        agentDir: join(baseDir, ".pi/agent"),
        pluginDir: pkg("pi"),
    };
    for (const dir of [env.configDir, env.cacheDir, env.agentDir]) mkdirSync(dir, { recursive: true });
    return env;
}
export interface Session {
    kind: "pi" | "oc";
    id: string;
    /** Pi's session file, by which a closed session is opened again. */
    file?: string;
    /** What the harness told the person in this session. */
    told: string[];
    prompt(text: string): Promise<void>;
    /** A slash command of the product's, as `eidnara-memory-mark list`; answers what the person was told. */
    command(name: string, args: string): Promise<string>;
    /** Has the scripted model call a tool, and answers the tool's result as the model was sent it. */
    tool(name: string, input: unknown): Promise<{ text: string; ms: number; bytes: number } | undefined>;
    quit(): Promise<void>;
}
async function toolBy(session: Pick<Session, "prompt">, name: string, input: unknown) {
    const key = `${name} ${JSON.stringify(input)}`;
    toolResults.delete(key);
    await session.prompt(`TOOLCALL ${key} ENDCALL`);
    return toolResults.get(key);
}
export async function openPi(lane: number, window = WINDOW, sessionFile?: string): Promise<Session> {
    const rpc = new PiRpcClient({
        mockProviderURL: "",
        env: piEnv(lane),
        command: piCommand,
        modelContextLimit: window,
        ...(sessionFile ? { sessionFile } : {}),
        bedrock: { model: MODEL, env: PROXY_ENV },
        eidnaraConfig: eidnaraConfig(),
        extraEnv: { EIDNARA_LOG_PATH: PI_LOG },
    });
    const told: string[] = [];
    rpc.onEvent((event: Record<string, unknown>) => {
        if (event.type !== "extension_ui_request") return;
        const { method, message, title, text, statusKey, statusText } = event;
        if (method === "setStatus") told.push(`[footer ${String(statusKey)}] ${String(statusText ?? "(cleared)")}`);
        else told.push(`[${String(method)}] ${String(message ?? title ?? text ?? JSON.stringify(event).slice(0, 4000))}`);
    });
    await rpc.start();
    const { data } = await rpc.sendCommand("get_state", {}, { timeoutMs: TURN_MS });
    const id = String((data as { sessionId?: string } | undefined)?.sessionId ?? "");
    const file = String((data as { sessionFile?: string } | undefined)?.sessionFile ?? "");
    if (!id) {
        await rpc.shutdown();
        throw new Error(`Pi opened no session\n${rpc.getStderr().slice(-2000)}`);
    }
    const session: Session = {
        kind: "pi",
        id,
        file,
        told,
        async prompt(text) {
            const end = rpc.waitForEvent(({ type }: { type: string }) => type === "agent_end", { timeoutMs: TURN_MS, label: "agent_end" });
            const [response] = await Promise.all([rpc.sendCommand("prompt", { message: text }, { timeoutMs: TURN_MS }), end]);
            if (!response.success) throw new Error(`Pi took no prompt: ${response.error}`);
        },
        async command(name, args) {
            // An answer comes as a notice, or, for a mark that was applied, as a line of the plugin's log alone.
            const before = told.length;
            const logged = existsSync(PI_LOG) ? statSync(PI_LOG).size : 0;
            await rpc.sendCommand("prompt", { message: `/${name} ${args}` }, { timeoutMs: 60_000 }).catch((error: unknown) => {
                told.push(`(command failed: ${String(error)})`);
            });
            const notices = (): string => told.slice(before).filter((line) => !line.startsWith("[footer ")).join("\n");
            const inLog = (): string =>
                (existsSync(PI_LOG) ? readFileSync(PI_LOG).subarray(logged).toString("utf8") : "")
                    .split("\n")
                    .filter((line) => line.includes(`/${name}: `))
                    .join("\n");
            for (let i = 0; i < 100 && notices() === "" && inLog() === ""; i += 1) await Bun.sleep(50);
            await Bun.sleep(100);
            return [notices(), inLog()].filter((part) => part !== "").join("\n");
        },
        tool: (name, input) => toolBy(session, name, input),
        quit: () => rpc.shutdown(30_000),
    };
    return session;
}

let ocConfigFor = "";
/** OpenCode migrates its own database at a start, and two starts in one instant find it locked: one start at a time. */
let ocStarts: Promise<unknown> = Promise.resolve();
function oneStartAtATime<T>(start: () => Promise<T>): Promise<T> {
    const next = ocStarts.then(start, start);
    ocStarts = next.catch(() => undefined);
    return next;
}
export async function openOc(): Promise<Session> {
    const env = { configDir: join(W, "oc/config"), dataDir: DATA, cacheDir: join(W, "oc/cache"), workdir: PROJECT };
    const config = eidnaraConfig();
    const keepsConfigs = ocConfigFor === JSON.stringify(config);
    ocConfigFor = JSON.stringify(config);
    const spawnOnce = () =>
        spawnOpencode({
            mockProviderURL: "",
            existingEnv: env,
            keepsConfigs,
            provisionHost: false,
            pluginEntry: pkg("opencode"),
            modelContextLimit: WINDOW,
            bedrock: { region: CREDENTIALS.region, model: MODEL },
            eidnaraConfig: config,
            extraEnv: { ...PROXY_ENV, EIDNARA_LOG_PATH: OC_LOG },
        });
    const opencode = await oneStartAtATime(async () => {
        try {
            return await spawnOnce();
        } catch (error) {
            note(`an OpenCode start failed and is made once more: ${String(error).slice(0, 200)}`);
            await Bun.sleep(500);
            return await spawnOnce();
        }
    });
    const client = createOpencodeClient({ baseUrl: opencode.url });
    const query = { directory: env.workdir };
    const id = (await client.session.create({ query })).data?.id;
    if (!id) {
        await opencode.kill();
        throw new Error(`OpenCode began no session\n${opencode.stderr().slice(-2000)}`);
    }
    const told: string[] = [];
    const session: Session = {
        kind: "oc",
        id,
        told,
        async prompt(text) {
            const { error } = await client.session.prompt({
                path: { id },
                query,
                body: { model: { providerID: "amazon-bedrock", modelID: MODEL }, parts: [{ type: "text", text }] },
            });
            if (error) throw new Error(`OpenCode took no prompt: ${JSON.stringify(error)}`);
        },
        async command(name, args) {
            const { error } = await client.session.command({ path: { id }, query, body: { command: name, arguments: args, model: MODEL_REF } });
            const said = typeof error === "string" ? error : JSON.stringify(error ?? null);
            told.push(said);
            return said;
        },
        tool: (name, input) => toolBy(session, name, input),
        async quit() {
            const end = Date.now() + 5_000;
            const before = existsSync(OC_LOG) ? statSync(OC_LOG).size : 0;
            void client.instance.dispose({ query }).catch(() => undefined);
            const disposed = (): boolean => existsSync(OC_LOG) && readFileSync(OC_LOG).subarray(before).includes("last instance disposed");
            while (Date.now() < end && !disposed()) await Bun.sleep(50);
            await opencode.kill();
        },
    };
    return session;
}

// ---- the daemon ---------------------------------------------------------------------------------------------------------
const hostEnv = (): Record<string, string> => ({
    PATH: process.env.PATH ?? "",
    HOME: process.env.HOME ?? "",
    TMPDIR: process.env.TMPDIR ?? "/tmp",
    XDG_DATA_HOME: DATA,
    XDG_CONFIG_HOME: join(W, "oc/config"),
    ...PROXY_ENV,
});
export interface Ran {
    status: number | null;
    out: string;
    err: string;
    ms: number;
}
/** The installed `eidnara` command. */
export function cli(...args: string[]): Ran {
    const t = performance.now();
    const ran = spawnSync("node", [join(pkg("cli"), "dist/index.js"), ...args], { encoding: "utf8", timeout: 300_000, env: hostEnv() });
    return { status: ran.status, out: ran.stdout ?? "", err: ran.stderr ?? "", ms: Math.round(performance.now() - t) };
}
/** `eidnara-host` of the installed payload, with the daemon's home and data root. */
export function host(...args: string[]): Ran {
    const t = performance.now();
    const ran = spawnSync(HOST_BIN, args, { encoding: "utf8", timeout: 300_000, env: hostEnv() });
    return { status: ran.status, out: ran.stdout ?? "", err: ran.stderr ?? "", ms: Math.round(performance.now() - t) };
}
const CONNECTION = connectionFilePath(DATA);
const identity = { project_root: PROJECT, harness: "opencode", session: "h241-probe" };
/** One request over a route of the daemon's context module, as the plugins' tools send it. */
export async function direct(body: Record<string, unknown>): Promise<unknown> {
    const client = await dialDaemon({ connectionFile: CONNECTION, identity, targetKind: "tool_provider" });
    try {
        const route = await client.routeOpen({ kind: "tool_provider", module_id: "context" }, identity);
        const answer = await client.request(route, { ...body, session_id: identity.session });
        await client.closeRoute(route).catch(() => undefined);
        return answer;
    } finally {
        await client.closeAsync().catch(() => undefined);
    }
}
export interface Row {
    id: string;
    text: string;
    kind: string;
    visibility: unknown;
    labeled: boolean;
    superseded_by: string | null;
}
/** Whether the newest read of `rows` left older rows unread. */
export let rowsTruncated = false;
/** The last `<project-memory>` block of a request's text, or the empty text. */
export function blockOf(text: string): string {
    const end = text.lastIndexOf("</project-memory>");
    const start = end < 0 ? -1 : text.lastIndexOf("<project-memory>\n", end);
    return start < 0 ? "" : text.slice(start, end + "</project-memory>".length);
}
/** The project's memory rows as the list and the tool's scan read them (`gated` false: the list). */
export async function rows(gated = false): Promise<Row[]> {
    const answer = (await direct({ method: "kernel.read", project_root: PROJECT, surface: "explicit_search", as_of: null, gated })) as {
        rows?: { object: { object_id: string; object_kind: string; domain_id: string; superseded_by: string | null }; visibility: unknown; labeled: boolean; decision?: { decision_kind?: string; payload?: { summary?: string } } }[];
        truncated?: boolean;
    };
    rowsTruncated = answer.truncated === true;
    if (process.env.H241_DEBUG) console.log(`debug rows: ${JSON.stringify(answer).slice(0, 3000)}`);
    return (answer.rows ?? []).map((row) => ({
        id: row.object.object_id,
        text: row.decision?.payload?.summary ?? "",
        kind: `${row.object.domain_id}/${row.decision?.decision_kind ?? row.object.object_kind}`,
        visibility: row.visibility,
        labeled: row.labeled,
        superseded_by: row.object.superseded_by,
    }));
}
export async function serving(timeoutMs: number): Promise<number> {
    const t = performance.now();
    for (;;) {
        if (existsSync(CONNECTION)) {
            try {
                await direct({ method: "session.status" });
                return Math.round(performance.now() - t);
            } catch {
                // not serving yet
            }
        }
        if (performance.now() - t > timeoutMs) throw new Error("the daemon did not serve in time");
        await Bun.sleep(100);
    }
}
/** One OpenCode session's first message starts the daemon from the installed payload. */
export async function startDaemon(label: string): Promise<void> {
    const t = performance.now();
    const session = await openOc();
    await session.prompt("Good morning.");
    const served = await serving(300_000);
    await session.quit().catch(() => undefined);
    note(`${label}: the daemon serves ${served} ms behind the first message, ${Math.round(performance.now() - t)} ms in all`);
}
export function stopDaemon(label: string): void {
    const stopped = cli("daemon", "stop");
    note(`${label}: daemon stop exit ${stopped.status} in ${stopped.ms} ms: ${(stopped.out + stopped.err).trim().slice(0, 300)}`);
}

/** The messages that wait to be read for memory. */
export function waiting(): number {
    const path = join(DATA, "eidnara/context/store.db");
    if (!existsSync(path)) return -1;
    try {
        const db = new Database(path, { readonly: true });
        try {
            db.run("PRAGMA busy_timeout = 5000");
            const row = db
                .query<{ n: number }, []>("SELECT count(*) AS n FROM memory_capture_jobs WHERE commit_seq IS NULL AND abandoned_at_ms IS NULL")
                .get();
            return row?.n ?? -1;
        } finally {
            db.close();
        }
    } catch {
        return -2;
    }
}
/** Waits until no message of `session` waits for capture, at most `timeoutMs`; answers what still waits. A session that ends first has its waiting messages cancelled and tried again later. */
export async function sessionDrained(session: string, timeoutMs = 60_000): Promise<number> {
    const path = join(DATA, "eidnara/context/store.db");
    const end = Date.now() + timeoutMs;
    for (;;) {
        let left = -1;
        try {
            const db = new Database(path, { readonly: true });
            try {
                db.run("PRAGMA busy_timeout = 5000");
                left = db.query<{ n: number }, [string]>("SELECT count(*) AS n FROM memory_capture_jobs WHERE session_id = ? AND commit_seq IS NULL AND abandoned_at_ms IS NULL").get(session)?.n ?? -1;
            } finally {
                db.close();
            }
        } catch {
            left = -2;
        }
        if (left === 0 || Date.now() >= end) return left;
        await Bun.sleep(100);
    }
}
/** Waits until no message waits for capture, at most `timeoutMs`; answers what still waits. */
export async function drained(timeoutMs = 120_000): Promise<number> {
    const end = Date.now() + timeoutMs;
    let left = waiting();
    while (left !== 0 && Date.now() < end) {
        await Bun.sleep(200);
        left = waiting();
    }
    return left;
}

type Json = Record<string, unknown>;
/** One `eidnara-host gateway` process bound to the project's own memory, as a host with tool access alone has it. */
export class Gateway {
    private readonly lines: string[] = [];
    private wake: (() => void) | undefined;
    private ended = false;
    stderr = "";
    private handle = "";
    private n = 0;
    private readonly child: ChildProcessWithoutNullStreams;
    constructor() {
        this.child = spawn(HOST_BIN, ["gateway"], { env: hostEnv() });
        attachStrictJsonlReader(this.child.stdout, (line: string) => {
            this.lines.push(line);
            this.wake?.();
        });
        this.child.stdout.on("end", () => {
            this.ended = true;
            this.wake?.();
        });
        this.child.stderr.on("data", (chunk: Buffer) => {
            this.stderr = (this.stderr + chunk.toString()).slice(-16_384);
        });
        this.child.stdin.on("error", () => undefined);
    }
    private async next(timeoutMs: number): Promise<string | null> {
        const deadline = Date.now() + timeoutMs;
        while (this.lines.length === 0 && !this.ended) {
            const left = deadline - Date.now();
            if (left <= 0) throw new Error(`no answer line; standard error: ${this.stderr}`);
            await new Promise<void>((resolve) => {
                const timer = setTimeout(resolve, left);
                this.wake = () => {
                    clearTimeout(timer);
                    resolve();
                };
            });
            this.wake = undefined;
        }
        return this.lines.shift() ?? null;
    }
    async exchange(operation: string, body: Json): Promise<{ answer: Json; line: string; ms: number }> {
        const t = performance.now();
        this.n += 1;
        this.child.stdin.write(`${JSON.stringify({ [operation]: { request_id: `q-${this.n}`, ...body } })}\n`);
        const line = await this.next(30_000);
        if (line === null) throw new Error(`the gateway ended; standard error: ${this.stderr}`);
        return { answer: JSON.parse(line) as Json, line, ms: performance.now() - t };
    }
    async bind(versions: number[]): Promise<Json> {
        for (let attempt = 1; attempt <= 50; attempt += 1) {
            const { answer } = await this.exchange("bind", {
                versions,
                workspace: "ws-h241",
                principal: "p-1",
                host_session: "s-1",
                sources: ["memory"],
                operations: ["find", "read"],
                directory: PROJECT,
                existing_project: true,
            });
            if (typeof answer.handle === "string") {
                this.handle = answer.handle;
                return answer;
            }
            if (answer.refusal !== "daemon_unreachable" && answer.refusal !== "daemon_busy") throw new Error(`Bind was refused: ${JSON.stringify(answer)}`);
            await Bun.sleep(20);
        }
        throw new Error(`Bind stayed refused; standard error: ${this.stderr}`);
    }
    find(query: string, limit: number) {
        return this.exchange("find", { handle: this.handle, query, sources: ["memory"], limit, deadline_ms: 5_000 });
    }
    read(result: { source: string; key: string; revision: number }) {
        return this.exchange("read", { handle: this.handle, source: result.source, key: result.key, revision: result.revision, deadline_ms: 5_000 });
    }
    async close(): Promise<void> {
        this.child.stdin.end();
        await Bun.sleep(200);
        if (this.child.exitCode === null) this.child.kill("SIGKILL");
    }
}

/** Each file under the data root with its size, and the rows of every table of every SQLite file. */
export function figures(): { files: number; bytes: number; byDir: Record<string, { files: number; bytes: number }>; tables: Record<string, Record<string, number>> } {
    const byDir: Record<string, { files: number; bytes: number }> = {};
    const sqlite: string[] = [];
    let files = 0;
    let bytes = 0;
    const walk = (dir: string): void => {
        let entries: import("node:fs").Dirent[];
        try {
            entries = readdirSync(dir, { withFileTypes: true });
        } catch {
            return;
        }
        for (const entry of entries) {
            const path = join(dir, entry.name);
            if (entry.isDirectory()) walk(path);
            else if (entry.isFile()) {
                const size = lstatSync(path).size;
                files += 1;
                bytes += size;
                const top = path.slice(DATA.length + 1).split("/").slice(0, 3).join("/");
                const slot = (byDir[top] ??= { files: 0, bytes: 0 });
                slot.files += 1;
                slot.bytes += size;
                if (/\.(db|sqlite|sqlite3)$/.test(path)) sqlite.push(path);
            }
        }
    };
    walk(DATA);
    const tables: Record<string, Record<string, number>> = {};
    for (const path of sqlite) {
        try {
            const db = new Database(path, { readonly: true });
            try {
                db.run("PRAGMA busy_timeout = 5000");
                const counts: Record<string, number> = {};
                for (const { name } of db.query<{ name: string }, []>("SELECT name FROM sqlite_master WHERE type = 'table' ORDER BY name").all()) {
                    try {
                        counts[name] = db.query<{ n: number }, []>(`SELECT count(*) AS n FROM "${name}"`).get()?.n ?? -1;
                    } catch {
                        counts[name] = -1;
                    }
                }
                for (const pragma of ["page_count", "freelist_count", "page_size"])
                    counts[`(pragma ${pragma})`] = Number(Object.values(db.query<Record<string, number>, []>(`PRAGMA ${pragma}`).get() ?? {})[0] ?? -1);
                tables[path.slice(DATA.length + 1)] = counts;
            } finally {
                db.close();
            }
        } catch (error) {
            tables[path.slice(DATA.length + 1)] = { "(unreadable)": -1 };
        }
    }
    return { files, bytes, byDir, tables };
}
export async function shutdown(): Promise<void> {
    await front.stop().catch(() => undefined);
    await peer.stop().catch(() => undefined);
}

// ---- seat h241's additions ----------------------------------------------------------------------------------------------
/** One `opencode serve` of `window` tokens that holds several sessions: one plugin process, so one daemon connection. */
export interface OcServer {
    /** A new session, or the session `id` of an earlier server on the same data root. */
    session(id?: string): Promise<Session & { remove(): Promise<string> }>;
    kill(): Promise<void>;
}
export async function startOc(window: number): Promise<OcServer> {
    const env = { configDir: join(W, "oc/config"), dataDir: DATA, cacheDir: join(W, "oc/cache"), workdir: PROJECT };
    const config = eidnaraConfig();
    ocConfigFor = "";
    const spawnOnce = () =>
        spawnOpencode({
            mockProviderURL: "",
            existingEnv: env,
            keepsConfigs: false,
            provisionHost: false,
            pluginEntry: pkg("opencode"),
            modelContextLimit: window,
            bedrock: { region: CREDENTIALS.region, model: MODEL },
            eidnaraConfig: config,
            extraEnv: { ...PROXY_ENV, EIDNARA_LOG_PATH: OC_LOG },
        });
    const opencode = await oneStartAtATime(async () => {
        try {
            return await spawnOnce();
        } catch (error) {
            note(`an OpenCode start failed and is made once more: ${String(error).slice(0, 200)}`);
            await Bun.sleep(500);
            return await spawnOnce();
        }
    });
    const client = createOpencodeClient({ baseUrl: opencode.url });
    const query = { directory: env.workdir };
    return {
        async session(existing?: string) {
            const id = existing ?? (await client.session.create({ query })).data?.id;
            if (!id) throw new Error(`OpenCode began no session\n${opencode.stderr().slice(-2000)}`);
            const told: string[] = [];
            const session: Session & { remove(): Promise<string> } = {
                kind: "oc",
                id,
                told,
                async prompt(text) {
                    const { error } = await client.session.prompt({
                        path: { id },
                        query,
                        body: { model: { providerID: "amazon-bedrock", modelID: MODEL }, parts: [{ type: "text", text }] },
                    });
                    if (error) throw new Error(`OpenCode took no prompt: ${JSON.stringify(error)}`);
                },
                async command(name, args) {
                    const { error } = await client.session.command({ path: { id }, query, body: { command: name, arguments: args, model: MODEL_REF } });
                    const said = typeof error === "string" ? error : JSON.stringify(error ?? null);
                    told.push(said);
                    return said;
                },
                tool: (name, input) => toolBy(session, name, input),
                quit: async () => undefined,
                async remove() {
                    const { error, data } = await client.session.delete({ path: { id }, query });
                    return JSON.stringify({ error: error ?? null, data: data ?? null });
                },
            };
            return session;
        },
        async kill() {
            const end = Date.now() + 5_000;
            const before = existsSync(OC_LOG) ? statSync(OC_LOG).size : 0;
            void client.instance.dispose({ query }).catch(() => undefined);
            const disposed = (): boolean => existsSync(OC_LOG) && readFileSync(OC_LOG).subarray(before).includes("last instance disposed");
            while (Date.now() < end && !disposed()) await Bun.sleep(50);
            await opencode.kill();
        },
    };
}

/** A gateway process over its lines, bound as the caller says: either version, with `reach` and `end` where version 2 has them. */
export class Gate {
    private readonly lines: string[] = [];
    private wake: (() => void) | undefined;
    ended = false;
    stderr = "";
    handle = "";
    private n = 0;
    private child: ChildProcessWithoutNullStreams;
    constructor(args: string[] = ["gateway"]) {
        // No argument: the caller sets the program with `replaceChild`, and a no-op child stands until then.
        this.child = args.length === 0 ? spawn("true", [], { env: hostEnv() }) : spawn(HOST_BIN, args, { env: hostEnv() });
        if (args.length > 0) this.attach();
    }
    private attach(): void {
        attachStrictJsonlReader(this.child.stdout, (line: string) => {
            this.lines.push(line);
            this.wake?.();
        });
        this.child.stdout.on("end", () => {
            this.ended = true;
            this.wake?.();
        });
        this.child.stderr.on("data", (chunk: Buffer) => {
            this.stderr = (this.stderr + chunk.toString()).slice(-16_384);
        });
        this.child.stdin.on("error", () => undefined);
    }
    /** Stands the gate over `program`, which answers one line a line as a gateway does. */
    replaceChild(program: string, args: string[]): void {
        this.child = spawn(program, args, { env: hostEnv() });
        this.attach();
    }
    /** One line of text and the line that answers it. */
    async raw(line: string): Promise<string> {
        this.child.stdin.write(`${line}\n`);
        return (await this.next(30_000)) ?? `(the output ended; exit ${this.child.exitCode}; standard error: ${this.stderr.trim().slice(-300)})`;
    }
    get exitCode(): number | null {
        return this.child.exitCode;
    }
    async next(timeoutMs: number): Promise<string | null> {
        const deadline = Date.now() + timeoutMs;
        while (this.lines.length === 0 && !this.ended) {
            const left = deadline - Date.now();
            if (left <= 0) return `{"h241":"no answer line in ${timeoutMs} ms"}`;
            await new Promise<void>((resolve) => {
                const timer = setTimeout(resolve, left);
                this.wake = () => {
                    clearTimeout(timer);
                    resolve();
                };
            });
            this.wake = undefined;
        }
        return this.lines.shift() ?? null;
    }
    /** One line and its answer, word for word; `(the gateway's output ended)` where there is none. */
    async line(body: Record<string, unknown>): Promise<string> {
        this.child.stdin.write(`${JSON.stringify(body)}\n`);
        return (await this.next(30_000)) ?? `(the gateway's output ended; exit ${this.child.exitCode}; standard error: ${this.stderr.trim().slice(-300)})`;
    }
    ask(operation: string, body: Record<string, unknown>): Promise<string> {
        this.n += 1;
        return this.line({ [operation]: { request_id: `q-${this.n}`, ...body } });
    }
    async bind(versions: number[], extra: Record<string, unknown> = {}): Promise<string> {
        let line = "";
        for (let attempt = 1; attempt <= 100; attempt += 1) {
            line = await this.ask("bind", {
                versions,
                workspace: "ws-h241",
                principal: "p-1",
                host_session: "s-1",
                sources: ["memory"],
                operations: ["find", "read"],
                directory: PROJECT,
                existing_project: true,
                ...extra,
            });
            const answer = JSON.parse(line) as Record<string, unknown>;
            if (typeof answer.handle === "string") {
                this.handle = answer.handle;
                return line;
            }
            if (answer.refusal !== "daemon_unreachable" && answer.refusal !== "daemon_busy") return line;
            await Bun.sleep(50);
        }
        return line;
    }
    find(query: string, source = "memory", limit = 5): Promise<string> {
        return this.ask("find", { handle: this.handle, query, sources: [source], limit, deadline_ms: 5_000 });
    }
    read(key: string, revision: number, source = "memory"): Promise<string> {
        return this.ask("read", { handle: this.handle, source, key, revision, deadline_ms: 5_000 });
    }
    async close(): Promise<void> {
        this.child.stdin.end();
        for (let i = 0; i < 40 && this.child.exitCode === null; i += 1) await Bun.sleep(25);
        if (this.child.exitCode === null) this.child.kill("SIGKILL");
    }
}

/** The gateway's tool mode: one server bound at its launch, asked over the Model Context Protocol's lines. */
export class ToolServer {
    private readonly gate: Gate;
    private id = 0;
    constructor(versions: number[] = [1]) {
        const bind = { request_id: "launch", versions, workspace: "ws-h241", principal: "p-1", host_session: "tools-1", sources: ["memory"], operations: ["find", "read"], directory: PROJECT, existing_project: true };
        this.gate = new Gate(["gateway", "--tools", JSON.stringify(bind)]);
    }
    private async rpc(method: string, params: unknown): Promise<string> {
        this.id += 1;
        return this.gate.line({ jsonrpc: "2.0", id: this.id, method, params });
    }
    async open(): Promise<string> {
        return this.rpc("initialize", { protocolVersion: "2025-11-25", capabilities: {}, clientInfo: { name: "h241", version: "0" } });
    }
    /** The call's result as the server wrote it: the contract's answer under `structuredContent`, and the text blocks. */
    async call(name: string, args: Record<string, unknown>): Promise<{ line: string; answer: Record<string, unknown>; blocks: string[] }> {
        const line = await this.rpc("tools/call", { name, arguments: args });
        let answer: Record<string, unknown> = {};
        let blocks: string[] = [];
        try {
            const parsed = JSON.parse(line) as { result?: { structuredContent?: Record<string, unknown>; content?: { text?: string }[] } };
            answer = parsed.result?.structuredContent ?? {};
            blocks = (parsed.result?.content ?? []).map((part) => part.text ?? "");
        } catch {
            // the line is kept as it came
        }
        return { line, answer, blocks };
    }
    get stderr(): string {
        return this.gate.stderr;
    }
    close(): Promise<void> {
        return this.gate.close();
    }
}
/** The daemon's connection file, for a wait on a restarted daemon. */
export const CONNECTION_FILE = CONNECTION;

/** The contract crate's client over a gateway of its own (`held-probe`, built from this directory): one line in, one line out. */
export class CrateClient {
    private readonly gate: Gate;
    constructor(probe: string) {
        this.gate = new Gate([]);
        // The probe takes the host binary and the project; the gate's child is replaced by it.
        this.gate.replaceChild(probe, [HOST_BIN, PROJECT]);
    }
    async open(): Promise<string> {
        return (await this.gate.next(30_000)) ?? "(the probe ended)";
    }
    say(line: string): Promise<string> {
        return this.gate.raw(line);
    }
    close(): Promise<void> {
        return this.gate.close();
    }
}
