// Seat h330 rig, part 12: the profile line in an OpenCode session. bun oc.ts <tag> <outDir> [arm]; TMPDIR is the cell's own directory.
// A line is handed to `state_sync` (a method that no plugin sends) on a route of another directory and harness name;
// then a session of OpenCode (the repository's `RustTestHarness`, the scripted provider) is opened in the project and
// one line is typed. The report says how the line stands in the model's requests and where it stands on disk.
// Arms: on (memory on), memoff (the user's file turns memory off in the daemon's file and in the plugin's).
import { mkdirSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { createIsolatedEnv } from "../../../packages/e2e-tests/src/opencode-runner/spawn";
import { RustTestHarness } from "../../../packages/e2e-tests/src/rust-harness";
import { HermeticHostStack } from "../../../packages/e2e-tests/src/rust-runner/hermetic-host";
import { doorsOf, mark, type Scan, Scanner } from "./lib";

const [tag, outDir, arm = "on"] = process.argv.slice(2) as [string, string, string?];
const REAL = process.env.H330_FIXTURE || `${import.meta.dir}/../../../target/debug/examples/direct_host_fixture`;
const root = process.env.TMPDIR as string;
const scanner = new Scanner(tag);
const t0 = Date.now();
const env = createIsolatedEnv();
const base = join(env.dataDir, "..");
const word = mark("up", tag);
const line = `prefers the port ${word} for every project`;
scanner.note("up", line, word);
const typed = `Always use the staging port ${mark("ty", tag)} for every deploy of this project.`;
const memory = arm !== "memoff";
const switches = { memory: { enabled: memory, auto_capture: memory, auto_promote: true } };
const report = { rig: "oc", tag, arm, commit: process.env.H330_COMMIT ?? "e35d9790b", t0: new Date(t0).toISOString(), notes: [] as string[], scans: [] as Scan[], requests: {} as Record<string, unknown>, failed: false };
const note = (text: string) => { report.notes.push(`[${Date.now() - t0} ms] ${text}`); };
const skip = (path: string) => /\/(node_modules|\.rustup|\.bun|\.npm|cache\/bun|harness-closures|node-compile-cache)\//.test(path);

const h = await RustTestHarness.createWithHost(
    { env, modelContextLimit: 30_000, eidnaraConfig: { ...switches, memory: { ...switches.memory, auto_search: { enabled: false }, git_commit_indexing: { enabled: false } }, history_summarizer: { model: "fixture/deterministic" }, execute_threshold_percentage: 25, protected_tags: 1 }, openCodeConfigExtra: { permission: { doom_loop: "allow", bash: "allow", external_directory: "allow" } } },
    (e) => HermeticHostStack.start({ dataDir: e.dataDir, fixtureBin: REAL, daemonConfig: { history_summarizer: { module_model: "fixture/deterministic" }, ...switches } }),
);
try {
    const elsewhere = join(base, "elsewhere");
    mkdirSync(elsewhere, { recursive: true });
    const seeded = await h.host.contextRequest({ project_root: elsewhere, harness: "another-harness", session: `s-profile-${tag}` }, { method: "state_sync", shadow_generation: 0, expected_shadow_seq: 0, acked_watermarks: {}, user_profile: [line], note_evaluation_available: false }, 15_000)
        .catch((error) => `THROWN ${(error as { code?: string }).code}: ${String((error as Error).message ?? error)}`);
    note(`state_sync with a profile line, on a route of another directory: ${JSON.stringify(seeded).slice(0, 100)}`);
    const sessionId = await h.createSession();
    await h.sendPrompt(sessionId, typed, { timeoutMs: 90_000 });
    await h.sendPrompt(sessionId, "A second line of the session.", { timeoutMs: 90_000 });
    await Bun.sleep(1_500);
    const bodies = h.requests().map((request) => JSON.stringify(request.body));
    const holding = bodies.filter((body) => body.includes(word));
    const at = holding[0]?.indexOf(word) ?? -1;
    report.requests = { count: bodies.length, withTheLine: holding.length, doorsInAll: doorsOf(bodies.join("\n"), tag) };
    note(at < 0 ? "no request of the model holds the profile line" : `the profile line in a request of the model stands so: ${(holding[0] as string).slice(Math.max(0, at - 200), at + 80)}`);
    report.scans.push(scanner.scan("at-rest", Date.now(), root, skip));
} catch (error) {
    note(`run failed: ${String((error as Error)?.stack ?? error).slice(0, 1200)}`);
    report.failed = true;
} finally {
    mkdirSync(outDir, { recursive: true });
    writeFileSync(join(outDir, `oc-${arm}-${tag}.json`), JSON.stringify(report, null, 1));
    await h.dispose().catch((error) => console.error(`dispose: ${error}`));
}
const scan = report.scans.at(-1);
console.log(`done oc ${arm} ${tag}: ${report.failed ? "FAILED" : "ok"}; requests ${JSON.stringify(report.requests)}; places of the line: ${[...(scan?.cells ?? []).filter((cell) => cell.marks[word]).map((cell) => cell.where.replace(/^.*\/eidnara\/context\//, "")), ...(scan?.files ?? []).filter((file) => file.marks[word]).map((file) => file.path.replace(/^.*opencode-e2e-[a-z0-9]+\//, ""))].join("; ") || "none"}`);
process.exit(0);
