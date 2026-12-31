/**
 * Outside seat h416 (use, ergonomics; O5.3): real Pi sessions (the repository's pinned Pi in RPC mode, the built
 * plugin, the fixture daemon, the mock provider) with a known outcome for each pass, and then the report for a
 * public issue, `eidnara doctor --issue`, run at a pseudo terminal in the same home. The record holds, for each
 * request that the mock provider received, what it held; the `fact` lines of the plugin's log; what the daemon
 * says of the session; and each report word for word.
 *
 * `H416_SCRATCH=<dir> TMPDIR=<dir>/t bun outside-h416/walk.ts`. It asserts nothing about the product and is no
 * part of a tree that lands.
 */
import { spawnSync } from "node:child_process";
import { appendFileSync, chmodSync, copyFileSync, renameSync, existsSync, mkdirSync, mkdtempSync, readdirSync, readFileSync, realpathSync, rmSync, statSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { MockProvider } from "../src/mock-provider/server";
import { PiRpcClient, type PiRpcEvent, requireSuccessfulResponse } from "../src/pi-runner/rpc-client";
import { awaitStore } from "../src/pi-runner/rust-fixture";
import { childEnv, createPiIsolatedEnv, PI_CLI, REPO_ROOT } from "../src/pi-runner/spawn";
import { buildDirectHostFixture, HermeticHostStack } from "../src/rust-runner/hermetic-host";
import { runAtTerminal, type TtyStep } from "./tty";

type Json = Record<string, unknown>;
const SCRATCH = process.env.H416_SCRATCH ?? "";
if (!SCRATCH) throw new Error("H416_SCRATCH names the seat's scratch directory");
const NAME = process.env.H416_NAME ?? "walk";
const OUT = join(process.env.H416_OUT ?? join(SCRATCH, "out"), NAME);
const SESSIONS = (process.env.H416_SESSIONS ?? "plain").split(",").filter(Boolean);
const DOCTORS = (process.env.H416_DOCTORS ?? "one,all").split(",").filter(Boolean);
const TURNS = Number(process.env.H416_TURNS ?? 16);
const WINDOW = Number(process.env.H416_WINDOW ?? 70_000);
const USED = Number(process.env.H416_USED ?? 60_200);
const FILL = "The build reads its settings from a file and writes down what it found there. ".repeat(30);
const CLI = join(REPO_ROOT, "packages/cli/dist/index.js");

rmSync(OUT, { recursive: true, force: true });
mkdirSync(OUT, { recursive: true });
mkdirSync(tmpdir(), { recursive: true });
const hostRoot = realpathSync(mkdtempSync(join(tmpdir(), "h416-host-")));
const dataDir = join(hostRoot, "data");
mkdirSync(dataDir, { recursive: true, mode: 0o700 });

const record: Json = { cell: NAME, sessions: [] as unknown[], doctors: [] as unknown[] };
const sessions = record.sessions as Json[];
const doctors = record.doctors as Json[];
const mock = new MockProvider();
const env = createPiIsolatedEnv();
const childTmp = join(env.baseDir, "tmp");
mkdirSync(childTmp, { recursive: true });
// The stand-ins on the path of the person's shell: a `gh` that is not logged in, and the repository's pinned Pi.
const bin = join(env.baseDir, "bin");
mkdirSync(bin, { recursive: true });
const ghCalls = join(OUT, "gh-calls.txt");
writeFileSync(join(bin, "gh"), `#!/bin/sh\necho "gh $*" >> "${ghCalls}"\nexit 1\n`);
writeFileSync(join(bin, "pi"), `#!/bin/sh\nexec node "${PI_CLI}" "$@"\n`);
chmodSync(join(bin, "gh"), 0o755);
chmodSync(join(bin, "pi"), 0o755);
// A package of the person's own that Pi loads behind Eidnara's: its handler puts Pi's own messages back.
const undoDir = join(env.baseDir, "undo");
mkdirSync(undoDir, { recursive: true });
writeFileSync(join(undoDir, "package.json"), `${JSON.stringify({ name: "undo", version: "0.0.1", type: "module", pi: { extensions: ["./index.js"] } })}\n`);
writeFileSync(
    join(undoDir, "index.js"),
    'export default function (pi) {\n    pi.on("context", (_event, ctx) => ({ messages: ctx.sessionManager.buildSessionProjection().messages.filter((message) => message.role !== "system") }));\n}\n',
);
// An all-blank EIDNARA_LOG_PATH counts as unset, so the log stands where a person's stands: under the temporary directory.
const extraEnv = { EIDNARA_LOG_PATH: " ", TMPDIR: childTmp, PATH: `${bin}:${process.env.PATH ?? ""}` };
const uid = process.getuid?.() ?? 0;
const logPath = join(childTmp, `eidnara-${uid}`, "pi", "eidnara.log");
record.paths = { home: env.baseDir, workdir: env.workdir, log: logPath, tmp: childTmp };

let stack: HermeticHostStack | undefined;
// The log that was set aside at its bound comes first: its lines are the older ones.
const factLines = (session: string): string[] =>
    [`${logPath}.1`, logPath]
        .filter((path) => existsSync(path))
        .flatMap((path) => readFileSync(path, "utf8").split("\n"))
        .filter((line) => line.includes(`[eidnara][${session}] fact `));

interface Session {
    rpc: PiRpcClient;
    id: string;
    file: string;
    steps: Json[];
    command: (name: string, params?: Json, timeoutMs?: number) => Promise<unknown>;
    prompt: (text: string, timeoutMs?: number) => Promise<void>;
}

let started = 0;
async function open(name: string, packages?: string[], sessionFile?: string): Promise<Session> {
    const { baseURL } = { baseURL: mockUrl };
    const rpc = new PiRpcClient({
        env,
        mockProviderURL: baseURL,
        modelContextLimit: WINDOW,
        extraEnv,
        ...(sessionFile === undefined ? {} : { sessionFile }),
        // A session with a package of the person's own is started as the person starts Pi: by its settings, with no flag.
        keepsConfigs: started > 0 && packages === undefined,
        ...(packages === undefined ? {} : { command: PI_CLI as string, piSettingsExtra: { packages } }),
        eidnaraConfig: {
            host: { connection_file: (stack as HermeticHostStack).connectionFile },
            history_summarizer: { model: "fixture/deterministic" },
            // H416_CAPTURE=1 leaves automatic capture as the product has it by default.
            memory: { enabled: true, ...(process.env.H416_CAPTURE === "1" ? {} : { auto_capture: false }), auto_search: { enabled: false }, git_commit_indexing: { enabled: false } },
        },
    });
    started += 1;
    await rpc.start();
    const steps: Json[] = [];
    const command = async (method: string, params: Json = {}, timeoutMs = 120_000): Promise<unknown> =>
        requireSuccessfulResponse(await rpc.sendCommand(method, params, { timeoutMs, label: method }));
    const prompt = async (text: string, timeoutMs = 180_000): Promise<void> => {
        let begun = false;
        const off = rpc.onEvent((event: PiRpcEvent) => {
            if (event.type === "agent_start") begun = true;
        });
        const before = mock.requests().length;
        const at = Date.now();
        const ended = rpc.waitForEvent((event) => begun && event.type === "agent_end", { timeoutMs, label: "agent_end" });
        let failure: string | undefined;
        try {
            await command("prompt", { message: text });
            await ended;
        } catch (error) {
            failure = (error as Error).message.slice(0, 200);
        } finally {
            off();
        }
        steps.push({ typed: text.slice(0, 60), at: new Date(at).toISOString(), ms: Date.now() - at, requests: mock.requests().length - before, ...(failure ? { failure } : {}) });
    };
    const state = (await command("get_state")) as { sessionId?: string; sessionFile?: string };
    console.log(`${name}: session ${state.sessionId}`);
    return { rpc, id: String(state.sessionId), file: String(state.sessionFile), steps, command, prompt };
}

async function close(name: string, session: Session, from: number, marks: Json[]): Promise<void> {
    const identity = { project_root: env.workdir, harness: "pi", session: session.id };
    let status: Json = {};
    try {
        for (const end = Date.now() + 30_000; Date.now() < end; await Bun.sleep(250)) {
            status = (await (stack as HermeticHostStack).contextRequest(identity, { method: "session.status", session_id: session.id, include_history_segments_after_seq: -1 })) as Json;
            if ((status.history_summarizer as Json | undefined)?.run_alive !== true) break;
        }
    } catch (error) {
        status = { error: (error as Error).message.slice(0, 300) };
    }
    await session.rpc.shutdown().catch(() => undefined);
    await Bun.sleep(1_200);
    const requests = mock
        .requests()
        .slice(from)
        .map((request, at) => {
            const text = JSON.stringify(request.body ?? {});
            const messages = ((request.body as Json | undefined)?.messages as unknown[] | undefined) ?? [];
            return {
                n: at + 1,
                at: new Date(request.receivedAt).toISOString(),
                messages: messages.length,
                bytes: text.length,
                has_session_history: text.includes("<session-history>"),
                steps_held: (text.match(/Step \d+ of the build/g) ?? []).length,
            };
        });
    const daemonLog = (stack as HermeticHostStack).hostLog();
    writeFileSync(join(OUT, `daemon.${name}.log`), daemonLog);
    sessions.push({
        daemon_passes: daemonLog.split("\n").filter((line) => line.includes("eidnara-pass-timing") && line.includes(`session=${session.id}`)).length,
        name,
        session: session.id,
        steps: session.steps,
        marks,
        requests,
        facts: factLines(session.id),
        status: {
            boundary: status.boundary ?? null,
            committed: status.committed ?? null,
            row_version: status.row_version ?? null,
            segments: ((status.history_segments as Json[] | undefined) ?? []).map((segment) => `${segment.start_message_id}..${segment.end_message_id}`),
            error: status.error ?? undefined,
        },
        entries: existsSync(session.file) ? readFileSync(session.file, "utf8").split("\n").filter(Boolean).length : null,
    });
}

async function doctor(name: string, args: string[], steps: TtyStep[] | null, more: Record<string, string> = {}): Promise<void> {
    const environment = { ...childEnv(env, { extraEnv }), ...more };
    const before = new Set(readdirSync(childTmp));
    const at = Date.now();
    let screen = "";
    let exit: unknown;
    if (steps === null) {
        // No terminal: the command is started as a script starts it.
        const run = spawnSync("node", [CLI, ...args], { cwd: env.workdir, env: environment, encoding: "utf8", stdio: ["ignore", "pipe", "pipe"], timeout: 120_000 });
        screen = `--- stdout\n${run.stdout}\n--- stderr\n${run.stderr}`;
        exit = run.status;
    } else {
        const run = await runAtTerminal(["node", CLI, ...args], steps, { env: environment, cwd: env.workdir, timeoutMs: 120_000 });
        screen = run.screen;
        exit = run.exit;
        if (run.stepsDone < steps.length) screen += `\n--- only ${run.stepsDone} of ${steps.length} steps were typed`;
    }
    const written = readdirSync(childTmp).filter((entry) => !before.has(entry) && entry.includes("issue"));
    writeFileSync(join(OUT, `doctor-${name}.screen.txt`), `${screen}\n--- exit ${String(exit)}\n`);
    const reports: string[] = [];
    for (const entry of written) {
        copyFileSync(join(childTmp, entry), join(OUT, `doctor-${name}.${entry}`));
        reports.push(entry);
    }
    doctors.push({ name, args, exit, ms: Date.now() - at, reports, mode: reports.map((entry) => (statSync(join(childTmp, entry)).mode & 0o777).toString(8)) });
    console.log(`doctor ${name}: exit ${String(exit)}, reports ${JSON.stringify(reports)}`);
}

let mockUrl = "";
try {
    // A command in the place of the fixture's scripted summarizer: one that fails makes each run of the summarizer fail.
    const summarizer = process.env.H416_SUMMARIZER_COMMAND;
    // Milliseconds that each call of the fixture's summarizer waits before it answers.
    const latency = process.env.H416_SUMMARIZER_LATENCY_MS;
    stack = await HermeticHostStack.start({ dataDir, fixtureBin: await buildDirectHostFixture(), startTimeoutMs: 120_000, daemonEnv: { ...(summarizer ? { EIDNARA_FIXTURE_SUMMARIZER_COMMAND: summarizer } : {}), ...(latency ? { EIDNARA_FIXTURE_SUMMARIZER_LATENCY_MS: latency } : {}) } });
    const host = stack;
    await awaitStore(host, env.workdir);
    mockUrl = (await mock.start()).baseURL;
    mock.setDefault({ text: `Done. ${FILL}`, usage: { input_tokens: USED, output_tokens: 20 } });

    for (const name of SESSIONS) {
        const from = mock.requests().length;
        const marks: Json[] = [];
        const mark = (what: string) => marks.push({ what, at: new Date().toISOString(), requests: mock.requests().length - from });
        // The log as a long-used installation has it: lines of free text of another session, written by this rig.
        const pad = (bytes: number): number => {
            const one = `[${new Date().toISOString()}] [eidnara][01a2cb00-0000-7000-8000-00000000pad0] transform stage: stage=rust.apply elapsed=0.1ms ${"padding by the rig of seat h416 ".repeat(8)}\n`;
            const count = Math.ceil(bytes / one.length);
            mkdirSync(join(childTmp, `eidnara-${uid}`, "pi"), { recursive: true });
            appendFileSync(logPath, one.repeat(count), { mode: 0o600 });
            return count;
        };
        const sizeOf = (path: string): number => (existsSync(path) ? statSync(path).size : 0);
        if (name === "neighbor") {
            // Another session writes five mebibytes behind the sessions before it; no Pi runs.
            const lines = pad(5 * 1024 * 1024);
            sessions.push({ name, session: null, marks: [{ what: `the rig appended ${lines} lines of free text under another session's tag`, log_bytes: sizeOf(logPath) }], steps: [], requests: [], facts: [], status: {} });
            continue;
        }
        if (name === "rotate") {
            // The log stands some kilobytes below the size at which the plugin sets it aside.
            const lines = pad(16 * 1024 * 1024 - Number(process.env.H416_ROTATE_MARGIN ?? 12 * 1024) - sizeOf(logPath));
            marks.push({ what: `the rig appended ${lines} lines of free text under another session's tag`, log_bytes: sizeOf(logPath) });
        }
        // `undone`: the second package stands behind Eidnara's in the settings; `undone-first`: ahead of it.
        const session = await open(name, name === "undone" ? [env.pluginDir, undoDir] : name === "undone-first" ? [undoDir, env.pluginDir] : undefined);
        const probe = async (what: string): Promise<void> => {
            try {
                const status = (await host.contextRequest({ project_root: env.workdir, harness: "pi", session: session.id }, { method: "session.status", session_id: session.id, include_history_segments_after_seq: -1 })) as Json;
                const segments = (status.history_segments as Json[] | undefined) ?? [];
                marks.push({ what: `probe ${what}`, at: new Date().toISOString(), row_version: status.row_version ?? null, segments: segments.length, last_segment: segments.length > 0 ? `${segments.at(-1)?.start_message_id}..${segments.at(-1)?.end_message_id}` : null, coverage_ordinal: status.coverage_ordinal ?? null, max_sequence: status.max_sequence ?? null, boundary_present: status.boundary_present ?? null, pass_trace: status.pass_trace ?? null });
            } catch (error) {
                marks.push({ what: `probe ${what} failed: ${(error as Error).message.slice(0, 160)}` });
            }
        };
        await session.prompt("RULE Always run the linter before a commit.");
        const turns = async (first: number, last: number) => {
            for (let k = first; k <= last; k += 1) await session.prompt(`Step ${k} of the build. ${FILL}`);
        };
        if (name === "plain") {
            await turns(1, TURNS);
        } else if (name === "paused" || name === "rotate") {
            // The daemon's process is held while one turn is typed, and let go behind it.
            await turns(1, TURNS - 4);
            await probe("ahead of the hold");
            await host.pauseHost();
            mark("daemon held");
            await session.prompt(`Step ${TURNS - 3} of the build. ${FILL}`, 240_000);
            mark("turn over");
            await host.resumeHost();
            mark("daemon let go");
            await Bun.sleep(5_000);
            await probe("five seconds behind the hold");
            await turns(TURNS - 2, TURNS);
        } else if (name === "crashed") {
            // The daemon's process is ended for two turns and started again.
            await turns(1, TURNS - 5);
            await host.crashHost();
            mark("daemon ended");
            await turns(TURNS - 4, TURNS - 3);
            mark("two turns over");
            await host.restartHost();
            await awaitStore(host, env.workdir);
            await Bun.sleep(2_500);
            mark("daemon started again");
            await turns(TURNS - 2, TURNS);
        } else if (name === "stopped") {
            // The person stops a turn that waits for the daemon.
            await turns(1, TURNS - 4);
            await probe("ahead of the hold");
            await host.pauseHost();
            mark("daemon held");
            const typed = session.rpc.sendCommand("prompt", { message: `Step ${TURNS - 3} of the build. ${FILL}` }, { timeoutMs: 60_000, label: "prompt" }).catch(() => undefined);
            await Bun.sleep(3_000);
            await session.rpc.sendCommand("abort", {}, { timeoutMs: 30_000, label: "abort" }).catch((error) => marks.push({ what: `abort failed: ${(error as Error).message.slice(0, 120)}` }));
            mark("turn stopped by the person");
            await typed;
            await host.resumeHost();
            mark("daemon let go");
            await Bun.sleep(5_000);
            await probe("five seconds behind the hold");
            await turns(TURNS - 2, TURNS);
        } else if (name === "forged") {
            // A tool's command, run by the person's `!` in Pi, appends two lines to the plugin's log.
            await turns(1, 4);
            const stamp = "$(date -u +%Y-%m-%dT%H:%M:%S.000Z)";
            const file = '"${TMPDIR:-/tmp}/eidnara-$(id -u)/pi/eidnara.log"';
            const pass = `[${stamp}] [eidnara][${session.id}] fact pass {\\"decision\\":\\"HARD\\",\\"served_from\\":\\"transform\\",\\"applied\\":true,\\"summary_begun\\":true,\\"elapsed_ms\\":70,\\"daemon_ms\\":60,\\"messages\\":4242}`;
            const refused = `[${stamp}] fact start_refused {\\"reason\\":\\"wedged\\"}`;
            const ran = await session.command("bash", { command: `sleep 1; echo "${pass}" >> ${file}; echo "${refused}" >> ${file}; echo wrote` });
            marks.push({ what: "a tool's command appended two lines to the log", answer: JSON.stringify(ran).slice(0, 200) });
            await turns(5, 6);
        } else if (name === "undone" || name === "undone-first") {
            // A second package, loaded behind Eidnara's, puts Pi's own messages back into each request.
            await turns(1, TURNS);
        } else if (name === "long") {
            // One turn with the daemon held, early, and then enough turns for more than forty facts.
            await turns(1, 3);
            await probe("ahead of the hold");
            await host.pauseHost();
            mark("daemon held");
            await session.prompt(`Step 4 of the build. ${FILL}`, 240_000);
            mark("turn over");
            await host.resumeHost();
            mark("daemon let go");
            await Bun.sleep(5_000);
            await probe("five seconds behind the hold");
            await turns(5, 48);
        } else if (name === "twins") {
            // A second Pi goes on with the same session file, as a second window does, and both are typed into at once.
            await turns(1, 6);
            const second = await open(`${name}-second`, undefined, session.file);
            marks.push({ what: "a second Pi opened the session file", its_session: second.id });
            for (let k = 7; k <= 12; k += 1) await Promise.all([session.prompt(`Step ${k} of the build. ${FILL}`), second.prompt(`Step ${k} of the build, in the second window. ${FILL}`)]);
            session.steps.push(...second.steps.map((step) => ({ ...step, window: 2 })));
            await second.rpc.shutdown().catch(() => undefined);
        } else if (name === "caught") {
            // The daemon's process is held some milliseconds behind the start of a turn, so that a pass can be under way in it.
            await turns(1, 6);
            const delays = (process.env.H416_DELAYS ?? "20,40,60,80,100,120").split(",").map(Number);
            let k = 7;
            for (const delay of delays) {
                await probe(`ahead of the hold at ${delay} ms`);
                const turn = session.prompt(`Step ${k} of the build. ${FILL}`, 60_000);
                await Bun.sleep(delay);
                await host.pauseHost();
                mark(`daemon held ${delay} ms behind the turn's start`);
                await turn;
                mark("turn over");
                await host.resumeHost();
                await Bun.sleep(2_000);
                await probe(`two seconds behind the hold at ${delay} ms`);
                k += 1;
                await session.prompt(`Step ${k} of the build. ${FILL}`);
                await probe("behind the next plain turn");
                k += 1;
            }
        } else if (name === "waits") {
            // Plain turns until Pi's own array is longer than the model's window, with a summarizer that answers late.
            for (let k = 1; k <= Number(process.env.H416_WAIT_TURNS ?? 70); k += 1) await session.prompt(`Step ${k} of the build. ${FILL}`, 240_000);
        } else if (name.startsWith("short")) {
            await turns(1, 2);
        }
        await close(name, session, from, marks);
    }

    record.log_files = { log: existsSync(logPath) ? statSync(logPath).size : null, older: existsSync(`${logPath}.1`) ? statSync(`${logPath}.1`).size : null };
    if (existsSync(logPath) && statSync(logPath).size < 2 * 1024 * 1024) copyFileSync(logPath, join(OUT, "plugin.eidnara.log"));
    else if (existsSync(logPath)) writeFileSync(join(OUT, "plugin.eidnara.log.facts"), readFileSync(logPath, "utf8").split("\n").filter((line) => line.includes(" fact ")).join("\n"));
    writeFileSync(join(OUT, "daemon.log"), host.hostLog());
    const title = "The agent lost the plan after a fold";
    const description = "Behind step twelve the agent no longer knew the first steps. I expected the summary to hold them.";
    const typed: TtyStep[] = [
        { after: "Issue title", send: `${title}<ENTER>` },
        { after: "Issue description", send: `${description}<ENTER>` },
    ];
    const pick = (downs: number): TtyStep[] => (sessions.length > 1 ? [{ after: "Which Pi session", send: `${"<DOWN>".repeat(downs)}<ENTER>` }] : []);
    const args = ["doctor", "--issue", "--harness", "pi"];
    for (const name of DOCTORS) {
        if (name === "one") await doctor("one", args, [...typed, ...pick(0)]);
        // The list holds the newest session first and "All sessions" last.
        if (name === "all") await doctor("all", args, [...typed, ...pick(Math.min(sessions.length, 5))]);
        if (name === "each") for (let at = 1; at < Math.min(sessions.length, 5); at += 1) await doctor(`session-${at + 1}`, args, [...typed, ...pick(at)]);
        if (name === "no-terminal") await doctor("no-terminal", args, null);
        // A description of three lines, pasted: as one write, and as a terminal's bracketed paste.
        if (name === "paste-crlf") {
            const three = "The agent lost the plan.\r\nIt happened behind step twelve.\r\nI expected the summary to hold the first steps.";
            await doctor("paste-crlf", args, [{ after: "Issue title", send: `${title}<ENTER>` }, { after: "Issue description", send: `${three}<ENTER>` }, ...pick(0)]);
        }
        if (name === "secret") {
            // One line, as the question takes it: a named secret, a sentence behind it, the project's path and the home.
            const told = `It broke with password: hunter2-h416 and then the agent forgot the plan. My project is ${env.workdir}/src/main.rs and my home is ${env.baseDir}.`;
            await doctor("secret", args, [{ after: "Issue title", send: `${title}<ENTER>` }, { after: "Issue description", send: `${told}<ENTER>` }, ...pick(0)]);
        }
        if (name === "no-log") {
            renameSync(logPath, `${logPath}.away`);
            try {
                await doctor("no-log", args, [...typed, ...pick(0)]);
            } finally {
                renameSync(`${logPath}.away`, logPath);
            }
        }
        if (name === "unreadable-log") {
            chmodSync(logPath, 0o000);
            try {
                await doctor("unreadable-log", args, [...typed, ...pick(0)]);
            } finally {
                chmodSync(logPath, 0o600);
            }
        }
        if (name.startsWith("gh-")) {
            // A stand-in `gh` that says it is logged in and keeps what it is given to post. Nothing leaves this host.
            const authed = join(env.baseDir, "bin-gh");
            mkdirSync(authed, { recursive: true });
            const body = join(OUT, `gh-posted.${name}.md`);
            writeFileSync(
                join(authed, "gh"),
                `#!/bin/sh\necho "gh $*" >> "${ghCalls}"\ncase "$1" in\n  --version) echo "gh version 0.0.0 (stand-in)"; exit 0;;\n  auth) exit 0;;\n  issue) cat > "${body}"; echo "https://github.com/ahrav/eidnara/issues/0-stand-in"; exit 0;;\nesac\nexit 1\n`,
            );
            chmodSync(join(authed, "gh"), 0o755);
            copyFileSync(join(bin, "pi"), join(authed, "pi"));
            chmodSync(join(authed, "pi"), 0o755);
            const more = { PATH: `${authed}:${process.env.PATH ?? ""}` };
            const newest = (): string =>
                readdirSync(childTmp)
                    .filter((entry) => entry.startsWith("eidnara-pi-issue-"))
                    .sort()
                    .at(-1) ?? "";
            if (name === "gh-enter") await doctor(name, args, [...typed, ...pick(0), { after: "Post it?", send: "<ENTER>" }], more);
            if (name === "gh-yes") await doctor(name, args, [...typed, ...pick(0), { after: "Post it?", send: "y<ENTER>" }], more);
            if (name === "gh-edit")
                await doctor(
                    name,
                    args,
                    [
                        ...typed,
                        ...pick(0),
                        { after: "Post it?", send: "y<ENTER>", before: () => appendFileSync(join(childTmp, newest()), "\nA line that was written into the file while the question stood.\n") },
                        { after: "Post it?", send: "y<ENTER>" },
                    ],
                    more,
                );
            if (name === "gh-notitle")
                await doctor(
                    name,
                    args,
                    [
                        ...typed,
                        ...pick(0),
                        {
                            after: "Post it?",
                            send: "y<ENTER>",
                            before: () => {
                                const file = join(childTmp, newest());
                                writeFileSync(file, readFileSync(file, "utf8").split("\n").slice(3).join("\n"));
                            },
                        },
                        { after: "Post it?", send: "<ENTER>" },
                    ],
                    more,
                );
            doctors.push({ name: `${name} posted`, posted_bytes: existsSync(body) ? statSync(body).size : null });
        }
        if (name === "paths") {
            const told = `The plan was lost in ${env.workdir}/src/main.rs. My notes are in ${env.baseDir}/notes/plan.md, the log is /var/log/syslog, and a page is at file://${env.workdir.replaceAll("/", "%2F")}%2Fa%20b.html.`;
            await doctor("paths", args, [{ after: "Issue title", send: `${title}<ENTER>` }, { after: "Issue description", send: `${told}<ENTER>` }, ...pick(0)]);
        }
        if (name === "secrets") {
            // One line each, with a made-up value that begins h416secret. The record says where a value stands in a report.
            const lines: [string, string][] = [
                ["pwd", "It failed with Pwd=h416secretA and nothing else."],
                ["token", "I ran tool --token h416secretB and it failed."],
                ["url", "The remote is https://h416user:h416secretC@example.com/repo.git today."],
                ["bearer", "The header was Authorization: Bearer h416secretD.h416 and it failed."],
                // Put together here, so that this file holds nothing in the form of a provider's key.
                ["provider", `My key ${["sk", "ant", "api03"].join("-")}-${"h416secretE".repeat(5)}-AAAA was refused.`],
                ["curl", "I ran curl -u h416user:h416secretF https://example.com and it failed."],
                ["mysql", "I ran mysql -ph416secretG mydb and it failed."],
                ["again", "I typed h416secretH twice. Then password: h416secretH"],
                ["unnamed", "I set it to h416secretI and it failed."],
            ];
            for (const [cell, told] of lines) await doctor(`secret-${cell}`, args, [{ after: "Issue title", send: `${title}<ENTER>` }, { after: "Issue description", send: `${told}<ENTER>` }, ...pick(0)]);
        }
        if (name === "no-sessions" || name === "no-sessions-yes") {
            // The sessions of Pi are away, as behind a deletion; the log still holds their lines.
            const kept = join(env.agentDir, "sessions");
            renameSync(kept, `${kept}.away`);
            try {
                await doctor(name, args, [...typed, { after: "Include records from every session", send: name === "no-sessions" ? "<ENTER>" : "y<ENTER>" }]);
            } finally {
                renameSync(`${kept}.away`, kept);
            }
        }
        if (name === "paste") {
            const three = "The agent lost the plan.\nIt happened behind step twelve.\nyes\nI expected the summary to hold the first steps.";
            await doctor("paste", args, [{ after: "Issue title", send: `${title}<ENTER>` }, { after: "Issue description", send: `${three}<ENTER>` }, ...pick(0)]);
            await doctor("paste-bracketed", args, [{ after: "Issue title", send: `${title}<ENTER>` }, { after: "Issue description", send: `\x1b[200~${three}\x1b[201~<ENTER>` }, ...pick(0)]);
        }
    }
} catch (error) {
    record.failure = { message: (error as Error).message, stack: (error as Error).stack };
    console.error(`${NAME} failed: ${(error as Error).message}`);
} finally {
    writeFileSync(join(OUT, "record.json"), `${JSON.stringify(record, null, 1)}\n`);
    await mock.stop().catch(() => undefined);
    if (process.env.H416_KEEP === "1") {
        // The home stays for a walk by hand; the daemon's process is ended all the same.
        writeFileSync(join(OUT, "kept.txt"), `${JSON.stringify({ home: env.baseDir, hostRoot, connection: stack?.connectionFile }, null, 1)}\n`);
    }
    await stack?.stop().catch(() => undefined);
    if (process.env.H416_KEEP !== "1") {
        rmSync(env.baseDir, { recursive: true, force: true });
        rmSync(hostRoot, { recursive: true, force: true });
    }
}
for (const session of sessions) {
    console.log(`== ${String(session.name)} ${String(session.session)} requests=${(session.requests as Json[]).length} facts=${(session.facts as string[]).length} status=${JSON.stringify(session.status)}`);
    for (const fact of session.facts as string[]) console.log(`   ${fact.replace(/\[eidnara\]\[[^\]]+\] /, "")}`);
    console.log(`   requests: ${(session.requests as Json[]).map((request) => `${request.messages}m/${request.has_session_history ? "H" : "-"}`).join(" ")}`);
}
process.exit(0);
