// Seat h203 (outside, explore, system): one daemon driven through the work of seven compressed days.
// Bun 1.3.14. Run from packages/e2e-tests of the checkout with the environment of env.sh and H203_ROOT set.
// It changes no code of the product: real Pi (RPC mode) and real `opencode serve` with the installed plugins,
// the daemon that the first harness starts from the installed payload, and a scripted Bedrock peer of the repository
// (packages/e2e-tests/src/bedrock-peer) behind the repository's TLS front as the only model.
import { Database } from "bun:sqlite";
import { spawnSync } from "node:child_process";
import {
    appendFileSync,
    existsSync,
    lstatSync,
    mkdirSync,
    readdirSync,
    readFileSync,
    readlinkSync,
    statSync,
    writeFileSync,
} from "node:fs";
import { join } from "node:path";

const SRC = "/data/tsw/checkout";
const E2E = `${SRC}/packages/e2e-tests/src`;
const { BedrockPeer } = await import(`${E2E}/bedrock-peer/server.ts`);
const { startTlsFront } = await import(`${E2E}/bedrock-peer/tls-front.ts`);
const { AWS_ENV, CREDENTIALS, MODEL, MODEL_REF } = await import(`${E2E}/bedrock-peer/scenario.ts`);
const { encodeEvent } = await import(`${E2E}/bedrock-peer/eventstream.ts`);
const { ensurePiInstall, piClosureEntrypoint } = await import(`${E2E}/bedrock-peer/harness-runtime.ts`);
const { spawnOpencode } = await import(`${E2E}/opencode-runner/spawn.ts`);
const { PiRpcClient } = await import(`${E2E}/pi-runner/rpc-client.ts`);
const { dialDaemon } = await import(`${E2E}/rust-runner/dial.ts`);
const { connectionFilePath } = await import(
    `${SRC}/packages/opencode-plugin/src/shared/host-lifecycle/paths.ts`
);
const { createOpencodeClient } = await import(
    `${SRC}/packages/e2e-tests/node_modules/@opencode-ai/sdk/dist/index.js`
);

const need = (name: string): string => {
    const value = process.env[name];
    if (!value) throw new Error(`${name} is not set`);
    return value;
};
const W = need("H203_ROOT");
const INST = process.env.H203_INST ?? "/data/tsw/tmp/h203.7HmyZL/inst";
const DAYS = Number(process.env.H203_DAYS ?? "7");
const TURNS = Number(process.env.H203_TURNS ?? "60");
const PROBE = Number(process.env.H203_PROBE ?? "100");
/** Sessions of one day by project and harness: 20 in all. */
const PLAN: Record<string, { pi: number; oc: number }> = JSON.parse(
    process.env.H203_PLAN ?? '{"p1":{"pi":4,"oc":3},"p2":{"pi":3,"oc":4},"p3":{"pi":3,"oc":3}}',
);
const WINDOW = 30_000;
const TURN_MS = 300_000;
const OUT = join(W, "out");
const DATA = join(W, "d");
const pkg = (name: string): string => join(INST, "node_modules/@eidnara", name);
for (const dir of [OUT, DATA, join(W, "oc/config"), join(W, "oc/cache"), join(W, "logs")])
    mkdirSync(dir, { recursive: true });
const note = (text: string): void => {
    const line = `${new Date().toISOString()} ${text}`;
    console.log(line);
    appendFileSync(join(OUT, "driver.log"), `${line}\n`);
};
const record = (file: string, row: Record<string, unknown>): void =>
    appendFileSync(join(OUT, file), `${JSON.stringify(row)}\n`);

const EIDNARA_CONFIG = {
    execute_threshold_percentage: 25,
    protected_tags: 1,
    history_summarizer: { model: MODEL_REF },
    memory: {
        enabled: true,
        auto_capture: true,
        auto_search: { enabled: false },
        git_commit_indexing: { enabled: false },
    },
    ...JSON.parse(process.env.H203_CONFIG_EXTRA ?? "{}"),
};

// ---- the scripted model -------------------------------------------------------------------------------------------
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
const calls: Record<string, number> = {};
let answers = 0;
const RULE = /Remember this rule: ([^.\n]+\.)/g;
peer.says = (caller: string, request: { system: string; messages: string; lastUser: string }) => {
    calls[caller] = (calls[caller] ?? 0) + 1;
    if (caller === "conversation") {
        if (request.system.includes("You are a title generator")) return "A day of the week";
        peer.conversationInputTokens = Math.ceil(
            Buffer.byteLength(request.system + request.messages) / 4,
        );
        answers += 1;
        return `Noted, entry ${answers}. ${filler(answers * 7 + 3, 260)}`;
    }
    if (caller === "memory_capture") {
        let messages: { id: string; role: string; text: string }[] = [];
        let existing: { content: string; user_statement?: boolean }[] = [];
        try {
            const parsed = JSON.parse(request.lastUser.slice(request.lastUser.indexOf("{")));
            if (Array.isArray(parsed.messages)) messages = parsed.messages;
            if (Array.isArray(parsed.existing_memories)) existing = parsed.existing_memories;
        } catch {
            messages = [];
        }
        return JSON.stringify({
            version: 1,
            decisions: messages.map((source) => ({
                message_id: source.id,
                memories:
                    source.role !== "user"
                        ? []
                        : [...source.text.matchAll(RULE)]
                              .map((match) => match[1] as string)
                              .filter((quote) => !existing.some((e) => e.content.includes(quote)))
                              .map((quote) => ({
                                  category: "PROJECT_RULES",
                                  content: quote,
                                  quote,
                                  speaker: "user",
                              })),
            })),
        });
    }
    return undefined;
};
peer.holds = () => {
    // The peer keeps every request; the driver's own memory must not grow with the week.
    if (peer.requests.length > 64) peer.requests.length = 0;
    return undefined;
};
// Where a typed message asks for it in these words, the scripted model calls the product's own search tool
// (the hook of seat h185's proxy), and the time from that answer to the request with the tool's result is written down.
const handle = peer.handle.bind(peer);
let toolCalls = 0;
const toolAsked = new Map<string, number>();
const toolMs: number[] = [];
peer.handle = (transport: string, received: { body: Buffer }) => {
    const out = handle(transport, received);
    try {
        const body = JSON.parse(received.body.toString("utf8"));
        const last = (body.messages ?? []).at(-1) ?? {};
        const blocks: { text?: string; toolResult?: { toolUseId?: string } }[] = last.content ?? [];
        const results = blocks.filter((block) => block.toolResult !== undefined);
        for (const { toolResult } of results) {
            const asked = toolAsked.get(toolResult?.toolUseId ?? "");
            if (asked !== undefined) {
                toolMs.push(performance.now() - asked);
                toolAsked.delete(toolResult?.toolUseId ?? "");
            }
        }
        const text = blocks.map((block) => block.text ?? "").join("\n");
        const search = /Search your memory for: ([^\n.]+)/.exec(text);
        if (
            search &&
            results.length === 0 &&
            last.role === "user" &&
            out.capture.caller === "conversation" &&
            out.reply.status === 200
        ) {
            toolCalls += 1;
            const toolUseId = `tooluse_h203_${toolCalls}`;
            toolAsked.set(toolUseId, performance.now());
            out.reply = {
                status: 200,
                headers: { "content-type": "application/vnd.amazon.eventstream" },
                body: Buffer.concat([
                    encodeEvent("messageStart", { role: "assistant" }),
                    encodeEvent("contentBlockStart", {
                        contentBlockIndex: 0,
                        start: { toolUse: { toolUseId, name: "eidnara_search" } },
                    }),
                    encodeEvent("contentBlockDelta", {
                        contentBlockIndex: 0,
                        delta: {
                            toolUse: { input: JSON.stringify({ query: (search[1] as string).trim() }) },
                        },
                    }),
                    encodeEvent("contentBlockStop", { contentBlockIndex: 0 }),
                    encodeEvent("messageStop", { stopReason: "tool_use" }),
                    encodeEvent("metadata", {
                        usage: { inputTokens: 3000, outputTokens: 10, totalTokens: 3010 },
                        metrics: { latencyMs: 1 },
                    }),
                ]),
            };
        }
    } catch {
        // a body that is no JSON was answered by the peer already
    }
    return out;
};

// ---- made-up text -------------------------------------------------------------------------------------------------
const WORDS = (
    "tide gauge pier buoy ledger hatch winch quay mooring fender ballast keel davit bollard sluice " +
    "tally cask spar rigging lantern beacon shoal ferry skiff barge crane hoist pallet manifest berth"
).split(" ");
function filler(seed: number, bytes: number): string {
    let state = (seed * 2654435761) >>> 0;
    let text = "";
    while (text.length < bytes) {
        state = (state * 1664525 + 1013904223) >>> 0;
        text += `${WORDS[state % WORDS.length]} ${(state >>> 8) % 997} `;
    }
    return text.slice(0, bytes).trim();
}
let rules = 0;
/** The typed text of one turn. Turn 5 of every session and turn 25 of every second one state a rule: 30 a day. */
function typed(day: number, tag: string, index: number, turn: number): string {
    const head = `Day ${day} session ${tag} turn ${turn}: log the readings. ${filler(day * 100003 + index * 1009 + turn, 380)}`;
    if (process.env.H203_RULES !== "0" && (turn === 5 || (turn === 25 && index % 2 === 0))) {
        rules += 1;
        const id = `${day}x${tag.replace(/[^a-z0-9]/g, "")}x${turn}`;
        return `${head}\nRemember this rule: Stamp every ${WORDS[rules % WORDS.length]} sheet of batch ${id} with the mark zq${id}.`;
    }
    if (turn === 40) return `Search your memory for: ${WORDS[(day + index) % WORDS.length]} sheet`;
    return head;
}

// ---- the harnesses --------------------------------------------------------------------------------------------------
const piCommand: string = piClosureEntrypoint(ensurePiInstall());
const projects = Object.keys(PLAN);
const projectDir = (project: string): string => join(W, project);
for (const project of projects) {
    mkdirSync(projectDir(project), { recursive: true });
    if (!existsSync(join(projectDir(project), ".git"))) {
        spawnSync("git", ["init", "-q"], { cwd: projectDir(project) });
        writeFileSync(join(projectDir(project), "README.md"), `# ${project}\nA made-up harbour ledger.\n`);
    }
}
const PI_LOG = join(W, "logs/plugin-pi.log");
const OC_LOG = join(W, "logs/plugin-oc.log");
/** Each project's Pi has a home of its own, so two Pi starts never write one settings file at once. */
function piEnv(project: string) {
    const baseDir = join(W, `pi-${project}`);
    const env = {
        baseDir,
        configDir: join(baseDir, "config"),
        dataDir: DATA,
        cacheDir: join(baseDir, "cache"),
        workdir: projectDir(project),
        agentDir: join(baseDir, ".pi/agent"),
        pluginDir: pkg("pi"),
    };
    for (const dir of [env.configDir, env.cacheDir, env.agentDir]) mkdirSync(dir, { recursive: true });
    return env;
}
interface Session {
    id: string;
    prompt(text: string): Promise<void>;
    /** Deletes the session where the harness can (OpenCode). */
    remove(): Promise<void>;
    command(name: string, args: string): Promise<string>;
    quit(): Promise<void>;
}
async function openPi(project: string): Promise<Session> {
    const rpc = new PiRpcClient({
        mockProviderURL: "",
        env: piEnv(project),
        command: piCommand,
        modelContextLimit: WINDOW,
        bedrock: { model: MODEL, env: PROXY_ENV },
        eidnaraConfig: EIDNARA_CONFIG,
        extraEnv: { EIDNARA_LOG_PATH: PI_LOG },
    });
    await rpc.start();
    const { data } = await rpc.sendCommand("get_state", {}, { timeoutMs: TURN_MS });
    const id = String((data as { sessionId?: string } | undefined)?.sessionId ?? "");
    if (!id) {
        await rpc.shutdown();
        throw new Error(`Pi opened no session\n${rpc.getStderr().slice(-2000)}`);
    }
    return {
        id,
        async prompt(text) {
            const end = rpc.waitForEvent(({ type }: { type: string }) => type === "agent_end", {
                timeoutMs: TURN_MS,
                label: "agent_end",
            });
            const [response] = await Promise.all([
                rpc.sendCommand("prompt", { message: text }, { timeoutMs: TURN_MS }),
                end,
            ]);
            if (!response.success) throw new Error(`Pi took no prompt: ${response.error}`);
        },
        remove: async () => undefined,
        command: async () => "",
        quit: () => rpc.shutdown(30_000),
    };
}
let ocConfigsWritten = false;
/** OpenCode migrates its own database at a start, and two starts in one instant find it locked: one start at a time. */
let ocStarts: Promise<unknown> = Promise.resolve();
function oneStartAtATime<T>(start: () => Promise<T>): Promise<T> {
    const next = ocStarts.then(start, start);
    ocStarts = next.catch(() => undefined);
    return next;
}
async function openOc(project: string): Promise<Session> {
    const env = {
        configDir: join(W, "oc/config"),
        dataDir: DATA,
        cacheDir: join(W, "oc/cache"),
        workdir: projectDir(project),
    };
    const keepsConfigs = ocConfigsWritten;
    ocConfigsWritten = true;
    const spawnOnce = () =>
        spawnOpencode({
            mockProviderURL: "",
            existingEnv: env,
            keepsConfigs,
            provisionHost: false,
            pluginEntry: pkg("opencode"),
            modelContextLimit: WINDOW,
            bedrock: { region: CREDENTIALS.region, model: MODEL },
            eidnaraConfig: EIDNARA_CONFIG,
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
    return {
        id,
        async prompt(text) {
            const { error } = await client.session.prompt({
                path: { id },
                query,
                body: {
                    model: { providerID: "amazon-bedrock", modelID: MODEL },
                    parts: [{ type: "text", text }],
                },
            });
            if (error) throw new Error(`OpenCode took no prompt: ${JSON.stringify(error)}`);
        },
        async remove() {
            await client.session.delete({ path: { id }, query });
        },
        async command(name, args) {
            const { error } = await client.session.command({
                path: { id },
                query,
                body: { command: name, arguments: args, model: MODEL_REF },
            });
            return typeof error === "string" ? error : JSON.stringify(error ?? null);
        },
        async quit() {
            const end = Date.now() + 5_000;
            const before = existsSync(OC_LOG) ? statSync(OC_LOG).size : 0;
            void client.instance.dispose({ query }).catch(() => undefined);
            const disposed = (): boolean =>
                existsSync(OC_LOG) &&
                readFileSync(OC_LOG).subarray(before).includes("last instance disposed");
            while (Date.now() < end && !disposed()) await Bun.sleep(50);
            await opencode.kill();
        },
    };
}

// ---- what is recorded at a simulated day's end ----------------------------------------------------------------------
const numberOf = (text: string, key: string): number =>
    Number(new RegExp(`^${key}:\\s+(\\d+)`, "m").exec(text)?.[1] ?? "-1");
/** Every process of this user whose command line names the installed launcher and this data root's daemon. */
function daemonPids(): number[] {
    const found: number[] = [];
    for (const name of readdirSync("/proc")) {
        if (!/^\d+$/.test(name)) continue;
        try {
            const cmdline = readFileSync(`/proc/${name}/cmdline`, "utf8");
            if (!cmdline.includes("eidnara-host")) continue;
            const exe = readlinkSync(`/proc/${name}/exe`);
            if (exe.startsWith(DATA)) found.push(Number(name));
        } catch {
            // a process that ended, or another user's
        }
    }
    return found;
}
function processOf(pid: number): Record<string, unknown> {
    const status = readFileSync(`/proc/${pid}/status`, "utf8");
    const kinds: Record<string, number> = {};
    let fds = 0;
    for (const fd of readdirSync(`/proc/${pid}/fd`)) {
        fds += 1;
        let target = "?";
        try {
            target = readlinkSync(`/proc/${pid}/fd/${fd}`);
        } catch {
            target = "gone";
        }
        const kind = target.startsWith("/")
            ? target.replace(DATA, "<data>").replace(/[0-9a-f]{16,}/g, "<hex>")
            : target.replace(/\[\d+\]|:\d+$/g, "");
        kinds[kind] = (kinds[kind] ?? 0) + 1;
    }
    const children: string[] = [];
    for (const name of readdirSync("/proc")) {
        if (!/^\d+$/.test(name)) continue;
        try {
            const other = readFileSync(`/proc/${name}/status`, "utf8");
            if (numberOf(other, "PPid") === pid)
                children.push(readFileSync(`/proc/${name}/cmdline`, "utf8").split("\0").slice(0, 3).join(" ").slice(0, 120));
        } catch {
            // ended meanwhile
        }
    }
    return {
        pid,
        cmdline: readFileSync(`/proc/${pid}/cmdline`, "utf8").split("\0").join(" ").slice(0, 300),
        rss_kb: numberOf(status, "VmRSS"),
        rss_anon_kb: numberOf(status, "RssAnon"),
        rss_file_kb: numberOf(status, "RssFile"),
        rss_shmem_kb: numberOf(status, "RssShmem"),
        hwm_kb: numberOf(status, "VmHWM"),
        vsize_kb: numberOf(status, "VmSize"),
        threads: numberOf(status, "Threads"),
        fds,
        fd_kinds: kinds,
        children,
    };
}
/** Each file under `root` with its size; a directory of more than 400 entries is one row with its count and sum. */
function filesOf(root: string): { path: string; bytes: number; files?: number }[] {
    const rows: { path: string; bytes: number; files?: number }[] = [];
    const sum = (dir: string): { bytes: number; files: number } => {
        let bytes = 0;
        let files = 0;
        for (const entry of readdirSync(dir, { withFileTypes: true })) {
            const path = join(dir, entry.name);
            if (entry.isDirectory()) {
                const below = sum(path);
                bytes += below.bytes;
                files += below.files;
            } else if (entry.isFile()) {
                bytes += lstatSync(path).size;
                files += 1;
            }
        }
        return { bytes, files };
    };
    const walk = (dir: string): void => {
        let entries: import("node:fs").Dirent[];
        try {
            entries = readdirSync(dir, { withFileTypes: true });
        } catch {
            return;
        }
        if (entries.length > 400) {
            rows.push({ path: `${dir.slice(root.length + 1)}/**`, ...sum(dir) });
            return;
        }
        for (const entry of entries) {
            const path = join(dir, entry.name);
            try {
                if (entry.isDirectory()) walk(path);
                else if (entry.isFile()) rows.push({ path: path.slice(root.length + 1), bytes: lstatSync(path).size });
                else rows.push({ path: `${path.slice(root.length + 1)} (${entry.isSymbolicLink() ? "link" : "other"})`, bytes: 0 });
            } catch {
                // gone meanwhile
            }
        }
    };
    walk(root);
    return rows;
}
/** The rows of every table of every SQLite file under the data root, read through a connection that writes nothing. */
function tablesOf(files: { path: string }[]): Record<string, Record<string, number>> {
    const out: Record<string, Record<string, number>> = {};
    for (const { path } of files) {
        if (!/\.(db|sqlite|sqlite3)$/.test(path)) continue;
        const full = join(DATA, path);
        try {
            const db = new Database(full, { readonly: true });
            try {
                db.run("PRAGMA busy_timeout = 5000");
                const counts: Record<string, number> = {};
                const names = db
                    .query<{ name: string }, []>("SELECT name FROM sqlite_master WHERE type = 'table' ORDER BY name")
                    .all();
                for (const { name } of names) {
                    try {
                        const row = db.query<{ n: number }, []>(`SELECT count(*) AS n FROM "${name}"`).get();
                        counts[name] = row?.n ?? -1;
                    } catch {
                        counts[name] = -1;
                    }
                }
                for (const pragma of ["page_count", "freelist_count", "page_size"]) {
                    const row = db.query<Record<string, number>, []>(`PRAGMA ${pragma}`).get();
                    counts[`(pragma ${pragma})`] = Number(Object.values(row ?? {})[0] ?? -1);
                }
                out[path] = counts;
            } finally {
                db.close();
            }
        } catch (error) {
            out[path] = { "(unreadable)": -1 };
            note(`table read of ${path} failed: ${String(error).slice(0, 200)}`);
        }
    }
    return out;
}
const quantiles = (values: number[]): { n: number; median: number; p99: number; max: number } => {
    const sorted = [...values].sort((a, b) => a - b);
    const at = (q: number): number => sorted[Math.min(sorted.length - 1, Math.ceil(q * sorted.length) - 1)] ?? -1;
    const round = (value: number): number => Math.round(value * 1000) / 1000;
    return { n: sorted.length, median: round(at(0.5)), p99: round(at(0.99)), max: round(sorted.at(-1) ?? -1) };
};

const CONNECTION = connectionFilePath(DATA);
/** `n` requests of each kind over one route of the daemon's context module, as the plugins' tools send them. */
async function direct(project: string, n: number): Promise<Record<string, unknown>> {
    const identity = { project_root: projectDir(project), harness: "opencode", session: "h203-probe" };
    const out: Record<string, unknown> = {};
    const t0 = performance.now();
    const client = await dialDaemon({ connectionFile: CONNECTION, identity, targetKind: "tool_provider" });
    try {
        const route = await client.routeOpen({ kind: "tool_provider", module_id: "context" }, identity);
        out.dial_and_route_ms = Math.round((performance.now() - t0) * 1000) / 1000;
        const time = async (label: string, body: Record<string, unknown>): Promise<void> => {
            const ms: number[] = [];
            let last: unknown;
            try {
                for (let i = 0; i < n; i += 1) {
                    const t = performance.now();
                    last = await client.request(route, { ...body, session_id: identity.session });
                    ms.push(performance.now() - t);
                }
                const text = JSON.stringify(last ?? null);
                const rows = (last as { rows?: unknown[] } | null)?.rows;
                out[label] = {
                    ...quantiles(ms),
                    first_ms: Math.round((ms[0] ?? -1) * 1000) / 1000,
                    answer_bytes: text.length,
                    ...(Array.isArray(rows) ? { rows: rows.length } : {}),
                    answer_head: text.slice(0, 160),
                };
            } catch (error) {
                out[label] = { error: String(error).slice(0, 300), done: ms.length };
            }
        };
        const root = identity.project_root;
        await time("status", { method: "session.status" });
        await time("list", { method: "kernel.read", project_root: root, surface: "explicit_search", as_of: null, gated: false });
        await time("search_scan", { method: "kernel.read", project_root: root, surface: "explicit_search", as_of: null, gated: true });
        // The whole answer of one status, for the counters it carries.
        out.status_answer = await client.request(route, { method: "session.status", session_id: identity.session });
        await client.closeRoute(route).catch(() => undefined);
    } finally {
        await client.closeAsync().catch(() => undefined);
    }
    return out;
}
function waiting(): number {
    const path = join(DATA, "eidnara/context/store.db");
    if (!existsSync(path)) return -1;
    try {
        const db = new Database(path, { readonly: true });
        try {
            db.run("PRAGMA busy_timeout = 5000");
            const row = db
                .query<{ n: number }, []>(
                    "SELECT count(*) AS n FROM memory_capture_jobs WHERE commit_seq IS NULL AND abandoned_at_ms IS NULL",
                )
                .get();
            return row?.n ?? -1;
        } finally {
            db.close();
        }
    } catch {
        return -2;
    }
}
const sizeOf = (path: string): number => (existsSync(path) ? statSync(path).size : 0);
async function runSession(
    kind: "pi" | "oc",
    project: string,
    day: number,
    index: number,
    turns: number,
    remove: boolean,
    text: (turn: number) => string,
): Promise<{ ms: number[]; id: string }> {
    const tag = `${project}${kind}${index}`;
    const t0 = performance.now();
    const ms: number[] = [];
    let id = "";
    let failed = "";
    let session: Session | undefined;
    try {
        session = await (kind === "pi" ? openPi(project) : openOc(project));
        id = session.id;
        const opened = performance.now() - t0;
        for (let turn = 1; turn <= turns; turn += 1) {
            const t = performance.now();
            await session.prompt(text(turn));
            ms.push(performance.now() - t);
            if (kind === "oc" && turn === 50)
                await session.command("eidnara-memory-mark", "list").catch(() => undefined);
        }
        if (remove) await session.remove();
        record("sessions.jsonl", { day, kind, project, index, tag, id, opened_ms: Math.round(opened), turns: ms.length, turn_ms: quantiles(ms), first_turn_ms: Math.round(ms[0] ?? -1), removed: remove });
    } catch (error) {
        failed = String(error).slice(0, 600);
        note(`session ${tag} of day ${day} failed at turn ${ms.length + 1}: ${failed}`);
        record("sessions.jsonl", { day, kind, project, index, tag, id, turns: ms.length, failed });
    } finally {
        await session?.quit().catch((error: unknown) => note(`quit of ${tag}: ${String(error).slice(0, 200)}`));
    }
    return { ms, id };
}
const DAEMON_LOG = join(DATA, ".eidnara-coordination/eidnara.log");
/** The daemon's own timing lines of one session's passes, from `offset` of its log on: `total` and `handler_total` in ms. */
function passTimings(offset: number, session: string): Record<string, unknown> {
    if (!existsSync(DAEMON_LOG)) return { n: 0 };
    const text = readFileSync(DAEMON_LOG).subarray(offset).toString("utf8");
    const total: number[] = [];
    const handler: number[] = [];
    for (const line of text.split("\n")) {
        if (!line.includes(`eidnara-pass-timing session=${session} `)) continue;
        const t = / total=([0-9.]+)/.exec(line);
        const h = / handler_total=([0-9.]+)/.exec(line);
        if (t) total.push(Number(t[1]));
        if (h) handler.push(Number(h[1]));
    }
    return { total_ms: quantiles(total), handler_total_ms: quantiles(handler) };
}
async function dayEnd(day: number, label: string): Promise<void> {
    const t0 = performance.now();
    const pids = daemonPids();
    const processes = pids.map((pid) => {
        try {
            return processOf(pid);
        } catch (error) {
            return { pid, error: String(error) };
        }
    });
    const files = filesOf(DATA);
    const tables = tablesOf(files);
    const tmp = filesOf(process.env.TMPDIR ?? "/nonexistent");
    const row: Record<string, unknown> = {
        day,
        label,
        at: new Date().toISOString(),
        processes,
        files,
        tables,
        tmp: { files: tmp.length, bytes: tmp.reduce((sum, file) => sum + file.bytes, 0) },
        logs: { plugin_pi: sizeOf(PI_LOG), plugin_oc: sizeOf(OC_LOG) },
        waiting: waiting(),
        calls: { ...calls },
        tool_search_ms: quantiles(toolMs),
        rules_typed: rules,
    };
    for (const key of Object.keys(calls)) delete calls[key];
    toolMs.length = 0;
    try {
        row.direct = await direct("p1", PROBE);
    } catch (error) {
        row.direct = { error: String(error).slice(0, 300) };
    }
    if (PROBE > 0) {
        // Two sessions of the probe's own in Pi, project p1: plain turns for the time of a pass, then turns that search.
        const offset = sizeOf(DAEMON_LOG);
        const plain = await runSession("pi", "p1", day, 900 + day, PROBE, false, (turn) => `Probe turn ${turn} of day ${day}: note the tide at pier ${turn}.`);
        row.probe_pi_turn_ms = quantiles(plain.ms);
        row.probe_pi_first_turn_ms = Math.round(plain.ms[0] ?? -1);
        row.probe_pass = passTimings(offset, plain.id);
        toolMs.length = 0;
        const searching = await runSession("pi", "p1", day, 950 + day, PROBE, false, (turn) => `Search your memory for: ${WORDS[turn % WORDS.length]} sheet`);
        row.probe_search_turn_ms = quantiles(searching.ms);
        row.probe_search_tool_ms = quantiles(toolMs);
        toolMs.length = 0;
    }
    row.measure_ms = Math.round(performance.now() - t0);
    record("days.jsonl", row);
    const main = processes.find((p) => String((p as { cmdline?: string }).cmdline ?? "").includes("serve")) ?? processes[0];
    note(`day ${day} (${label}) recorded: pids ${pids.join(",")} rss ${(main as { rss_kb?: number })?.rss_kb} kB fds ${(main as { fds?: number })?.fds} threads ${(main as { threads?: number })?.threads} waiting ${row.waiting}`);
}

// ---- the week ---------------------------------------------------------------------------------------------------------
const cliEnv = (): Record<string, string> => ({
    PATH: process.env.PATH ?? "",
    HOME: process.env.HOME ?? "",
    TMPDIR: process.env.TMPDIR ?? "/tmp",
    XDG_DATA_HOME: DATA,
    XDG_CONFIG_HOME: join(W, "oc/config"),
    ...PROXY_ENV,
});
function cli(...args: string[]): { status: number | null; said: string; ms: number } {
    const t = performance.now();
    const ran = spawnSync("node", [join(pkg("cli"), "dist/index.js"), ...args], {
        encoding: "utf8",
        timeout: 300_000,
        env: cliEnv(),
    });
    return { status: ran.status, said: `${ran.stdout}${ran.stderr}`.trim().slice(0, 1500), ms: Math.round(performance.now() - t) };
}
async function serving(timeoutMs: number): Promise<number> {
    const t = performance.now();
    const identity = { project_root: projectDir("p1"), harness: "opencode", session: "h203-probe" };
    for (;;) {
        if (existsSync(CONNECTION)) {
            try {
                const client = await dialDaemon({ connectionFile: CONNECTION, identity, targetKind: "tool_provider" });
                try {
                    const route = await client.routeOpen({ kind: "tool_provider", module_id: "context" }, identity);
                    await client.request(route, { method: "session.status", session_id: identity.session });
                    await client.closeRoute(route).catch(() => undefined);
                    return Math.round(performance.now() - t);
                } finally {
                    await client.closeAsync().catch(() => undefined);
                }
            } catch {
                // not serving yet
            }
        }
        if (performance.now() - t > timeoutMs) throw new Error("the daemon did not serve in time");
        await Bun.sleep(100);
    }
}
/** One harness's first message starts the daemon; answers how long until the daemon serves a status. */
async function startByFirstMessage(label: string): Promise<Record<string, unknown>> {
    const t = performance.now();
    const session = await openOc("p1");
    const opened = Math.round(performance.now() - t);
    const t1 = performance.now();
    await session.prompt("Good morning.");
    const first = Math.round(performance.now() - t1);
    const served = await serving(300_000);
    const t2 = performance.now();
    await session.prompt("Good morning again: note the tide.");
    const second = Math.round(performance.now() - t2);
    await session.quit().catch(() => undefined);
    const row = { label, opened_ms: opened, first_prompt_ms: first, serving_after_first_prompt_ms: served, second_prompt_ms: second, total_ms: Math.round(performance.now() - t) };
    record("starts.jsonl", row);
    note(`${label}: ${JSON.stringify(row)}`);
    return row;
}
const stream = async (project: string, kind: "pi" | "oc", count: number, day: number): Promise<void> => {
    for (let index = 0; index < count; index += 1) {
        // The first two OpenCode sessions of project p2 are deleted at their end: two deleted sessions a day.
        const remove = kind === "oc" && project === "p2" && index < 2;
        const tag = `${project}${kind}${index}`;
        await runSession(kind, project, day, index, TURNS, remove, (turn) => typed(day, tag, index, turn));
    }
};
try {
    note(`root ${W}; install ${INST}; days ${DAYS}; turns ${TURNS}; plan ${JSON.stringify(PLAN)}; front ${front.env.HTTPS_PROXY}`);
    await startByFirstMessage("first start");
    await dayEnd(0, "behind the first start");
    for (let day = 1; day <= DAYS; day += 1) {
        const t = performance.now();
        await Promise.all(
            projects.flatMap((project) => [
                stream(project, "pi", PLAN[project]?.pi ?? 0, day),
                stream(project, "oc", PLAN[project]?.oc ?? 0, day),
            ]),
        );
        const worked = Math.round(performance.now() - t);
        // What waits for capture is read by an open session; a short wait lets the last submits land.
        for (let i = 0; i < 20 && waiting() > 0; i += 1) await Bun.sleep(500);
        note(`day ${day}: sessions done in ${worked} ms`);
        await dayEnd(day, `end of day ${day}`);
    }
    if (process.env.H203_RESTART !== "0") {
        const stopped = cli("daemon", "stop");
        note(`daemon stop: exit ${stopped.status} in ${stopped.ms} ms: ${stopped.said.slice(0, 300)}`);
        record("starts.jsonl", { label: "stop behind the week", ...stopped });
        await startByFirstMessage("start behind the week");
        await dayEnd(DAYS + 1, "behind the restart");
    }
} catch (error) {
    note(`the week ended early: ${String((error as Error)?.stack ?? error).slice(0, 2000)}`);
    process.exitCode = 1;
} finally {
    if (process.env.H203_KEEP_DAEMON !== "1") {
        const stopped = cli("daemon", "stop");
        note(`last daemon stop: exit ${stopped.status} in ${stopped.ms} ms: ${stopped.said.slice(0, 300)}`);
    }
    await front.stop().catch(() => undefined);
    await peer.stop().catch(() => undefined);
    note("driver done");
}
process.exit(process.exitCode ?? 0);
