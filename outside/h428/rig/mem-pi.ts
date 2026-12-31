// Seat h428 (explore, system): one Pi session on the direct-host fixture daemon, with the daemon's memory read at chosen instants.
// bun outside/h428/rig/mem-pi.ts <tag> <outDir> <L|U> ; TMPDIR is the cell's own directory, H428_MEMSCAN names the built scanner.
// L: the tool `probe` is listed in retention.transient_tools. U: no tool is listed (the control of the scan).
// After the rigs of the seats h298 and h322 (outside/h322/rig/day-pi.ts), whose classes of the repository's e2e package it uses.
import { type ChildProcess, spawnSync } from "node:child_process";
import { existsSync, mkdirSync, readdirSync, readFileSync, statSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { ballastProse } from "../../../packages/e2e-tests/src/ballast";
import { MockProvider, type MockResponse } from "../../../packages/e2e-tests/src/mock-provider/server";
import { PiRpcClient, type PiRpcEvent, requireSuccessfulResponse } from "../../../packages/e2e-tests/src/pi-runner/rpc-client";
import { awaitStore } from "../../../packages/e2e-tests/src/pi-runner/rust-fixture";
import { createPiIsolatedEnv, PI_CLI, type PiIsolatedEnv } from "../../../packages/e2e-tests/src/pi-runner/spawn";
import { HermeticHostStack } from "../../../packages/e2e-tests/src/rust-runner/hermetic-host";

const [tag, outDir, armArg] = process.argv.slice(2) as [string, string, string];
const ARM = armArg === "U" ? "U" : "L";
const FIXTURE = process.env.H428_FIXTURE ?? `${import.meta.dir}/../../../target/release/examples/direct_host_fixture`;
const MEMSCAN = process.env.H428_MEMSCAN as string;
const WINDOW = Number(process.env.H428_WINDOW ?? 30_000);
const IDLE_S = (process.env.H428_IDLE ?? "30,120").split(",").map(Number);
const ACTS = process.env.H428_ACTS ? process.env.H428_ACTS.split(",") : undefined;
if (!/^[a-z0-9]{6}$/.test(tag ?? "") || !outDir || !MEMSCAN) throw new Error("mem-pi.ts <tag of six [a-z0-9]> <outDir> <L|U>, with H428_MEMSCAN set");
mkdirSync(outDir, { recursive: true });

/** A word that stands in one place alone: family, tag and number. */
const mark = (family: string, n: number) => `h428${family}${tag}${String(n).padStart(2, "0")}q`;
// lr: a listed tool's result. ld: its `details`. la: the model's first answer to the request that carried it. lg: an argument of a call that this answer makes.
// ur, ud, ua: the same of the tool that is not listed. ty: a typed line. nv: never sent to anything.
const FAMILIES = ["lr", "ld", "la", "lg", "ur", "ud", "ua", "ty", "nv"] as const;
const WORDS = [...FAMILIES.flatMap((family) => [1, 2].map((n) => mark(family, n)))];
// H428_RESULT_TOKENS sets the length of each result in tokens of four characters (600 by default, some 2,500 bytes).
const RESULT_TOKENS = Number(process.env.H428_RESULT_TOKENS ?? 600);
const resultText = (family: string, n: number) => `The prepared value ${n} follows on the next line.\n${mark(family, n)}\n${ballastProse(RESULT_TOKENS)}`;

const env = createPiIsolatedEnv();
const base = env.baseDir;
const caseDir = join(base, "h428-case");
const extDir = join(base, "h428-ext");
mkdirSync(caseDir);
mkdirSync(extDir);
writeFileSync(join(caseDir, "case.json"), JSON.stringify({ texts: { ...Object.fromEntries(["lr", "ur"].flatMap((family) => [1, 2].map((n) => [`${family}:${n}`, resultText(family, n)]))), big: ballastProse(Number(process.env.H428_BIG_TOKENS ?? 4_000)) } }));
writeFileSync(join(extDir, "package.json"), JSON.stringify({ name: "h428-ext", type: "module", pi: { extensions: ["./index.js"] } }));
writeFileSync(
    join(extDir, "index.js"),
    `import { readFileSync } from "node:fs";
const textOf = (key) => JSON.parse(readFileSync(${JSON.stringify(join(caseDir, "case.json"))}, "utf8")).texts[key];
const detailOf = (family, n) => ({ ledger: "h428" + family + "${tag}" + String(n).padStart(2, "0") + "q" });
export default function (pi) {
    pi.registerTool({
        name: "probe", label: "Probe", description: "Returns the prepared value of that number.",
        parameters: { type: "object", properties: { n: { type: "number" } }, required: ["n"] },
        async execute(_id, params) { return { content: [{ type: "text", text: textOf("lr:" + params.n) }], details: detailOf("ld", params.n) }; },
    });
    pi.registerTool({
        name: "plain", label: "Plain", description: "Returns the prepared plain value of that number.",
        parameters: { type: "object", properties: { n: { type: "number" } }, required: ["n"] },
        async execute(_id, params) { return { content: [{ type: "text", text: textOf("ur:" + params.n) }], details: detailOf("ud", params.n) }; },
    });
    pi.registerTool({
        name: "echo", label: "Echo", description: "Returns the length of its argument.",
        parameters: { type: "object", properties: { text: { type: "string" } }, required: ["text"] },
        async execute(_id, params) { return { content: [{ type: "text", text: "length " + String(params.text).length }], details: {} }; },
    });
    pi.registerTool({
        name: "big", label: "Big", description: "Returns a long prepared text.",
        parameters: { type: "object", properties: { n: { type: "number" } }, required: ["n"] },
        async execute(_id, params) { return { content: [{ type: "text", text: "big " + params.n + " " + textOf("big") }], details: {} }; },
    });
}
`,
);

const list = ARM === "L" ? ["probe"] : [];
const daemonConfig: Record<string, unknown> = {
    history_summarizer: { module_model: "fixture/deterministic" },
    memory: { enabled: true, auto_capture: true, auto_promote: true },
    source_capture: { enabled: true },
    retention: { transient_tools: list },
};
const dataDir = join(base, "host");
mkdirSync(dataDir);
const t0 = Date.now();
interface Cpu { utime: number; stime: number; hwmKb: number }
interface Scan { at: string; ms: number; pid: number; who: string; totals: Record<string, { copies: number; inCore: number; kinds: Record<string, number> }>; stat: string; requestHolds: Record<string, number>; onDisk: Record<string, number>; cpu?: Cpu }
/** The process's CPU time so far in clock ticks, and its peak resident set. */
function cpuOf(pid: number): Cpu | undefined {
    try {
        const stat = readFileSync(`/proc/${pid}/stat`, "utf8");
        const fields = stat.slice(stat.lastIndexOf(")") + 2).split(" ");
        const hwm = /VmHWM:\s+(\d+) kB/.exec(readFileSync(`/proc/${pid}/status`, "utf8"));
        return { utime: Number(fields[11]), stime: Number(fields[12]), hwmKb: Number(hwm?.[1] ?? 0) };
    } catch { return undefined; }
}
const report = { tag, arm: ARM, daemonEnv: process.env.H428_DAEMON_ENV ?? "", resultTokens: RESULT_TOKENS, window: WINDOW, commit: process.env.H428_COMMIT ?? "", fixture: FIXTURE, dataDir, notes: [] as string[], scans: [] as Scan[], failed: false };
const note = (text: string) => { report.notes.push(`[${Date.now() - t0} ms] ${text}`); };

// H428_DAEMON_ENV=NAME=value,NAME=value goes into the daemon's environment (the instrument's switch).
const daemonEnv = Object.fromEntries((process.env.H428_DAEMON_ENV ?? "").split(",").filter((pair) => pair.includes("=")).map((pair) => [pair.slice(0, pair.indexOf("=")), pair.slice(pair.indexOf("=") + 1)]));
const stack = await HermeticHostStack.start({ dataDir, fixtureBin: FIXTURE, daemonConfig, daemonEnv });
// SAFETY: the rig reads the stack's child for its process id alone.
const inner = stack as unknown as { child: ChildProcess | null };
const daemonPid = () => inner.child?.pid ?? 0;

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
const eidnaraConfig = () => ({
    memory: { enabled: true, auto_capture: true, auto_promote: true, auto_search: { enabled: false }, git_commit_indexing: { enabled: false } },
    history_summarizer: { model: "fixture/deterministic" },
    execute_threshold_percentage: 25,
    protected_tags: 1,
    host: { connection_file: stack.connectionFile },
    retention: { transient_tools: list },
});
async function startPi(piEnv: PiIsolatedEnv): Promise<PiRpcClient> {
    const client = new PiRpcClient({
        env: piEnv,
        mockProviderURL: baseURL,
        eidnaraConfig: eidnaraConfig(),
        piSettingsExtra: { packages: [piEnv.pluginDir, extDir], compaction: { enabled: false, keepRecentTokens: 300 } },
        modelContextLimit: WINDOW,
        command: PI_CLI ?? undefined,
    });
    await client.start();
    return client;
}
/** One typed line and the turn behind it, to its end. */
async function prompt(text: string, timeoutMs = 90_000): Promise<void> {
    if (!rpc) throw new Error("Pi is not running");
    const mine = rpc;
    let started = false;
    const off = mine.onEvent((event: PiRpcEvent) => { if (event.type === "agent_start") started = true; });
    const end = mine.waitForEvent((event) => started && event.type === "agent_end", { timeoutMs, label: "agent_end" });
    try {
        requireSuccessfulResponse(await mine.sendCommand("prompt", { message: text }, { timeoutMs, label: "prompt" }));
        await end;
    } catch (error) {
        void end.catch(() => undefined);
        throw new Error(`${String(error).slice(0, 300)} --- pi stderr: ${mine.getStderr().slice(-400)}`);
    } finally {
        off();
    }
    await Bun.sleep(100);
}
async function turn(text: string, inputTokens = 2_000, answer = "ok"): Promise<void> {
    mock.setDefault({ text: answer, usage: { input_tokens: inputTokens, output_tokens: 20, cache_creation_input_tokens: 2_000 } });
    await prompt(text);
}
/** A turn in which the model calls `name`, then answers the request that carries the result with `first` (a text and a call of `echo`), then ends. */
async function callThenAnswer(line: string, name: string, n: number, answerFamily: string, argFamily: string): Promise<void> {
    let called = false;
    script.push((body) => {
        if (!hasTool(body, name)) return null;
        called = true;
        return { content: [{ type: "tool_use", id: `toolu_h428_${name}_${n}`, name, input: { n } }], stop_reason: "tool_use" as const, usage: QUIET };
    });
    script.push(() => ({ content: [{ type: "text", text: `The tool answered: ${mark(answerFamily, n)}.` }, { type: "tool_use", id: `toolu_h428_echo_${name}_${n}`, name: "echo", input: { text: mark(argFamily, n) } }], stop_reason: "tool_use" as const, usage: QUIET }));
    mock.setDefault({ text: "Done.", usage: QUIET });
    try { await prompt(line); } finally { script.length = 0; }
    if (!called) throw new Error(`the tool ${name} was never published to the model`);
}
const count = (hay: string, word: string) => hay.split(word).length - 1;
/** How many files below the daemon's data root hold each word, as raw bytes. */
function onDisk(): Record<string, number> {
    const held: Record<string, number> = Object.fromEntries(WORDS.map((word) => [word, 0]));
    const walk = (dir: string) => {
        for (const name of existsSync(dir) ? readdirSync(dir) : []) {
            const path = join(dir, name);
            const stat = statSync(path, { throwIfNoEntry: false });
            if (!stat) continue;
            if (stat.isDirectory()) { walk(path); continue; }
            if (!stat.isFile()) continue;
            const bytes = readFileSync(path);
            for (const word of WORDS) if (bytes.includes(word)) held[word] = (held[word] ?? 0) + 1;
        }
    };
    walk(dataDir);
    return held;
}
/** The scan of one process's memory for every word of the cell, kept whole beside the report. */
function scan(at: string, pid: number, who: string): void {
    if (!pid) { note(`scan ${who}:${at}: no process`); return; }
    const ran = spawnSync(MEMSCAN, [String(pid), `${who}:${at}`, ...WORDS], { encoding: "utf8", maxBuffer: 512 << 20 });
    writeFileSync(join(outDir, `scan-${ARM}-${tag}-${who}-${at}.tsv`), ran.stdout ?? "");
    // The process's own list of mappings, for the kinds and sizes that the scan's lines name.
    if (who === "daemon") try { writeFileSync(join(outDir, `maps-${ARM}-${tag}-${who}-${at}.txt`), readFileSync(`/proc/${pid}/maps`, "utf8").replaceAll(base, "<cell>")); } catch { /* the process is gone */ }
    const totals: Scan["totals"] = {};
    let stat = "";
    for (const line of (ran.stdout ?? "").split("\n")) {
        const f = line.split("\t");
        if (f[0] === "TOTAL") totals[f[2] as string] = { copies: Number(f[3]), inCore: Number(f[4]), kinds: totals[f[2] as string]?.kinds ?? {} };
        if (f[0] === "SUM") { const entry = (totals[f[2] as string] ??= { copies: 0, inCore: 0, kinds: {} }); entry.kinds[`${f[3]}/${f[4]}`] = Number(f[5]); }
        if (f[0] === "STAT") stat = f.slice(2).join(" ");
    }
    const last = JSON.stringify(mock.lastRequest()?.body ?? {});
    report.scans.push({ at, ms: Date.now() - t0, pid, who, totals, stat, requestHolds: Object.fromEntries(WORDS.map((word) => [word, count(last, word)])), onDisk: who === "daemon" ? onDisk() : {}, cpu: cpuOf(pid) });
    if (ran.status !== 0) note(`scan ${who}:${at} exited ${ran.status}: ${String(ran.stderr).slice(0, 200)}`);
}
const piPid = () => (rpc as unknown as { process: { child: ChildProcess } | null } | undefined)?.process?.child?.pid ?? 0;
const both = (at: string) => { scan(at, daemonPid(), "daemon"); scan(at, piPid(), "pi"); };
async function fold(label: string): Promise<void> {
    for (let i = 1; i <= 10; i += 1) await turn(`${label} turn ${i}: ${ballastProse(2_500)}`, (WINDOW / 10) * i);
    await turn(`A turn behind the ${label}.`);
    await Bun.sleep(800);
    const last = JSON.stringify(mock.lastRequest()?.body.messages ?? []);
    note(`${label}: the request behind it holds <session-history>: ${last.includes("<session-history>")}; it holds the listed result ${count(last, mark("lr", 1))} times and the unlisted one ${count(last, mark("ur", 1))} times`);
}
const day: Array<[string, () => Promise<void>]> = [
    ["start", async () => both("0-start")],
    ["listed", async () => { await callThenAnswer("Run probe 1.", "probe", 1, "la", "lg"); await Bun.sleep(300); both("1-listed-turn"); }],
    ["unlisted", async () => { await callThenAnswer("Run the plain tool 1.", "plain", 1, "ua", "ua"); await Bun.sleep(300); both("2-unlisted-turn"); }],
    ["typed", async () => { await turn(`A typed line with the word ${mark("ty", 1)}.`); await Bun.sleep(300); both("3-typed-turn"); }],
    ["quiet", async () => { for (let i = 1; i <= 4; i += 1) await turn(`A plain turn ${i}.`); await Bun.sleep(300); both("4-four-turns-later"); }],
    ["fold", async () => { await fold("fold"); both("5-behind-fold"); }],
    ["after-fold", async () => { for (let i = 1; i <= 3; i += 1) await turn(`A turn ${i} behind the fold.`); await Bun.sleep(300); both("6-three-turns-behind-fold"); }],
    ["pi-exit", async () => { await rpc?.shutdown(); rpc = undefined; await Bun.sleep(1_000); scan("7-pi-ended", daemonPid(), "daemon"); }],
    ["idle", async () => { let waited = 0; for (const s of IDLE_S) { await Bun.sleep((s - waited) * 1_000); waited = s; scan(`8-idle-${s}s`, daemonPid(), "daemon"); } }],
    ["other", async () => {
        const other = createPiIsolatedEnv();
        rpc = await startPi(other);
        for (let i = 1; i <= 3; i += 1) await turn(`Another project's turn ${i}.`);
        await Bun.sleep(300);
        scan("9-other-session-three-turns", daemonPid(), "daemon");
        // Thirty turns more of the other project, each with some two thousand characters typed: does later work write over what was left?
        for (let i = 1; i <= 30; i += 1) await turn(`Another project's long turn ${i}: ${ballastProse(500)}`);
        await Bun.sleep(300);
        scan("9b-other-session-thirty-turns-more", daemonPid(), "daemon");
        await rpc.shutdown();
        rpc = undefined;
    }],
    // The cost's workload (H428_ACTS=bench alone): one typed line behind which the model calls the tool `big` H428_BENCH_STEPS times, each a
    // request and so a pass over a window that grows by some 16,000 characters a step; the time between the provider's requests and the daemon's CPU time.
    ["bench", async () => {
        const steps = Number(process.env.H428_BENCH_STEPS ?? 60);
        for (let i = 0; i < steps; i += 1) script.push(() => ({ content: [{ type: "tool_use", id: `toolu_h428_big_${i}`, name: "big", input: { n: i } }], stop_reason: "tool_use" as const, usage: QUIET }));
        mock.setDefault({ text: "Done.", usage: QUIET });
        const before = cpuOf(daemonPid());
        const from = Date.now();
        const first = mock.requests().length;
        try { await prompt("Run the big tool many times.", 900_000); } finally { script.length = 0; }
        const after = cpuOf(daemonPid());
        const at = mock.requests().slice(first).map((request) => request.receivedAt);
        const gaps = at.slice(1).map((time, index) => time - (at[index] as number)).sort((a, b) => a - b);
        (report as Record<string, unknown>).bench = { steps, requests: at.length, wallMs: Date.now() - from, daemonCpuTicks: before && after ? after.utime + after.stime - before.utime - before.stime : null, daemonUserTicks: before && after ? after.utime - before.utime : null, hwmKb: after?.hwmKb ?? null, gapMsMedian: gaps[Math.floor(gaps.length / 2)] ?? null, gapMsP95: gaps[Math.floor(gaps.length * 0.95)] ?? null, gapMsSum: gaps.reduce((sum, gap) => sum + gap, 0), lastRequestBytes: JSON.stringify(mock.lastRequest()?.body ?? {}).length };
    }],
];
try {
    await awaitStore(stack, env.workdir);
    rpc = await startPi(env);
    for (const [name, act] of day) {
        if (ACTS ? !ACTS.includes(name) : name === "bench") continue;
        const from = Date.now();
        try { await act(); note(`act ${name}: ${Date.now() - from} ms`); } catch (error) { note(`act ${name} failed: ${String(error).slice(0, 600)}`); report.failed = true; break; }
    }
    note(`log lines on transient: ${[...new Set(stack.hostLog().split("\n").filter((line) => /transient|left out/i.test(line)).map((line) => line.replace(/^\S+ /, "").slice(0, 200)))].slice(0, 6).join(" | ")}`);
} catch (error) {
    note(`run failed: ${String((error as Error)?.stack ?? error).slice(0, 2000)}`);
    report.failed = true;
} finally {
    writeFileSync(join(outDir, `mem-pi-${ARM}-${tag}.json`), JSON.stringify(report, null, 1));
    await rpc?.shutdown().catch(() => undefined);
    await mock.stop().catch(() => undefined);
    await stack.stop().catch((error) => console.error(`stop: ${error}`));
}
console.log(`done mem-pi ${ARM} ${tag}: ${report.failed ? "FAILED" : "ok"}; scans: ${report.scans.length}`);
for (const s of report.scans) console.log(`${s.who}\t${s.at}\t${WORDS.map((word) => `${word.slice(4, 6)}${word.slice(12, 14)}=${s.totals[word]?.copies ?? "?"}`).join(" ")}`);
if ((report as Record<string, unknown>).bench) console.log(`bench\t${JSON.stringify((report as Record<string, unknown>).bench)}`);
process.exit(0);
