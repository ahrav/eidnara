import { stringify as stringifyJsonc } from "comment-json";
import { parseJsoncObject, readJsoncTextForUpdate } from "./jsonc-config";

/** The user's configuration file as setup takes it once: the settings, the questions and the proposal come from it. */
export interface UserConfig {
    readonly path: string;
    /** `null` where there is no file. */
    readonly text: string | null;
    /** The parsed text, which the writer changes in place. */
    readonly document: Record<string, unknown>;
}

/** Throws where the writer would refuse the file, so that setup asks nothing that it cannot write. */
export function takeUserConfig(path: string): UserConfig {
    const { text, value } = readJsoncTextForUpdate(path);
    return { path, text, document: value };
}

/**
 * The text for `user.document`, which the caller has changed in place. Where no value differs it is the text
 * that was taken, byte for byte, since a rewrite would lay the file out anew.
 */
export function editedText({ text, document }: UserConfig): string {
    if (text !== null) {
        const taken = parseJsoncObject(text).tree;
        if (JSON.stringify(taken) === JSON.stringify(document)) return text;
    }
    return `${stringifyJsonc(document, null, 2)}\n`;
}

/**
 * Throws unless `path`, the name of the user configuration that counts now, is that of `taken` and the file
 * holds the same text. A file that cannot be read as the writer reads it has changed. An edit saved behind
 * this check is not seen, and neither is a link that leads to another file with the same text.
 */
export function assertUserConfigUnchanged(taken: UserConfig, path: string | undefined): void {
    const same = path === taken.path;
    if (same) {
        try {
            if (readJsoncTextForUpdate(taken.path).text === taken.text) return;
        } catch {
            // The file was read as it was taken.
        }
    }
    throw new Error(
        `${same ? `${taken.path} changed` : `${path ?? "no file"} became the user configuration in place of ${taken.path}`} while setup was running; setup wrote nothing so that edit is kept.`,
    );
}
