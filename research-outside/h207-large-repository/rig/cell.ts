// Seat h207 (outside, explore, system): one cell of the bet "a repository that is large".
// Bun 1.3.14. Run from packages/e2e-tests of the checkout with the environment of env.sh, by run-cell.sh.
// It changes no code of the product: real Pi (RPC mode) or real `opencode serve` with the installed plugins, the
// daemon that the harness starts from the installed payload, and a scripted model of the seat's own behind the
// repository's Bedrock peer and TLS front (packages/e2e-tests/src/bedrock-peer), as seat h203's driver had them.
//   H207_ROOT     the cell's root (its data root is ROOT/d, 84 bytes or fewer)
//   H207_REPO     r100 | r10k | r100k | r100kd (a template under H207_TPL, made by mkrepos.ts)
//   H207_HARNESS  pi | oc
//   H207_SET      default | all | none (none: the harness alone, no plugin)
//   H207_IDLE_S   seconds of the idle window (600)
import { Database } from "bun:sqlite";
import { spawnSync } from "node:child_process";
import {
    appendFileSync,
    existsSync,
    mkdirSync,
    readdirSync,
    readFileSync,
    readlinkSync,
    lstatSync,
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
const { createOpencodeClient } = await import(
    `${SRC}/packages/e2e-tests/node_modules/@opencode-ai/sdk/dist/index.js`
);

const need = (name: string): string => {
    const value = process.env[name];
    if (!value) throw new Error(`${name} is not set`);
    return value;
};
const W = need("H207_ROOT");
const REPO = need("H207_REPO");
const HARNESS = need("H207_HARNESS") as "pi" | "oc";
const SET = (process.env.H207_SET ?? "default") as "default" | "all" | "none";
const IDLE_S = Number(process.env.H207_IDLE_S ?? "600");
const TURNS = Number(process.env.H207_TURNS ?? "30");
const TPL = process.env.H207_TPL ?? "/data/tsw/tmp/h207.6BKA4e/tpl";
const INST = process.env.H207_INST ?? "/data/tsw/tmp/h207.6BKA4e/inst";
const TURN_MS = 300_000;
const CHURN = Number(process.env.H207_CHURN ?? "1000");
const CHURN_WAIT_S = Number(process.env.H207_CHURN_WAIT_S ?? "40");
const OUT = join(W, "out");
const DATA = join(W, "d");
/** The project's directory: `p`, or a name of the cell's own (one with a newline in it), or a nest of long names that brings its path to H207_WORK_LONG bytes. */
const WORK = ((): string => {
    const long = Number(process.env.H207_WORK_LONG ?? "0");
    if (long === 0) return join(W, process.env.H207_WORK_NAME ?? "p");
    let path = join(W, "p");
    while (path.length + 201 < long) path = join(path, "x".repeat(200));
    return join(path, "y".repeat(Math.max(1, long - path.length - 1)));
})();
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
const result: Record<string, unknown> = { repo: REPO, harness: HARNESS, set: SET, root: W, idle_s: IDLE_S };
const save = (): void => writeFileSync(join(OUT, "cell.json"), JSON.stringify(result, null, 1));

// ---- the repository of this cell --------------------------------------------------------------------------------
if (!existsSync(WORK)) {
    const t = performance.now();
    mkdirSync(WORK, { recursive: true });
    const copied = spawnSync("cp", ["-a", `${join(TPL, REPO)}/.`, "."], { cwd: WORK });
    if (copied.status !== 0) throw new Error(`cp of the template failed: ${copied.stderr}`);
    if (existsSync(join(TPL, `${REPO}.outside`))) spawnSync("cp", ["-a", join(TPL, `${REPO}.outside`), join(W, "outside")]);
    note(`repository ${REPO} copied to ${WORK} in ${Math.round(performance.now() - t)} ms`);
}
const TOUCH: string[] = JSON.parse(readFileSync(join(TPL, `${REPO}.touch.json`), "utf8"));
// H207_TOUCH_REVERSE=1 begins with the list's end: the files behind the link, then those under build and node_modules.
if (process.env.H207_TOUCH_REVERSE === "1") TOUCH.reverse();
const SOURCES = REPO === "r100" ? 95 : REPO === "r10k" ? 9_995 : 59_995;
const digits = (value: number, bases: number[]): number[] => {
    const out: number[] = [];
    for (const base of bases) {
        out.push(value % base);
        value = Math.floor(value / base);
    }
    return out;
};
/** The path of the i-th source file, as mkrepos.ts lays it. */
function srcPath(index: number): string {
    if (REPO === "r100") return `src/m${index % 10}/file-${index}.ts`;
    if (REPO === "r10k") {
        const [a, b, c] = digits(Math.floor(index / 10), [10, 10, 10]);
        return `src/p${a}/q${b}/r${c}/file-${index}.ts`;
    }
    const [a, b, c, d, e, f] = digits(Math.floor(index / 12), [4, 4, 4, 4, 4, 5]);
    return `src/a${a}/b${b}/c${c}/d${d}/e${e}/f${f}/g${index % 3}/file-${index}.ts`;
}

// ---- the product's switches -------------------------------------------------------------------------------------
// The runners of the repository write a user file of their own; every key below that is not a switch on files stands
// at the schema's default, so that the file differs from an empty one by the summarizer's model alone.
const BASE_CONFIG = {
    protected_tags: 20,
    execute_threshold_percentage: 65,
    history_summarizer: { model: MODEL_REF },
    memory: { enabled: true, auto_capture: true },
};
const ALL_SWITCHES = {
    source_capture: { enabled: true },
    verifier: { enabled: true },
    project_docs: {
        files: [
            "ARCHITECTURE.md",
            "STRUCTURE.md",
            "assets/blob-500mb.bin",
            "LINKED.md",
            "linked-notes/note-0.md",
            "node_modules/pkg-1/lib/s1/index-101.js",
            "build/out/chunk-1/bundle-1.js",
            "src/a0/b0/c0/d0/e0/f0/g0/file-0.ts",
        ],
    },
};
const EIDNARA_CONFIG = SET === "all" ? { ...BASE_CONFIG, ...ALL_SWITCHES } : BASE_CONFIG;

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
const RULE = /(Stamp every [^.\n]+\.)/g;
peer.says = (caller: string, request: { system: string; messages: string; lastUser: string }) => {
    calls[caller] = (calls[caller] ?? 0) + 1;
    if (caller === "conversation") {
        if (request.system.includes("You are a title generator")) return "A ledger of the harbour";
        peer.conversationInputTokens = Math.ceil(Buffer.byteLength(request.system + request.messages) / 4);
        answers += 1;
        return `Done, entry ${answers}.`;
    }
    if (caller === "memory_capture") {
        let messages: { id: string; role: string; text: string }[] = [];
        let existing: { content: string }[] = [];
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
                              .map((quote) => ({ category: "PROJECT_RULES", content: quote, quote, speaker: "user" })),
            })),
        });
    }
    return undefined;
};
peer.holds = () => {
    if (peer.requests.length > 64) peer.requests.length = 0;
    return undefined;
};
/** When the harness of the open session was started, for the time to each request. */
let spawnedAt = 0;
let phase = "setup";
const revs = new Map<string, number>();
let toolIds = 0;
interface Shape { read: string; edit: "oc" | "pi-edits" | "pi-flat" }
function shapeOf(body: { toolConfig?: { tools?: { toolSpec?: { name?: string; inputSchema?: { json?: { properties?: Record<string, unknown> } } } }[] } }): Shape {
    const spec = (name: string) => body.toolConfig?.tools?.find((tool) => tool.toolSpec?.name === name)?.toolSpec?.inputSchema?.json?.properties ?? {};
    const read = spec("read");
    const edit = spec("edit");
    return {
        read: "filePath" in read ? "filePath" : "path",
        edit: "oldString" in edit ? "oc" : "edits" in edit ? "pi-edits" : "pi-flat",
    };
}
function toolReply(uses: { name: string; input: Record<string, unknown> }[], inputTokens: number) {
    const events: Buffer[] = [encodeEvent("messageStart", { role: "assistant" })];
    uses.forEach((use, index) => {
        toolIds += 1;
        events.push(
            encodeEvent("contentBlockStart", { contentBlockIndex: index, start: { toolUse: { toolUseId: `tooluse_h207_${toolIds}`, name: use.name } } }),
            encodeEvent("contentBlockDelta", { contentBlockIndex: index, delta: { toolUse: { input: JSON.stringify(use.input) } } }),
            encodeEvent("contentBlockStop", { contentBlockIndex: index }),
        );
    });
    events.push(
        encodeEvent("messageStop", { stopReason: "tool_use" }),
        encodeEvent("metadata", { usage: { inputTokens, outputTokens: 10, totalTokens: inputTokens + 10 }, metrics: { latencyMs: 1 } }),
    );
    return { status: 200, headers: { "content-type": "application/vnd.amazon.eventstream" }, body: Buffer.concat(events) };
}
const handle = peer.handle.bind(peer);
peer.handle = (transport: string, received: { body: Buffer }) => {
    const out = handle(transport, received);
    try {
        if (out.capture.caller !== "conversation" || out.reply.status !== 200) return out;
        const raw = received.body.toString("utf8");
        const body = JSON.parse(raw);
        const messages: { role?: string; content?: { text?: string; toolUse?: { name?: string; input?: Record<string, unknown> }; toolResult?: { status?: string } }[] }[] = body.messages ?? [];
        const last = messages.at(-1) ?? {};
        const blocks = last.content ?? [];
        const results = blocks.filter((block) => block.toolResult !== undefined);
        const typed = [...messages].reverse().find((message) => message.role === "user" && !(message.content ?? []).some((block) => block.toolResult !== undefined));
        const typedText = (typed?.content ?? []).map((block) => block.text ?? "").join("\n");
        const title = String(JSON.stringify(body.system ?? "")).includes("You are a title generator");
        if (!title)
            record("requests.jsonl", {
                phase,
                ms_since_spawn: Math.round(performance.now() - spawnedAt),
                bytes: raw.length,
                messages: messages.length,
                memory: raw.includes("zq7rulen1q") && phase !== "s0",
                memory_tag: raw.includes("<project-memory>"),
                docs_marker: raw.includes(`zq7${REPO}ARCHq`),
                docs: raw.includes("<project-docs>"),
                tool_results: results.length,
                failed_results: results.filter((block) => block.toolResult?.status === "error").length,
            });
        if (title) return out;
        if (process.env.H207_DUMP === "1") writeFileSync(join(OUT, `req-${phase}-${Date.now()}.json`), raw);
        const shape = shapeOf(body);
        const tokens = Math.ceil(raw.length / 4);
        const abs = (path: string): string => (HARNESS === "oc" ? join(WORK, path) : path);
        const listed = /Work on these files:\n((?:- \S+\n?)+)/.exec(typedText);
        const large = /Read the large file: (\S+)/.exec(typedText);
        const noted = /Write a note: ([^\n]+)/.exec(typedText);
        const searched = /Search your memory for: ([^\n.]+)/.exec(typedText);
        if (noted && results.length > 0) record("notes.jsonl", { phase, result: JSON.stringify(results[0]).slice(0, 400) });
        if (last.role === "user" && results.length === 0) {
            if (listed) {
                const paths = (listed[1] as string).split("\n").map((line) => line.replace(/^- /, "").trim()).filter(Boolean);
                out.reply = toolReply(paths.map((path) => ({ name: "read", input: { [shape.read]: abs(path) } })), tokens);
            } else if (large) {
                out.reply = toolReply([{ name: "read", input: { [shape.read]: abs(large[1] as string) } }], tokens);
            } else if (noted) {
                out.reply = toolReply([{ name: "eidnara_note", input: { action: "write", content: noted[1] as string } }], tokens);
            } else if (searched) {
                out.reply = toolReply([{ name: "eidnara_search", input: { query: (searched[1] as string).trim() } }], tokens);
            }
        } else if (results.length > 0 && listed) {
            const uses = (messages.at(-2)?.content ?? []).flatMap((block) => (block.toolUse ? [block.toolUse] : []));
            if (uses.length > 0 && uses.every((use) => use.name === "read")) {
                out.reply = toolReply(
                    uses.map((use) => {
                        const path = String(use.input?.[shape.read] ?? "");
                        const rev = revs.get(path) ?? 0;
                        revs.set(path, rev + 1);
                        const from = `rev ${rev}`;
                        const to = `rev ${rev + 1}`;
                        if (shape.edit === "oc") return { name: "edit", input: { filePath: path, oldString: from, newString: to } };
                        if (shape.edit === "pi-edits") return { name: "edit", input: { path, edits: [{ oldText: from, newText: to }] } };
                        return { name: "edit", input: { path, oldText: from, newText: to } };
                    }),
                    tokens,
                );
            }
        }
    } catch (error) {
        note(`the model's script failed on a request: ${String(error).slice(0, 300)}`);
    }
    return out;
};

// ---- the harnesses --------------------------------------------------------------------------------------------------
const piCommand: string = piClosureEntrypoint(ensurePiInstall());
const PI_LOG = join(W, "logs/plugin-pi.log");
const OC_LOG = join(W, "logs/plugin-oc.log");
function piEnv() {
    const baseDir = join(W, "pi");
    const env = {
        baseDir,
        configDir: join(baseDir, "config"),
        dataDir: DATA,
        cacheDir: join(baseDir, "cache"),
        workdir: WORK,
        agentDir: join(baseDir, ".pi/agent"),
        pluginDir: pkg("pi"),
    };
    for (const dir of [env.configDir, env.cacheDir, env.agentDir]) mkdirSync(dir, { recursive: true });
    return env;
}
interface Session {
    id: string;
    pid: number;
    prompt(text: string): Promise<void>;
    quit(): Promise<void>;
}
async function openPi(): Promise<Session> {
    const rpc = new PiRpcClient({
        mockProviderURL: "",
        env: piEnv(),
        command: piCommand,
        bedrock: { model: MODEL, env: PROXY_ENV },
        eidnaraConfig: SET === "none" ? {} : EIDNARA_CONFIG,
        piSettingsExtra: SET === "none" ? { packages: [] } : {},
        extraEnv: { EIDNARA_LOG_PATH: PI_LOG },
    });
    spawnedAt = performance.now();
    await rpc.start();
    const { data } = await rpc.sendCommand("get_state", {}, { timeoutMs: TURN_MS });
    const id = String((data as { sessionId?: string } | undefined)?.sessionId ?? "");
    if (!id) {
        await rpc.shutdown();
        throw new Error(`Pi opened no session\n${rpc.getStderr().slice(-2000)}`);
    }
    const pid = Number((rpc as unknown as { process?: { child?: { pid?: number } } }).process?.child?.pid ?? 0);
    return {
        id,
        pid,
        async prompt(text) {
            const end = rpc.waitForEvent(({ type }: { type: string }) => type === "agent_end", { timeoutMs: TURN_MS, label: "agent_end" });
            const [response] = await Promise.all([rpc.sendCommand("prompt", { message: text }, { timeoutMs: TURN_MS }), end]);
            if (!response.success) throw new Error(`Pi took no prompt: ${response.error}`);
        },
        quit: () => rpc.shutdown(30_000),
    };
}
let ocConfigsWritten = false;
async function openOc(): Promise<Session> {
    const env = { configDir: join(W, "oc/config"), dataDir: DATA, cacheDir: join(W, "oc/cache"), workdir: WORK };
    const keepsConfigs = ocConfigsWritten;
    ocConfigsWritten = true;
    spawnedAt = performance.now();
    // The runner reads OpenCode's readiness by a poll whose attempt can hang for 2 s. This reads it every 25 ms on a port
    // of the cell's own choosing, so that the server's start is known to some 30 ms.
    const probed = Bun.serve({ port: 0, fetch: () => new Response() });
    const port = probed.port ?? 0;
    probed.stop(true);
    const began = spawnedAt;
    let readyMs = -1;
    void (async () => {
        while (readyMs < 0 && performance.now() - began < 300_000) {
            try {
                const res = await fetch(`http://127.0.0.1:${port}/global/health`, { signal: AbortSignal.timeout(150) });
                if (res.ok || res.status === 404 || res.status === 401) readyMs = Math.round(performance.now() - began);
            } catch {
                // not listening yet, or busy
            }
            await Bun.sleep(25);
        }
    })();
    const opencode = await spawnOpencode({
        port,
        mockProviderURL: "",
        existingEnv: env,
        keepsConfigs,
        provisionHost: false,
        pluginEntry: pkg("opencode"),
        bedrock: { region: CREDENTIALS.region, model: MODEL },
        eidnaraConfig: SET === "none" ? {} : EIDNARA_CONFIG,
        openCodeConfigExtra: {
            permission: { edit: "allow", bash: "allow", webfetch: "allow", external_directory: "allow", doom_loop: "allow" },
            ...(SET === "none" ? { plugin: [], compaction: { auto: true, prune: true } } : {}),
        },
        extraEnv: { ...PROXY_ENV, EIDNARA_LOG_PATH: OC_LOG },
    });
    const client = createOpencodeClient({ baseUrl: opencode.url });
    const query = { directory: env.workdir };
    const runnerSawReadyMs = Math.round(performance.now() - began);
    const id = (await client.session.create({ query })).data?.id;
    if (!id) {
        await opencode.kill();
        throw new Error(`OpenCode began no session\n${opencode.stderr().slice(-2000)}`);
    }
    record("oc-starts.jsonl", { phase, ready_ms: readyMs, runner_saw_ready_ms: runnerSawReadyMs, session_created_ms: Math.round(performance.now() - began) });
    return {
        id,
        pid: Number(opencode.pid ?? 0),
        async prompt(text) {
            const { error } = await client.session.prompt({
                path: { id },
                query,
                body: { model: { providerID: "amazon-bedrock", modelID: MODEL }, parts: [{ type: "text", text }] },
            });
            if (error) throw new Error(`OpenCode took no prompt: ${JSON.stringify(error).slice(0, 600)}`);
        },
        async quit() {
            const end = Date.now() + 5_000;
            const before = existsSync(OC_LOG) ? statSync(OC_LOG).size : 0;
            void client.instance.dispose({ query }).catch(() => undefined);
            const disposed = (): boolean => existsSync(OC_LOG) && readFileSync(OC_LOG).subarray(before).includes("last instance disposed");
            while (SET !== "none" && Date.now() < end && !disposed()) await Bun.sleep(50);
            await opencode.kill();
        },
    };
}
const STRACE = process.env.H207_STRACE === "1";
const TRACE_ARGS = ["-f", "-ff", "-ttt", "-y", "-s", "300", "-e", "trace=%file,getdents64,inotify_add_watch"];
const REAL_PATH = process.env.PATH ?? "";
let traced = 0;
/** Starts the next harness under strace: a wrapper named as the harness's program stands first on PATH. */
function traceNextHarness(label: string): void {
    if (!STRACE) return;
    traced += 1;
    const wrap = join(W, `wrap-${traced}`);
    mkdirSync(wrap, { recursive: true });
    mkdirSync(join(OUT, "strace"), { recursive: true });
    for (const program of ["node", "opencode"]) {
        const real = spawnSync("bash", ["-c", `PATH="${REAL_PATH}" command -v ${program}`], { encoding: "utf8" }).stdout.trim();
        writeFileSync(
            join(wrap, program),
            `#!/bin/bash\nexport PATH="${REAL_PATH}"\nexec strace ${TRACE_ARGS.join(" ")} -o ${join(OUT, "strace", `h-${label}`)} ${real} "$@"\n`,
            { mode: 0o755 },
        );
    }
    process.env.PATH = `${wrap}:${REAL_PATH}`;
}
const untraceHarness = (): void => {
    process.env.PATH = REAL_PATH;
};
const daemonTraces: { kill(): void }[] = [];
function traceDaemon(label: string): void {
    if (!STRACE) return;
    mkdirSync(join(OUT, "strace"), { recursive: true });
    for (const pid of daemonRoots()) {
        daemonTraces.push(Bun.spawn(["strace", ...TRACE_ARGS, "-o", join(OUT, "strace", `d-${label}`), "-p", String(pid)], { stdout: "ignore", stderr: "ignore", env: { PATH: REAL_PATH } }));
        note(`strace attached to the daemon ${pid} (${label})`);
    }
}
const open = async (): Promise<Session> => {
    const session = await (HARNESS === "pi" ? openPi() : openOc());
    untraceHarness();
    return session;
};

// ---- what is read of a process ------------------------------------------------------------------------------------
const numberOf = (text: string, key: string): number => Number(new RegExp(`^${key}:\\s+(\\d+)`, "m").exec(text)?.[1] ?? "-1");
const allPids = (): number[] => readdirSync("/proc").filter((name) => /^\d+$/.test(name)).map(Number);
/** Every process of this cell's daemon: those whose executable stands under this data root. */
function daemonRoots(): number[] {
    const found: number[] = [];
    for (const pid of allPids()) {
        try {
            if (!readFileSync(`/proc/${pid}/cmdline`, "utf8").includes("eidnara-host")) continue;
            if (readlinkSync(`/proc/${pid}/exe`).startsWith(DATA)) found.push(pid);
        } catch {
            // a process that ended, or another user's
        }
    }
    return found;
}
/** `root` and every process below it. */
function treeOf(root: number): number[] {
    const parents = new Map<number, number>();
    for (const pid of allPids()) {
        try {
            parents.set(pid, numberOf(readFileSync(`/proc/${pid}/status`, "utf8"), "PPid"));
        } catch {
            // ended meanwhile
        }
    }
    const tree = [root];
    for (let i = 0; i < tree.length; i += 1) for (const [pid, parent] of parents) if (parent === tree[i] && !tree.includes(pid)) tree.push(pid);
    return tree.filter((pid) => parents.has(pid));
}
/** The daemon's processes with every process below them (a model runner it started). */
function daemonPids(): number[] {
    const all = new Set<number>();
    for (const root of daemonRoots()) for (const pid of treeOf(root)) all.add(pid);
    return [...all];
}
/** User and system CPU seconds of the processes, with what their ended children took. */
function cpuOf(pids: number[]): number {
    let ticks = 0;
    for (const pid of pids) {
        try {
            const stat = readFileSync(`/proc/${pid}/stat`, "utf8");
            const fields = stat.slice(stat.lastIndexOf(")") + 2).split(" ");
            ticks += Number(fields[11]) + Number(fields[12]) + Number(fields[13]) + Number(fields[14]);
        } catch {
            // ended meanwhile
        }
    }
    return ticks / 100;
}
function processOf(pid: number): Record<string, unknown> {
    const status = readFileSync(`/proc/${pid}/status`, "utf8");
    let fds = 0;
    let watches = 0;
    let inotifies = 0;
    let underRoot = 0;
    const kinds: Record<string, number> = {};
    for (const fd of readdirSync(`/proc/${pid}/fd`)) {
        fds += 1;
        try {
            const target = readlinkSync(`/proc/${pid}/fd/${fd}`);
            const kind = target.startsWith("/")
                ? target.replace(DATA, "<data>").replace(WORK, "<project>").replace(/[0-9a-f]{16,}/g, "<hex>").replace(/\d{4,}/g, "<n>")
                : target.replace(/\[\d+\]|:\d+$/g, "");
            kinds[kind] = (kinds[kind] ?? 0) + 1;
            if (target.startsWith(WORK) || target.startsWith(join(W, "outside"))) underRoot += 1;
            if (target === "anon_inode:inotify") {
                inotifies += 1;
                watches += readFileSync(`/proc/${pid}/fdinfo/${fd}`, "utf8").split("\n").filter((line) => line.startsWith("inotify wd:")).length;
            }
        } catch {
            // closed meanwhile
        }
    }
    let io = "";
    try {
        io = readFileSync(`/proc/${pid}/io`, "utf8");
    } catch {
        io = "";
    }
    return {
        pid,
        rchar: numberOf(io, "rchar"),
        wchar: numberOf(io, "wchar"),
        cmd: readFileSync(`/proc/${pid}/cmdline`, "utf8").split("\0").slice(0, 4).join(" ").slice(0, 160),
        rss_kb: numberOf(status, "VmRSS"),
        rss_anon_kb: numberOf(status, "RssAnon"),
        hwm_kb: numberOf(status, "VmHWM"),
        threads: numberOf(status, "Threads"),
        fds,
        fd_kinds: kinds,
        fds_under_project: underRoot,
        inotify_instances: inotifies,
        inotify_watches: watches,
    };
}
/** The daemon's processes and the harness's tree, each summed, at one moment. */
function sample(label: string, harnessPid: number): Record<string, unknown> {
    const sum = (pids: number[]): Record<string, unknown> => {
        const rows = pids.flatMap((pid) => {
            try {
                return [processOf(pid)];
            } catch {
                return [];
            }
        });
        const total = (key: string): number => rows.reduce((acc, row) => acc + Number(row[key] ?? 0), 0);
        return {
            processes: rows.length,
            rss_kb: total("rss_kb"),
            hwm_kb: total("hwm_kb"),
            threads: total("threads"),
            fds: total("fds"),
            fds_under_project: total("fds_under_project"),
            inotify_instances: total("inotify_instances"),
            inotify_watches: total("inotify_watches"),
            cpu_s: cpuOf(pids),
            rchar: total("rchar"),
            wchar: total("wchar"),
            rows,
        };
    };
    const row = { label, at: new Date().toISOString(), daemon: sum(daemonPids()), harness: harnessPid ? sum(treeOf(harnessPid)) : undefined };
    record("samples.jsonl", row);
    return row;
}

// ---- what is read of the store --------------------------------------------------------------------------------------
/** Bytes and files of the data root by its first two path parts, without following a link. */
function storeOf(): Record<string, { bytes: number; files: number }> {
    const out: Record<string, { bytes: number; files: number }> = {};
    const walk = (dir: string, key: (rel: string) => string): void => {
        let entries: import("node:fs").Dirent[];
        try {
            entries = readdirSync(dir, { withFileTypes: true });
        } catch {
            return;
        }
        for (const entry of entries) {
            const path = join(dir, entry.name);
            if (entry.isDirectory()) walk(path, key);
            else if (entry.isFile()) {
                const name = key(path.slice(DATA.length + 1));
                const row = (out[name] ??= { bytes: 0, files: 0 });
                row.bytes += lstatSync(path).size;
                row.files += 1;
            }
        }
    };
    walk(DATA, (rel) => rel.split("/").slice(0, 3).join("/"));
    return out;
}
/** The rows of every table of every SQLite file under the data root, through a connection that writes nothing. */
function tablesOf(): Record<string, Record<string, number>> {
    const out: Record<string, Record<string, number>> = {};
    const found = spawnSync("find", [DATA, "-type", "f", "(", "-name", "*.db", "-o", "-name", "*.sqlite", ")"], { encoding: "utf8" });
    for (const full of found.stdout.split("\n").filter(Boolean)) {
        try {
            const db = new Database(full, { readonly: true });
            try {
                db.run("PRAGMA busy_timeout = 5000");
                const counts: Record<string, number> = {};
                for (const { name } of db.query<{ name: string }, []>("SELECT name FROM sqlite_master WHERE type = 'table' ORDER BY name").all()) {
                    try {
                        const n = db.query<{ n: number }, []>(`SELECT count(*) AS n FROM "${name}"`).get()?.n ?? -1;
                        if (n !== 0) counts[name] = n;
                    } catch {
                        counts[name] = -1;
                    }
                }
                counts["(bytes)"] = statSync(full).size;
                out[full.slice(DATA.length + 1)] = counts;
            } finally {
                db.close();
            }
        } catch (error) {
            out[full.slice(DATA.length + 1)] = { "(unreadable)": -1 };
        }
    }
    return out;
}
/** The made-up markers of the repository's files that stand under the data root, by kind and by file of the store. */
function markersOf(): Record<string, unknown> {
    const found = spawnSync("grep", ["-r", "-a", "-o", "-E", "zq7[A-Za-z0-9]+q", join(DATA, "eidnara/context"), join(DATA, ".eidnara-coordination")], {
        encoding: "utf8",
        maxBuffer: 1 << 30,
    });
    const kinds: Record<string, Set<string>> = {};
    const places: Record<string, Set<string>> = {};
    let hits = 0;
    for (const line of found.stdout.split("\n")) {
        const at = line.lastIndexOf(":zq7");
        if (at < 0) continue;
        hits += 1;
        const marker = line.slice(at + 1);
        const kind = /^zq7(?:r100kd|r100k|r10k|r100)?(OUTSIDEDOC|OUTSIDE|ARCH|STRUCT|BLOB|dirty|src|mod|out|rule)/.exec(marker)?.[1] ?? "other";
        (kinds[kind] ??= new Set()).add(marker);
        const place = line.slice(DATA.length + 1, at).split("/").slice(0, 4).join("/").replace(/[0-9a-f]{16,}/g, "<hex>");
        (places[`${place} ${kind}`] ??= new Set()).add(marker);
    }
    const count = (sets: Record<string, Set<string>>): Record<string, number> => Object.fromEntries(Object.entries(sets).map(([key, set]) => [key, set.size]));
    return { hits, distinct_by_kind: count(kinds), distinct_by_place: count(places) };
}
const quantiles = (values: number[]): { n: number; median: number; p99: number; max: number } => {
    const sorted = [...values].sort((a, b) => a - b);
    const at = (q: number): number => sorted[Math.min(sorted.length - 1, Math.ceil(q * sorted.length) - 1)] ?? -1;
    const round = (value: number): number => Math.round(value * 1000) / 1000;
    return { n: sorted.length, median: round(at(0.5)), p99: round(at(0.99)), max: round(sorted.at(-1) ?? -1) };
};
const DAEMON_LOG = join(DATA, ".eidnara-coordination/eidnara.log");
/** The daemon's own timing lines of one session's passes: `total` and `handler_total` in ms. */
function passTimings(session: string): Record<string, unknown> {
    if (!existsSync(DAEMON_LOG)) return { n: 0 };
    const total: number[] = [];
    const handler: number[] = [];
    for (const line of readFileSync(DAEMON_LOG, "utf8").split("\n")) {
        if (!line.includes(`eidnara-pass-timing session=${session} `)) continue;
        const t = / total=([0-9.]+)/.exec(line);
        const h = / handler_total=([0-9.]+)/.exec(line);
        if (t) total.push(Number(t[1]));
        if (h) handler.push(Number(h[1]));
    }
    return { total_ms: quantiles(total), handler_total_ms: quantiles(handler), first_100_total_ms: quantiles(total.slice(0, 100)) };
}
function waiting(): number {
    const path = join(DATA, "eidnara/context/store.db");
    if (!existsSync(path)) return -1;
    try {
        const db = new Database(path, { readonly: true });
        try {
            db.run("PRAGMA busy_timeout = 5000");
            return db.query<{ n: number }, []>("SELECT count(*) AS n FROM memory_capture_jobs WHERE commit_seq IS NULL AND abandoned_at_ms IS NULL").get()?.n ?? -1;
        } finally {
            db.close();
        }
    } catch {
        return -2;
    }
}
const cliEnv = (): Record<string, string> => ({
    PATH: process.env.PATH ?? "",
    HOME: HARNESS === "pi" ? join(W, "pi") : (process.env.HOME ?? ""),
    TMPDIR: process.env.TMPDIR ?? "/tmp",
    XDG_DATA_HOME: DATA,
    XDG_CONFIG_HOME: HARNESS === "pi" ? join(W, "pi/config") : join(W, "oc/config"),
    ...PROXY_ENV,
});
function cli(...args: string[]): { status: number | null; said: string; ms: number } {
    const t = performance.now();
    const ran = spawnSync("node", [join(pkg("cli"), "dist/index.js"), ...args], { encoding: "utf8", timeout: 300_000, env: cliEnv() });
    return { status: ran.status, said: `${ran.stdout}${ran.stderr}`.trim().slice(0, 1500), ms: Math.round(performance.now() - t) };
}
/** The first request of `phaseName` that the model was sent: ms behind the harness's spawn, and whether memory stood in it. */
function firstRequest(phaseName: string): Record<string, unknown> | undefined {
    const path = join(OUT, "requests.jsonl");
    if (!existsSync(path)) return undefined;
    for (const line of readFileSync(path, "utf8").split("\n").filter(Boolean)) {
        const row = JSON.parse(line) as { phase: string };
        if (row.phase === phaseName) return row;
    }
    return undefined;
}

// ---- the cell ---------------------------------------------------------------------------------------------------------
const settle = async (label: string): Promise<void> => {
    if (SET === "none") return;
    let left = waiting();
    for (let i = 0; i < 40 && left !== 0; i += 1) {
        await Bun.sleep(500);
        left = waiting();
    }
    note(`${label}: ${left} messages wait for capture`);
};
const delta = (a: Record<string, unknown>, b: Record<string, unknown>, who: "daemon" | "harness"): number =>
    Math.round((Number((b[who] as { cpu_s?: number } | undefined)?.cpu_s ?? 0) - Number((a[who] as { cpu_s?: number } | undefined)?.cpu_s ?? 0)) * 100) / 100;
let session: Session | undefined;
try {
    note(`cell ${HARNESS} ${REPO} ${SET}; root ${W}; install ${INST}; front ${front.env.HTTPS_PROXY}`);
    // The first session: the daemon is not up and the store is empty. A rule is typed.
    phase = "s0";
    record("phases.jsonl", { phase, at_ms: Date.now() });
    let t = performance.now();
    session = await open();
    const opened0 = Math.round(performance.now() - t);
    await session.prompt("Stamp every ledger sheet of batch h207 with the mark zq7rulen1q.");
    const first0 = Math.round(performance.now() - t);
    await session.prompt("Note the tide at pier 1.");
    await settle("behind the first session");
    result.s0 = { opened_ms: opened0, first_turn_done_ms: first0, first_request: firstRequest("s0") };
    save();
    await session.quit();
    session = undefined;
    await Bun.sleep(3_000);
    result.rest0 = sample("at rest behind the first session", 0);
    traceDaemon("s1");
    traceNextHarness("s1");
    if (STRACE) await Bun.sleep(1_000);

    // The second session: the daemon is up and the project has memory.
    phase = "s1";
    record("phases.jsonl", { phase, at_ms: Date.now() });
    t = performance.now();
    session = await open();
    const opened1 = Math.round(performance.now() - t);
    await session.prompt("Good morning again. What stands on the ledger?");
    result.s1 = { opened_ms: opened1, first_turn_done_ms: Math.round(performance.now() - t), first_request: firstRequest("s1") };
    save();
    if (process.env.H207_SEARCH_GAP_S) {
        // The agent searches memory twice, with a wait between: OpenCode's tools name the project again once the name is five minutes old.
        phase = "search";
        const gap = Number(process.env.H207_SEARCH_GAP_S);
        const searchMs: number[] = [];
        for (const wait of [0, 0, gap, 0]) {
            if (wait > 0) await Bun.sleep(wait * 1000);
            const at = performance.now();
            // H207_GAP_KIND=note has the model write a note in each of the four turns instead.
            await session.prompt(process.env.H207_GAP_KIND === "note" ? `Write a note: the tide at pier ${searchMs.length + 1}` : "Search your memory for: ledger sheet");
            searchMs.push(Math.round(performance.now() - at));
        }
        result.search = { kind: process.env.H207_GAP_KIND ?? "search", gap_s: gap, turn_ms: searchMs };
        save();
    }
    if (process.env.H207_NOTE === "1") {
        // The agent writes two notes: the first one names the project for the daemon.
        phase = "note";
        const noteMs: number[] = [];
        for (const content of ["the tide table hangs at pier 7", "the winch at berth 3 is out of use"]) {
            const at = performance.now();
            await session.prompt(`Write a note: ${content}`);
            noteMs.push(Math.round(performance.now() - at));
        }
        result.note = { turn_ms: noteMs, results: existsSync(join(OUT, "notes.jsonl")) ? readFileSync(join(OUT, "notes.jsonl"), "utf8").split("\n").filter(Boolean).map((line) => JSON.parse(line)) : [] };
        save();
    }
    phase = "work";
    record("phases.jsonl", { phase, at_ms: Date.now() });
    const turnMs: number[] = [];
    let next = 0;
    for (let turn = 1; turn <= TURNS; turn += 1) {
        const count = turn <= 20 ? 7 : 6;
        const files = Array.from({ length: count }, (_, k) => TOUCH[(next + k) % TOUCH.length] as string);
        next += count;
        const at = performance.now();
        await session.prompt(`Turn ${turn}. Work on these files:\n${files.map((file) => `- ${file}`).join("\n")}\n`);
        turnMs.push(performance.now() - at);
        if (turn % 10 === 0) sample(`under the session, turn ${turn}`, session.pid);
    }
    result.work = { turns: turnMs.length, files: next, turn_ms: quantiles(turnMs) };
    result.under = sample("under the session, behind its last turn", session.pid);
    save();

    // Nobody types. The window begins once no message waits for capture and the daemon runs no model call.
    if (process.env.H207_CLEAN_IDLE === "1") {
        await settle("before the idle window");
        for (let i = 0; i < 60 && daemonPids().length > daemonRoots().length; i += 1) await Bun.sleep(500);
        await Bun.sleep(2_000);
    }
    phase = "idle";
    record("phases.jsonl", { phase, at_ms: Date.now() });
    const idle0 = sample("the idle window begins", session.pid);
    await Bun.sleep(IDLE_S * 1000);
    const idle1 = sample("the idle window ends", session.pid);
    result.idle = { seconds: IDLE_S, daemon_cpu_s: delta(idle0, idle1, "daemon"), harness_cpu_s: delta(idle0, idle1, "harness"), end: idle1 };
    save();

    // A script changes 1,000 files of the working tree, 50 a second, and 40 seconds pass.
    phase = "churn";
    record("phases.jsonl", { phase, at_ms: Date.now() });
    const churn0 = sample("the churn begins", session.pid);
    for (let k = 0; k < CHURN; k += 1) {
        appendFileSync(join(WORK, srcPath((Math.floor((k * SOURCES) / CHURN) + 3) % SOURCES)), `// churn ${k}\n`);
        await Bun.sleep(20);
    }
    await Bun.sleep(CHURN_WAIT_S * 1000);
    const churn1 = sample("the churn ends", session.pid);
    result.churn = { files: CHURN, wait_s: CHURN_WAIT_S, daemon_cpu_s: delta(churn0, churn1, "daemon"), harness_cpu_s: delta(churn0, churn1, "harness"), end: churn1 };
    save();

    if (REPO === "r100kd") {
        phase = "large";
        record("phases.jsonl", { phase, at_ms: Date.now() });
        const at = performance.now();
        await session.prompt("Read the large file: assets/blob-500mb.bin");
        result.large = { turn_ms: Math.round(performance.now() - at), end: sample("behind the read of the large file", session.pid) };
        save();
    }
    phase = "last";
    record("phases.jsonl", { phase, at_ms: Date.now() });
    await session.prompt("Note the tide at pier 2.");
    result.before_quit = sample("before the quit", session.pid);
    const worked = session.id;
    await session.quit();
    session = undefined;
    await settle("behind the second session");
    await Bun.sleep(3_000);
    result.rest1 = sample("at rest behind the second session", 0);
    result.pass = SET === "none" ? undefined : passTimings(worked);
    save();

    // The third session: the daemon was stopped; the store has memory.
    if (SET !== "none") {
        const stopped = cli("daemon", "stop");
        note(`daemon stop: exit ${stopped.status} in ${stopped.ms} ms: ${stopped.said.slice(0, 200)}`);
        phase = "s2";
        record("phases.jsonl", { phase, at_ms: Date.now() });
        traceNextHarness("s2");
        t = performance.now();
        session = await open();
        const opened2 = Math.round(performance.now() - t);
        await session.prompt("Good morning once more. What stands on the ledger?");
        const done2 = Math.round(performance.now() - t);
        await session.prompt("Note the tide at pier 3.");
        result.s2 = { opened_ms: opened2, first_turn_done_ms: done2, first_request: firstRequest("s2") };
        const requests = readFileSync(join(OUT, "requests.jsonl"), "utf8").split("\n").filter(Boolean).map((line) => JSON.parse(line) as { phase: string; memory: boolean; ms_since_spawn: number });
        result.s2_first_with_memory = requests.find((row) => row.phase === "s2" && row.memory);
        result.s1_first_with_memory = requests.find((row) => (row.phase === "s1" || row.phase === "work") && row.memory);
        await session.quit();
        session = undefined;
        await Bun.sleep(2_000);
    }
    result.calls = calls;
    result.store = storeOf();
    result.tables = tablesOf();
    result.markers = markersOf();
    const rows = readFileSync(join(OUT, "requests.jsonl"), "utf8").split("\n").filter(Boolean).map((line) => JSON.parse(line) as { phase: string; failed_results: number; bytes: number });
    result.requests = { n: rows.length, work: rows.filter((row) => row.phase === "work").length, failed_tool_results: rows.reduce((sum, row) => sum + row.failed_results, 0), last_work_bytes: rows.filter((row) => row.phase === "work").at(-1)?.bytes };
    result.done = true;
    save();
} catch (error) {
    note(`the cell ended early in phase ${phase}: ${String((error as Error)?.stack ?? error).slice(0, 2000)}`);
    result.failed = { phase, error: String(error).slice(0, 1000) };
    save();
    process.exitCode = 1;
} finally {
    await session?.quit().catch(() => undefined);
    if (SET !== "none" && process.env.H207_KEEP_DAEMON !== "1") {
        const stopped = cli("daemon", "stop");
        note(`last daemon stop: exit ${stopped.status} in ${stopped.ms} ms: ${stopped.said.slice(0, 200)}`);
    }
    await front.stop().catch(() => undefined);
    await peer.stop().catch(() => undefined);
    note("driver done");
}
process.exit(process.exitCode ?? 0);
