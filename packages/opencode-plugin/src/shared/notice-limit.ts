/** The most words of a notice that comes by itself. OpenCode shows one for twenty seconds, at some four words a second. */
export const MAX_NOTICE_WORDS = 75;

const REST = "Eidnara's log has the rest.";

/** A sentence of a notice, or a few that say nothing apart. Of two, the one with the lower `rank` stays. */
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
 * where the others stand. Whoever shows it writes {@link wholeNotice} to the log.
 */
export function fitNotice(parts: readonly NoticePart[]): string {
    const whole = wholeNotice(parts);
    if (wordsIn(whole) <= MAX_NOTICE_WORDS) return whole;
    let room = MAX_NOTICE_WORDS - wordsIn(REST);
    const kept = new Set<NoticePart>();
    for (const part of [...parts].sort((left, right) => left.rank - right.rank)) {
        const words = wordsIn(part.text);
        if (words > room) continue;
        kept.add(part);
        room -= words;
    }
    return [...parts.filter((part) => kept.has(part)).map(({ text }) => text), REST].join(" ");
}
