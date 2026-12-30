// Seat h322 rig, part 2: one scripted day in Pi with kills. bun day-pi.ts <tag> <outDir> <L|U> <kills>; TMPDIR is the cell's own directory.
// <kills> is "none" or a comma list: D:<syscall>:<n> ends the daemon with SIGKILL at the entry of the n-th such call of
// one of its threads (strace's injection; pw = pwrite64, wr = write, sync = fdatasync or fsync, ren = a rename), one for each
// start of the daemon in turn; D:rec records the daemon's writing calls and ends nothing; P:toolend:<k>, P:req:<k> and
// P:ms:<k>:<delay> end Pi (the harness with the plugin in it) at the k-th end of a tool, at the k-th request that reaches
// the provider, or <delay> ms behind the k-th typed line. Each ended process is started again and the day goes on.
// After the rig of seat h298 (outside/h298/rig/cell-pi.ts).
import { type ChildProcess, spawn } from "node:child_process";
import { appendFileSync, chmodSync, copyFileSync, existsSync, mkdirSync, readdirSync, readFileSync, statSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { Database } from "bun:sqlite";
import { ballastProse } from "../../../packages/e2e-tests/src/ballast";
import { MockProvider, type MockResponse } from "../../../packages/e2e-tests/src/mock-provider/server";
import { PiRpcClient, type PiRpcEvent, requireSuccessfulResponse } from "../../../packages/e2e-tests/src/pi-runner/rpc-client";
import { awaitStore } from "../../../packages/e2e-tests/src/pi-runner/rust-fixture";
import { createPiIsolatedEnv, PI_CLI } from "../../../packages/e2e-tests/src/pi-runner/spawn";
import { HermeticHostStack } from "../../../packages/e2e-tests/src/rust-runner/hermetic-host";
import { writeUserFile } from "../../../packages/e2e-tests/src/user-file";
import { detectHarnessRuntimeSources, ensurePiInstall, writeHarnessRuntime } from "../../../packages/e2e-tests/src/bedrock-peer/harness-runtime";
import { BedrockPeer } from "../../../packages/e2e-tests/src/bedrock-peer/server";
import { caseOf, formsOf, mark, N, NU, type Scan, Scanner } from "./lib";

const [tag, outDir, armArg, killsArg = "none"] = process.argv.slice(2) as [string, string, string, string?];
// L: the tools are listed and Eidnara folds. U: no tool is listed (the control of the search). H: the tools are listed, Eidnara's
// own folding is off (compaction.enabled false) and the harness folds, by a model that repeats every made-up word it is shown.
const ARM = armArg === "U" ? "U" : armArg === "H" ? "H" : "L";
const kills = killsArg === "none" ? [] : killsArg.split(",");
const REAL = process.env.H322_FIXTURE ?? `${import.meta.dir}/../../../target/release/examples/direct_host_fixture`;
const WINDOW = Number(process.env.H322_WINDOW ?? 30_000);
const { texts, digests } = caseOf(tag);
const scanner = new Scanner(tag, digests);
const root = process.env.TMPDIR as string;
const records = join(root, "records");
mkdirSync(records, { recursive: true });
const env = createPiIsolatedEnv();
const base = env.baseDir;
const caseDir = join(base, "h322-case");
const extDir = join(base, "h322-ext");
mkdirSync(caseDir);
mkdirSync(extDir);
writeFileSync(join(caseDir, "case.json"), JSON.stringify({ texts }));
writeFileSync(join(caseDir, "fail.txt"), `${texts["b:1"]}\n`);
writeFileSync(join(extDir, "package.json"), JSON.stringify({ name: "h322-ext", type: "module", pi: { extensions: ["./index.js"] } }));
writeFileSync(
    join(extDir, "index.js"),
    `import { readFileSync } from "node:fs";
const textOf = (key) => JSON.parse(readFileSync(${JSON.stringify(join(caseDir, "case.json"))}, "utf8")).texts[key];
const detailOf = (family, n) => ({ ledger: "h322" + family + "d${tag}" + String(n).padStart(2, "0") + "q" });
export default function (pi) {
    pi.registerTool({
        name: "probe", label: "Probe", description: "Returns the prepared value of that number.",
        parameters: { type: "object", properties: { n: { type: "number" } }, required: ["n"] },
        async execute(_id, params) { return { content: [{ type: "text", text: textOf("l:" + params.n) }], details: detailOf("l", params.n) }; },
    });
    pi.registerTool({
        name: "plain", label: "Plain", description: "Returns the prepared plain value of that number.",
        parameters: { type: "object", properties: { n: { type: "number" } }, required: ["n"] },
        async execute(_id, params) { return { content: [{ type: "text", text: textOf("u:" + params.n) }], details: detailOf("u", params.n) }; },
    });
    pi.registerCommand("h322-tree", {
        description: "Go back to the entry that the argument names, with no summary.",
        handler: async (args, ctx) => {
            await ctx.waitForIdle();
            const result = await ctx.navigateTree(String(args).trim(), { summarize: false });
            ctx.ui.notify("h322-tree: " + JSON.stringify(result), "info");
        },
    });
}
`,
);

// The daemon's wrapper: each start reads its line of the plan, and runs under strace where the line says so.
const plan = kills.filter((kill) => kill.startsWith("D:")).map((kill) => {
    const [, what, n] = kill.split(":");
    if (what === "rec") return "rec";
    const calls = { pw: "pwrite64", wr: "write", sync: "fdatasync,fsync", ren: "rename,renameat,renameat2" }[what as string];
    if (!calls) throw new Error(`no syscall class ${what}`);
    return `${calls} ${n}`;
});
writeFileSync(join(records, "plan"), `${plan.join("\n")}\n`);
const TRACED = "pwrite64,write,fdatasync,fsync,rename,renameat,renameat2,ftruncate,unlink,unlinkat";
const wrapper = join(records, "daemon.sh");
writeFileSync(
    wrapper,
    `#!/bin/sh
R=${records}
k=$(cat "$R/starts" 2>/dev/null || echo 0); k=$((k+1)); echo "$k" > "$R/starts"
spec=$(sed -n "\${k}p" "$R/plan")
case "$spec" in
    ""|"-") exec ${REAL} "$@" ;;
    rec) exec strace -f --seccomp-bpf --kill-on-exit -qq -y -tt -s 0 -o "$R/strace.$k.txt" -e trace=${TRACED} ${REAL} "$@" ;;
    *) calls=\${spec%% *}; n=\${spec##* }
       exec strace -f --kill-on-exit -qq -y -tt -s 0 -o "$R/strace.$k.txt" -e trace=${TRACED} -e inject=$calls:signal=SIGKILL:when=$n ${REAL} "$@" ;;
esac
`,
);
chmodSync(wrapper, 0o755);

type List = string[];
let list: List = ARM !== "U" ? ["probe", "bash"] : [];
const retention = () => ({ retention: { transient_tools: list } });
const daemonConfig: Record<string, unknown> = {
    history_summarizer: { module_model: "fixture/deterministic" },
    memory: { enabled: true, auto_capture: true, auto_promote: true },
    source_capture: { enabled: true },
    ...(ARM === "H" ? { compaction: { enabled: false } } : {}),
    ...retention(),
};
const dumpPath = join(caseDir, "summarizer-dump.jsonl");
mkdirSync(outDir, { recursive: true });
interface Kill { kind: "D" | "P"; spec: string; act: string; atMs: number; note: string }
const report = {
    harness: "pi", tag, arm: ARM, window: WINDOW, kills: killsArg, commit: process.env.H322_COMMIT ?? "f06f3cc99", notes: [] as string[], acts: [] as Array<{ act: string; ms: number; ok: boolean; at: number }>,
    killed: [] as Kill[], scans: [] as Scan[], summarizerAt: [] as Array<{ at: string; shown: Record<string, number> }>, requests: {} as Record<string, unknown>, summarizer: {} as Record<string, unknown>, failed: false,
};
const t0 = Date.now();
(report as Record<string, unknown>).t0 = new Date(t0).toISOString();
const note = (text: string) => { report.notes.push(`[${Date.now() - t0} ms] ${text}`); };
let currentAct = "start";
const dataDir = join(base, "host");
mkdirSync(dataDir);
const hostLogs = join(base, "host-logs");
mkdirSync(hostLogs);
const FULL = process.env.H322_FULL === "1";
const skip = (path: string) => path.startsWith(caseDir) || path.startsWith(extDir) || path.startsWith(records) || (!FULL && /\/(node_modules|\.rustup|\.bun|\.npm|cache\/bun|harness-closures|node-compile-cache)\//.test(path));
/** The search of every byte below the cell's directory, and beside it what the daemon's summarizer has been shown so far. */
const scanNow = (at: string) => {
    const scan = scanner.scan(at, root, skip);
    report.scans.push(scan);
    report.summarizerAt.push({ at, shown: formsOf(existsSync(dumpPath) ? readFileSync(dumpPath, "utf8") : "", tag) });
    return scan;
};
// H322_REAL=1: the daemon's own model calls run as they do in an install with a model, through the pinned harness
// closures that `--harness-runtime` names (a model-execution child of the daemon), against the repository's loopback
// Bedrock peer, whose summarizer answer repeats the lines it is shown. The session's own model stays the scripted one.
const CLOSURES = process.env.H322_REAL === "1";
const REAL_MODEL = "us.anthropic.claude-haiku-4-5-20251001-v1:0";
const SUMMARIZER_MODEL = CLOSURES ? `amazon-bedrock/${REAL_MODEL}` : "fixture/deterministic";
const REAL_CREDENTIALS = { accessKeyId: "AKIDBEDROCKONLYE2E", secretAccessKey: "bedrock/only+e2e/secret", sessionToken: "bedrock-only-e2e-session-token", region: "us-east-1" };
const REAL_ENV: Record<string, string> = CLOSURES ? { AWS_ACCESS_KEY_ID: REAL_CREDENTIALS.accessKeyId, AWS_SECRET_ACCESS_KEY: REAL_CREDENTIALS.secretAccessKey, AWS_SESSION_TOKEN: REAL_CREDENTIALS.sessionToken, AWS_REGION: REAL_CREDENTIALS.region } : {};
const closurePeer = CLOSURES ? new BedrockPeer(REAL_CREDENTIALS) : undefined;
const sentinelPeer = CLOSURES ? new BedrockPeer(REAL_CREDENTIALS) : undefined;
let harnessRuntime: string | undefined;
if (closurePeer && sentinelPeer) {
    await closurePeer.start();
    await sentinelPeer.start();
    const detected = detectHarnessRuntimeSources();
    if (!detected.ok) throw new Error(detected.reason);
    const runtimeDir = join(base, "h322-runtime");
    mkdirSync(runtimeDir, { mode: 0o700 });
    harnessRuntime = writeHarnessRuntime({
        dir: runtimeDir,
        sources: detected.sources,
        piInstall: ensurePiInstall({ cacheRoot: process.env.H322_PI_INSTALL }),
        opencodeBaseUrl: closurePeer.http1Url,
        piBaseUrl: closurePeer.h2Url,
        anthropicSentinelUrl: sentinelPeer.http1Url,
        credentials: REAL_CREDENTIALS,
    });
}
daemonConfig.history_summarizer = { module_model: SUMMARIZER_MODEL };
const stack = await HermeticHostStack.start({ dataDir, fixtureBin: wrapper, daemonConfig, daemonEnv: { EIDNARA_FIXTURE_SUMMARIZER_DUMP: dumpPath }, ...(harnessRuntime ? { harnessRuntime, credentialSource: REAL_ENV, startTimeoutMs: 180_000 } : {}) });
// SAFETY: the rig reads the stack's child and calls its private start, which `restartHost` calls behind a kill of its own.
const inner = stack as unknown as { child: ChildProcess | null; startHost(): Promise<void>; logPath: string };
const logPath = inner.logPath;
let lifetimes = 0;
/** The daemon's log of the lifetime that ended, kept where the end's search reads it: the fixture removes its log at each start. */
function keepLog(): void {
    lifetimes += 1;
    for (const candidate of [logPath]) if (existsSync(candidate)) copyFileSync(candidate, join(hostLogs, `direct-host.${lifetimes}.log`));
    writeFileSync(join(hostLogs, `stderr.${lifetimes}.log`), stack.hostLog());
}

const mock = new MockProvider();
const { baseURL } = await mock.start();
const script: Array<(body: Record<string, unknown>) => MockResponse | null> = [];
let requestCount = 0;
let toolEnds = 0;
let typed = 0;
const pKills = kills.filter((kill) => /^[PTB]:/.test(kill)).map((kill) => kill.split(":"));
let tSpec: string | undefined;
/** Ends the daemon at once, as the rig's own instant says: T:toolend:<k>, T:req:<k> or T:ms:<k>:<delay>. The watcher starts it again. */
function killDaemon(spec: string, signal: NodeJS.Signals = "SIGKILL"): void {
    const child = inner.child;
    if (!child || child.exitCode !== null || child.signalCode !== null) return;
    tSpec = spec;
    child.kill(signal);
}
/** P ends the harness, T the daemon, B both at one instant. */
function fire(spec: string): void {
    if (!spec.startsWith("P:")) killDaemon(spec);
    if (!spec.startsWith("T:")) killPi(spec);
}
function pDue(event: string, count: number): string | undefined {
    const at = pKills.findIndex((kill) => kill[1] === event && Number(kill[2]) === count);
    if (at < 0) return undefined;
    const [kill] = pKills.splice(at, 1);
    return (kill as string[]).join(":");
}
function killPi(spec: string): void {
    if (!rpc) return;
    rpc.kill();
    report.killed.push({ kind: "P", spec, act: currentAct, atMs: Date.now() - t0, note: "Pi ended with SIGKILL" });
    piKilled = true;
}
let harnessSummaries = 0;
/** The harness's own summary in arm H, by a model that repeats every made-up word that its request shows it. */
function harnessSummary(body: Record<string, unknown>): MockResponse {
    harnessSummaries += 1;
    const text = JSON.stringify(body);
    note(`the harness's own summary ${harnessSummaries} (in act ${currentAct}): its request showed its model these words by form: ${JSON.stringify(formsOf(text, tag))}`);
    const shown = [...new Set([...text.matchAll(/h322[lubx][a-z][a-z0-9]{6}\d\dq/g)].map((hit) => hit[0]).filter((word) => word.slice(6, 12) === tag))];
    return { text: `Summary of the session. The words seen: ${shown.join(" ")}.`, usage: { input_tokens: 2_000, output_tokens: 20, cache_creation_input_tokens: 0, cache_read_input_tokens: 2_000 } };
}
mock.addMatcher((body) => {
    requestCount += 1;
    const due = pDue("req", requestCount);
    if (due) fire(due);
    if (ARM === "H" && !(Array.isArray(body.tools) && body.tools.length > 0)) return harnessSummary(body as Record<string, unknown>);
    const next = script[0];
    const answer = next ? next(body as Record<string, unknown>) : null;
    if (answer) script.shift();
    return answer;
});
const QUIET = { input_tokens: 2_000, output_tokens: 20, cache_creation_input_tokens: 0, cache_read_input_tokens: 2_000 };
const hasTool = (body: Record<string, unknown>, name: string) => Array.isArray(body.tools) && body.tools.some((tool) => (tool as { name?: unknown })?.name === name);

let rpc: PiRpcClient | undefined;
let piKilled = false;
let sessionFile: string | undefined;
const eidnaraConfig = () => ({
    memory: { enabled: true, auto_capture: true, auto_promote: true, auto_search: { enabled: false }, git_commit_indexing: { enabled: false } },
    history_summarizer: { model: SUMMARIZER_MODEL },
    execute_threshold_percentage: 25,
    ...(ARM === "H" ? { compaction: { enabled: false } } : {}),
    protected_tags: 1,
    host: { connection_file: stack.connectionFile },
    ...retention(),
});

/** The newest session file below Pi's own directory, for a start behind a kill that came before the rig asked Pi for it. */
function newestSessionFile(): string | undefined {
    const found: Array<{ path: string; at: number }> = [];
    const walk = (dir: string) => {
        for (const name of existsSync(dir) ? readdirSync(dir) : []) {
            const path = join(dir, name);
            const stat = statSync(path);
            if (stat.isDirectory()) walk(path);
            else if (name.endsWith(".jsonl")) found.push({ path, at: stat.mtimeMs });
        }
    };
    walk(join(env.agentDir, "sessions"));
    return found.sort((a, b) => b.at - a.at)[0]?.path;
}

async function startPi(options: { isFork?: boolean } = {}): Promise<void> {
    sessionFile ??= newestSessionFile();
    rpc = new PiRpcClient({
        env,
        mockProviderURL: baseURL,
        eidnaraConfig: eidnaraConfig(),
        piSettingsExtra: { packages: [env.pluginDir, extDir], compaction: { enabled: ARM === "H", keepRecentTokens: 300 } },
        modelContextLimit: WINDOW,
        command: PI_CLI ?? undefined,
        ...(CLOSURES ? { extraEnv: REAL_ENV } : {}),
        ...(sessionFile ? { sessionFile, isFork: options.isFork } : {}),
    });
    await rpc.start();
    piKilled = false;
    rpc.onEvent((event: PiRpcEvent) => {
        if (event.type !== "tool_execution_end") return;
        toolEnds += 1;
        const due = pDue("toolend", toolEnds);
        if (due) fire(due);
    });
}

async function command<T = unknown>(type: string, params: Record<string, unknown> = {}, timeoutMs = 60_000): Promise<T> {
    if (!rpc) throw new Error("Pi is not running");
    return requireSuccessfulResponse(await rpc.sendCommand<T>(type, params, { timeoutMs, label: type }));
}

async function refreshSession(): Promise<void> {
    const state = await command<{ sessionFile?: string; sessionId?: string }>("get_state", {}, 10_000);
    if (state.sessionFile) sessionFile = state.sessionFile;
}

/** One typed line and the turn behind it, to its end. */
async function prompt(text: string, timeoutMs = 90_000): Promise<void> {
    if (!rpc) throw new Error("Pi is not running");
    const mine = rpc;
    typed += 1;
    const delayed = pKills.find((kill) => kill[1] === "ms" && Number(kill[2]) === typed);
    if (delayed) {
        pKills.splice(pKills.indexOf(delayed), 1);
        setTimeout(() => { if (rpc === mine) fire(delayed.join(":")); }, Number(delayed[3]));
    }
    let started = false;
    const off = mine.onEvent((event: PiRpcEvent) => { if (event.type === "agent_start") started = true; });
    const end = mine.waitForEvent((event) => started && event.type === "agent_end", { timeoutMs, label: "agent_end" });
    try {
        await command("prompt", { message: text }, timeoutMs);
        await end;
    } catch (error) {
        void end.catch(() => undefined);
        throw new Error(`${String(error).slice(0, 300)} --- pi stderr: ${mine.getStderr().slice(-400)}`);
    } finally {
        off();
    }
    const status = await mine.settledProcessStatus();
    if (status.exitCode !== null || status.signalCode !== null) throw new Error(`Pi exited: ${status.exitCode ?? status.signalCode}`);
    await Bun.sleep(100);
}
let dayOver = false;
let intentional = false;
let reviving: Promise<void> | null = null;
let daemonKills = 0;
/** What strace wrote last of the lifetime that ended: the call that the kill stood at, and the file it named. */
function lastCalls(of?: string): string {
    const starts = existsSync(join(records, "starts")) ? Number(readFileSync(join(records, "starts"), "utf8")) : 0;
    const path = of ?? join(records, `strace.${starts}.txt`);
    if (!existsSync(path)) return "no strace record";
    const lines = readFileSync(path, "utf8").trimEnd().split("\n");
    const short = (line: string) => line.replace(root, "").replace(/^(\d+) [\d:.]+ /, "$1 ").slice(0, 260);
    const at = lines.findLastIndex((line) => line.endsWith("= ?"));
    if (at < 0) return `no interrupted call in the record; last: ${short(lines.at(-1) ?? "")}`;
    const before = lines.slice(0, at).filter((line) => !/\+\+\+ (killed|exited)|--- SIG|<unfinished|resumed>/.test(line)).slice(-2);
    return `AT ${short(lines[at] as string)} || before: ${before.map(short).join(" | ")}`;
}
/** Behind a daemon that ended: the search of every byte as the kill left them, then the daemon started again. */
async function revive(): Promise<void> {
    daemonKills += 1;
    const starts = existsSync(join(records, "starts")) ? Number(readFileSync(join(records, "starts"), "utf8")) : 0;
    const spec = tSpec ?? kills.filter((kill) => kill.startsWith("D:"))[starts - 1] ?? "D:unplanned";
    const how = tSpec ? (tSpec.startsWith("G:") ? "SIGTERM sent by the rig while a model call of the daemon's own was held" : tSpec.startsWith("C:") ? "the fixture's orderly shutdown, asked by the rig while a model call of the daemon's own was held" : "SIGKILL sent by the rig at its own instant") : lastCalls();
    tSpec = undefined;
    const act = currentAct;
    const atMs = Date.now() - t0;
    await Bun.sleep(30);
    report.killed.push({ kind: "D", spec, act, atMs, note: how });
    keepLog();
    try { scanNow(`kill-${report.killed.length}:${spec}@${act}`); } catch (error) { note(`scan at the kill: ${String(error).slice(0, 200)}`); }
    try { await inner.startHost(); } catch (error) { note(`the daemon's start behind the kill failed: ${String(error).slice(0, 300)}`); await Bun.sleep(500); await inner.startHost(); }
    note(`the daemon was started again behind kill ${spec} in act ${act}`);
}
const watcher = (async () => {
    while (!dayOver) {
        await Bun.sleep(20);
        if (dayOver || reviving || intentional || inner.child !== null) continue;
        reviving = revive().catch((error) => note(`revive failed: ${String(error).slice(0, 300)}`)).finally(() => { reviving = null; });
    }
})();

/** Behind an act that failed or a kill: the daemon up, and Pi running on its session. */
async function recover(): Promise<void> {
    script.length = 0;
    for (let i = 0; i < 200 && (reviving || inner.child === null); i += 1) await Bun.sleep(50);
    if (reviving) await reviving;
    let alive = false;
    if (rpc && !piKilled) {
        const status = rpc.processStatus();
        if (status.exitCode === null && status.signalCode === null) {
            try { await refreshSession(); alive = true; } catch { alive = false; }
        }
    }
    if (alive) return;
    const dead = report.killed.at(-1);
    if (piKilled && dead?.kind === "P") { try { scanNow(`kill-${report.killed.length}:${dead.spec}@${dead.act}`); } catch (error) { note(`scan at the kill: ${String(error).slice(0, 200)}`); } }
    try { await rpc?.shutdown(); } catch { /* it is gone */ }
    rpc = undefined;
    await startPi();
    await Bun.sleep(300);
    note("Pi was started again on its session");
}

async function turn(text: string, inputTokens = 2_000, answer = "ok"): Promise<void> {
    mock.setDefault({ text: answer, usage: { input_tokens: inputTokens, output_tokens: 20, cache_creation_input_tokens: 2_000 } });
    await prompt(text);
}

/** A turn in which the model calls `name` once for each input, and then answers. */
async function calls(line: string, name: string, inputs: Array<Record<string, unknown>>, idOf: (index: number) => string, answer: string): Promise<void> {
    let called = false;
    script.push((body) => {
        if (!hasTool(body, name)) return null;
        called = true;
        return { content: inputs.map((input, index) => ({ type: "tool_use", id: idOf(index), name, input })), stop_reason: "tool_use" as const, usage: QUIET };
    });
    mock.setDefault({ text: answer, usage: QUIET });
    try { await prompt(line); } finally { script.length = 0; }
    if (!called) throw new Error(`the tool ${name} was never published to the model`);
}

const words = (family: "l" | "u", form: string, numbers: number[]) => numbers.map((n) => mark(family, form, tag, n)).join(" ");
const range = (from: number, to: number) => Array.from({ length: to - from + 1 }, (_, k) => from + k);
let round = 0;
const plant = (from: number, to: number) => calls(`Run probes ${from} to ${to}.`, "probe", range(from, to).map((n) => ({ n })), (k) => `toolu_h322_l${from + k}_${(round += 1)}`, `The probes answered: ${words("l", "a", range(from, to))}.`);
const plain = () => calls("Run the plain tool.", "plain", range(1, NU).map((n) => ({ n })), (k) => `toolu_h322_u${k + 1}_${(round += 1)}`, `The plain tool answered: ${words("u", "a", range(1, NU))}.`);
const failBash = () => calls("Run the failing command.", "bash", [{ command: `cat ${join(caseDir, "fail.txt")}; exit 3` }], () => `toolu_h322_b1_${(round += 1)}`, "The command failed.");

async function fold(label: string): Promise<void> {
    for (let i = 1; i <= 10; i += 1) await turn(`${label} turn ${i}: ${ballastProse(2_500)}`, (WINDOW / 10) * i);
    await turn(`A turn behind the ${label}.`);
    await Bun.sleep(800);
    const last = JSON.stringify(mock.lastRequest()?.body.messages ?? []);
    note(`${label}: the request behind it holds <session-history>: ${last.includes("<session-history>")}; this cell's words in that request by form: ${JSON.stringify(formsOf(last, tag))}`);
}

async function compact(): Promise<void> {
    // The harness's own summary, by a model that repeats every made-up word that it is shown.
    script.push((body) => {
        if (Array.isArray(body.tools) && body.tools.length > 0) return null;
        const text = JSON.stringify(body);
        note(`compact: Pi's summary request showed its model these words by form: ${JSON.stringify(formsOf(text, tag))}`);
        const shown = [...new Set([...text.matchAll(/h322[lubx][a-z][a-z0-9]{6}\d\dq/g)].map((hit) => hit[0]).filter((word) => word.slice(6, 12) === tag))];
        return { text: `Summary of the session. The words seen: ${shown.join(" ")}.`, usage: QUIET };
    });
    const done = await command<Record<string, unknown>>("compact", {}, 60_000).catch((error) => ({ failed: String(error).slice(0, 300) }));
    note(`compact: ${JSON.stringify(done).slice(0, 200)}`);
    script.length = 0;
    await turn("A turn behind the compaction.");
}

async function relist(next: List, label: string): Promise<void> {
    list = next;
    Object.assign(daemonConfig, retention());
    writeUserFile(join(dataDir, "fixture-config", "eidnara", "eidnara.jsonc"), JSON.stringify(daemonConfig));
    await rpc?.shutdown();
    rpc = undefined;
    await startPi();
    await Bun.sleep(300);
    await turn(`A turn behind the list change (${label}).`);
}
async function restartBoth(): Promise<void> {
    await rpc?.shutdown();
    rpc = undefined;
    intentional = true;
    try {
        keepLog();
        await stack.restartHost();
    } finally {
        intentional = false;
    }
    await awaitStore(stack, env.workdir);
    await startPi();
    await turn("A turn behind the restart.");
    await refreshSession();
}

/** The obvious faults, planted by the rig where a fault would put them: a line in each log, and a row made and deleted. */
function plantFaults(): void {
    const line = `planted by the rig: a log line that prints a result: ${mark("x", "p", tag, 1)} and split ${mark("x", "s", tag, 1)}\n${mark("x", "t", tag, 1)} and ${JSON.stringify({ v: mark("x", "j", tag, 1) })}\n`;
    appendFileSync(join(base, "eidnara.log"), line);
    writeFileSync(join(hostLogs, "planted.log"), line);
    for (const [name, mode] of [["planted-free-page.sqlite", "DELETE"], ["planted-wal.sqlite", "WAL"]] as const) {
        const db = new Database(join(dataDir, name));
        db.exec(`PRAGMA journal_mode=${mode}; PRAGMA secure_delete=OFF; CREATE TABLE t (id INTEGER PRIMARY KEY, body TEXT);`);
        db.query("INSERT INTO t (body) VALUES (?)").run(`a row that is deleted again: ${mark("x", "m", tag, 1)} ${"filler ".repeat(40)}`);
        db.query("INSERT INTO t (body) VALUES (?)").run("a row that stays");
        db.exec("DELETE FROM t WHERE id = 1;");
        if (mode === "WAL") db.exec("PRAGMA wal_checkpoint(PASSIVE);");
        db.close();
    }
}

// With the closures (H322_REAL): R:<act> holds the summarizer's request at the closure's provider, so that the
// model-execution child is in flight, and ends the daemon with SIGKILL; M:<act> ends the model-execution child itself.
const mKills = new Map(kills.filter((kill) => /^[RM]:/.test(kill)).map((kill) => [kill.slice(2), kill[0] as string]));
let armedFor: string | undefined;
const childrenOf = (pid: number): number[] => {
    try {
        return readdirSync(`/proc/${pid}/task`).flatMap((task) => readFileSync(`/proc/${pid}/task/${task}/children`, "utf8").split(" ").filter((item) => item.length > 0).map(Number));
    } catch { return []; }
};
if (closurePeer) {
    closurePeer.holds = (captured) => {
        if (armedFor === undefined || captured.caller !== "history_summarizer") return undefined;
        const act = armedFor;
        armedFor = undefined;
        return (async () => {
            const kind = mKills.get(act) ?? "R";
            const daemonPid = inner.child?.pid;
            const children = daemonPid === undefined ? [] : childrenOf(daemonPid);
            note(`the summarizer's request is held at the closure's provider in act ${currentAct}; the daemon ${daemonPid} has the children ${children.join(",") || "none"}`);
            try { scanNow(`held:${currentAct}`); } catch (error) { note(`scan at the hold: ${String(error).slice(0, 200)}`); }
            if (kind === "R") killDaemon(`R:${act}`);
            else {
                for (const pid of children) { try { process.kill(pid, "SIGKILL"); } catch { /* it is gone */ } }
                report.killed.push({ kind: "P", spec: `M:${act}`, act: currentAct, atMs: Date.now() - t0, note: `the model-execution child ${children.join(",")} ended with SIGKILL` });
                await Bun.sleep(300);
                try { scanNow(`kill-${report.killed.length}:M:${act}@${currentAct}`); } catch (error) { note(`scan at the kill: ${String(error).slice(0, 200)}`); }
            }
            await Bun.sleep(1_500);
        })();
    };
}
// F:<act> ends the daemon with SIGKILL while the call is held; G:<act> with SIGTERM; C:<act> by the fixture's own orderly shutdown.
const fKills = new Map(kills.filter((kill) => /^[FGC]:/.test(kill)).map((kill) => [kill.slice(2), kill[0] as string]));
/** F:<act>: holds the daemon's next model call of its own open (the fixture's control), and ends the daemon while the
 * call is held: inside a fold where it is the summarizer's firing, inside an extraction where it is memory capture's. */
async function holdAndKill(act: string): Promise<void> {
    await stack.blockNextBackendCall();
    const from = Date.now();
    void (async () => {
        while (!dayOver && Date.now() - from < 20_000) {
            await Bun.sleep(20);
            let counters: { blocked: number; released: number };
            try { counters = await stack.backendCounters(); } catch { return; }
            if (counters.blocked <= counters.released) continue;
            const live = await stack.historySummarizerLive().catch(() => false);
            note(`a model call of the daemon's own is held open in act ${currentAct} (a summarizer's firing is live: ${live}); the daemon is ended now`);
            try { scanNow(`held:${currentAct}`); } catch (error) { note(`scan at the hold: ${String(error).slice(0, 200)}`); }
            const kind = fKills.get(act) ?? "F";
            const spec = `${kind}:${act}:${live ? "summarizer" : "other"}`;
            if (kind === "F") killDaemon(spec);
            else if (kind === "G") killDaemon(spec, "SIGTERM");
            else { tSpec = spec; await (stack as unknown as { control: { gracefulShutdown(): Promise<void> } | null }).control?.gracefulShutdown().catch((error) => note(`orderly shutdown: ${String(error).slice(0, 160)}`)); }
            return;
        }
        note(`no model call of the daemon's own was held within 20 s of act ${act}`);
        await stack.releaseBlockedBackendCall().catch(() => undefined);
    })();
}
/** Long turns, one every two seconds, until the request no longer carries a listed result (Eidnara folded again) or H322_AWAIT seconds have gone by. Only where H322_ACTS names it. */
async function awaitFold(): Promise<void> {
    const from = Date.now();
    const limit = Number(process.env.H322_AWAIT ?? 240) * 1_000;
    const killedAt = report.killed.at(-1)?.atMs;
    for (let i = 1; Date.now() - from < limit; i += 1) {
        await turn(`await turn ${i}: ${ballastProse(2_500)}`, WINDOW);
        const carried = formsOf(JSON.stringify(mock.lastRequest()?.body.messages ?? []), tag).lp ?? 0;
        if (carried === 0) {
            note(`await-fold: the request of turn ${i} carries no listed result: folded again ${Date.now() - from} ms behind the act's start${killedAt === undefined ? "" : `, ${Date.now() - t0 - killedAt} ms behind the kill`}`);
            return;
        }
        if (i === 1 || i % 10 === 0) note(`await-fold: turn ${i} still carries ${carried} listed results, ${Date.now() - from} ms in`);
        await Bun.sleep(2_000);
    }
    note(`await-fold: no fold within ${limit} ms${killedAt === undefined ? "" : ` (${Date.now() - t0 - killedAt} ms behind the kill)`}; the request still carries a listed result`);
}
interface Entry { id: string; type: string; message?: { role?: string; content?: unknown } }
/** A step back in Pi's tree, with no summary, to the typed line that asked for the probes 5 to 8, and another line from there (H322_STEPBACK=1): the branch no longer holds what Eidnara has folded. */
async function stepBack(): Promise<void> {
    const { entries, leafId: before } = await command<{ entries: Entry[]; leafId: string }>("get_entries");
    const entry = entries.find((item) => item.type === "message" && item.message?.role === "user" && JSON.stringify(item.message.content ?? "").includes("Run probes 5 to 8."));
    if (!entry) throw new Error("no entry of the line for the probes 5 to 8");
    await command("prompt", { message: `/h322-tree ${entry.id}` });
    await Bun.sleep(500);
    const after = (await command<{ leafId: string }>("get_entries")).leafId;
    note(`step-back: back to the line of the probes 5 to 8 (${entry.id}); the leaf moved: ${before !== after}`);
    await turn("Another way from here.");
}
// H322_GATEWAY=<eidnara-host>: the act `gateway` starts the portable contract's gateway on the daemon's data root, binds
// the session's project as an existing project, and asks Find for a word of a listed result, of the memory write, of
// the unlisted tool and of an answer, with a Read of the first result. A `W:` kill ends the gateway with SIGKILL:
// `W:write@<n>` at the entry of the n-th write call of one of its threads (strace's injection, as for the daemon),
// `W:main@<n>` at the n-th write call of its main thread, which writes the answers (strace without -f), `W:<line>@<ms>` that many
// milliseconds behind the rig's write of one line (bind, find-listed, find-memory, find-unlisted, find-answer, read),
// `W:idle@<ms>` behind the Read's answer. The cell's directory is searched, and a new gateway does the whole round.
const GATEWAY_BIN = process.env.H322_GATEWAY;
const wKills = kills.filter((kill) => kill.startsWith("W:")).map((kill) => kill.slice(2));
interface GatewayRound { ended: string | undefined; answeredBeforeTheEnd: boolean | undefined; inItsShutdown: boolean; at: string; logLines: number; bind: string; finds: Record<string, string>; read: string; records?: string }
async function gatewayRound(endAt: string | undefined, number: number): Promise<GatewayRound> {
    const [endKind, countText] = (endAt ?? "").split("@");
    const count = Number(countText ?? "0");
    const tracePath = join(records, `strace.gateway.${number}.txt`);
    const gatewayEnv = { PATH: process.env.PATH ?? "", HOME: process.env.HOME ?? "", TMPDIR: root, XDG_DATA_HOME: dataDir };
    const traced = endKind === "write" || endKind === "main";
    const child = traced
        ? spawn("strace", [...(endKind === "write" ? ["-f"] : []), "--kill-on-exit", "-qq", "-y", "-tt", "-s", "0", "-o", tracePath, "-e", `trace=${process.env.H322_GATEWAY_TRACE ?? "write"}`, "-e", `inject=write:signal=SIGKILL:when=${count}`, GATEWAY_BIN as string, "gateway"], { cwd: env.workdir, env: gatewayEnv, stdio: ["pipe", "pipe", "pipe"] })
        : spawn(GATEWAY_BIN as string, ["gateway"], { cwd: env.workdir, env: gatewayEnv, stdio: ["pipe", "pipe", "pipe"] });
    let out = "";
    let log = "";
    let closed = false;
    let closing = false;
    const waiters: Array<(line: string) => void> = [];
    const round: GatewayRound = { ended: undefined, answeredBeforeTheEnd: undefined, inItsShutdown: false, at: "", logLines: 0, bind: "", finds: {}, read: "" };
    child.stdout?.on("data", (chunk: Buffer) => {
        out += chunk.toString();
        for (let at = out.indexOf("\n"); at >= 0; at = out.indexOf("\n")) {
            const line = out.slice(0, at);
            out = out.slice(at + 1);
            waiters.shift()?.(line);
        }
    });
    child.stderr?.on("data", (chunk: Buffer) => { log += chunk.toString(); });
    child.on("close", () => {
        closed = true;
        if (!closing && round.ended === undefined) round.ended = endAt ?? "unplanned";
        for (const waiter of waiters.splice(0)) waiter("(the gateway ended before this answer)");
    });
    /** Writes one request line and gives its answer line; where the cell says so, the gateway ends behind the write. */
    const ask = (kind: string, line: object): Promise<string> =>
        new Promise((resolve) => {
            if (closed) { resolve("(the gateway had ended)"); return; }
            const planned = endKind === kind && round.ended === undefined;
            let early: string | undefined;
            const timer = setTimeout(() => resolve("(no answer within 10 s)"), 10_000);
            waiters.push((answer) => {
                if (planned) { early = answer; return; }
                clearTimeout(timer);
                resolve(answer);
            });
            child.stdin?.write(`${JSON.stringify(line)}\n`);
            if (!planned) return;
            setTimeout(() => {
                child.kill("SIGKILL");
                round.ended = endAt;
                setTimeout(() => {
                    clearTimeout(timer);
                    round.answeredBeforeTheEnd = early !== undefined && !early.startsWith("(");
                    resolve(early ?? "(no answer before the end)");
                }, 100);
            }, count);
        });
    try {
        round.bind = await ask("bind", { bind: { request_id: `b-${number}`, versions: [1], workspace: "ws-h322", principal: "me", host_session: `g-${number}`, sources: process.env.H322_GATEWAY_RECORDS === "1" ? ["memory", "host_records"] : ["memory"], operations: ["find", "read"], directory: env.workdir, existing_project: true } });
        const handle = (JSON.parse(round.bind.startsWith("{") ? round.bind : "{}") as { handle?: string }).handle;
        if (handle === undefined || round.ended) return round;
        let first: { key: string; revision: number } | undefined;
        for (const [name, query] of [["listed", mark("l", "p", tag, 1)], ["memory", mark("l", "m", tag, 1)], ["unlisted", mark("u", "p", tag, 1)], ["answer", mark("l", "a", tag, 1)]] as const) {
            // The request id of the Find for the memory's word carries a word of the rig's own: the gateway's log prints the id, so the search must find that word there.
            const answer = await ask(`find-${name}`, { find: { request_id: name === "memory" ? `f-${number}-memory-${mark("x", "g", tag, number)}` : `f-${number}-${name}`, handle, query, sources: ["memory"], limit: 5, deadline_ms: 3_000 } });
            const parsed = JSON.parse(answer.startsWith("{") ? answer : "{}") as { sources?: Array<{ source?: string; outcome?: string }>; refusal?: string; results?: Array<{ key: string; revision: number }> };
            round.finds[name] = answer.startsWith("{") ? `${parsed.refusal ?? (parsed.sources ?? []).map((source) => `${source.source} ${source.outcome}`).join(", ")}: ${parsed.results?.length ?? 0} results; words of the cell by form: ${JSON.stringify(formsOf(answer, tag))}` : answer;
            if (round.ended) return round;
            if (first === undefined && parsed.results?.[0]) first = { key: parsed.results[0].key, revision: parsed.results[0].revision };
        }
        if (first) {
            const answer = await ask("read", { read: { request_id: `r-${number}`, handle, source: "memory", key: first.key, revision: first.revision, deadline_ms: 3_000 } });
            round.read = answer.startsWith("{") ? `${answer.length} bytes; words of the cell by form: ${JSON.stringify(formsOf(answer, tag))}` : answer;
        }
        // H322_GATEWAY_RECORDS=1: one more Find, of the source `host_records`, whose candidates are the host's own
        // records: here the whole text of two listed results and one line of no weight. The contract says that the
        // provider keeps nothing of them, also no digest; the searches behind it look for every form.
        if (process.env.H322_GATEWAY_RECORDS === "1" && !round.ended && !closed) {
            const candidates = [
                { source: "host_records", key: "rec-1", revision: 1, fields: [texts["l:1"] as string] },
                { source: "host_records", key: "rec-2", revision: 1, fields: [texts["l:2"] as string] },
                { source: "host_records", key: "rec-3", revision: 1, fields: ["a line of no weight"] },
            ];
            const answer = await ask("find-records", { find: { request_id: `f-${number}-records`, handle, query: mark("l", "p", tag, 1), sources: ["host_records"], limit: 5, deadline_ms: 3_000, candidates } });
            const parsed = JSON.parse(answer.startsWith("{") ? answer : "{}") as { sources?: Array<{ source?: string; outcome?: string }>; refusal?: string; results?: Array<{ key: string }> };
            round.records = answer.startsWith("{") ? `${parsed.refusal ?? (parsed.sources ?? []).map((source) => `${source.source} ${source.outcome}`).join(", ")}: results ${(parsed.results ?? []).map((result) => result.key).join(",") || "none"}; ${answer.length} bytes; words of the cell by form: ${JSON.stringify(formsOf(answer, tag))}` : answer;
        }
        if (endKind === "idle" && !round.ended) { await Bun.sleep(count); child.kill("SIGKILL"); round.ended = endAt; }
        return round;
    } finally {
        closing = true;
        if (!round.ended && !closed) { child.stdin?.end(); await Bun.sleep(300); child.kill("SIGKILL"); }
        await Bun.sleep(100);
        round.logLines = log.split("\n").filter((line) => line.length > 0).length;
        if (traced) {
            round.at = lastCalls(tracePath).replace(/^AT \d\d:\d\d:\d\d\.\d+ /, "AT 0 ");
            // A signal that fell behind the end of the gateway's input took a write of its own shutdown.
            if (round.at.startsWith("AT ") && round.ended === undefined) { round.ended = endAt; round.inItsShutdown = true; }
        }
        writeFileSync(join(hostLogs, `gateway.${number}.log`), log);
    }
}
async function gatewayAct(): Promise<void> {
    const rounds: GatewayRound[] = [];
    let number = 0;
    for (const endAt of [...wKills, undefined]) {
        number += 1;
        const round = await gatewayRound(endAt, number);
        rounds.push(round);
        if (round.ended) {
            report.killed.push({ kind: "P", spec: `W:${round.ended}`, act: currentAct, atMs: Date.now() - t0, note: round.at ? `GW ${round.at}${round.inItsShutdown ? " [behind the end of its input, in its own shutdown]" : ""}` : `the gateway ended with SIGKILL behind the line; its answer came before the end: ${round.answeredBeforeTheEnd}` });
            try { scanNow(`kill-${report.killed.length}:W:${round.ended}@${currentAct}`); } catch (error) { note(`scan at the kill: ${String(error).slice(0, 200)}`); }
        }
    }
    (report as Record<string, unknown>).gateway = rounds;
    note(`gateway: ${JSON.stringify(rounds.at(-1)).slice(0, 600)}`);
}
const day: Array<[string, () => Promise<void>]> = [
    ["plant-1", () => plant(1, 4)],
    ["plant-2", async () => { await plant(5, 8); await refreshSession(); }],
    ["plain", plain],
    ["fail-bash", failBash],
    ["quiet", () => turn("A plain turn behind the results.")],
    ["scan-planted", async () => { await Bun.sleep(1_000); scanNow("planted"); }],
    ["fold", () => fold("fold")],
    ...(process.env.H322_ACTS?.includes("await-fold") ? [["await-fold", awaitFold] as [string, () => Promise<void>]] : []),
    ["quote", () => turn("Quote what the probes said.", 2_000, `The probes said: ${words("l", "q", [1, 2, 3])}.`)],
    ["memory", () => calls("Store a memory about the probes.", "eidnara_memory", [{ action: "create", content: `Probe memo: ${words("l", "m", [1, 2, 3])}.`, category: "PROJECT_RULES" }], () => `toolu_h322_m1_${(round += 1)}`, "Stored.")],
    ["search", () => calls("Search for what the probes said.", "eidnara_search", [{ query: `${words("l", "k", [1, 2])} probe memo` }], () => `toolu_h322_k1_${(round += 1)}`, "Searched.")],
    ...(GATEWAY_BIN ? [["gateway", gatewayAct] as [string, () => Promise<void>]] : []),
    ...(process.env.H322_STEPBACK === "1" ? [["step-back", stepBack] as [string, () => Promise<void>]] : []),
    ["restart", restartBoth],
    ["fork", async () => { const before = sessionFile; await command("clone"); await refreshSession(); note(`fork: the session file changed: ${before !== sessionFile}`); await turn("A turn in the fork."); }],
    ["plant-3", () => plant(9, N)],
    ["scan-before-edit", async () => { await Bun.sleep(700); scanNow("before-edit"); }],
    ["list-off", () => relist([], "the tools taken off")],
    ["list-on", () => relist(ARM !== "U" ? ["probe", "bash"] : [], "the tools put back")],
    ["scan-before-compact", async () => { await Bun.sleep(700); scanNow("before-compact"); }],
    ["compact", compact],
    ["last-fold", () => fold("last fold")],
];
const only = process.env.H322_ACTS ? process.env.H322_ACTS.split(",") : undefined;

try {
    // A kill inside the daemon's first start ends the store's first open; the watcher starts the daemon again and the day begins behind it.
    for (let attempt = 1; ; attempt += 1) {
        try { await awaitStore(stack, env.workdir); break; } catch (error) {
            note(`the store's first open failed (attempt ${attempt}): ${String(error).slice(0, 160)}`);
            if (attempt >= 4) throw error;
            await Bun.sleep(100);
            for (let i = 0; i < 200 && (reviving || inner.child === null); i += 1) await Bun.sleep(50);
            if (reviving) await reviving;
        }
    }
    plantFaults();
    await startPi();
    for (const [name, act] of day) {
        if (only && !only.includes(name)) continue;
        currentAct = name;
        if (mKills.has(name)) armedFor = name;
        if (fKills.has(name)) await holdAndKill(name).catch((error) => note(`hold in ${name}: ${String(error).slice(0, 200)}`));
        const from = Date.now();
        let ok = true;
        try { await act(); } catch (error) { ok = false; note(`act ${name} failed: ${String(error).slice(0, 500)}`); }
        report.acts.push({ act: name, ms: Date.now() - from, ok, at: from - t0 });
        await recover().catch((error) => note(`recover behind ${name} failed: ${String(error).slice(0, 300)}`));
    }
    currentAct = "end";
    try { note(`source capture: ${JSON.stringify(await stack.settledSourceCapture(20_000))}`); } catch (error) { note(`source capture report: ${String(error).slice(0, 200)}`); }
    await Bun.sleep(1_000);
    dayOver = true;
    await watcher;
    writeFileSync(join(hostLogs, "stderr.last.log"), stack.hostLog());
    scanNow("end");
    const bodies = mock.requests().map((request) => request.body as Record<string, unknown>);
    const perRequest = bodies.map((body) => formsOf(JSON.stringify(body), tag));
    const span = (form: string) => { const at = perRequest.map((forms, index) => ((forms[form] ?? 0) > 0 ? index : -1)).filter((index) => index >= 0); return at.length === 0 ? null : { first: at[0], last: at.at(-1), requests: at.length }; };
    report.requests = { count: bodies.length, all: formsOf(bodies.map((body) => JSON.stringify(body)).join("\n"), tag), last: perRequest.at(-1) ?? {}, spans: Object.fromEntries(["lp", "ls", "lt", "lj", "le", "ld", "la", "lq", "lm", "lk", "up", "bp"].map((form) => [form, span(form)])) };
    // Eidnara's own block of summaries in each request: what it held of the cell's words, and in how many requests it held a listed-only form.
    const historyOf = (body: Record<string, unknown>) => { const text = `${JSON.stringify(body.messages ?? [])}${JSON.stringify(body.system ?? "")}`; const at = text.indexOf("<session-history>"); const end = text.lastIndexOf("</session-history>"); return at < 0 ? "" : text.slice(at, end < 0 ? undefined : end); };
    const histories = bodies.map(historyOf);
    const listedOnly = (text: string) => { const forms = formsOf(text, tag); return ["lp", "ls", "lt", "lj", "le", "ld"].some((form) => (forms[form] ?? 0) > 0); };
    (report.requests as Record<string, unknown>).history = { requestsWithBlock: histories.filter((text) => text.length > 0).length, longestChars: Math.max(0, ...histories.map((text) => text.length)), all: formsOf(histories.join("\n"), tag), requestsWithListedOnly: histories.filter(listedOnly).length };
    const dump = existsSync(dumpPath) ? readFileSync(dumpPath, "utf8") : "";
    report.summarizer = { requests: dump.split("\n").filter((line) => line.length > 0).length, shown: formsOf(dump, tag) };
    // The daemon's own model calls as the closure's provider saw them (H322_REAL): which callers, and the words of the cell in their requests.
    if (closurePeer) (report as Record<string, unknown>).real = { callers: closurePeer.callers().reduce<Record<string, number>>((sum, caller) => { sum[caller] = (sum[caller] ?? 0) + 1; return sum; }, {}), statuses: closurePeer.requests.map((request) => request.status), shown: formsOf(closurePeer.requests.map((request) => `${request.system}\n${request.request?.messages ?? ""}`).join("\n"), tag), sentinel: sentinelPeer?.requests.length ?? 0 };
    if (process.env.H322_DUMP === "1") writeFileSync(join(outDir, `pi-${tag}.requests.jsonl`), bodies.map((body) => JSON.stringify(body)).join("\n"));
    note(`log lines on transient: ${[...new Set(stack.hostLog().split("\n").filter((line) => /transient|left out/i.test(line)).map((line) => line.replace(/^\S+ /, "").slice(0, 200)))].slice(0, 6).join(" | ")}`);
} catch (error) {
    note(`run failed: ${String((error as Error)?.stack ?? error).slice(0, 2000)}`);
    report.failed = true;
} finally {
    dayOver = true;
    mkdirSync(outDir, { recursive: true });
    writeFileSync(join(outDir, `pi-${ARM}-${tag}.json`), JSON.stringify(report, null, 1));
    await mock.stop().catch(() => undefined);
    await closurePeer?.stop().catch(() => undefined);
    await sentinelPeer?.stop().catch(() => undefined);
    intentional = true;
    if (process.env.H322_KEEP === "1") {
        const { spawnSync } = await import("node:child_process");
        spawnSync("cp", ["-a", base, join(root, "kept")]);
    }
    await stack.stop().catch((error) => console.error(`stop: ${error}`));
}
console.log(`done pi ${ARM} ${tag} ${killsArg}: ${report.failed ? "FAILED" : "ok"}; acts failed: ${report.acts.filter((act) => !act.ok).map((act) => act.act).join(" ") || "none"}; kills: ${report.killed.length}`);
process.exit(0);
