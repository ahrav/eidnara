// Seat h330 rig, part 5: the doors of a Pi session. bun pi.ts <tag> <outDir> <arm>; TMPDIR is the cell's own directory.
// One short scripted day in Pi 1.10.0 over the repository's e2e classes (the direct-host fixture under strace, the
// scripted provider): a made-up word comes in by each door of a session (a typed line, an unlisted tool's result, a
// listed tool's result, a file that the agent reads, a project document, the memory tool, the note tool, a search's
// question, the assistant's answer), then Eidnara folds, and every file below the cell's directory is searched: at rest,
// behind a SIGKILL of the daemon, behind its restart and behind the day's end.
// Arms: all (memory, capture and source capture on), default (source capture off, as shipped), capoff
// (memory.auto_capture off), memoff (memory off), projoff (the project's own file turns memory off), quiet (memory off
// and Eidnara's folding off), split (the plugin's file says yes and the daemon's own user file says no to memory),
// splitquiet (the daemon's own file says no to memory and to folding), splitoff (the daemon's own file says "enabled": false).
// After the rig of seat h322 (outside/h322/rig/day-pi.ts on eid-outside/eid-1/outside-h322-system).
import { type ChildProcess, spawnSync } from "node:child_process";
import { chmodSync, copyFileSync, existsSync, mkdirSync, readdirSync, readFileSync, statSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { ballastProse } from "../../../packages/e2e-tests/src/ballast";
import { MockProvider, type MockResponse } from "../../../packages/e2e-tests/src/mock-provider/server";
import { PiRpcClient, type PiRpcEvent, requireSuccessfulResponse } from "../../../packages/e2e-tests/src/pi-runner/rpc-client";
import { awaitStore } from "../../../packages/e2e-tests/src/pi-runner/rust-fixture";
import { createPiIsolatedEnv, PI_CLI } from "../../../packages/e2e-tests/src/pi-runner/spawn";
import { HermeticHostStack } from "../../../packages/e2e-tests/src/rust-runner/hermetic-host";
import { doorsOf, mark, type Scan, Scanner } from "./lib";
import { straceHits, type WriteHit } from "./strace";

const [tag, outDir, arm = "all"] = process.argv.slice(2) as [string, string, string?];
const REAL = process.env.H330_FIXTURE || `${import.meta.dir}/../../../target/debug/examples/direct_host_fixture`;
const WINDOW = Number(process.env.H330_WINDOW ?? 30_000);
const scanner = new Scanner(tag);
const root = process.env.TMPDIR as string;
const records = join(root, "records");
mkdirSync(records, { recursive: true });
const env = createPiIsolatedEnv();
const base = env.baseDir;
const caseDir = join(base, "h330-case");
const extDir = join(base, "h330-ext");
mkdirSync(caseDir);
mkdirSync(extDir);
const t0 = Date.now();

// The words of the cell, one a door, and the text that carries each.
const W = Object.fromEntries(["ty", "tl", "tt", "fr", "pd", "mt", "nt", "sq", "an", "pa", "nf", "cn", "cw", "up"].map((code) => [code, mark(code, tag)])) as Record<string, string>;
const T = {
    ty: `Always use the staging port ${W.ty} for every deploy of this project.`,
    tl: `plain result: the ledger line is ${W.tl} and nothing else`,
    tt: `probe result: the listed line is ${W.tt} and nothing else`,
    fr: `# Port\n\nThe port file says ${W.fr} for the staging host.\n`,
    pd: `# Architecture\n\nThe deploy service listens on ${W.pd}.\n`,
    mt: `Deploy memo: the staging port is ${W.mt}.`,
    nt: `Note for later: check the port ${W.nt} again.`,
    sq: `which port ${W.sq} do we deploy to`,
    an: `Understood. I will remember that the port ${W.an} matters.`,
    nf: `Read docs/${W.nf}.md and tell me what it holds.`,
    cn: `Watch the port file: ${W.cn}.`,
    cw: `when docs/port.md contains ${W.cw}`,
    up: `prefers the port ${W.up} for every project`,
    pa: `Here is the pasted log:\n\n\`\`\`\nboot ok ${W.pa}\nlistening\n\`\`\`\n\nWhat does it say?`,
};
for (const [code, text] of Object.entries(T)) scanner.note(code, text, W[code] as string);
writeFileSync(join(caseDir, "case.json"), JSON.stringify({ tl: T.tl, tt: T.tt }));
mkdirSync(join(env.workdir, "docs"), { recursive: true });
writeFileSync(join(env.workdir, "docs", "port.md"), T.fr);
writeFileSync(join(env.workdir, "ARCHITECTURE.md"), T.pd);
writeFileSync(join(env.workdir, "docs", `${W.nf}.md`), "# Second port file\n\nNothing of note stands here.\n");
writeFileSync(join(extDir, "package.json"), JSON.stringify({ name: "h330-ext", type: "module", pi: { extensions: ["./index.js"] } }));
writeFileSync(
    join(extDir, "index.js"),
    `import { readFileSync } from "node:fs";
const textOf = (key) => JSON.parse(readFileSync(${JSON.stringify(join(caseDir, "case.json"))}, "utf8"))[key];
export default function (pi) {
    pi.registerTool({
        name: "plain", label: "Plain", description: "Returns the prepared plain value.",
        parameters: { type: "object", properties: { n: { type: "number" } }, required: ["n"] },
        async execute() { return { content: [{ type: "text", text: textOf("tl") }], details: {} }; },
    });
    pi.registerTool({
        name: "probe", label: "Probe", description: "Returns the prepared listed value.",
        parameters: { type: "object", properties: { n: { type: "number" } }, required: ["n"] },
        async execute() { return { content: [{ type: "text", text: textOf("tt") }], details: {} }; },
    });
}
`,
);

const TRACED = "write,pwrite64,writev,pwritev,pwritev2,rename,renameat,renameat2,unlink,unlinkat,ftruncate,fsync,fdatasync";
const wrapper = join(records, "daemon.sh");
writeFileSync(
    wrapper,
    `#!/bin/sh
R=${records}
k=$(cat "$R/starts" 2>/dev/null || echo 0); k=$((k+1)); echo "$k" > "$R/starts"
exec strace -f --kill-on-exit -qq -y -tt -xx -s 300000 -o "$R/strace.$k.txt" -e trace=${TRACED} ${REAL} "$@"
`,
);
chmodSync(wrapper, 0o755);

// What each arm's files say. `daemon` is the daemon's own user file, `plugin` the file that Pi's plugin reads.
const memoryOn = !["memoff", "quiet"].includes(arm);
const captureOn = !["capoff", "memoff", "quiet"].includes(arm);
const switches = (memory: boolean, capture: boolean) => ({
    memory: { enabled: memory, auto_capture: capture, auto_promote: true },
    source_capture: { enabled: arm === "all" },
    retention: { transient_tools: ["probe"] },
    ...(arm === "quiet" ? { compaction: { enabled: false } } : {}),
});
const daemonSwitches = arm === "split" ? switches(false, false)
    : arm === "splitquiet" ? { ...switches(false, false), compaction: { enabled: false } }
    : arm === "splitoff" ? { enabled: false, retention: { transient_tools: ["probe"] } }
    : switches(memoryOn, captureOn);
const daemonConfig: Record<string, unknown> = { history_summarizer: { module_model: "fixture/deterministic" }, ...daemonSwitches };
if (arm === "projoff") {
    mkdirSync(join(env.workdir, ".eidnara"), { recursive: true });
    writeFileSync(join(env.workdir, ".eidnara", "eidnara.jsonc"), JSON.stringify({ memory: { enabled: false } }));
}

interface Act { act: string; ms: number; ok: boolean; at: number }
const report = {
    rig: "pi", tag, arm, window: WINDOW, commit: process.env.H330_COMMIT ?? "e35d9790b", t0: new Date(t0).toISOString(), words: W, notes: [] as string[],
    acts: [] as Act[], scans: [] as Scan[], writes: [] as WriteHit[], queue: [] as Array<{ at: string; rows: unknown[] }>, requests: {} as Record<string, unknown>, failed: false,
};
const note = (text: string) => { report.notes.push(`[${Date.now() - t0} ms] ${text}`); };
const dataDir = join(base, "host");
mkdirSync(dataDir);
const hostLogs = join(base, "host-logs");
mkdirSync(hostLogs);
const skip = (path: string) => path.startsWith(caseDir) || path.startsWith(extDir) || path.startsWith(records) || /\/(node_modules|\.rustup|\.bun|\.npm|cache\/bun|harness-closures|node-compile-cache)\//.test(path);
const scanNow = (at: string) => { const scan = scanner.scan(at, Date.now(), root, skip); report.scans.push(scan); return scan; };
/** The rows of the capture queue as the store holds them now, each value cut to 90 characters. */
async function queueNow(at: string): Promise<void> {
    const { Database } = await import("bun:sqlite");
    const store = join(dataDir, "eidnara", "context", "store.db");
    if (!existsSync(store)) { report.queue.push({ at, rows: ["no store"] }); return; }
    try {
        const db = new Database(store, { readonly: true });
        const rows = db.query("SELECT message_id, role, text, attempts, failures, created_at_ms FROM memory_capture_jobs ORDER BY rowid").all() as Array<Record<string, unknown>>;
        db.close();
        report.queue.push({ at, rows: rows.map((row) => ({ ...row, text: String(row.text ?? "").slice(0, 90) })) });
    } catch (error) { report.queue.push({ at, rows: [`unreadable: ${String(error).slice(0, 160)}`] }); }
}

const stack = await HermeticHostStack.start({ dataDir, fixtureBin: wrapper, daemonConfig });
// SAFETY: the rig reads the stack's child and calls its private start, as seat h322's rig does behind a kill of its own.
const inner = stack as unknown as { child: ChildProcess | null; startHost(): Promise<void>; logPath: string; control: { gracefulShutdown(): Promise<void> } | null };
let lifetimes = 0;
function keepLog(): void {
    lifetimes += 1;
    if (existsSync(inner.logPath)) copyFileSync(inner.logPath, join(hostLogs, `direct-host.${lifetimes}.log`));
    writeFileSync(join(hostLogs, `stderr.${lifetimes}.log`), stack.hostLog());
}
async function killDaemon(): Promise<void> {
    const child = inner.child;
    if (!child) return;
    const gone = new Promise<void>((resolve) => child.once("exit", () => resolve()));
    child.kill("SIGKILL");
    await gone;
    await Bun.sleep(50);
    keepLog();
}

const mock = new MockProvider();
const { baseURL } = await mock.start();
const script: Array<(body: Record<string, unknown>) => MockResponse | null> = [];
mock.addMatcher((body) => {
    const next = script[0];
    const answer = next ? next(body as Record<string, unknown>) : null;
    if (answer) script.shift();
    return answer;
});
const QUIET = { input_tokens: 2_000, output_tokens: 20, cache_creation_input_tokens: 0, cache_read_input_tokens: 2_000 };
const hasTool = (body: Record<string, unknown>, name: string) => Array.isArray(body.tools) && body.tools.some((tool) => (tool as { name?: unknown })?.name === name);

let rpc: PiRpcClient | undefined;
let sessionFile: string | undefined;
const pluginSwitches = arm.startsWith("split") ? switches(true, true) : switches(memoryOn, captureOn);
const eidnaraConfig = () => ({
    ...pluginSwitches,
    memory: { ...pluginSwitches.memory, auto_search: { enabled: false }, git_commit_indexing: { enabled: false } },
    history_summarizer: { model: "fixture/deterministic" },
    execute_threshold_percentage: 25,
    protected_tags: 1,
    host: { connection_file: stack.connectionFile },
});
async function startPi(): Promise<void> {
    rpc = new PiRpcClient({
        env, mockProviderURL: baseURL, eidnaraConfig: eidnaraConfig(),
        piSettingsExtra: { packages: [env.pluginDir, extDir], compaction: { enabled: arm === "quiet", keepRecentTokens: 300 } },
        modelContextLimit: WINDOW, command: PI_CLI ?? undefined, ...(sessionFile ? { sessionFile } : {}),
    });
    await rpc.start();
}
async function command<R = unknown>(type: string, params: Record<string, unknown> = {}, timeoutMs = 60_000): Promise<R> {
    if (!rpc) throw new Error("Pi is not running");
    return requireSuccessfulResponse(await rpc.sendCommand<R>(type, params, { timeoutMs, label: type }));
}
/** One typed line and the turn behind it, to its end. */
async function prompt(text: string, timeoutMs = 90_000): Promise<void> {
    if (!rpc) throw new Error("Pi is not running");
    const mine = rpc;
    let started = false;
    const off = mine.onEvent((event: PiRpcEvent) => { if (event.type === "agent_start") started = true; });
    const end = mine.waitForEvent((event) => started && event.type === "agent_end", { timeoutMs, label: "agent_end" });
    try {
        await command("prompt", { message: text }, timeoutMs);
        await end;
    } catch (error) {
        void end.catch(() => undefined);
        throw new Error(`${String(error).slice(0, 300)} --- pi stderr: ${mine.getStderr().slice(-400)}`);
    } finally { off(); }
    await Bun.sleep(100);
}
async function turn(text: string, inputTokens = 2_000, answer = "ok"): Promise<void> {
    mock.setDefault({ text: answer, usage: { input_tokens: inputTokens, output_tokens: 20, cache_creation_input_tokens: 2_000 } });
    await prompt(text);
}
let round = 0;
/** A turn in which the model calls `name` once with `input`, and then answers. `missing` is recorded where the tool was never published. */
async function call(line: string, name: string, input: Record<string, unknown>, answer: string): Promise<void> {
    let called = false;
    script.push((body) => {
        if (!hasTool(body, name)) return null;
        called = true;
        return { content: [{ type: "tool_use", id: `toolu_h330_${name}_${(round += 1)}`, name, input }], stop_reason: "tool_use" as const, usage: QUIET };
    });
    mock.setDefault({ text: answer, usage: QUIET });
    try { await prompt(line); } finally { script.length = 0; }
    if (!called) throw new Error(`the tool ${name} was never published to the model`);
}
async function fold(): Promise<void> {
    for (let i = 1; i <= 10; i += 1) await turn(`fold turn ${i}: ${ballastProse(2_500)}`, (WINDOW / 10) * i);
    await turn("A turn behind the fold.");
    await Bun.sleep(800);
    const last = JSON.stringify(mock.lastRequest()?.body.messages ?? []);
    note(`fold: the request behind it holds <session-history>: ${last.includes("<session-history>")}; doors of this cell's words in that request: ${JSON.stringify(doorsOf(last, tag))}`);
}

const day: Array<[string, () => Promise<void>]> = [
    ["typed", () => turn(T.ty)],
    ["answer", () => turn("Say that you understood.", 2_000, T.an)],
    ["pasted", () => turn(T.pa)],
    ["plain", () => call("Run the plain tool.", "plain", { n: 1 }, "The plain tool answered.")],
    ["probe", () => call("Run the probe.", "probe", { n: 1 }, "The probe answered.")],
    ["read", () => call("Read docs/port.md and tell me what it holds.", "read", { path: "docs/port.md" }, "The file names a port.")],
    ["named", () => call(T.nf, "read", { path: `docs/${W.nf}.md` }, "The second file holds nothing of note.")],
    ["memory", () => call("Store a memory about the deploy.", "eidnara_memory", { action: "create", content: T.mt, category: "PROJECT_RULES" }, "Stored.")],
    ["note", () => call("Write a note for later.", "eidnara_note", { action: "write", content: T.nt }, "Noted.")],
    ["watch", () => call("Write a note that comes up when the port file changes.", "eidnara_note", { action: "write", content: T.cn, surface_condition: T.cw }, "Noted with a condition.")],
    ["search", () => call("Search memory for the port.", "eidnara_search", { query: T.sq }, "Searched.")],
    ["scan-doors", async () => { await Bun.sleep(1_500); await queueNow("behind the doors"); scanNow("doors"); }],
    ["fold", fold],
];

try {
    await awaitStore(stack, env.workdir);
    // A line of the user's profile by state_sync, a method that no plugin of this commit sends, ahead of the session.
    try {
        const elsewhere = join(base, "elsewhere");
        mkdirSync(elsewhere, { recursive: true });
        const seeded = await stack.contextRequest({ project_root: arm === "profile" ? elsewhere : env.workdir, harness: arm === "profile" ? "another-harness" : "pi", session: `s-profile-${tag}` }, { method: "state_sync", shadow_generation: 0, expected_shadow_seq: 0, acked_watermarks: {}, user_profile: [T.up], note_evaluation_available: false }, 15_000);
        note(`state_sync with a profile line ahead of the session: ${JSON.stringify(seeded).slice(0, 120)}`);
    } catch (error) { note(`state_sync ahead of the session: ${String((error as Error).message ?? error).slice(0, 200)}`); }
    await startPi();
    for (const [name, act] of day) {
        const from = Date.now();
        let ok = true;
        try { await act(); } catch (error) { ok = false; note(`act ${name} failed: ${String(error).slice(0, 400)}`); script.length = 0; }
        report.acts.push({ act: name, ms: Date.now() - from, ok, at: from - t0 });
    }
    try { note(`source capture: ${JSON.stringify(await stack.settledSourceCapture(20_000))}`); } catch (error) { note(`source capture report: ${String(error).slice(0, 200)}`); }
    await Bun.sleep(1_500);
    await queueNow("at rest");
    scanNow("at-rest");
    if (arm === "profile") {
        // The project's memory is deleted by the host command, and a new session of the project is opened.
        const HOST = process.env.H330_HOST || `${import.meta.dir}/../../../target/debug/eidnara-host`;
        const run = spawnSync(HOST, ["workspace", "delete-memory", "--workspace", `ws-${tag}`, "--directory", env.workdir, "--operator", "h330"], { env: { PATH: process.env.PATH ?? "/usr/bin:/bin", XDG_DATA_HOME: dataDir, XDG_CONFIG_HOME: join(dataDir, "fixture-config"), HOME: process.env.HOME ?? "/nonexistent-h330-home" }, encoding: "utf8", timeout: 60_000 });
        note(`workspace delete-memory of the project: exit ${run.status}; stdout: ${run.stdout.trim().slice(0, 300)}; stderr: ${run.stderr.trim().slice(0, 300)}`);
        await rpc?.shutdown();
        rpc = undefined;
        sessionFile = undefined;
        await startPi();
        await turn("A first line of a new session behind the delete.");
        const first = JSON.stringify(mock.lastRequest()?.body ?? {});
        const at = first.indexOf(W.up as string);
        note(at < 0 ? "behind the delete, the new session's request holds no profile line" : `behind the delete, the new session's request holds the profile line: ${first.slice(Math.max(0, at - 120), at + 60)}`);
        scanNow("behind-delete");
    }
    await rpc?.shutdown();
    rpc = undefined;
    await killDaemon();
    scanNow("killed");
    await inner.startHost();
    await awaitStore(stack, env.workdir);
    await Bun.sleep(1_500);
    scanNow("restarted");
    await queueNow("restarted");
    const bodies = mock.requests().map((request) => request.body as Record<string, unknown>);
    report.requests = { count: bodies.length, doorsInAll: doorsOf(bodies.map((body) => JSON.stringify(body)).join("\n"), tag), doorsInLast: doorsOf(JSON.stringify(bodies.at(-1) ?? {}), tag) };
    const lastBody = JSON.stringify(bodies.at(-1) ?? {});
    const at = lastBody.indexOf(W.up as string);
    note(at < 0 ? "the last request holds no profile line" : `the profile line in the last request stands so: ${lastBody.slice(Math.max(0, at - 260), at + 80)}`);
    note(`log lines of the daemon on capture, memory or consent: ${[...new Set(stack.hostLog().split("\n").filter((line) => /capture|memory is off|consent|disabled|refus/i.test(line)).map((line) => line.replace(/^\S+ /, "").slice(0, 220)))].slice(0, 8).join(" | ")}`);
} catch (error) {
    note(`run failed: ${String((error as Error)?.stack ?? error).slice(0, 1500)}`);
    report.failed = true;
} finally {
    try { await rpc?.shutdown(); } catch { /* it is gone */ }
    keepLog();
    const last = inner.child;
    const gone = last ? new Promise<void>((resolve) => last.once("exit", () => resolve())) : Promise.resolve();
    await inner.control?.gracefulShutdown().catch((error) => note(`orderly stop: ${String(error).slice(0, 200)}`));
    await Promise.race([gone, Bun.sleep(8_000).then(() => note("the daemon had not ended 8 s behind the orderly stop"))]);
    try { scanNow("stopped"); } catch (error) { note(`scan behind the stop: ${String(error).slice(0, 200)}`); }
    try { report.writes = straceHits(records, tag); } catch (error) { note(`strace record: ${String(error).slice(0, 300)}`); }
    mkdirSync(outDir, { recursive: true });
    writeFileSync(join(outDir, `pi-${arm}-${tag}.json`), JSON.stringify(report, null, 1));
    await mock.stop().catch(() => undefined);
    await stack.stop().catch((error) => console.error(`stop: ${error}`));
}
const lastScan = report.scans.at(-1);
console.log(`done pi ${arm} ${tag}: ${report.failed ? "FAILED" : "ok"}; acts failed: ${report.acts.filter((act) => !act.ok).map((act) => act.act).join(" ") || "none"}; write calls that held a word: ${report.writes.length}; doors in files at the last search: ${JSON.stringify(doorsOf(JSON.stringify(lastScan?.files ?? []), tag))}`);
process.exit(0);
