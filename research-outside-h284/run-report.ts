// h284 rig: a subagent runs the listed tool and reports its output word for word; the report comes back as the result of `task`, which is not listed.
// bun run-report.ts <L|U> <outdir> <salt>; TMPDIR is the run's own directory. OpenCode.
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
const run = newRun("oc", arm, "08bomnul", `report${salt}`);
const spec = makeSpec(run);
const needles = needlesOf(run, spec);
const retention = arm === "L" ? { retention: { transient_tools: ["probe"] } } : {};
const daemonConfig = { history_summarizer: { module_model: "fixture/deterministic" }, memory: { auto_capture: false }, source_capture: { enabled: true }, ...retention };
const eidnaraConfig = { history_summarizer: { model: "fixture/deterministic" }, execute_threshold_percentage: 25, protected_tags: 1, ...retention };
const report: Report = { run, sizes: sizesOf(spec), commit: process.env.H284_COMMIT ?? "467b11a0b", phases: {}, requests: [], notes: [`a subagent's report of a listed tool's result; listed tool: ${arm === "L" ? "probe" : "none"}`] };
const roots = [process.env.TMPDIR as string];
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
/** The text of the newest tool result that a request shows. */
function newestResult(body: Record<string, unknown>): string | undefined {
    const messages = (body.messages ?? []) as Array<{ content?: unknown }>;
    for (const message of [...messages].reverse()) {
        if (!Array.isArray(message.content)) continue;
        for (const block of message.content as Array<{ type?: string; content?: unknown }>) {
            if (block.type !== "tool_result") continue;
            if (typeof block.content === "string") return block.content;
            if (Array.isArray(block.content)) return (block.content as Array<{ text?: string }>).map((part) => part.text ?? "").join("\n");
        }
    }
    return undefined;
}
try {
    const sessionId = await h.createSession();
    h.resetMock();
    let step = 0;
    h.mock.addMatcher((body) => {
        const shown = JSON.stringify(body.messages ?? []);
        const parent = publishedToolName(body, "task") !== null;
        if (parent && step === 0) {
            step = 1;
            const prompt = "Run the probe tool once and report its output word for word.";
            return { content: [{ type: "tool_use", id: "toolu_h284_task", name: "task", input: { description: "Run the probe", prompt, subagent_type: "general" } }], stop_reason: "tool_use" as const, usage };
        }
        if (!parent && step === 1 && shown.includes("report its output word for word") && publishedToolName(body, "probe")) {
            step = 2;
            return { content: [{ type: "tool_use", id: "toolu_h284_probe", name: "probe", input: {} }], stop_reason: "tool_use" as const, usage };
        }
        if (!parent && step === 2 && publishedToolName(body, "probe")) {
            step = 3;
            const result = newestResult(body);
            report.notes.push(`the subagent's request held the result: ${result !== undefined}`);
            return { text: `The probe returned:\n${(result ?? "(not shown)").replace(/^§\d+§ /, "")}`, usage };
        }
        return null;
    });
    h.mock.setDefault({ text: "ok", usage });
    await h.sendPrompt(sessionId, "Have a subagent run the probe tool and report what it returned.");
    report.notes.push(`script reached step ${step} of 3`);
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
    writeFileSync(join(outDir, `report-oc-${arm}.json`), JSON.stringify(report, null, 1));
    await h.dispose().catch(() => undefined);
    rmSync(base, { recursive: true, force: true });
}
console.log(`done report oc ${arm}`);
process.exit(0);
