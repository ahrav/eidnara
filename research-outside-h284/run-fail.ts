// h284 rig: a failed command in Pi. `bash` is listed; the model runs a command that prints a made-up line and fails. The daemon writes failed-command facts for Pi where four consents permit.
// bun run-fail.ts <L|U> <outdir> <salt>; TMPDIR is the run's own directory.
import { mkdirSync, rmSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { ballastProse } from "../packages/e2e-tests/src/ballast";
import { PiTestHarness } from "../packages/e2e-tests/src/pi-harness";
import { awaitStore } from "../packages/e2e-tests/src/pi-runner/rust-fixture";
import { createPiIsolatedEnv, PI_CLI } from "../packages/e2e-tests/src/pi-runner/spawn";
import { HermeticHostStack } from "../packages/e2e-tests/src/rust-runner/hermetic-host";
import { publishedToolName } from "../packages/e2e-tests/src/scripted-tool-call";
import { type Arm, makeSpec, needlesOf, newRun, sizesOf, TAIL } from "./lib";
import { phaseScan, requestHits, type Report, snip } from "./phase";

const [arm, outDir, salt] = process.argv.slice(2) as [Arm, string, string];
const FIXTURE = process.env.H284_FIXTURE ?? `${import.meta.dir}/../target/release/examples/direct_host_fixture`;
const run = newRun("pi", arm, "09split", `fail${salt}`);
const spec = makeSpec(run);
const needles = needlesOf(run, spec);
const retention = arm === "L" ? { retention: { transient_tools: ["bash"] } } : {};
const daemonConfig = { history_summarizer: { module_model: "fixture/deterministic" }, memory: { enabled: true, auto_capture: true, auto_promote: true }, source_capture: { enabled: true }, ...retention };
const report: Report = { run, sizes: sizesOf(spec), commit: process.env.H284_COMMIT ?? "467b11a0b", phases: {}, requests: [], notes: [`a failed command of the model; listed tool: ${arm === "L" ? "bash" : "none"}; marker b stands in what the command printed before it failed`] };
const roots = [process.env.TMPDIR as string];
const usage = { input_tokens: 2_000, output_tokens: 20, cache_creation_input_tokens: 0, cache_read_input_tokens: 2_000 };
let seen = 0;

const env = createPiIsolatedEnv();
const base = env.baseDir;
const caseDir = join(base, "probe-case");
mkdirSync(caseDir);
writeFileSync(join(caseDir, "by-person.txt"), `a made-up line that the person printed: ${run.T}a${TAIL} ${run.W}\n`);
writeFileSync(join(caseDir, "by-model.txt"), `a made-up line that the model printed: ${run.T}b${TAIL}\n`);
const dataDir = join(base, "host");
mkdirSync(dataDir);
const stack = await HermeticHostStack.start({ dataDir, fixtureBin: FIXTURE, daemonConfig });
let pi: PiTestHarness | undefined;
const skip = (path: string) => path.startsWith(caseDir);
try {
    await awaitStore(stack, env.workdir);
    pi = await PiTestHarness.create({
        env,
        modelContextLimit: 30_000,
        command: PI_CLI ?? undefined,
        piSettingsExtra: { compaction: { enabled: false } },
        eidnaraConfig: { memory: { enabled: true, auto_capture: true, auto_promote: true, auto_search: { enabled: false }, git_commit_indexing: { enabled: false } }, history_summarizer: { model: "fixture/deterministic" }, execute_threshold_percentage: 25, protected_tags: 1, host: { connection_file: stack.connectionFile }, ...retention },
    });
    const h = pi;
    const keep = (phase: string) => {
        for (const request of h.mock.requests()) report.requests.push({ n: (seen += 1), phase, ...requestHits(request.body, needles) });
    };
    const turn = async (prompt: string, inputTokens: number) => {
        h.mock.setDefault({ text: "ok", usage: { input_tokens: inputTokens, output_tokens: 20, cache_creation_input_tokens: 2_000 } });
        await h.sendPrompt(prompt, { timeoutMs: 120_000 });
        await Bun.sleep(200);
    };
    await turn("A first plain turn.", 2_000);
    h.mock.reset();
    let called = false;
    h.mock.addMatcher((body) => {
        if (called || !publishedToolName(body, "bash")) return null;
        called = true;
        return { content: [{ type: "tool_use", id: "toolu_h284_bash", name: "bash", input: { command: `cat ${join(caseDir, "by-model.txt")} >&2; exit 3` } }], stop_reason: "tool_use" as const, usage };
    });
    h.mock.setDefault({ text: "ok", usage });
    await h.sendPrompt("Print the second file with bash.", { timeoutMs: 120_000 });
    keep("A-result");
    h.mock.reset();
    await turn("A plain turn behind both.", 2_000);
    keep("A-next-turn");
    await stack.settledSourceCapture(20_000).catch(() => undefined);
    report.phases.A = phaseScan(base, roots, needles, sizesOf(spec), skip);
    h.mock.reset();
    for (let i = 1; i <= 10; i += 1) await turn(`fold turn ${i}: ${ballastProse(2_500)}`, 3_000 * i);
    await turn("A turn behind the fold.", 2_000);
    await Bun.sleep(1_500);
    keep("B-fold");
    report.phases.C = phaseScan(base, roots, needles, sizesOf(spec), skip);
    report.notes.push(`log lines on transient: ${[...new Set(stack.hostLog().split("\n").filter((line) => /transient|left out/i.test(line)).map((line) => snip(line.replace(/^\S+ /, ""), 200)))].slice(0, 8).join(" | ")}`);
} catch (error) {
    report.notes.push(`run failed: ${String((error as Error)?.stack ?? error).slice(0, 1500)}`);
} finally {
    mkdirSync(outDir, { recursive: true });
    writeFileSync(join(outDir, `fail-pi-${arm}.json`), JSON.stringify(report, null, 1));
    await pi?.dispose().catch(() => undefined);
    await stack.stop().catch(() => undefined);
    rmSync(base, { recursive: true, force: true });
}
console.log(`done fail pi ${arm}`);
process.exit(0);
