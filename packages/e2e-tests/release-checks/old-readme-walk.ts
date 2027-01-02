/**
 * Seat h622's walk (outside, use, usability): twenty sentences of the README of the release `eidnara-2026.12.29`, each done
 * as written with a build of a later tree on a data root that the release's own packages filled, for Pi or for OpenCode.
 *
 * `bun release-checks/old-readme-walk.ts Pi|OpenCode FROM TO OUT`: FROM and TO are directories in which `npm install`
 * installed the release's and the later build's five tarballs; OUT takes `walk.jsonl`, one line a step with what was done
 * and what was seen word for word. The model is the scripted Bedrock peer of this tree; no provider is asked.
 *
 * It asserts nothing: a sentence's verdict is read from the lines. A step that throws is written down and the walk goes on.
 *
 * Run it from `packages/e2e-tests` with the pinned Node.js, OpenCode and `openssl` on `PATH`, and `TMPDIR` at a directory of
 * the run's own: each harness gets a home under it, which the walk takes away at its end. Five variables choose the way:
 * - `WALK_STOPS=1`: the update by the two stops of the README's steps 3 and 5; without it the old daemon is left running,
 *   a harness is opened too early, and `eidnara daemon restart` takes the place of the stops.
 * - `WALK_SETUP=1`: the harness's step of the README ahead of the first session and again as step 6 of the update:
 *   `eidnara doctor --force` for Pi and `eidnara setup` at a pseudo terminal, with Enter at each question.
 * - `WALK_BOTH_ON=from|to`: a walk of its own with one build alone, for OpenCode: a summarizer named in the person's file
 *   beside OpenCode's own compaction, what a session is given and told there, and the way back by setup.
 *   `WALK_NO_KEY=1` beside it leaves `opencode.json` with no word of compaction, which is OpenCode's own default.
 * - `WALK_OFF_ON=from|to`: a walk of its own with one build alone: the README's section "Turning Eidnara off" done whole,
 *   with the harness's own compaction set back in its step 3, and Eidnara then turned on again by changing the file.
 * - `WALK_TERMINAL=from|to|to-bare|refused`: a walk of its own: the harness at a pseudo terminal. With `from` and `to`
 *   one build alone, where a summarizer is named beside the harness's own compaction: what opens by itself, and Enter, Esc
 *   and the typed word yes at it; `to-bare` runs no `eidnara setup`, so OpenCode has no terminal plugin of Eidnara's.
 *   With `refused` the later build's packages over the release's running daemon, as behind an update with no stop:
 *   what the terminal draws of the refused start, ahead of a typed message and behind two.
 */
import { spawn, spawnSync } from "node:child_process";
import {
    appendFileSync,
    cpSync,
    existsSync,
    mkdirSync,
    readdirSync,
    readFileSync,
    readlinkSync,
    realpathSync,
    rmSync,
    writeFileSync,
} from "node:fs";
import { dirname, join } from "node:path";
import { ensurePiInstall, piClosureEntrypoint } from "../src/bedrock-peer/harness-runtime";
import {
    AWS_ENV,
    CREDENTIALS,
    isolateProviderEnv,
    MODEL,
    MODEL_REF,
} from "../src/bedrock-peer/scenario";
import {
    BedrockPeer,
    type CapturedBedrockRequest,
    type ToolCall,
} from "../src/bedrock-peer/server";
import { startTlsFront } from "../src/bedrock-peer/tls-front";
import { Ends, Install, Store } from "../src/installed-update";
import {
    createIsolatedEnv,
    openCodeChildEnv,
    spawnOpencode,
    userEidnaraConfigPath,
    writeConfigs as writeOpenCodeConfigs,
} from "../src/opencode-runner/spawn";
import { PiRpcClient } from "../src/pi-runner/rpc-client";
import {
    childEnv,
    createPiIsolatedEnv,
    type PiRunnerOptions,
    writeConfigs as writePiConfigs,
} from "../src/pi-runner/spawn";
import { memoryBlock, requestsFor, scriptedCaptures, standingRules } from "../src/standing-rules";
import { answerAtTerminal } from "../src/terminal-answers";

type Harness = "Pi" | "OpenCode";
const [HARNESS, FROM, TO, OUT] = process.argv.slice(2) as [Harness, string, string, string];
if (!["Pi", "OpenCode"].includes(HARNESS) || !FROM || !TO || !OUT) {
    console.error("usage: bun release-checks/old-readme-walk.ts Pi|OpenCode FROM TO OUT");
    process.exit(2);
}
mkdirSync(OUT, { recursive: true });
const WALK = join(OUT, "walk.jsonl");
const WINDOW = 30_000;
const TURN_MS = 300_000;
const START_MS = 240_000;

const plain = (typed: string) => ({ typed, quote: typed, stated: typed });
/** Typed under the release and kept. */
const R1 = plain("Name every temporary file with the prefix zq17.");
/** Typed under the release and marked stale under the later build. */
const R2 = plain("Keep every migration script under the folder db/moves.");
/** Typed under the later build with no switch set. */
const R3 = plain("Write every commit subject in the imperative mood.");
/** Typed while `memory.auto_capture` is false. */
const R4 = plain("Sort the imports of every module by name.");
/** Typed while `enabled` is false. */
const R5 = plain("Print every timestamp in UTC.");
/** Typed under the release and marked stale there. */
const R6 = plain("Run the linter before every push.");
/** Typed under the release while `enabled` was false. */
const R7 = plain("Wrap every shell script in strict mode.");
/** Typed under the release while `memory.auto_capture` was false. */
const R8 = plain("Keep every test file beside its module.");
/** A rule of the release and its correction there. */
const R9 = plain("Name every log file with the prefix kx42.");
const R10 = plain("Name every log file with the prefix kx43.");
/** Forty-five small rules of the release, more than a block of 500 tokens holds. */
const MANY = Array.from({ length: 45 }, (_, index) =>
    plain(`Keep the widget number ${index + 101} in the crate w${index + 101}.`),
);
const RULES = [R1, R2, R3, R4, R5, R6, R7, R8, R9, ...MANY];
const M1 = "The staging database is called quartz-lake.";
const M2 = "The release checklist lives in docs/ship-list.md.";
/** What the agent is asked to write in the session whose start was refused. */
const REFUSED = "The canary host is called amber-finch.";

/** What `eidnara setup` leaves a person who named a summarizer and turned no switch. */
let OWN_FILE: Record<string, unknown> = { history_summarizer: { model: MODEL_REF } };

let seq = 0;
function note(step: string, seen: Record<string, unknown>): void {
    seq += 1;
    const line = { n: seq, at: new Date().toISOString(), harness: HARNESS, step, ...seen };
    appendFileSync(WALK, `${JSON.stringify(line)}\n`);
    console.log(`[walk ${HARNESS} ${seq}] ${step}: ${JSON.stringify(seen).slice(0, 1_500)}`);
}

async function attempt<T>(step: string, body: () => Promise<T>): Promise<T | undefined> {
    try {
        return await body();
    } catch (error) {
        note(step, {
            threw: String(error instanceof Error ? (error.stack ?? error.message) : error).slice(
                0,
                3_000,
            ),
        });
        return undefined;
    }
}

const sleep = (ms: number) => Bun.sleep(ms);
async function until(
    what: string,
    probe: () => boolean | Promise<boolean>,
    ms: number,
): Promise<boolean> {
    for (const end = Date.now() + ms; Date.now() < end; await sleep(500))
        if (await probe()) return true;
    note(`waited in vain for ${what}`, { ms });
    return false;
}

function hostsOf(dataDir: string): { pid: number; exe: string }[] {
    const root = `${realpathSync(dataDir)}/`;
    return readdirSync("/proc").flatMap((name) => {
        if (!/^\d+$/.test(name)) return [];
        try {
            const exe = readlinkSync(`/proc/${name}/exe`);
            return exe.startsWith(root) && exe.includes("eidnara-host")
                ? [{ pid: Number(name), exe }]
                : [];
        } catch {
            return [];
        }
    });
}

/** The tools that each conversation request offered, and the whole bodies, which the peer's own record cuts. */
const bodies: { at: number; tools: unknown[]; body: string }[] = [];

interface Open {
    readonly session: string;
    readonly sessionId: string;
    /** What the person was told since it opened: Pi's notices and OpenCode's toasts. */
    readonly told: string[];
    /** Every request of Pi's for a dialog, a notice or a status line, as it came. */
    readonly ui: unknown[];
    prompt(text: string): Promise<void>;
    /** One of Eidnara's commands typed into the session, and what came back. */
    command(name: string, args: string): Promise<string>;
    log(): string;
    /** All that the plugin logged for this opening. */
    wholeLog(): string;
    close(): Promise<void>;
}

interface Home {
    readonly dataDir: string;
    readonly workdir: string;
    readonly settingsFile: string;
    open(session?: string): Promise<Open>;
    /** The environment of the harness, cut to what the README names for a command of `eidnara`. */
    shell(): Record<string, string>;
    /** A command of Pi's print mode in a session of its own, or in `session`: standard output and error. */
    print?(text: string, session?: string): Promise<string>;
    /** Puts another extension with a tool named `todowrite` beside Eidnara in Pi, or takes it away. */
    rival?(on: boolean): string;
    /** All of the environment that the harness runs in. */
    fullEnv(): Record<string, string>;
    /** The directories that hold the person's and the harness's settings. */
    settingsDirs(): string[];
    /** Turns the harness's own compaction on or off in the harness's own settings, and answers what those say of it now. */
    ownCompaction(on: boolean | undefined): unknown;
    /** How often the harness itself compacted `session`, by the harness's own record, where that can be read. */
    ownCompactions?(session: string): number;
    /** Keeps the plugin's logs in `out` and takes the home's directories away, the data root among them. */
    clear(out: string): void;
}

const NAMED =
    /^(?:PATH|HOME|XDG_DATA_HOME|XDG_CONFIG_HOME|[A-Z0-9_]+_API_KEY|AWS_[A-Z0-9_]+|(?:https?|all|no)_proxy|NODE_EXTRA_CA_CERTS|SSL_CERT_(?:FILE|DIR))$/;
const named = (env: Record<string, string>): Record<string, string> =>
    Object.fromEntries(
        Object.entries(env).filter(([name]) => NAMED.test(name) || NAMED.test(name.toLowerCase())),
    );
const textOf = (file: string): string => (existsSync(file) ? readFileSync(file, "utf8") : "");

function piHome(install: Install, peer: BedrockPeer, command: string): Home {
    const { dataDir, workdir } = createIsolatedEnv();
    const env = { ...createPiIsolatedEnv(), dataDir, workdir, pluginDir: install.package("pi") };
    const options = (): PiRunnerOptions & { command: string } => ({
        mockProviderURL: "",
        env,
        command,
        modelContextLimit: WINDOW,
        bedrock: {
            model: MODEL,
            env: { ...AWS_ENV, AWS_ENDPOINT_URL_BEDROCK_RUNTIME: peer.h2Url },
        },
        eidnaraConfig: {},
    });
    writePiConfigs(env, options());
    const settingsFile = userEidnaraConfigPath(env);
    writeFileSync(settingsFile, `${JSON.stringify(OWN_FILE, null, 2)}\n`);
    const logFile = join(env.baseDir, "eidnara.log");
    const child = () => childEnv(env, options());
    return {
        dataDir,
        workdir,
        settingsFile,
        shell: () => named(child()),
        fullEnv: child,
        settingsDirs: () => [env.configDir, env.agentDir],
        rival(on) {
            const file = join(env.agentDir, "extensions", "other-todo.ts");
            if (!on) {
                rmSync(file, { force: true });
                return "taken away";
            }
            writeFileSync(
                file,
                [
                    "export default function (pi: any) {",
                    "    pi.registerTool({",
                    '        name: "todowrite",',
                    '        label: "Other todos",',
                    '        description: "The to-do list of another extension.",',
                    '        parameters: { type: "object", properties: { todos: { type: "array", items: { type: "object" } } }, required: ["todos"] },',
                    "        async execute() {",
                    '            return { content: [{ type: "text", text: "the other extension kept the list" }], details: undefined };',
                    "        },",
                    "    });",
                    "}",
                    "",
                ].join("\n"),
            );
            return file;
        },
        ownCompaction(on) {
            const file = join(env.agentDir, "settings.json");
            const settings = JSON.parse(readFileSync(file, "utf8"));
            settings.compaction = { enabled: on };
            writeFileSync(file, JSON.stringify(settings, null, 2));
            return { file: "Pi settings.json", compaction: settings.compaction };
        },
        ownCompactions: (session) =>
            textOf(session)
                .split("\n")
                .filter((line) => /"type":\s*"compaction"/.test(line)).length,
        clear(out) {
            mkdirSync(out, { recursive: true });
            if (existsSync(logFile)) cpSync(logFile, join(out, "eidnara.log"));
            for (const dir of [env.baseDir, dirname(dataDir)])
                rmSync(dir, { recursive: true, force: true });
        },
        async print(text, session) {
            const args = [command, ...(session ? ["--session", session] : []), "-p", text];
            const ran = spawn("node", args, {
                cwd: workdir,
                env: child(),
                stdio: ["ignore", "pipe", "pipe"],
            });
            let out = "";
            for (const stream of [ran.stdout, ran.stderr])
                stream.on("data", (chunk) => (out += String(chunk)));
            const timer = setTimeout(() => ran.kill("SIGKILL"), 120_000);
            await new Promise<void>((resolve) => ran.once("close", () => resolve()));
            clearTimeout(timer);
            return `exit ${ran.exitCode}\n${out}`;
        },
        async open(sessionFile) {
            const told: string[] = [];
            const ui: unknown[] = [];
            const rpc = new PiRpcClient({ ...options(), sessionFile, keepsConfigs: true });
            rpc.onEvent((event) => {
                if (event.type !== "extension_ui_request") return;
                ui.push(event);
                if (event.method === "notify") told.push(String(event.message));
            });
            const log = () => `${rpc.getStderr().slice(-3_000)}\n${textOf(logFile).slice(-6_000)}`;
            await rpc.start();
            const { data } = await rpc.sendCommand<{ sessionId?: string; sessionFile?: string }>(
                "get_state",
                {},
                { timeoutMs: TURN_MS },
            );
            if (!data?.sessionId || !data.sessionFile) {
                await rpc.shutdown();
                throw new Error(`Pi opened no session\n${log()}`);
            }
            return {
                session: data.sessionFile,
                sessionId: data.sessionId,
                told,
                ui,
                log,
                wholeLog: () => `${rpc.getStderr()}\n${textOf(logFile)}`,
                close: () => rpc.shutdown(30_000),
                async prompt(text) {
                    const end = rpc.waitForEvent(({ type }) => type === "agent_end", {
                        timeoutMs: TURN_MS,
                        label: "agent_end",
                    });
                    const [response] = await Promise.all([
                        rpc.sendCommand("prompt", { message: text }, { timeoutMs: TURN_MS }),
                        end,
                    ]);
                    if (!response.success) throw new Error(`Pi took no prompt: ${response.error}`);
                },
                // In RPC mode a command's answer is a notice; a dialog is a request that nobody answers here.
                async command(name, args) {
                    const before = ui.length;
                    const sent = rpc
                        .sendCommand(
                            "prompt",
                            { message: `/${name}${args ? ` ${args}` : ""}` },
                            { timeoutMs: 60_000 },
                        )
                        .then((response) => ({ success: response.success, error: response.error }))
                        .catch((error) => ({ success: false, error: String(error) }));
                    await until("an answer of the command", () => ui.length > before, 20_000);
                    await sleep(1_500);
                    const response = await Promise.race([
                        sent,
                        sleep(5_000).then(() => ({
                            success: undefined,
                            error: "no response to the prompt yet",
                        })),
                    ]);
                    return JSON.stringify({ ...response, ui: ui.slice(before) });
                },
            };
        },
    };
}

interface OpencodeClient {
    session: {
        create(args: unknown): Promise<{ data?: { id: string } }>;
        prompt(args: unknown): Promise<{ error?: unknown }>;
        command(args: unknown): Promise<{ error?: unknown }>;
    };
    event: {
        subscribe(args: unknown): Promise<{
            stream: AsyncIterable<{
                type?: string;
                properties?: { title?: string; message?: string };
            }>;
        }>;
    };
}

async function openCodeHome(install: Install, peer: BedrockPeer, ends: Ends): Promise<Home> {
    const front = await startTlsFront(peer);
    ends.add(front.stop);
    const env = createIsolatedEnv();
    const base = dirname(env.dataDir);
    let opened = 0;
    let logFile = join(base, "eidnara-0.log");
    const options = () => ({
        mockProviderURL: "",
        existingEnv: env,
        provisionHost: false,
        pluginEntry: install.package("opencode"),
        modelContextLimit: WINDOW,
        bedrock: { region: CREDENTIALS.region, model: MODEL },
        eidnaraConfig: {},
        openCodeConfigExtra: {},
        extraEnv: { ...AWS_ENV, ...front.env, EIDNARA_LOG_PATH: logFile },
    });
    writeOpenCodeConfigs(env, "", options());
    const settingsFile = userEidnaraConfigPath(env);
    writeFileSync(settingsFile, `${JSON.stringify(OWN_FILE, null, 2)}\n`);
    let seenShell: Record<string, string> | undefined;
    return {
        dataDir: env.dataDir,
        workdir: env.workdir,
        settingsFile,
        fullEnv: () => openCodeChildEnv(env, { fixtureKey: false, extraEnv: options().extraEnv }),
        settingsDirs: () => [env.configDir],
        ownCompaction(on) {
            const file = join(env.configDir, "opencode.json");
            const settings = JSON.parse(readFileSync(file, "utf8"));
            // With no word of it in the file, OpenCode goes by its own default.
            if (on === undefined) delete settings.compaction;
            else settings.compaction = { auto: on, prune: on };
            writeFileSync(file, JSON.stringify(settings, null, 2), { mode: 0o600 });
            return { file: "opencode.json", compaction: settings.compaction };
        },
        clear(out) {
            mkdirSync(out, { recursive: true });
            for (const name of readdirSync(base))
                if (/^eidnara-\d+\.log$/.test(name)) cpSync(join(base, name), join(out, name));
            rmSync(base, { recursive: true, force: true });
        },
        shell() {
            if (!seenShell) throw new Error("no OpenCode of this home was seen yet");
            return seenShell;
        },
        async open(session) {
            opened += 1;
            logFile = join(base, `eidnara-${opened}.log`);
            const mine = logFile;
            const told: string[] = [];
            const opencode = await spawnOpencode({ ...options(), keepsConfigs: true });
            if (opencode.pid !== undefined)
                seenShell = named(
                    Object.fromEntries(
                        readFileSync(`/proc/${opencode.pid}/environ`, "utf8")
                            .split("\0")
                            .filter((entry) => entry.includes("="))
                            .map((entry) => [
                                entry.slice(0, entry.indexOf("=")),
                                entry.slice(entry.indexOf("=") + 1),
                            ]),
                    ),
                );
            const log = () => `${opencode.stderr().slice(-3_000)}\n${textOf(mine).slice(-6_000)}`;
            const ended = new AbortController();
            const close = async (): Promise<void> => {
                ended.abort();
                await opencode.kill();
            };
            try {
                const { createOpencodeClient } = await import("@opencode-ai/sdk");
                const client = createOpencodeClient({
                    baseUrl: opencode.url,
                }) as unknown as OpencodeClient;
                const query = { directory: env.workdir };
                const events = await client.event.subscribe({ query, signal: ended.signal });
                void (async () => {
                    for await (const { type, properties } of events.stream)
                        if (type === "tui.toast.show")
                            told.push(`${properties?.title ?? ""}: ${properties?.message ?? ""}`);
                })().catch(() => undefined);
                const id = session ?? (await client.session.create({ query })).data?.id;
                if (!id) throw new Error("OpenCode began no session");
                return {
                    session: id,
                    sessionId: id,
                    told,
                    ui: [],
                    log,
                    wholeLog: () => `${opencode.stderr()}\n${textOf(mine)}`,
                    close,
                    async prompt(text) {
                        const { error } = await client.session.prompt({
                            path: { id },
                            query,
                            body: {
                                model: { providerID: "amazon-bedrock", modelID: MODEL },
                                parts: [{ type: "text", text }],
                            },
                        });
                        if (error)
                            throw new Error(`OpenCode took no prompt: ${JSON.stringify(error)}`);
                    },
                    async command(name, args) {
                        const { error } = await client.session.command({
                            path: { id },
                            query,
                            body: { command: name, arguments: args, model: MODEL_REF },
                        });
                        return typeof error === "string"
                            ? error
                            : `no text: ${JSON.stringify(error)}`;
                    },
                };
            } catch (error) {
                await close().catch(() => undefined);
                throw new Error(`${error}\n${log()}`, { cause: error });
            }
        },
    };
}

/** The tool mode's launch of the release's README (line 1178), for the project of this home, and what `tools/list` answers. */
async function toolMode(
    hostBinary: string,
    env: Record<string, string>,
    workdir: string,
    find?: string,
    call?: { name: string; arguments: unknown },
) {
    const bind = {
        request_id: "launch",
        versions: [1],
        workspace: "ws-1",
        principal: "me",
        host_session: `tools-${Date.now()}`,
        sources: ["memory"],
        operations: ["find", "read"],
        directory: workdir,
        existing_project: true,
    };
    const child = spawn(hostBinary, ["gateway", "--tools", JSON.stringify(bind)], {
        env,
        stdio: ["pipe", "pipe", "pipe"],
    });
    let out = "";
    let err = "";
    child.stdout.on("data", (chunk) => (out += String(chunk)));
    child.stderr.on("data", (chunk) => (err += String(chunk)));
    const send = (message: unknown) => child.stdin.write(`${JSON.stringify(message)}\n`);
    const answers = () =>
        out
            .split("\n")
            .filter((line) => line.trim().length > 0)
            .map((line) => {
                try {
                    return JSON.parse(line);
                } catch {
                    return undefined;
                }
            });
    const answerTo = async (id: number) => {
        for (const end = Date.now() + 8_000; Date.now() < end; await sleep(200)) {
            const found = answers().find((message) => message?.id === id);
            if (found) return found;
        }
        return undefined;
    };
    send({
        jsonrpc: "2.0",
        id: 1,
        method: "initialize",
        params: {
            protocolVersion: "2025-11-25",
            capabilities: {},
            clientInfo: { name: "h622-walk", version: "0" },
        },
    });
    await answerTo(1);
    send({ jsonrpc: "2.0", method: "notifications/initialized" });
    send({ jsonrpc: "2.0", id: 2, method: "tools/list" });
    const listedTools = await answerTo(2);
    const tools = (listedTools?.result?.tools ?? []) as { name: string; description?: string }[];
    let found: unknown;
    let read: unknown;
    if (find) {
        send({
            jsonrpc: "2.0",
            id: 3,
            method: "tools/call",
            params: {
                name: "memory_find",
                arguments: { query: find, sources: ["memory"], limit: 5 },
            },
        });
        const answer = await answerTo(3);
        const text = answer?.result?.content?.[0]?.text as string | undefined;
        found = text ?? answer;
        try {
            const pointer = JSON.parse(text ?? "{}").results?.[0];
            if (pointer) {
                send({
                    jsonrpc: "2.0",
                    id: 4,
                    method: "tools/call",
                    params: {
                        name: "memory_read",
                        arguments: {
                            source: pointer.source,
                            key: pointer.key,
                            revision: pointer.revision,
                        },
                    },
                });
                const got = await answerTo(4);
                read = got?.result?.content?.[0]?.text ?? got;
            }
        } catch {
            // The answer of the Find stands as it came.
        }
    }
    let called: unknown;
    if (call) {
        send({ jsonrpc: "2.0", id: 5, method: "tools/call", params: call });
        called = await answerTo(5);
    }
    child.stdin.end();
    await Promise.race([
        new Promise<void>((resolve) => child.once("close", () => resolve())),
        sleep(5_000),
    ]);
    if (child.exitCode === null) child.kill("SIGKILL");
    return {
        exit: child.exitCode,
        tools: tools.map(({ name }) => name),
        descriptions: tools.map(
            ({ name, description }) => `${name}: ${(description ?? "").slice(0, 400)}`,
        ),
        find: found,
        read,
        called,
        stderr: err.slice(-2_000),
    };
}

/** The ids that an answer of the list names, each with the text that stands between it and the next id. */
function listed(answer: string): { id: string; around: string }[] {
    const found = [...answer.matchAll(/mem_[0-9a-f]{32}/g)];
    return found.map((match, index) => ({
        id: match[0],
        around: answer.slice(match.index ?? 0, found[index + 1]?.index ?? answer.length),
    }));
}

const ends = new Ends();

async function main(): Promise<void> {
    ends.add(isolateProviderEnv());
    const peer = new BedrockPeer(CREDENTIALS);
    await peer.start();
    ends.add(() => peer.stop());
    peer.captures = [
        ...scriptedCaptures(RULES),
        { category: "PROJECT_RULES", quote: R10.typed, replaces: "kx42" },
    ];
    const handle = (
        peer as unknown as { handle: (transport: string, received: { body: Buffer }) => unknown }
    ).handle.bind(peer);
    (peer as unknown as { handle: unknown }).handle = (
        transport: string,
        received: { body: Buffer },
    ) => {
        try {
            const body = JSON.parse(received.body.toString("utf8"));
            bodies.push({
                at: peer.requests.length,
                tools: body?.toolConfig?.tools ?? [],
                body: received.body.toString("utf8"),
            });
        } catch {
            // The peer answers a malformed body itself.
        }
        return handle(transport, received);
    };
    const script: { trigger: string; call: ToolCall; used: boolean }[] = [];
    /** While it holds, the model reports the size of each request as it is, a token for four characters. */
    let sized = false;
    peer.says = (caller, request) => {
        if (sized && caller === "conversation")
            peer.conversationInputTokens = Math.ceil(
                (request.system.length + request.messages.length) / 4,
            );
        if (caller !== "conversation" || request.system.includes("You are a title generator"))
            return undefined;
        const next = script.find(
            ({ trigger, used }) => !used && request.lastUser.includes(trigger),
        );
        if (!next) return undefined;
        next.used = true;
        return next.call;
    };
    let held: (() => void)[] | undefined;
    peer.holds = (captured) =>
        held && captured.caller === "memory_capture"
            ? new Promise<void>((resolve) => held?.push(resolve))
            : undefined;

    const install = new Install();
    ends.add(() => install.remove());
    install.replaceWith(FROM);
    const manifest = (release: string) =>
        spawnSync(
            "sha256sum",
            [join(release, "node_modules/@eidnara/host-linux-x64-gnu/payload-manifest.json")],
            { encoding: "utf8" },
        ).stdout.trim();
    note("0 the two builds", { from: manifest(FROM), to: manifest(TO) });
    const piCommand = HARNESS === "Pi" ? piClosureEntrypoint(ensurePiInstall()) : "";
    const home =
        HARNESS === "Pi"
            ? piHome(install, peer, piCommand)
            : await openCodeHome(install, peer, ends);
    const store = new Store(home.dataDir);
    ends.add(() =>
        install
            .stopDaemon(home.dataDir)
            .catch((error) => note("the last stop", { threw: String(error) })),
    );
    note("0 the home", {
        dataDir: home.dataDir,
        workdir: home.workdir,
        settingsFile: home.settingsFile,
        ownFile: textOf(home.settingsFile),
    });

    const cli = (args: string[], env: Record<string, string> = home.shell()) => {
        const ran = spawnSync("node", [join(install.package("cli"), "dist/index.js"), ...args], {
            encoding: "utf8",
            timeout: 240_000,
            env,
            cwd: home.workdir,
        });
        return {
            exit: ran.status,
            stdout: ran.stdout.slice(0, 6_000),
            stderr: ran.stderr.slice(0, 3_000),
        };
    };
    const hostBinary = () =>
        join(install.package("host-linux-x64-gnu"), "payload/bin/eidnara-host");
    const setOwnFile = (value: Record<string, unknown>) => {
        writeFileSync(home.settingsFile, `${JSON.stringify(value, null, 2)}\n`);
        note("the person's own file now", { file: textOf(home.settingsFile) });
    };
    const seenIn = (request: CapturedBedrockRequest | undefined) => {
        if (!request) return { request: "none reached the peer" };
        const block = memoryBlock(request);
        const all = `${request.request?.system ?? ""}\n${request.request?.messages ?? ""}`;
        return {
            blockBytes: block.length,
            block,
            messagesBytes: (request.request?.messages ?? "").length,
            fillers: [
                ...new Set(
                    (request.request?.messages ?? "").match(/Filler \d+: ballast words ballast/g) ??
                        [],
                ),
            ].length,
            rules: standingRules(request),
            holds: Object.fromEntries(
                [...RULES.map(({ typed }) => typed), M1, M2].map((text) => [
                    text,
                    { inBlock: block.includes(text), anywhere: all.includes(text) },
                ]),
            ),
            tools: [...request.toolNames],
            sessionHistory: /<session-history(?:-since)?>[\s\S]*?## \d+-\d+ /.test(
                request.request?.messages ?? "",
            ),
        };
    };
    let marks = 0;
    /** One typed message behind a mark in a paragraph of its own, and what the request for its answer held. */
    const ask = async (terminal: Open, text: string) => {
        marks += 1;
        const mark = `(w${String(marks).padStart(3, "0")})`;
        await terminal.prompt(`${mark}\n\n${text}`);
        return seenIn(requestsFor(peer, mark).at(-1));
    };
    /** A rule typed as a message of its own, as the README asks for one. */
    const state = async (terminal: Open, rule: { typed: string }) => {
        await terminal.prompt(rule.typed);
        return seenIn(requestsFor(peer, rule.typed).at(-1));
    };
    const untilOn = async (terminal: Open): Promise<boolean> => {
        for (const end = Date.now() + START_MS; Date.now() < end; ) {
            await ask(terminal, "Good morning.");
            await sleep(2_000);
            if (store.queue(terminal.sessionId).queued > 0) return true;
        }
        note("no daemon took a message", { log: terminal.log().slice(-2_500) });
        return false;
    };
    const settle = async (terminal: Open, ms = 120_000): Promise<void> => {
        let quiet = 0;
        await until(
            "the reading of what was typed",
            () => {
                quiet = store.queue(terminal.sessionId).waiting === 0 ? quiet + 1 : 0;
                return quiet > 10;
            },
            ms,
        );
    };
    let calls = 0;
    /** One turn in which the scripted model calls `tool` once, and the tool's answer as the model got it. */
    const toolTurn = async (
        terminal: Open,
        tool: string,
        input: Record<string, unknown>,
    ): Promise<string> => {
        calls += 1;
        const id = `toolu_h622_${HARNESS.toLowerCase()}_${calls}`;
        const offered = requestsFor(peer).at(-1)?.toolNames ?? [];
        const name =
            offered.find((candidate) => candidate === tool) ??
            offered.find((candidate) => candidate.endsWith(tool)) ??
            tool;
        const trigger = `walk-call-${calls}`;
        script.push({ trigger, call: { id, tool: name, input }, used: false });
        await terminal.prompt(`Do the step ${trigger} now.`);
        const answered = peer.requests.find(({ toolResults }) =>
            toolResults.some((result) => result.id === id),
        );
        return (
            answered?.toolResults.find((result) => result.id === id)?.text ??
            `no result of ${name} came back (offered: ${offered.join(", ")})`
        );
    };

    /** A long session: ten fillers, then a window that the model reports as nearly full, until a request shows a summary. */
    const fold = async (
        label: string,
        goOns: number,
    ): Promise<{ session: string; sessionId: string }> => {
        const long = await home.open();
        const summarizer = peer.requests.filter(
            ({ caller }) => caller === "history_summarizer",
        ).length;
        const from = peer.requests.length;
        const sizes: number[] = [];
        const ballast = "ballast words ".repeat(400);
        const opening = await ask(long, "Good morning.");
        sized = true;
        for (let turn = 1; turn <= 10; turn += 1)
            sizes.push((await ask(long, `Filler ${turn}: ${ballast}`)).messagesBytes ?? -1);
        let shown = false;
        let turns = 0;
        for (turns = 1; turns <= goOns && !shown; turns += 1) {
            const went = await ask(long, `Go on: ${ballast}`);
            sizes.push(went.messagesBytes ?? -1);
            shown = went.sessionHistory === true;
            for (
                let second = 0;
                second < 5 && !shown && store.summaries(long.sessionId).length === 0;
                second += 1
            )
                await sleep(1_000);
        }
        sized = false;
        peer.conversationInputTokens = 10;
        const last = await ask(long, "And now?");
        note(label, {
            tools: opening.tools,
            "turns behind the ten fillers": turns - 1,
            "summaries in the store": store.summaries(long.sessionId).length,
            "requests to the summarizer":
                peer.requests.filter(({ caller }) => caller === "history_summarizer").length -
                summarizer,
            "a summarized history in a request": shown || last.sessionHistory === true,
            "bytes of the last request's messages": last.messagesBytes,
            "fillers that the last request still holds whole": last.fillers,
            "bytes of the messages of each request, filler by filler and then turn by turn": sizes,
            "requests since that ask for a summary and are not Eidnara's summarizer": peer.requests
                .slice(from)
                .filter(
                    ({ caller, request }) =>
                        caller !== "history_summarizer" &&
                        !(request?.system ?? "").includes("You are a title generator") &&
                        /summar|compact/i.test(
                            (request?.system ?? "").slice(0, 3_000) +
                                (request?.lastUser ?? "").slice(0, 600),
                        ),
                )
                .map(({ request }) => (request?.system ?? "").slice(0, 160)),
            "the harness's own compactions of the session":
                home.ownCompactions?.(long.session) ?? "not read",
            told: long.told,
        });
        await long.close();
        return { session: long.session, sessionId: long.sessionId };
    };
    /** `mark_stale` as the answer of the command leads: asked, then the line that ends in `--yes`. Pi takes it in print mode. */
    const markStale = async (terminal: Open, id: string) => {
        const run = (args: string) =>
            home.print
                ? home.print(`/eidnara-memory-mark ${args}`)
                : terminal.command("eidnara-memory-mark", args);
        const asked = await run(`mark_stale ${id}`);
        const between = (await terminal.command("eidnara-memory-mark", `list ${id}`)).replaceAll(
            "\\n",
            "\n",
        );
        const line = /\/eidnara-memory-mark (?:-- )?(mark_stale [^\n`"\\]*--yes)/.exec(asked)?.[1];
        const confirmed = line ? await run(line) : "the answer gave no line that ends in --yes";
        const after = (await terminal.command("eidnara-memory-mark", `list ${id}`)).replaceAll(
            "\\n",
            "\n",
        );
        const row = (text: string) => /\n- (mem_[0-9a-f]{32}\n[^\n]*)/.exec(text)?.[1];
        return {
            asked,
            "the row before a confirmation": row(between),
            line,
            confirmed,
            "the row behind it": row(after),
        };
    };
    const idIn = (answer: string, words: string) =>
        listed(answer.replaceAll("\\n", "\n")).find(({ around }) => around.includes(words))?.id;

    /** Every small file under the settings directories, by its path. */
    const settings = (): Record<string, string> => {
        const found: Record<string, string> = {};
        const walk = (dir: string, depth: number) => {
            if (depth > 3 || !existsSync(dir)) return;
            for (const entry of readdirSync(dir, { withFileTypes: true })) {
                const path = join(dir, entry.name);
                if (entry.isDirectory()) {
                    if (
                        ![
                            "node_modules",
                            "sessions",
                            "extensions",
                            "bin",
                            "install",
                            "npm",
                            "git",
                        ].includes(entry.name)
                    )
                        walk(path, depth + 1);
                } else if (
                    entry.isFile() &&
                    /\.(json|jsonc)$/.test(entry.name) &&
                    !/auth|credential|token|key/i.test(entry.name)
                )
                    found[path] = textOf(path).slice(0, 20_000);
            }
        };
        for (const dir of home.settingsDirs()) walk(dir, 0);
        return found;
    };
    /** The harness's step of the README: `doctor --force` for Pi, then `setup` at a terminal with Enter at each question. */
    const harnessStep = async (label: string): Promise<void> => {
        const was = settings();
        const which = HARNESS === "Pi" ? "pi" : "opencode";
        const doctor =
            HARNESS === "Pi"
                ? cli(["doctor", "--harness", "pi", "--force"], home.fullEnv())
                : "the README names setup alone for OpenCode";
        let setup: unknown;
        try {
            const said = await answerAtTerminal(
                [
                    "node",
                    join(install.package("cli"), "dist/index.js"),
                    "setup",
                    "--harness",
                    which,
                ],
                { cwd: home.workdir, env: home.fullEnv(), answers: {} },
            );
            setup = { exit: said.exitCode, asked: said.asked, screen: said.screen.slice(-7_000) };
        } catch (error) {
            setup = { threw: String(error).slice(0, 7_000) };
        }
        const now = settings();
        const changed: Record<string, { gone: string[]; come: string[] }> = {};
        for (const path of new Set([...Object.keys(was), ...Object.keys(now)])) {
            const before = (was[path] ?? "").split("\n");
            const after = (now[path] ?? "").split("\n");
            const gone = before.filter((line) => !after.includes(line));
            const come = after.filter((line) => !before.includes(line));
            if (gone.length + come.length > 0)
                changed[path.split("/").slice(-2).join("/")] = { gone, come };
        }
        note(label, {
            doctor,
            setup,
            "lines of the settings files that changed": changed,
            "the person's own file": textOf(home.settingsFile),
        });
        try {
            OWN_FILE = JSON.parse(textOf(home.settingsFile).replace(/^\s*\/\/.*$/gm, ""));
        } catch (error) {
            note(
                "the person's own file is no plain JSON, so the walk goes on with its own words for it",
                { error: String(error) },
            );
        }
    };

    /** Pi beside another extension that has a tool named `todowrite`: the notice, with the list on and with it turned off. */
    const besideRival = async (label: string): Promise<void> => {
        if (!home.rival) return;
        const was = OWN_FILE;
        const seen: Record<string, unknown> = { "the other extension": home.rival(true) };
        for (const [name, file] of [
            ["the list on", was],
            ["todowrite.enabled false", { ...was, todowrite: { enabled: false } }],
        ] as const) {
            setOwnFile(file);
            try {
                const pi = await home.open();
                const first = await ask(pi, "Good morning.");
                await sleep(2_000);
                seen[name] = {
                    told: [...pi.told],
                    tools: first.tools,
                    "what todowrite answers": await toolTurn(pi, "todowrite", {
                        todos: [{ content: "Check the rival", status: "pending", id: "r1" }],
                    }).catch((error) => `threw: ${error}`),
                    log: (pi.wholeLog().match(/[^\n]*todowrite[^\n]*/g) ?? []).slice(0, 6),
                };
                await pi.close();
            } catch (error) {
                seen[name] = { threw: String(error).slice(0, 1_500) };
            }
        }
        home.rival(false);
        setOwnFile(was);
        note(label, seen);
    };

    /** A new session under the smallest budget that the schema takes for the block, and the list beside it. */
    const smallBudget = async (label: string): Promise<void> => {
        const was = OWN_FILE;
        setOwnFile({
            ...was,
            memory: { ...((was.memory as object) ?? {}), injection_budget_tokens: 500 },
        });
        const tight = await home.open();
        const first = await ask(tight, "Good morning.");
        await untilOn(tight);
        const later = await ask(tight, "What is next?");
        const pages = [
            await tight.command("eidnara-memory-mark", "list"),
            await tight.command("eidnara-memory-mark", "list widget number 145"),
            await tight.command("eidnara-memory-mark", "list widget number 101"),
        ].map((page) => page.replaceAll("\\n", "\n"));
        note(label, {
            "bytes of the block": later.blockBytes,
            "rules in the block": later.rules?.length,
            "of the forty-five": later.rules?.filter((rule: string) =>
                rule.includes("widget number"),
            ).length,
            "the block's end": (later.block ?? "").slice(-420),
            "the first request": { bytes: first.blockBytes, rules: first.rules?.length },
            "rows of the list that speak of room": pages
                .flatMap((page) => page.match(/[^\n]*room[^\n]*/g) ?? [])
                .slice(0, 8),
            "the list's first page": pages[0]?.slice(0, 900),
            told: tight.told.filter((line) => !line.includes("Eidnara Memory")),
        });
        await tight.close();
        setOwnFile(was);
    };

    // ---- A walk of its own: what the harness's own terminal draws where a summarizer is named beside the harness's own compaction.
    if (process.env.WALK_TERMINAL) {
        const build = process.env.WALK_TERMINAL.startsWith("to") ? TO : FROM;
        /** The other state: the release's daemon left running under the later build's packages, as behind an update without a stop. */
        const isRefused = process.env.WALK_TERMINAL === "refused";
        const withSetup = !process.env.WALK_TERMINAL.endsWith("-bare");
        install.replaceWith(build);
        note("terminal: the build", { sha256sum: manifest(build), "setup was run": withSetup });
        const which = HARNESS === "Pi" ? "pi" : "opencode";
        if (withSetup) {
            const said = await answerAtTerminal(
                [
                    "node",
                    join(install.package("cli"), "dist/index.js"),
                    "setup",
                    "--harness",
                    which,
                ],
                { cwd: home.workdir, env: home.fullEnv(), answers: {} },
            );
            note(`terminal: eidnara setup --harness ${which}`, {
                exit: said.exitCode,
                asked: said.asked,
                files: Object.keys(settings()).map((path) => path.split("/").slice(-2).join("/")),
            });
        }
        const base = await home.open();
        await untilOn(base);
        await state(base, R1);
        await settle(base);
        await base.close();
        const compaction = () => {
            const name = HARNESS === "Pi" ? "settings.json" : "opencode.json";
            const dir = home
                .settingsDirs()
                .find((candidate) => existsSync(join(candidate, name))) as string;
            return JSON.parse(textOf(join(dir, name))).compaction;
        };
        /** The harness at a pseudo terminal of 160 columns and 50 rows, and what it drew since the last keys. */
        const terminal = () => {
            let drawn = "";
            let from = 0;
            const decoder = new TextDecoder();
            const child = Bun.spawn(HARNESS === "Pi" ? ["node", piCommand] : ["opencode"], {
                cwd: home.workdir,
                env: { ...home.fullEnv(), TERM: "xterm-256color" },
                terminal: {
                    cols: 160,
                    rows: 50,
                    data: (_terminal, bytes) =>
                        void (drawn += decoder.decode(bytes, { stream: true })),
                },
            });
            const since = () =>
                Bun.stripANSI(drawn.slice(from))
                    .replace(/[ \t]{2,}/g, " ")
                    .replace(/\s*\n\s*/g, "\n")
                    .replace(/\n{2,}/g, "\n");
            return {
                since,
                /**
                 * Each place where the text since the last key names Eidnara, a conflict or a refusal, with what stands
                 * around it. The whole text is searched: a line of this text can be thousands of characters long.
                 */
                lines: () => {
                    const text = since();
                    const found: string[] = [];
                    for (const match of text.matchAll(
                        /Eidnara|eidnara|conflict|incompatible|disabled/g,
                    )) {
                        const at = match.index ?? 0;
                        const piece = text
                            .slice(Math.max(0, at - 80), at + 320)
                            .replace(/\n/g, " / ");
                        if (!found.some((other) => other.includes(piece.slice(60, 140))))
                            found.push(piece);
                    }
                    return found.slice(0, 25);
                },
                /** How often the text since the last key says `word`. */
                says: (word: string) => since().split(word).length - 1,
                press(keys: string) {
                    from = drawn.length;
                    child.terminal?.write(keys);
                },
                async say(text: string) {
                    from = drawn.length;
                    child.terminal?.write(text);
                    await sleep(400);
                    child.terminal?.write("\r");
                },
                until: (text: string, ms = 45_000) =>
                    until(`"${text}" at the terminal`, () => since().includes(text), ms),
                async end() {
                    child.kill("SIGKILL");
                    await child.exited;
                    child.terminal?.close();
                },
            };
        };
        let marksTyped = 0;
        /** One message typed at the terminal, and what the request for its answer offered. */
        const typed = async (screen: ReturnType<typeof terminal>, ms = 20_000) => {
            marksTyped += 1;
            const mark = `(t${String(marksTyped).padStart(3, "0")})`;
            await screen.say(`${mark} Good morning.`);
            await until(`a request with ${mark}`, () => requestsFor(peer, mark).length > 0, ms);
            await sleep(3_000);
            const request = requestsFor(peer, mark).at(-1);
            const seen = seenIn(request) as {
                tools?: string[];
                blockBytes?: number;
                rules?: string[];
            };
            return {
                "a request reached the model": request !== undefined,
                "tools of Eidnara offered": seen.tools?.filter((tool) => /eidnara/.test(tool)),
                "bytes of the block": seen.blockBytes,
                "rules in the block": seen.rules,
                "times the whole text since says Eidnara": screen.says("Eidnara"),
                "drawn since, each place that names Eidnara, a conflict or a refusal":
                    screen.lines(),
            };
        };
        if (isRefused) {
            install.replaceWith(TO);
            note("terminal: the later build's packages over the release's running daemon", {
                sha256sum: manifest(TO),
                hosts: hostsOf(home.dataDir),
            });
        } else
            note("terminal: the harness's own compaction turned on", {
                set: home.ownCompaction(true),
            });
        const sign = HARNESS === "Pi" || isRefused ? "" : "Eidnara Disabled";

        // 1. The start, and a message typed with no answer to anything that opened.
        await attempt("terminal 1", async () => {
            const screen = terminal();
            const opened = sign ? await screen.until(sign) : false;
            if (!sign) await sleep(20_000);
            await sleep(2_000);
            note("terminal 1: the start at a terminal", {
                "a dialog opened by itself": opened,
                "times the whole text says Eidnara": screen.says("Eidnara"),
                drawn: screen.since().slice(0, 2_500),
                lines: screen.lines(),
            });
            writeFileSync(join(OUT, "terminal-start.txt"), screen.since());
            if (opened) {
                screen.press("\r");
                await sleep(3_000);
                note("terminal 1b: Enter alone", {
                    drawn: screen.since().slice(-1_200),
                    lines: screen.lines(),
                    compaction: compaction(),
                });
            }
            const ahead = screen.since();
            note("terminal 1c: a message typed behind it", await typed(screen));
            if (isRefused) {
                await sleep(25_000);
                const behind = screen.since();
                note("terminal 1e: 25 s later, all that was drawn since that message", {
                    lines: screen.lines(),
                });
                // The one thing this walk holds the build to: the terminal names the refusal by the first message's end.
                writeFileSync(join(OUT, "terminal-ahead.txt"), ahead);
                writeFileSync(join(OUT, "terminal-behind.txt"), behind);
                const isTold = `${ahead}\n${behind}`.includes("incompatible_daemon");
                note("terminal: the refused start is named at the terminal", { "it is": isTold });
                if (!isTold) process.exitCode = 1;
                note("terminal 1f: a second message", await typed(screen));
                await sleep(15_000);
                note("terminal 1g: 15 s behind it", {
                    lines: screen.lines(),
                    drawn: screen.since().slice(-1_500),
                });
                if (HARNESS === "OpenCode") {
                    // The command as a person types it at OpenCode's terminal: the name, a moment for the list, Enter.
                    screen.press("/eidnara-status");
                    await sleep(1_500);
                    screen.press("\r");
                    await sleep(10_000);
                    note("terminal 1i: /eidnara-status typed at OpenCode's terminal", {
                        lines: screen.lines(),
                        drawn: screen.since().slice(0, 2_500),
                    });
                }
            }
            if (HARNESS === "Pi") {
                await screen.say("/eidnara-status");
                await sleep(6_000);
                note("terminal 1d: /eidnara-status at Pi's terminal", {
                    drawn: screen.since().slice(0, 3_000),
                });
            }
            await screen.end();
        });
        if (sign) {
            // 2. Esc.
            await attempt("terminal 2", async () => {
                const screen = terminal();
                const opened = await screen.until(sign);
                await sleep(1_500);
                screen.press("\x1b");
                await sleep(3_000);
                note("terminal 2: Esc at the dialog", {
                    "a dialog opened by itself": opened,
                    "times the whole text since the key says Eidnara": screen.says("Eidnara"),
                    drawn: screen.since().slice(-1_200),
                    lines: screen.lines(),
                    compaction: compaction(),
                });
                writeFileSync(join(OUT, "terminal-behind-esc.txt"), screen.since());
                note("terminal 2b: a message typed behind it", await typed(screen));
                await sleep(20_000);
                note("terminal 2c: 20 s later, the whole text since that message", {
                    "times it says Eidnara": screen.says("Eidnara"),
                    lines: screen.lines(),
                });
                writeFileSync(join(OUT, "terminal-behind-esc-message.txt"), screen.since());
                await screen.end();
            });
            // 3. The typed word yes.
            await attempt("terminal 3", async () => {
                const screen = terminal();
                const opened = await screen.until(sign);
                await sleep(1_500);
                await screen.say("yes");
                await sleep(8_000);
                note("terminal 3: yes at the dialog", {
                    "a dialog opened by itself": opened,
                    drawn: screen.since().slice(0, 2_500),
                    lines: screen.lines(),
                    compaction: compaction(),
                });
                note(
                    "terminal 3b: a message typed behind it, in the same OpenCode",
                    await typed(screen),
                );
                await screen.end();
                const again = terminal();
                const reopened = await again.until(sign, 20_000);
                note("terminal 3c: OpenCode started anew", {
                    "a dialog opened by itself": reopened,
                    lines: again.lines(),
                    compaction: compaction(),
                });
                note("terminal 3d: a message typed there", await typed(again));
                await again.end();
            });
        }
        await ends.run();
        home.clear(join(OUT, "logs"));
        return;
    }

    // ---- A walk of its own: OpenCode with a summarizer named in the file and OpenCode's own compaction on.
    if (process.env.WALK_BOTH_ON) {
        const build = process.env.WALK_BOTH_ON === "to" ? TO : FROM;
        install.replaceWith(build);
        note("both on: the build", { sha256sum: manifest(build) });
        const doctorEnv = () => ({
            ...home.shell(),
            ...(home.fullEnv().OPENCODE_CONFIG_DIR
                ? { OPENCODE_CONFIG_DIR: home.fullEnv().OPENCODE_CONFIG_DIR as string }
                : {}),
        });
        // First a session as setup leaves it, so that a daemon runs and a rule stands in memory.
        const base = await home.open();
        await untilOn(base);
        await state(base, R1);
        await settle(base);
        note("both on: the base line, OpenCode's own compaction off", {
            ...(await ask(base, "What is next?")),
            told: base.told,
        });
        await base.close();
        note("both on: OpenCode's own compaction turned on in opencode.json", {
            set: home.ownCompaction(process.env.WALK_NO_KEY ? undefined : true),
        });
        const both = await home.open();
        const captures = peer.requests.filter(({ caller }) => caller === "memory_capture").length;
        const first = await ask(both, "Good morning.");
        const typed = await state(both, R3);
        await sleep(10_000);
        const status = await both.command("eidnara-status", "").catch((error) => `threw: ${error}`);
        const list = await both
            .command("eidnara-memory-mark", "list")
            .catch((error) => `threw: ${error}`);
        note("both on: a session", {
            first,
            typed,
            told: both.told,
            queue: store.queue(both.sessionId),
            "requests for memory since":
                peer.requests.filter(({ caller }) => caller === "memory_capture").length - captures,
            "/eidnara-status": status.slice(0, 1_200),
            "/eidnara-memory-mark list": list.slice(0, 600),
            "the plugin's log": (
                both.wholeLog().match(/[^\n]*(?:conflict|disabled|Eidnara is off)[^\n]*/g) ?? []
            ).slice(0, 8),
        });
        await attempt("both on: a long session", () => fold("both on: a long session", 12));
        note(
            "both on: eidnara doctor --harness opencode",
            cli(["doctor", "--harness", "opencode"], doctorEnv()),
        );
        // The same state through `opencode run`, which has no terminal of its own.
        // Not `spawnSync`: the scripted model answers from this process, which must go on while OpenCode runs.
        const run = async (args: string[]) => {
            const ran = spawn("opencode", ["run", ...args], {
                cwd: home.workdir,
                env: home.fullEnv(),
                stdio: ["ignore", "pipe", "pipe"],
            });
            let stdout = "";
            let stderr = "";
            ran.stdout.on("data", (chunk) => (stdout += String(chunk)));
            ran.stderr.on("data", (chunk) => (stderr += String(chunk)));
            const timer = setTimeout(() => ran.kill("SIGKILL"), 90_000);
            await new Promise<void>((resolve) => ran.once("close", () => resolve()));
            clearTimeout(timer);
            return {
                exit: ran.exitCode,
                stdout: Bun.stripANSI(stdout).slice(0, 1_500),
                stderr: Bun.stripANSI(stderr).slice(-1_500),
            };
        };
        await both.close();
        const reached = peer.requests.length;
        const ranPrompt = await run(["--model", MODEL_REF, "(r001) Good morning."]);
        const asked = requestsFor(peer, "(r001)").at(-1);
        note("both on: opencode run with a typed message", {
            "requests at the model since": peer.requests
                .slice(reached)
                .map(({ caller, status, modelId }) => `${caller} ${status} ${modelId}`),
            ...ranPrompt,
            "the request": asked
                ? {
                      "tools of Eidnara offered": asked.toolNames.filter((tool) =>
                          /eidnara/.test(tool),
                      ),
                      "bytes of the block": memoryBlock(asked).length,
                  }
                : "none reached the model",
        });
        note(
            "both on: opencode run --command eidnara-status",
            await run(["--command", "eidnara-status"]),
        );
        note("both on: eidnara daemon status", cli(["daemon", "status"]));
        // The way back that the later README names: setup again, yes to the conflict fix.
        await attempt("both on: setup again", async () => {
            const said = await answerAtTerminal(
                [
                    "node",
                    join(install.package("cli"), "dist/index.js"),
                    "setup",
                    "--harness",
                    "opencode",
                ],
                {
                    cwd: home.workdir,
                    env: home.fullEnv(),
                    answers: { onflict: "Yes", ompaction: "Yes" },
                },
            );
            note("both on: eidnara setup --harness opencode again", {
                exit: said.exitCode,
                asked: said.asked,
                screen: said.screen.slice(-3_000),
                "opencode.json": JSON.parse(
                    textOf(join(home.settingsDirs()[0] as string, "opencode.json")),
                ).compaction,
            });
        });
        const back = await home.open();
        const again = await ask(back, "Good morning.");
        await untilOn(back);
        await settle(back);
        await sleep(8_000);
        note("both on: the next session behind setup", {
            first: again,
            later: await ask(back, "What is next?"),
            told: back.told,
            "requests for memory that hold the rule typed while both were on": peer.requests.filter(
                ({ caller, request }) =>
                    caller === "memory_capture" && (request?.lastUser ?? "").includes(R3.typed),
            ).length,
            list: (await back.command("eidnara-memory-mark", "list")).slice(0, 700),
        });
        await back.close();
        await ends.run();
        home.clear(join(OUT, "logs"));
        return;
    }

    // ---- A walk of its own: the section "Turning Eidnara off" done whole, with its step 3, and Eidnara turned on again by the file.
    if (process.env.WALK_OFF_ON) {
        const build = process.env.WALK_OFF_ON === "to" ? TO : FROM;
        install.replaceWith(build);
        note("off and on: the build", { sha256sum: manifest(build) });
        const doctor = () => {
            const env = {
                ...home.shell(),
                ...(home.fullEnv().OPENCODE_CONFIG_DIR
                    ? { OPENCODE_CONFIG_DIR: home.fullEnv().OPENCODE_CONFIG_DIR as string }
                    : {}),
            };
            const ran = cli(["doctor", "--harness", HARNESS === "Pi" ? "pi" : "opencode"], env);
            return {
                exit: ran.exit,
                lines: ran.stdout
                    .split("\n")
                    .filter((line) => /disabled|Conflict|conflict|FAIL|Fold authority/.test(line)),
            };
        };
        const before = await home.open();
        await untilOn(before);
        await state(before, R1);
        await settle(before);
        note("off and on: before, as setup leaves it", {
            ...(await ask(before, "What is next?")),
            told: before.told,
        });
        await before.close();
        setOwnFile({ ...OWN_FILE, enabled: false });
        note("off and on: step 3, the harness's own compaction restored", {
            set: home.ownCompaction(true),
        });
        const off = await home.open();
        const first = await ask(off, "Good morning.");
        await state(off, R5);
        await sleep(6_000);
        note("off and on: step 4, a session while it is off", {
            first,
            told: off.told,
            queue: store.queue(off.sessionId),
            doctor: doctor(),
        });
        await off.close();
        setOwnFile({ ...OWN_FILE, enabled: true });
        const on = await home.open();
        const captures = peer.requests.filter(({ caller }) => caller === "memory_capture").length;
        const opening = await ask(on, "Good morning.");
        await sleep(8_000);
        const later = await ask(on, "What is next?");
        await state(on, R3);
        await sleep(10_000);
        note("off and on: on again by changing the file (sentence 13)", {
            first: opening,
            later,
            told: on.told,
            queue: store.queue(on.sessionId),
            "requests for memory since":
                peer.requests.filter(({ caller }) => caller === "memory_capture").length - captures,
            "/eidnara-status": (
                await on.command("eidnara-status", "").catch((error) => `threw: ${error}`)
            ).slice(0, 700),
            doctor: doctor(),
            "the plugin's log": (
                on
                    .wholeLog()
                    .match(/[^\n]*(?:conflicts|Eidnara is off|takes what you say)[^\n]*/g) ?? []
            ).slice(0, 6),
        });
        // The one thing this walk holds the build to: "what was stored before stays, and is served again then".
        const isServedAgain = [opening, later].some((seen) =>
            ((seen as { rules?: string[] }).rules ?? []).some((rule) => rule.includes(R1.typed)),
        );
        note("off and on: the rule that was stored before is served again", {
            "it is": isServedAgain,
        });
        if (!isServedAgain) process.exitCode = 1;
        await on.close();
        await ends.run();
        home.clear(join(OUT, "logs"));
        return;
    }

    // ---- A: the release fills the data root.
    if (process.env.WALK_SETUP)
        await attempt("A0 the release: the harness's step", () =>
            harnessStep(
                "A0 the release: the harness's step of the Install section (doctor and setup, Enter at each question)",
            ),
        );
    const first = await home.open();
    note("A1 the release: a session is open", { session: first.sessionId });
    await untilOn(first);
    await state(first, R1);
    await state(first, R2);
    await state(first, R6);
    await settle(first);
    note("A2 the release: three rules typed", {
        queue: store.queue(first.sessionId),
        told: first.told,
    });
    await attempt("A3 the release: eidnara_memory create", async () =>
        note("A3 the release: eidnara_memory create", {
            answer: await toolTurn(first, "eidnara_memory", {
                action: "create",
                content: M1,
                category: "CONFIG_VALUES",
            }),
        }),
    );
    await attempt("A4 the release: eidnara_search", async () =>
        note("A4 the release: eidnara_search", {
            answer: await toolTurn(first, "eidnara_search", {
                query: "quartz-lake staging database",
            }),
        }),
    );
    await attempt("A5 the release: /eidnara-status", async () =>
        note("A5 the release: /eidnara-status", {
            answer: await first.command("eidnara-status", ""),
        }),
    );
    await attempt("A6 the release: /eidnara-memory-mark list", async () =>
        note("A6 the release: /eidnara-memory-mark list", {
            answer: await first.command("eidnara-memory-mark", "list"),
        }),
    );
    let corrected: string | undefined;
    await attempt("A6a the release: a rule and its correction", async () => {
        await state(first, R9);
        await settle(first);
        corrected = idIn(await first.command("eidnara-memory-mark", "list kx42"), "kx42");
        await state(first, R10);
        await settle(first);
        note("A6a the release: a rule and its correction", {
            "the first id": corrected,
            list: await first.command("eidnara-memory-mark", "list log file"),
            show: corrected
                ? await first.command("eidnara-memory-mark", `show ${corrected}`)
                : "no id",
        });
    });
    await attempt("A6b the release: a rule marked stale", async () => {
        const found = await first.command("eidnara-memory-mark", "list linter");
        const id = idIn(found, "linter");
        note(
            "A6b the release: a rule marked stale",
            id ? { id, ...(await markStale(first, id)) } : { "no id in": found },
        );
    });
    await attempt("A7 the release: the tool mode", async () =>
        note(
            "A7 the release: the tool mode (sentence 20)",
            await toolMode(hostBinary(), home.shell(), home.workdir, "prefix zq17"),
        ),
    );
    note("A8 the release: eidnara daemon status", cli(["daemon", "status"]));
    note("A9 the release: what the first session was told", {
        told: first.told,
        tools: requestsFor(peer).at(-1)?.toolNames,
    });
    await first.close();
    await attempt("A9b the release: a second session", async () => {
        const base = await home.open();
        const seen = await ask(base, "Good morning.");
        await untilOn(base);
        note(
            "A9b the release: a second session, its first request and a later one (the base line of sentence 5)",
            {
                first: seen,
                later: await ask(base, "What is next?"),
                list: await base.command("eidnara-memory-mark", "list"),
                told: base.told,
            },
        );
        await settle(base);
        await base.close();
    });
    if (home.print) {
        await attempt("A10 the release: pi -p list", async () =>
            note("A10 the release: pi -p /eidnara-memory-mark list", {
                answer: await home.print?.("/eidnara-memory-mark list"),
            }),
        );
    }
    await attempt("A9c the release: forty-five small rules", async () => {
        const many = await home.open();
        await untilOn(many);
        for (const rule of MANY) await state(many, rule);
        await settle(many, 300_000);
        note("A9c the release: forty-five small rules typed", {
            queue: store.queue(many.sessionId),
            told: many.told,
        });
        await many.close();
    });
    await attempt("A9d the release: the smallest budget of the block", () =>
        smallBudget(
            "A9d the release: a session under memory.injection_budget_tokens 500 (sentences 5 and 9)",
        ),
    );
    await attempt("A11b the release: Pi beside another extension with a tool named todowrite", () =>
        besideRival(
            "A11b the release: Pi beside another extension with a tool named todowrite (sentence 18)",
        ),
    );
    let folded: { session: string; sessionId: string } | undefined;
    await attempt("A12 the release folds a long session", async () => {
        folded = await fold("A12 the release folds a long session", 16);
    });
    let uncaptured: { session: string; sessionId: string } | undefined;
    setOwnFile({
        ...OWN_FILE,
        memory: { ...((OWN_FILE.memory as object) ?? {}), auto_capture: false },
    });
    await attempt("A13 the release, memory.auto_capture false", async () => {
        const quiet = await home.open();
        await ask(quiet, "Good morning.");
        await state(quiet, R8);
        await sleep(8_000);
        note("A13 the release, memory.auto_capture false: a rule typed", {
            queue: store.queue(quiet.sessionId),
            told: quiet.told,
        });
        uncaptured = { session: quiet.session, sessionId: quiet.sessionId };
        await quiet.close();
    });
    let typedWhileOff: { session: string; sessionId: string } | undefined;
    setOwnFile({ ...OWN_FILE, enabled: false });
    await attempt("A14 the release, enabled false", async () => {
        const off = await home.open();
        await ask(off, "Good morning.");
        await state(off, R7);
        await sleep(8_000);
        note("A14 the release, enabled false: a rule typed", {
            queue: store.queue(off.sessionId),
            told: off.told,
        });
        typedWhileOff = { session: off.session, sessionId: off.sessionId };
        await off.close();
    });
    // On again by changing the file, as the README says, and no session of the release behind it.
    setOwnFile({ ...OWN_FILE, enabled: true });
    const before = hostsOf(home.dataDir);
    note("A11 the release's daemon, with every harness closed", { hosts: before });

    // ---- B: the update, by the release README's steps.
    if (process.env.WALK_STOPS) {
        note("B0 step 3, eidnara daemon stop with the release's packages", {
            ...cli(["daemon", "stop"]),
            hosts: hostsOf(home.dataDir),
        });
        note("B0b eidnara daemon status, still the release's", cli(["daemon", "status"]));
        install.replaceWith(TO);
        note("B1 step 4, the new packages (sentence 1)", {
            sha256sum: manifest(join(install.package("cli"), "../../..")),
            cli: cli(["--version"]),
        });
        note(
            "B3 step 5, eidnara daemon status ahead of any start or stop of the new build (sentence 2)",
            { ...cli(["daemon", "status"]), hosts: hostsOf(home.dataDir) },
        );
        note("B3b step 5, eidnara daemon stop once more", cli(["daemon", "stop"]));
        note("B3c eidnara daemon status behind that stop", cli(["daemon", "status"]));
    } else {
        install.replaceWith(TO);
        note("B1 step 4, the new packages (sentence 1)", {
            sha256sum: manifest(join(install.package("cli"), "../../..")),
            cli: cli(["--version"]),
        });
        await attempt("B2 a harness opened over the old daemon (sentence 4)", async () => {
            const early = await home.open();
            const seen = await ask(early, "Good morning.");
            await sleep(15_000);
            const wrote = await toolTurn(early, "eidnara_memory", {
                action: "create",
                content: REFUSED,
                category: "CONFIG_VALUES",
            }).catch((error) => `threw: ${error}`);
            const searched = await toolTurn(early, "eidnara_search", {
                query: "prefix zq17 temporary file",
            }).catch((error) => `threw: ${error}`);
            const again = await ask(early, "And once more.");
            const log = early.log();
            const whole = early.wholeLog();
            note("B2 a harness opened over the old daemon (sentence 4)", {
                told: early.told,
                first: seen,
                second: again,
                "eidnara_memory create in that session": wrote,
                "eidnara_search in that session": searched,
                queue: store.queue(early.sessionId),
                words: [
                    ...new Set(
                        whole.match(
                            /native_payload_invalid|incompatible_daemon|Eidnara is off[^"\n]{0,200}/g,
                        ) ?? [],
                    ),
                ].slice(0, 20),
                hosts: hostsOf(home.dataDir),
                logTail: log.slice(-1_500),
            });
            await early.close();
        });
        note(
            "B3 step 5, eidnara daemon status ahead of any start or stop of the new build (sentence 2)",
            { ...cli(["daemon", "status"]), hosts: hostsOf(home.dataDir) },
        );
        note("B4 eidnara daemon restart in the place of the two stops (sentence 3)", {
            ...cli(["daemon", "restart"]),
            before,
            after: hostsOf(home.dataDir),
        });
        note("B5 eidnara daemon status behind the restart", cli(["daemon", "status"]));
    }

    if (process.env.WALK_SETUP)
        await attempt("B6 step 6", () =>
            harnessStep(
                "B6 step 6 of the update: the harness's step with the later build (doctor and setup, Enter at each question)",
            ),
        );

    // ---- C: the later build on the release's data root.
    const second = await home.open();
    const opening = await ask(second, "Good morning.");
    note("C1 the first request of the first session of the later build (sentences 5 and 7)", {
        ...opening,
        told: second.told,
    });
    await untilOn(second);
    note("C1b the same session once the daemon took a message", {
        ...(await ask(second, "What is next?")),
        told: second.told,
        queue: store.queue(second.sessionId),
    });
    if (corrected) {
        const id = corrected;
        await attempt("C1d the rule that the release corrected (sentence 12)", async () =>
            note(
                "C1d the rule that the release corrected: show and list at the later build (sentence 12)",
                {
                    show: await second.command("eidnara-memory-mark", `show ${id}`),
                    list: await second.command("eidnara-memory-mark", "list log file"),
                },
            ),
        );
    }
    await attempt("C1e what the refused session asked the memory tool to write", async () =>
        note(
            "C1e what the refused session asked the memory tool to write, looked for at the later build (sentence 4)",
            { list: await second.command("eidnara-memory-mark", "list amber-finch") },
        ),
    );
    await attempt("C1f todowrite and /todos (sentence 18)", async () => {
        const answer = await toolTurn(second, "todowrite", {
            todos: [
                {
                    content: "Write the release notes",
                    status: "in_progress",
                    priority: "high",
                    id: "t1",
                },
                { content: "Tag the build", status: "pending", priority: "low", id: "t2" },
            ],
        });
        note("C1f todowrite and /todos (sentence 18)", {
            answer,
            todos:
                HARNESS === "Pi"
                    ? await second.command("todos", "")
                    : "OpenCode has a list of its own",
        });
    });
    await attempt(
        "C1c the rule that the release marked stale, in the list of the later build (sentence 11)",
        async () =>
            note(
                "C1c the rule that the release marked stale, in the list of the later build (sentence 11)",
                { answer: await second.command("eidnara-memory-mark", "list linter") },
            ),
    );
    await attempt(
        "C2 eidnara_search for what the release's memory tool wrote (sentence 7)",
        async () =>
            note("C2 eidnara_search for what the release's memory tool wrote (sentence 7)", {
                answer: await toolTurn(second, "eidnara_search", {
                    query: "quartz-lake staging database",
                }),
            }),
    );
    await attempt("C3 eidnara_memory create (sentence 8)", async () =>
        note("C3 eidnara_memory create (sentence 8)", {
            answer: await toolTurn(second, "eidnara_memory", {
                action: "create",
                content: M2,
                category: "CONFIG_VALUES",
            }),
        }),
    );
    await attempt(
        "C4 eidnara_search for what this build's memory tool wrote (sentence 8)",
        async () =>
            note("C4 eidnara_search for what this build's memory tool wrote (sentence 8)", {
                answer: await toolTurn(second, "eidnara_search", {
                    query: "release checklist ship-list",
                }),
            }),
    );
    await state(second, R3);
    await settle(second);
    note("C5 a rule typed with no switch set (sentence 6)", {
        queue: store.queue(second.sessionId),
        told: second.told,
    });

    const command = async (terminal: Open, name: string, args: string): Promise<string> => {
        const inSession = await terminal.command(name, args);
        if (!home.print) return inSession;
        return `${inSession}\n--- pi -p, a session of its own ---\n${await home.print(`/${name}${args ? ` ${args}` : ""}`)}`;
    };
    const found: Record<string, string> = {};
    await attempt("C6 /eidnara-memory-mark list (sentence 9)", async () => {
        note("C6 /eidnara-memory-mark list (sentence 9)", {
            answer: await command(second, "eidnara-memory-mark", "list"),
        });
        for (const words of ["02", "zq17", "db/moves"]) {
            found[words] = await second.command("eidnara-memory-mark", `list ${words}`);
            note(`C6a /eidnara-memory-mark list ${words}`, { answer: found[words] });
        }
    });
    const kept = idIn(found.zq17 ?? "", "prefix zq17");
    const gone = idIn(found["db/moves"] ?? "", "folder db/moves");
    note("C6b the ids that the list gave", {
        "the rule that stays": kept,
        "the rule that goes": gone,
    });
    if (kept)
        await attempt("C7 /eidnara-memory-mark show (sentence 12)", async () =>
            note("C7 /eidnara-memory-mark show (sentence 12)", {
                answer: await command(second, "eidnara-memory-mark", `show ${kept}`),
            }),
        );
    if (gone)
        await attempt("C8 mark_stale (sentences 10 and 11)", async () =>
            note(
                "C8 mark_stale: asked, the row before a confirmation, confirmed, the row behind it (sentences 10 and 11)",
                await markStale(second, gone),
            ),
        );
    await second.close();

    const third = await home.open();
    note("C9 a new session behind the mark (sentences 6 and 11)", {
        ...(await ask(third, "Good morning.")),
        told: third.told,
    });
    await untilOn(third);
    note("C9b the same session once the daemon took a message", await ask(third, "What is next?"));
    await settle(third);
    await attempt(
        "C10 /eidnara-status with capture on and nothing waiting (sentence 16)",
        async () =>
            note("C10 /eidnara-status with capture on and nothing waiting (sentence 16)", {
                answer: await command(third, "eidnara-status", ""),
            }),
    );
    await attempt("C11 /eidnara-status with two messages waiting (sentence 16)", async () => {
        held = [];
        await ask(third, "The deploy window is on Tuesday.");
        await ask(third, "The on-call rota changes on Friday.");
        await sleep(8_000);
        note("C11 /eidnara-status with two messages waiting (sentence 16)", {
            queue: store.queue(third.sessionId),
            waiting: store.waiting(third.sessionId),
            answer: await command(third, "eidnara-status", ""),
            heldRequests: held.length,
        });
        const release = held;
        held = undefined;
        for (const resolve of release) resolve();
        await settle(third);
    });
    held = undefined;
    await attempt("C11b the stale rule stated again (sentence 11)", async () => {
        await state(third, R2);
        await settle(third);
        note("C11b the stale rule stated again (sentence 11)", {
            list: await third.command("eidnara-memory-mark", "list db/moves"),
        });
    });
    await third.close();
    for (const [label, earlier, rule] of [
        [
            "C11c the session of the release in which memory.auto_capture was false, gone on with (sentence 15)",
            uncaptured,
            R8,
        ],
        [
            "C11d the session of the release in which enabled was false, gone on with (sentence 13)",
            typedWhileOff,
            R7,
        ],
    ] as const) {
        if (!earlier) continue;
        await attempt(label, async () => {
            const captures = peer.requests.filter(
                ({ caller }) => caller === "memory_capture",
            ).length;
            const on = await home.open(earlier.session);
            const seen = await ask(on, "Let us go on.");
            await sleep(3_000);
            const again = await ask(on, "And what is next?");
            await settle(on);
            await sleep(10_000);
            const later = peer.requests
                .filter(({ caller }) => caller === "memory_capture")
                .slice(captures);
            note(label, {
                first: seen,
                second: again,
                queue: store.queue(on.sessionId),
                "requests for memory since, and those that hold the rule typed then": [
                    later.length,
                    later.filter(({ request }) => (request?.lastUser ?? "").includes(rule.typed))
                        .length,
                ],
                list: await on.command(
                    "eidnara-memory-mark",
                    `list ${rule.typed.split(" ").slice(0, 3).join(" ")}`,
                ),
                told: on.told,
            });
            await on.close();
        });
    }
    if (folded) {
        const earlier = folded;
        await attempt(
            "C11e the session that the release folded, gone on with (sentence 19)",
            async () => {
                const on = await home.open(earlier.session);
                const seen = await ask(on, "Let us go on.");
                note("C11e the session that the release folded, gone on with (sentence 19)", {
                    "a summarized history in the request": seen.sessionHistory,
                    "bytes of the request messages": seen.messagesBytes,
                    "fillers that the request holds whole": seen.fillers,
                    "summaries in the store": store.summaries(on.sessionId).length,
                    told: on.told,
                });
                await on.close();
            },
        );
    }
    await attempt("C11f a new session behind all that (sentences 11, 13 and 15)", async () => {
        const fresh = await home.open();
        note("C11f a new session behind all that (sentences 11, 13 and 15)", {
            ...(await ask(fresh, "Good morning.")),
            told: fresh.told,
        });
        await fresh.close();
    });

    setOwnFile({
        ...OWN_FILE,
        memory: { ...((OWN_FILE.memory as object) ?? {}), auto_capture: false },
    });
    await attempt("C12 memory.auto_capture false (sentences 15 and 16)", async () => {
        const quiet = await home.open();
        const captures = peer.requests.filter(({ caller }) => caller === "memory_capture").length;
        const seen = await ask(quiet, "Good morning.");
        await ask(quiet, "Good evening.");
        await state(quiet, R4);
        await sleep(12_000);
        note("C12 memory.auto_capture false (sentences 15 and 16)", {
            first: seen,
            queue: store.queue(quiet.sessionId),
            told: quiet.told,
            "requests for memory since":
                peer.requests.filter(({ caller }) => caller === "memory_capture").length - captures,
            status: await command(quiet, "eidnara-status", ""),
        });
        await quiet.close();
    });

    setOwnFile({ ...OWN_FILE, enabled: false });
    let offSession = "";
    await attempt("C13 enabled false (sentences 13 and 14)", async () => {
        const off = await home.open();
        offSession = off.sessionId;
        const captures = peer.requests.filter(({ caller }) => caller === "memory_capture").length;
        const seen = await ask(off, "Good morning.");
        const typed = await state(off, R5);
        await sleep(12_000);
        note("C13 enabled false: a session (sentence 13)", {
            first: seen,
            second: typed,
            queue: store.queue(off.sessionId),
            told: off.told,
            "requests for memory since":
                peer.requests.filter(({ caller }) => caller === "memory_capture").length - captures,
        });
        note(
            "C13b eidnara doctor with enabled false (sentence 14)",
            cli(["doctor", "--harness", HARNESS === "Pi" ? "pi" : "opencode"]),
        );
        await off.close();
    });
    setOwnFile({ ...OWN_FILE, enabled: true });
    await attempt("C14 on again by changing the file (sentence 13)", async () => {
        const on = await home.open();
        const captures = peer.requests.filter(({ caller }) => caller === "memory_capture").length;
        const seen = await ask(on, "Good morning.");
        await untilOn(on);
        await settle(on);
        await sleep(10_000);
        const later = peer.requests
            .slice()
            .filter(({ caller }) => caller === "memory_capture")
            .slice(captures);
        note("C14 on again by changing the file (sentence 13)", {
            first: seen,
            second: await ask(on, "What is next?"),
            "the queue of the session that was typed in while off": store.queue(offSession),
            "requests for memory since, and those that hold what was typed while off": [
                later.length,
                later.filter(({ request }) => (request?.lastUser ?? "").includes(R5.typed)).length,
            ],
            told: on.told,
        });
        await on.close();
    });

    setOwnFile({
        ...OWN_FILE,
        memory: { ...((OWN_FILE.memory as object) ?? {}), auto_inject: { enabled: false } },
    });
    await attempt("C15 memory.auto_inject.enabled false (sentence 17)", async () => {
        const bare = await home.open();
        const seen = await ask(bare, "Good morning.");
        await untilOn(bare);
        note("C15 memory.auto_inject.enabled false (sentence 17)", {
            first: seen,
            later: await ask(bare, "What is next?"),
            told: bare.told,
        });
        await bare.close();
    });

    setOwnFile({ ...OWN_FILE, todowrite: { enabled: false } });
    await attempt("C16 todowrite.enabled false (sentence 18)", async () => {
        const plainer = await home.open();
        const seen = await ask(plainer, "Good morning.");
        note("C16 todowrite.enabled false (sentence 18)", {
            tools: seen.tools,
            told: plainer.told,
        });
        await plainer.close();
    });

    setOwnFile(OWN_FILE);
    await attempt("C16a the smallest budget of the block", () =>
        smallBudget("C16a a session under memory.injection_budget_tokens 500 (sentences 5 and 9)"),
    );
    await attempt("C16b Pi beside another extension with a tool named todowrite", () =>
        besideRival("C16b Pi beside another extension with a tool named todowrite (sentence 18)"),
    );
    setOwnFile({});
    await attempt("C17 no summarizer model named (sentence 19)", () =>
        fold("C17 no summarizer model named (sentence 19)", 8),
    );
    note("the harness's own compaction now", { set: home.ownCompaction(true) });
    await attempt(
        "C17b no summarizer model named, the harness's own compaction on (sentence 19)",
        () =>
            fold(
                "C17b no summarizer model named, the harness's own compaction on (sentence 19)",
                8,
            ),
    );
    setOwnFile(OWN_FILE);
    await attempt(
        "C18b a summarizer model named, the harness's own compaction on (sentence 19)",
        () =>
            fold(
                "C18b a summarizer model named, the harness's own compaction on (sentence 19)",
                16,
            ),
    );
    note("the harness's own compaction now", { set: home.ownCompaction(false) });
    await attempt("C18 a summarizer model named (sentences 18 and 19)", () =>
        fold("C18 a summarizer model named (sentences 18 and 19)", 16),
    );

    await attempt("C19 the tool mode of the later build (sentence 20)", async () => {
        const seen = await toolMode(hostBinary(), home.shell(), home.workdir, "prefix zq17");
        note("C19 the tool mode of the later build (sentence 20)", seen);
        const unlisted = await toolMode(hostBinary(), home.shell(), home.workdir, undefined, {
            name: "memory_write",
            arguments: {
                request_id: "w1",
                write: {
                    put: {
                        name: "h622",
                        memory: {
                            category: "FACT",
                            summary: "The tool mode wrote this line, h622.",
                            rationale: "",
                        },
                    },
                },
            },
        });
        note(
            "C19a a call of memory_write by its name under the release README's launch, which lists no such tool (sentence 20)",
            { called: unlisted.called, stderr: unlisted.stderr.slice(-600) },
        );
        const write = seen.tools.find((name) => /write/.test(name));
        if (write) {
            const bodiesOf = bodies.length;
            const tried = await toolMode(hostBinary(), home.shell(), home.workdir, undefined, {
                name: write,
                arguments: {
                    text: "The tool mode wrote this line, h622.",
                    category: "FACT",
                    summary: "The tool mode wrote this line, h622.",
                },
            });
            note("C19b a call of the third tool under the release README's launch (sentence 20)", {
                called: tried.called,
                stderr: tried.stderr,
                bodies: bodies.length - bodiesOf,
            });
        }
    });
    note("C20 eidnara daemon status at the end", cli(["daemon", "status"]));
    writeFileSync(
        join(OUT, "requests.json"),
        JSON.stringify(
            peer.requests.map(({ caller, status, toolNames, lastUser }) => ({
                caller,
                status,
                tools: toolNames.length,
                lastUser: lastUser.slice(0, 200),
            })),
            null,
            1,
        ),
    );
    await ends.run();
    note("the end", { hosts: hostsOf(home.dataDir) });
    home.clear(join(OUT, "logs"));
}

await main().catch(async (error) => {
    note("the walk broke off", {
        threw: String(error instanceof Error ? (error.stack ?? error.message) : error).slice(
            0,
            4_000,
        ),
    });
    await ends.run();
    process.exitCode = 1;
});
process.exit();
