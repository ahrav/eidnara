/**
 * `/eidnara-memory-mark drop-waiting [all] [--yes]`, which OpenCode and Pi share: it drops what the user typed and no
 * model has read for memory yet, for a user who is about to change a key or a sign-in. The daemon drops it by the write
 * that its seven days make, so a message that is offered again later is not queued anew.
 */

import { countsParts } from "./memory-capture";
import { MEMORY_MARK_COMMAND, MEMORY_MARK_CONFIRM_FLAG } from "./memory-mark-command";

const DROP_WORD = "drop-waiting";
const ALL_WORD = "all";

const USAGE = `Usage: /${MEMORY_MARK_COMMAND} ${DROP_WORD} [${ALL_WORD}] [${MEMORY_MARK_CONFIRM_FLAG}]. Without ${ALL_WORD} it drops the messages of this project alone.`;

export interface DropWaitingArgs {
    /** Every project of this harness, and not the session's alone. */
    all: boolean;
    /** Whether `--yes` stands on the line. */
    confirmed: boolean;
}

export type ParsedDropWaitingArgs =
    | { ok: true; args: DropWaitingArgs }
    | { ok: false; message: string };

/** `undefined` for the command's other forms. */
export function parseDropWaitingArgs(raw: string): ParsedDropWaitingArgs | undefined {
    const [first, ...rest] = raw.trim().toLowerCase().split(/\s+/);
    if (first?.replaceAll("_", "-") !== DROP_WORD) return undefined;
    const all = rest.includes(ALL_WORD);
    const confirmed = rest.includes(MEMORY_MARK_CONFIRM_FLAG);
    // Each word once and no other: what is dropped does not come back.
    if (rest.length !== Number(all) + Number(confirmed)) return { ok: false, message: USAGE };
    return { ok: true, args: { all, confirmed } };
}

export interface DropWaitingInput {
    args: DropWaitingArgs;
    harness: "OpenCode" | "Pi";
    /** Sends one `memory.capture.drop` on the session's route. */
    call: (body: { all: boolean; preview: boolean }) => Promise<Record<string, unknown>>;
    /** Asks the user where `args.confirmed` is false. Without it the answer names the line that confirms. */
    confirm?: (title: string, question: string) => Promise<boolean>;
    /** Whether the session that asked is gone; nothing is dropped then. */
    isCancelled: () => boolean;
}

export interface DropWaitingAnswer {
    kind: "dropped" | "nothing_waits" | "needs_confirmation" | "declined" | "failed";
    text: string;
}

interface Waiting {
    /** Under the request. */
    count: number;
    /** In the other projects of the harness, where the request is for one. */
    elsewhere: number;
}

const NOT_COUNTED = "The messages that wait could not be counted. Nothing was dropped.";
const NOT_KNOWN =
    "No answer says what was dropped, so some of the messages may be. /eidnara-status says how many wait in this project.";

function messages(count: number): string {
    return `${count} ${count === 1 ? "message" : "messages"}`;
}

/** `undefined` where the session that asked is gone. */
export async function dropWaitingMessages(
    input: DropWaitingInput,
): Promise<DropWaitingAnswer | undefined> {
    const { all, confirmed } = input.args;
    const line = `/${MEMORY_MARK_COMMAND} ${DROP_WORD}`;
    const ofWhich = all ? `all your projects in ${input.harness}` : "this project";
    const send = async (preview: boolean): Promise<Waiting | DropWaitingAnswer> => {
        let why = "";
        try {
            const { state, count, elsewhere } = await input.call({ all, preview });
            const isAnswered = state === (preview ? "waiting" : "dropped");
            if (isAnswered && typeof count === "number" && typeof elsewhere === "number") {
                return { count, elsewhere };
            }
        } catch (error) {
            why = error instanceof Error ? `\n\n${error.message}` : "";
        }
        const text = `## Eidnara Memory: Failed\n\n${preview ? NOT_COUNTED : NOT_KNOWN}${why}`;
        return { kind: "failed", text };
    };
    // A sign-in serves every project of the harness, and the status counts one.
    const others = ({ elsewhere }: Waiting): string[] => {
        if (elsewhere === 0) return [];
        const [wait, them] = elsewhere === 1 ? ["waits", "it"] : ["wait", "these"];
        return [
            `${elsewhere} more ${wait} in other projects. To drop ${them} too, run:\n${line} ${ALL_WORD}`,
        ];
    };
    const nothingWaits = (waiting: Waiting): DropWaitingAnswer => ({
        kind: "nothing_waits",
        text: [
            "## Eidnara Memory: Nothing Waits",
            `No message of ${ofWhich} waits to be read for memory.`,
            ...others(waiting),
        ].join("\n\n"),
    });

    if (input.isCancelled()) return undefined;
    if (!confirmed) {
        const waiting = await send(true);
        if ("kind" in waiting) return waiting;
        if (waiting.count === 0) return nothingWaits(waiting);
        const [wait, them] = waiting.count === 1 ? ["waits", "it"] : ["wait", "them"];
        const title = `Drop ${messages(waiting.count)}`;
        const question = `${title} of ${ofWhich} that ${wait} to be read for memory?${countsParts(waiting.count)} Nothing of ${them} is remembered.`;
        if (input.confirm === undefined) {
            const words = [line, ...(all ? [ALL_WORD] : []), MEMORY_MARK_CONFIRM_FLAG];
            return {
                kind: "needs_confirmation",
                text: [
                    "## Eidnara Memory: Confirmation Needed",
                    question,
                    `Nothing was dropped. To drop ${them}, run:\n${words.join(" ")}`,
                ].join("\n\n"),
            };
        }
        if (!(await input.confirm(title, question))) {
            return {
                kind: "declined",
                text: "## Eidnara Memory: Not Dropped\n\nNothing was dropped.",
            };
        }
        if (input.isCancelled()) return undefined;
    }
    const dropped = await send(false);
    if ("kind" in dropped) return dropped;
    if (dropped.count === 0) return nothingWaits(dropped);
    return {
        kind: "dropped",
        text: [
            "## Eidnara Memory: Dropped",
            `${messages(dropped.count)} dropped.${countsParts(dropped.count)} No memory is made of ${dropped.count === 1 ? "it" : "them"}.`,
            ...others(dropped),
            `${input.harness} still has its sessions: one that you open again sends its history to the model that you then use.`,
        ].join("\n\n"),
    };
}
