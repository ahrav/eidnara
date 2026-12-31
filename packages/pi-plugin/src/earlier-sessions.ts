import {
    CAPTURE_WAITS_RECORD,
    type CaptureMessage,
    isMarkOf,
    piCaptureMessages,
} from "@eidnara/opencode/shared/memory-capture";
import { isRecord } from "@eidnara/opencode/shared/record-type-guard";

/**
 * What the marks in the file of an earlier session name, as its own offers read it: each entry with what the file's
 * records say was typed. An entry has to be on the branch that the session ended on, and a mark has to name this session,
 * this project and the credentials of `digestUnder`, so a copy leaves what it inherited to its parent.
 */
export function waitingMessages(
    entries: Iterable<unknown>,
    [session, project]: [string, string],
    digestUnder: Parameters<typeof isMarkOf>[1],
    notBefore: number,
): CaptureMessage[] {
    const byId = new Map<unknown, Record<string, unknown>>();
    const named = new Set<unknown>();
    for (const entry of entries) {
        if (!isRecord(entry)) continue;
        byId.set(entry.id, entry);
        if (entry.type !== "custom" || entry.customType !== CAPTURE_WAITS_RECORD) continue;
        const { data } = entry;
        if (!isRecord(data) || data.session !== session || data.project !== project) continue;
        if (Array.isArray(data.entries) && isMarkOf(data, digestUnder))
            for (const id of data.entries) named.add(id);
    }
    const branch = new Set<unknown>();
    const all = [...byId.values()];
    for (let at = all.at(-1); at && !branch.has(at.id); at = byId.get(at.parentId))
        branch.add(at.id);
    const read = all.filter(
        ({ id, type }) => type === "custom" || (named.has(id) && branch.has(id)),
    );
    return [...piCaptureMessages(read, { notBefore })];
}
