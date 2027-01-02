// Outside seat h720: the recipe of a live fold in a real OpenCode over the fixture daemon, at the tip.
// Run from packages/e2e-tests: bun outside-h720/explore-oc.ts
import { RustTestHarness } from "../src/rust-harness";
import { type Json, numberOf, requestView, textOf } from "./lib";

const TOKENS = Number(process.argv[2] ?? 300);
const TURNS = Number(process.argv[3] ?? 16);
const h = await RustTestHarness.create({
    modelContextLimit: 30_000,
    eidnaraConfig: {
        history_summarizer: { model: "fixture/deterministic" },
        execute_threshold_percentage: 25,
        protected_tags: 1,
    },
});
let input = 1_000;
const fill = h.ballast(TOKENS);
h.mock.addMatcher((body) => {
    if (!JSON.stringify(body.system ?? "").includes("## Eidnara")) return null;
    const messages = (body.messages ?? []) as Json[];
    const last = [...messages].reverse().find((message) => message.role === "user" && numberOf(message) !== undefined);
    const n = last ? (numberOf(last) as number) : 0;
    return { text: `${fill} message ${n + 1} body`, usage: { input_tokens: input, output_tokens: 20 } };
});
try {
    const sessionId = await h.createSession();
    const identity = { project_root: h.env.workdir, harness: "opencode", session: sessionId };
    console.log(`dataDir ${h.env.dataDir} (${h.env.dataDir.length} bytes)`);
    for (let turn = 1; turn <= TURNS + 4; turn += 1) {
        input = turn >= TURNS && turn <= TURNS + 1 ? 27_000 : 1_000;
        await h.host.scriptCases(Array.from({ length: 8 }, () => "filler:1"));
        const began = Date.now();
        await h.sendPrompt(sessionId, `${fill} message ${2 * turn - 1} body`);
        for (const end = Date.now() + 30_000; await h.host.historySummarizerLive(); await Bun.sleep(10))
            if (Date.now() > end) throw new Error("a summary did not end");
        const view = requestView(h.lastMainMessages());
        const status = (await h.host.contextRequest(identity, {
            method: "session.status",
            session_id: sessionId,
            include_history_segments_after_seq: -1,
        })) as Json;
        const segments = ((status.history_segments ?? []) as Json[]).map(
            (row) => `${row.sequence}:${row.start_message}-${row.end_message}@${row.end_message_id}`,
        );
        console.log(
            `turn ${turn} (${Date.now() - began} ms, says ${input}): ${view.count} msgs; ranges ${view.ranges.join(",") || "-"}; raw ${view.raw[0]}..${view.raw.at(-1)} (${view.raw.length}); shape ${view.shape.slice(0, 4).join(" ")}; segments ${segments.join(" ") || "none"}`,
        );
    }
    const first = h.lastMainMessages()[0];
    console.log(`first message: ${textOf(first).slice(0, 400).replaceAll("\n", "\\n")}`);
    const list = await h.listMessages(sessionId);
    console.log(`messages in OpenCode: ${list.length}; ids ${list.slice(0, 3).map((m) => m.info?.id).join(",")}`);
} finally {
    await h.dispose();
    process.exit(0);
}
