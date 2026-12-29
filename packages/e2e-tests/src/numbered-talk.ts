/**
 * A conversation whose every message has a number of its own in its text, and a summarizer that hands the numbers on.
 * Whether a request tells a message is then a matter of its text alone: the number stands in it once, in the message
 * itself or in a summary. No id of a harness and no row of a store is asked, so it holds for a plugin and a daemon of any
 * release.
 */
import { type Caller, type ConverseRequest, scriptedSummary } from "./bedrock-peer/answers";
import { PI_COMPACTED } from "./whole-history";

const NUMBER = /\(m(\d{4})\)/g;

export const numbered = (n: number): string => `(m${String(n).padStart(4, "0")})`;

/** The numbers in `text`, each as often as it stands there. */
export const numbersIn = (text: string): number[] =>
    [...text.matchAll(NUMBER)].map((match) => Number(match[1]));

/** The numbers that the summaries in a request hand on. */
export const foldedIn = (messages: string): number[] =>
    [...messages.matchAll(/<(session-history(?:-since)?)>[\s\S]*?<\/\1>/g)].flatMap(([block]) =>
        numbersIn(block),
    );

/** The numbers of the messages that a summarizer's request asks it to fold. */
export function numbersToFold(messages: string): number[] {
    const start = messages.indexOf("<new_messages>");
    const end = messages.indexOf("</new_messages>", start);
    return start < 0 || end < 0 ? [] : numbersIn(messages.slice(start, end));
}

/** The peer's words: to a numbered prompt the next number, and to a summarizer's request the numbers of each range. */
export function numberedAnswer(caller: Caller, request: ConverseRequest): string | undefined {
    if (caller === "conversation" && !request.system.includes("You are a title generator")) {
        const last = numbersIn(request.lastUser).at(-1);
        return last === undefined ? undefined : `${numbered(last + 1)} Noted.`;
    }
    if (caller !== "history_summarizer") return undefined;
    return scriptedSummary(request.messages)?.replace(
        /<p1>([\s\S]*?)<\/p1><p2>[\s\S]*?<\/p2><p3>[\s\S]*?<\/p3>/g,
        (_, text: string) => {
            const told = `It was told: ${numbersIn(text).map(numbered).join(" ")}`;
            return `<p1>${told}</p1><p2>${told}</p2><p3>${told}</p3>`;
        },
    );
}

/** `numbers` in order, as `1-3, 7`. */
export function asRanges(numbers: Iterable<number>): string {
    const runs: [number, number][] = [];
    for (const n of [...new Set(numbers)].sort((a, b) => a - b)) {
        const run = runs.at(-1);
        if (run && run[1] === n - 1) run[1] = n;
        else runs.push([n, n]);
    }
    return runs.map(([from, to]) => (from === to ? `${from}` : `${from}-${to}`)).join(", ");
}

/** Which of `numbers` stand there more than once. */
export function repeated(numbers: readonly number[]): number[] {
    const seen = new Set<number>();
    return numbers.filter((n) => seen.size === seen.add(n).size);
}

/**
 * What is wrong with a request that ends on message `last`, or nothing: a number that it lacks, or has twice.
 *
 * Pi's own row of an eviction keeps the last message under its summaries in view, since the next pass begins there. A
 * request that no pass has prepared holds that one beside the summary.
 */
export function faultsOf(messages: string, last: number): string[] {
    const numbers = numbersIn(messages);
    const held = new Set(numbers);
    const missing = Array.from({ length: last }, (_, at) => at + 1).filter((n) => !held.has(n));
    const keptByPi = messages.includes(PI_COMPACTED) ? Math.max(...foldedIn(messages)) : undefined;
    const twice = repeated(numbers).filter((n) => n !== keptByPi);
    return [
        ...(missing.length > 0 ? [`lacks ${asRanges(missing)}`] : []),
        ...(twice.length > 0 ? [`has twice ${asRanges(twice)}`] : []),
    ];
}
