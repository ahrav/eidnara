import { statSync } from "node:fs";
import { readJsoncConfig, readJsoncTextForUpdate } from "./jsonc-config";

/** Pi reads its `settings.json` with `JSON.parse`, behind one leading byte order mark. */
function isStrictJson(text: string): boolean {
    try {
        JSON.parse(text.charCodeAt(0) === 0xfeff ? text.slice(1) : text);
        return true;
    } catch {
        return false;
    }
}

/** Pi takes a file without a byte for empty settings. */
function isEmptyFile(path: string): boolean {
    try {
        const stat = statSync(path);
        return stat.isFile() && stat.size === 0;
    } catch {
        return false;
    }
}

/** The file holds what this CLI could read and Pi cannot, so Pi loads no setting and no package of it. */
export class PiRefusesSettingsError extends Error {
    constructor(path: string) {
        super(
            `Pi reads ${path} as strict JSON and refuses it for a comment or for a comma behind a last value. Take those out by hand, since Pi loads no setting and no package until then`,
        );
        this.name = "PiRefusesSettingsError";
    }
}

/**
 * Pi's settings to change and write back, with the text that they were read from, `null` for a missing file. It throws
 * where Pi refuses the text, and where the file could not be written back as it is.
 */
export function readPiSettingsForUpdate(path: string): {
    text: string | null;
    value: Record<string, unknown>;
} {
    if (isEmptyFile(path)) return { text: "", value: {} };
    const read = readJsoncTextForUpdate(path);
    if (read.text !== null && !isStrictJson(read.text)) throw new PiRefusesSettingsError(path);
    return read;
}

/** Pi's settings for a report: a missing file has none, and one that Pi does not read has the reason in `parseError`. */
export function readPiSettings(path: string): {
    value: Record<string, unknown>;
    parseError?: string;
} {
    if (isEmptyFile(path)) return { value: {} };
    const result = readJsoncConfig(path);
    if (result.kind === "missing") return { value: {} };
    if (result.kind === "parse-error") return { value: {}, parseError: result.error.message };
    if (!isStrictJson(result.text)) {
        return { value: {}, parseError: new PiRefusesSettingsError(path).message };
    }
    return { value: result.value };
}
