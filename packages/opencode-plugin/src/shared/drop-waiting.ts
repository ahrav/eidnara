/**
 * `/eidnara-memory-mark drop-waiting [all|read] [up-to-…] [--yes]`, which OpenCode and Pi share: it drops what the user
 * typed and no model has read for memory yet, for a user who is about to change a key or a sign-in. What a model has read
 * already stays until its memory is saved: the answer says how many such messages wait, and `read` drops those of the
 * session's project in their place. The daemon drops a message by the write
 * that a delete of the project makes, so it is not queued anew where its own session offers it again within 30 days. A fork
 * has another id, and what it offers is new to the daemon. The deletion of the session takes that memory of a drop away as
 * well, and the daemon then passes over what the session said ahead of the deletion. The yes to a question covers what
 * the question counted: the daemon says up to where it counted, and the dialog or the line that is a yes names that.
 * With `read` it covers these very messages.
 */

import { countsParts } from "./memory-capture";
import { MEMORY_MARK_COMMAND, MEMORY_MARK_CONFIRM_FLAG } from "./memory-mark-command";

const DROP_WORD = "drop-waiting";
const ALL_WORD = "all";
const READ_WORD = "read";
const THROUGH_WORD = /^up-to-([1-9][0-9]{0,18}-[0-9a-f]{16})$/;

const USAGE = `Usage: /${MEMORY_MARK_COMMAND} ${DROP_WORD} [${ALL_WORD}|${READ_WORD}] [${MEMORY_MARK_CONFIRM_FLAG}]. Without ${ALL_WORD} it drops the messages of this project alone. With ${READ_WORD} it drops those of this project that a model has read and whose memory is not saved yet, and no other.`;

export interface DropWaitingArgs {
    /** Every project of this harness, and not the session's alone. */
    all: boolean;
    /** What a model has read, in the place of what none has. Never beside `all`: the daemon takes it for one project. */
    read: boolean;
    /** Whether `--yes` stands on the line. */
    confirmed: boolean;
    /** Up to where the question counted that the line answers. Without it a `--yes` drops all that waits. */
    through?: string;
}

export type ParsedDropWaitingArgs =
    | { ok: true; args: DropWaitingArgs }
    | { ok: false; message: string };

/** `undefined` for the command's other forms. */
export function parseDropWaitingArgs(raw: string): ParsedDropWaitingArgs | undefined {
    const [first, ...rest] = raw.trim().toLowerCase().split(/\s+/);
    if (first?.replaceAll("_", "-") !== DROP_WORD) return undefined;
    const all = rest.includes(ALL_WORD);
    const read = rest.includes(READ_WORD);
    const confirmed = rest.includes(MEMORY_MARK_CONFIRM_FLAG);
    const [through] = rest.flatMap((word) => THROUGH_WORD.exec(word)?.[1] ?? []);
    // Each word once and no other: what is dropped does not come back.
    const known = Number(all || read) + Number(confirmed) + Number(through !== undefined);
    if (rest.length !== known || (through !== undefined && !confirmed)) {
        return { ok: false, message: USAGE };
    }
    const bound = through === undefined ? {} : { through };
    return { ok: true, args: { all, read, confirmed, ...bound } };
}

export interface DropWaitingBody {
    all: boolean;
    preview: boolean;
    /** Those that hold a frozen plan: what a model has read. */
    prepared?: true;
    /** What the answer to a preview named so. */
    through?: string;
}

export interface DropWaitingInput {
    args: DropWaitingArgs;
    /** The directory whose project `call` reaches. Absent where the harness did not name it for the session: then
     * nothing of one project is counted or dropped. */
    project: string | undefined;
    harness: "OpenCode" | "Pi";
    /** Sends one `memory.capture.drop` on the session's route. */
    call: (body: DropWaitingBody) => Promise<Record<string, unknown>>;
    /** Asks the user where `args.confirmed` is false. Without it the answer names the line that confirms. */
    confirm?: (title: string, question: string) => Promise<boolean>;
    /** Whether the session that asked is gone; nothing is dropped then. */
    isCancelled: () => boolean;
}

export interface DropWaitingAnswer {
    kind:
        | "dropped"
        | "nothing_waits"
        | "needs_confirmation"
        | "declined"
        | "outdated"
        | "busy"
        | "no_project"
        | "failed";
    text: string;
}

/** `unanswered`: the user's file gave the daemon no answer in time, or holds a key that Eidnara does not know. */
const REVIEWS_OF = ["sessions", "memories", "unanswered"] as const;
type ReviewOf = (typeof REVIEWS_OF)[number];

interface Waiting {
    /** Under the request. */
    count: number;
    /** In the other projects of the harness, where the request is for one. */
    elsewhere: number;
    /** Up to where a preview counted. */
    through?: string;
    /** Behind a drop: queued since the question, so not dropped. */
    since: number;
    /** What a model has read already and the request leaves. */
    left: number;
    /** Of what the user has a review on, which reads what they said from another store. */
    reviewOf?: ReviewOf;
}

const NOT_COUNTED = "The messages that wait could not be counted. Nothing was dropped.";
const NOT_KNOWN = "No answer says what was dropped, so some of the messages may be.";
const OUTDATED =
    'This yes answers no question that Eidnara\'s daemon asked about these messages. The question was about another project or harness or had another "all" or "read", or the daemon was started anew since then. Nothing was dropped.';
const OUTDATED_READ =
    "This yes does not fit the messages that wait now. Since the question the memory of one was saved or another one was read, or it was another question, or the daemon was started anew. Nothing was dropped.";
const BUSY =
    "Eidnara's daemon is saving a memory or its store is busy, so the drop did not begin. Nothing was dropped.";

function messages(count: number): string {
    return `${count} ${count === 1 ? "message" : "messages"}`;
}

const SAVED_STAYS = "A memory that was saved before the drop stays.";
/** What a receipt is no promise of: it names the messages that were in the queue, and shuts no way into it or out of it. */
const NO_FENCE = `${SAVED_STAYS} The drop changes no setting: what Eidnara takes in from now on, also a message that you typed a moment ago, goes the way it went before.`;
const ON_ITS_WAY = "A message that was already on its way to a model is not stopped.";

const isCount = (value: unknown): value is number =>
    Number.isSafeInteger(value) && Number(value) >= 0;

/** How far a drop reaches, for the question and for the receipt. */
function promise(
    { count, reviewOf }: Waiting,
    { harness, args }: Pick<DropWaitingInput, "harness" | "args">,
): string {
    const [noMemory, them, their, atAModel] =
        count === 1
            ? [
                  "Capture makes no memory of it, also when its session is opened again within 30 days. A fork that you made of that session can offer it again.",
                  "it",
                  "its",
                  "unless it is at a model already",
              ]
            : [
                  "Capture makes no memory of them, also when a session of theirs is opened again within 30 days. A fork that you made of it can offer them again.",
                  "them",
                  "their",
                  "but for one that is at a model already",
              ];
    const until =
        harness === "Pi"
            ? 'you delete the session and run /eidnara-forget, or the store is removed, as the README says under "Deleting what is stored of one Pi session"'
            : "you delete the session in OpenCode";
    const reading = args.read
        ? `The model that read ${them} has had ${their} words.`
        : `The drop keeps a model from reading ${them} for memory, ${atAModel}.`;
    const kept = `${noMemory} ${reading} Where Eidnara manages a session's context window, ${their} words also stay in that session's stored history in Eidnara's store until ${until}.`;
    // A drop leaves the store of sources as it is, which the reviews read.
    const reads = `can still send ${them} to its model and change a memory by ${them}`;
    switch (reviewOf) {
        case undefined:
            return kept;
        case "unanswered":
            return `${kept} Eidnara could not tell whether a review is on. One that is on ${reads}.`;
        default:
            return `${kept} The review of ${reviewOf} ${reads}.`;
    }
}

/** `undefined` where the session that asked is gone. */
export async function dropWaitingMessages(
    input: DropWaitingInput,
): Promise<DropWaitingAnswer | undefined> {
    const { all, read, confirmed } = input.args;
    const line = `/${MEMORY_MARK_COMMAND} ${DROP_WORD}`;
    const ofWhich = all
        ? `all your projects in ${input.harness}`
        : `this project in ${input.harness} (${JSON.stringify(input.project)})`;
    const again = [line, ...(all ? [ALL_WORD] : read ? [READ_WORD] : [])].join(" ");
    const ofRead = read ? ({ prepared: true } as const) : {};
    const countWaiting = async (): Promise<Waiting | DropWaitingAnswer> => {
        const waiting = await send({ all, preview: true, ...ofRead });
        // Without its bound a yes would cover what no question has named.
        const isBound = "kind" in waiting || waiting.count === 0 || waiting.through !== undefined;
        return isBound ? waiting : failed(NOT_COUNTED);
    };
    const failed = (what: string): DropWaitingAnswer => ({
        kind: "failed",
        text: `## Eidnara Memory: Failed\n\n${what}`,
    });
    const send = async (body: DropWaitingBody): Promise<Waiting | DropWaitingAnswer> => {
        const { preview } = body;
        let why = "";
        try {
            const answer = await input.call(body);
            const { state, count, elsewhere, through, review_of } = answer;
            // What waits with its memory written is no part of an answer that is about these alone.
            const left = read ? 0 : answer.prepared;
            // A count says nothing of what came since.
            const since = preview ? 0 : answer.since;
            if ((state === "outdated" || state === "busy") && !preview) {
                const held = state === "busy" ? BUSY : read ? OUTDATED_READ : OUTDATED;
                return {
                    kind: state,
                    text: `## Eidnara Memory: Not Dropped\n\n${held} To be asked again, run:\n${again}`,
                };
            }
            const reviewOf = REVIEWS_OF.find((known) => known === review_of);
            const isAnswered = state === (preview ? "waiting" : "dropped");
            const isWhole = isCount(count) && isCount(elsewhere) && isCount(since);
            if (isAnswered && isWhole && isCount(left)) {
                return {
                    count,
                    elsewhere,
                    since,
                    left,
                    ...(reviewOf === undefined ? {} : { reviewOf }),
                    ...(typeof through === "string" ? { through } : {}),
                };
            }
        } catch (error) {
            why = error instanceof Error ? `\n\n${error.message}` : "";
        }
        if (preview) return failed(`${NOT_COUNTED}${why}`);
        // The status counts one project, and where none waits it says nothing of it.
        return failed(
            `${NOT_KNOWN} To see how many still wait, run:\n${again}\nIt drops none without your yes.${why}`,
        );
    };
    // A sign-in serves every project of the harness, and the status counts one.
    const others = ({ elsewhere }: Waiting): string[] => {
        if (elsewhere === 0) return [];
        const [wait, them] = elsewhere === 1 ? ["waits", "it"] : ["wait", "these"];
        const how = read
            ? `type this line in a session of ${elsewhere === 1 ? "its project" : "each of their projects"}:\n${again}`
            : `run:\n${line} ${ALL_WORD}`;
        return [`${elsewhere} more ${wait} in other projects. To drop ${them} too, ${how}`];
    };
    // A drop that is silent of these would read as one of all that waits.
    const stay = ({ left }: Waiting): string[] => {
        if (left === 0) return [];
        const [stays, them] = left === 1 ? ["stays", "it"] : ["stay", "them"];
        const whose = left === 1 ? "its project" : "each of their projects";
        const how = all ? `type this line in a session of ${whose}:` : "run:";
        return [
            `${messages(left)} that a model has read already ${stays}, and a memory of ${them} can still be saved. To drop ${them} too, ${how}\n${line} ${READ_WORD}`,
        ];
    };
    // Who is about to change a key must not take the queue for empty.
    const later = ({ since }: Waiting): string[] => {
        if (since === 0) return [];
        // One of these can have been there at the question: a conflict took back what a model had read of it.
        const [wait, it] = since === 1 ? ["waits", "it"] : ["wait", "them"];
        return [
            `${messages(since)} ${wait} that this yes does not cover. To be asked about ${it}, run:\n${again}`,
        ];
    };
    const nothingWaits = (waiting: Waiting, behindADrop = ""): DropWaitingAnswer => ({
        kind: "nothing_waits",
        text: [
            "## Eidnara Memory: Nothing Waits",
            (waiting.since === 0
                ? `No message of ${ofWhich} ${read ? "that a model has read waits for its memory to be saved" : "waits to be read for memory"}.`
                : "None of the messages that this yes covers waits any more.") + behindADrop,
            ...stay(waiting),
            ...later(waiting),
            ...others(waiting),
            // A conflict takes a message from the ones that were read back to those that are not.
            ...(read ? [`To be asked about those that wait to be read, run:\n${line}`] : []),
        ].join("\n\n"),
    });

    if (input.isCancelled()) return undefined;
    if (!all && input.project === undefined) {
        return {
            kind: "no_project",
            text: `## Eidnara Memory: Not Dropped\n\n${input.harness} did not say for certain which project this session belongs to. Nothing was dropped. Start ${input.harness} again, open this session and run:\n${again}`,
        };
    }
    let { through } = input.args;
    if (!confirmed) {
        const waiting = await countWaiting();
        if ("kind" in waiting) return waiting;
        if (waiting.count === 0) return nothingWaits(waiting);
        const [wait, become, them] =
            waiting.count === 1 ? ["waits", "a memory", "it"] : ["wait", "memories", "them"];
        const which = read
            ? `a model has read and that can still become ${become}`
            : `${wait} to be read for memory`;
        const meanwhile = read
            ? ""
            : " One that a model gives back before you answer is dropped as well, but for one whose memory waits to be saved by then.";
        const title = `Drop ${messages(waiting.count)}`;
        const question = [
            `${title} of ${ofWhich} that ${which}?${countsParts(waiting.count)}${meanwhile} ${SAVED_STAYS} ${promise(waiting, input)}`,
            ...stay(waiting),
        ].join("\n\n");
        if (input.confirm === undefined) {
            const words = [again, `up-to-${waiting.through}`, MEMORY_MARK_CONFIRM_FLAG];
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
        through = waiting.through;
    }
    const bound = through === undefined ? {} : { through };
    const dropped = await send({ all, preview: false, ...ofRead, ...bound });
    if ("kind" in dropped) return dropped;
    if (dropped.count === 0) return nothingWaits(dropped, ` ${SAVED_STAYS}`);
    return {
        kind: "dropped",
        text: [
            "## Eidnara Memory: Dropped",
            `${messages(dropped.count)} of ${ofWhich} dropped.${countsParts(dropped.count)} ${promise(dropped, input)}`,
            ...stay(dropped),
            ...later(dropped),
            ...others(dropped),
            read ? NO_FENCE : `${ON_ITS_WAY} ${NO_FENCE}`,
            `${input.harness} still has its sessions: one that you open again sends its history to the model that you then use.`,
        ].join("\n\n"),
    };
}
