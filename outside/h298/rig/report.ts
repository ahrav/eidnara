// Seat h298 rig, part 3: the report of a cell, what the model's requests held, and what the daemon's summarizer was shown.
import { existsSync, readFileSync } from "node:fs";
import { MARK, type Scan } from "./lib";

export interface Report {
    harness: "pi" | "oc";
    tag: string;
    arm: "L" | "U";
    steps: string[];
    commit: string;
    notes: string[];
    scans: Record<string, Scan>;
    /** Marks by letter: in every request to the session's model, in the last one, and inside its <session-history>. */
    requests: Record<string, unknown>;
    /** Marks by letter that the daemon's summarizer was shown, over all its requests, and how many requests. */
    summarizer: Record<string, unknown>;
    state: Record<string, unknown>;
    failed?: boolean;
}

export function lettersOf(text: string, tag: string): Record<string, number> {
    const words = new Set([...text.matchAll(MARK)].filter((hit) => hit[2] === tag).map((hit) => hit[0]));
    const letters: Record<string, number> = {};
    for (const word of words) letters[word[4] as string] = (letters[word[4] as string] ?? 0) + 1;
    return letters;
}

export function requestsFound(bodies: Array<Record<string, unknown>>, tag: string): Record<string, unknown> {
    const historyOf = (body: Record<string, unknown> | undefined) => {
        const text = JSON.stringify(body?.messages ?? []);
        const at = text.indexOf("<session-history>");
        const end = text.indexOf("</session-history>");
        return at < 0 ? "" : text.slice(at, end < 0 ? undefined : end);
    };
    const last = JSON.stringify(bodies.at(-1)?.messages ?? []);
    const history = historyOf(bodies.at(-1));
    // The block of summaries in every request of the session: the marks that any of them held, and how many requests
    // held a listed tool's own word in it.
    const histories = bodies.map(historyOf);
    const withListed = histories.filter((text) => {
        const letters = lettersOf(text, tag);
        return (letters.w ?? 0) + (letters.f ?? 0) > 0;
    });
    return {
        count: bodies.length,
        last: lettersOf(last, tag),
        lastHistory: lettersOf(history, tag),
        lastHistoryChars: history.length,
        lastSystem: lettersOf(JSON.stringify(bodies.at(-1)?.system ?? ""), tag),
        historyAny: lettersOf(histories.join("\n"), tag),
        requestsWithListedInHistory: withListed.length,
        longestHistoryChars: Math.max(0, ...histories.map((text) => text.length)),
    };
}

export function summarizerShown(dumpPath: string, tag: string): Record<string, unknown> {
    if (!existsSync(dumpPath)) return { requests: 0, shown: {} };
    const lines = readFileSync(dumpPath, "utf8").split("\n").filter((line) => line.length > 0);
    return { requests: lines.length, shown: lettersOf(lines.join("\n"), tag) };
}
