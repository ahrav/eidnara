import * as fs from "node:fs";
import { join } from "node:path";

/** How often `run` stats the `.git` entry of `root`. The search for a checkout's root asks only whether there is one, and does not count. The test hands in its `spyOn`. */
export async function gitEntryReads(
    spyOn: typeof import("bun:test").spyOn,
    root: string,
    run: () => unknown,
): Promise<number> {
    const spies = [spyOn(fs, "statSync"), spyOn(fs, "lstatSync")];
    try {
        await run();
        const paths = spies.flatMap((spy) => spy.mock.calls.map(([path]) => path));
        return paths.filter((path) => path === join(root, ".git")).length;
    } finally {
        for (const spy of spies) spy.mockRestore();
    }
}
