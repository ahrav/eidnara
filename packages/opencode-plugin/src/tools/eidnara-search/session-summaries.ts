/**
 * The `session` source of `eidnara_search`: the summaries that the daemon stores of this session, those among them that a
 * request does not hold any more.
 */

import { unconfirmedDaemonOf } from "../../shared/host-lifecycle/unconfirmed-daemon";
import { sessionLog } from "../../shared/logger";
import { estimateTokens } from "../../shared/token-estimator";
import { boundDynamicField, continueLines, truncateUtf8Bytes } from "./bounds";

export interface SummariesRequest {
    sessionId: string;
    projectRoot: string;
    query: string;
    limit: number;
    signal?: AbortSignal;
}

/** Sends one {@link summariesCall} to the daemon, over the route of the session that asks. */
export type SummarySearch = (request: SummariesRequest) => Promise<unknown>;

/** The answer waits for this part no longer. A store of some thousand summaries is read in a fraction of it. */
const SUMMARIES_TIMEOUT_MS = 5_000;
export const MAX_SUMMARIES = 3;
/** For the whole part, of the tokens that the results of the memory leave. */
const MAX_SUMMARIES_TOKENS = 1_024;
/** The daemon cuts the text of a hit to some 1,200 bytes. */
const MAX_SUMMARY_BYTES = 1_400;

/** The daemon gives the text as it was stored, without what a later summary corrects in it. */
const HEADING =
    "A model wrote these summaries. A later message can have changed what they say, and then the later one holds.";

/**
 * The daemon's own search over a session's summaries and notes, asked for the summaries alone and by words. A daemon that
 * does not know `match` looks for the query as one piece and answers with notes too, which `hitsOf` leaves out.
 */
export function summariesCall({ sessionId, projectRoot, query, limit, signal }: SummariesRequest) {
    return {
        sessionId,
        projectRoot,
        method: "eidnara_search" as const,
        timeoutMs: SUMMARIES_TIMEOUT_MS,
        body: { name: "eidnara_search", arguments: { query, limit, match: "words" } },
        ...(signal ? { signal } : {}),
    };
}

function record(value: unknown): Record<string, unknown> | undefined {
    return value !== null && typeof value === "object"
        ? (value as Record<string, unknown>)
        : undefined;
}

/** Each hit of the daemon's answer as a block of text. Throws where the answer is none. */
function hitsOf(response: unknown): string[] {
    const outer = record(response);
    const answer = record(outer?.result) ?? outer;
    const part = Array.isArray(answer?.content) ? record(answer.content[0]) : undefined;
    if (typeof part?.text !== "string") throw new Error("the daemon gave no answer to read");
    if (answer?.isError === true) throw new Error(part.text);
    const hits: unknown = JSON.parse(part.text);
    if (!Array.isArray(hits)) throw new Error("the daemon gave no list");
    return hits.flatMap((entry: unknown) => {
        const { source, title, snippet, messages } = record(entry) ?? {};
        if (typeof source !== "string" || !source.startsWith("history_segment_")) return [];
        if (typeof title !== "string" || typeof snippet !== "string") return [];
        const range = Array.isArray(messages) ? `[messages ${messages.join("-")}] ` : "  ";
        return [
            `${range}${continueLines(boundDynamicField(title))}\n  ${continueLines(truncateUtf8Bytes(snippet, MAX_SUMMARY_BYTES))}`,
        ];
    });
}

/** What a search of the summaries gave: its hits, the best first, or that it failed, with what to do where the start check knows it. */
export type FoundSummaries = readonly string[] | { readonly hasFailed: true; advice?: string };

/** What a {@link SummarySearch} answers, and a search has, where no summary was looked at. It is told by its identity. */
export const UNASKED: readonly string[] = [];

/**
 * Never rejects: the results of the memory stand without this part. What a failure says can hold a path or a secret, so
 * it goes to the log, which masks it, and never into an answer.
 */
export async function findSummaries(
    search: SummarySearch,
    request: SummariesRequest,
): Promise<FoundSummaries> {
    try {
        const answer = await search(request);
        return answer === UNASKED ? UNASKED : hitsOf(answer).slice(0, request.limit);
    } catch (error) {
        sessionLog(request.sessionId, UNSEARCHED, error);
        return { hasFailed: true, advice: unconfirmedDaemonOf(error) };
    }
}

export const UNSEARCHED = "The summaries of this session could not be searched.";

/** The line for `count` hits that an answer does not show. The daemon gives three at the most, so more can exist. */
function unshown(count: number): string {
    const found =
        count === 1
            ? "1 summary of this session was found and is not shown"
            : `${count} summaries of this session were found and are not shown`;
    return `(${found}, for want of room or by the limit. Ask again with sources: ["session"] alone, or with other words.)`;
}

/** What `found` takes at the least. It is kept free ahead of the results of the memory, so no loss goes unsaid. */
export function leastTokens(found: FoundSummaries): number {
    if ("hasFailed" in found) return estimateTokens(UNSEARCHED);
    return found.length === 0 ? 0 : estimateTokens(unshown(found.length));
}

/**
 * At most `places` of what is `found`, in at most `room` tokens, under a heading, and a line for the hits that find no
 * place there. One that is too long takes none from a shorter one behind it. Empty where nothing is found.
 */
export function renderSummaries(found: FoundSummaries, room: number, places: number): string {
    if ("hasFailed" in found) return UNSEARCHED;
    const most = Math.min(room, MAX_SUMMARIES_TOKENS);
    const textOf = (shown: readonly string[]) => {
        const parts = shown.length > 0 ? [HEADING, ...shown] : [];
        const left = found.length - shown.length;
        return [...parts, ...(left > 0 ? [unshown(left)] : [])].join("\n\n");
    };
    let shown: string[] = [];
    for (const hit of found) {
        const more = [...shown, hit];
        if (more.length <= places && estimateTokens(textOf(more)) <= most) shown = more;
    }
    return textOf(shown);
}
