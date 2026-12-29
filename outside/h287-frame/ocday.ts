// One scripted OpenCode session (the installed `opencode serve` with the built plugin and a mock provider) against a
// daemon that runs already.
// usage: bun ocday.ts <connection.json> <project dir> <work dir> <title> <steps.json>
// A step is {"say": text}, a typed message of the user, or {"tool": name, "args": {...}}, a tool call of the model.
import { mkdirSync, readFileSync, writeFileSync } from "node:fs";
import { join } from "node:path";

const REPO = process.env.H287_REPO ?? "";
const [connectionFile, project, work, title, stepsFile] = process.argv.slice(2);
if (!connectionFile || !project || !work || !title || !stepsFile) throw new Error("usage");
type Step = { say?: string; tool?: string; args?: Record<string, unknown> };
const steps = JSON.parse(readFileSync(stepsFile, "utf8")) as Step[];

const { RustTestHarness } = await import(join(REPO, "packages/e2e-tests/src/rust-harness.ts"));
const { runScriptedToolCall } = await import(join(REPO, "packages/e2e-tests/src/scripted-tool-call.ts"));

const env = { configDir: join(work, "config"), dataDir: join(work, "data"), cacheDir: join(work, "cache"), workdir: project };
for (const dir of [env.configDir, env.dataDir, env.cacheDir]) mkdirSync(dir, { recursive: true, mode: 0o700 });
const prereqs = RustTestHarness.detectPrereqs();
if (!prereqs.ok) throw new Error(`prerequisites: ${prereqs.skipReason}`);
const h = await RustTestHarness.createWithHost(
    { mockDefault: { text: "ok", usage: { input_tokens: 100, output_tokens: 5 } }, env, eidnaraConfig: { source_capture: { enabled: true } } },
    async () => ({ connectionFile, hostLog: () => "", stop: async () => undefined }),
);
const out: unknown[] = [];
let sessionId = "";
const stepTimes: string[] = [];
try {
    const created = await h.client.session.create({ body: { title } });
    sessionId = (created as { data?: { id?: string } }).data?.id ?? "";
    if (sessionId === "") throw new Error(`no session: ${JSON.stringify(created).slice(0, 400)}`);
    for (const step of steps) {
        if (step.say !== undefined) {
            h.mock.setDefault({ text: "ok", usage: { input_tokens: 100, output_tokens: 5 } });
            await h.sendPrompt(sessionId, step.say);
            out.push({ say: step.say });
        } else if (step.tool !== undefined) {
            const from = performance.now();
            const call = await runScriptedToolCall(h, sessionId, { tool: step.tool, input: step.args ?? {}, prompt: "Use the tool." });
            stepTimes.push(`${stepTimes.length + 1}\t${step.tool}\t${(performance.now() - from).toFixed(3)}`);
            out.push({ tool: step.tool, args: step.args, result: call.resultText });
        }
    }
} finally {
    out.push({ session: sessionId });
    writeFileSync(join(work, `${title}.out.json`), `${JSON.stringify(out, null, 1)}\n`);
    writeFileSync(join(work, `${title}.times.tsv`), `${stepTimes.join("\n")}\n`);
    await h.dispose();
}
console.log(JSON.stringify({ title, session: sessionId, steps: steps.length }));
process.exit(0);
