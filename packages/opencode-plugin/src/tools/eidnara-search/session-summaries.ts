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
/** For each part behind the results of the memory, of the tokens that those ahead of it leave. */
const MAX_PART_TOKENS = 1_024;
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

/** What one source behind the memories gave to an answer. */
export interface AnswerPart {
    /** Stands ahead of the hits. */
    heading: string;
    /** The best first. */
    hits: readonly string[];
    /** The line for `count` hits that an answer does not show, where it shows `shown`. */
    unshown: (count: number, shown: number) => string;
    /** Stands behind the hits, and by itself where there is none. */
    note?: string;
    /** The place that was not searched after all, by the words that a miss names it with. */
    unsearched?: string;
    /** Stands in the place of the part, whose search failed. */
    failure?: string;
    /** What to do about the failure, where the start check knows it. */
    advice?: string;
}

/** A part that was not asked for. */
export const NO_PART: AnswerPart = { heading: "", hits: [], unshown: () => "" };

/**
 * Never rejects: the results of the memory stand without this part. What a failure says can hold a path or a secret, so
 * it goes to the log, which masks it, and never into an answer.
 */
export async function findSummaries(
    search: SummarySearch,
    request: SummariesRequest,
): Promise<AnswerPart> {
    const part = { heading: HEADING, unshown };
    try {
        return { ...part, hits: hitsOf(await search(request)).slice(0, request.limit) };
    } catch (error) {
        sessionLog(request.sessionId, UNSEARCHED, error);
        const advice = unconfirmedDaemonOf(error);
        return { ...part, hits: [], unsearched: SUMMARIES, failure: UNSEARCHED, advice };
    }
}

/** What a miss calls the place that this part searches. */
export const SUMMARIES = "the summaries of this session";
const UNSEARCHED = "The summaries of this session could not be searched.";

/** The line for `count` hits that an answer does not show. The daemon gives three at the most, so more can exist. */
function unshown(count: number): string {
    const found =
        count === 1
            ? "1 summary of this session was found and is not shown"
            : `${count} summaries of this session were found and are not shown`;
    return `(${found}, for want of room or by the limit. Ask again with sources: ["session"] alone, or with other words.)`;
}

/**
 * At most `places` of the hits of `part`, in at most `room` tokens, under its heading, and a line for the hits that find
 * no place there. One that is too long takes none from a shorter one behind it. The text is empty where the part has
 * nothing to say, and is the least that it says where `places` is 0.
 */
export function renderPart(
    { heading, hits, unshown, note, failure }: AnswerPart,
    room: number,
    places: number,
): { text: string; shown: number } {
    if (failure !== undefined) return { text: failure, shown: 0 };
    const most = Math.min(room, MAX_PART_TOKENS);
    const textOf = (shown: readonly string[]) => {
        const left = hits.length - shown.length;
        return [
            ...(shown.length > 0 ? [heading, ...shown] : []),
            ...(left > 0 ? [unshown(left, shown.length)] : []),
            ...(note === undefined ? [] : [note]),
        ].join("\n\n");
    };
    let shown: string[] = [];
    for (const hit of hits) {
        const more = [...shown, hit];
        if (more.length <= places && estimateTokens(textOf(more)) <= most) shown = more;
    }
    return { text: textOf(shown), shown: shown.length };
}
