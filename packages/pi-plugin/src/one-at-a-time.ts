import { createHash } from "node:crypto";
import {
    mkdirSync,
    readdirSync,
    readlinkSync,
    realpathSync,
    rmSync,
    statSync,
    writeFileSync,
} from "node:fs";
import { join } from "node:path";
import { getEidnaraStorageDir } from "@eidnara/opencode/shared/data-path";
import { processStartTicks } from "@eidnara/opencode/shared/host-lifecycle/bootstrap";
import { isPidAlive } from "@eidnara/opencode/shared/rpc-utils";

/** How long a mark counts whose process cannot be told from another: one of another container, or without its start. */
const UNTOLD_FOR_MS = 60_000;

/** What tells this process's ids from those of another container on the same home. */
function pidSpace(): string {
    try {
        return readlinkSync("/proc/self/ns/pid").replace(/\D/g, "");
    } catch {
        return "0";
    }
}

/**
 * Runs `act` while no other Pi process runs its own for the session's `file`, and says whether it did. Each process
 * writes its mark ahead of its look at the others', so of two that come at once one at least sees the other. Both can,
 * and then neither acts: the caller comes again. A mark names its process by the id and the start, so one that ended
 * in the middle holds nobody up. Where the start cannot be read, the mark of an id that lives counts for
 * {@link UNTOLD_FOR_MS} and no longer. `act` has to be through when it returns.
 */
export function oneAtATime(file: string, act: () => void): boolean {
    const directory = join(getEidnaraStorageDir(), "adding-pi");
    const markOf = (name: string) => join(directory, name);
    const space = pidSpace();
    const of = `${createHash("sha256").update(realpathSync(file)).digest("hex")}-`;
    const own = `${of}${space}-${process.pid}-${processStartTicks(process.pid)}`;
    const isLiving = (name: string): boolean => {
        const [, where, pid, start] = name.split("-");
        const now = where === space ? processStartTicks(Number(pid)) : null;
        if (now !== null && start !== "null") return String(now) === start;
        if (where === space && isPidAlive(Number(pid)) === "dead") return false;
        const made = statSync(markOf(name), { throwIfNoEntry: false })?.mtimeMs ?? 0;
        return Date.now() - made < UNTOLD_FOR_MS;
    };
    mkdirSync(directory, { recursive: true, mode: 0o700 });
    writeFileSync(markOf(own), "", { mode: 0o600 });
    try {
        for (const name of readdirSync(directory)) {
            if (!name.startsWith(of) || name === own) continue;
            if (isLiving(name)) return false;
            rmSync(markOf(name), { force: true });
        }
        act();
        return true;
    } finally {
        rmSync(markOf(own), { force: true });
    }
}
