import { MAX_CONFIG_TIER_BYTES } from "@eidnara/opencode/config/config-paths";
import { stringify as stringifyJsonc } from "comment-json";
import { writeFileAtomic } from "./atomic-write";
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

/** Why nothing would read `text` at `path`: its bytes are more than a loader takes. A file of just that size is read. */
export function oversizeOf(path: string, text: string): string | undefined {
    const bytes = Buffer.byteLength(text);
    if (bytes <= MAX_CONFIG_TIER_BYTES) return undefined;
    return `${path} would hold ${bytes} bytes with your answers, and the plugins and the daemon read none above ${MAX_CONFIG_TIER_BYTES}`;
}

/**
 * What has changed, unless `path`, the name of the user configuration that counts now, is that of `taken` and the
 * file holds the same text. A file that cannot be read as the writer reads it has changed. A link that leads to
 * another file with the same text is not seen.
 */
function changeSince(taken: UserConfig, path: string | undefined): string | undefined {
    if (path !== taken.path) {
        return `${path ?? "no file"} became the user configuration in place of ${taken.path}`;
    }
    try {
        if (readJsoncTextForUpdate(taken.path).text === taken.text) return undefined;
    } catch {
        // The file was read as it was taken.
    }
    return `${taken.path} changed`;
}

/** The look ahead of the first write of a run, which stops it before anything is written. */
export function assertUserConfigUnchanged(taken: UserConfig, path: string | undefined): void {
    const change = changeSince(taken, path);
    if (change === undefined) return;
    throw new Error(`${change} while setup was running; setup wrote nothing so that edit is kept.`);
}

/**
 * Writes `next` in the place of the text that was taken and says whether it did: where the two are equal, there is
 * nothing to write. The harness is registered between the first look and this write, so the file is looked at once
 * more. An edit that is saved between this look and the write is lost.
 */
export function writeUserConfig(
    taken: UserConfig,
    next: string,
    path: string | undefined,
): boolean {
    if (next === taken.text) return false;
    const change = changeSince(taken, path);
    if (change !== undefined) {
        throw new Error(
            `${change} while setup was running, so setup did not write your answers there and that edit is kept.`,
        );
    }
    writeFileAtomic(taken.path, next);
    return true;
}
