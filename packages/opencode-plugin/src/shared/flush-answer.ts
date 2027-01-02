import { isRecord } from "./record-type-guard";

/**
 * How long `/eidnara-flush`, an empty list of memories, the notice at a refusal and Pi's look for what the session's
 * summaries took, at each turn's end and at an opening, wait for their `session.status`. That
 * read shares the session's lane with a running wrapup and would otherwise get a wrapup's whole time. It shares it with
 * the session's next request as well, which waits behind it, and longer where the daemon does not answer the cancel of a
 * read that ran out of time.
 */
export const FLUSH_STATUS_TIMEOUT_MS = 2_000;

/** Whether one of the last runs that the daemon names has published summaries that no request holds yet. */
function hasWaitingSummaries(status: Record<string, unknown>): boolean {
    const summarizer = status.history_summarizer;
    const runs = isRecord(summarizer) ? summarizer.recent_firings : undefined;
    if (!Array.isArray(runs)) return false;
    return runs.some(
        (run) =>
            isRecord(run) &&
            isRecord(run.outcome) &&
            run.outcome.kind === "published" &&
            typeof run.outcome.sequence === "number" &&
            typeof run.activated_at_ms !== "number",
    );
}

/**
 * What `/eidnara-flush` answers. The daemon takes every flush and names nothing that waits, so the
 * answer comes from `status`, a `session.status` read ahead of the flush; `undefined` where that
 * read failed.
 */
export function flushAnswer(
    flushed: Record<string, unknown>,
    status: Record<string, unknown> | undefined,
): { waited: boolean; text: string } {
    const nothing = { waited: false, text: "No pending operations to flush." };
    if (flushed.armed === false) return nothing;
    const drops = status?.pending_drop_count;
    if (status === undefined || typeof drops !== "number") {
        return {
            waited: true,
            text: "Flushed: your next message takes in what it can of whatever was waiting. It could not be counted.",
        };
    }
    const waiting: string[] = [];
    // One run can publish several, so they are not counted.
    if (hasWaitingSummaries(status)) {
        waiting.push("newer summaries of older turns");
    } else if (status.pending_m1_delta === true) {
        waiting.push("an update of its summaries, memory or notes");
    }
    if (drops > 0) waiting.push(`${drops} dropped ${drops === 1 ? "part" : "parts"}`);
    if (waiting.length === 0) return nothing;
    // A part that is still protected stays back, so the answer promises none of them by number.
    return {
        waited: true,
        text: `Flushed: ${waiting.join(" and ")} waited. Your next message takes in what it can of that.`,
    };
}
