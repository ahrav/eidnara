import { expect } from "bun:test";
import {
    chmodSync,
    mkdirSync,
    realpathSync,
    rmdirSync,
    rmSync,
    symlinkSync,
    utimesSync,
    writeFileSync,
} from "node:fs";
import { join } from "node:path";

/** The line of a store at `store` that was last written on `day` of November 2026. Written by hand. */
export function storeLine(store: string, day: number): string {
    const shown = new Date(2026, 10, day).toLocaleDateString(undefined, { dateStyle: "medium" });
    return `A store from before stands at ${store}, last written on ${shown}: this install uses it where it can open it, and sessions get what it holds while Eidnara is on. The README's "Removing what Eidnara stored" says how to begin without it.`;
}

/** Writes a store that nobody can open under `dataHome`, last written on `day` of November 2026, and answers its path. */
export function layStore(dataHome: string, day: number, name = "store.db"): string {
    const context = join(dataHome, "eidnara", "context");
    mkdirSync(context, { recursive: true });
    const file = join(realpathSync(context), name);
    rmSync(file, { force: true });
    writeFileSync(file, "no database");
    const noon = new Date(2026, 10, day, 12);
    utimesSync(file, noon, noon);
    chmodSync(file, 0);
    return file;
}

/**
 * Holds `lines`, what a command says of a store from before, to the files under `dataHome`: none, a link and then a
 * directory in the store's place, the store alone, and the store with a log that was written behind it and then ahead of it.
 */
export async function expectStoreFromBefore(
    dataHome: string,
    lines: () => Promise<string[]>,
): Promise<void> {
    expect(await lines()).toEqual([]);
    const other = layStore(dataHome, 3, "other.db");
    symlinkSync(other, join(dataHome, "eidnara", "context", "store.db"));
    expect(await lines()).toEqual([]);
    rmSync(join(dataHome, "eidnara", "context", "store.db"));
    mkdirSync(join(dataHome, "eidnara", "context", "store.db"));
    expect(await lines()).toEqual([]);
    rmdirSync(join(dataHome, "eidnara", "context", "store.db"));
    const store = layStore(dataHome, 9);
    expect(await lines()).toEqual([storeLine(store, 9)]);
    layStore(dataHome, 12, "store.db-wal");
    expect(await lines()).toEqual([storeLine(store, 12)]);
    layStore(dataHome, 17);
    expect(await lines()).toEqual([storeLine(store, 17)]);
}
