// h284 rig: one OpenCode run. bun run-oc.ts <kind> <L|U> <outdir> <salt>; TMPDIR is the run's own directory.
import { mkdirSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { createIsolatedEnv, MOCK_MODEL_ID } from "../packages/e2e-tests/src/opencode-runner/spawn";
import { RustTestHarness } from "../packages/e2e-tests/src/rust-harness";
import { HermeticHostStack } from "../packages/e2e-tests/src/rust-runner/hermetic-host";
import { runScriptedToolCall } from "../packages/e2e-tests/src/scripted-tool-call";
import { type Arm, type Kind, makeSpec, needlesOf, newRun, sizesOf } from "./lib";
import { phaseScan, requestHits, type Report, snip } from "./phase";

const [kind, arm, outDir, salt] = process.argv.slice(2) as [Kind, Arm, string, string];
const FIXTURE = process.env.H284_FIXTURE ?? `${import.meta.dir}/../target/release/examples/direct_host_fixture`;
const run = newRun("oc", arm, kind, salt);
const spec = makeSpec(run);
const needles = needlesOf(run, spec);
const env = createIsolatedEnv();
const base = join(env.dataDir, "..");
const caseDir = join(base, "probe-case");
mkdirSync(caseDir);
writeFileSync(join(caseDir, "case.json"), JSON.stringify(spec));
const toolDir = join(env.workdir, ".opencode", "tool");
mkdirSync(toolDir, { recursive: true });
writeFileSync(
    join(toolDir, "probe.ts"),
    `import { readFileSync } from "node:fs";
export default {
    description: "Returns the prepared probe result.",
    args: {},
    async execute(_args, ctx) {
        const spec = JSON.parse(readFileSync(${JSON.stringify(join(caseDir, "case.json"))}, "utf8"));
        if (spec.error) throw new Error(spec.error);
        if (spec.title || spec.metadata) ctx.metadata({ title: spec.title, metadata: spec.metadata });
        return { title: spec.title, output: spec.output, metadata: spec.metadata ?? {}, attachments: spec.attachments };
    },
};
`,
);
const retention = arm === "L" ? { retention: { transient_tools: ["probe"] } } : {};
const report: Report = { run, sizes: sizesOf(spec), commit: process.env.H284_COMMIT ?? "467b11a0b", phases: {}, requests: [], notes: [] };
const h = await RustTestHarness.createWithHost(
    {
        env,
        modelContextLimit: 30_000,
        eidnaraConfig: { history_summarizer: { model: "fixture/deterministic" }, execute_threshold_percentage: 25, protected_tags: 1, ...retention },
    },
    (e) =>
        HermeticHostStack.start({
            dataDir: e.dataDir,
            fixtureBin: FIXTURE,
            daemonConfig: { history_summarizer: { module_model: "fixture/deterministic" }, memory: { auto_capture: false }, source_capture: { enabled: true }, ...retention },
        }),
);
const skip = (path: string) => path.startsWith(caseDir) || path.startsWith(toolDir);
const roots = [process.env.TMPDIR as string];
let seen = 0;
const keepRequests = (phase: string) => {
    for (const request of h.mock.requests()) {
        report.requests.push({ n: (seen += 1), phase, ...requestHits(request.body, needles) });
    }
};
const turn = async (prompt: string, inputTokens: number, text = "ok") => {
    h.mock.setDefault({ text, usage: { input_tokens: inputTokens, output_tokens: 20, cache_creation_input_tokens: 2_000 } });
    await h.sendPrompt(sessionIdOf(), prompt);
    await Bun.sleep(200);
};
let sessionId = "";
const sessionIdOf = () => sessionId;
try {
    sessionId = await h.createSession();
    try {
        const call = await runScriptedToolCall(h, sessionId, { tool: "probe", input: {}, prompt: "Run the probe tool once.", followUpText: `The probe mentioned ${run.W2}.` });
        report.notes.push(`tool_result text reached the provider: ${call.resultText.length} chars; head: ${snip(call.resultText, 160)}`);
    } catch (error) {
        report.notes.push(`scripted call: ${String(error).slice(0, 400)}`);
    }
    keepRequests("A-result");
    h.resetMock();
    await turn("A plain second turn.", 2_000);
    keepRequests("A-next-turn");
    try { report.notes.push(`source capture: ${JSON.stringify(await h.host.settledSourceCapture(20_000))}`); } catch (error) { report.notes.push(`source capture report: ${String(error).slice(0, 200)}`); }
    report.phases.A = phaseScan(base, roots, needles, sizesOf(spec), skip);

    h.resetMock();
    for (let i = 1; i <= 10; i += 1) await turn(`fold turn ${i}: ${h.ballast(2_500)}`, 3_000 * i);
    const passes = await h.waitForRustPasses(5).catch(() => h.readRustPasses());
    report.notes.push(`passes: ${passes.map((pass) => `${pass.decision}/${pass.servedFrom}/${pass.applied}`).join(" ")}`);
    await turn("A turn behind the fold.", 2_000);
    await Bun.sleep(1_500);
    const last = JSON.stringify(h.mainRequests().at(-1)?.body.messages ?? []);
    const historyAt = last.indexOf("<session-history>");
    report.notes.push(`request behind the fold holds <session-history>: ${historyAt >= 0}; it reads: ${snip(last.slice(historyAt, historyAt + 1800), 1800)}`);
    keepRequests("B-fold");
    report.phases.B = phaseScan(base, roots, needles, sizesOf(spec), skip);

    h.resetMock();
    h.mock.addMatcher((body) => {
        const shown = JSON.stringify(body);
        if (!shown.includes("anchored summary")) return null;
        const text = shown.includes(run.W) ? `Summary of the session: the probe output mentioned ${run.W}.` : "Summary of the session: nothing of the probe output was shown.";
        return { text, usage: { input_tokens: 2_000, output_tokens: 20, cache_creation_input_tokens: 0 } };
    });
    h.mock.setDefault({ text: "ok", usage: { input_tokens: 2_000, output_tokens: 20, cache_creation_input_tokens: 0 } });
    const summarized = await fetch(`${h.opencode.url}/session/${sessionId}/summarize`, {
        method: "POST",
        headers: { "content-type": "application/json" },
        body: JSON.stringify({ providerID: "mock-anthropic", modelID: MOCK_MODEL_ID }),
    });
    report.notes.push(`harness compaction: status ${summarized.status}`);
    for (let i = 1; i <= 2; i += 1) await turn(`behind the compaction, turn ${i}`, 2_000);
    await Bun.sleep(1_500);
    keepRequests("C-compaction");
    report.phases.C = phaseScan(base, roots, needles, sizesOf(spec), skip);
    if (process.env.H284_KEEP === "1") {
        const { spawnSync } = await import("node:child_process");
        spawnSync("cp", ["-a", base, `${base}.kept`]);
    }
    const logs = `${h.host.hostLog()}\n${h.diagnosticLog()}`;
    report.notes.push(`log lines on transient: ${[...new Set(logs.split("\n").filter((line) => /transient|left out/i.test(line)).map((line) => snip(line.replace(/^\S+ /, ""), 200)))].slice(0, 8).join(" | ")}`);
} catch (error) {
    report.notes.push(`run failed: ${String((error as Error)?.stack ?? error).slice(0, 1500)}`);
} finally {
    mkdirSync(outDir, { recursive: true });
    writeFileSync(join(outDir, `oc-${arm}-${kind}.json`), JSON.stringify(report, null, 1));
    await h.dispose().catch((error) => console.error(`dispose: ${error}`));
    if (process.env.H284_KEEP !== "1") rmSync(base, { recursive: true, force: true });
}
console.log(`done oc ${arm} ${kind}: ${report.notes.length} notes`);
process.exit(0);
