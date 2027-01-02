// Outside seat h720: what the plugin's pass says in a real OpenCode while the call of the summarizer's model is held.
// Run from packages/e2e-tests: bun outside-h720/probe-oc-blocked.ts
import { RustTestHarness } from "../src/rust-harness";
import { type Json, numbersIn, requestView, textOf } from "./lib";

const h = await RustTestHarness.create({
    modelContextLimit: 30_000,
    eidnaraConfig: { history_summarizer: { model: "fixture/deterministic" }, execute_threshold_percentage: 25, protected_tags: 1 },
});
let says = 1_000;
const fill = h.ballast(300);
h.mock.addMatcher((body) => {
    if (!JSON.stringify(body.system ?? "").includes("## Eidnara")) return null;
    const last = [...((body.messages ?? []) as Json[])].reverse().find((m) => m.role === "user" && numbersIn(textOf(m)).length > 0);
    const n = last ? (numbersIn(textOf(last)).at(-1) as number) : 0;
    return { text: `${fill} message ${n + 1} body`, usage: { input_tokens: says, output_tokens: 20 } };
});
try {
    const sessionId = await h.createSession();
    for (let turn = 1; turn <= 18; turn += 1) {
        says = turn >= 16 ? 27_000 : 1_000;
        await h.host.scriptCases(Array.from({ length: 8 }, () => "filler:1"));
        if (turn === 17) await h.host.blockNextBackendCall();
        const began = Date.now();
        await h.sendPrompt(sessionId, `${fill} message ${2 * turn - 1} body`);
        const view = requestView(h.lastMainMessages());
        const system = JSON.stringify(h.mainRequests().at(-1)?.body.system ?? "");
        if (turn >= 15)
            console.log(
                `turn ${turn} (${Date.now() - began} ms): ${view.count} messages, first ${view.shape[0]}, histories ${view.histories}, system ${system.length} bytes, holds the block of memory: ${system.includes("<project-memory") || system.includes("eidnara-memory")}, counters ${JSON.stringify(await h.host.backendCounters())}`,
            );
        if (turn >= 16) console.log(`  last passes: ${JSON.stringify(h.readRustPasses().slice(-2))}`);
    }
    console.log("--- the plugin's log, its last lines that name a pass or a wait:");
    console.log(h.diagnosticLog().split("\n").filter((line) => /declin|wait|deadline|timeout|fail|emergency|bare|unchanged/i.test(line)).slice(-14).join("\n").slice(0, 4000));
    await h.host.releaseBlockedBackendCall();
} finally {
    await h.dispose();
    process.exit(0);
}
