import { describe, expect, it } from "bun:test";
import { type CacheRules, PromptCache } from "./cache-model";
import type { ConverseBody } from "./gateway";
import { withCache } from "./gateway";

const MARK = { cachePoint: { type: "default" } };
const EXPLICIT: CacheRules = { marks: "explicit", ttl_ms: 300_000, min_bytes: 0, lookback: 20 };

/**
 * The bytes of each block, counted by hand as its place, a line end and its JSON:
 * `tool\n{"toolSpec":{"name":"t"}}` is 30, `system\n{"text":"s"}` is 19, `user\n{"text":"u1"}` is 18 and
 * `assistant\n{"text":"a1"}` is 23.
 */
const first: ConverseBody = {
    toolConfig: { tools: [{ toolSpec: { name: "t" } }] },
    system: [{ text: "s" }, MARK],
    messages: [{ role: "user", content: [{ text: "u1" }, MARK] }],
};
const second: ConverseBody = {
    ...first,
    messages: [
        { role: "user", content: [{ text: "u1" }] },
        { role: "assistant", content: [{ text: "a1" }] },
        { role: "user", content: [{ text: "u2" }, MARK] },
    ],
};

describe("a model of a provider's prompt cache", () => {
    it("writes a first request up to its last mark and reads that prefix back for the next one", () => {
        const cache = new PromptCache(EXPLICIT);
        expect(cache.take(first, 0)).toEqual({ read: 0, written: 67, uncached: 0 });
        // The mark stands two blocks further on: the prefix that the first request kept is found behind it.
        expect(cache.take(second, 1_000)).toEqual({ read: 67, written: 41, uncached: 0 });
    });

    it("finds no prefix whose bytes differ, whatever its length", () => {
        const cache = new PromptCache(EXPLICIT);
        cache.take(first, 0);
        // A cache that knew a prefix by its length or its marks' places would read 67 bytes here.
        const other = { ...second, system: [{ text: "S" }, MARK] };
        expect(cache.take(other, 1_000)).toEqual({ read: 0, written: 108, uncached: 0 });
    });

    it("keeps a prefix for its lifetime behind its last use and no longer", () => {
        const cache = new PromptCache(EXPLICIT);
        cache.take(first, 0);
        expect(cache.take(second, 300_000).read).toBe(67);
        // The read at 300,000 ms was the prefix's last use, and the longer prefix was written then.
        expect(cache.take(second, 600_000).read).toBe(108);
        expect(cache.take(second, 900_001).read).toBe(0);
    });

    it("reads nothing that stands behind no mark, and looks no further back than its rules say", () => {
        const unmarked = { ...second, messages: second.messages?.map(strip) };
        const cache = new PromptCache(EXPLICIT);
        cache.take({ ...first, system: [{ text: "s" }] }, 0);
        // The second request holds no mark, so nothing of it is read from the cache or written to it.
        expect(cache.take({ ...unmarked, system: [{ text: "s" }] }, 1_000)).toEqual({
            read: 0,
            written: 0,
            uncached: 108,
        });
        const near = new PromptCache({ ...EXPLICIT, lookback: 1 });
        near.take(first, 0);
        // The kept prefix ends two blocks ahead of the mark.
        expect(near.take({ ...second, system: [{ text: "s" }] }, 1_000).read).toBe(0);
    });

    it("keeps no prefix under the least size", () => {
        const cache = new PromptCache({ ...EXPLICIT, min_bytes: 68 });
        expect(cache.take(first, 0)).toEqual({ read: 0, written: 0, uncached: 67 });
        expect(cache.take(second, 1_000)).toEqual({ read: 0, written: 108, uncached: 0 });
    });

    it("keeps every block's end without a mark and charges nothing for it, where its marks are implicit", () => {
        const cache = new PromptCache({ ...EXPLICIT, marks: "implicit", lookback: 0 });
        const plain = { ...first, system: [{ text: "s" }], messages: first.messages?.map(strip) };
        expect(cache.take(plain, 0)).toEqual({ read: 0, written: 0, uncached: 67 });
        expect(cache.take(second, 1_000)).toEqual({ read: 67, written: 0, uncached: 41 });
    });
});

function strip({ role, content }: { role: string; content: Record<string, unknown>[] }) {
    return { role, content: content.filter((block) => !("cachePoint" in block)) };
}

describe("the usage of a call with what the gateway's cache did", () => {
    const split = { read: 67, written: 41, uncached: 0 };

    it("splits the stated input by the bytes and keeps its sum", () => {
        // 1,080 tokens over 108 bytes: ten tokens a byte.
        expect(withCache({ inputTokens: 1_080, outputTokens: 7 }, split)).toEqual({
            inputTokens: 0,
            outputTokens: 7,
            cacheReadInputTokens: 670,
            cacheWriteInputTokens: 410,
        });
    });

    it("leaves a usage that states a cache figure of its own, and one with no cache to ask", () => {
        const stated = { inputTokens: 9, cacheReadInputTokens: 0 };
        expect(withCache(stated, split)).toBe(stated);
        expect(withCache({ inputTokens: 9 }, undefined)).toEqual({ inputTokens: 9 });
        expect(withCache(undefined, split)).toBeUndefined();
    });
});
