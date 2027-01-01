import { existsSync, realpathSync } from "node:fs";
import { dirname, join } from "node:path";

/** The socket that the fixture binds in its data root. */
export const CONTROL_FILE = "direct-host-control.sock";
/** The most bytes of a data root, since a Unix socket's address takes 107. */
export const ROOT_LIMIT = 107 - `/${CONTROL_FILE}`.length;

/** Throws where the fixture cannot bind its control socket in `dataDir`: it would end before it is ready. */
export function requireShortRoot(dataDir: string): void {
    const bytes = Buffer.byteLength(dataDir);
    if (bytes > ROOT_LIMIT) {
        const limit = `over the ${ROOT_LIMIT} at which the fixture's control socket binds`;
        throw new Error(
            `the data root ${dataDir} has ${bytes} bytes, ${limit}: name a shorter TMPDIR`,
        );
    }
}

/** The files by which a person tells Pi or OpenCode what to do. */
export const INSTRUCTION_FILES = [
    "AGENTS.override.md",
    "AGENTS.md",
    "AGENTS.MD",
    "CLAUDE.md",
    "CLAUDE.MD",
];

/** Throws where a directory at or above `own` holds a repository or what Pi or OpenCode would read there. */
export function requireNothingAbove(own: string): void {
    const names = [".git", ".opencode", "opencode.json", "opencode.jsonc", "CONTEXT.md"];
    const above = [realpathSync(own)];
    for (let dir = above[0] as string; dir !== dirname(dir); ) above.unshift((dir = dirname(dir)));
    for (const dir of above)
        for (const name of [...names, ...INSTRUCTION_FILES])
            if (existsSync(join(dir, name)))
                throw new Error(
                    `TMPDIR lies below ${join(dir, name)}, which the harnesses would meet`,
                );
}
