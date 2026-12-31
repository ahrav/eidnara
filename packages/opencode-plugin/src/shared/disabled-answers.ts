/**
 * The OpenCode sessions whose latest checkpoint the daemon answered `disabled`: their messages bear the mark of a time at
 * which the plugin had capture on, and the daemon had it off. An opening offers nothing of them, also in a later process.
 * Each has a small file under Eidnara's data directory, which holds the session's id and none of its text. It goes with an
 * accepted checkpoint, with the session, and once no opening would read what was said by then.
 */

import { createHash } from "node:crypto";
import { existsSync, mkdirSync, readdirSync, rmSync, statSync } from "node:fs";
import { join } from "node:path";
import { writeFileAtomicSync } from "./atomic-file";
import { getEidnaraStorageDir } from "./data-path";
import { log } from "./logger";
import { CAPTURE_MAX_AGE_MS } from "./memory-capture";

const directory = (): string => join(getEidnaraStorageDir(), "capture-disabled");
const fileOf = (sessionId: string): string =>
    join(directory(), `${createHash("sha256").update(sessionId).digest("hex")}.json`);

function change(act: () => void): void {
    try {
        act();
    } catch (error) {
        log.warn("whether capture is off for a session is not noted:", error);
    }
}

export const noteDisabledAnswer = (sessionId: string): void =>
    change(() => {
        mkdirSync(directory(), { recursive: true, mode: 0o700 });
        writeFileAtomicSync(fileOf(sessionId), JSON.stringify({ sessionId }));
    });

export const dropDisabledAnswer = (sessionId: string): void =>
    change(() => rmSync(fileOf(sessionId), { force: true }));

/** Whether the session is noted. The notes past their time go first. */
export function hasDisabledAnswer(sessionId: string): boolean {
    if (!existsSync(directory())) return false;
    for (const name of readdirSync(directory())) {
        const file = join(directory(), name);
        const at = statSync(file, { throwIfNoEntry: false })?.mtimeMs ?? 0;
        if (at < Date.now() - CAPTURE_MAX_AGE_MS) rmSync(file, { force: true });
    }
    return existsSync(fileOf(sessionId));
}
