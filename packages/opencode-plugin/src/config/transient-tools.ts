import { parseConfigJsonc } from "../shared/jsonc-parser";
import { isRecord } from "../shared/record-type-guard";
import { checkNesting, hasVariableReference } from "./fold-authority";
import { MAX_TRANSIENT_TOOL_BYTES, MAX_TRANSIENT_TOOLS } from "./schema/eidnara";

/** A tool's name, or the beginning of one with a single `*` behind it, without control characters. */
const ENTRY = /^[^*\p{Cc}]+\*?$/u;

const UNTIL = "until you repair the file and start your harness again";
/** The daemon's words on a scope that is neither value (`NO_SCOPE` in `crates/daemon/src/transient.rs`). */
const NO_SCOPE = `/retention/transient_scope is neither "answer" nor "session", so it counts as "session": from the first result of a tool in retention.transient_tools on, Eidnara keeps nothing that the agent or a tool says in a session, ${UNTIL}`;

/** A fault of the two keys: the daemon's words on it, and whether the list then holds to the session's end. */
type Fault = readonly [line: string, toTheEnd: boolean];

/** The daemon's words on a list that cannot be read for `cause`, under the scope that then holds (`unread_line`). */
function unreadLine(cause: string, toTheEnd: boolean): Fault {
    const ofTheAgent = toTheEnd
        ? ", and nothing that the agent says behind the first one in a session,"
        : "";
    const line = `${cause}, so retention.transient_tools cannot be read and every tool's result is transient: Eidnara keeps, summarizes and captures none${ofTheAgent} ${UNTIL}`;
    return [line, toTheEnd];
}

/** Why `entries`, the value of `retention.transient_tools`, is no list that can be read. */
function faultOfList(entries: unknown): string | undefined {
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
            return `entry ${index} of /retention/transient_tools is not a tool name of 1 to ${MAX_TRANSIENT_TOOL_BYTES} bytes, or the beginning of one with a single * behind it, without control characters or {env:} or {file:} references`;
        if (entries.indexOf(entry) < index)
            return `entry ${index} of /retention/transient_tools repeats an earlier one`;
    }
    return undefined;
}

/**
 * What the daemon's warning says, behind the file's path, where `retention.transient_tools` or `retention.transient_scope`
 * cannot be read in the user's file as `writtenText` holds it, ahead of any replacement of tokens. The daemon reads the
 * same file by the same rules and says the same (`TransientTools::read` in `crates/daemon/src/transient.rs`): a list
 * that cannot be read is every tool under the scope that its key gives, a scope of another value counts as `"session"`,
 * and a file that gives no object has that scope where its text holds the key's name or cannot be read.
 */
function faultOf(writtenText: string | undefined): Fault | undefined {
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
    const namesScope = writtenText?.includes("transient_scope") ?? true;
    if (!isRecord(written))
        return unreadLine("the file does not read as a JSON object", namesScope);
    if (!Object.hasOwn(written, "retention")) return undefined;
    const retention = written.retention;
    if (!isRecord(retention)) return unreadLine("/retention is not an object", namesScope);
    const isKnown = (key: string) => key === "transient_tools" || key === "transient_scope";
    if (hasUnsafeKey || !Object.keys(retention).every(isKnown))
        return unreadLine("/retention holds a key that the schema does not hold", true);
    const scope = Object.hasOwn(retention, "transient_scope")
        ? retention.transient_scope
        : "answer";
    const cause = Object.hasOwn(retention, "transient_tools")
        ? faultOfList(retention.transient_tools)
        : undefined;
    if (cause !== undefined) return unreadLine(cause, scope !== "answer");
    return scope === "answer" || scope === "session" ? undefined : [NO_SCOPE, true];
}

/**
 * The warning on the user's file at `path` where its list of transient tools or their scope cannot be read, in the
 * daemon's own words; `undefined` where both can, and for a project's file. `writtenText` is `undefined` for a file that
 * the daemon does not read. The two keys go out of `config`, the parsed file, since the schema's recovery would say that
 * their defaults stand, and the scope comes back as `"session"` where the daemon counts it so.
 */
export function takeUnreadTransientTools(
    tier: "user" | "project",
    path: string,
    writtenText: string | undefined,
    config: Record<string, unknown>,
): string | undefined {
    const fault = tier === "user" ? faultOf(writtenText) : undefined;
    if (fault === undefined) return undefined;
    if (isRecord(config.retention)) {
        delete config.retention.transient_tools;
        delete config.retention.transient_scope;
    } else delete config.retention;
    const [line, toTheEnd] = fault;
    // The scope stays where the daemon counts it as "session": the refusal of a write has other words then.
    if (toTheEnd)
        config.retention = { ...(config.retention as object), transient_scope: "session" };
    return `${path}: ${line}`;
}

/** What the status of a harness says while the user's file holds its listed tools to the session's end. */
const TO_THE_END =
    "The list of transient tools holds to the session's end: from the first result of a listed tool on, nothing that the agent says in a session is summarized, remembered or found by a search.";

/**
 * {@link TO_THE_END} where `retention`, of a loaded configuration, lists a tool under the scope of the session. A list
 * that cannot be read lists none here, and the warning on it says what follows.
 */
export function toTheEndNotice(
    retention: { transient_tools?: string[]; transient_scope?: string } | undefined,
): string | undefined {
    const holds = retention?.transient_scope === "session" && !!retention.transient_tools?.length;
    return holds ? TO_THE_END : undefined;
}
