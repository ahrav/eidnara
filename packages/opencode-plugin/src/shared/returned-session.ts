/**
 * `/eidnara-memory-mark returned`, which OpenCode and Pi share: the user's word that a session which was deleted is back,
 * typed in that session. Behind a delete the daemon takes nothing of a session until it starts again, and then nothing
 * that was said in it ahead of the delete. No harness tells a plugin of an import, and a session that is opened again can
 * be a mere reopening, so only this line says that the user means the return. No tool of a model sends it.
 */

import { countsParts } from "./memory-capture";
import { MEMORY_MARK_COMMAND, RETURNED_WORD } from "./memory-mark-command";

const LINE = `/${MEMORY_MARK_COMMAND} ${RETURNED_WORD}`;

export type ParsedReturnedArgs = { ok: true } | { ok: false; message: string };

/** `undefined` for the command's other forms. */
export function parseReturnedArgs(raw: string): ParsedReturnedArgs | undefined {
    const [first, ...rest] = raw.trim().toLowerCase().split(/\s+/);
    if (first !== RETURNED_WORD) return undefined;
    return rest.length === 0 ? { ok: true } : { ok: false, message: `Usage: ${LINE}` };
}

export interface ReturnedInput {
    harness: "OpenCode" | "Pi";
    /** Sends one `memory.capture.return` on the session's route. */
    call: () => Promise<Record<string, unknown>>;
    /** Hands in again what the session holds of the last 48 hours, and answers how many parts of it the daemon took.
     * `undefined` where the hand-in did not come to its end, as with capture off. */
    offerAgain: () => Promise<number | undefined>;
    /** Whether the session that asked is gone. */
    isCancelled: () => boolean;
}

export interface ReturnedAnswer {
    kind: "returned" | "not_deleted" | "failed";
    text: string;
}

function countText(taken: number | undefined): string {
    if (taken === undefined)
        return "Its messages were not handed in just now. Those of the last 48 hours are handed in behind your next turn if capture is on; /eidnara-status says whether it is.";
    if (taken === 0)
        return "None of its messages from the last 48 hours was left to hand in. What you type here from now on can be read for memory.";
    const messages = taken === 1 ? "message" : "messages";
    return `${taken} ${messages} from its last 48 hours may now be read for memory.${countsParts(taken)}`;
}

/** `undefined` where the session that asked is gone. */
export async function takeSessionBack(input: ReturnedInput): Promise<ReturnedAnswer | undefined> {
    if (input.isCancelled()) return undefined;
    let state: unknown;
    let why = "";
    try {
        ({ state } = await input.call());
    } catch (error) {
        why = error instanceof Error ? `\n\n${error.message}` : "";
    }
    if (input.isCancelled()) return undefined;
    if (state === "not_deleted")
        return {
            kind: "not_deleted",
            text: "## Eidnara Memory: Nothing Was Held Back\n\nNo delete of this session holds its messages back in this folder under this name, so nothing was changed. If you deleted it in another folder or under another name, type the line there.",
        };
    if (state !== "returned")
        return {
            kind: "failed",
            text: `## Eidnara Memory: Failed\n\nNo answer says that the session was taken back. To try again, run:\n${LINE}${why}`,
        };
    const taken = await input.offerAgain();
    return {
        kind: "returned",
        text: [
            "## Eidnara Memory: Session Taken Back",
            "Eidnara takes memory from this session again, also from what was said in it ahead of its delete. Deleting it again ends that.",
            countText(taken),
            ...(input.harness === "Pi"
                ? ["What the agent said in it is handed in with your next request."]
                : []),
        ].join("\n\n"),
    };
}
