import { existsSync, readFileSync, writeFileSync } from "node:fs";

/**
 * Writes the user's own configuration file where it does not hold `text` already. A write is a change of that file, and
 * the daemon reads nothing into memory that was typed ahead of its last change, so a runner that starts a process anew
 * must not make one.
 */
export function writeUserFile(path: string, text: string): void {
    if (existsSync(path) && readFileSync(path, "utf8") === text) return;
    writeFileSync(path, text, { mode: 0o600 });
}
