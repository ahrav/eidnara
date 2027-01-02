import { readdirSync, readFileSync } from "node:fs";
import { join } from "node:path";

/**
 * The files below `root` whose bytes hold `text`. The daemon is at work there, so a file can go or get another name
 * between the listing and its read. Then all are listed again, since it can hold the text under the new name.
 */
export function filesWith(root: string, text: string): string[] {
    for (let left = 5; ; left--) {
        try {
            const files = readdirSync(root, { recursive: true, withFileTypes: true });
            return files
                .filter((entry) => entry.isFile())
                .map((entry) => join(entry.parentPath, entry.name))
                .filter((path) => readFileSync(path).includes(text));
        } catch (error) {
            if ((error as NodeJS.ErrnoException).code !== "ENOENT" || left === 0) throw error;
        }
    }
}
