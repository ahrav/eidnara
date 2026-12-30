/**
 * Seat h332: a drop in a real `opencode serve`, with and without an undo of the turn that asked for it. The model
 * drops its second answer with `eidnara_reduce` in turn 4. With `undo`, the user then takes turn 4 back (OpenCode's
 * revert to that turn's prompt) and writes another prompt. Turns under pressure follow until a pass writes the request
 * anew. It prints, for each request, whether the dropped answer is still in it, and the daemon's count of queued drops.
 *
 * With `near` the dropped answer is the third, the newest ahead of turn 4, and the turns behind it are short, so that
 * a fold leaves that answer in the request and the drop shows by itself.
 *
 * Run from packages/e2e-tests: bun outside-h332/oc-serve-drop.ts undo|keep [near]
 */
import { RustTestHarness } from "../src/rust-harness";

const undo = process.argv[2] !== "keep";
const near = process.argv[3] === "near";
const h = await RustTestHarness.create({
    modelContextLimit: 30_000,
    eidnaraConfig: {
        execute_threshold_percentage: 25,
        protected_tags: 1,
        history_summarizer: { model: "fixture/deterministic" },
    },
});
const TARGET = near ? "assistant reply 3" : "assistant reply 2";
/** The prompt that the target answers. While it stands in the request itself, no summary has covered the target. */
const AHEAD = near ? "turn 3: " : "turn 2: ";
/** Whether the last request of the conversation still holds the first answer's text, and whether it holds a call of the tool. */
const look = async (label: string, sessionId: string) => {
    const wire = h.lastMainWireSerialized();
    const status = (await h.host.primaryStatus(sessionId, h.env.workdir, "session.status")) as { pending_drop_count?: number };
    const held = new RegExp(`§\\d+§ ${TARGET}\\b`).test(wire);
    const ahead = new RegExp(`§\\d+§ ${AHEAD}`).test(wire);
    const marks = [...new Set(wire.match(/\[dropped §\d+§\]/g) ?? [])];
    console.log(
        `${label}: the answer to drop ${held ? "is in the request" : marks.length > 0 ? `is out of the request (in it stands ${marks.join(" ")})` : "is out of the request"}, a call of eidnara_reduce ${wire.includes("eidnara_reduce") && wire.includes('"tool_use"') ? "stands in it" : "stands in it nowhere"}, the prompt it answers ${ahead ? "stands in the request" : "is under a summary or gone"}, queued drops ${status.pending_drop_count ?? 0}, ${h.lastMainWireBytes()} B`,
    );
};
try {
    const sessionId = await h.createSession();
    for (let i = 1; i <= 3; i += 1) {
        h.mock.setDefault({ text: `assistant reply ${i}`, usage: { input_tokens: 2_000 * i, output_tokens: 20, cache_creation_input_tokens: 1_000 } });
        await h.sendPrompt(sessionId, `turn ${i}: ${h.ballast(1_500)}`);
    }
    await Bun.sleep(500);
    // The newest answer gets its tag in the request of the turn behind it, so `near` reads the tag there.
    let tag = near ? 0 : Number(new RegExp(`§(\\d+)§ ${TARGET}\\b`).exec(h.lastMainWireSerialized())?.[1]);
    if (!near && !(tag > 0)) throw new Error("the answer to drop has no tag in the request");
    let asked = false;
    h.mock.addMatcher((body) => {
        if (asked || !JSON.stringify(body.system ?? "").includes("## Eidnara")) return null;
        const name = (Array.isArray(body.tools) ? body.tools : [])
            .map((tool) => String((tool as { name?: unknown }).name ?? ""))
            .find((each) => /eidnara_reduce/.test(each));
        if (!name) return null;
        if (near) tag = Number(new RegExp(`§(\\d+)§ ${TARGET}\\b`).exec(JSON.stringify(body.messages))?.[1]);
        if (!(tag > 0)) return null;
        asked = true;
        return {
            content: [{ type: "tool_use", id: `toolu_reduce_${Date.now()}`, name, input: { drop: String(tag) } }],
            stop_reason: "tool_use",
            usage: { input_tokens: 8_000, output_tokens: 20, cache_creation_input_tokens: 1_000 },
        };
    });
    h.mock.setDefault({ text: "assistant reply 4", usage: { input_tokens: 2_000, output_tokens: 20, cache_creation_input_tokens: 1_000 } });
    await h.sendPrompt(sessionId, `turn 4, drop an answer: ${h.ballast(200)}`);
    if (!asked) throw new Error("the model did not ask for the drop");
    await look(`turn 4, the model asked to drop §${tag}§`, sessionId);
    if (undo) {
        const messages = await h.listMessages(sessionId);
        const users = messages.filter((message) => message.info?.role === "user");
        const fourth = users[3]?.info?.id;
        if (!fourth) throw new Error("the prompt of turn 4 was not found");
        await h.revertMessage(sessionId, fourth);
        console.log(`the user took turn 4 back (revert to ${fourth}); OpenCode holds ${(await h.listMessages(sessionId)).length} messages`);
    }
    for (let i = 5; i <= 10; i += 1) {
        h.mock.setDefault({ text: `pressure ${i}`, usage: { input_tokens: 3_000 * i, output_tokens: 20, cache_creation_input_tokens: 2_000 } });
        await h.sendPrompt(sessionId, `turn ${i}: ${h.ballast(near ? 60 : 2_500)}`);
        await Bun.sleep(400);
        await look(`turn ${i}`, sessionId);
    }
} finally {
    await h.dispose();
}
process.exit(0);
