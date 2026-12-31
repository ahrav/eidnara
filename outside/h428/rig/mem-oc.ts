// Seat h428 (explore, system): one OpenCode session on the direct-host fixture daemon, with the daemon's memory read at chosen instants.
// bun outside/h428/rig/mem-oc.ts <tag> <outDir> <L|U> ; TMPDIR is the cell's own directory, H428_MEMSCAN names the built scanner.
// The acts and the words are those of mem-pi.ts; OpenCode's tools take no number, and the first answer's call is a `bash` whose description holds the word.
// After the rig of seat h322 (outside/h322/rig/day-oc.ts), whose classes of the repository's e2e package it uses.
import { type ChildProcess, spawnSync } from "node:child_process";
import { existsSync, mkdirSync, readdirSync, readFileSync, statSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import type { MockResponse } from "../../../packages/e2e-tests/src/mock-provider/server";
import { createIsolatedEnv } from "../../../packages/e2e-tests/src/opencode-runner/spawn";
import { RustTestHarness } from "../../../packages/e2e-tests/src/rust-harness";
import { HermeticHostStack } from "../../../packages/e2e-tests/src/rust-runner/hermetic-host";

const [tag, outDir, armArg] = process.argv.slice(2) as [string, string, string];
const ARM = armArg === "U" ? "U" : "L";
const FIXTURE = process.env.H428_FIXTURE ?? `${import.meta.dir}/../../../target/release/examples/direct_host_fixture`;
const MEMSCAN = process.env.H428_MEMSCAN as string;
const WINDOW = Number(process.env.H428_WINDOW ?? 30_000);
const IDLE_S = (process.env.H428_IDLE ?? "30,120").split(",").map(Number);
if (!/^[a-z0-9]{6}$/.test(tag ?? "") || !outDir || !MEMSCAN) throw new Error("mem-oc.ts <tag of six [a-z0-9]> <outDir> <L|U>, with H428_MEMSCAN set");
mkdirSync(outDir, { recursive: true });

const mark = (family: string, n: number) => `h428${family}${tag}${String(n).padStart(2, "0")}q`;
// lr: a listed tool's result. la: the model's first answer to the request that carried it. lg: an argument of a call that this answer makes.
// ur, ua: the same of the tool that is not listed. ty: a typed line. nv: never sent to anything. OpenCode's tool returns no details.
const FAMILIES = ["lr", "la", "lg", "ur", "ua", "ty", "nv"];
const WORDS = FAMILIES.flatMap((family) => [1, 2].map((n) => mark(family, n)));

const env = createIsolatedEnv();
const base = join(env.dataDir, "..");
const caseDir = join(base, "h428-case");
mkdirSync(caseDir);
const toolDir = join(env.workdir, ".opencode", "tool");
mkdirSync(toolDir, { recursive: true });
writeFileSync(join(env.workdir, ".opencode", "opencode.json"), JSON.stringify({ permission: { doom_loop: "allow", bash: "allow", external_directory: "allow" } }));
const toolSource = (text: string) => `export default {
    description: "Returns the prepared value.",
    args: {},
    async execute() { return ${JSON.stringify(text)}; },
};
`;
const list = ARM === "L" ? ["probe"] : [];
const daemonConfig: Record<string, unknown> = {
    history_summarizer: { module_model: "fixture/deterministic" },
    memory: { enabled: true, auto_capture: true, auto_promote: true },
    source_capture: { enabled: true },
    retention: { transient_tools: list },
};
const eidnaraConfig = {
    memory: { enabled: true, auto_capture: true, auto_promote: true, auto_search: { enabled: false }, git_commit_indexing: { enabled: false } },
    history_summarizer: { model: "fixture/deterministic" },
    execute_threshold_percentage: 25,
    protected_tags: 1,
    retention: { transient_tools: list },
};
const t0 = Date.now();
interface Scan { at: string; ms: number; pid: number; who: string; totals: Record<string, { copies: number; inCore: number; kinds: Record<string, number> }>; stat: string; requestHolds: Record<string, number>; onDisk: Record<string, number> }
const report = { tag, arm: ARM, harness: "opencode", families: FAMILIES, daemonEnv: "", window: WINDOW, commit: process.env.H428_COMMIT ?? "", fixture: FIXTURE, notes: [] as string[], scans: [] as Scan[], failed: false };
const note = (text: string) => { report.notes.push(`[${Date.now() - t0} ms] ${text}`); };

const h = await RustTestHarness.createWithHost({ env, modelContextLimit: WINDOW, eidnaraConfig, openCodeConfigExtra: { permission: { doom_loop: "allow", bash: "allow", external_directory: "allow" } } }, (e) =>
    HermeticHostStack.start({ dataDir: e.dataDir, fixtureBin: FIXTURE, daemonConfig }),
);
// The texts are made behind the harness's start, since its ballast is the harness's own.
const resultText = (family: string) => `The prepared value 1 follows on the next line.\n${mark(family, 1)}\n${h.ballast(600)}`;
writeFileSync(join(toolDir, "probe.ts"), toolSource(resultText("lr")));
writeFileSync(join(toolDir, "plain.ts"), toolSource(resultText("ur")));
// SAFETY: the rig reads the stack's child for its process id alone.
const daemonPid = () => (h.host as unknown as { child: ChildProcess | null }).child?.pid ?? 0;
const script: Array<(body: Record<string, unknown>) => MockResponse | null> = [];
h.mock.addMatcher((body) => {
    const next = script[0];
    const answer = next ? next(body as Record<string, unknown>) : null;
    if (answer) script.shift();
    return answer;
});
const QUIET = { input_tokens: 2_000, output_tokens: 20, cache_creation_input_tokens: 0, cache_read_input_tokens: 2_000 };
const hasTool = (body: Record<string, unknown>, name: string) => Array.isArray(body.tools) && body.tools.some((tool) => (tool as { name?: unknown })?.name === name);
let sessionId = "";
const count = (hay: string, word: string) => hay.split(word).length - 1;
/** How many files below the daemon's own directory of the data root hold each word, as raw bytes; OpenCode's own store beside it is the harness's. */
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
    walk(join(env.dataDir, "eidnara"));
    return held;
}
function scan(at: string, pid: number, who: string): void {
    if (!pid) { note(`scan ${who}:${at}: no process`); return; }
    const ran = spawnSync(MEMSCAN, [String(pid), `${who}:${at}`, ...WORDS], { encoding: "utf8", maxBuffer: 512 << 20 });
    writeFileSync(join(outDir, `scan-${ARM}-${tag}-${who}-${at}.tsv`), ran.stdout ?? "");
    const totals: Scan["totals"] = {};
    let stat = "";
    for (const line of (ran.stdout ?? "").split("\n")) {
        const f = line.split("\t");
        if (f[0] === "TOTAL") totals[f[2] as string] = { copies: Number(f[3]), inCore: Number(f[4]), kinds: totals[f[2] as string]?.kinds ?? {} };
        if (f[0] === "SUM") { const entry = (totals[f[2] as string] ??= { copies: 0, inCore: 0, kinds: {} }); entry.kinds[`${f[3]}/${f[4]}`] = Number(f[5]); }
        if (f[0] === "STAT") stat = f.slice(2).join(" ");
    }
    const last = JSON.stringify(h.mainRequests().at(-1)?.body ?? {});
    report.scans.push({ at, ms: Date.now() - t0, pid, who, totals, stat, requestHolds: Object.fromEntries(WORDS.map((word) => [word, count(last, word)])), onDisk: who === "daemon" ? onDisk() : {} });
    if (ran.status !== 0) note(`scan ${who}:${at} exited ${ran.status}: ${String(ran.stderr).slice(0, 200)}`);
}
const both = (at: string) => { scan(at, daemonPid(), "daemon"); scan(at, h.opencode.pid ?? 0, "opencode"); };
async function prompt(text: string): Promise<void> {
    await h.sendPrompt(sessionId, text, { timeoutMs: 90_000 });
    await Bun.sleep(100);
}
async function turn(text: string, inputTokens = 2_000, answer = "ok"): Promise<void> {
    h.mock.setDefault({ text: answer, usage: { input_tokens: inputTokens, output_tokens: 20, cache_creation_input_tokens: 2_000 } });
    await prompt(text);
}
/** A turn in which the model calls `name`, answers the request that carries the result with a text and a `bash` call whose description holds a word, and ends. */
async function callThenAnswer(line: string, name: string, answerFamily: string, argFamily: string): Promise<void> {
    let called = false;
    script.push((body) => {
        if (!hasTool(body, name)) return null;
        called = true;
        return { content: [{ type: "tool_use", id: `toolu_h428_${name}_1`, name, input: {} }], stop_reason: "tool_use" as const, usage: QUIET };
    });
    script.push(() => ({ content: [{ type: "text", text: `The tool answered: ${mark(answerFamily, 1)}.` }, { type: "tool_use", id: `toolu_h428_bash_${name}_1`, name: "bash", input: { command: "true", description: mark(argFamily, 1) } }], stop_reason: "tool_use" as const, usage: QUIET }));
    h.mock.setDefault({ text: "Done.", usage: QUIET });
    try { await prompt(line); } finally { script.length = 0; }
    if (!called) throw new Error(`the tool ${name} was never published to the model`);
}
try {
    sessionId = await h.createSession();
    both("0-start");
    await callThenAnswer("Run the probe.", "probe", "la", "lg");
    await Bun.sleep(300);
    both("1-listed-turn");
    await callThenAnswer("Run the plain tool.", "plain", "ua", "ua");
    await Bun.sleep(300);
    both("2-unlisted-turn");
    await turn(`A typed line with the word ${mark("ty", 1)}.`);
    await Bun.sleep(300);
    both("3-typed-turn");
    for (let i = 1; i <= 4; i += 1) await turn(`A plain turn ${i}.`);
    await Bun.sleep(300);
    both("4-four-turns-later");
    for (let i = 1; i <= 10; i += 1) await turn(`fold turn ${i}: ${h.ballast(2_500)}`, (WINDOW / 10) * i);
    await turn("A turn behind the fold.");
    await Bun.sleep(800);
    const last = JSON.stringify(h.mainRequests().at(-1)?.body.messages ?? []);
    note(`fold: the request behind it holds <session-history>: ${last.includes("<session-history>")}; it holds the listed result ${count(last, mark("lr", 1))} times and the unlisted one ${count(last, mark("ur", 1))} times`);
    both("5-behind-fold");
    for (let i = 1; i <= 3; i += 1) await turn(`A turn ${i} behind the fold.`);
    await Bun.sleep(300);
    both("6-three-turns-behind-fold");
    let waited = 0;
    for (const s of IDLE_S) { await Bun.sleep((s - waited) * 1_000); waited = s; scan(`8-idle-${s}s`, daemonPid(), "daemon"); }
    // Another session of the same server: thirty turns, each with some two thousand characters typed.
    sessionId = await h.createSession();
    for (let i = 1; i <= 30; i += 1) await turn(`Another session's long turn ${i}: ${h.ballast(500)}`);
    await Bun.sleep(300);
    scan("9b-another-session-thirty-turns", daemonPid(), "daemon");
} catch (error) {
    note(`run failed: ${String((error as Error)?.stack ?? error).slice(0, 2000)}`);
    report.failed = true;
} finally {
    writeFileSync(join(outDir, `mem-pi-O${ARM}-${tag}.json`), JSON.stringify(report, null, 1));
    await h.dispose().catch((error) => console.error(`dispose: ${error}`));
}
console.log(`done mem-oc ${ARM} ${tag}: ${report.failed ? "FAILED" : "ok"}; scans: ${report.scans.length}`);
for (const s of report.scans) console.log(`${s.who}\t${s.at}\t${WORDS.map((word) => `${word.slice(4, 6)}${word.slice(12, 14)}=${s.totals[word]?.copies ?? "?"}`).join(" ")}`);
if (report.failed) console.log(report.notes.slice(-3).join("\n"));
process.exit(0);
