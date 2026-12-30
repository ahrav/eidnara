// Seat h322 rig, part 3: one scripted day in OpenCode with kills. bun day-oc.ts <tag> <outDir> <L|U> <kills>; TMPDIR is the cell's own directory.
// <kills> as in day-pi.ts: D:<syscall>:<n> ends the daemon at the n-th such call of one of its threads, D:rec records;
// P:req:<k> and P:ms:<k>:<delay> end `opencode serve` (the harness with the plugin in it) at the k-th request that reaches
// the provider, or <delay> ms behind the k-th typed line. Each ended process is started again and the day goes on.
// After the rig of seat h298 (outside/h298/rig/cell-oc.ts).
import type { ChildProcess } from "node:child_process";
import { appendFileSync, chmodSync, copyFileSync, existsSync, mkdirSync, readFileSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { Database } from "bun:sqlite";
import type { MockResponse } from "../../../packages/e2e-tests/src/mock-provider/server";
import { createIsolatedEnv, MOCK_MODEL_ID } from "../../../packages/e2e-tests/src/opencode-runner/spawn";
import { RustTestHarness } from "../../../packages/e2e-tests/src/rust-harness";
import { HermeticHostStack } from "../../../packages/e2e-tests/src/rust-runner/hermetic-host";
import { writeUserFile } from "../../../packages/e2e-tests/src/user-file";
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
const env = createIsolatedEnv();
const base = join(env.dataDir, "..");
const caseDir = join(base, "h322-case");
mkdirSync(caseDir);
writeFileSync(join(caseDir, "case.json"), JSON.stringify({ texts }));
const failPath = join(caseDir, "fail.txt");
writeFileSync(failPath, `${texts["b:1"]}\n`);
const toolDir = join(env.workdir, ".opencode", "tool");
mkdirSync(toolDir, { recursive: true });
// The permissions stand in the project's own file, so that a serve started again behind a kill asks nothing.
writeFileSync(join(env.workdir, ".opencode", "opencode.json"), JSON.stringify({ permission: { doom_loop: "allow", bash: "allow", external_directory: "allow" }, ...(armArg === "H" ? { compaction: { auto: true, prune: false } } : {}) }));
// A tool of OpenCode's takes no number here: each call answers with the next value of its set, by a counter in a file.
const toolSource = (set: string) => `import { existsSync, readFileSync, writeFileSync } from "node:fs";
const DIR = ${JSON.stringify(caseDir)};
export default {
    description: "Returns the next prepared value.",
    args: {},
    async execute() {
        const counter = DIR + "/next-${set}.txt";
        const n = existsSync(counter) ? Number(readFileSync(counter, "utf8")) + 1 : 1;
        writeFileSync(counter, String(n));
        return JSON.parse(readFileSync(DIR + "/case.json", "utf8")).texts["${set}:" + n] ?? "no value " + n;
    },
};
`;
writeFileSync(join(toolDir, "probe.ts"), toolSource("l"));
writeFileSync(join(toolDir, "plain.ts"), toolSource("u"));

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
const eidnaraConfig = () => ({
    memory: { enabled: true, auto_capture: true, auto_promote: true, auto_search: { enabled: false }, git_commit_indexing: { enabled: false } },
    history_summarizer: { model: "fixture/deterministic" },
    execute_threshold_percentage: 25,
    ...(ARM === "H" ? { compaction: { enabled: false } } : {}),
    protected_tags: 1,
    ...retention(),
});
const dumpPath = join(caseDir, "summarizer-dump.jsonl");
mkdirSync(outDir, { recursive: true });
interface Kill { kind: "D" | "P"; spec: string; act: string; atMs: number; note: string }
const report = {
    harness: "oc", tag, arm: ARM, window: WINDOW, kills: killsArg, commit: process.env.H322_COMMIT ?? "f06f3cc99", t0: "", notes: [] as string[], acts: [] as Array<{ act: string; ms: number; ok: boolean; at: number }>,
    killed: [] as Kill[], scans: [] as Scan[], summarizerAt: [] as Array<{ at: string; shown: Record<string, number> }>, requests: {} as Record<string, unknown>, summarizer: {} as Record<string, unknown>, failed: false,
};
const t0 = Date.now();
report.t0 = new Date(t0).toISOString();
const note = (text: string) => { report.notes.push(`[${Date.now() - t0} ms] ${text}`); };
let currentAct = "start";
const hostLogs = join(base, "host-logs");
mkdirSync(hostLogs);
const FULL = process.env.H322_FULL === "1";
const skip = (path: string) => path.startsWith(caseDir) || path.startsWith(toolDir) || path === failPath || path.startsWith(records) || (!FULL && /\/(node_modules|\.rustup|\.bun|\.npm|cache\/bun|harness-closures|node-compile-cache)\//.test(path));
/** The search of every byte below the cell's directory, and beside it what the daemon's summarizer has been shown so far. */
const scanNow = (at: string) => {
    const scan = scanner.scan(at, root, skip);
    report.scans.push(scan);
    report.summarizerAt.push({ at, shown: formsOf(existsSync(dumpPath) ? readFileSync(dumpPath, "utf8") : "", tag) });
    return scan;
};
const h = await RustTestHarness.createWithHost({ env, modelContextLimit: WINDOW, eidnaraConfig: eidnaraConfig(), openCodeConfigExtra: { permission: { doom_loop: "allow", bash: "allow", external_directory: "allow" } } }, (e) =>
    HermeticHostStack.start({ dataDir: e.dataDir, fixtureBin: wrapper, daemonConfig, daemonEnv: { EIDNARA_FIXTURE_SUMMARIZER_DUMP: dumpPath } }),
);
const stack = h.host;
// SAFETY: the rig reads the stack's child and calls its private start, which `restartHost` calls behind a kill of its own.
const inner = stack as unknown as { child: ChildProcess | null; startHost(): Promise<void>; logPath: string };
let lifetimes = 0;
function keepLog(): void {
    lifetimes += 1;
    if (existsSync(inner.logPath)) copyFileSync(inner.logPath, join(hostLogs, `direct-host.${lifetimes}.log`));
    writeFileSync(join(hostLogs, `stderr.${lifetimes}.log`), stack.hostLog());
}
const script: Array<(body: Record<string, unknown>) => MockResponse | null> = [];
let requestCount = 0;
let typed = 0;
let serveKilled = false;
let endedPid: number | undefined;
const isAlive = (pid: number) => { try { process.kill(pid, 0); return true; } catch { return false; } };
const pKills = kills.filter((kill) => /^[PTB]:/.test(kill)).map((kill) => kill.split(":"));
let tSpec: string | undefined;
/** Ends the daemon at once, as the rig's own instant says: T:req:<k> or T:ms:<k>:<delay>. The watcher starts it again. */
function killDaemon(spec: string): void {
    const child = inner.child;
    if (!child || child.exitCode !== null || child.signalCode !== null) return;
    tSpec = spec;
    child.kill("SIGKILL");
}
/** P ends the harness, T the daemon, B both at one instant. */
function fire(spec: string): void {
    if (!spec.startsWith("P:")) killDaemon(spec);
    if (!spec.startsWith("T:")) killServe(spec);
}
function killServe(spec: string): void {
    const pid = h.opencode.pid;
    if (pid === undefined || serveKilled) return;
    // H322_PSIGNAL names another signal for the server, to see what its own end by that signal leaves.
    const signal = (process.env.H322_PSIGNAL ?? "SIGKILL") as NodeJS.Signals;
    try { process.kill(pid, signal); } catch (error) { note(`kill of opencode serve: ${String(error).slice(0, 120)}`); return; }
    serveKilled = true;
    endedPid = pid;
    report.killed.push({ kind: "P", spec, act: currentAct, atMs: Date.now() - t0, note: `opencode serve ended with ${signal}` });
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
h.mock.addMatcher((body) => {
    requestCount += 1;
    const at = pKills.findIndex((kill) => kill[1] === "req" && Number(kill[2]) === requestCount);
    if (at >= 0) fire((pKills.splice(at, 1)[0] as string[]).join(":"));
    if (ARM === "H" && JSON.stringify(body).includes("anchored summary")) return harnessSummary(body as Record<string, unknown>);
    const next = script[0];
    const answer = next ? next(body as Record<string, unknown>) : null;
    if (answer) script.shift();
    return answer;
});
const QUIET = { input_tokens: 2_000, output_tokens: 20, cache_creation_input_tokens: 0, cache_read_input_tokens: 2_000 };
const hasTool = (body: Record<string, unknown>, name: string) => Array.isArray(body.tools) && body.tools.some((tool) => (tool as { name?: unknown })?.name === name);
let sessionId = "";
// SAFETY: the harness names a part of the client's methods; the rig calls fork of the same client.
const client = () => h.client as unknown as { session: Record<string, (options: unknown) => Promise<{ data?: unknown; error?: unknown }>> };

async function prompt(text: string): Promise<void> {
    typed += 1;
    const delayed = pKills.find((kill) => kill[1] === "ms" && Number(kill[2]) === typed);
    if (delayed) {
        pKills.splice(pKills.indexOf(delayed), 1);
        setTimeout(() => fire(delayed.join(":")), Number(delayed[3]));
    }
    await h.sendPrompt(sessionId, text, { timeoutMs: Number(process.env.H322_TIMEOUT ?? 60_000) });
    if (serveKilled) throw new Error("opencode serve was ended inside the turn");
    await Bun.sleep(100);
}

let dayOver = false;
let intentional = false;
let reviving: Promise<void> | null = null;
function lastCalls(): string {
    const starts = existsSync(join(records, "starts")) ? Number(readFileSync(join(records, "starts"), "utf8")) : 0;
    const path = join(records, `strace.${starts}.txt`);
    if (!existsSync(path)) return "no strace record";
    const lines = readFileSync(path, "utf8").trimEnd().split("\n");
    const short = (line: string) => line.replace(root, "").replace(/^(\d+) [\d:.]+ /, "$1 ").slice(0, 260);
    const at = lines.findLastIndex((line) => line.endsWith("= ?"));
    if (at < 0) return `no interrupted call in the record; last: ${short(lines.at(-1) ?? "")}`;
    const before = lines.slice(0, at).filter((line) => !/\+\+\+ (killed|exited)|--- SIG|<unfinished|resumed>/.test(line)).slice(-2);
    return `AT ${short(lines[at] as string)} || before: ${before.map(short).join(" | ")}`;
}
async function revive(): Promise<void> {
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

/** Behind an act that failed or a kill: the daemon up, and `opencode serve` running over its data directory. */
async function recover(): Promise<void> {
    script.length = 0;
    for (let i = 0; i < 200 && (reviving || inner.child === null); i += 1) await Bun.sleep(50);
    if (reviving) await reviving;
    if (!serveKilled) return;
    // A server that another signal than SIGKILL ends is given its time to end.
    for (let i = 0; i < 100 && endedPid !== undefined && isAlive(endedPid); i += 1) await Bun.sleep(50);
    const dead = report.killed.at(-1);
    if (dead?.kind === "P") { try { scanNow(`kill-${report.killed.length}:${dead.spec}@${dead.act}`); } catch (error) { note(`scan at the kill: ${String(error).slice(0, 200)}`); } }
    await h.restart({ eidnaraConfig: eidnaraConfig() });
    serveKilled = false;
    note("opencode serve was started again over its data directory");
}

async function turn(text: string, inputTokens = 2_000, answer = "ok"): Promise<void> {
    h.mock.setDefault({ text: answer, usage: { input_tokens: inputTokens, output_tokens: 20, cache_creation_input_tokens: 2_000 } });
    await prompt(text);
}

async function calls(line: string, name: string, inputs: Array<Record<string, unknown>>, idOf: (index: number) => string, answer: string): Promise<void> {
    let called = false;
    script.push((body) => {
        if (!hasTool(body, name)) return null;
        called = true;
        return { content: inputs.map((input, index) => ({ type: "tool_use", id: idOf(index), name, input })), stop_reason: "tool_use" as const, usage: QUIET };
    });
    h.mock.setDefault({ text: answer, usage: QUIET });
    try { await prompt(line); } finally { script.length = 0; }
    if (!called) throw new Error(`the tool ${name} was never published to the model`);
}

const words = (family: "l" | "u", form: string, numbers: number[]) => numbers.map((n) => mark(family, form, tag, n)).join(" ");
const range = (from: number, to: number) => Array.from({ length: to - from + 1 }, (_, k) => from + k);
let round = 0;
/** The probes from `from` to `to`: the tool answers by its counter, which the rig sets to the first of them. */
async function plant(from: number, to: number): Promise<void> {
    writeFileSync(join(caseDir, "next-l.txt"), String(from - 1));
    await calls(`Run probes ${from} to ${to}.`, "probe", range(from, to).map((n) => ({ n })), (k) => `toolu_h322_l${from + k}_${(round += 1)}`, `The probes answered: ${words("l", "a", range(from, to))}.`);
}
async function plain(): Promise<void> {
    writeFileSync(join(caseDir, "next-u.txt"), "0");
    await calls("Run the plain tool.", "plain", range(1, NU).map((n) => ({ n })), (k) => `toolu_h322_u${k + 1}_${(round += 1)}`, `The plain tool answered: ${words("u", "a", range(1, NU))}.`);
}
const failBash = () => calls("Run the failing command.", "bash", [{ command: `cat ${failPath}; exit 3`, description: "Prints a line and fails" }], () => `toolu_h322_b1_${(round += 1)}`, "The command failed.");
const lastMain = () => JSON.stringify(h.mainRequests().at(-1)?.body.messages ?? []);

async function fold(label: string): Promise<void> {
    for (let i = 1; i <= 10; i += 1) await turn(`${label} turn ${i}: ${h.ballast(2_500)}`, (WINDOW / 10) * i);
    await turn(`A turn behind the ${label}.`);
    await Bun.sleep(800);
    const last = lastMain();
    note(`${label}: the request behind it holds <session-history>: ${last.includes("<session-history>")}; this cell's words in that request by form: ${JSON.stringify(formsOf(last, tag))}`);
}

async function compact(): Promise<void> {
    // OpenCode's own summary, by a model that repeats every made-up word that it is shown.
    script.push((body) => {
        const text = JSON.stringify(body);
        if (!text.includes("anchored summary")) return null;
        note(`compact: OpenCode's summary request showed its model these words by form: ${JSON.stringify(formsOf(text, tag))}`);
        const shown = [...new Set([...text.matchAll(/h322[lubx][a-z][a-z0-9]{6}\d\dq/g)].map((hit) => hit[0]).filter((word) => word.slice(6, 12) === tag))];
        return { text: `Summary of the session. The words seen: ${shown.join(" ")}.`, usage: QUIET };
    });
    h.mock.setDefault({ text: "ok", usage: QUIET });
    const done = await fetch(`${h.opencode.url}/session/${sessionId}/summarize`, { method: "POST", headers: { "content-type": "application/json" }, body: JSON.stringify({ providerID: "mock-anthropic", modelID: MOCK_MODEL_ID }) });
    note(`compact: summarize answered status ${done.status}; the summary request was seen: ${script.length === 0}`);
    script.length = 0;
    await turn("A turn behind the compaction.");
}

async function relist(next: List, label: string): Promise<void> {
    list = next;
    Object.assign(daemonConfig, retention());
    writeUserFile(join(env.dataDir, "fixture-config", "eidnara", "eidnara.jsonc"), JSON.stringify(daemonConfig));
    await h.restart({ eidnaraConfig: eidnaraConfig() });
    await turn(`A turn behind the list change (${label}).`);
}

async function restartBoth(): Promise<void> {
    intentional = true;
    try {
        keepLog();
        await stack.restartHost();
    } finally {
        intentional = false;
    }
    await h.restart({ eidnaraConfig: eidnaraConfig() });
    await turn("A turn behind the restart.");
}

/** The obvious faults, planted by the rig where a fault would put them: a line in each log, and a row made and deleted. */
function plantFaults(): void {
    const line = `planted by the rig: a log line that prints a result: ${mark("x", "p", tag, 1)} and split ${mark("x", "s", tag, 1)}\n${mark("x", "t", tag, 1)} and ${JSON.stringify({ v: mark("x", "j", tag, 1) })}\n`;
    appendFileSync(h.logPath, line);
    writeFileSync(join(hostLogs, "planted.log"), line);
    for (const [name, mode] of [["planted-free-page.sqlite", "DELETE"], ["planted-wal.sqlite", "WAL"]] as const) {
        const db = new Database(join(env.dataDir, name));
        db.exec(`PRAGMA journal_mode=${mode}; PRAGMA secure_delete=OFF; CREATE TABLE t (id INTEGER PRIMARY KEY, body TEXT);`);
        db.query("INSERT INTO t (body) VALUES (?)").run(`a row that is deleted again: ${mark("x", "m", tag, 1)} ${"filler ".repeat(40)}`);
        db.query("INSERT INTO t (body) VALUES (?)").run("a row that stays");
        db.exec("DELETE FROM t WHERE id = 1;");
        if (mode === "WAL") db.exec("PRAGMA wal_checkpoint(PASSIVE);");
        db.close();
    }
}

const fKills = kills.filter((kill) => kill.startsWith("F:")).map((kill) => kill.slice(2));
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
            killDaemon(`F:${act}:${live ? "summarizer" : "other"}`);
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
        await turn(`await turn ${i}: ${h.ballast(2_500)}`, WINDOW);
        const carried = formsOf(lastMain(), tag).lp ?? 0;
        if (carried === 0) {
            note(`await-fold: the request of turn ${i} carries no listed result: folded again ${Date.now() - from} ms behind the act's start${killedAt === undefined ? "" : `, ${Date.now() - t0 - killedAt} ms behind the kill`}`);
            return;
        }
        if (i === 1 || i % 10 === 0) note(`await-fold: turn ${i} still carries ${carried} listed results, ${Date.now() - from} ms in`);
        await Bun.sleep(2_000);
    }
    note(`await-fold: no fold within ${limit} ms${killedAt === undefined ? "" : ` (${Date.now() - t0 - killedAt} ms behind the kill)`}; the request still carries a listed result`);
}
interface Row { info?: { id?: string; role?: string }; parts?: Array<{ type?: string; text?: string }> }
/** An undo in OpenCode to the typed line that asked for the probes 5 to 8, and another line in its place (H322_STEPBACK=1): the session no longer holds what Eidnara has folded. */
async function stepBack(): Promise<void> {
    const rows = (await h.listMessages(sessionId)) as Row[];
    const row = rows.find((item) => item.info?.role === "user" && (item.parts ?? []).some((part) => part.type === "text" && (part.text ?? "").includes("Run probes 5 to 8.")));
    if (!row?.info?.id) throw new Error("no message of the line for the probes 5 to 8");
    await h.revertMessage(sessionId, row.info.id);
    note(`step-back: undo to the line of the probes 5 to 8 (${rows.length} messages before it, ${((await h.listMessages(sessionId)) as Row[]).length} listed behind it), and another line in its place`);
    await turn("Another way from here, an edit of the earlier line.");
}
const day: Array<[string, () => Promise<void>]> = [
    ["plant-1", () => plant(1, 4)],
    ["plant-2", () => plant(5, 8)],
    ["plain", plain],
    ["fail-bash", failBash],
    ["quiet", () => turn("A plain turn behind the results.")],
    ["scan-planted", async () => { await Bun.sleep(1_000); scanNow("planted"); }],
    ["fold", () => fold("fold")],
    ...(process.env.H322_ACTS?.includes("await-fold") ? [["await-fold", awaitFold] as [string, () => Promise<void>]] : []),
    ["quote", () => turn("Quote what the probes said.", 2_000, `The probes said: ${words("l", "q", [1, 2, 3])}.`)],
    ["memory", () => calls("Store a memory about the probes.", "eidnara_memory", [{ action: "create", content: `Probe memo: ${words("l", "m", [1, 2, 3])}.`, category: "PROJECT_RULES" }], () => `toolu_h322_m1_${(round += 1)}`, "Stored.")],
    ["search", () => calls("Search for what the probes said.", "eidnara_search", [{ query: `${words("l", "k", [1, 2])} probe memo` }], () => `toolu_h322_k1_${(round += 1)}`, "Searched.")],
    ...(process.env.H322_STEPBACK === "1" ? [["step-back", stepBack] as [string, () => Promise<void>]] : []),
    ["restart", restartBoth],
    ["fork", async () => {
        const done = await client().session.fork({ path: { id: sessionId }, body: {} });
        const child = (done.data as { id?: string } | undefined)?.id;
        if (!child) throw new Error(`fork: ${JSON.stringify(done.error ?? done).slice(0, 300)}`);
        note(`fork: the child session is another: ${child !== sessionId}`);
        sessionId = child;
        await turn("A turn in the fork.");
    }],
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
    plantFaults();
    sessionId = await h.createSession();
    for (const [name, act] of day) {
        if (only && !only.includes(name)) continue;
        currentAct = name;
        if (fKills.includes(name)) await holdAndKill(name).catch((error) => note(`hold in ${name}: ${String(error).slice(0, 200)}`));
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
    const bodies = h.mock.requests().map((request) => request.body as Record<string, unknown>);
    const perRequest = bodies.map((body) => formsOf(JSON.stringify(body), tag));
    const span = (form: string) => { const at = perRequest.map((forms, index) => ((forms[form] ?? 0) > 0 ? index : -1)).filter((index) => index >= 0); return at.length === 0 ? null : { first: at[0], last: at.at(-1), requests: at.length }; };
    report.requests = { count: bodies.length, all: formsOf(bodies.map((body) => JSON.stringify(body)).join("\n"), tag), last: perRequest.at(-1) ?? {}, spans: Object.fromEntries(["lp", "ls", "lt", "lj", "le", "la", "lq", "lm", "lk", "up", "bp"].map((form) => [form, span(form)])) };
    // Eidnara's own block of summaries in each request: what it held of the cell's words, and in how many requests it held a listed-only form.
    const historyOf = (body: Record<string, unknown>) => { const text = `${JSON.stringify(body.messages ?? [])}${JSON.stringify(body.system ?? "")}`; const at = text.indexOf("<session-history>"); const end = text.lastIndexOf("</session-history>"); return at < 0 ? "" : text.slice(at, end < 0 ? undefined : end); };
    const histories = bodies.map(historyOf);
    const listedOnly = (text: string) => { const forms = formsOf(text, tag); return ["lp", "ls", "lt", "lj", "le", "ld"].some((form) => (forms[form] ?? 0) > 0); };
    (report.requests as Record<string, unknown>).history = { requestsWithBlock: histories.filter((text) => text.length > 0).length, longestChars: Math.max(0, ...histories.map((text) => text.length)), all: formsOf(histories.join("\n"), tag), requestsWithListedOnly: histories.filter(listedOnly).length };
    const dump = existsSync(dumpPath) ? readFileSync(dumpPath, "utf8") : "";
    report.summarizer = { requests: dump.split("\n").filter((line) => line.length > 0).length, shown: formsOf(dump, tag) };
    if (process.env.H322_DUMP === "1") writeFileSync(join(outDir, `oc-${tag}.requests.jsonl`), bodies.map((body) => JSON.stringify(body)).join("\n"));
    const logs = `${stack.hostLog()}\n${h.diagnosticLog()}`;
    note(`log lines on transient: ${[...new Set(logs.split("\n").filter((line) => /transient|left out/i.test(line)).map((line) => line.replace(/^\S+ /, "").slice(0, 200)))].slice(0, 6).join(" | ")}`);
} catch (error) {
    note(`run failed: ${String((error as Error)?.stack ?? error).slice(0, 2000)}`);
    report.failed = true;
} finally {
    dayOver = true;
    intentional = true;
    mkdirSync(outDir, { recursive: true });
    writeFileSync(join(outDir, `oc-${ARM}-${tag}.json`), JSON.stringify(report, null, 1));
    if (process.env.H322_KEEP === "1") {
        const { spawnSync } = await import("node:child_process");
        spawnSync("cp", ["-a", base, join(root, "kept")]);
    }
    await h.dispose().catch((error) => console.error(`dispose: ${error}`));
}
console.log(`done oc ${ARM} ${tag} ${killsArg}: ${report.failed ? "FAILED" : "ok"}; acts failed: ${report.acts.filter((act) => !act.ok).map((act) => act.act).join(" ") || "none"}; kills: ${report.killed.length}`);
process.exit(0);
