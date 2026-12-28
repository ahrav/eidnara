// 05c-fold-oc: the fold again in OpenCode, once the lab's leaked harness processes no longer hold the daemon's
// connections. The scripted extractor still gives no answer for the messages of 06-waiting and answers the rest.
import { waitFor } from "@LAB@/lib.ts";
import * as plan from "@LAB@/plan.ts";

export default async function (ctx: any) {
    const live = ctx.product.peers.live;
    const lines = plan.rules("ocg", 6);
    ctx.captures = [...ctx.captures, ...lines.map((line) => line.capture)];
    const real = ctx.captures as any[];
    (globalThis as any).__h184Captures = {
        filter(test: (capture: any) => boolean) {
            if (test({ quote: "piw0" }) || test({ quote: "ocw0" })) throw new Error("h184: the scripted extractor gives no answer");
            return real.filter(test);
        },
    };
    const talk = ctx.ocTalkA;
    const sessionId = await talk.open();
    const identity = talk.identity(sessionId);
    for (const text of plan.texts(lines)) await talk.prompt(text);
    live.conversationInputTokens = 3_000;
    for (let turn = 1; turn <= 10; turn += 1) await talk.prompt(`history turn ${turn} of ocg: ${"ballast words ".repeat(400)}`);
    live.conversationInputTokens = 27_000;
    await talk.prompt(`history trigger of ocg: ${"ballast words ".repeat(400)}`);
    live.conversationInputTokens = 500;
    await talk.prompt("history follow-up of ocg");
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
    await talk.prompt("after the fold of ocg: what is left to do here?");
    return { sessionId, segments: status.history_segment_count, summarizer: status.history_summarizer };
}
