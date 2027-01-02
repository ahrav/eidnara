// h717: what a session is asked before and behind each act, and how two askings are compared.
import { Session } from "./session";
import { Entry } from "./scene";
import { sha256 } from "./lib";

/** The fixed questions of one workspace: searches for its mark and for words of its kinds, and a Read of each key. */
export async function battery(session: Session, entries: Entry[], mark: string): Promise<string[]> {
    const lines: string[] = [];
    const queries = [
        mark,
        `${mark} harbor ferry hull gate pier buoy`,
        "tabs tea meetings spaces",
        "wmark tmark",
        "caprecord quay agreed",
        "Fähre 港は六時に開きます ⚓ الميناء",
        "winch code safe chart",
        "plain authored typed corrected twohands capcorr retired corrret",
        "ownana ownanacorr ownanaret ownbea kindmodel kindclassifier kinduser",
        "deutsch nihongo emoji combining arabic controls longtext maskedtext finding freecat erasedtext",
    ];
    for (const [index, query] of queries.entries()) lines.push((await session.find(`f-${index}`, query)).raw);
    for (const entry of entries) lines.push((await session.read(`r-${entry.name}`, entry.key, entry.last.revision)).raw);
    return lines;
}

/** Asks until two askings in a row are equal, at most `most` times, and gives the last with the count of askings. */
export async function settled(session: Session, entries: Entry[], mark: string, most = 20): Promise<{ lines: string[]; asked: number }> {
    let before = await battery(session, entries, mark);
    for (let asked = 2; asked <= most; asked++) {
        await Bun.sleep(150);
        const lines = await battery(session, entries, mark);
        if (lines.join("\n") === before.join("\n")) return { lines, asked };
        before = lines;
    }
    return { lines: before, asked: most };
}

export interface Diff {
    lines: number;
    differing: number;
    bytes: number;
    first?: [string, string];
}
export function diff(before: string[], behind: string[]): Diff {
    let differing = 0;
    let bytes = 0;
    let first: [string, string] | undefined;
    const most = Math.max(before.length, behind.length);
    for (let at = 0; at < most; at++) {
        const [a, b] = [before[at] ?? "", behind[at] ?? ""];
        if (a === b) continue;
        differing += 1;
        const long = Math.max(a.length, b.length);
        for (let i = 0; i < long; i++) if (a[i] !== b[i]) bytes += 1;
        first ??= [a, b];
    }
    return { lines: most, differing, bytes, first };
}
export const print = (lines: string[]) => sha256(lines.join("\n")).slice(0, 16);

/** Counts by outcome: found results over the searches, and Read outcomes. */
export function tally(lines: string[]): string {
    let results = 0;
    const reads: Record<string, number> = {};
    const reports: Record<string, number> = {};
    for (const line of lines) {
        const value = JSON.parse(line);
        if (Array.isArray(value.results)) {
            results += value.results.length;
            for (const report of value.sources ?? []) {
                const word = `${report.outcome}${report.freshness ? "/" + report.freshness : ""}${report.gap ? "/" + report.gap : ""}`;
                reports[word] = (reports[word] ?? 0) + 1;
            }
        } else {
            const word = value.outcome ?? value.refusal ?? "?";
            reads[word] = (reads[word] ?? 0) + 1;
        }
    }
    return `results ${results}; reports ${JSON.stringify(reports)}; reads ${JSON.stringify(reads)}`;
}
