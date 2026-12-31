import {
    homeFault,
    leadsNowhere,
    MAX_CONFIG_TIER_BYTES,
} from "@eidnara/opencode/config/config-paths";
import { stringify as stringifyJsonc } from "comment-json";
import { type FileWrite, writeOverRead } from "./file-snapshot";
import { parseJsoncObject, readJsoncTextForUpdate } from "./jsonc-config";
import { NO_TARGET } from "./paths";

/** The user's configuration file as setup takes it once: the settings, the questions and the proposal come from it. */
export interface UserConfig {
    readonly path: string;
    /** `null` where there is no file. */
    readonly text: string | null;
    /** The parsed text, which the writer changes in place. */
    readonly document: Record<string, unknown>;
}

/** Throws where the home came to have a fault: its path stays the same, and no reader would read the answers there. */
function assertHomeIsRead(): void {
    const fault = homeFault();
    if (fault) throw new Error(fault.sentence);
}

/**
 * Throws where the writer would refuse the file, so that setup asks nothing that it cannot write, and under a home where
 * no reader would read the answers.
 */
export function takeUserConfig(path: string): UserConfig {
    assertHomeIsRead();
    const { text, value } = readUserConfig(path);
    return { path, text, document: value };
}

/** A link without a target is no missing file: its settings can be on a disk that is not mounted, and new ones would hide them. */
function readUserConfig(path: string): ReturnType<typeof readJsoncTextForUpdate> {
    const read = readJsoncTextForUpdate(path);
    if (read.text === null && leadsNowhere(path)) throw new Error(`${path}: ${NO_TARGET}`);
    return read;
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
    assertHomeIsRead();
    if (path !== taken.path) {
        return `${path ?? "no file"} became the user configuration in place of ${taken.path}`;
    }
    try {
        if (readUserConfig(taken.path).text === taken.text) return undefined;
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
 * Writes `next` in the place of the text that was taken and answers with the record of that write, or with nothing where the
 * two are equal and there is nothing to write. The harness is registered between the first look and this write, so the
 * file is looked at once more. An edit that is saved between this look and the write is lost.
 */
export function writeUserConfig(
    taken: UserConfig,
    next: string,
    path: string | undefined,
): FileWrite | undefined {
    if (next === taken.text) return undefined;
    const refusal = (change: string) =>
        `${change} while setup was running, so setup did not write your answers there and that edit is kept.`;
    const change = changeSince(taken, path);
    if (change !== undefined) throw new Error(refusal(change));
    return writeOverRead(taken.path, taken.text, next, refusal(`${taken.path} changed`));
}
