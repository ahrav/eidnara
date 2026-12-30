/**
 * A model of a provider's prompt cache over the requests that one gateway hears, in the manner of a trace-driven cache
 * simulator: it keeps no text, only the digest of each prefix that a request left behind and the time of its last use,
 * and says of the next request how many of its bytes a cache would have served, how many it would have written and how
 * many it would have read anew. A prefix is the request's tools, then its system blocks, then the blocks of its
 * messages, in that order.
 *
 * It is a model and no provider: its rules are the caller's, and a figure from it says what a cache of those rules
 * would have done with these requests.
 */
import { createHash } from "node:crypto";
import type { ConverseBody } from "./gateway";

export interface CacheRules {
    /** `explicit` keeps a prefix where the request holds a `cachePoint`; `implicit` keeps one at the end of every block. */
    marks: "explicit" | "implicit";
    /** How long a prefix is kept behind its last use. */
    ttl_ms: number;
    /** The fewest bytes of a prefix that is kept. */
    min_bytes: number;
    /** How many blocks ahead of a mark a shorter prefix that was kept is still found. */
    lookback: number;
}

/** A request's bytes by how the cache met them. The three add up to the bytes of the request's blocks. */
export interface CacheSplit {
    read: number;
    written: number;
    uncached: number;
}

interface Block {
    text: string;
    /** A `cachePoint` stands behind the block. */
    mark: boolean;
}

type Entry = Record<string, unknown>;

/** The blocks of a request in the order of its prefix. A `cachePoint` is no block: it marks the one ahead of it. */
function blocksOf({ toolConfig, system, messages }: ConverseBody): Block[] {
    const blocks: Block[] = [];
    const take = (place: string, entries: readonly Entry[]) => {
        for (const entry of entries) {
            const last = blocks.at(-1);
            if ("cachePoint" in entry) {
                if (last) last.mark = true;
            } else {
                blocks.push({ text: `${place}\n${JSON.stringify(entry)}`, mark: false });
            }
        }
    };
    take("tool", (toolConfig?.tools ?? []) as Entry[]);
    take("system", system ?? []);
    for (const { role, content } of messages ?? []) take(role, content);
    return blocks;
}

export class PromptCache {
    /** The digest of each kept prefix and the time of its last use. */
    private readonly kept = new Map<string, number>();

    constructor(private readonly rules: CacheRules) {}

    /** What the cache does with a request that arrives at `at`, in milliseconds, and what it keeps of it. */
    take(body: ConverseBody, at: number): CacheSplit {
        const { marks, ttl_ms, min_bytes, lookback } = this.rules;
        let digest = "";
        let bytes = 0;
        const ends = blocksOf(body).map(({ text, mark }) => {
            digest = createHash("sha256").update(digest).update(text).digest("hex");
            bytes += Buffer.byteLength(text);
            return { digest, bytes, mark: mark || marks === "implicit" };
        });
        const isLive = (end: { digest: string }) => {
            const used = this.kept.get(end.digest);
            return used !== undefined && at - used <= ttl_ms;
        };
        // The longest kept prefix that a mark of this request reaches, the last mark first.
        let hit: (typeof ends)[number] | undefined;
        for (let mark = ends.length - 1; mark >= 0 && !hit; mark--) {
            if (!ends[mark]?.mark) continue;
            hit = ends
                .slice(Math.max(0, mark - lookback), mark + 1)
                .reverse()
                .find(isLive);
        }
        const keeps = ends.filter((end) => end.mark && end.bytes >= min_bytes);
        for (const end of hit ? [hit, ...keeps] : keeps) this.kept.set(end.digest, at);
        const read = hit?.bytes ?? 0;
        // An implicit cache charges nothing for what it keeps.
        const kept = marks === "explicit" ? (keeps.at(-1)?.bytes ?? 0) : 0;
        const written = Math.max(0, kept - read);
        return { read, written, uncached: bytes - read - written };
    }
}
