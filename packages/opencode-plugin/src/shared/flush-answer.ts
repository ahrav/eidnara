import { isRecord } from "./record-type-guard";

/** Published summaries that no request holds yet, among the last runs that the daemon names. */
function waitingSummaries(status: Record<string, unknown>): number {
    const summarizer = status.history_summarizer;
    const runs = isRecord(summarizer) ? summarizer.recent_firings : undefined;
    if (!Array.isArray(runs)) return 0;
    return runs.filter(
        (run) =>
            isRecord(run) &&
            isRecord(run.outcome) &&
            run.outcome.kind === "published" &&
            typeof run.outcome.sequence === "number" &&
            typeof run.activated_at_ms !== "number",
    ).length;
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
    const summaries = waitingSummaries(status);
    if (summaries > 0) {
        waiting.push(`${summaries} ${summaries === 1 ? "summary" : "summaries"} of older turns`);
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
