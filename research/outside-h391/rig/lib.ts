// Seat h391 (use, usability; O3.2): the rig of the walk of the named files. Research of an outside seat; it stands on
// the seat's branch alone. A real Pi (RPC mode) with the built plugin, the tip's daemon library as the repository's
// `direct_host_fixture`, and a scripted model behind the repository's mock provider.
//
// The model's script is given beside the prompt and never inside it, so that a user's message holds only what a
// person typed: a turn's tool calls are a list, and the matcher sends the next one for each main request of the turn.
import { Database } from "bun:sqlite";
import { execFileSync, spawnSync } from "node:child_process";
import { createHash } from "node:crypto";
import {
    appendFileSync,
    existsSync,
    lstatSync,
    mkdirSync,
    mkdtempSync,
    readdirSync,
    readFileSync,
    realpathSync,
    rmSync,
    symlinkSync,
    writeFileSync,
} from "node:fs";
import { tmpdir } from "node:os";
import { dirname, join } from "node:path";

import { MockProvider } from "../../../packages/e2e-tests/src/mock-provider/server.ts";
import { finalAssistantText } from "../../../packages/e2e-tests/src/pi-harness.ts";
import {
    PiRpcClient,
    requireSuccessfulResponse,
} from "../../../packages/e2e-tests/src/pi-runner/rpc-client.ts";
import { awaitStore } from "../../../packages/e2e-tests/src/pi-runner/rust-fixture.ts";
import { createPiIsolatedEnv, PI_CLI, type PiIsolatedEnv } from "../../../packages/e2e-tests/src/pi-runner/spawn.ts";
import { noteFixtureRoot } from "../../../packages/e2e-tests/src/rust-runner/fixture-root.ts";
import {
    buildDirectHostFixture,
    HermeticHostStack,
} from "../../../packages/e2e-tests/src/rust-runner/hermetic-host.ts";

export const RECORDS = process.env.H391_RECORDS ?? join(import.meta.dir, "..", "records");

export interface Call {
    tool: string;
    input: Record<string, unknown>;
}
interface Block {
    type?: string;
    text?: string;
    content?: unknown;
    name?: string;
    input?: unknown;
}
export interface Message {
    role?: string;
    content?: unknown;
}
const blocksOf = (message: Message): Block[] =>
    Array.isArray(message.content)
        ? (message.content as Block[])
        : [{ type: "text", text: String(message.content ?? "") }];

const USAGE = { input_tokens: 2_000, output_tokens: 20, cache_creation_input_tokens: 0, cache_read_input_tokens: 0 };

/** How many tool results stand behind the newest message of the user that holds text of its own. */
export function resultsBehindNewestTyped(messages: Message[]): { results: string[]; typed: string } {
    const results: string[] = [];
    for (let i = messages.length - 1; i >= 0; i--) {
        const message = messages[i] as Message;
        if (message.role !== "user") continue;
        const blocks = blocksOf(message);
        const mine = blocks.filter((block) => block.type === "tool_result");
        for (const block of mine.reverse()) {
            const content = block.content;
            results.unshift(
                typeof content === "string"
                    ? content
                    : Array.isArray(content)
                      ? (content as Block[]).map((inner) => inner?.text ?? "").join("\n")
                      : "",
            );
        }
        const texts = blocks
            .filter((block) => block.type === "text" && typeof block.text === "string")
            .map((block) => block.text as string)
            .filter((text) => !text.includes("<session-history>"));
        if (texts.length > 0) return { results, typed: texts.join("\n") };
    }
    return { results, typed: "" };
}

export function everyText(body: Record<string, unknown>): string {
    const parts: string[] = [];
    if (typeof body.system === "string") parts.push(body.system);
    else if (Array.isArray(body.system)) for (const block of body.system as Block[]) if (block?.text) parts.push(block.text);
    for (const message of (body.messages ?? []) as Message[])
        for (const block of blocksOf(message)) if (block.type === "text" && block.text) parts.push(block.text);
    return parts.join("\n");
}

/** The `<project-memory>` block of a request, or "" where it has none. */
export function blockOf(body: Record<string, unknown>): string {
    const shown = everyText(body);
    const from = shown.indexOf("<project-memory>");
    if (from < 0) return "";
    const to = shown.indexOf("</project-memory>", from);
    return shown.slice(from, to < 0 ? undefined : to + "</project-memory>".length);
}

/** The lines of one element of the block, without the element's own two lines. */
export function elementLines(block: string, element: string): string[] {
    const open = block.indexOf(`<${element}`);
    if (open < 0) return [];
    const close = block.indexOf(`</${element}>`, open);
    const inner = block.slice(block.indexOf("\n", open) + 1, close < 0 ? undefined : close);
    return inner.split("\n").filter((line) => line.length > 0);
}

export interface Turn {
    step: string;
    typed: string;
    calls: Call[];
    answer: string;
    results: string[];
    /** The lines of the NAMED_FILES element in the first main request of the turn. */
    named: string[];
    /** The lines of the CHANGED_DOCS element there. */
    changed: string[];
    /** The same two in the last main request of the turn. */
    namedLast: string[];
    block: string;
    mainRequests: number;
    notices: string[];
}

export class Session {
    readonly notices: string[] = [];
    private readonly stop: () => void;
    constructor(
        readonly rig: Rig,
        readonly rpc: PiRpcClient,
        readonly root: string,
    ) {
        this.stop = rpc.onEvent((event) => {
            if (event.type === "extension_ui_request" && (event.method === "notify" || event.method === "confirm"))
                this.notices.push(`${String(event.method)}: ${String(event.message)}`);
        });
    }

    async state(): Promise<{ sessionId?: string; sessionFile?: string }> {
        return requireSuccessfulResponse(
            await this.rpc.sendCommand<{ sessionId?: string; sessionFile?: string }>("get_state"),
        );
    }

    /** One typed message, with the tool calls the scripted model makes behind it, in order. */
    async say(step: string, text: string, calls: Call[] = [], final = "Done.", together = false): Promise<Turn> {
        const rig = this.rig;
        rig.script = { calls, final, together };
        const before = rig.mock.requests().length;
        const noticesBefore = this.notices.length;
        let capturing = false;
        const stop = this.rpc.onEvent((event) => {
            if (event.type === "agent_start") capturing = true;
        });
        const ended = this.rpc.waitForEvent((event) => capturing && event.type === "agent_end", {
            timeoutMs: 180_000,
            label: `agent_end of ${step}`,
        });
        try {
            requireSuccessfulResponse(
                await this.rpc.sendCommand("prompt", { message: text }, { timeoutMs: 180_000, label: "prompt response" }),
            );
            const end = await ended;
            const main = rig.mock
                .requests()
                .slice(before)
                .filter((request) => isMain(request.body as Record<string, unknown>));
            const first = (main[0]?.body ?? {}) as Record<string, unknown>;
            const last = (main.at(-1)?.body ?? {}) as Record<string, unknown>;
            const block = blockOf(first);
            const turn: Turn = {
                step,
                typed: text,
                calls,
                answer: finalAssistantText(end) ?? "",
                results: resultsBehindNewestTyped((last.messages ?? []) as Message[]).results,
                named: elementLines(block, "NAMED_FILES"),
                changed: elementLines(block, "CHANGED_DOCS"),
                namedLast: elementLines(blockOf(last), "NAMED_FILES"),
                block,
                mainRequests: main.length,
                notices: this.notices.slice(noticesBefore),
            };
            rig.turns.push(turn);
            rig.log(`${step}: named=${turn.named.length} changed=${turn.changed.length} requests=${main.length} answer=${JSON.stringify(turn.answer).slice(0, 80)}`);
            return turn;
        } catch (error) {
            void ended.catch(() => undefined);
            throw new Error(`${String(error)}\n--- pi stderr ---\n${this.rpc.getStderr().slice(-3000)}`);
        } finally {
            stop();
            rig.script = null;
        }
    }

    /** What the extension shows for a command line: its notice, or the question it asks first. */
    async command(line: string, method: "notify" | "confirm" = "notify", heading = "", timeoutMs = 30_000): Promise<string> {
        const shown = this.rpc.waitForEvent(
            (event) =>
                event.type === "extension_ui_request" && event.method === method && String(event.message).startsWith(heading),
            { label: line, timeoutMs },
        );
        void this.rpc.sendCommand("prompt", { message: line }).catch(() => undefined);
        try {
            const answer = String((await shown).message);
            this.rig.log(`${line} -> ${JSON.stringify(answer).slice(0, 160)}`);
            return answer;
        } catch (error) {
            return `NO ANSWER within ${timeoutMs} ms: ${String(error).slice(0, 200)}`;
        }
    }

    /** The first thing the extension shows behind a command line, a notice or a question, with its kind in front. */
    async ask(line: string, timeoutMs = 20_000): Promise<string> {
        const shown = this.rpc.waitForEvent(
            (event) => event.type === "extension_ui_request" && (event.method === "notify" || event.method === "confirm" || event.method === "select" || event.method === "input"),
            { label: line, timeoutMs },
        );
        void this.rpc.sendCommand("prompt", { message: line }).catch(() => undefined);
        try {
            const event = await shown;
            const answer = `${String(event.method)}: ${String(event.message ?? event.title ?? "")}`;
            this.rig.log(`${line} -> ${JSON.stringify(answer).slice(0, 200)}`);
            return answer;
        } catch (error) {
            return `NO ANSWER within ${timeoutMs} ms: ${String(error).slice(0, 160)}`;
        }
    }

    async close(): Promise<void> {
        this.stop();
        await this.rpc.shutdown().catch(() => undefined);
    }
}

function isMain(body: Record<string, unknown>): boolean {
    const tools = Array.isArray(body.tools) ? (body.tools as Array<{ name?: string }>) : [];
    return tools.some((tool) => tool?.name === "read");
}

/** What the rig needs of a daemon: the repository's fixture, or the daemon that an installed plugin starts itself. */
export interface Host {
    /** The file that names the daemon to the plugin; unset where the plugin starts its own. */
    readonly connectionFile?: string;
    restartHost(): Promise<void>;
    terminateHost(): Promise<void>;
    hostLog(): string;
    stop(): Promise<void>;
}

/**
 * The daemon of an installation made by the README's steps: the plugin of a Pi session starts it from the installed
 * payload, under the person's own home, and the installed `eidnara daemon stop` ends it. A restart here is a stop:
 * the next session starts the daemon anew, and it reads the person's one file.
 */
export class InstalledHost implements Host {
    constructor(
        readonly installDir: string,
        readonly env: PiIsolatedEnv,
    ) {}

    childEnv(): Record<string, string> {
        return {
            PATH: `${join(this.installDir, "node_modules", ".bin")}:${process.env.PATH ?? ""}`,
            HOME: this.env.baseDir,
            XDG_CONFIG_HOME: this.env.configDir,
            XDG_DATA_HOME: this.env.dataDir,
            XDG_CACHE_HOME: this.env.cacheDir,
            TMPDIR: process.env.TMPDIR ?? "/tmp",
            NO_COLOR: "1",
        };
    }

    run(program: string, args: string[]): { command: string; status: number | null; stdout: string; stderr: string } {
        const ran = spawnSync(program, args, { encoding: "utf8", timeout: 120_000, env: this.childEnv() });
        return { command: `${program.split("/").at(-1)} ${args.join(" ")}`, status: ran.status, stdout: ran.stdout ?? "", stderr: ran.stderr ?? "" };
    }

    eidnara(...args: string[]) {
        return this.run(join(this.installDir, "node_modules", ".bin", "eidnara"), args);
    }

    hostBinary(...args: string[]) {
        return this.run(join(this.installDir, "node_modules", "@eidnara", "host-linux-x64-gnu", "payload", "bin", "eidnara-host"), args);
    }

    async untilState(word: string, timeoutMs: number): Promise<string> {
        const deadline = Date.now() + timeoutMs;
        let last = "";
        for (;;) {
            const status = this.eidnara("daemon", "status");
            last = `${status.stdout}${status.stderr}`;
            if (last.includes(word)) return last;
            if (Date.now() > deadline) return `NOT ${word} within ${timeoutMs} ms: ${last.slice(0, 400)}`;
            await Bun.sleep(500);
        }
    }

    async terminateHost(): Promise<void> {
        this.eidnara("daemon", "stop");
        await this.untilState("stopped", 60_000);
    }

    async restartHost(): Promise<void> {
        await this.terminateHost();
    }

    hostLog(): string {
        const log = join(this.env.dataDir, ".eidnara-coordination", "eidnara.log");
        return existsSync(log) ? readFileSync(log, "utf8") : "";
    }

    async stop(): Promise<void> {
        await this.terminateHost();
    }
}

export class Rig {
    script: { calls: Call[]; final: string; together?: boolean } | null = null;
    readonly turns: Turn[] = [];
    private calls = 0;
    private toolsRecorded = false;
    /** The author's and the committer's time of the commits that `git` makes, where set. */
    gitDate: string | null = null;
    private readonly sessions: Session[] = [];

    private constructor(
        readonly name: string,
        readonly mock: MockProvider,
        readonly baseURL: string,
        readonly stack: Host,
        readonly env: PiIsolatedEnv,
        readonly hostRoot: string,
        readonly dataDir: string,
        readonly userFile: Record<string, unknown>,
    ) {}

    /**
     * The rig over an installation made by the README's steps in `installDir`: no fixture, no file that names a
     * daemon. The first Pi session starts the daemon from the installed payload, with the person's home as its own.
     */
    static async startInstalled(name: string, installDir: string, userFile: Record<string, unknown>): Promise<Rig> {
        const env = createPiIsolatedEnv();
        // The plugin that Pi loads is the installed package, and no other.
        symlinkSync(join(installDir, "node_modules", "@eidnara", "pi"), env.pluginDir, "dir");
        const host = new InstalledHost(installDir, env);
        const mock = new MockProvider();
        const { baseURL } = await mock.start();
        // The repository's test defaults turn promotion off (`memory.auto_promote`), which a person's file does not.
        const rig = new Rig(name, mock, baseURL, host, env, env.dataDir, env.dataDir, { memory: { enabled: true }, ...(process.env.H391_NO_SUMMARIZER === "1" ? {} : { history_summarizer: { model: "anthropic/claude-haiku-4-5" } }), ...userFile });
        mock.addMatcher((body) => rig.answer(body as Record<string, unknown>));
        mock.setDefault({ text: "ok", usage: USAGE });
        mkdirSync(join(RECORDS, name), { recursive: true });
        rig.log(`rig ${name}: installed in ${installDir}, Pi home ${env.baseDir}, data root ${env.dataDir}`);
        // The daemon's first start: a session of a project of its own, until the daemon says that it runs.
        const warm = rig.project("warm", { "NOTICE.txt": "a project that starts the daemon\n" });
        const session = await rig.open(warm);
        await session.say("warm.1", "Good morning.", [], "Good morning.");
        rig.log(`daemon status: ${(await host.untilState("running", 180_000)).slice(0, 300).replaceAll("\n", " ")}`);
        await Bun.sleep(3_000);
        await session.say("warm.2", "Thank you.", [], "Good.");
        rig.record("warm-notices.json", session.notices);
        await session.close();
        return rig;
    }

    /** Whether the rig stands over an installation and not over the fixture. */
    get installed(): InstalledHost | null {
        return this.stack instanceof InstalledHost ? this.stack : null;
    }

    /** One command of `eidnara-host` against this rig's data root, as an operator of that daemon runs it. */
    hostCli(...args: string[]): { command: string; status: number | null; stdout: string; stderr: string } {
        const installed = this.installed;
        if (installed) return installed.hostBinary(...args);
        const home = join(this.env.baseDir, "cli-home");
        mkdirSync(join(home, ".config"), { recursive: true });
        const ran = spawnSync(join(import.meta.dir, "../../../target/debug/eidnara-host"), args, {
            encoding: "utf8",
            timeout: 120_000,
            env: { PATH: process.env.PATH ?? "", HOME: home, XDG_CONFIG_HOME: join(home, ".config"), XDG_DATA_HOME: this.dataDir },
        });
        return { command: `eidnara-host ${args.join(" ")}`, status: ran.status, stdout: ran.stdout ?? "", stderr: ran.stderr ?? "" };
    }

    static async start(
        name: string,
        daemonConfig: Record<string, unknown> = {},
        userFile: Record<string, unknown> = {},
    ): Promise<Rig> {
        const installDir = process.env.H391_INSTALLED;
        if (installDir) return Rig.startInstalled(name, installDir, userFile);
        const hostRoot = noteFixtureRoot(realpathSync(mkdtempSync(join(tmpdir(), "h391h-"))));
        const dataDir = join(hostRoot, "data");
        mkdirSync(dataDir, { recursive: true });
        const stack = await HermeticHostStack.start({
            dataDir,
            fixtureBin: await buildDirectHostFixture(),
            startTimeoutMs: 120_000,
            daemonConfig,
        });
        const env = createPiIsolatedEnv();
        await awaitStore(stack, env.workdir);
        const mock = new MockProvider();
        const { baseURL } = await mock.start();
        const rig = new Rig(name, mock, baseURL, stack, env, hostRoot, dataDir, userFile);
        mock.addMatcher((body) => rig.answer(body as Record<string, unknown>));
        mock.setDefault({ text: "ok", usage: USAGE });
        mkdirSync(join(RECORDS, name), { recursive: true });
        rig.log(`rig ${name}: host root ${hostRoot}, Pi home ${env.baseDir}`);
        return rig;
    }

    private answer(body: Record<string, unknown>) {
        const script = this.script;
        if (!script || !isMain(body)) return null;
        const tools = body.tools as Array<{ name?: string }>;
        if (!this.toolsRecorded) {
            this.toolsRecorded = true;
            this.record("tools.json", body.tools);
        }
        const { results } = resultsBehindNewestTyped((body.messages ?? []) as Message[]);
        if (results.length < script.calls.length) {
            if (script.together) {
                // Every call of the turn in one answer of the model, as an agent reads several files at once.
                const left = script.calls.slice(results.length);
                return {
                    content: left.map((each) => ({ type: "tool_use", id: `toolu_h391_${++this.calls}`, name: each.tool, input: each.input })),
                    stop_reason: "tool_use" as const,
                    usage: USAGE,
                };
            }
            const call = script.calls[results.length] as Call;
            const name = tools.find((tool) => tool?.name === call.tool)?.name;
            if (!name) return { text: `No tool ${call.tool} is published to me.`, usage: USAGE };
            return {
                content: [{ type: "tool_use", id: `toolu_h391_${++this.calls}`, name, input: call.input }],
                stop_reason: "tool_use" as const,
                usage: USAGE,
            };
        }
        return { text: script.final, usage: USAGE };
    }

    log(line: string): void {
        appendFileSync(join(RECORDS, this.name, "walk.log"), `${new Date().toISOString()} ${line}\n`);
    }

    record(file: string, value: unknown): void {
        const path = join(RECORDS, this.name, file);
        mkdirSync(dirname(path), { recursive: true });
        writeFileSync(path, typeof value === "string" ? value : `${JSON.stringify(value, null, 1)}\n`);
    }

    /** A project directory below the person's home, as a Git repository with one commit of `files`. */
    project(name: string, files: Record<string, string>, git = true): string {
        const root = join(this.env.baseDir, "p", name);
        mkdirSync(root, { recursive: true });
        for (const [path, body] of Object.entries(files)) {
            mkdirSync(dirname(join(root, path)), { recursive: true });
            writeFileSync(join(root, path), body);
        }
        if (git) {
            this.git(root, "init", "-q", "-b", "main");
            this.git(root, "add", "-A");
            this.git(root, "commit", "-q", "-m", "the project as it began");
        }
        return realpathSync(root);
    }

    git(root: string, ...args: string[]): string {
        return execFileSync(
            "git",
            ["-C", root, "-c", "user.name=Seat h391", "-c", "user.email=h391@example.invalid", "-c", "commit.gpgsign=false", ...args],
            { encoding: "utf8", env: { ...process.env, HOME: this.env.baseDir, GIT_CONFIG_NOSYSTEM: "1", ...(this.gitDate ? { GIT_AUTHOR_DATE: this.gitDate, GIT_COMMITTER_DATE: this.gitDate } : {}) } },
        );
    }

    /** A new Pi process in `cwd` (the project's root where unset): a new session, or the session of `sessionFile`. */
    async open(root: string, options: { cwd?: string; sessionFile?: string; eidnara?: Record<string, unknown> } = {}): Promise<Session> {
        const rpc = new PiRpcClient({
            env: { ...this.env, workdir: options.cwd ?? root },
            mockProviderURL: this.baseURL,
            eidnaraConfig: { ...this.userFile, ...(this.stack.connectionFile ? { host: { connection_file: this.stack.connectionFile } } : {}), ...(options.eidnara ?? {}) },
            // An installed build's daemon makes model calls of its own: every address but this host's own is closed to
            // Pi and to the daemon that it starts, by a proxy at a port where nothing listens.
            ...(this.installed && PI_CLI !== null ? { command: PI_CLI, extraEnv: CLOSED_NETWORK } : {}),
            ...(options.sessionFile ? { sessionFile: options.sessionFile } : {}),
        });
        await rpc.start();
        const session = new Session(this, rpc, root);
        this.sessions.push(session);
        return session;
    }

    /** Waits until the daemon's background writes behind the last turn had their time. */
    async settle(ms = 1_500): Promise<void> {
        await Bun.sleep(ms);
    }

    async stop(keep = false): Promise<void> {
        this.record("turns.json", this.turns.map(({ block: _block, ...rest }) => rest));
        for (const session of this.sessions) await session.close();
        await this.mock.stop();
        this.record("host-log-tail.txt", this.stack.hostLog().slice(-20_000));
        await this.stack.stop().catch((error) => this.record("stop-error.txt", String(error)));
        if (!keep) for (const dir of [this.env.baseDir, this.hostRoot]) if (existsSync(dir)) rmSync(dir, { recursive: true, force: true });
    }
}

/** Every regular file below `dir`, links not followed. */
export function filesBelow(dir: string): string[] {
    const found: string[] = [];
    const visit = (at: string) => {
        for (const name of readdirSync(at)) {
            const path = join(at, name);
            const stat = lstatSync(path);
            if (stat.isDirectory()) visit(path);
            else if (stat.isFile()) found.push(path);
        }
    };
    if (existsSync(dir)) visit(dir);
    return found.sort();
}

export interface Needle {
    name: string;
    /** What the needle is: `body`, `path`, `length`, `sha256-hex`, `sha256-raw`. */
    kind: string;
    bytes: Buffer;
}

/** The needles of one file: a word of its body, its SHA-256 as digits and as bytes, and its path. */
export function needlesOf(path: string, body: string, marker: string): Needle[] {
    const digest = createHash("sha256").update(body).digest();
    return [
        { name: path, kind: "body", bytes: Buffer.from(marker) },
        { name: path, kind: "sha256-hex", bytes: Buffer.from(digest.toString("hex")) },
        { name: path, kind: "sha256-raw", bytes: digest },
        { name: path, kind: "path", bytes: Buffer.from(path) },
    ];
}

function count(haystack: Buffer, needle: Buffer): number {
    let found = 0;
    for (let at = haystack.indexOf(needle); at >= 0; at = haystack.indexOf(needle, at + 1)) found += 1;
    return found;
}

export interface Hit {
    place: string;
    file: string;
    name: string;
    kind: string;
    /** Occurrences in the file's raw bytes. */
    raw: number;
    /** Cells of the file's SQLite tables that hold the needle, as `table.column`. */
    cells: string[];
}

/** Searches every file of each place for each needle: the raw bytes, and each cell of each table of a SQLite file. */
export function scan(places: Record<string, string>, needles: Needle[]): { hits: Hit[]; files: number; bytes: number } {
    const hits: Hit[] = [];
    let files = 0;
    let bytes = 0;
    for (const [place, dir] of Object.entries(places)) {
        for (const file of filesBelow(dir)) {
            const raw = readFileSync(file);
            files += 1;
            bytes += raw.length;
            const cells = new Map<Needle, string[]>();
            if (raw.subarray(0, 15).toString() === "SQLite format 3") {
                try {
                    const db = new Database(file, { readonly: true });
                    try {
                        const tables = db.query<{ name: string }, []>("SELECT name FROM sqlite_master WHERE type='table'").all();
                        for (const { name: table } of tables) {
                            let rows: Array<Record<string, unknown>> = [];
                            try {
                                rows = db.query<Record<string, unknown>, []>(`SELECT * FROM "${table}"`).all();
                            } catch {
                                continue;
                            }
                            for (const row of rows)
                                for (const [column, value] of Object.entries(row)) {
                                    const cell =
                                        typeof value === "string" ? Buffer.from(value) : value instanceof Uint8Array ? Buffer.from(value) : null;
                                    if (!cell) continue;
                                    for (const needle of needles)
                                        if (cell.includes(needle.bytes)) cells.set(needle, [...(cells.get(needle) ?? []), `${table}.${column}`]);
                                }
                        }
                    } finally {
                        db.close();
                    }
                } catch {
                    // A file that does not open as a database is searched as bytes alone.
                }
            }
            for (const needle of needles) {
                const found = count(raw, needle.bytes);
                const inCells = cells.get(needle) ?? [];
                if (found > 0 || inCells.length > 0)
                    hits.push({ place, file: file.slice(dir.length + 1), name: needle.name, kind: needle.kind, raw: found, cells: inCells });
            }
        }
    }
    return { hits, files, bytes };
}

/** The rows of every table of a SQLite file one of whose cells holds `needle`, each cell cut at 400 characters. */
export function rowsHolding(file: string, needle: string): Array<{ table: string; row: Record<string, string> }> {
    const found: Array<{ table: string; row: Record<string, string> }> = [];
    const db = new Database(file, { readonly: true });
    try {
        for (const { name: table } of db.query<{ name: string }, []>("SELECT name FROM sqlite_master WHERE type='table'").all()) {
            let rows: Array<Record<string, unknown>> = [];
            try {
                rows = db.query<Record<string, unknown>, []>(`SELECT * FROM "${table}"`).all();
            } catch {
                continue;
            }
            for (const row of rows) {
                const shown: Record<string, string> = {};
                let holds = false;
                for (const [column, value] of Object.entries(row)) {
                    const text = value instanceof Uint8Array ? Buffer.from(value).toString("latin1") : String(value);
                    if (text.includes(needle)) holds = true;
                    shown[column] = text.length > 400 ? `${text.slice(0, 400)}...(${text.length})` : text;
                }
                if (holds) found.push({ table, row: shown });
            }
        }
    } finally {
        db.close();
    }
    return found;
}

/** The rows that the recorder of named files wrote, read from the Kernel's file as it stands. */
export function namedRows(dataDir: string): Array<{ object_id: string; path: string; rationale: string; invalidated: string }> {
    const file = join(dataDir, "eidnara", "context", "kernel", "kernel.sqlite");
    if (!existsSync(file)) return [];
    const db = new Database(file, { readonly: true });
    try {
        const rows = db
            .query<{ object_id: string; decision_payload: Uint8Array | string; invalidated_commit_seq: number | null }, []>(
                "SELECT object_id, decision_payload, invalidated_commit_seq FROM decisions WHERE decision_kind = 'named_file_use' ORDER BY created_commit_seq",
            )
            .all();
        return rows.map((row) => {
            const text = typeof row.decision_payload === "string" ? row.decision_payload : Buffer.from(row.decision_payload).toString("utf8");
            let payload: { summary?: string; rationale?: string } = {};
            try {
                payload = JSON.parse(text) as { summary?: string; rationale?: string };
            } catch {
                payload = { summary: text };
            }
            return { object_id: row.object_id, path: String(payload.summary), rationale: String(payload.rationale), invalidated: String(row.invalidated_commit_seq) };
        });
    } finally {
        db.close();
    }
}

/** The environment that closes every address but this host's own: a proxy at a port where nothing listens. */
const CLOSED_NETWORK = {
    HTTPS_PROXY: "http://127.0.0.1:9",
    HTTP_PROXY: "http://127.0.0.1:9",
    https_proxy: "http://127.0.0.1:9",
    http_proxy: "http://127.0.0.1:9",
    NO_PROXY: "127.0.0.1,localhost",
    no_proxy: "127.0.0.1,localhost",
};
