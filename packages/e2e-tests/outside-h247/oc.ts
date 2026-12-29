/**
 * Outside seat h247: one class of message in an OpenCode session, then a later OpenCode session of the same project.
 *
 *   TMPDIR=<scratch> EIDNARA_E2E_DIRECT_HOST_FIXTURE_BIN=<release fixture> bun outside-h247/oc.ts <class> <out-dir>
 */

import { spawn, spawnSync } from "node:child_process";
import { mkdirSync, rmSync, writeFileSync } from "node:fs";
import { dirname, join } from "node:path";
import * as runner from "../src/opencode-runner/spawn";
import { RustTestHarness, requestSessionId } from "../src/rust-harness";
import { buildDirectHostFixture, HermeticHostStack } from "../src/rust-runner/hermetic-host";
import {
    admissions,
    capturePrompt,
    classNamed,
    type Io,
    install,
    MEMORY_CONFIG,
    memoryBlock,
    newScript,
    PROJECT_OFF,
    queue,
    type RunRecord,
    storedRows,
    toolResult,
    USAGE,
    waitingIn,
} from "./lib";

const { MOCK_MODEL_ID } = runner;
const MODEL_REF = `mock-anthropic/${MOCK_MODEL_ID}`;
const klass = classNamed(process.argv[2] ?? "");
const outDir = process.argv[3] ?? ".";
const started = new Date().toISOString();
const notes: string[] = [];
const told: string[] = [];
const printed: string[] = [];

let workdir = "";
const projectFile = (): string => join(workdir, ".eidnara", "eidnara.jsonc");
function projectCapture(on: boolean): void {
    if (on) rmSync(projectFile(), { force: true });
    else {
        mkdirSync(dirname(projectFile()), { recursive: true });
        writeFileSync(projectFile(), PROJECT_OFF);
    }
}
let userCaptureOn = klass.startsWith?.userCapture !== false;
const daemonConfig = (on: boolean) => ({
    history_summarizer: { module_model: MODEL_REF },
    memory: { auto_capture: on },
});
const eidnaraConfig = () => ({
    history_summarizer: { model: MODEL_REF },
    memory: { ...MEMORY_CONFIG, auto_capture: userCaptureOn },
});

const fixture = await buildDirectHostFixture();
const script = newScript();
const h = await RustTestHarness.createWithHost(
    { mockDefault: { text: "Noted.", usage: USAGE }, eidnaraConfig: eidnaraConfig() },
    async (hostEnv) => {
        // The project's files stand before the OpenCode server starts, which the harness does behind this.
        workdir = hostEnv.workdir;
        for (const [path, content] of Object.entries(klass.files?.("opencode", workdir) ?? {})) {
            mkdirSync(dirname(join(workdir, path)), { recursive: true });
            writeFileSync(join(workdir, path), content);
        }
        if (klass.startsWith?.projectCapture === false) projectCapture(false);
        return HermeticHostStack.start({
            dataDir: hostEnv.dataDir,
            fixtureBin: fixture,
            startTimeoutMs: 120_000,
            daemonConfig: daemonConfig(userCaptureOn),
        });
    },
);
install(h.mock, script);
const dataDir = h.env.dataDir;

/** The environment of an `opencode run` over the harness's own directories, as the runner of this tree builds it where it has one. */
function runEnv(): Record<string, string> {
    const extraEnv = { EIDNARA_LOG_PATH: h.logPath, PWD: workdir };
    const own = (runner as unknown as { openCodeChildEnv?: (env: unknown, options: unknown) => Record<string, string> })
        .openCodeChildEnv;
    if (own) return own(h.env, { fixtureKey: true, extraEnv });
    const { PATH = "", TMPDIR = "", LANG = "C.UTF-8", TERM = "dumb" } = process.env;
    return {
        PATH,
        TMPDIR,
        LANG,
        TERM,
        HOME: dirname(h.env.configDir),
        OPENCODE_CONFIG_DIR: h.env.configDir,
        XDG_CONFIG_HOME: h.env.configDir,
        XDG_DATA_HOME: h.env.dataDir,
        XDG_CACHE_HOME: h.env.cacheDir,
        npm_config_audit: "false",
        ANTHROPIC_API_KEY: "test-key-not-real",
        ...extraEnv,
    };
}

interface Client {
    session: {
        prompt(args: unknown): Promise<{ data?: unknown; error?: unknown }>;
        command(args: unknown): Promise<{ data?: unknown; error?: unknown }>;
        fork(args: unknown): Promise<{ data?: { id?: string }; error?: unknown }>;
        messages(args: unknown): Promise<{ data?: unknown }>;
    };
    event: {
        subscribe(args: unknown): Promise<{
            stream: AsyncIterable<{ type?: string; properties?: Record<string, unknown> }>;
        }>;
    };
}
const client = (): Client => h.client as unknown as Client;
let listening = new AbortController();
async function listen(): Promise<void> {
    listening = new AbortController();
    try {
        const events = await client().event.subscribe({ query: { directory: workdir }, signal: listening.signal });
        void (async () => {
            for await (const { type, properties } of events.stream)
                if (type === "tui.toast.show")
                    told.push(`opencode toast: ${String(properties?.title ?? "")}: ${String(properties?.message ?? "")}`);
        })().catch(() => undefined);
    } catch (error) {
        notes.push(`no event stream: ${String(error)}`);
    }
}

const commit = spawnSync("git", ["rev-parse", "HEAD"], { encoding: "utf8" }).stdout.trim();
let session = "";
const record: RunRecord = {
    harness: "opencode",
    klass: klass.name,
    says: klass.says,
    commit,
    fixture,
    started,
    ended: "",
    asked: klass.asked("opencode"),
    offered: script.offered,
    extractions: script.answers,
    queue: [],
    captureStatus: undefined,
    rows: [],
    admissions: [],
    block: "",
    search: {},
    told,
    printed,
    notes,
};

async function settle(): Promise<void> {
    let quiet = 0;
    let offered = script.offered.length;
    for (let turn = 0; turn < 30; turn += 1) {
        await Bun.sleep(3_000);
        const waits = waitingIn(dataDir);
        if (waits === 0 && script.offered.length === offered) quiet += 1;
        else quiet = 0;
        offered = script.offered.length;
        if (quiet >= 3) return;
        // A source whose extraction the daemon refused waits for a later drain, which a further turn brings.
        if (waits > 0 && (turn === 12 || turn === 20)) await h.sendPrompt(session, "Thanks.");
    }
    notes.push(`${waitingIn(dataDir)} capture rows still wait behind 90 s`);
}

async function headless(text: string, json = false): Promise<void> {
    const args = ["run", "-m", MODEL_REF, ...(json ? ["--format", "json"] : []), text];
    const child = spawn("opencode", args, {
        cwd: workdir,
        env: runEnv(),
        stdio: ["ignore", "pipe", "pipe"],
    });
    let out = "";
    let err = "";
    child.stdout.on("data", (chunk) => {
        out += String(chunk);
    });
    child.stderr.on("data", (chunk) => {
        err += String(chunk);
    });
    const code = await Promise.race([
        new Promise<number | null>((resolve) => child.once("exit", (status) => resolve(status))),
        Bun.sleep(120_000).then(() => "timeout" as const),
    ]);
    if (child.exitCode === null && child.signalCode === null) child.kill("SIGKILL");
    printed.push(
        `opencode run${json ? " --format json" : ""}: exit ${String(code)}; stdout ${json ? `${out.length} bytes of events` : JSON.stringify(Bun.stripANSI(out).slice(0, 300))}; stderr ${JSON.stringify(Bun.stripANSI(err).slice(0, 600))}`,
    );
}

async function firstUserMessages(): Promise<string[]> {
    const listed = (await client().session.messages({ path: { id: session } })).data;
    return (Array.isArray(listed) ? (listed as Array<{ info?: { id?: string; role?: string } }>) : [])
        .filter((message) => message.info?.role === "user")
        .map((message) => String(message.info?.id));
}

async function fork(messageID?: string): Promise<void> {
    const forked = await client().session.fork({
        path: { id: session },
        query: { directory: workdir },
        body: messageID === undefined ? {} : { messageID },
    });
    if (typeof forked.data?.id !== "string") throw new Error(`fork failed: ${JSON.stringify(forked.error)}`);
    notes.push(`fork${messageID ? ` ahead of ${messageID}` : ""}: session ${session} became ${forked.data.id}`);
    session = forked.data.id;
}

const model = { providerID: "mock-anthropic", modelID: MOCK_MODEL_ID };
const io: Io = {
    harness: "opencode",
    workdir,
    say: async (text) => {
        await h.sendPrompt(session, text);
    },
    async sayWithFile(path, text) {
        // What the terminal's `@notes.txt` attaches: a file part ahead of the typed text.
        const sent = await client().session.prompt({
            path: { id: session },
            body: {
                model,
                parts: [
                    { type: "file", mime: "text/plain", filename: path, url: `file://${join(workdir, path)}` },
                    { type: "text", text },
                ],
            },
        });
        if (sent.error) throw new Error(`prompt with a file failed: ${JSON.stringify(sent.error)}`);
    },
    async command(name, args) {
        const sent = await client().session.command({
            path: { id: session },
            query: { directory: workdir },
            body: { command: name, arguments: args, model: MODEL_REF },
        });
        if (sent.error) {
            notes.push(`command /${name} answered an error: ${JSON.stringify(sent.error).slice(0, 400)}`);
            told.push(`opencode command /${name}: ${JSON.stringify(sent.error).slice(0, 400)}`);
        }
    },
    headless,
    settle,
    clone: () => fork(),
    async forkAtSecond() {
        const users = await firstUserMessages();
        if (users.length < 2) throw new Error("no second message to fork from");
        await fork(users[1]);
    },
    async reopen() {
        listening.abort();
        await h.restart({ eidnaraConfig: eidnaraConfig() });
        await listen();
        notes.push(`restarted the server; the session goes on as ${session}`);
    },
    projectCapture,
    async reject(token) {
        const rows = storedRows(
            await h.host.contextRequest(
                { project_root: workdir, harness: "opencode", session },
                {
                    method: "kernel.read",
                    session_id: session,
                    project_root: workdir,
                    surface: "explicit_search",
                    gated: false,
                },
            ),
        );
        const row = rows.find(
            (candidate) =>
                candidate.object.domain_id === "memory" &&
                String(candidate.decision?.payload?.summary ?? "").includes(token),
        );
        if (!row) throw new Error(`no stored row holds ${token}`);
        const id = String(row.object.object_id);
        // The README's form for a run with no dialog: the command, `--`, the mark, the id and `--yes`.
        const child = spawn(
            "opencode",
            ["run", "--command", "eidnara-memory-mark", "--", "explicit_reject", id, "--yes"],
            { cwd: workdir, env: runEnv(), stdio: ["ignore", "pipe", "pipe"] },
        );
        let out = "";
        child.stdout.on("data", (chunk) => {
            out += String(chunk);
        });
        child.stderr.on("data", (chunk) => {
            out += String(chunk);
        });
        await Promise.race([
            new Promise<void>((resolve) => child.once("exit", () => resolve())),
            Bun.sleep(60_000),
        ]);
        if (child.exitCode === null && child.signalCode === null) child.kill("SIGKILL");
        printed.push(`opencode run --command eidnara-memory-mark -- explicit_reject: ${JSON.stringify(Bun.stripANSI(out).replace(/mem_[0-9a-f]{32}/g, "ID").slice(0, 500))}`);
        notes.push(`took ${token} out: explicit_reject ${id}`);
    },
    userCapture(on) {
        userCaptureOn = on;
        writeFileSync(join(dataDir, "fixture-config", "eidnara", "eidnara.jsonc"), JSON.stringify(daemonConfig(on)), {
            mode: 0o600,
        });
    },
    hold(ms) {
        script.holdMs = ms;
    },
    note: (text) => {
        notes.push(text);
    },
};

/** The texts of the parts that a plugin put into the sessions for the person alone: ignored, and no model's. */
async function noticeParts(id: string): Promise<string[]> {
    const listed = (await client().session.messages({ path: { id } })).data;
    const texts: string[] = [];
    for (const message of Array.isArray(listed) ? (listed as Array<{ parts?: unknown[] }>) : [])
        for (const part of message.parts ?? []) {
            const { type, text, ignored } = part as { type?: string; text?: string; ignored?: boolean };
            if (type === "text" && ignored === true && typeof text === "string") texts.push(text.slice(0, 600));
        }
    return texts;
}

try {
    await listen();
    session = await h.createSession();
    await klass.run(io);
    await settle();
    const identity = { project_root: workdir, harness: "opencode", session };
    record.queue = queue(dataDir);
    record.captureStatus = await h.host
        .contextRequest(identity, { method: "memory.capture.status", session_id: session })
        .catch((error: unknown) => `(no status: ${String(error)})`);
    record.rows = storedRows(
        await h.host.contextRequest(identity, {
            method: "kernel.read",
            session_id: session,
            project_root: workdir,
            surface: "explicit_search",
            gated: false,
        }),
    );
    record.admissions = admissions(dataDir);
    for (const text of await noticeParts(session)) told.push(`opencode notice in the session: ${text}`);

    // The next session of the project, with every switch on.
    if (klass.startsWith !== undefined) {
        projectCapture(true);
        io.userCapture(true);
        await io.reopen();
    }
    told.push("--- the next session ---");
    const later = await h.createSession();
    await h.sendPrompt(later, "What is left to do here?");
    const asked = h.mock
        .requests()
        .find(
            (request) =>
                requestSessionId(request) === later &&
                capturePrompt(request.body) === undefined &&
                Array.isArray(request.body.tools),
        );
    if (!asked) notes.push("the later session sent no request with tools");
    record.block = memoryBlock(asked?.body);
    for (const token of record.asked) {
        const id = `toolu_h247_find_${token}`;
        script.pending = { tool: "eidnara_search", input: { query: token }, id };
        await h.sendPrompt(later, "Please look that up.");
        record.search[token] = toolResult(h.mock.requests(), id) ?? "(no result)";
        script.pending = undefined;
    }
    for (const text of await noticeParts(later)) told.push(`opencode notice in the session: ${text}`);
    // What the plugin wrote to its log alone: a server with no terminal has some notices there and nowhere else.
    const { existsSync, readFileSync } = await import("node:fs");
    if (existsSync(h.logPath)) {
        writeFileSync(join(outDir, `opencode-${klass.name}.plugin.log`), readFileSync(h.logPath));
        for (const line of readFileSync(h.logPath, "utf8").split("\n"))
            if (/into memory again|capture is off|kept for search|unknown command|not offered/i.test(line))
                notes.push(`plugin log: ${line.slice(0, 400)}`);
    }
} catch (error) {
    notes.push(`FAILED: ${error instanceof Error ? (error.stack ?? error.message) : String(error)}`);
    notes.push(`host log: ${h.host.hostLog().slice(-2_000)}`);
} finally {
    record.ended = new Date().toISOString();
    mkdirSync(outDir, { recursive: true });
    writeFileSync(join(outDir, `opencode-${klass.name}.json`), `${JSON.stringify(record, null, 1)}\n`);
    listening.abort();
    await h.dispose().catch((error) => console.error("the harness did not stop:", error));
}
const held = record.asked.filter((token) => record.block.includes(token));
console.log(
    `opencode ${klass.name}: asked ${record.asked.length}, in the block ${held.length} (${held.join(" ")}), rows ${record.rows.length}, offered ${record.offered.length}, notes ${notes.length}`,
);
process.exit(notes.some((note) => note.startsWith("FAILED")) ? 1 : 0);
