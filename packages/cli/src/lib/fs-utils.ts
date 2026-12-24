import { writeFileSync } from "node:fs";

const MAX_NEW_FILE_NAME_ATTEMPTS = 100;

/**
 * Write `data` to `<stem>.md`, or to the first free `<stem>-<n>.md`, and return the path.
 *
 * Creation uses `wx`, so existing paths, including symlinks, remain unchanged and a second
 * report written in the same second keeps the first intact.
 */
export function writeNewFile(stem: string, data: string): string {
    for (let attempt = 1; attempt <= MAX_NEW_FILE_NAME_ATTEMPTS; attempt++) {
        const path = attempt === 1 ? `${stem}.md` : `${stem}-${attempt}.md`;
        try {
            // The file carries the user's description and raw log lines, so only the owner may read it.
            writeFileSync(path, data, { flag: "wx", mode: 0o600 });
            return path;
        } catch (error) {
            if ((error as NodeJS.ErrnoException).code !== "EEXIST") throw error;
        }
    }
    throw new Error(
        `Could not find a free file name after ${MAX_NEW_FILE_NAME_ATTEMPTS} tries at ${stem}`,
    );
}
