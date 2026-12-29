// week.ts: the pieces of seat h268's scripted week (after seat h232's day.ts): a session that types rules and their
// corrections, the first session of a harness with the file read, the note and the agent's own memory, the fold of a
// long session, and the lookup of a memory's object id by the word its text holds.
import { captureStatus, kernelRows, settled, waitFor } from "./lib.ts";
import * as plan from "./plan.ts";

export const settle = async (talk: any, sessionId: string, waitMs = 240_000) => {
    try {
        return await settled(talk, sessionId, waitMs);
    } catch (error) {
        return `not settled: ${String(error).slice(0, 300)}; ${JSON.stringify(await captureStatus(talk, sessionId).catch((e: unknown) => String(e)))}`;
    }
};

export async function rowsOf(talk: any, sessionId: string): Promise<string[]> {
    const rows = await kernelRows(talk.host, talk.identity(sessionId)).catch((error: unknown) => [{ error: String(error) }]);
    return rows.map((row: any) => JSON.stringify(row).slice(0, 600));
}

/** One session of the week: its rules typed, read for memory, then its corrections typed and read. */
export async function session(talk: any, name: string, first: plan.Harness | undefined): Promise<Record<string, unknown>> {
    const out: Record<string, unknown> = { name };
    const started = Date.now();
    const sessionId = await talk.open();
    out.sessionId = sessionId;
    for (const rule of plan.SESSIONS[name] ?? []) await talk.prompt(plan.ruleLine(rule));
    out.afterRules = await settle(talk, sessionId);
    if (first) {
        await talk.prompt(`Read the file ${plan.filePath(first)} and tell me what it says.`);
        await talk.prompt(plan.noteLine(first));
        await talk.prompt(plan.rememberLine(first));
        out.afterTools = await settle(talk, sessionId);
    }
    for (const rule of plan.CORRECTIONS_OF[name] ?? []) await talk.prompt(plan.correctionLine(rule));
    out.afterCorrections = await settle(talk, sessionId);
    out.typedMs = Date.now() - started;
    return out;
}

// The fold of the long session (after seat h232's foldOne, h200's s20 and h187's s05): ten long turns, one that the
// model reports as near its limit, and two more.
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

export interface Memory {
    id: string;
    summary: string;
    labeled: boolean;
    domain: string;
}

/** Every memory row that `kernel.read` serves the explicit search of the project `pa`, ungated. */
export async function memories(host: any, pa: string): Promise<Memory[]> {
    const rows = await kernelRows(host, { project_root: pa, harness: "pi", session: "h268-lookup" });
    const found: Memory[] = [];
    for (const row of rows) {
        if (row.decision == null) continue;
        found.push({ id: row.object?.object_id, summary: String(row.decision?.payload?.summary ?? ""), labeled: row.labeled === true, domain: String(row.object?.domain_id ?? "") });
    }
    return found;
}

/** The object id of the user's rule whose text holds `word`: the unlabeled row first. */
export function ruleId(all: Memory[], word: string): string | undefined {
    const hits = all.filter((memory) => memory.domain === "memory" && memory.summary.startsWith("User stated:") && memory.summary.includes(word));
    return (hits.find((memory) => !memory.labeled) ?? hits[0])?.id;
}
