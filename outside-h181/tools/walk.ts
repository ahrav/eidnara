// walk.ts: the walk of one binding's memory through the contract's Find and Read alone. The contract has no scan
// and no cursor: a Find answers at most 32 keys for a query, ranked by the count of the query's terms a record
// holds and then by recency, and a term is a piece of letters, digits and `_` of two or more characters, matched
// as a substring. So the walk is the crawl of a hidden database behind a top-k search form:
//   1. a sweep of every two-character term over [a-z0-9_] (1,369 Finds);
//   2. every word of every text that a Read answered, as a query of its own, until no new word is left;
//   3. for every term whose Find came back full (32 results, "saturated"), the term with one more character,
//      so a record older than the newest 32 of a common term is reached through a longer piece of one of its words.
// A record is read once, by the key and revision its first Find gave.
import type { Gw, Json } from "./gw.ts";

export const ALPHABET = "abcdefghijklmnopqrstuvwxyz0123456789_";
export const LIMIT = 32;

export interface Rec {
    key: string;
    revision: number;
    find_label?: string;
    outcome?: string;
    read?: Json;
    raw?: string;
    via: string;
}

export interface WalkOptions {
    source?: string;
    sweep?: boolean;
    descend?: boolean;
    /** The most Finds the walk sends. */
    maxFinds?: number;
    seeds?: string[];
    /** The longest term the descent asks for. */
    maxTermLength?: number;
}

export interface WalkStats {
    finds: number;
    reads: number;
    saturated: number;
    outcomes: Record<string, number>;
    readOutcomes: Record<string, number>;
    ms: number;
    findMs: number;
    readMs: number;
    byPhase: Record<string, { finds: number; found: number }>;
    budgetEnded: boolean;
}

export const termsOf = (text: string): string[] =>
    text
        .toLowerCase()
        .split(/[^\p{L}\p{N}_]+/u)
        .filter((piece) => piece.length >= 2);

export async function walk(gw: Gw, handle: string, options: WalkOptions = {}): Promise<{ records: Map<string, Rec>; stats: WalkStats }> {
    const source = options.source ?? "memory";
    const maxFinds = options.maxFinds ?? Number.POSITIVE_INFINITY;
    const maxLength = options.maxTermLength ?? 24;
    const started = performance.now();
    const records = new Map<string, Rec>();
    const asked = new Map<string, boolean>();
    const words: string[] = [];
    const queued = new Set<string>();
    const stats: WalkStats = { finds: 0, reads: 0, saturated: 0, outcomes: {}, readOutcomes: {}, ms: 0, findMs: 0, readMs: 0, byPhase: {}, budgetEnded: false };
    const bump = (map: Record<string, number>, word: string) => {
        map[word] = (map[word] ?? 0) + 1;
    };
    const enqueue = (text: string) => {
        for (const term of termsOf(text)) {
            if (asked.has(term) || queued.has(term)) continue;
            queued.add(term);
            words.push(term);
        }
    };
    const read = async (rec: Rec): Promise<void> => {
        for (let attempt = 0; attempt < 3; attempt++) {
            const at = performance.now();
            const { raw, answer } = await gw.call("read", { handle, source, key: rec.key, revision: rec.revision, deadline_ms: 5000 });
            stats.readMs += performance.now() - at;
            stats.reads += 1;
            bump(stats.readOutcomes, String(answer.outcome ?? answer.refusal));
            rec.outcome = String(answer.outcome ?? answer.refusal);
            if (answer.outcome === "changed") {
                rec.key = String(answer.key);
                rec.revision = Number(answer.revision);
                continue;
            }
            rec.read = answer;
            rec.raw = raw;
            if (answer.outcome === "content") {
                const content = answer.content as { summary: string; rationale: string };
                enqueue(`${content.summary}\n${content.rationale}`);
            }
            return;
        }
    };
    const find = async (term: string, phase: string): Promise<boolean> => {
        if (asked.has(term)) return asked.get(term) as boolean;
        if (stats.finds >= maxFinds) {
            stats.budgetEnded = true;
            return false;
        }
        const at = performance.now();
        const { answer } = await gw.call("find", { handle, query: term, sources: [source], limit: LIMIT, deadline_ms: 5000 });
        stats.findMs += performance.now() - at;
        stats.finds += 1;
        const slot = (stats.byPhase[phase] ??= { finds: 0, found: 0 });
        slot.finds += 1;
        const report = ((answer.sources as Json[] | undefined) ?? [])[0] ?? {};
        bump(stats.outcomes, answer.refusal ? `refused:${answer.refusal}` : `${report.outcome}${report.gap ? `:${report.gap}` : ""}`);
        const results = (answer.results as Array<{ key: string; revision: number; label?: string }> | undefined) ?? [];
        for (const result of results) {
            if (records.has(result.key)) continue;
            const rec: Rec = { key: result.key, revision: result.revision, find_label: result.label, via: `${phase}:${term}` };
            records.set(result.key, rec);
            slot.found += 1;
            await read(rec);
        }
        const full = results.length >= LIMIT;
        asked.set(term, full);
        if (full) stats.saturated += 1;
        return full;
    };
    const frontier: string[] = [];
    const drain = async (): Promise<void> => {
        while (words.length > 0 && !stats.budgetEnded) {
            const term = words.shift() as string;
            if (await find(term, "word")) frontier.push(term);
        }
    };
    for (const seed of options.seeds ?? []) enqueue(seed);
    await drain();
    if (options.sweep ?? true) {
        for (const first of ALPHABET)
            for (const second of ALPHABET) {
                const term = first + second;
                if (await find(term, "sweep")) frontier.push(term);
            }
        await drain();
    }
    if (options.descend ?? true) {
        while (frontier.length > 0 && !stats.budgetEnded) {
            const term = frontier.shift() as string;
            if ([...term].length >= maxLength) continue;
            for (const next of ALPHABET) if (await find(term + next, "descent")) frontier.push(term + next);
            await drain();
        }
    }
    stats.ms = performance.now() - started;
    return { records, stats };
}

/**
 * The same walk by the `list` prototype of seat h181 (a gateway of the seat's branch, a binding whose Bind listed
 * `list`): pages of keys in the store's own order, then one Read a key.
 */
export async function walkByList(gw: Gw, handle: string, limit = 256, source = "memory"): Promise<{ records: Map<string, Rec>; stats: WalkStats & { lists: number; listMs: number } }> {
    const started = performance.now();
    const records = new Map<string, Rec>();
    const stats = { finds: 0, reads: 0, saturated: 0, outcomes: {} as Record<string, number>, readOutcomes: {} as Record<string, number>, ms: 0, findMs: 0, readMs: 0, byPhase: {}, budgetEnded: false, lists: 0, listMs: 0 };
    let after: string | undefined;
    for (;;) {
        const at = performance.now();
        const { answer } = await gw.call("list", { handle, limit, deadline_ms: 5000, ...(after === undefined ? {} : { after }) });
        stats.listMs += performance.now() - at;
        stats.lists += 1;
        const word = String(answer.outcome ?? answer.refusal);
        stats.outcomes[word] = (stats.outcomes[word] ?? 0) + 1;
        if (answer.outcome !== "listed") throw new Error(`list answered ${JSON.stringify(answer).slice(0, 200)}`);
        for (const entry of answer.records as Array<{ key: string; revision: number; label?: string }>) {
            if (records.has(entry.key)) {
                stats.outcomes.repeated = (stats.outcomes.repeated ?? 0) + 1;
                continue;
            }
            records.set(entry.key, { key: entry.key, revision: entry.revision, find_label: entry.label, via: "list" });
        }
        if (typeof answer.next !== "string") break;
        after = answer.next;
    }
    for (const rec of records.values()) {
        const at = performance.now();
        const { raw, answer } = await gw.call("read", { handle, source, key: rec.key, revision: rec.revision, deadline_ms: 5000 });
        stats.readMs += performance.now() - at;
        stats.reads += 1;
        rec.outcome = String(answer.outcome ?? answer.refusal);
        stats.readOutcomes[rec.outcome] = (stats.readOutcomes[rec.outcome] ?? 0) + 1;
        rec.read = answer;
        rec.raw = raw;
    }
    stats.ms = performance.now() - started;
    return { records, stats };
}
