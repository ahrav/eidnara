// h284 rig: one Pi run. bun run-pi.ts <kind> <L|U> <outdir> <salt>; TMPDIR is the run's own directory.
import { mkdirSync, rmSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { ballastProse } from "../packages/e2e-tests/src/ballast";
import { PiTestHarness } from "../packages/e2e-tests/src/pi-harness";
import { awaitStore } from "../packages/e2e-tests/src/pi-runner/rust-fixture";
import { createPiIsolatedEnv, PI_CLI } from "../packages/e2e-tests/src/pi-runner/spawn";
import { HermeticHostStack } from "../packages/e2e-tests/src/rust-runner/hermetic-host";
import { findToolResultText, publishedToolName } from "../packages/e2e-tests/src/scripted-tool-call";
import { type Arm, type Kind, makeSpec, needlesOf, newRun, sizesOf } from "./lib";
import { phaseScan, requestHits, type Report, snip } from "./phase";

const [kind, arm, outDir, salt] = process.argv.slice(2) as [Kind, Arm, string, string];
const FIXTURE = process.env.H284_FIXTURE ?? `${import.meta.dir}/../target/release/examples/direct_host_fixture`;
const run = newRun("pi", arm, kind, salt);
const spec = makeSpec(run);
const needles = needlesOf(run, spec);
const env = createPiIsolatedEnv();
const base = env.baseDir;
const caseDir = join(base, "probe-case");
mkdirSync(caseDir);
writeFileSync(join(caseDir, "case.json"), JSON.stringify(spec));
const extDir = join(base, "probe-ext");
mkdirSync(extDir);
writeFileSync(join(extDir, "package.json"), JSON.stringify({ name: "probe-ext", type: "module", pi: { extensions: ["./index.js"] } }));
const toolFile = join(extDir, "index.js");
writeFileSync(
    toolFile,
    `import { readFileSync } from "node:fs";
export default function (pi) {
    pi.registerTool({
        name: "probe",
        label: "Probe",
        description: "Returns the prepared probe result.",
        parameters: { type: "object", properties: {} },
        async execute() {
            const spec = JSON.parse(readFileSync(${JSON.stringify(join(caseDir, "case.json"))}, "utf8"));
            if (spec.error) throw new Error(spec.error);
            return { content: spec.parts, details: spec.details ?? {}, ...(process.env.H284_STRUCTURED === "1" && spec.details ? { structuredContent: spec.details } : {}) };
        },
    });
}
`,
);
const retention = arm === "L" ? { retention: { transient_tools: ["probe"] } } : {};
const report: Report = { run, sizes: sizesOf(spec), commit: process.env.H284_COMMIT ?? "467b11a0b", phases: {}, requests: [], notes: [] };
const dataDir = join(base, "host");
mkdirSync(dataDir);
const stack = await HermeticHostStack.start({
    dataDir,
    fixtureBin: FIXTURE,
    daemonConfig: { history_summarizer: { module_model: "fixture/deterministic" }, memory: { auto_capture: false }, source_capture: { enabled: true }, ...retention },
});
let pi: PiTestHarness | undefined;
const skip = (path: string) => path.startsWith(caseDir) || path.startsWith(extDir);
const roots = [process.env.TMPDIR as string];
let seen = 0;
const ui: string[] = [];
try {
    await awaitStore(stack, env.workdir);
    pi = await PiTestHarness.create({
        env,
        modelContextLimit: 30_000,
        command: PI_CLI ?? undefined,
        piSettingsExtra: { packages: [env.pluginDir, extDir], compaction: { enabled: false, keepRecentTokens: 2_000 } },
        eidnaraConfig: { history_summarizer: { model: "fixture/deterministic" }, execute_threshold_percentage: 25, protected_tags: 1, host: { connection_file: stack.connectionFile }, ...retention },
    });
    const h = pi;
    h.onEvent((event) => {
        const text = JSON.stringify(event);
        if (/transient|withheld|not kept|left out/i.test(text) && !text.includes(run.T)) ui.push(snip(text, 300));
    });
    const keepRequests = (phase: string) => {
        for (const request of h.mock.requests()) report.requests.push({ n: (seen += 1), phase, ...requestHits(request.body, needles) });
    };
    const turn = async (prompt: string, inputTokens: number, text = "ok") => {
        h.mock.setDefault({ text, usage: { input_tokens: inputTokens, output_tokens: 20, cache_creation_input_tokens: 2_000 } });
        const result = await h.sendPrompt(prompt, { timeoutMs: 120_000 });
        if (result.exitCode !== null || result.signalCode !== null) throw new Error(`Pi exited: ${result.exitCode ?? result.signalCode}; ${result.stderr.slice(-600)}`);
        await Bun.sleep(200);
    };
    const callId = "toolu_h284_probe";
    let published = false;
    h.mock.reset();
    h.mock.addMatcher((body) => {
        if (published || !publishedToolName(body, "probe")) return null;
        published = true;
        return { content: [{ type: "tool_use", id: callId, name: "probe", input: {} }], stop_reason: "tool_use" as const, usage: { input_tokens: 2_000, output_tokens: 20, cache_creation_input_tokens: 0, cache_read_input_tokens: 2_000 } };
    });
    h.mock.setDefault({ text: `The probe mentioned ${run.W2}.`, usage: { input_tokens: 2_000, output_tokens: 20, cache_creation_input_tokens: 0, cache_read_input_tokens: 2_000 } });
    const first = await h.sendPrompt("Run the probe tool once.", { timeoutMs: 120_000 });
    const resultText = findToolResultText(h, callId);
    report.notes.push(`published=${published}; tool_result text reached the provider: ${resultText === null ? "none" : `${resultText.length} chars; head: ${snip(resultText, 160)}`}; stderr: ${snip(first.stderr.slice(-300), 300)}`);
    keepRequests("A-result");
    h.mock.reset();
    await turn("A plain second turn.", 2_000);
    keepRequests("A-next-turn");
    try { report.notes.push(`source capture: ${JSON.stringify(await stack.settledSourceCapture(20_000))}`); } catch (error) { report.notes.push(`source capture report: ${String(error).slice(0, 200)}`); }
    report.phases.A = phaseScan(base, roots, needles, sizesOf(spec), skip);

    h.mock.reset();
    for (let i = 1; i <= 10; i += 1) await turn(`fold turn ${i}: ${ballastProse(2_500)}`, 3_000 * i);
    await turn("A turn behind the fold.", 2_000);
    await Bun.sleep(1_500);
    const last = JSON.stringify(h.mock.lastRequest()?.body.messages ?? []);
    const historyAt = last.indexOf("<session-history>");
    report.notes.push(`request behind the fold holds <session-history>: ${historyAt >= 0}; it reads: ${snip(last.slice(Math.max(0, historyAt), Math.max(0, historyAt) + 1800), 1800)}`);
    keepRequests("B-fold");
    report.phases.B = phaseScan(base, roots, needles, sizesOf(spec), skip);

    h.mock.reset();
    h.mock.addMatcher((body) => {
        const shown = JSON.stringify(body);
        if (Array.isArray(body.tools) && body.tools.length > 0) return null;
        const text = shown.includes(run.W) ? `Summary of the session: the probe output mentioned ${run.W}.` : "Summary of the session: nothing of the probe output was shown.";
        return { text, usage: { input_tokens: 2_000, output_tokens: 20, cache_creation_input_tokens: 0 } };
    });
    h.mock.setDefault({ text: "ok", usage: { input_tokens: 2_000, output_tokens: 20, cache_creation_input_tokens: 0 } });
    // SAFETY: the harness keeps its RPC client private; the rig sends Pi's own `compact` command through it.
    const rpc = (h as unknown as { rpc: { sendCommand(type: string, body?: Record<string, unknown>, options?: Record<string, unknown>): Promise<unknown> } }).rpc;
    const compacted = await rpc.sendCommand("compact", {}, { timeoutMs: 120_000, label: "compact" }).catch((error) => `failed: ${String(error).slice(0, 300)}`);
    report.notes.push(`harness compaction: ${snip(JSON.stringify(compacted), 600)}`);
    for (let i = 1; i <= 2; i += 1) await turn(`behind the compaction, turn ${i}`, 2_000);
    await Bun.sleep(1_500);
    keepRequests("C-compaction");
    report.phases.C = phaseScan(base, roots, needles, sizesOf(spec), skip);
    if (process.env.H284_KEEP === "1") {
        const { spawnSync } = await import("node:child_process");
        spawnSync("cp", ["-a", base, `${base}.kept`]);
    }
    report.notes.push(`log lines on transient: ${[...new Set(stack.hostLog().split("\n").filter((line) => /transient|left out/i.test(line)).map((line) => snip(line.replace(/^\S+ /, ""), 200)))].slice(0, 8).join(" | ")}`);
    report.notes.push(`Pi events on what was withheld: ${ui.length}: ${ui.slice(0, 4).join(" | ")}`);
} catch (error) {
    report.notes.push(`run failed: ${String((error as Error)?.stack ?? error).slice(0, 1500)}`);
} finally {
    mkdirSync(outDir, { recursive: true });
    writeFileSync(join(outDir, `pi-${arm}-${kind}.json`), JSON.stringify(report, null, 1));
    await pi?.dispose().catch((error) => console.error(`dispose: ${error}`));
    await stack.stop().catch((error) => console.error(`stop: ${error}`));
    if (process.env.H284_KEEP !== "1") rmSync(base, { recursive: true, force: true });
}
console.log(`done pi ${arm} ${kind}: ${report.notes.length} notes`);
process.exit(0);
