// Seat h243 (explore, system): what an unwell Eidnara costs a person's turn.
//
// One cell a run: `bun rig.ts <pi|opencode> <state> <out.json>`. The cell opens a harness on an install of
// the built packages (the e2e suite's `installPackages`), which starts the daemon of the release payload
// under a data root of its own. The model is the suite's scripted Bedrock peer, which Pi, OpenCode and the
// daemon's own calls all reach, as in the suite's release checks (`packages/e2e-tests/src/installed-update.ts`).
// A first session types one made-up rule and is closed. A second session takes TURNS healthy turns, the fault
// is laid, it takes TURNS turns, the fault is lifted and it takes RECOVERY turns. A turn is timed from the
// prompt's send to the arrival of its model request at the peer and to the harness's word that the turn is
// over. A measurement's tool: no ticket lands it, and it changes no code of the product.
import { spawnSync } from "node:child_process";
import {
    chmodSync,
    copyFileSync,
    cpSync,
    existsSync,
    mkdirSync,
    readdirSync,
    readFileSync,
    readlinkSync,
    renameSync,
    rmSync,
    statSync,
    writeFileSync,
} from "node:fs";
import { dirname, join, resolve } from "node:path";
import {
    ensurePiInstall,
    piClosureEntrypoint,
} from "../../packages/e2e-tests/src/bedrock-peer/harness-runtime";
import { AWS_ENV, CREDENTIALS, MODEL, MODEL_REF } from "../../packages/e2e-tests/src/bedrock-peer/scenario";
import { BedrockPeer, type CapturedBedrockRequest } from "../../packages/e2e-tests/src/bedrock-peer/server";
import { startTlsFront, type TlsFront } from "../../packages/e2e-tests/src/bedrock-peer/tls-front";
import { createIsolatedEnv, spawnOpencode } from "../../packages/e2e-tests/src/opencode-runner/spawn";
import { finalAssistantText } from "../../packages/e2e-tests/src/pi-harness";
import { PiRpcClient } from "../../packages/e2e-tests/src/pi-runner/rpc-client";
import { createPiIsolatedEnv } from "../../packages/e2e-tests/src/pi-runner/spawn";
import { installPackages } from "../../packages/e2e-tests/src/rust-runner/installed-packages";
import { PayloadHost } from "../../packages/e2e-tests/src/rust-runner/payload-host";

const [harnessName, state, outPath] = process.argv.slice(2) as [string, string, string];
const TURNS = Number(process.env.TURNS ?? 20);
const RECOVERY = Number(process.env.RECOVERY ?? 8);
const TURN_MS = Number(process.env.TURN_MS ?? 120_000);
const HEALTHY_GAP_MS = Number(process.env.HEALTHY_GAP_MS ?? 0);
const FAULT_GAP_MS = Number(process.env.FAULT_GAP_MS ?? 0);
/** The input tokens the scripted model reports for a conversation answer; near WINDOW, a summary is due. */
const INPUT_TOKENS = Number(process.env.INPUT_TOKENS ?? 10);
const WINDOW = Number(process.env.WINDOW ?? 200_000);
const PAYLOAD = resolve(process.env.PAYLOAD ?? "packages/host-linux-x64-gnu");
const OTHER_BINARY = process.env.OTHER_BINARY;
const OTHER_PAYLOAD = process.env.OTHER_PAYLOAD;
/** The made-up rule whose presence in a request's project-memory block shows that the request has the memory. */
const MARKER = "The quince pipeline deploys on Thursdays.";

type SummarizerFault = "none" | "refuse" | "timeout" | "nonsense";
const model = { summarizer: "none" as SummarizerFault, holdConversationMs: 0 };
const arrivals = new Map<CapturedBedrockRequest, number>();
const peer = new BedrockPeer(CREDENTIALS);
peer.captures = [{ category: "PROJECT_RULES", quote: MARKER }];
peer.conversationInputTokens = INPUT_TOKENS;
peer.holds = (captured) => {
    arrivals.set(captured, Date.now());
    const own = captured.caller !== undefined && captured.caller !== "conversation";
    // A call of the product's own that is never answered, as from a model that hangs.
    if (own && model.summarizer === "timeout") return new Promise<void>(() => undefined);
    if (!own && model.holdConversationMs > 0) return Bun.sleep(model.holdConversationMs);
    return undefined;
};
peer.says = (caller) => {
    if (caller === "conversation") return undefined;
    if (model.summarizer === "refuse") return "I'm sorry, but I can't help with that request.";
    if (model.summarizer === "nonsense") return "plum plum plum {";
    return undefined;
};
await peer.start();
let front: TlsFront | undefined;

const install = installPackages(PAYLOAD);
/** A directory with the built plugins of another commit (`opencode-plugin-dist`, `pi-plugin-dist`), laid over the install's. */
const DIST = process.env.DIST;
if (DIST) {
    for (const [from, to] of [
        ["opencode-plugin-dist", install.openCodeDir],
        ["pi-plugin-dist", install.piDir],
    ] as const) {
        rmSync(join(to, "dist"), { recursive: true, force: true });
        cpSync(join(DIST, from), join(to, "dist"), { recursive: true });
    }
}
const root = createIsolatedEnv();
spawnSync("git", ["init", "-q"], { cwd: root.workdir });
const host = PayloadHost.startedByHarness(root.dataDir, PAYLOAD);
const base = dirname(root.dataDir);
const logFile = join(base, "eidnara-plugin.log");
let memoryEnabled = true;
/** The seat's shim (faultfs.c), where the cell is to stand in for a full or a read-only file system. */
const SHIM = process.env.SHIM;
const flagFile = join(base, "fault-flag");
const shimEnv: Record<string, string> = SHIM
    ? { LD_PRELOAD: SHIM, H243_FAULT_ROOT: join(root.dataDir, "eidnara"), H243_FAULT_FLAG: flagFile }
    : {};

function eidnaraConfig(): Record<string, unknown> {
    return {
        history_summarizer: { model: MODEL_REF },
        memory: {
            enabled: memoryEnabled,
            auto_capture: true,
            auto_search: { enabled: false },
            git_commit_indexing: { enabled: false },
        },
    };
}

interface Notice {
    at: number;
    kind: string;
    text: string;
}
const notices: Notice[] = [];

interface Term {
    say(text: string, timeoutMs: number): Promise<string>;
    /** What the session holds beside the turns and their answers. */
    rows?(): Promise<string[]>;
    dispose(): Promise<void>;
}

let logPath = logFile;
let piEnv: ReturnType<typeof createPiIsolatedEnv> | undefined;

async function openPi(): Promise<Term> {
    piEnv ??= { ...createPiIsolatedEnv(), dataDir: root.dataDir, workdir: root.workdir, pluginDir: install.piDir };
    logPath = join(piEnv.baseDir, "eidnara.log");
    const rpc = new PiRpcClient({
        mockProviderURL: "",
        env: piEnv,
        command: piClosureEntrypoint(ensurePiInstall()),
        modelContextLimit: WINDOW,
        bedrock: { model: MODEL, env: { ...AWS_ENV, AWS_ENDPOINT_URL_BEDROCK_RUNTIME: peer.h2Url } },
        eidnaraConfig: eidnaraConfig(),
        extraEnv: shimEnv,
    });
    let footer = "";
    rpc.onEvent((event) => {
        if (event.type === "message_end") {
            const message = event.message as { role?: string; content?: unknown; customType?: string };
            if (message?.role !== "custom") return;
            const text = `${message.customType}: ${JSON.stringify(message.content)}`;
            notices.push({ at: Date.now(), kind: "custom-message", text: text.slice(0, 700) });
            return;
        }
        if (event.type !== "extension_ui_request") return;
        const method = String(event.method);
        if (method === "notify") {
            notices.push({ at: Date.now(), kind: "notify", text: String(event.message) });
        } else if (method === "setStatus") {
            // The footer: said again only where its words change, the count of tokens aside.
            const text = String(event.statusText ?? "").replace(/[0-9.]+K? \([0-9]+%\)/, "N (P%)");
            if (text !== "" && text !== footer) notices.push({ at: Date.now(), kind: "footer", text });
            if (text !== "") footer = text;
        }
    });
    await rpc.start();
    await rpc.sendCommand("get_state", {}, { timeoutMs: TURN_MS });
    return {
        say: async (text, timeoutMs) => {
            const end = rpc.waitForEvent(({ type }) => type === "agent_end", { timeoutMs, label: "agent_end" });
            end.catch(() => undefined);
            const response = await rpc.sendCommand("prompt", { message: text }, { timeoutMs });
            if (!response.success) throw new Error(`Pi took no prompt: ${response.error}`);
            return finalAssistantText(await end) ?? "";
        },
        dispose: () => rpc.shutdown(10_000),
    };
}

interface OpencodeClient {
    session: {
        create(args: unknown): Promise<{ data?: { id: string } }>;
        prompt(args: unknown): Promise<{ error?: unknown; data?: unknown }>;
        messages(args: unknown): Promise<{ data?: unknown }>;
    };
    event: {
        subscribe(args: unknown): Promise<{
            stream: AsyncIterable<{ type?: string; properties?: Record<string, unknown> }>;
        }>;
    };
}

async function openOpenCode(): Promise<Term> {
    front ??= await startTlsFront(peer);
    const opencode = await spawnOpencode({
        mockProviderURL: "",
        existingEnv: root,
        provisionHost: false,
        pluginEntry: install.openCodeDir,
        modelContextLimit: WINDOW,
        bedrock: { region: CREDENTIALS.region, model: MODEL },
        eidnaraConfig: eidnaraConfig(),
        extraEnv: { ...AWS_ENV, ...front.env, EIDNARA_LOG_PATH: logFile, ...shimEnv },
    });
    const ended = new AbortController();
    const sdk = Bun.resolveSync("@opencode-ai/sdk", join(import.meta.dir, "../../packages/e2e-tests"));
    const { createOpencodeClient } = (await import(sdk)) as { createOpencodeClient(options: unknown): unknown };
    const client = createOpencodeClient({ baseUrl: opencode.url }) as unknown as OpencodeClient;
    const query = { directory: root.workdir };
    const events = await client.event.subscribe({ query, signal: ended.signal });
    void (async () => {
        for await (const { type, properties } of events.stream) {
            if (type === "tui.toast.show") {
                const text = `${properties?.title ?? ""}: ${properties?.message ?? ""}`;
                notices.push({ at: Date.now(), kind: "toast", text });
            } else if (type === "session.error") {
                notices.push({ at: Date.now(), kind: type, text: JSON.stringify(properties).slice(0, 600) });
            }
        }
    })().catch(() => undefined);
    const id = (await client.session.create({ query })).data?.id;
    if (!id) throw new Error("OpenCode began no session");
    return {
        say: async (text, timeoutMs) => {
            const body = { model: { providerID: "amazon-bedrock", modelID: MODEL }, parts: [{ type: "text", text }] };
            const prompted = client.session.prompt({ path: { id }, query, body });
            const late = new Promise<null>((done) => setTimeout(() => done(null), timeoutMs));
            const result = await Promise.race([prompted, late]);
            if (result === null) throw new Error(`no answer within ${timeoutMs} ms`);
            if (result.error) throw new Error(`OpenCode took no prompt: ${JSON.stringify(result.error)}`);
            const data = result.data as { parts?: Array<{ text?: string }>; info?: { error?: unknown } };
            if (data?.info?.error) throw new Error(`the answer carries an error: ${JSON.stringify(data.info.error)}`);
            return (data?.parts ?? []).map((part) => part.text ?? "").join("");
        },
        rows: async () => {
            const { data } = await client.session.messages({ path: { id }, query });
            const messages = (Array.isArray(data) ? data : []) as Array<{
                info?: { role?: string };
                parts?: Array<{ type?: string; text?: string; synthetic?: boolean; ignored?: boolean }>;
            }>;
            return messages.flatMap((message) =>
                (message.parts ?? [])
                    .filter((part) => part.type === "text" && typeof part.text === "string")
                    .filter((part) => !/^Please answer turn|^bedrock peer answer/.test(part.text as string))
                    .map((part) => `${message.info?.role}${part.synthetic ? " synthetic" : ""}${part.ignored ? " ignored" : ""}: ${(part.text as string).slice(0, 400)}`),
            );
        },
        dispose: async () => {
            ended.abort();
            await opencode.kill();
        },
    };
}

/** The processes of the daemon's binary whose environment, command line or file names this cell's data root. */
function daemonPids(): number[] {
    const pids: number[] = [];
    for (const name of readdirSync("/proc")) {
        if (!/^\d+$/.test(name)) continue;
        try {
            const exe = readlinkSync(`/proc/${name}/exe`);
            if (!/\/eidnara-host(\.own)?( \(deleted\))?$/.test(exe)) continue;
            const told = `${exe}\0${readFileSync(`/proc/${name}/cmdline`, "utf8")}\0${readFileSync(`/proc/${name}/environ`, "utf8")}`;
            if (told.includes(root.dataDir)) pids.push(Number(name));
        } catch {
            // Gone, or another user's.
        }
    }
    return pids;
}

function signal(name: NodeJS.Signals): number[] {
    const pids = daemonPids();
    for (const pid of pids) {
        try {
            process.kill(pid, name);
        } catch {
            // Gone meanwhile.
        }
    }
    return pids;
}

function launch(payload: string, args: string[]): string {
    const result = spawnSync(join(payload, "payload/bin/eidnara-host"), args, {
        encoding: "utf8",
        env: { PATH: process.env.PATH ?? "/usr/bin:/bin", XDG_DATA_HOME: root.dataDir },
        timeout: 300_000,
    });
    return `exit ${result.status}: ${result.stdout.trim()} ${result.stderr.trim()}`.slice(0, 500);
}

function find(dir: string, wanted: (path: string, kind: string) => boolean, out: string[] = []): string[] {
    let entries: import("node:fs").Dirent[] = [];
    try {
        entries = readdirSync(dir, { withFileTypes: true });
    } catch {
        return out;
    }
    for (const entry of entries) {
        const path = join(dir, entry.name);
        const kind = entry.isSocket() ? "socket" : entry.isDirectory() ? "dir" : "file";
        if (wanted(path, kind)) out.push(path);
        if (entry.isDirectory() && !entry.isSymbolicLink()) find(path, wanted, out);
    }
    return out;
}

function shimLoaded(): string {
    return daemonPids()
        .map((pid) => {
            try {
                return `${pid}: ${readFileSync(`/proc/${pid}/maps`, "utf8").includes("faultfs.so")}`;
            } catch {
                return `${pid}: unread`;
            }
        })
        .join(", ");
}

interface Fault {
    /** Laid behind the model request of the fault phase's first turn has arrived, in place of ahead of the phase. */
    midTurn?: boolean;
    /** The harness is closed ahead of the fault and opened again behind it, and likewise at the lift. */
    reopen?: boolean;
    lay(): Promise<string> | string;
    lift(): Promise<string> | string;
}

let slowLoop: ReturnType<typeof Bun.spawn> | undefined;
let moved: Array<[string, string]> = [];
const modes = new Map<string, number>();
const summarizer = (fault: SummarizerFault): Fault => ({
    lay: () => {
        model.summarizer = fault;
        return `the script answers the product's own calls: ${fault}`;
    },
    lift: () => {
        model.summarizer = "none";
        return "the script answers the product's own calls by the suite's script again";
    },
});

const FAULTS: Record<string, Fault> = {
    healthy: { lay: () => "nothing laid", lift: () => "nothing lifted" },
    stopped: {
        lay: () => `eidnara-host stop: ${launch(PAYLOAD, ["stop"])}`,
        lift: () => "nothing lifted: no start command is run, the harness is left to itself",
    },
    killed: {
        midTurn: true,
        lay: () => `SIGKILL to ${signal("SIGKILL").join(",")}`,
        lift: () => "nothing lifted: the harness is left to itself",
    },
    frozen: {
        lay: () => `SIGSTOP to ${signal("SIGSTOP").join(",")}`,
        lift: () => `SIGCONT to ${signal("SIGCONT").join(",")}`,
    },
    slow: {
        lay: () => {
            const pids = daemonPids().join(" ");
            const loop = `while :; do kill -STOP ${pids}; sleep 0.4; kill -CONT ${pids}; sleep 0.1; done`;
            slowLoop = Bun.spawn(["bash", "-c", loop], { stdout: "ignore", stderr: "ignore" });
            return `${pids}: stopped 400 ms of every 500 ms`;
        },
        lift: async () => {
            slowLoop?.kill();
            await slowLoop?.exited;
            return `loop ended, SIGCONT to ${signal("SIGCONT").join(",")}`;
        },
    },
    socketgone: {
        lay: () => {
            const sockets = find(root.dataDir, (_path, kind) => kind === "socket");
            const dirs = [...new Set(sockets.map((path) => dirname(path)))];
            moved = dirs.map((dir) => [dir, `${dir}.gone`]);
            for (const [from, to] of moved) renameSync(from, to);
            return `sockets ${sockets.join(", ")}; moved away: ${dirs.join(", ")}`;
        },
        lift: () => {
            const notes: string[] = [];
            for (const [from, to] of moved) {
                if (existsSync(from)) notes.push(`${from} was made again meanwhile and is left`);
                else renameSync(to, from);
            }
            return `put back: ${moved.map(([from]) => from).join(", ")} ${notes.join("; ")}`;
        },
    },
    otherbinary: {
        lay: () => {
            if (!OTHER_BINARY) throw new Error("OTHER_BINARY names no binary of another build");
            const wanted = (path: string, kind: string) => kind === "file" && path.endsWith("/payload/bin/eidnara-host");
            const binaries = find(join(root.dataDir, "eidnara", "lifecycle"), wanted);
            moved = binaries.map((path) => [path, `${path}.own`]);
            for (const [path, kept] of moved) {
                renameSync(path, kept);
                copyFileSync(OTHER_BINARY, path);
                chmodSync(path, statSync(kept).mode & 0o7777);
            }
            return `${binaries.join(", ")} replaced by ${OTHER_BINARY}; SIGKILL to ${signal("SIGKILL").join(",")}`;
        },
        lift: () => {
            const back = moved.filter(([, kept]) => existsSync(kept));
            for (const [path, kept] of back) renameSync(kept, path);
            return `the build's own binary put back at ${back.length} of ${moved.length} places (the others the product had replaced itself)`;
        },
    },
    otherdaemon: {
        lay: () => {
            if (!OTHER_PAYLOAD) throw new Error("OTHER_PAYLOAD names no payload of another build");
            const stopped = launch(PAYLOAD, ["stop"]);
            const manifest = readFileSync(join(OTHER_PAYLOAD, "payload-manifest.json"));
            const body = manifest.at(-1) === 0x0a ? manifest.subarray(0, -1) : manifest;
            const digest = new Bun.CryptoHasher("sha256").update(body).digest("hex");
            const started = launch(OTHER_PAYLOAD, ["start", "--payload-dir", OTHER_PAYLOAD, "--payload-manifest-digest", digest]);
            return `own daemon stopped (${stopped.slice(0, 100)}); the other build's daemon started: ${started.slice(0, 160)}`;
        },
        lift: () => `the other build's daemon stopped: ${launch(OTHER_PAYLOAD as string, ["stop"]).slice(0, 160)}`,
    },
    readonly: {
        lay: () => {
            const all = [join(root.dataDir, "eidnara"), ...find(join(root.dataDir, "eidnara"), () => true)];
            for (const path of all.reverse()) {
                try {
                    modes.set(path, statSync(path).mode & 0o7777);
                    chmodSync(path, statSync(path).isDirectory() ? 0o555 : 0o444);
                } catch {
                    // A link's target, or gone.
                }
            }
            return `modes 0555 and 0444 on ${modes.size} entries under the data root (files open for writing stay so)`;
        },
        lift: () => {
            for (const [path, mode] of [...modes].reverse()) {
                try {
                    chmodSync(path, mode);
                } catch {
                    // Gone.
                }
            }
            return `the former modes on ${modes.size} entries`;
        },
    },
    full: {
        lay: () => {
            writeFileSync(flagFile, "f");
            return `the shim answers ENOSPC under ${shimEnv.H243_FAULT_ROOT}; loaded in the daemon: ${shimLoaded()}`;
        },
        lift: () => {
            rmSync(flagFile, { force: true });
            return "the shim passes every call again";
        },
    },
    rofs: {
        lay: () => {
            writeFileSync(flagFile, "r");
            return `the shim answers EROFS under ${shimEnv.H243_FAULT_ROOT}; loaded in the daemon: ${shimLoaded()}`;
        },
        lift: () => {
            rmSync(flagFile, { force: true });
            return "the shim passes every call again";
        },
    },
    memoryoff: {
        reopen: true,
        lay: () => {
            memoryEnabled = false;
            return "memory.enabled false in the user's file, read where the harness opens again";
        },
        lift: () => {
            memoryEnabled = true;
            return "memory.enabled true again, read where the harness opens again";
        },
    },
    "summarizer-refuses": summarizer("refuse"),
    "summarizer-times-out": summarizer("timeout"),
    "summarizer-nonsense": summarizer("nonsense"),
};

interface Pass {
    at: number;
    decision?: string;
    served_from?: string;
    applied?: boolean;
    elapsed_ms?: number;
    daemon_ms?: number;
}

interface TurnRecord {
    phase: string;
    n: number;
    at: number;
    ok: boolean;
    error?: string;
    /** From the prompt's send to the arrival of the turn's model request; null where none arrived. */
    reqMs: number | null;
    /** From the prompt's send to the harness's word that the turn is over, or to the failure. */
    ansMs: number;
    /** How many model requests carried the turn's text. */
    sent: number;
    /** The request holds a project-memory block, and the block holds the made-up rule. */
    hasBlock: boolean;
    ruleInBlock: boolean;
    answer: string;
    notices: Notice[];
    /** What the plugin's log says of the passes in the turn's time. */
    passes: Pass[];
}

let sample = "";

async function turn(term: Term, phase: string, n: number, midTurn?: () => Promise<void>, text?: string): Promise<TurnRecord> {
    const nonce = `${phase}-${n}-${Math.random().toString(36).slice(2, 8)}`;
    const before = peer.requests.length;
    const arrived = () =>
        peer.requests
            .slice(before)
            .filter((request) => request.caller === "conversation" && request.status === 200)
            .filter((request) => !request.system.includes("You are a title generator"))
            .filter((request) => (request.request?.lastUser ?? "").includes(nonce));
    let ok = true;
    let error: string | undefined;
    let answerText = "";
    if (midTurn) model.holdConversationMs = 1_500;
    const at = Date.now();
    const pending = term.say(`${text ?? "Please answer turn"} ${nonce}.`, TURN_MS).then(
        (answer) => {
            answerText = answer;
        },
        (cause: unknown) => {
            ok = false;
            error = String(cause instanceof Error ? cause.message : cause).slice(0, 500);
        },
    );
    if (midTurn) {
        const deadline = Date.now() + 30_000;
        while (arrived().length === 0 && Date.now() < deadline) await Bun.sleep(5);
        await Bun.sleep(300);
        await midTurn();
    }
    await pending;
    model.holdConversationMs = 0;
    const ansMs = Date.now() - at;
    const main = arrived();
    const first = main[0];
    const wire = first ? `${first.request?.system}\n${first.request?.messages}` : "";
    const blocks = wire.match(/<project-memory>[\s\S]*?<\/project-memory>/g) ?? [];
    if (first && phase === "healthy" && n === 2) sample = wire.slice(0, 20_000);
    return {
        phase,
        n,
        at,
        ok,
        error,
        reqMs: first ? (arrivals.get(first) as number) - at : null,
        ansMs,
        sent: main.length,
        hasBlock: blocks.length > 0,
        ruleInBlock: blocks.some((block) => block.includes(MARKER)),
        answer: answerText.slice(0, 60),
        notices: [],
        passes: [],
    };
}

async function waitFor<T>(what: string, probe: () => Promise<T | undefined> | T | undefined, ms: number): Promise<T> {
    const deadline = Date.now() + ms;
    for (;;) {
        const got = await probe();
        if (got !== undefined) return got;
        if (Date.now() > deadline) throw new Error(`${what} did not come within ${ms} ms`);
        await Bun.sleep(250);
    }
}

function passesOf(log: string): Pass[] {
    const passes: Pass[] = [];
    for (const line of log.split("\n")) {
        const match = /^\[([^\]]+)\] .*? fact pass (\{.*\})\s*$/.exec(line);
        if (!match) continue;
        try {
            passes.push({ at: Date.parse(match[1] as string), ...(JSON.parse(match[2] as string) as object) });
        } catch {
            // A line cut short.
        }
    }
    return passes;
}

async function main(): Promise<void> {
    const fault = FAULTS[state];
    if (!fault) throw new Error(`no state ${state}; one of ${Object.keys(FAULTS).join(", ")}`);
    const out: Record<string, unknown> = {
        harness: harnessName,
        state,
        dataDir: root.dataDir,
        gaps: { healthy: HEALTHY_GAP_MS, fault: FAULT_GAP_MS },
        inputTokens: INPUT_TOKENS,
        plugins: DIST ?? "the checkout's own build",
    };
    const turns: TurnRecord[] = [];
    const notes: string[] = [];
    const rows: string[] = [];
    const note = (text: string) => notes.push(`${new Date().toISOString()} ${text}`);
    let term: Term | undefined;
    const open = async () => {
        term = harnessName === "pi" ? await openPi() : await openOpenCode();
        return term;
    };
    const close = async () => {
        if (!term) return;
        rows.push(...((await term.rows?.().catch((cause: unknown) => [String(cause)])) ?? []));
        await term.dispose().catch((cause: unknown) => console.error("the harness did not end:", cause));
        term = undefined;
    };
    const captured = () => peer.requests.filter((request) => request.caller === "memory_capture" && request.status === 200).length;
    try {
        // A first session starts the daemon, types the rule and is closed: the session that is measured never
        // held the rule's text, so the rule reaches its requests through the project-memory block alone.
        const seeding = await open();
        note("seeding harness open");
        // A start that ran out of time is asked for again by the next message, so the person goes on typing.
        for (let n = 1; n <= 40; n++) {
            turns.push(await turn(seeding, "seed", n));
            const up = () => (existsSync(host.connectionFile) ? true : undefined);
            if (await waitFor("the connection file", up, 15_000).catch(() => false)) break;
        }
        if (!existsSync(host.connectionFile)) throw new Error("the daemon did not come up behind 40 messages");
        await Bun.sleep(2_000);
        const before = captured();
        await seeding.say(MARKER, TURN_MS);
        await waitFor("the extraction of the typed rule", () => (captured() > before ? true : undefined), 180_000).catch(
            (cause: unknown) => note(String(cause)),
        );
        await Bun.sleep(2_000);
        note(`rule typed; extractions answered: ${captured()}`);
        await close();
        let opened = await open();
        note("measured harness open");
        for (let n = 1; n <= 12; n++) {
            const taken = await turn(opened, "warmup", n);
            turns.push(taken);
            if (taken.ruleInBlock && n >= 3) break;
            await Bun.sleep(500);
        }
        out.layout = { pids: daemonPids(), sockets: find(root.dataDir, (_path, kind) => kind === "socket") };
        for (let n = 1; n <= TURNS; n++) {
            await Bun.sleep(HEALTHY_GAP_MS);
            turns.push(await turn(opened, "healthy", n));
        }
        const lay = async () => note(`lay: ${await fault.lay()}`);
        if (fault.reopen) {
            await close();
            await lay();
            opened = await open();
        } else if (!fault.midTurn) await lay();
        let failures = 0;
        for (let n = 1; n <= TURNS && failures < 3; n++) {
            await Bun.sleep(FAULT_GAP_MS);
            const taken = await turn(opened, "fault", n, fault.midTurn && n === 1 ? lay : undefined);
            turns.push(taken);
            failures = taken.ok ? 0 : failures + 1;
        }
        if (fault.reopen) await close();
        note(`lift: ${await fault.lift()}`);
        if (fault.reopen) opened = await open();
        failures = 0;
        for (let n = 1; n <= RECOVERY && failures < 3; n++) {
            await Bun.sleep(FAULT_GAP_MS);
            const taken = await turn(opened, "recovery", n);
            turns.push(taken);
            failures = taken.ok ? 0 : failures + 1;
        }
        await Bun.sleep(Number(process.env.HOLD_MS ?? 1_500));
    } catch (cause) {
        note(`the cell broke off: ${cause instanceof Error ? (cause.stack ?? cause.message) : String(cause)}`.slice(0, 3000));
    } finally {
        slowLoop?.kill();
        signal("SIGCONT");
        const hostLog = host.hostLog();
        await close();
        const log = existsSync(logPath) ? readFileSync(logPath, "utf8") : "";
        const passes = passesOf(log);
        turns.forEach((taken, index) => {
            const until = turns[index + 1]?.at ?? Number.POSITIVE_INFINITY;
            taken.notices = notices.filter((notice) => notice.at >= taken.at && notice.at < until);
            taken.passes = passes.filter((pass) => pass.at >= taken.at && pass.at < until);
        });
        const callers = new Map<string, number>();
        for (const request of peer.requests) {
            const key = `${request.caller ?? "none"} ${request.status}`;
            callers.set(key, (callers.get(key) ?? 0) + 1);
        }
        out.turns = turns;
        out.noticesAheadOfTurns = notices.filter((notice) => notice.at < (turns[0]?.at ?? 0));
        out.notes = notes;
        out.modelCalls = Object.fromEntries(callers);
        out.sample = sample;
        out.pluginLog = log.slice(-600_000);
        out.hostLog = hostLog;
        out.sessionRows = rows;
        mkdirSync(dirname(resolve(outPath)), { recursive: true });
        writeFileSync(outPath, JSON.stringify(out, null, 1));
        try {
            FAULTS.readonly?.lift();
        } catch {
            // Nothing was laid.
        }
        if (OTHER_PAYLOAD && state === "otherdaemon") console.log(`stop other: ${launch(OTHER_PAYLOAD, ["stop"])}`);
        console.log(`stop: ${launch(PAYLOAD, ["stop"])}`);
        for (const pid of daemonPids()) process.kill(pid, "SIGKILL");
        await front?.stop().catch(() => undefined);
        await peer.stop().catch(() => undefined);
        install.remove();
        if (process.env.KEEP !== "1") {
            spawnSync("rm", ["-rf", base]);
            if (piEnv) spawnSync("rm", ["-rf", piEnv.baseDir]);
        }
    }
}

await main();
process.exit(0);
