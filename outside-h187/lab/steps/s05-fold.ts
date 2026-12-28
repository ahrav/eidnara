// s05-fold: a fold of a long OpenCode session (kind 5: a summary of older turns), after h184's step 05c.
import { waitFor } from "@LAB@/lib.ts";

export default async function (ctx: any) {
    const live = ctx.product.peers.live;
    const talk = ctx.ocTalkA;
    const sessionId = await talk.open();
    const identity = talk.identity(sessionId);
    await talk.prompt("h187foldfirstoc000 the first task of this session is to tidy the fenwick console.");
    live.conversationInputTokens = 3_000;
    for (let turn = 1; turn <= 10; turn += 1) await talk.prompt(`history turn ${turn} of h187foldoc${String(turn).padStart(3, "0")}: ${"ballast words ".repeat(400)}`);
    live.conversationInputTokens = 27_000;
    await talk.prompt(`history trigger of h187foldtrigoc: ${"ballast words ".repeat(400)}`);
    live.conversationInputTokens = 500;
    await talk.prompt("history follow-up of h187foldafteroc");
    let status: any;
    try {
        status = await waitFor(
            "a published history segment",
            async () => {
                const status = await talk.host.contextRequest(identity, { method: "session.status", session_id: sessionId });
                return Number(status.history_segment_count ?? 0) > 0 ? status : undefined;
            },
            150_000,
            () => "",
        );
    } catch (error) {
        return { sessionId, error: String(error).slice(0, 300), status: await talk.host.contextRequest(identity, { method: "session.status", session_id: sessionId }) };
    }
    await talk.prompt("after the fold of h187foldlastoc: what is left to do here?");
    ctx.foldSession = sessionId;
    return { sessionId, segments: status.history_segment_count, summarizer: status.history_summarizer };
}
