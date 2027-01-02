/**
 * `/eidnara-memory-mark returned`, which OpenCode and Pi share: the user's word that a session which was deleted is back,
 * typed in that session. Behind a delete the daemon takes nothing of a session until it starts again or 4,096 others were
 * deleted, and then nothing that was said in it ahead of the delete. No harness tells a plugin of an import, and a session that is opened again can
 * be a mere reopening, so only this line says that the user means the return. No tool of a model sends it.
 */

import { caughtField } from "./guarded-read";
import { isHostCallError } from "./host-client/errors";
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
    sessionId: string;
    /** The folder that the line is for. */
    projectRoot: string;
    /** The other folders that a delete of the session goes to. What it took there is not told by the session's own folder. */
    otherRoots?: readonly string[];
    /** The name that the session's route has, or that its next one will. */
    person?: string;
    /** Whether this process held the session back by itself until the line came, whatever the daemon says of it. */
    wasHeldHere?: boolean;
    /** Sends one `memory.capture.return` on the session's route in the folder. */
    call: (projectRoot: string) => Promise<Record<string, unknown>>;
    /** Hands in again what the session holds of the last 48 hours, and answers how many jobs the daemon named for it: one for
     * each part that is queued now or that it knew before, and none for a part that it holds for a later pass or passes over.
     * `undefined` where the hand-in did not come to its end, as with capture off. */
    offerAgain: () => Promise<number | undefined>;
    /** Whether the session that asked is gone. */
    isCancelled: () => boolean;
}

export interface ReturnedAnswer {
    kind: "returned" | "not_deleted" | "failed";
    text: string;
}

/** The sessions, each in a folder and under a name, whose last line there ended with no offer that was owed: the daemon can have taken such a
 * session back behind a lost answer, and then says at the next line that no deletion holds it, or this process let go of
 * its own hold ahead of a line that failed. Each stands for a line that a user typed, and goes with the next answer. */
const owed = new Set<string>();

function countText(named: number | undefined): string {
    if (named === undefined)
        return "The hand-in of its messages from the last 48 hours did not come to its end just now. Some of them may have been taken. The rest is handed in as you go on here if capture is on; /eidnara-status says whether it is.";
    if (named === 0)
        return "None of its messages from the last 48 hours was queued just now. What you type here from now on can be read for memory.";
    const [messages, are, were] =
        named === 1 ? ["message", "is", "was"] : ["messages", "are", "were"];
    return `${named} ${messages} from its last 48 hours ${are} queued to be read for memory now, or ${were} known to Eidnara before.${countsParts(named)}`;
}

/** `undefined` where the session that asked is gone. */
export async function takeSessionBack(input: ReturnedInput): Promise<ReturnedAnswer | undefined> {
    const { sessionId, projectRoot } = input;
    if (input.isCancelled()) return undefined;
    let state: unknown;
    let why = "";
    let isUnsent = false;
    /** Whether one of the folders had something to end. */
    let isBack = false;
    try {
        for (const root of [...(input.otherRoots ?? []), projectRoot]) {
            state = undefined;
            ({ state } = await input.call(root));
            if (state !== "returned" && state !== "not_deleted") break;
            isBack ||= state === "returned";
        }
        if (isBack && state === "not_deleted") state = "returned";
    } catch (error) {
        state = undefined;
        isUnsent = isHostCallError(error) && caughtField(error, "kind") === "not_sent";
        why = error instanceof Error ? `\n\n${error.message}` : "";
    }
    const key = JSON.stringify([projectRoot, sessionId, input.person]);
    const isOwed = owed.has(key) || input.wasHeldHere === true;
    const isAnswered = ["returned", "not_deleted"].includes(state as string);
    // A clear no and a call that was not sent leave what is owed as it was, but behind another folder's yes.
    const isLost = !isAnswered && (isBack || (state !== "store_failed" && !isUnsent));
    if (isAnswered) owed.delete(key);
    else if (isLost || isOwed) owed.add(key);
    if (input.isCancelled()) return undefined;
    if (!isAnswered)
        return {
            kind: "failed",
            text: `## Eidnara Memory: Failed\n\nNo answer says that the session was taken back. To try again, run:\n${LINE}${why}`,
        };
    const elsewhere = `What a delete for other folders alone, or under another name, took stays out here too. For that, type ${LINE} in one of those folders, under that name.`;
    if (state === "not_deleted") {
        const text = [
            "## Eidnara Memory: Nothing Released Here",
            `Eidnara's daemon found no delete of this session in this folder under this name, so it changed nothing. ${elsewhere}`,
        ];
        if (isOwed) text.push(countText(await input.offerAgain()));
        return { kind: "not_deleted", text: text.join("\n\n") };
    }
    const named = await input.offerAgain();
    return {
        kind: "returned",
        text: [
            "## Eidnara Memory: Session Taken Back",
            `The delete of this session keeps none of its messages out of memory here any more, also none that came ahead of it. Deleting it again ends that. ${elsewhere}`,
            countText(named),
            ...(input.harness === "Pi"
                ? [
                      "Older text of the agent's that is still in the conversation can be handed in with your next request.",
                  ]
                : []),
        ].join("\n\n"),
    };
}
