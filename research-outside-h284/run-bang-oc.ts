// h284 rig: the person's own command in OpenCode (`!`, POST /session/:id/shell), with `bash` listed.
// bun run-bang-oc.ts <L|U> <outdir> <salt>; TMPDIR is the run's own directory.
import { mkdirSync, rmSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { createIsolatedEnv } from "../packages/e2e-tests/src/opencode-runner/spawn";
import { RustTestHarness } from "../packages/e2e-tests/src/rust-harness";
import { HermeticHostStack } from "../packages/e2e-tests/src/rust-runner/hermetic-host";
import { type Arm, makeSpec, needlesOf, newRun, sizesOf, TAIL } from "./lib";
import { phaseScan, requestHits, type Report, snip } from "./phase";

const [arm, outDir, salt] = process.argv.slice(2) as [Arm, string, string];
const FIXTURE = process.env.H284_FIXTURE ?? `${import.meta.dir}/../target/release/examples/direct_host_fixture`;
const run = newRun("oc", arm, "09split", `bang${salt}`);
const spec = makeSpec(run);
const needles = needlesOf(run, spec);
const retention = arm === "L" ? { retention: { transient_tools: ["bash"] } } : {};
const daemonConfig = { history_summarizer: { module_model: "fixture/deterministic" }, memory: { auto_capture: false }, source_capture: { enabled: true }, ...retention };
const eidnaraConfig = { history_summarizer: { model: "fixture/deterministic" }, execute_threshold_percentage: 25, protected_tags: 1, ...retention };
const report: Report = { run, sizes: sizesOf(spec), commit: process.env.H284_COMMIT ?? "467b11a0b", phases: {}, requests: [], notes: [`the person's own command in OpenCode; listed tool: ${arm === "L" ? "bash" : "none"}; marker a by the person's command`] };
const roots = [process.env.TMPDIR as string];
let seen = 0;

const env = createIsolatedEnv();
const base = join(env.dataDir, "..");
const caseDir = join(base, "probe-case");
mkdirSync(caseDir);
writeFileSync(join(caseDir, "by-person.txt"), `a made-up line that the person printed: ${run.T}a${TAIL} ${run.W}\n`);
const h = await RustTestHarness.createWithHost({ env, modelContextLimit: 30_000, eidnaraConfig }, (e) => HermeticHostStack.start({ dataDir: e.dataDir, fixtureBin: FIXTURE, daemonConfig }));
const skip = (path: string) => path.startsWith(caseDir);
const keep = (phase: string) => {
    for (const request of h.mock.requests()) report.requests.push({ n: (seen += 1), phase, ...requestHits(request.body, needles) });
};
try {
    const sessionId = await h.createSession();
    const turn = async (prompt: string, inputTokens: number) => {
        h.mock.setDefault({ text: "ok", usage: { input_tokens: inputTokens, output_tokens: 20, cache_creation_input_tokens: 2_000 } });
        await h.sendPrompt(sessionId, prompt);
        await Bun.sleep(200);
    };
    await turn("A first plain turn.", 2_000);
    const ran = await fetch(`${h.opencode.url}/session/${sessionId}/shell`, {
        method: "POST",
        headers: { "content-type": "application/json" },
        body: JSON.stringify({ agent: "build", command: `cat ${join(caseDir, "by-person.txt")}` }),
    });
    report.notes.push(`the person's command answered ${ran.status}: ${snip(await ran.text(), 500)}`);
    h.resetMock();
    await turn("A plain turn behind it.", 2_000);
    keep("A-result");
    await h.host.settledSourceCapture(20_000).catch(() => undefined);
    report.phases.A = phaseScan(base, roots, needles, sizesOf(spec), skip);
    h.resetMock();
    for (let i = 1; i <= 10; i += 1) await turn(`fold turn ${i}: ${h.ballast(2_500)}`, 3_000 * i);
    await turn("A turn behind the fold.", 2_000);
    await Bun.sleep(1_500);
    keep("B-fold");
    report.phases.C = phaseScan(base, roots, needles, sizesOf(spec), skip);
    report.notes.push(`log lines on transient: ${[...new Set(h.host.hostLog().split("\n").filter((line) => /transient|left out/i.test(line)).map((line) => snip(line.replace(/^\S+ /, ""), 200)))].slice(0, 8).join(" | ")}`);
} catch (error) {
    report.notes.push(`run failed: ${String((error as Error)?.stack ?? error).slice(0, 1500)}`);
} finally {
    mkdirSync(outDir, { recursive: true });
    writeFileSync(join(outDir, `bang-oc-${arm}.json`), JSON.stringify(report, null, 1));
    await h.dispose().catch(() => undefined);
    rmSync(base, { recursive: true, force: true });
}
console.log(`done bang oc ${arm}`);
process.exit(0);
