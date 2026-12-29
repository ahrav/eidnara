// h284 rig: the saved copy, read by a subagent. OpenCode's cut result says "Use the Task tool to have explore agent process this file with Grep and Read".
// bun run-task.ts <L|U> <outdir> <salt>; TMPDIR is the run's own directory.
import { mkdirSync, rmSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { createIsolatedEnv } from "../packages/e2e-tests/src/opencode-runner/spawn";
import { RustTestHarness } from "../packages/e2e-tests/src/rust-harness";
import { HermeticHostStack } from "../packages/e2e-tests/src/rust-runner/hermetic-host";
import { publishedToolName } from "../packages/e2e-tests/src/scripted-tool-call";
import { type Arm, makeSpec, needlesOf, newRun, sizesOf } from "./lib";
import { phaseScan, requestHits, type Report, snip } from "./phase";

const [arm, outDir, salt] = process.argv.slice(2) as [Arm, string, string];
const FIXTURE = process.env.H284_FIXTURE ?? `${import.meta.dir}/../target/release/examples/direct_host_fixture`;
const run = newRun("oc", arm, "03fivemb", `task${salt}`);
const spec = makeSpec(run);
const needles = needlesOf(run, spec);
const retention = arm === "L" ? { retention: { transient_tools: ["probe"] } } : {};
const daemonConfig = { history_summarizer: { module_model: "fixture/deterministic" }, memory: { auto_capture: false }, source_capture: { enabled: true }, ...retention };
const eidnaraConfig = { history_summarizer: { model: "fixture/deterministic" }, execute_threshold_percentage: 25, protected_tags: 1, ...retention };
const report: Report = { run, sizes: sizesOf(spec), commit: process.env.H284_COMMIT ?? "467b11a0b", phases: {}, requests: [], notes: [`saved copy read by a subagent; listed tool: ${arm === "L" ? "probe" : "none"}; fixture: ${FIXTURE}`] };
const roots = [process.env.TMPDIR as string];
const middle = spec.output.split("\n").findIndex((line) => line.startsWith("middle "));
const usage = { input_tokens: 2_000, output_tokens: 20, cache_creation_input_tokens: 0, cache_read_input_tokens: 2_000 };
let seen = 0;

const env = createIsolatedEnv();
const base = join(env.dataDir, "..");
const caseDir = join(base, "probe-case");
mkdirSync(caseDir);
writeFileSync(join(caseDir, "case.json"), JSON.stringify(spec));
const toolDir = join(env.workdir, ".opencode", "tool");
mkdirSync(toolDir, { recursive: true });
writeFileSync(join(toolDir, "probe.ts"), `import { readFileSync } from "node:fs";\nexport default { description: "Returns the prepared probe result.", args: {}, async execute() { return JSON.parse(readFileSync(${JSON.stringify(join(caseDir, "case.json"))}, "utf8")).output; } };\n`);
const h = await RustTestHarness.createWithHost({ env, modelContextLimit: 30_000, eidnaraConfig }, (e) => HermeticHostStack.start({ dataDir: e.dataDir, fixtureBin: FIXTURE, daemonConfig }));
const skip = (path: string) => path.startsWith(caseDir) || path.startsWith(toolDir);
const keep = (phase: string) => {
    for (const request of h.mock.requests()) report.requests.push({ n: (seen += 1), phase, ...requestHits(request.body, needles) });
};
try {
    const sessionId = await h.createSession();
    h.resetMock();
    let step = 0;
    let saved = "";
    h.mock.addMatcher((body) => {
        const shown = JSON.stringify(body.messages ?? []);
        const parent = publishedToolName(body, "task") !== null;
        if (parent && step === 0 && publishedToolName(body, "probe")) {
            step = 1;
            return { content: [{ type: "tool_use", id: "toolu_h284_first", name: "probe", input: {} }], stop_reason: "tool_use" as const, usage };
        }
        const path = /Full output saved to: ([^\\"\s]+)/.exec(shown)?.[1];
        if (parent && step === 1 && path) {
            step = 2;
            saved = path;
            report.notes.push(`the cut result names its saved copy: ${path}`);
            const prompt = `Read the file ${path} from offset ${Math.max(0, middle - 2)} with limit 5 and report the line that begins with the word middle.`;
            return { content: [{ type: "tool_use", id: "toolu_h284_task", name: "task", input: { description: "Read the saved output", prompt, subagent_type: "explore" } }], stop_reason: "tool_use" as const, usage };
        }
        if (!parent && step === 2 && shown.includes("report the line") && publishedToolName(body, "read")) {
            step = 3;
            return { content: [{ type: "tool_use", id: "toolu_h284_read", name: "read", input: { filePath: saved, offset: Math.max(0, middle - 2), limit: 5 } }], stop_reason: "tool_use" as const, usage };
        }
        if (!parent && step === 3 && publishedToolName(body, "read")) {
            step = 4;
            const found = /middle (zq[0-9A-Za-z]+m)/.exec(shown)?.[1];
            report.notes.push(`the subagent's request held the middle line: ${found !== undefined}`);
            return { text: `The line reads: middle ${found ?? "(not shown)"}"Qv7`, usage };
        }
        return null;
    });
    h.mock.setDefault({ text: `The probe mentioned ${run.W2}.`, usage });
    await h.sendPrompt(sessionId, "Run the probe tool once, then have the explore agent read the middle of what it saved.");
    report.notes.push(`script reached step ${step} of 4`);
    keep("A-result");
    const turn = async (prompt: string, inputTokens: number) => {
        h.mock.setDefault({ text: "ok", usage: { input_tokens: inputTokens, output_tokens: 20, cache_creation_input_tokens: 2_000 } });
        await h.sendPrompt(sessionId, prompt);
        await Bun.sleep(200);
    };
    h.resetMock();
    await turn("A plain second turn.", 2_000);
    await h.host.settledSourceCapture(20_000).catch(() => undefined);
    report.phases.A = phaseScan(base, roots, needles, sizesOf(spec), skip);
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
    writeFileSync(join(outDir, `task-oc-${arm}.json`), JSON.stringify(report, null, 1));
    await h.dispose().catch(() => undefined);
    rmSync(base, { recursive: true, force: true });
}
console.log(`done task oc ${arm}`);
process.exit(0);
