/**
 * One run: can OpenCode's own session total hold a call that OpenCode did not make?
 *
 * The run writes one `step-finish` part of made-up figures through
 * `PATCH /session/{id}/message/{id}/part/{id}` and reads what becomes of the session's
 * total and of the next provider request. It starts a real `opencode serve` (the binary
 * named by `--opencode`) against the repository's scripted provider; no model is called.
 *
 *   bun outside/opencode-totals/run.ts --opencode <dir with the opencode binary> \
 *       --label 1.19.6 --rep 1 --rows plain,eidnara --out outside/opencode-totals/records
 *
 * `--rows plain` runs rows 1, 2 and 4 and the terminal part of row 5 on OpenCode with no plugin.
 * `eidnara`, `served`, `sensitivity`, `frozen`, `carriers` and `covered` run row 3 and row 5 with the
 * built plugin bundle and the daemon's direct-host fixture, each carrier on a stack of its own;
 * `--context` sets the model's context for them.
 */

import { Database } from "bun:sqlite";
import { spawnSync } from "node:child_process";
import { createHash } from "node:crypto";
import { existsSync, mkdirSync, readFileSync, realpathSync, rmSync, writeFileSync } from "node:fs";
import { dirname, join, resolve } from "node:path";
import { ballastProse } from "../../packages/e2e-tests/src/ballast";
import { MockProvider } from "../../packages/e2e-tests/src/mock-provider/server";
import {
    createIsolatedEnv,
    type IsolatedEnv,
    type SpawnedOpencode,
    spawnOpencode,
} from "../../packages/e2e-tests/src/opencode-runner/spawn";
import {
    buildDirectHostFixture,
    HermeticHostStack,
} from "../../packages/e2e-tests/src/rust-runner/hermetic-host";
import { managedSubtreePath } from "../../packages/opencode-plugin/src/shared/host-lifecycle/paths";

function arg(name: string, fallback?: string): string {
    const index = process.argv.indexOf(`--${name}`);
    const value = index >= 0 ? process.argv[index + 1] : undefined;
    if (value !== undefined) return value;
    if (fallback !== undefined) return fallback;
    throw new Error(`missing --${name}`);
}

const BIN_DIR = resolve(arg("opencode"));
const LABEL = arg("label");
const REP = arg("rep", "1");
const ROWS = new Set(arg("rows", "plain,eidnara").split(","));
const OUT = resolve(arg("out"), LABEL, `rep-${REP}`);
// The repository's spawner starts `opencode` from PATH, so the release under test leads it.
process.env.PATH = `${BIN_DIR}:${process.env.PATH ?? ""}`;
const OPENCODE = join(BIN_DIR, "opencode");

const PROVIDER = "priced";
const MODEL = "priced-sonnet";
/** USD per million tokens, so that a real turn has a cost of its own beside the made-up one. */
const PRICE = { input: 3, output: 15, cache_read: 0.3, cache_write: 3.75 };
/** The made-up call. No turn of the run has these figures. */
const FIGURE = {
    cost: 1.25,
    tokens: { input: 12000, output: 5000, reasoning: 0, cache: { read: 30000, write: 2000 } },
};
const TURN_USAGE = {
    input_tokens: 100,
    output_tokens: 20,
    cache_creation_input_tokens: 100,
    cache_read_input_tokens: 0,
};

const sha256 = (bytes: Uint8Array | string): string =>
    createHash("sha256").update(bytes).digest("hex");

interface Wire {
    at: number;
    session: string;
    bytes: Uint8Array;
    sha256: string;
    body: Record<string, unknown>;
}

/** Stands in front of the scripted provider and keeps each request's body as it arrived. */
class RecordingProxy {
    readonly wires: Wire[] = [];
    private server: ReturnType<typeof Bun.serve> | null = null;

    start(upstream: string): string {
        this.server = Bun.serve({
            port: 0,
            hostname: "127.0.0.1",
            maxRequestBodySize: 64 * 1024 * 1024,
            idleTimeout: 120,
            fetch: async (req) => {
                const url = new URL(req.url);
                const bytes = new Uint8Array(await req.arrayBuffer());
                let body: Record<string, unknown> = {};
                try {
                    body = JSON.parse(new TextDecoder().decode(bytes)) as Record<string, unknown>;
                } catch {}
                const session =
                    req.headers.get("x-opencode-session-id") ??
                    req.headers.get("x-session-id") ??
                    "";
                this.wires.push({ at: Date.now(), session, bytes, sha256: sha256(bytes), body });
                const headers = new Headers(req.headers);
                headers.delete("host");
                headers.delete("content-length");
                const res = await fetch(`${upstream}${url.pathname}${url.search}`, {
                    method: req.method,
                    headers,
                    body: req.method === "GET" ? undefined : bytes,
                });
                return new Response(res.body, { status: res.status, headers: res.headers });
            },
        });
        return `http://127.0.0.1:${this.server.port}`;
    }

    /** The requests from index `from` on that carry a conversation; title requests are left out. */
    mainSince(from: number): Wire[] {
        return this.wires
            .slice(from)
            .filter(
                (wire) =>
                    !JSON.stringify(wire.body.system ?? "").includes("You are a title generator"),
            );
    }

    stop(): void {
        this.server?.stop(true);
        this.server = null;
    }
}

interface Totals {
    cost: number;
    input: number;
    output: number;
    reasoning: number;
    cacheRead: number;
    cacheWrite: number;
}

const FIGURE_TOTALS: Totals = {
    cost: FIGURE.cost,
    input: FIGURE.tokens.input,
    output: FIGURE.tokens.output,
    reasoning: FIGURE.tokens.reasoning,
    cacheRead: FIGURE.tokens.cache.read,
    cacheWrite: FIGURE.tokens.cache.write,
};

function minus(a: Totals | null, b: Totals | null): Totals | null {
    if (!a || !b) return null;
    return {
        // Cost is a float sum in the store; nine decimals are below any figure of the run.
        cost: Number((a.cost - b.cost).toFixed(9)),
        input: a.input - b.input,
        output: a.output - b.output,
        reasoning: a.reasoning - b.reasoning,
        cacheRead: a.cacheRead - b.cacheRead,
        cacheWrite: a.cacheWrite - b.cacheWrite,
    };
}

const same = (a: Totals | null, b: Totals | null): boolean =>
    a !== null && b !== null && JSON.stringify(a) === JSON.stringify(b);

type Mode = "plain" | "eidnara";

/** One OpenCode, its scripted provider, and in `eidnara` mode the daemon's fixture host. */
class Stack {
    readonly mock = new MockProvider();
    readonly proxy = new RecordingProxy();
    env!: IsolatedEnv;
    host: HermeticHostStack | undefined;
    opencode!: SpawnedOpencode;
    logPath = "";
    private proxyURL = "";
    private readonly turns = new Map<string, Wire[]>();
    private drop: string | null = null;

    constructor(
        readonly mode: Mode,
        private readonly contextLimit: number,
        private readonly eidnaraConfig: Record<string, unknown> = {},
    ) {}

    async start(): Promise<void> {
        const { baseURL } = await this.mock.start();
        this.mock.setDefault({ text: "ok", usage: TURN_USAGE });
        // One scripted call of `eidnara_reduce`, for the row that needs a frozen unit.
        this.mock.addMatcher((body) => {
            const tools = Array.isArray(body.tools) ? (body.tools as Array<{ name?: string }>) : [];
            const name = tools.find((tool) => /eidnara_reduce/.test(String(tool.name ?? "")))?.name;
            if (this.drop === null || !name) return null;
            const tag = this.drop;
            this.drop = null;
            return {
                content: [
                    { type: "tool_use", id: `toolu_reduce_${tag}`, name, input: { drop: tag } },
                ],
                stop_reason: "tool_use",
                usage: { input_tokens: 8000, output_tokens: 20, cache_creation_input_tokens: 1000 },
            };
        });
        this.proxyURL = this.proxy.start(baseURL);
        this.env = createIsolatedEnv();
        this.logPath = join(managedSubtreePath(this.env.dataDir), "eidnara-e2e.log");
        if (this.mode === "eidnara") {
            this.host = await HermeticHostStack.start({
                dataDir: this.env.dataDir,
                fixtureBin: await buildDirectHostFixture(),
            });
        }
        await this.spawn();
    }

    private async spawn(): Promise<void> {
        const limit = { context: this.contextLimit, output: 8192 };
        this.opencode = await spawnOpencode({
            mockProviderURL: this.proxyURL,
            existingEnv: this.env,
            modelContextLimit: this.contextLimit,
            eidnaraConfig: this.eidnaraConfig,
            userHostConnectionFile: this.host?.connectionFile,
            provisionHost: false,
            extraEnv: this.mode === "eidnara" ? { EIDNARA_LOG_PATH: this.logPath } : {},
            openCodeConfigExtra: {
                ...(this.mode === "plain" ? { plugin: [] } : {}),
                provider: {
                    [PROVIDER]: {
                        api: "@ai-sdk/anthropic",
                        name: "Priced scripted provider",
                        npm: "@ai-sdk/anthropic",
                        env: [],
                        options: { apiKey: "{env:ANTHROPIC_API_KEY}", baseURL: this.proxyURL },
                        models: {
                            [MODEL]: {
                                id: MODEL,
                                name: "Priced Sonnet",
                                cost: PRICE,
                                limit,
                                options: {},
                            },
                        },
                    },
                },
            },
        });
    }

    /** The next request that offers `eidnara_reduce` is answered by a call that drops `tag`. */
    armDrop(tag: string): void {
        this.drop = tag;
    }

    async restartOpencode(): Promise<void> {
        await this.opencode.kill();
        await this.spawn();
    }

    /** Stops OpenCode, kills the daemon, and starts both again on the same stores. */
    async restartBoth(): Promise<void> {
        await this.opencode.kill();
        await this.host?.restartHost();
        await this.host?.backendSuccess();
        await this.spawn();
    }

    async stop(): Promise<void> {
        await this.opencode.kill().catch(() => undefined);
        await this.host?.stop().catch(() => undefined);
        this.proxy.stop();
        await this.mock.stop();
        const base = dirname(this.env.dataDir);
        if (base.includes("opencode-e2e-")) rmSync(base, { recursive: true, force: true });
    }

    private childEnv(): Record<string, string> {
        const env: Record<string, string> = {};
        for (const key of ["PATH", "HOME", "LANG", "TMPDIR"]) {
            const value = process.env[key];
            if (value !== undefined) env[key] = value;
        }
        return {
            ...env,
            TERM: "xterm-256color",
            OPENCODE_CONFIG_DIR: this.env.configDir,
            XDG_CONFIG_HOME: this.env.configDir,
            XDG_DATA_HOME: this.env.dataDir,
            XDG_CACHE_HOME: this.env.cacheDir,
            ANTHROPIC_API_KEY: "test-key-not-real",
        };
    }

    async api(
        method: string,
        path: string,
        body?: unknown,
    ): Promise<{ status: number; body: unknown }> {
        const sep = path.includes("?") ? "&" : "?";
        const url = `${this.opencode.url}${path}${sep}directory=${encodeURIComponent(this.env.workdir)}`;
        const res = await fetch(url, {
            method,
            headers: { "content-type": "application/json" },
            body: body === undefined ? undefined : JSON.stringify(body),
            signal: AbortSignal.timeout(240_000),
        });
        const text = await res.text();
        try {
            return { status: res.status, body: JSON.parse(text) };
        } catch {
            return { status: res.status, body: text };
        }
    }

    async createSession(): Promise<string> {
        const res = await this.api("POST", "/session", {});
        const { id, version } = res.body as { id?: string; version?: string };
        if (!id) throw new Error(`session.create: ${res.status} ${JSON.stringify(res.body)}`);
        // The repository's spawner finds `opencode` on PATH; the served release is checked here.
        if (version !== LABEL) throw new Error(`the server is release ${version}, not ${LABEL}`);
        return id;
    }

    /**
     * One turn. The run sends one prompt at a time, so the conversation requests that arrive
     * while it is open are this session's; release 1.15.0 sends no session header to tell by.
     */
    async prompt(
        session: string,
        text: string,
        extra: Record<string, unknown> = {},
    ): Promise<void> {
        const from = this.proxy.wires.length;
        const res = await this.api("POST", `/session/${session}/message`, {
            model: { providerID: PROVIDER, modelID: MODEL },
            parts: [{ type: "text", text }],
            ...extra,
        });
        if (res.status !== 200) {
            throw new Error(`prompt: ${res.status} ${JSON.stringify(res.body).slice(0, 600)}`);
        }
        const wires = this.turns.get(session) ?? [];
        wires.push(...this.proxy.mainSince(from));
        this.turns.set(session, wires);
    }

    /** The session's conversation requests, oldest first. */
    main(session: string): Wire[] {
        return this.turns.get(session) ?? [];
    }

    async messages(session: string): Promise<Message[]> {
        const res = await this.api("GET", `/session/${session}/message`);
        return Array.isArray(res.body) ? (res.body as Message[]) : [];
    }

    /** The total as `GET /session/{id}` answers it; `null` where the release has no such fields. */
    async apiTotals(session: string): Promise<Totals | null> {
        const info = (await this.api("GET", `/session/${session}`)).body as SessionInfo;
        if (typeof info?.cost !== "number" || !info.tokens) return null;
        return {
            cost: info.cost,
            input: info.tokens.input,
            output: info.tokens.output,
            reasoning: info.tokens.reasoning,
            cacheRead: info.tokens.cache.read,
            cacheWrite: info.tokens.cache.write,
        };
    }

    /** The total as the `session` row of OpenCode's own store holds it; `null` without the columns. */
    storeTotals(session: string): Totals | null {
        const db = new Database(join(this.env.dataDir, "opencode", "opencode.db"), {
            readonly: true,
        });
        try {
            db.exec("PRAGMA busy_timeout = 30000");
            return db
                .prepare(
                    "SELECT cost, tokens_input AS input, tokens_output AS output, tokens_reasoning AS reasoning, tokens_cache_read AS cacheRead, tokens_cache_write AS cacheWrite FROM session WHERE id = ?",
                )
                .get(session) as Totals | null;
        } catch {
            return null;
        } finally {
            db.close();
        }
    }

    /** The names of the `session` table's columns that hold a total. */
    storeColumns(): string[] {
        const db = new Database(join(this.env.dataDir, "opencode", "opencode.db"), {
            readonly: true,
        });
        try {
            const rows = db.prepare("PRAGMA table_info(session)").all() as Array<{ name: string }>;
            return rows.map((row) => row.name).filter((name) => /^(cost|tokens_)/.test(name));
        } finally {
            db.close();
        }
    }

    /**
     * `opencode stats --models`: the `COST & TOKENS` lines, which sum every session of the store,
     * and the cost lines of its per-model table.
     */
    stats(): Record<string, string> {
        const run = spawnSync(OPENCODE, ["stats", "--models"], {
            cwd: this.env.workdir,
            env: this.childEnv(),
            encoding: "utf8",
            timeout: 120_000,
        });
        const out: Record<string, string> = {};
        const models: string[] = [];
        for (const line of (run.stdout ?? "").split("\n")) {
            const match = line.match(
                /^│\s*(Total Cost|Input|Output|Cache Read|Cache Write)\s+(\S+)\s*│/,
            );
            if (match?.[1] && match[2]) out[match[1]] = match[2];
            const model = line.match(/^│\s+Cost\s+(\S+)\s*│/);
            if (model?.[1]) models.push(model[1]);
        }
        out["Model table costs"] = models.join(" ");
        return out;
    }

    /** A 200x50 terminal on the session: its screen once a `$` figure is drawn, after `keys`. */
    screen(session: string, keys: string[] = []): string {
        const socket = join(dirname(this.env.dataDir), "tmux.sock");
        const tmux = (...args: string[]): string =>
            spawnSync("tmux", ["-S", socket, ...args], { encoding: "utf8" }).stdout ?? "";
        const env = Object.entries(this.childEnv())
            .map(([key, value]) => `${key}='${value}'`)
            .join(" ");
        const command = `cd '${this.env.workdir}' && env ${env} ${OPENCODE} attach ${this.opencode.url} --dir '${this.env.workdir}' -s ${session}`;
        tmux("new-session", "-d", "-s", "tui", "-x", "200", "-y", "50", command);
        let screen = "";
        for (let tries = 0; tries < 40 && !/\$\d/.test(screen); tries += 1) {
            Bun.sleepSync(500);
            screen = tmux("capture-pane", "-p", "-t", "tui");
        }
        // The prompt line is drawn a moment behind the sidebar.
        Bun.sleepSync(1500);
        for (const key of keys) {
            tmux("send-keys", "-t", "tui", key);
            Bun.sleepSync(1500);
        }
        screen = tmux("capture-pane", "-p", "-t", "tui") || screen;
        tmux("kill-server");
        return screen;
    }

    /** What the terminal shows for the session: the lines that carry a `$` figure. */
    tui(session: string, name: string): string[] {
        const screen = this.screen(session);
        writeRecord(`${name}.screen.txt`, screen);
        return screen
            .split("\n")
            .filter((line) => /\$\d/.test(line))
            .map((line) => line.replace(/\s+/g, " ").trim());
    }

    /**
     * A message of the plugin's own: no reply is asked, and its one text part is `ignored`,
     * so OpenCode sends the provider none of it. Returns the message's id.
     */
    async ownMessage(session: string, text: string): Promise<string> {
        const own = await this.api("POST", `/session/${session}/message`, {
            noReply: true,
            model: { providerID: PROVIDER, modelID: MODEL },
            parts: [{ type: "text", text, ignored: true }],
        });
        const id = (own.body as { info?: { id?: string } }).info?.id;
        if (!id)
            throw new Error(`own message: ${own.status} ${JSON.stringify(own.body).slice(0, 300)}`);
        return id;
    }

    /** `opencode export <session>`: the session's own total and the parts that name the made-up cost. */
    exportSession(session: string): {
        status: number | null;
        info: Totals | null;
        figureParts: number;
    } {
        const run = spawnSync(OPENCODE, ["export", session], {
            cwd: this.env.workdir,
            env: this.childEnv(),
            encoding: "utf8",
            timeout: 120_000,
            maxBuffer: 256 * 1024 * 1024,
        });
        const text = run.stdout ?? "";
        let parsed: { info?: SessionInfo; messages?: Message[] } = {};
        try {
            parsed = JSON.parse(text.slice(text.indexOf("{")));
        } catch {}
        const info = parsed.info;
        return {
            status: run.status,
            info:
                typeof info?.cost === "number" && info.tokens
                    ? {
                          cost: info.cost,
                          input: info.tokens.input,
                          output: info.tokens.output,
                          reasoning: info.tokens.reasoning,
                          cacheRead: info.tokens.cache.read,
                          cacheWrite: info.tokens.cache.write,
                      }
                    : null,
            figureParts: (parsed.messages ?? []).flatMap((m) => m.parts).filter(isFigure).length,
        };
    }

    /** Writes one new part onto `message` through the part route. */
    async patchPart(
        session: string,
        message: string,
        fields: Record<string, unknown>,
    ): Promise<{ status: number; part: string }> {
        const part = newPartId();
        const res = await this.api("PATCH", `/session/${session}/message/${message}/part/${part}`, {
            id: part,
            sessionID: session,
            messageID: message,
            ...fields,
        });
        return { status: res.status, part };
    }

    /** The one write of a row: a new `step-finish` part of the made-up figures on `message`. */
    patchFigure(session: string, message: string): Promise<{ status: number; part: string }> {
        return this.patchPart(session, message, {
            type: "step-finish",
            reason: "stop",
            cost: FIGURE.cost,
            tokens: FIGURE.tokens,
        });
    }
}

interface Part {
    id: string;
    type: string;
    cost?: number;
    text?: string;
    [key: string]: unknown;
}
interface Message {
    info: { id: string; role: string; cost?: number; tokens?: unknown; summary?: unknown };
    parts: Part[];
}
interface SessionInfo {
    id?: string;
    cost?: number;
    tokens?: {
        input: number;
        output: number;
        reasoning: number;
        cache: { read: number; write: number };
    };
}

const isFigure = (part: Part): boolean => part.type === "step-finish" && part.cost === FIGURE.cost;

let partCounter = 0;
/** An id in OpenCode's own shape that sorts behind every part written before now. */
function newPartId(): string {
    partCounter += 1;
    const head = (BigInt(Date.now()) * 0x1000n + BigInt(partCounter))
        .toString(16)
        .padStart(12, "0")
        .slice(-12);
    const tail = sha256(`${head}${Math.random()}`)
        .replace(/[^0-9a-z]/g, "")
        .slice(0, 14);
    return `prt_${head}${tail}`;
}

const scrubRoots: Array<[string, string]> = [];
/** Records are public: a machine's directories are written as placeholders. */
function scrub(text: string): string {
    let out = text;
    for (const [root, name] of scrubRoots) out = out.split(root).join(name);
    // A terminal wraps a long directory, so what is left of any absolute path goes as well.
    return out.replace(/\/(?:[\w.+-]+\/)+[\w.+-]*/g, "<path>");
}

function writeRecord(name: string, text: string): void {
    mkdirSync(OUT, { recursive: true });
    writeFileSync(join(OUT, name), scrub(text));
}

function track(stack: Stack): void {
    scrubRoots.unshift([dirname(stack.env.dataDir), "<run>"]);
}

async function snapshot(stack: Stack, session: string, name: string) {
    return {
        store: stack.storeTotals(session),
        api: await stack.apiTotals(session),
        stats: stack.stats(),
        terminal: stack.tui(session, name),
    };
}

const lastAnswer = (messages: Message[]): Message => {
    const answer = messages.filter((message) => message.info.role === "assistant").at(-1);
    if (!answer) throw new Error("the session has no answer");
    return answer;
};

/** Where two request bodies part, with the bytes around that place. */
function compare(a: Wire | undefined, b: Wire | undefined) {
    if (!a || !b) return { equal: false, missing: true };
    const equal = a.sha256 === b.sha256;
    const out: Record<string, unknown> = {
        equal,
        test: { bytes: a.bytes.length, sha256: a.sha256 },
        control: { bytes: b.bytes.length, sha256: b.sha256 },
    };
    if (!equal) {
        let at = 0;
        while (at < a.bytes.length && at < b.bytes.length && a.bytes[at] === b.bytes[at]) at += 1;
        const window = (bytes: Uint8Array) =>
            new TextDecoder().decode(bytes.slice(Math.max(0, at - 80), at + 160));
        out.firstDifference = { offset: at, test: window(a.bytes), control: window(b.bytes) };
    }
    return out;
}

/** Two turns and the made-up part on the second answer: the state rows 1, 4 and 5 start from. */
async function prepared(stack: Stack): Promise<{ session: string; answer: string; part: string }> {
    const session = await stack.createSession();
    await stack.prompt(session, "turn one: name a colour");
    await stack.prompt(session, "turn two: name a second colour");
    const answer = lastAnswer(await stack.messages(session)).info.id;
    const patch = await stack.patchFigure(session, answer);
    if (patch.status !== 200) throw new Error(`PATCH answered ${patch.status}`);
    return { session, answer, part: patch.part };
}

async function figureParts(stack: Stack, session: string): Promise<number> {
    return (await stack.messages(session)).flatMap((message) => message.parts).filter(isFigure)
        .length;
}

/** Rows 1 and 2: the total rises by the figures, and the next request is the control's. */
async function rowsOneAndTwo(stack: Stack): Promise<Record<string, unknown>> {
    const test = await stack.createSession();
    const control = await stack.createSession();
    for (const session of [test, control]) {
        await stack.prompt(session, "turn one: name a colour");
        await stack.prompt(session, "turn two: name a second colour");
    }
    const answer = lastAnswer(await stack.messages(test));
    const before = await snapshot(stack, test, "row1-before");
    const patch = await stack.patchFigure(test, answer.info.id);
    const after = await snapshot(stack, test, "row1-after");
    const answerAfter = (await stack.messages(test)).find((m) => m.info.id === answer.info.id);
    for (const session of [test, control]) {
        await stack.prompt(session, "turn three: name a third colour");
    }
    const afterTurnThree = { store: stack.storeTotals(test), api: await stack.apiTotals(test) };
    const controlTotal = { store: stack.storeTotals(control), api: await stack.apiTotals(control) };
    await stack.restartOpencode();
    const afterRestart = { store: stack.storeTotals(test), api: await stack.apiTotals(test) };
    // The instrument's own check: a part with text on the second answer must show in turn three.
    const probe = await stack.createSession();
    await stack.prompt(probe, "turn one: name a colour");
    await stack.prompt(probe, "turn two: name a second colour");
    await stack.patchPart(probe, lastAnswer(await stack.messages(probe)).info.id, {
        type: "text",
        text: "a line written into the transcript",
    });
    await stack.prompt(probe, "turn three: name a third colour");
    const [t, c] = [stack.main(test), stack.main(control)];
    return {
        row1: {
            storeColumns: stack.storeColumns(),
            patchStatus: patch.status,
            before,
            after,
            rise: { store: minus(after.store, before.store), api: minus(after.api, before.api) },
            riseIsTheFigure: {
                store: same(minus(after.store, before.store), FIGURE_TOTALS),
                api: same(minus(after.api, before.api), FIGURE_TOTALS),
            },
            answerOwnFigures: {
                before: {
                    cost: answer.info.cost,
                    tokens: answer.info.tokens,
                    parts: answer.parts.length,
                },
                after: {
                    cost: answerAfter?.info.cost,
                    tokens: answerAfter?.info.tokens,
                    parts: answerAfter?.parts.length,
                },
            },
            afterTurnThree,
            // The control took the same three turns, so the difference is the figure alone.
            testMinusControl: {
                store: minus(afterTurnThree.store, controlTotal.store),
                api: minus(afterTurnThree.api, controlTotal.api),
            },
            afterRestartOfOpenCode: afterRestart,
        },
        row2: {
            requestsPerSession: { test: t.length, control: c.length },
            turnTwoBeforeThePart: compare(t[1], c[1]),
            turnThreeBehindThePart: compare(t[2], c[2]),
            turnThreeBehindATextPart: compare(stack.main(probe)[2], c[2]),
        },
    };
}

async function total(stack: Stack, session: string) {
    return {
        store: stack.storeTotals(session),
        api: await stack.apiTotals(session),
        figureParts: await figureParts(stack, session),
    };
}

/** Row 4: what an undo, a fork, a compaction and an export make of the figure. */
async function rowFour(stack: Stack): Promise<Record<string, unknown>> {
    const undo = await prepared(stack);
    const undoBefore = await total(stack, undo.session);
    const turnTwo = (await stack.messages(undo.session))
        .filter((m) => m.info.role === "user")
        .at(-1);
    const revert = await stack.api("POST", `/session/${undo.session}/revert`, {
        messageID: turnTwo?.info.id,
    });
    const undoAfter = await total(stack, undo.session);
    await stack.prompt(undo.session, "turn behind the undo: name a shape");
    const undoNextTurn = await total(stack, undo.session);

    const fork = await prepared(stack);
    const forked = await stack.api("POST", `/session/${fork.session}/fork`, {});
    const forkId = (forked.body as { id?: string }).id ?? "";
    const forkResult = {
        status: forked.status,
        original: await total(stack, fork.session),
        fork: forkId ? await total(stack, forkId) : null,
    };

    const compact = await prepared(stack);
    const compactBefore = await total(stack, compact.session);
    const summarize = await stack.api("POST", `/session/${compact.session}/summarize`, {
        providerID: PROVIDER,
        modelID: MODEL,
    });
    const compactAfter = await total(stack, compact.session);
    await stack.prompt(compact.session, "turn behind the compaction: name a shape");
    const compactNextTurn = await total(stack, compact.session);

    const exported = await prepared(stack);
    const exportResult = {
        session: await total(stack, exported.session),
        export: stack.exportSession(exported.session),
    };

    return {
        undo: {
            status: revert.status,
            before: undoBefore,
            afterTheUndo: undoAfter,
            afterTheNextTurn: undoNextTurn,
            changeByUndoAndTurn: minus(undoNextTurn.store, undoBefore.store),
        },
        fork: forkResult,
        compaction: {
            status: summarize.status,
            before: compactBefore,
            afterTheCompaction: compactAfter,
            afterTheNextTurn: compactNextTurn,
            changeByCompaction: minus(compactAfter.store, compactBefore.store),
        },
        export: exportResult,
    };
}

/**
 * Row 5's third carrier in the person's terminal, with an empty text and with a label: is the
 * plugin's message shown, and which message does the person's next `/undo` take?
 */
async function ownMessageInTheTerminal(stack: Stack): Promise<Record<string, unknown>> {
    const out: Record<string, unknown> = {};
    // A screen with its `$` figures masked, so that only the transcript is compared.
    const mask = (screen: string): string => screen.replace(/\$\d+\.\d+/g, "$");
    for (const [name, text] of [
        ["emptyText", ""],
        ["labelledText", OWN_TEXT],
    ] as const) {
        const session = await stack.createSession();
        await stack.prompt(session, "turn one: name a colour");
        await stack.prompt(session, "turn two: name a second colour");
        const turnTwo = (await stack.messages(session))
            .filter((m) => m.info.role === "user")
            .at(-1);
        const before = stack.screen(session);
        const own = await stack.ownMessage(session, text);
        const patch = await stack.patchFigure(session, own);
        const after = stack.screen(session);
        writeRecord(`row5-own-message-${name}.screen.txt`, after);
        const undone = stack.screen(session, ["/undo", "Enter"]);
        const info = (await stack.api("GET", `/session/${session}`)).body as {
            revert?: { messageID?: string };
        };
        out[name] = {
            patchStatus: patch.status,
            total: await total(stack, session),
            transcriptOnScreenChanged: mask(before) !== mask(after),
            labelOnScreen: text !== "" && after.includes(text),
            undoTakes:
                info.revert?.messageID === own
                    ? "the plugin's message"
                    : info.revert?.messageID === turnTwo?.info.id
                      ? "the person's turn"
                      : `neither (${info.revert?.messageID ?? "no revert"})`,
            undoScreenLine: undone
                .split("\n")
                .find((line) => line.includes("reverted"))
                ?.replace(/[┃\s]+/g, " ")
                .trim(),
        };
    }
    return out;
}

async function plainRows(): Promise<Record<string, unknown>> {
    const stack = new Stack("plain", 200_000);
    await stack.start();
    track(stack);
    try {
        const first = await rowsOneAndTwo(stack);
        const row4 = await rowFour(stack);
        const row5OwnMessageInTheTerminal = await ownMessageInTheTerminal(stack);
        return { ...first, row4, row5OwnMessageInTheTerminal };
    } finally {
        await stack.stop();
    }
}

/** The release under test: what the binary names itself, and the binary's own sum. */
function release(): Record<string, unknown> {
    const version = spawnSync(OPENCODE, ["--version"], { encoding: "utf8" }).stdout?.trim();
    if (version !== LABEL)
        throw new Error(`--label ${LABEL} names a release, the binary is ${version}`);
    // Before 1.16 the package's entry is a script beside the binary; later it is the binary.
    const beside = join(dirname(realpathSync(OPENCODE)), ".opencode");
    const binary = existsSync(beside) ? beside : realpathSync(OPENCODE);
    return { version, binarySha256: sha256(readFileSync(binary)) };
}

async function main(): Promise<void> {
    const record: Record<string, unknown> = {
        release: release(),
        figure: FIGURE,
        turnUsage: TURN_USAGE,
        price: PRICE,
    };
    const withEidnara = EIDNARA_ROWS.some(([row]) => ROWS.has(row));
    if (ROWS.has("plain")) Object.assign(record, await plainRows());
    if (withEidnara) Object.assign(record, await eidnaraRows());
    const name = [ROWS.has("plain") ? "plain" : "", withEidnara ? "eidnara" : ""].filter(Boolean);
    writeRecord(`record-${name.join("+")}.json`, `${JSON.stringify(record, null, 2)}\n`);
}

/** The settings under which the repository's own fold test lands a stored summary. */
const EIDNARA_CONFIG = {
    history_summarizer: { model: "fixture/deterministic" },
    execute_threshold_percentage: 25,
    protected_tags: 1,
};
/** The model's context in tokens for the Eidnara rows; the repository's fold test uses 30,000. */
const EIDNARA_CONTEXT = Number(arg("context", "30000"));

/** JSON without `cache_control`, which OpenCode moves to the newest message each turn. */
function stable(value: unknown): string {
    return (
        JSON.stringify(value, (key, child) => (key === "cache_control" ? undefined : child)) ?? ""
    );
}

const messagesOf = (wire: Wire): unknown[] =>
    Array.isArray(wire.body.messages) ? (wire.body.messages as unknown[]) : [];

/** The stored summary as the provider is served it: the text inside `<session-history>`. */
function summaryOf(wire: Wire | undefined): { bytes: number; sha256: string } | null {
    const first = wire ? stable(messagesOf(wire)[0]) : "";
    const open = first.indexOf("<session-history>");
    const close = first.lastIndexOf("</session-history>");
    if (open < 0 || close <= open + "<session-history>".length) return null;
    const text = first.slice(open, close);
    return { bytes: Buffer.byteLength(text), sha256: sha256(text) };
}

/** Is every message of `earlier`, and its system text, served again unchanged by `later`? */
function prefixHeld(earlier: Wire | undefined, later: Wire | undefined) {
    if (!earlier || !later) return { held: false, missing: true };
    const [a, b] = [messagesOf(earlier), messagesOf(later)];
    let firstChanged = -1;
    for (let index = 0; index < a.length && firstChanged < 0; index += 1) {
        if (stable(a[index]) !== stable(b[index])) firstChanged = index;
    }
    const system = stable(earlier.body.system) === stable(later.body.system);
    return {
        held: system && firstChanged < 0,
        systemSame: system,
        earlierMessages: a.length,
        laterMessages: b.length,
        firstChangedMessage: firstChanged,
        prefixBytes: Buffer.byteLength(stable(a)),
        prefixSha256: sha256(stable(a)),
    };
}

/** The daemon's `rust pass:` lines of one session: what it decided for each request and served from. */
function passLines(stack: Stack, session: string): string[] {
    if (!existsSync(stack.logPath)) return [];
    return readFileSync(stack.logPath, "utf8")
        .split("\n")
        .filter((line) => line.includes("rust pass: ") && line.includes(`[${session}]`))
        .map((line) => {
            const body = line.slice(line.indexOf("rust pass: "));
            const pick = (key: string) =>
                body.match(new RegExp(`(?:^|\\s)${key}=([^\\s]+)`))?.[1] ?? "";
            return `decision=${pick("decision")} reason=${pick("reason")} served_from=${pick("served_from")} applied=${pick("applied")} in=${pick("in")} out=${pick("out")} row_version=${pick("row_version")}`;
        });
}

/** Waits until no summarizer run of the fixture is open, so that both sessions fold at the same turn. */
async function settled(stack: Stack): Promise<void> {
    for (let tries = 0; tries < 600; tries += 1) {
        const counters = await stack.host?.backendCounters();
        if (!counters) return;
        if (counters.started === counters.completed + counters.failed + counters.cancelled) break;
        await Bun.sleep(100);
    }
    await Bun.sleep(300);
}

/** What the daemon's `status` holds for the session: its summaries, and identity changes it absorbed. */
async function daemonView(stack: Stack, session: string) {
    const status = (await stack.host?.primaryStatus(session, stack.env.workdir)) ?? {};
    const summarizer = (status.history_summarizer ?? {}) as {
        counters?: Record<string, number>;
        last_no_fire?: unknown;
    };
    const trace = (status.pass_trace ?? {}) as { reject_count?: number; receive_count?: number };
    return {
        summariesPublished: summarizer.counters?.published,
        summariesInvalidated: summarizer.counters?.invalidated,
        summarizerLastNoFire: summarizer.last_no_fire,
        tailIdentityReAdoptions: status.tail_identity_re_adopt_count,
        passesReceived: trace.receive_count,
        passesRejected: trace.reject_count,
    };
}

/** One turn, then a wait for the plugin's buffered pass line and for the summarizer to rest. */
async function turn(
    stack: Stack,
    session: string,
    text: string,
    inputTokens: number,
): Promise<void> {
    stack.mock.setDefault({
        // Each answer names its turn, so a request shows which answers it still serves whole.
        text: `reply to ${text.split(":")[0]}`,
        usage: { input_tokens: inputTokens, output_tokens: 20, cache_creation_input_tokens: 2000 },
    });
    const lines = passLines(stack, session).length;
    await stack.prompt(session, text);
    for (let tries = 0; tries < 150 && passLines(stack, session).length <= lines; tries += 1) {
        await Bun.sleep(100);
    }
    await settled(stack);
}

/**
 * Pressure turns until the session serves a stored summary, ten at least as the repository's
 * fold test drives, then three calm ones. `pressure` repeats the count another session needed.
 */
async function driveToSummary(stack: Stack, session: string, pressure?: number): Promise<number> {
    let turns = 0;
    while (turns < 30) {
        turns += 1;
        const text = `pressure turn ${turns}: ${ballastProse(2500)}`;
        await turn(stack, session, text, Math.min(3000 * turns, 30_000));
        const served = summaryOf(stack.main(session).at(-1)) !== null;
        if (pressure === undefined ? turns >= 10 && served : turns === pressure) break;
    }
    for (let i = turns + 1; i <= turns + 3; i += 1) {
        await turn(stack, session, `calm turn ${i}: ${ballastProse(300)}`, 8000);
    }
    return turns;
}

/** One pass of both sessions behind the part: does the summary stand, and is the prefix served again? */
async function nextPass(stack: Stack, test: string, control: string, text: string) {
    const before = { test: stack.main(test).at(-1), control: stack.main(control).at(-1) };
    const runsBefore = (await stack.host?.backendCounters())?.started;
    await turn(stack, test, text, 8000);
    await turn(stack, control, text, 8000);
    const after = { test: stack.main(test).at(-1), control: stack.main(control).at(-1) };
    return {
        summary: {
            testBefore: summaryOf(before.test),
            testAfter: summaryOf(after.test),
            controlBefore: summaryOf(before.control),
            controlAfter: summaryOf(after.control),
        },
        summaryStands:
            summaryOf(after.test) !== null &&
            summaryOf(after.test)?.sha256 === summaryOf(before.test)?.sha256,
        prefixOfTheSameSession: {
            test: prefixHeld(before.test, after.test),
            control: prefixHeld(before.control, after.control),
        },
        requestAgainstControl: compare(after.test, after.control),
        summarizerRunsStarted: {
            before: runsBefore,
            after: (await stack.host?.backendCounters())?.started,
        },
        passLine: {
            test: passLines(stack, test).at(-1),
            control: passLines(stack, control).at(-1),
        },
        failureLine: failureLines(stack, test).at(-1),
        daemon: { test: await daemonView(stack, test), control: await daemonView(stack, control) },
    };
}

/** What the plugin logs when the daemon refuses a pass of the session. */
function failureLines(stack: Stack, session: string): string[] {
    if (!existsSync(stack.logPath)) return [];
    return readFileSync(stack.logPath, "utf8")
        .split("\n")
        .filter((line) => line.includes(`[${session}]`) && /rust transform failed/.test(line))
        .map(
            (line) =>
                line
                    .slice(line.indexOf("rust transform failed"))
                    .split(" | ")[0]
                    ?.replace(/msg_[A-Za-z0-9]+/g, "<message>") ?? "",
        );
}

async function pendingDrops(stack: Stack, session: string): Promise<unknown> {
    const status = await stack.host?.primaryStatus(session, stack.env.workdir, "session.status");
    return status?.pending_drop_count;
}

/**
 * Puts a frozen unit on a message of the tail: the scripted model drops the text that `find`
 * matches through `eidnara_reduce`, and the pass behind a restart takes the drop up. The daemon
 * refuses a changed message under a frozen unit while the message is in the tail.
 */
async function freeze(stack: Stack, test: string, control: string, find: RegExp, back: number) {
    const out: Record<string, Record<string, unknown>> = { test: {}, control: {} };
    const sessions: Array<["test" | "control", string]> = [
        ["test", test],
        ["control", control],
    ];
    const served = (session: string): string => {
        const wire = stack.main(session).at(-1);
        return wire ? stable(messagesOf(wire)) : "";
    };
    let text = "";
    for (const [name, session] of sessions) {
        // The newest served text that matches; its tag is the drop's target.
        const match = [...served(session).matchAll(find)].at(-back);
        if (!match?.[1] || !match[2])
            throw new Error("the last request serves no such tagged text");
        text = match[2];
        stack.armDrop(match[1]);
        await turn(stack, session, "drop turn: drop one tagged text", 8000);
        out[name] = { tag: match[1], pendingAfterTheDrop: await pendingDrops(stack, session) };
    }
    await stack.restartBoth();
    for (const [name, session] of sessions) {
        await turn(stack, session, `turn behind the drop: ${ballastProse(300)}`, 8000);
        Object.assign(out[name] ?? {}, {
            pendingAfterTheRestartPass: await pendingDrops(stack, session),
            textStillServed: served(session).includes(text),
            dropSentinelServed: served(session).includes(`[dropped §${out[name]?.tag}§]`),
            passLine: passLines(stack, session).at(-1),
        });
    }
    return { text, ...out };
}

/**
 * Where the part goes. `newest` is the carrier as asked; `served` and `covered` are the same
 * carrier on older answers; `frozen-answer` and `frozen-person` put it on a message that is
 * already under a frozen unit, and `newest-then-frozen` lets the frozen unit come later;
 * `own-message` puts it on a message the plugin writes for it; `text` is the instrument's own
 * check with a part of text in place of the figures.
 */
type Carrier =
    | "newest"
    | "served"
    | "covered"
    | "text"
    | "frozen-answer"
    | "frozen-person"
    | "newest-then-frozen"
    | "own-message";

const OWN_TEXT = "Eidnara: one model call, recorded for the session's total";
const textOf = (message: Message): string =>
    message.parts.find((part) => part.type === "text")?.text ?? "";

/** The message that carries the part, written first where the carrier is a message of its own. */
async function carrierMessage(stack: Stack, session: string, carrier: Carrier, frozenText: string) {
    const messages = await stack.messages(session);
    const answers = messages.filter((message) => message.info.role === "assistant");
    if (carrier === "newest" || carrier === "newest-then-frozen") return answers.at(-1);
    if (carrier === "served" || carrier === "text") return answers.at(-2);
    if (carrier === "covered") return answers[1];
    if (carrier === "frozen-answer") return answers.find((m) => textOf(m) === frozenText);
    if (carrier === "frozen-person") {
        return messages.find((m) => m.info.role === "user" && textOf(m).startsWith(frozenText));
    }
    const id = await stack.ownMessage(session, "");
    return (await stack.messages(session)).find((message) => message.info.id === id);
}

/**
 * Row 3 and row 5: with Eidnara on and a stored summary, one part by `carrier`, then a pass,
 * a restart of OpenCode and of the daemon, and a second pass, each beside a control session.
 */
async function carrierRow(stack: Stack, carrier: Carrier): Promise<Record<string, unknown>> {
    const test = await stack.createSession();
    const control = await stack.createSession();
    const pressureTurns = await driveToSummary(stack, test);
    await driveToSummary(stack, control, pressureTurns);
    const frozen =
        carrier === "frozen-answer"
            ? await freeze(stack, test, control, /§(\d+)§ (reply to calm turn \d+)/g, 1)
            : carrier === "frozen-person"
              ? await freeze(stack, test, control, /§(\d+)§ (calm turn \d+:)/g, 2)
              : undefined;
    const lastRequest = stack.main(test).at(-1);
    const ready = {
        pressureTurns,
        summary: { test: summaryOf(lastRequest), control: summaryOf(stack.main(control).at(-1)) },
        requestAgainstControl: compare(lastRequest, stack.main(control).at(-1)),
        passLines: { test: passLines(stack, test), control: passLines(stack, control) },
        daemon: { test: await daemonView(stack, test), control: await daemonView(stack, control) },
    };
    const before = await total(stack, test);
    const message = await carrierMessage(stack, test, carrier, frozen?.text ?? "");
    if (!message) throw new Error(`no message for the carrier ${carrier}`);
    const patch =
        carrier === "text"
            ? await stack.patchPart(test, message.info.id, {
                  type: "text",
                  text: "a line written into the transcript",
              })
            : await stack.patchFigure(test, message.info.id);
    const after = await total(stack, test);
    const firstPass = await nextPass(
        stack,
        test,
        control,
        `pass behind the part: ${ballastProse(100)}`,
    );
    // The other order: the part is there first, and a frozen unit comes onto its message later.
    const frozenLater =
        carrier === "newest-then-frozen"
            ? await freeze(stack, test, control, /§(\d+)§ (reply to calm turn \d+)/g, 1)
            : undefined;
    await stack.restartBoth();
    const afterRestart = await total(stack, test);
    const secondPass = await nextPass(
        stack,
        test,
        control,
        `pass behind the restart: ${ballastProse(100)}`,
    );
    // Where the daemon refused the passes: take the part away again and look at one more pass.
    let repair: Record<string, unknown> | undefined;
    if (carrier === "frozen-answer" || carrier === "frozen-person") {
        const removed = await stack.api(
            "DELETE",
            `/session/${test}/message/${message.info.id}/part/${patch.part}`,
        );
        repair = {
            deleteStatus: removed.status,
            total: await total(stack, test),
            passBehindTheRemoval: await nextPass(
                stack,
                test,
                control,
                `pass behind the removal: ${ballastProse(100)}`,
            ),
        };
    }
    return {
        carrier,
        ready,
        frozen,
        frozenBehindThePart: frozenLater,
        partOn: {
            role: message.info.role,
            // Whether the last request before the part served that message's own text.
            textServed:
                lastRequest !== undefined &&
                textOf(message) !== "" &&
                stable(messagesOf(lastRequest)).includes(textOf(message)),
            // For the carrier frozen behind the part: whether the drop took the message that carries it.
            frozenLater: frozenLater ? frozenLater.text === textOf(message) : undefined,
        },
        patchStatus: patch.status,
        total: {
            before,
            after,
            riseIsTheFigure: same(minus(after.store, before.store), FIGURE_TOTALS),
            afterRestartOfOpenCodeAndDaemon: afterRestart,
        },
        passBehindThePart: firstPass,
        passBehindTheRestart: secondPass,
        repair,
    };
}

/** Each Eidnara row has a stack of its own, so that no row's restart or refusal reaches another. */
async function eidnaraRow(carrier: Carrier): Promise<Record<string, unknown>> {
    const stack = new Stack("eidnara", EIDNARA_CONTEXT, EIDNARA_CONFIG);
    await stack.start();
    track(stack);
    try {
        await stack.host?.backendSuccess();
        return await carrierRow(stack, carrier);
    } finally {
        await stack.stop();
    }
}

const EIDNARA_ROWS: Array<[string, string, Carrier]> = [
    ["eidnara", "row3", "newest"],
    ["served", "row3OnServedAnswer", "served"],
    ["sensitivity", "sensitivityTextPart", "text"],
    ["frozen", "row3OnFrozenAnswer", "frozen-answer"],
    ["frozen", "row3FrozenBehindThePart", "newest-then-frozen"],
    ["carriers", "row5PersonMessage", "frozen-person"],
    ["covered", "row5CoveredAnswer", "covered"],
    ["carriers", "row5OwnMessage", "own-message"],
];

async function eidnaraRows(): Promise<Record<string, unknown>> {
    const out: Record<string, unknown> = {};
    for (const [row, name, carrier] of EIDNARA_ROWS) {
        if (ROWS.has(row)) out[name] = await eidnaraRow(carrier);
    }
    return out;
}

await main();
process.exit(0);
