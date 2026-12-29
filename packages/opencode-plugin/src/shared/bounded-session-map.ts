/**
 *
 * plugin process.
 *
 *
 * Implementation notes:
 * `Map` preserves insertion order.
 * `get` and `set` refresh an existing key by deleting and reinserting it.
 * - Eviction drops the oldest entry (first in iteration order).
 */
export class BoundedSessionMap<V> {
    private readonly maxEntries: number;
    private readonly store = new Map<string, V>();

    constructor(maxEntries: number) {
        if (!Number.isInteger(maxEntries) || maxEntries < 1) {
            throw new Error(
                `BoundedSessionMap: maxEntries must be an integer >= 1, got ${maxEntries}`,
            );
        }
        this.maxEntries = maxEntries;
    }

    get(sessionId: string): V | undefined {
        // `has` distinguishes a stored `undefined` from a missing key so both refresh paths agree.
        if (!this.store.has(sessionId)) return undefined;
        const value = this.store.get(sessionId) as V;
        this.store.delete(sessionId);
        this.store.set(sessionId, value);
        return value;
    }

    /**
     * `peek` reads `sessionId` without changing its LRU recency.
     * access path.
     */
    peek(sessionId: string): V | undefined {
        return this.store.get(sessionId);
    }

    has(sessionId: string): boolean {
        return this.store.has(sessionId);
    }

    /** Returns the session whose entry went to make room for this one, if any. */
    set(sessionId: string, value: V): string | undefined {
        let evicted: string | undefined;
        if (this.store.has(sessionId)) {
            // Refresh recency.
            this.store.delete(sessionId);
        } else if (this.store.size >= this.maxEntries) {
            // `set` evicts the least recently used entry when adding a new key to a full `store`; `Map` iterates in insertion order.
            evicted = this.store.keys().next().value;
            if (evicted !== undefined) this.store.delete(evicted);
        }
        this.store.set(sessionId, value);
        return evicted;
    }

    delete(sessionId: string): boolean {
        return this.store.delete(sessionId);
    }

    clear(): void {
        this.store.clear();
    }

    entries(): MapIterator<[string, V]> {
        return this.store.entries();
    }

    get size(): number {
        return this.store.size;
    }
}
