import { expect } from "bun:test";
import { chmodSync, mkdirSync, utimesSync, writeFileSync } from "node:fs";
import { join } from "node:path";

/**
 * Holds `lines`, what a command says of a store from before, to the files under `dataHome`: none, the store alone, and
 * the store with a log that was written behind it and then ahead of it. Neither file can be opened.
 */
export async function expectStoreFromBefore(
    dataHome: string,
    lines: () => Promise<string[]>,
): Promise<void> {
    const context = join(dataHome, "eidnara", "context");
    const store = join(context, "store.db");
    const written = (file: string, day: number) => {
        writeFileSync(file, "no database");
        const noon = new Date(2026, 10, day, 12);
        utimesSync(file, noon, noon);
        chmodSync(file, 0);
    };
    const line = (day: number) => {
        const shown = new Date(2026, 10, day).toLocaleDateString(undefined, {
            dateStyle: "medium",
        });
        return `A store from before stands at ${store}, last written on ${shown}: this install uses it, and sessions get what it holds. The README's "Removing what Eidnara stored" says how to begin without it.`;
    };
    expect(await lines()).toEqual([]);
    mkdirSync(context, { recursive: true });
    written(store, 9);
    expect(await lines()).toEqual([line(9)]);
    written(`${store}-wal`, 12);
    expect(await lines()).toEqual([line(12)]);
    chmodSync(store, 0o600);
    written(store, 17);
    expect(await lines()).toEqual([line(17)]);
}
