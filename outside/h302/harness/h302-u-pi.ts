// Seat h302, joint U (Pi): one step of an update and of the way back. A new Pi process of this tree's release in a
// project directory that the steps share, against the daemon of the same release, over the data root that the steps
// share: it searches for what the earlier steps wrote, then writes one rule of its own.
// Usage (from packages/e2e-tests of a release's tree): bun h302-u-pi.ts <connection file> <out file> <workdir> <label>
import { mkdirSync, realpathSync, rmSync, writeFileSync } from "node:fs";
import { PiTestHarness } from "./src/pi-harness";
import { createPiIsolatedEnv } from "./src/pi-runner/spawn";
import { runScriptedPiToolCall } from "./src/scripted-pi-tool-call";

const [connectionFile, outFile, workdir, label] = process.argv.slice(2);
const usage = { input_tokens: 100, output_tokens: 10, cache_creation_input_tokens: 100 };
const out: Record<string, unknown> = { harness: "pi", label };
const cut = (value: unknown, n: number): string => String(value).slice(0, n);
const LABELS = ["a0", "b", "a1"];
const rule = (which: string): string => `the anchor light is checked at step ${which}`;

const env = createPiIsolatedEnv();
mkdirSync(workdir as string, { recursive: true });
(env as { workdir: string }).workdir = realpathSync(workdir as string);
let h: PiTestHarness | undefined;
try {
    h = await PiTestHarness.create({ env, eidnaraConfig: { host: { connection_file: connectionFile } } });
    h.mock.reset();
    h.mock.setDefault({ text: `h302 step ${label}`, usage });
    const turn = await h.sendPrompt(`h302 step ${label}: first prompt`, { timeoutMs: 120_000 });
    const request = h.mock.lastRequest() as { body: { messages?: unknown[] } } | null;
    out.turn = {
        assistantText: turn.assistantText,
        m0_session_history: JSON.stringify(request?.body.messages?.[0] ?? "").includes("<session-history>"),
    };
    try {
        const result = await runScriptedPiToolCall(h, "eidnara_search", {
            query: "anchor light checked step",
            sources: ["memory"],
        });
        out.found_before = LABELS.filter((which) => result.includes(rule(which)));
        out.search_before = cut(result, 1200);
    } catch (error) {
        out.search_before_error = cut(error, 1200);
    }
    try {
        const result = await runScriptedPiToolCall(h, "eidnara_memory", {
            action: "create",
            content: `h302 rule: ${rule(label as string)}`,
            category: "PROJECT_RULES",
        });
        out.create = cut(result, 400);
    } catch (error) {
        out.create_error = cut(error, 1200);
    }
    try {
        const result = await runScriptedPiToolCall(h, "eidnara_search", {
            query: "anchor light checked step",
            sources: ["memory"],
        });
        out.found_after = LABELS.filter((which) => result.includes(rule(which)));
    } catch (error) {
        out.search_after_error = cut(error, 1200);
    }
} catch (error) {
    out.create_harness_error = cut(error, 2000);
} finally {
    await h?.dispose().catch(() => undefined);
    rmSync(env.baseDir, { recursive: true, force: true });
}
writeFileSync(outFile as string, `${JSON.stringify(out)}\n`);
console.log(`H302-RESULT ${JSON.stringify(out)}`);
process.exit(0);
