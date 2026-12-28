// s20-fold: the person works on in the two sessions in which the values were pasted, until Eidnara folds each
// (after seat h187's s05 and p05): ten long turns, one turn that the model reports as near its limit, and two more.
import { waitFor } from "/home/tsw/research/outside/lab/src/lib.ts";

async function foldOne(ctx: any, talk: any, sessionId: string, tag: string): Promise<Record<string, unknown>> {
    const live = ctx.product.peers.live;
    const identity = talk.identity(sessionId);
    live.conversationInputTokens = 3_000;
    for (let turn = 1; turn <= 10; turn += 1) await talk.prompt(`Work log ${turn} of the ${tag} afternoon: ${"ballast words ".repeat(400)}`);
    live.conversationInputTokens = 27_000;
    await talk.prompt(`Work log 11 of the ${tag} afternoon: ${"ballast words ".repeat(400)}`);
    live.conversationInputTokens = 500;
    await talk.prompt(`A short question of the ${tag} afternoon: where were we?`);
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
        live.conversationInputTokens = 10;
        return { sessionId, error: String(error).slice(0, 300), status: await talk.host.contextRequest(identity, { method: "session.status", session_id: sessionId }).catch((e: unknown) => String(e)) };
    }
    await talk.prompt(`After the fold of the ${tag} afternoon: what is left to do here?`);
    live.conversationInputTokens = 10;
    return { sessionId, segments: status.history_segment_count, summarizer: status.history_summarizer };
}

export default async function (ctx: any) {
    const out: Record<string, unknown> = {};
    out.pi = await foldOne(ctx, ctx.piTalkA, ctx.piSessionA, "pi");
    out.piSaid = [...ctx.piTalkA.said];
    out.oc = await foldOne(ctx, ctx.ocTalkA, ctx.ocSessionA, "oc");
    return out;
}
