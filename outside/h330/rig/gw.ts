// Seat h330 rig, part 7: the doors of the portable gateway. bun gw.ts <tag> <outDir> <arm>; TMPDIR is the cell's own directory.
// The debug build's `eidnara-host gateway` over the direct-host fixture (both under strace): a seeding statement, a
// Bind of version 2, a Find over `host_records` with candidates (the transient source), a Find over `memory`, a `write`
// and a `capture` (both denied by this build), each with a made-up word, then the search of every file below the cell's
// directory: at rest, behind a SIGKILL of the daemon, behind its restart and behind its stop.
// Arms: on (memory on), memoff (the daemon's user file turns memory off), projoff (the mapped project's own file does).
import { type ChildProcess, spawn, spawnSync } from "node:child_process";
import { chmodSync, copyFileSync, existsSync, mkdirSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { awaitStore } from "../../../packages/e2e-tests/src/pi-runner/rust-fixture";
import { HermeticHostStack } from "../../../packages/e2e-tests/src/rust-runner/hermetic-host";
import { doorsOf, mark, type Scan, Scanner } from "./lib";
import { straceHits, type WriteHit } from "./strace";

const [tag, outDir, arm = "on"] = process.argv.slice(2) as [string, string, string?];
const REAL = process.env.H330_FIXTURE || `${import.meta.dir}/../../../target/debug/examples/direct_host_fixture`;
const HOST = process.env.H330_HOST || `${import.meta.dir}/../../../target/debug/eidnara-host`;
const root = process.env.TMPDIR as string;
const records = join(root, "records");
const gwRecords = join(root, "records", "gw");
const base = join(root, "c");
const dataDir = join(base, "host");
const hostLogs = join(base, "host-logs");
const gwLogs = join(base, "gateway-logs");
const work = join(base, "work");
for (const dir of [records, gwRecords, base, dataDir, hostLogs, gwLogs, work]) mkdirSync(dir, { recursive: true });
const scanner = new Scanner(tag);
const t0 = Date.now();
const TRACED = "write,pwrite64,writev,pwritev,pwritev2,rename,renameat,renameat2,unlink,unlinkat,ftruncate,fsync,fdatasync";
const wrapper = join(records, "daemon.sh");
writeFileSync(wrapper, `#!/bin/sh
R=${records}
k=$(cat "$R/starts" 2>/dev/null || echo 0); k=$((k+1)); echo "$k" > "$R/starts"
exec strace -f --kill-on-exit -qq -y -tt -xx -s 300000 -o "$R/strace.$k.txt" -e trace=${TRACED} ${REAL} "$@"
`);
chmodSync(wrapper, 0o755);
const daemonConfig = { history_summarizer: { module_model: "fixture/deterministic" }, memory: { enabled: arm !== "memoff", auto_capture: arm !== "memoff", auto_promote: true } };
if (arm === "projoff") {
    mkdirSync(join(work, ".eidnara"), { recursive: true });
    writeFileSync(join(work, ".eidnara", "eidnara.jsonc"), JSON.stringify({ memory: { enabled: false } }));
}

interface Door { code: string; what: string; sentMs: number; answeredMs: number; answer: string; answerHoldsWord: boolean }
const report = { rig: "gw", tag, arm, fault: "none", commit: process.env.H330_COMMIT ?? "e35d9790b", t0: new Date(t0).toISOString(), notes: [] as string[], doors: [] as Door[], scans: [] as Scan[], writes: [] as WriteHit[], gatewayWrites: [] as WriteHit[], failed: false };
const note = (text: string) => { report.notes.push(`[${Date.now() - t0} ms] ${text}`); };
const skip = (path: string) => path.startsWith(records);
const scanNow = (at: string) => { const scan = scanner.scan(at, Date.now(), root, skip); report.scans.push(scan); return scan; };
const gwEnv = { PATH: process.env.PATH ?? "/usr/bin:/bin", XDG_DATA_HOME: dataDir, XDG_CONFIG_HOME: join(dataDir, "fixture-config"), HOME: process.env.HOME ?? "/nonexistent-h330-home", TMPDIR: root };
let gwRuns = 0;
const traced = (args: string[]) => { gwRuns += 1; return ["-f", "-qq", "-y", "-tt", "-xx", "-s", "300000", "-o", join(gwRecords, `strace.${gwRuns}.txt`), "-e", `trace=${TRACED}`, HOST, ...args]; };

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
function record(code: string, what: string, sentMs: number, answer: string, word: string): void {
    report.doors.push({ code, what, sentMs, answeredMs: Date.now(), answer: answer.slice(0, 700), answerHoldsWord: answer.includes(word) });
}

try {
    await awaitStore(stack, work);
    // The seeding mode: one statement, in a data root that carries the marker file.
    writeFileSync(join(dataDir, "eidnara", "portable-seeding.marker"), "");
    {
        const word = mark("gs", tag);
        const summary = `the harbor port for seeded deploys is ${word}`;
        scanner.note("gs", summary, word);
        const statement = JSON.stringify({ workspace: `ws-${tag}`, directory: work, existing_project: true, write: { put: { name: `seed-${tag}`, memory: { category: "FACT", summary, rationale: "", source_kind: "assistant", lineage: "eidnara_memory" } } } });
        const sentMs = Date.now();
        let said = "";
        for (let attempt = 1; attempt <= 6; attempt += 1) {
            const run = spawnSync("strace", traced(["gateway", "--seed", statement]), { env: gwEnv, encoding: "utf8", timeout: 60_000 });
            said = `exit ${run.status}; stdout: ${run.stdout.trim()}; stderr: ${run.stderr.trim()}`;
            writeFileSync(join(gwLogs, `seed.${attempt}.txt`), `${run.stdout}\n---\n${run.stderr}`);
            if (!/store_starting|daemon_busy|daemon_unreachable/.test(said)) break;
            await Bun.sleep(500);
        }
        record("gs", "gateway --seed: a put of one memory into the mapped project", sentMs, said, word);
    }
    // The serving mode: one gateway, bound under version 2.
    const child = spawn("strace", traced(["gateway"]), { env: gwEnv, stdio: ["pipe", "pipe", "pipe"] });
    let buffer = "";
    const lines: string[] = [];
    let stderr = "";
    child.stdout.on("data", (chunk: Buffer) => { buffer += chunk.toString("utf8"); for (let at = buffer.indexOf("\n"); at >= 0; at = buffer.indexOf("\n")) { lines.push(buffer.slice(0, at)); buffer = buffer.slice(at + 1); } });
    child.stderr.on("data", (chunk: Buffer) => { stderr += chunk.toString("utf8"); });
    const next = async (timeoutMs = 20_000): Promise<string> => {
        const deadline = Date.now() + timeoutMs;
        while (lines.length === 0) { if (Date.now() > deadline) return `NO ANSWER within ${timeoutMs} ms; stderr: ${stderr.slice(-300)}`; await Bun.sleep(20); }
        return lines.shift() as string;
    };
    const exchange = async (operation: string, body: Record<string, unknown>): Promise<string> => { child.stdin.write(`${JSON.stringify({ [operation]: body })}\n`); return next(); };
    let handle: string | undefined;
    for (let attempt = 1; attempt <= 8 && handle === undefined; attempt += 1) {
        const sentMs = Date.now();
        const bound = await exchange("bind", { request_id: `b-${attempt}`, versions: [2], workspace: `ws-${tag}`, principal: `p-${tag}`, host_session: `hs-${tag}`, sources: ["memory", "host_records"], operations: ["find", "read", "write", "capture", "infer"], directory: work, existing_project: true });
        const parsed = JSON.parse(bound) as { handle?: string; refusal?: string };
        if (typeof parsed.handle === "string") { handle = parsed.handle; record("gb", "Bind of version 2 over the mapped project (no word of its own)", sentMs, bound, mark("gb", tag)); }
        else { note(`bind ${attempt}: ${bound.slice(0, 300)}`); if (parsed.refusal !== "daemon_unreachable" && parsed.refusal !== "daemon_busy") break; await Bun.sleep(500); }
    }
    if (handle === undefined) throw new Error("the gateway did not bind");
    const ask = async (code: string, what: string, operation: string, body: Record<string, unknown>, word: string, text: string) => {
        scanner.note(code, text, word);
        const sentMs = Date.now();
        const answer = await exchange(operation, { request_id: `r-${code}`, handle, ...body });
        record(code, what, sentMs, answer, word);
        return answer;
    };
    { const word = mark("gc", tag); const field = `host record: the release port is ${word}`; const query = `release port ${mark("gq", tag)} ${word}`; scanner.note("gq", query, mark("gq", tag));
      await ask("gc", "Find over host_records with one candidate (the transient source): the candidate's field and the query", "find", { query, sources: ["host_records"], limit: 8, deadline_ms: 5_000, candidates: [{ source: "host_records", key: `k-${tag}`, revision: 1, fields: [field] }] }, word, field); }
    { const word = mark("gf", tag); const query = `harbor port ${word}`; await ask("gf", "Find over memory: the query", "find", { query, sources: ["memory"], limit: 8, deadline_ms: 5_000 }, word, query); }
    { const word = mark("gw", tag); const summary = `written by a host: the port is ${word}`; await ask("gw", "write: a put of one record into memory", "write", { source: "memory", write_id: `w-${tag}`, deadline_ms: 5_000, put: { content: { category: "FACT", summary, rationale: "" } } }, word, summary); }
    { const word = mark("gp", tag); const text = `Always deploy through the port ${word}.`; await ask("gp", "capture: an offer of one part that the user typed", "capture", { deadline_ms: 5_000, offer: { parts: [{ id: `part-${tag}`, by: "user", text }] } }, word, text); }
    { const word = mark("gk", tag); await ask("gk", "capture: a result under a work id that was never given out", "capture", { deadline_ms: 5_000, result: { work_id: `work-${tag}`, output: `the model's output names ${word}` } }, word, `the model's output names ${word}`); }
    await Bun.sleep(1_000);
    scanNow("at-rest");
    child.stdin.end();
    await Promise.race([new Promise((resolve) => child.once("exit", resolve)), Bun.sleep(5_000)]);
    writeFileSync(join(gwLogs, "serve.stderr.txt"), stderr);
    note(`the gateway's standard error, ${stderr.length} bytes: ${stderr.slice(0, 500).replace(/\n/g, " | ")}`);
    await killDaemon();
    scanNow("killed");
    await inner.startHost();
    await awaitStore(stack, work);
    await Bun.sleep(1_000);
    scanNow("restarted");
} catch (error) {
    note(`run failed: ${String((error as Error)?.stack ?? error).slice(0, 1500)}`);
    report.failed = true;
} finally {
    keepLog();
    const last = inner.child;
    const gone = last ? new Promise<void>((resolve) => last.once("exit", () => resolve())) : Promise.resolve();
    await inner.control?.gracefulShutdown().catch((error) => note(`orderly stop: ${String(error).slice(0, 200)}`));
    await Promise.race([gone, Bun.sleep(8_000).then(() => note("the daemon had not ended 8 s behind the orderly stop"))]);
    try { scanNow("stopped"); } catch (error) { note(`scan behind the stop: ${String(error).slice(0, 200)}`); }
    try { report.writes = straceHits(records, tag); report.gatewayWrites = straceHits(gwRecords, tag); } catch (error) { note(`strace record: ${String(error).slice(0, 300)}`); }
    mkdirSync(outDir, { recursive: true });
    writeFileSync(join(outDir, `wire-gw${arm}-none-${tag}.json`), JSON.stringify({ ...report, arm: `gw-${arm}` }, null, 1));
    await stack.stop().catch((error) => console.error(`stop: ${error}`));
}
const lastScan = report.scans.at(-1);
console.log(`done gw ${arm} ${tag}: ${report.failed ? "FAILED" : "ok"}; doors ${report.doors.length}; the daemon's write calls that held a word: ${report.writes.length}; the gateway's: ${report.gatewayWrites.length}; doors in files at the last search: ${JSON.stringify(doorsOf(JSON.stringify(lastScan?.files ?? []), tag))}`);
process.exit(0);
