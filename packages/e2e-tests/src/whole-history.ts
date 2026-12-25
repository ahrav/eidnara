/**
 * Lists the messages of a conversation that a request to the model holds neither themselves nor
 * under a summary. Such a message is lost to the model, and nothing else tells of it. The list asks
 * whether a message is told, and not how much of it.
 */
import { segmentRanges } from "./pi-runner/rust-fixture";

/** One message of the conversation, as the harness wrote it. */
export interface Held {
    /** The id by which the daemon knows it; empty for one without a block, as OpenCode's compaction row. */
    id: string;
    /** The number in its text, which no other message of the session has. */
    n: number;
    /**
     * Only for the summary with which the harness compacted the conversation by itself: the numbers of
     * the messages that it tells. It stands ahead of the first message that the harness kept.
     */
    tells?: readonly number[];
}

/** A summary that the daemon stores: the range in its heading, and the first and last message under it. */
export interface Segment {
    range: string;
    start: string;
    end: string;
    /** Whether it is an archive, which has no text and which no request shows. */
    archive?: boolean;
}

export interface Request {
    /** The text of each message, in order. */
    texts: string[];
    /** The numbers of the messages of the conversation that it holds themselves. */
    raw: ReadonlySet<number>;
}

/** How Pi begins the text of its own compaction row, whose summary can be a history that Eidnara wrote. */
const PI_COMPACTED =
    "The conversation history before this point was compacted into the following summary:";

/** The daemon names a block of a message by its position behind the id. */
const messageId = (block: string): string => block.replace(/#\d+$/, "");

/** Whether the pass over the request was applied: its first text is then Eidnara's history, empty or not. */
export const isApplied = ({ texts: [first = ""] }: Request): boolean =>
    first.includes("<session-history>") && !first.startsWith(PI_COMPACTED);

/**
 * The numbers of the messages of `talk` under `segments`, by the ids that each row names, since the
 * daemon can number a conversation anew from any message. The harness's own summary is under a
 * segment that begins on it. One that was written before it reaches across its place and knows
 * nothing of it.
 *
 * A window can hold that summary and behind it the newest messages alone. A segment over both has
 * the same two ids as one without the gap, so there it counts for as many messages up to its end as
 * its heading says.
 */
export function numbersUnder(talk: readonly Held[], segments: readonly Segment[]): number[] {
    const at = new Map(talk.map(({ id }, index) => [id, index]));
    return segments.flatMap(({ range, start, end }) => {
        const [from, to] = [at.get(messageId(start)), at.get(messageId(end))];
        if (from === undefined || to === undefined) return [];
        const [first, ...others] = talk.slice(from, to + 1);
        if (!first) return [];
        const [low = 0, high = 0] = range.split("-").map(Number);
        const behind = first.tells ? Math.max(0, others.length - (high - low)) : 0;
        const under = others.slice(behind).filter(({ tells }) => !tells);
        return [first, ...under].map(({ n }) => n);
    });
}

/**
 * The numbers of the messages of `talk` that `request` does not tell. `talk` has the messages that the
 * harness took away as well: its own summary tells them, or a segment does. `stored` is what the
 * daemon holds, oldest first: a row that is older than every one shown was left out on purpose, as
 * the oldest ones are when the history outgrows its budget, and counts too, but for an archive. A
 * placeholder has a heading and counts: it tells the model that something is missing.
 */
export function untold(
    talk: readonly Held[],
    request: Request,
    stored: readonly Segment[],
): number[] {
    const shown = new Set(isApplied(request) ? segmentRanges(request.texts[0] ?? "") : []);
    const oldest = stored.findIndex(({ range }) => shown.has(range));
    const counted = stored.filter(
        ({ range, archive }, index) =>
            !archive && oldest >= 0 && (index < oldest || shown.has(range)),
    );
    const told = new Set([...request.raw, ...numbersUnder(talk, counted)]);
    // From the newest on, since a summary of the harness can tell an older one.
    for (const { n, tells = [] } of [...talk].reverse())
        if (told.has(n)) for (const message of tells) told.add(message);
    // A missing summary shows in the messages that it told, and by its own number where it told none.
    const lost = talk.filter(({ n, tells }) => !told.has(n) && !tells?.length);
    return [...new Set(lost.map(({ n }) => n))];
}

/** `numbers` as `1-3, 7`, in their order. */
export function ranges(numbers: readonly number[]): string {
    const runs: [number, number][] = [];
    for (const n of numbers) {
        const last = runs.at(-1);
        if (last && last[1] + 1 === n) last[1] = n;
        else runs.push([n, n]);
    }
    return runs.map(([from, to]) => (from === to ? `${from}` : `${from}-${to}`)).join(", ");
}
