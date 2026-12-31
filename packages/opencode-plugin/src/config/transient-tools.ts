import { parseConfigJsonc, parseJsoncTree, repeatedKeyPaths } from "../shared/jsonc-parser";
import { isRecord } from "../shared/record-type-guard";
import { checkNesting, hasVariableReference } from "./fold-authority";
import { MAX_TRANSIENT_TOOL_BYTES, MAX_TRANSIENT_TOOLS } from "./schema/eidnara";

/** A tool's name, or the beginning of one with a single `*` behind it, without control characters. */
const ENTRY = /^[^*\p{Cc}]+\*?$/u;

/**
 * Why `retention.transient_tools` cannot be read in the user's file as `writtenText` holds it, ahead of any replacement of
 * tokens. The daemon reads the same file by the same rules and names the same cause (`transient.rs`, and `transient_tools` of
 * a tier in `config.rs`, in `crates/daemon/src`).
 */
function faultOf(writtenText: string | undefined): string | undefined {
    let written: unknown;
    let hasUnsafeKey = false;
    try {
        checkNesting(writtenText ?? "");
        written = parseConfigJsonc(writtenText ?? "", {
            // The parser leaves such a key out.
            onRejectedKey: (path) => {
                hasUnsafeKey ||= path.length === 2 && path[0] === "retention";
            },
        });
    } catch {
        // No object, as below.
    }
    if (!isRecord(written)) return "the file does not read as a JSON object";
    // A path of the block comes ahead of one inside it.
    const repeated = repeatedKeyPaths(parseJsoncTree(writtenText ?? "")).find((path) =>
        path.every((key, depth) => key === ["retention", "transient_tools"][depth]),
    );
    if (repeated !== undefined) return `/${repeated.join("/")} stands more than once`;
    if (!Object.hasOwn(written, "retention")) return undefined;
    const retention = written.retention;
    if (!isRecord(retention)) return "/retention is not an object";
    if (hasUnsafeKey || Object.keys(retention).some((key) => key !== "transient_tools"))
        return "/retention holds a key that the schema does not hold";
    if (!Object.hasOwn(retention, "transient_tools")) return undefined;
    const entries = retention.transient_tools;
    if (!Array.isArray(entries)) return "/retention/transient_tools is not an array";
    if (entries.length > MAX_TRANSIENT_TOOLS)
        return `/retention/transient_tools holds more than ${MAX_TRANSIENT_TOOLS} entries`;
    for (const [index, entry] of entries.entries()) {
        const isName =
            typeof entry === "string" &&
            ENTRY.test(entry) &&
            Buffer.byteLength(entry) <= MAX_TRANSIENT_TOOL_BYTES &&
            !hasVariableReference(entry);
        if (!isName)
            return `entry ${index + 1} of /retention/transient_tools is not a tool name of 1 to ${MAX_TRANSIENT_TOOL_BYTES} bytes, or the beginning of one with a single * behind it, without control characters or {env:} or {file:} references`;
        if (entries.indexOf(entry) < index)
            return `entry ${index + 1} of /retention/transient_tools repeats an earlier one`;
    }
    return undefined;
}

/**
 * The warning on the user's file at `path` where its list of transient tools cannot be read, in the daemon's own words
 * (`unread_line`); `undefined` where it can, and for a project's file. `writtenText` is `undefined` for a file that the daemon does not read. The
 * key goes out of `config`, the parsed file, since the schema's recovery would say that its default stands.
 */
export function takeUnreadTransientTools(
    tier: "user" | "project",
    path: string,
    writtenText: string | undefined,
    config: Record<string, unknown>,
): string | undefined {
    const cause = tier === "user" ? faultOf(writtenText) : undefined;
    if (cause === undefined) return undefined;
    if (isRecord(config.retention)) delete config.retention.transient_tools;
    else delete config.retention;
    return `${path}: ${cause}, so retention.transient_tools cannot be read and every tool's result is transient: Eidnara keeps, summarizes and captures none until you repair the file and start your harness again; where the daemon reads another file, that file decides what is kept`;
}
