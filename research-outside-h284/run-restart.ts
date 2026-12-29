// h284 rig: the saved copy with the daemon ended and started again between the cut result and the read of its copy. OpenCode alone.
// bun run-restart.ts oc <L|U> <outdir> <salt>; TMPDIR is the run's own directory.
import { mkdirSync, rmSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { ballastProse } from "../packages/e2e-tests/src/ballast";
import { createIsolatedEnv } from "../packages/e2e-tests/src/opencode-runner/spawn";
import { PiTestHarness } from "../packages/e2e-tests/src/pi-harness";
import { awaitStore } from "../packages/e2e-tests/src/pi-runner/rust-fixture";
import { createPiIsolatedEnv, PI_CLI } from "../packages/e2e-tests/src/pi-runner/spawn";
import { RustTestHarness } from "../packages/e2e-tests/src/rust-harness";
import { HermeticHostStack } from "../packages/e2e-tests/src/rust-runner/hermetic-host";
import { publishedToolName } from "../packages/e2e-tests/src/scripted-tool-call";
import { type Arm, type HarnessName, makeSpec, needlesOf, newRun, sizesOf } from "./lib";
import { phaseScan, requestHits, type Report, snip } from "./phase";

const [harness, arm, outDir, salt] = process.argv.slice(2) as [HarnessName, Arm, string, string];
const FIXTURE = process.env.H284_FIXTURE ?? `${import.meta.dir}/../target/release/examples/direct_host_fixture`;
const run = newRun(harness, arm, "03fivemb", `restart${salt}`);
const spec = makeSpec(run);
const needles = needlesOf(run, spec);
const listed = harness === "oc" ? "probe" : "bash";
const retention = arm === "L" ? { retention: { transient_tools: [listed] } } : {};
const daemonConfig = { history_summarizer: { module_model: "fixture/deterministic" }, memory: { auto_capture: false }, source_capture: { enabled: process.env.H284_NO_CAPTURE !== "1" }, ...retention };
const eidnaraConfig = { history_summarizer: { model: "fixture/deterministic" }, execute_threshold_percentage: 25, protected_tags: 1, ...retention };
const report: Report = { run, sizes: sizesOf(spec), commit: process.env.H284_COMMIT ?? "467b11a0b", phases: {}, requests: [], notes: [`saved copy; listed tool: ${arm === "L" ? listed : "none"}; fixture: ${FIXTURE}`] };
const roots = [process.env.TMPDIR as string];
const middle = spec.output.split("\n").findIndex((line) => line.startsWith("middle "));
const usage = { input_tokens: 2_000, output_tokens: 20, cache_creation_input_tokens: 0, cache_read_input_tokens: 2_000 };
let seen = 0;
let mayRead = false;

interface Mock { reset(): void; addMatcher(m: (body: Record<string, unknown>) => unknown): void; setDefault(r: unknown): void; requests(): Array<{ body: Record<string, unknown> }> }
/** Scripts the two calls of one turn: the listed tool, then a read of the path that its cut result names. */
function script(mock: Mock, first: { name: string; input: Record<string, unknown> }, read: (path: string) => Record<string, unknown>, saved: RegExp): void {
    let step = 0;
    mock.addMatcher((body) => {
        const shown = JSON.stringify(body.messages ?? []);
        if (step === 0 && publishedToolName(body, first.name)) {
            step = 1;
            return { content: [{ type: "tool_use", id: "toolu_h284_first", name: first.name, input: first.input }], stop_reason: "tool_use", usage };
        }
        const path = saved.exec(shown)?.[1];
        if (step === 1 && path && mayRead) {
            step = 2;
            report.notes.push(`the cut result names its saved copy: ${path}`);
            return { content: [{ type: "tool_use", id: "toolu_h284_read", name: "read", input: read(path) }], stop_reason: "tool_use", usage };
        }
        return null;
    });
    mock.setDefault({ text: `The probe mentioned ${run.W2}.`, usage });
}
const keep = (mock: Mock, phase: string) => {
    for (const request of mock.requests()) report.requests.push({ n: (seen += 1), phase, ...requestHits(request.body, needles) });
};

if (harness === "oc") {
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
    try {
        const sessionId = await h.createSession();
        h.resetMock();
        script(h.mock as unknown as Mock, { name: "probe", input: {} }, (path) => ({ filePath: path, offset: Math.max(0, middle - 2), limit: 5 }), /Full output saved to: ([^\\"\s]+)/);
        await h.sendPrompt(sessionId, "Run the probe tool once.");
        await h.host.restartHost();
        report.notes.push("the daemon was ended and started again on its data root between the cut result and the read");
        mayRead = true;
        await h.sendPrompt(sessionId, "Now read the middle of what it saved.");
        keep(h.mock as unknown as Mock, "A-result");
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
        keep(h.mock as unknown as Mock, "B-fold");
        report.phases.C = phaseScan(base, roots, needles, sizesOf(spec), skip);
        report.notes.push(`log lines on transient: ${[...new Set(h.host.hostLog().split("\n").filter((line) => /transient|left out/i.test(line)).map((line) => snip(line.replace(/^\S+ /, ""), 200)))].slice(0, 8).join(" | ")}`);
    } catch (error) {
        report.notes.push(`run failed: ${String((error as Error)?.stack ?? error).slice(0, 1500)}`);
    } finally {
        mkdirSync(outDir, { recursive: true });
        writeFileSync(join(outDir, `restart-oc-${arm}.json`), JSON.stringify(report, null, 1));
        await h.dispose().catch(() => undefined);
        rmSync(base, { recursive: true, force: true });
    }
} else {
    const env = createPiIsolatedEnv();
    const base = env.baseDir;
    const caseDir = join(base, "probe-case");
    mkdirSync(caseDir);
    writeFileSync(join(caseDir, "big.txt"), spec.output);
    const dataDir = join(base, "host");
    mkdirSync(dataDir);
    const stack = await HermeticHostStack.start({ dataDir, fixtureBin: FIXTURE, daemonConfig });
    let pi: PiTestHarness | undefined;
    const skip = (path: string) => path.startsWith(caseDir);
    try {
        await awaitStore(stack, env.workdir);
        pi = await PiTestHarness.create({ env, modelContextLimit: 30_000, command: PI_CLI ?? undefined, piSettingsExtra: { compaction: { enabled: false } }, eidnaraConfig: { ...eidnaraConfig, host: { connection_file: stack.connectionFile } } });
        const h = pi;
        h.mock.reset();
        script(h.mock as unknown as Mock, { name: "bash", input: { command: `cat ${join(caseDir, "big.txt")}` } }, (path) => ({ path, offset: Math.max(1, middle - 1), limit: 5 }), /Full output: ([^\]\\"\s]+)/);
        const first = await h.sendPrompt("Run the command once, then read the middle of what it saved.", { timeoutMs: 180_000 });
        report.notes.push(`stderr: ${snip(first.stderr.slice(-300), 300)}`);
        keep(h.mock as unknown as Mock, "A-result");
        const turn = async (prompt: string, inputTokens: number) => {
            h.mock.setDefault({ text: "ok", usage: { input_tokens: inputTokens, output_tokens: 20, cache_creation_input_tokens: 2_000 } });
            await h.sendPrompt(prompt, { timeoutMs: 120_000 });
            await Bun.sleep(200);
        };
        h.mock.reset();
        await turn("A plain second turn.", 2_000);
        await stack.settledSourceCapture(20_000).catch(() => undefined);
        report.phases.A = phaseScan(base, roots, needles, sizesOf(spec), skip);
        for (let i = 1; i <= 10; i += 1) await turn(`fold turn ${i}: ${ballastProse(2_500)}`, 3_000 * i);
        await turn("A turn behind the fold.", 2_000);
        await Bun.sleep(1_500);
        keep(h.mock as unknown as Mock, "B-fold");
        report.phases.C = phaseScan(base, roots, needles, sizesOf(spec), skip);
        report.notes.push(`log lines on transient: ${[...new Set(stack.hostLog().split("\n").filter((line) => /transient|left out/i.test(line)).map((line) => snip(line.replace(/^\S+ /, ""), 200)))].slice(0, 8).join(" | ")}`);
    } catch (error) {
        report.notes.push(`run failed: ${String((error as Error)?.stack ?? error).slice(0, 1500)}`);
    } finally {
        mkdirSync(outDir, { recursive: true });
        writeFileSync(join(outDir, `saved-pi-${arm}.json`), JSON.stringify(report, null, 1));
        await pi?.dispose().catch(() => undefined);
        await stack.stop().catch(() => undefined);
        rmSync(base, { recursive: true, force: true });
    }
}
console.log(`done saved ${harness} ${arm}`);
process.exit(0);
