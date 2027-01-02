/** The most words of a notice that comes by itself. OpenCode shows one for twenty seconds, at some four words a second. */
export const MAX_NOTICE_WORDS = 75;

export const REST = "Eidnara's log has the rest.";

/** The title of the notice on a new store, the one notice by itself whose title OpenCode's terminal shows. */
export const NEW_STORE_TITLE = "Eidnara began a new store";

/** A sentence of a notice, or a few that say nothing apart. None stays where one of a lower `rank` finds no room. */
export interface NoticePart {
    readonly text: string;
    readonly rank: number;
}

export const wordsIn = (text: string): number => text.trim().split(/\s+/).length;

export const wholeNotice = (parts: readonly NoticePart[]): string =>
    parts.map(({ text }) => text).join(" ");

/** Whether {@link fitNotice} keeps each of `parts` up to `rank`. */
export const keepsUpTo = (parts: readonly NoticePart[], rank: number): boolean =>
    wordsIn(wholeNotice(parts.filter((part) => part.rank <= rank))) + wordsIn(REST) <=
    MAX_NOTICE_WORDS;

/**
 * The notice as a user is shown it: all of `parts` in their order, or those of the lowest ranks that fit and a word on
 * where the others stand. Once one finds no room, none of a higher rank is shown: a shorter way behind a longer one can
 * be the way that sends a text past a gateway. Whoever shows it writes {@link wholeNotice} to the log.
 */
export function fitNotice(parts: readonly NoticePart[]): string {
    const whole = wholeNotice(parts);
    if (wordsIn(whole) <= MAX_NOTICE_WORDS) return whole;
    let room = MAX_NOTICE_WORDS - wordsIn(REST);
    let last = Number.POSITIVE_INFINITY;
    const kept = new Set<number>();
    for (const [at, { text, rank }] of [...parts.entries()].sort(
        ([, left], [, right]) => left.rank - right.rank,
    )) {
        if (rank > last) break;
        const words = wordsIn(text);
        if (words > room) last = rank;
        else {
            kept.add(at);
            room -= words;
        }
    }
    return [...parts.filter((_, at) => kept.has(at)).map(({ text }) => text), REST].join(" ");
}
