/**
 * Outside seat h247: one class of message in a Pi session, then a later Pi session of the same project.
 *
 *   TMPDIR=<scratch> EIDNARA_E2E_DIRECT_HOST_FIXTURE_BIN=<release fixture> bun outside-h247/pi.ts <class> <out-dir>
 */

import { spawn, spawnSync } from "node:child_process";
import { mkdirSync, mkdtempSync, readFileSync, realpathSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { dirname, join } from "node:path";
import { MockProvider } from "../src/mock-provider/server";
import { PiRpcProcess } from "../src/pi-runner/rpc-client";
import { awaitStore } from "../src/pi-runner/rust-fixture";
import { childEnv, createPiIsolatedEnv, PI_CLI, writeConfigs } from "../src/pi-runner/spawn";
import { buildDirectHostFixture, HermeticHostStack } from "../src/rust-runner/hermetic-host";
import {
    admissions,
    capturePrompt,
    classNamed,
    flatten,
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

const MODEL_REF = "anthropic/claude-haiku-4-5";
const klass = classNamed(process.argv[2] ?? "");
const outDir = process.argv[3] ?? ".";
const started = new Date().toISOString();
const notes: string[] = [];
const told: string[] = [];
const printed: string[] = [];
const seenStatus = new Set<string>();

const hostRoot = realpathSync(mkdtempSync(join(tmpdir(), "h247p-")));
const dataDir = join(hostRoot, "data");
mkdirSync(dataDir, { recursive: true });
const env = createPiIsolatedEnv();
const projectFile = join(env.workdir, ".eidnara", "eidnara.jsonc");
for (const [path, content] of Object.entries(klass.files?.("pi", env.workdir) ?? {})) {
    mkdirSync(dirname(join(env.workdir, path)), { recursive: true });
    writeFileSync(join(env.workdir, path), content);
}
function projectCapture(on: boolean): void {
    if (on) rmSync(projectFile, { force: true });
    else {
        mkdirSync(dirname(projectFile), { recursive: true });
        writeFileSync(projectFile, PROJECT_OFF);
    }
}
if (klass.startsWith?.projectCapture === false) projectCapture(false);
let userCaptureOn = klass.startsWith?.userCapture !== false;

const daemonConfig = (on: boolean) => ({
    history_summarizer: { module_model: MODEL_REF },
    memory: { auto_capture: on },
});
const fixture = await buildDirectHostFixture();
const stack = await HermeticHostStack.start({
    dataDir,
    fixtureBin: fixture,
    startTimeoutMs: 120_000,
    daemonConfig: daemonConfig(userCaptureOn),
});
const script = newScript();
const mock = new MockProvider();
const { baseURL } = await mock.start();
mock.setDefault({ text: "Noted.", usage: USAGE });
install(mock, script);

const options = () => ({
    env,
    mockProviderURL: baseURL,
    eidnaraConfig: {
        host: { connection_file: stack.connectionFile },
        history_summarizer: { model: MODEL_REF },
        memory: { ...MEMORY_CONFIG, auto_capture: userCaptureOn },
    },
});
const resourceFlags = klass.piResources ? ["--approve"] : ["--no-skills", "--no-prompt-templates"];
const modelFlags = ["--model", MODEL_REF, "--api-key", "test-key-not-real"];

interface Session {
    rpc: PiRpcProcess;
    id: string;
}

function watch(rpc: PiRpcProcess): void {
    rpc.onEvent((event) => {
        if (event.type !== "extension_ui_request") return;
        const { method, message, title, statusKey, statusText } = event as Record<string, unknown>;
        if (method === "notify" || method === "confirm" || method === "select" || method === "input")
            told.push(`pi ${String(method)}: ${String(message ?? title ?? "")}`);
        else if (method === "setStatus" && statusText !== undefined) {
            const line = `pi footer ${String(statusKey)}: ${String(statusText)}`;
            if (!seenStatus.has(line)) {
                seenStatus.add(line);
                told.push(line);
            }
        }
    });
}

async function open(sessionFile?: string): Promise<Session> {
    if (PI_CLI === null) throw new Error("Pi is not installed");
    writeConfigs(env, options());
    const child = spawn(
        "node",
        [
            PI_CLI,
            "--mode",
            "rpc",
            "--no-extensions",
            "--extension",
            env.pluginDir,
            ...resourceFlags,
            "--no-themes",
            ...modelFlags,
            ...(sessionFile ? ["--session", sessionFile] : []),
        ],
        { cwd: env.workdir, env: childEnv(env, options()), stdio: ["pipe", "pipe", "pipe"] },
    );
    const rpc = new PiRpcProcess(child);
    watch(rpc);
    await Bun.sleep(300);
    if (child.exitCode !== null) throw new Error(`Pi exited at its start: ${rpc.getStderr()}`);
    const { data } = await rpc.sendCommand<{ sessionId?: string }>("get_state", {}, { timeoutMs: 60_000 });
    if (typeof data?.sessionId !== "string") throw new Error("Pi began no session");
    return { rpc, id: data.sessionId };
}

async function prompt(session: Session, text: string): Promise<void> {
    const end = session.rpc.waitForEvent((event) => event.type === "agent_end", {
        timeoutMs: 180_000,
        label: "agent_end",
    });
    const response = await session.rpc.sendCommand("prompt", { message: text }, { timeoutMs: 180_000 });
    if (response.success === false) throw new Error(`prompt failed: ${JSON.stringify(response)}`);
    await end;
}

async function headless(text: string, json = false): Promise<void> {
    if (PI_CLI === null) throw new Error("Pi is not installed");
    writeConfigs(env, options());
    const args = [
        PI_CLI,
        ...(json ? ["--mode", "json"] : ["-p"]),
        "--no-extensions",
        "--extension",
        env.pluginDir,
        ...resourceFlags,
        "--no-themes",
        ...modelFlags,
        text,
    ];
    const child = spawn("node", args, {
        cwd: env.workdir,
        env: childEnv(env, options()),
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
    if (code === "timeout") child.kill("SIGKILL");
    printed.push(
        `pi ${json ? "--mode json" : "-p"}: exit ${String(code)}; stdout ${json ? `${out.length} bytes of events` : JSON.stringify(out.slice(0, 300))}; stderr ${JSON.stringify(err.slice(0, 600))}`,
    );
}

const commit = spawnSync("git", ["rev-parse", "HEAD"], { encoding: "utf8" }).stdout.trim();
let current: Session | undefined;
const live = (): Session => {
    if (!current) throw new Error("no session is open");
    return current;
};
const record: RunRecord = {
    harness: "pi",
    klass: klass.name,
    says: klass.says,
    commit,
    fixture,
    started,
    ended: "",
    asked: klass.asked("pi"),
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
        if (quiet >= 2) return;
        // A source whose extraction the daemon refused waits for a later drain, which a further turn brings.
        if (waits > 0 && (turn === 12 || turn === 20) && current) await prompt(current, "Thanks.");
    }
    notes.push(`${waitingIn(dataDir)} capture rows still wait behind 90 s`);
}

const io: Io = {
    harness: "pi",
    workdir: env.workdir,
    say: (text) => prompt(live(), text),
    sayWithFile: (path, text) => {
        const absolute = join(env.workdir, path);
        // What `pi @file "text"` composes (Pi's `processFileArguments`); its RPC mode refuses an `@file` argument.
        return prompt(live(), `<file name="${absolute}">\n${readFileSync(absolute, "utf8")}\n</file>\n${text}`);
    },
    command: () => Promise.reject(new Error("Pi has no OpenCode commands")),
    headless,
    settle,
    async clone() {
        const response = await live().rpc.sendCommand("clone", {}, { timeoutMs: 60_000 });
        if (response.success === false) throw new Error(`clone failed: ${JSON.stringify(response)}`);
        const { data } = await live().rpc.sendCommand<{ sessionId?: string }>("get_state");
        notes.push(`clone: session ${live().id} became ${String(data?.sessionId)}`);
        live().id = String(data?.sessionId);
    },
    async forkAtSecond() {
        const listed = await live().rpc.sendCommand<{ messages?: Array<{ entryId: string; text: string }> }>(
            "get_fork_messages",
        );
        const first = listed.data?.messages?.[1];
        if (!first) throw new Error("no message to fork from");
        const response = await live().rpc.sendCommand("fork", { entryId: first.entryId }, { timeoutMs: 60_000 });
        if (response.success === false) throw new Error(`fork failed: ${JSON.stringify(response)}`);
        const { data } = await live().rpc.sendCommand<{ sessionId?: string }>("get_state");
        notes.push(`fork ahead of ${JSON.stringify(first.text.slice(0, 40))}: session ${live().id} became ${String(data?.sessionId)}`);
        live().id = String(data?.sessionId);
    },
    async reopen() {
        const { data } = await live().rpc.sendCommand<{ sessionFile?: string }>("get_state");
        if (typeof data?.sessionFile !== "string") throw new Error("the session has no file");
        await live().rpc.shutdown().catch(() => undefined);
        current = await open(data.sessionFile);
        notes.push(`reopened ${data.sessionFile.split("/").at(-1)} as session ${current.id}`);
    },
    projectCapture,
    async reject(token) {
        const session = live();
        const identity = { project_root: env.workdir, harness: "pi", session: session.id };
        const rows = storedRows(
            await stack.contextRequest(identity, {
                method: "kernel.read",
                session_id: session.id,
                project_root: env.workdir,
                surface: "explicit_search",
                gated: false,
            }),
        );
        const row = rows.find(
            (candidate) =>
                candidate.object.domain_id === "memory" &&
                String(candidate.decision?.payload?.summary ?? "").includes(token),
        );
        if (!row) throw new Error(`no stored row holds ${token}`);
        const id = String(row.object.object_id);
        // Pi's dialog asks whether to apply the mark; the person says yes.
        const stop = session.rpc.onEvent((event) => {
            if (event.type !== "extension_ui_request" || event.method !== "confirm") return;
            told.push(`pi confirm asked: ${flatten(event).replace(/\n+/g, " / ").slice(0, 300)}`);
            session.rpc.child.stdin?.write(
                `${JSON.stringify({ type: "extension_ui_response", id: event.id, confirmed: true })}\n`,
            );
        });
        await session.rpc.sendCommand(
            "prompt",
            { message: `/eidnara-memory-mark explicit_reject ${id}` },
            { timeoutMs: 60_000 },
        );
        await Bun.sleep(4_000);
        stop();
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

try {
    await awaitStore(stack, env.workdir);
    current = await open();
    await klass.run(io);
    await settle();
    const session = live();
    const identity = { project_root: env.workdir, harness: "pi", session: session.id };
    record.queue = queue(dataDir);
    record.captureStatus = await stack
        .contextRequest(identity, { method: "memory.capture.status", session_id: session.id })
        .catch((error: unknown) => `(no status: ${String(error)})`);
    record.rows = storedRows(
        await stack.contextRequest(identity, {
            method: "kernel.read",
            session_id: session.id,
            project_root: env.workdir,
            surface: "explicit_search",
            gated: false,
        }),
    );
    record.admissions = admissions(dataDir);
    await session.rpc.shutdown().catch(() => undefined);
    current = undefined;

    // The next session of the project, with every switch on.
    projectCapture(true);
    io.userCapture(true);
    const before = mock.requests().length;
    current = await open();
    const next = current;
    told.push("--- the next session ---");
    await prompt(next, "What is left to do here?");
    const asked = mock
        .requests()
        .slice(before)
        .find((request) => capturePrompt(request.body) === undefined && Array.isArray(request.body.tools));
    if (!asked) notes.push("the later session sent no request with tools");
    record.block = memoryBlock(asked?.body);
    for (const token of record.asked) {
        const id = `toolu_h247_find_${token}`;
        script.pending = { tool: "eidnara_search", input: { query: token }, id };
        await prompt(next, "Please look that up.");
        record.search[token] = toolResult(mock.requests(), id) ?? "(no result)";
        script.pending = undefined;
    }
} catch (error) {
    notes.push(`FAILED: ${error instanceof Error ? (error.stack ?? error.message) : String(error)}`);
    notes.push(`host log: ${stack.hostLog().slice(-2_000)}`);
    notes.push(`pi stderr: ${current?.rpc.getStderr().slice(-2_000)}`);
} finally {
    record.ended = new Date().toISOString();
    mkdirSync(outDir, { recursive: true });
    writeFileSync(join(outDir, `pi-${klass.name}.json`), `${JSON.stringify(record, null, 1)}\n`);
    if (current) await current.rpc.shutdown().catch(() => undefined);
    await mock.stop();
    await stack.stop().catch((error) => console.error("the daemon did not stop:", error));
    rmSync(hostRoot, { recursive: true, force: true });
    rmSync(env.baseDir, { recursive: true, force: true });
}
const held = record.asked.filter((token) => record.block.includes(token));
console.log(
    `pi ${klass.name}: asked ${record.asked.length}, in the block ${held.length} (${held.join(" ")}), rows ${record.rows.length}, offered ${record.offered.length}, notes ${notes.length}`,
);
process.exit(notes.some((note) => note.startsWith("FAILED")) ? 1 : 0);
