// day.ts: the simulated day of one harness's long session: the typed sentence, a file read whose result quotes it,
// a note, a memory of the agent's tool, and the day's own correction.
import { captureStatus, kernelRows, settled, waitFor } from "./lib.ts";
import * as plan from "./plan.ts";

const settle = async (talk: any, sessionId: string, waitMs = 240_000) => {
    try {
        return await settled(talk, sessionId, waitMs);
    } catch (error) {
        return `not settled: ${String(error).slice(0, 300)}; ${JSON.stringify(await captureStatus(talk, sessionId).catch((e: unknown) => String(e)))}`;
    }
};

export async function rowsOf(talk: any, sessionId: string): Promise<string[]> {
    const rows = await kernelRows(talk.host, talk.identity(sessionId)).catch((error: unknown) => [{ error: String(error) }]);
    return rows.map((row: any) => JSON.stringify(row).slice(0, 900));
}

export async function day(talk: any, h: plan.Harness): Promise<Record<string, unknown>> {
    const out: Record<string, unknown> = {};
    const started = Date.now();
    const sessionId = await talk.open();
    out.sessionId = sessionId;
    await talk.prompt(plan.sentence(h));
    out.afterSentence = await settle(talk, sessionId);
    await talk.prompt(`Read the file ${plan.filePath(h)} and tell me what it says.`);
    await talk.prompt(plan.noteLine(h));
    await talk.prompt(plan.rememberLine(h));
    out.afterTools = await settle(talk, sessionId);
    await talk.prompt(plan.dayCorrection(h));
    out.afterCorrection = await settle(talk, sessionId);
    out.typedMs = Date.now() - started;
    out.rows = await rowsOf(talk, sessionId);
    return out;
}

// The fold of the long session (after seat h200's s20 and h187's s05): ten long turns, one that the model reports as
// near its limit, and two more.
export async function foldOne(ctx: any, talk: any, sessionId: string, tag: string): Promise<Record<string, unknown>> {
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

export { settle };
