import { createHash } from "node:crypto";
import type { CompactionEntry, SessionEntry } from "@earendil-works/pi-coding-agent";
import { shownPlainText } from "@eidnara/opencode/config/schema/eidnara";
import {
    behindBlock,
    lacksHistory,
    summariesSince,
    withoutMemoryBlock,
} from "@eidnara/opencode/hooks/context/history-blocks";
import type { SummaryWait } from "@eidnara/opencode/hooks/context/request-ahead";
import {
    defaultTransformCaptureAdmission,
    ReferenceableAllowance,
    readOwnDataProperty,
    type TransformCaptureAdmission,
} from "@eidnara/opencode/hooks/context/transform-capture";
import {
    createTransformSessionClient,
    PassDeclined,
    type RustModeModuleClient,
    type TransformBoundary,
    type TransformPassOutcome,
} from "@eidnara/opencode/hooks/context/transform-session-client";
import { type PiTyped, piMessageText, piUserOffer } from "@eidnara/opencode/shared/memory-capture";
import { besideGivenFiles, filesAgain, filesInBytes, type GivenFiles } from "../given-files";

import type { PiBranchIndex, PiBranchReader } from "./pi-branch";
import {
    type ChangedContext,
    changedContext,
    NOTE_LEFT_OUT,
    withChange,
} from "./pi-changed-context";
import { isPiRole, PI_RESERVED_ID_PREFIX, type PiRow, piRowSize, withoutDetails } from "./pi-ck";
import { piRequestTokens } from "./pi-pass-inputs";

type Json = Record<string, unknown>;

/** The most of a prompt that a notice shows. */
const MAX_SHOWN_PROMPT_CHARS = 60;

function reservedPiId(role: string, entryId: string): string {
    return `${PI_RESERVED_ID_PREFIX}${role}:${entryId}`;
}

function rowEntry(id: string): { entryId: string; role?: string } | undefined {
    if (!id.startsWith(PI_RESERVED_ID_PREFIX)) return { entryId: id };
    const rest = id.slice(PI_RESERVED_ID_PREFIX.length);
    const separator = rest.indexOf(":");
    if (separator < 0) return undefined;
    return { role: rest.slice(0, separator), entryId: rest.slice(separator + 1) };
}

/**
 * The id of the message `entry` contributes to Pi's context when `message` is that message,
 * `null` when it is another, and `undefined` when the entry contributes none, as a system message
 * entry does because Pi's `context` event omits system messages. A live custom message is stamped
 * before its entry is written, so custom and branch summary messages match by content. The tool
 * results of one batch can share a millisecond, so a tool result matches the entry that answers it.
 */
function entryIdFor(entry: SessionEntry | undefined, message: Json): string | null | undefined {
    const record = entry as unknown as Json;
    switch (entry?.type) {
        case "message": {
            const own = record.message as Json | undefined;
            if (!own || own.role === "system") return undefined;
            const same =
                own.role === message.role &&
                own.timestamp === message.timestamp &&
                (own.role !== "toolResult" || own.toolCallId === message.toolCallId);
            return same ? entry.id : null;
        }
        case "custom_message":
            return message.role === "custom" &&
                message.customType === record.customType &&
                JSON.stringify(message.content) === JSON.stringify(record.content)
                ? reservedPiId("custom", entry.id)
                : null;
        case "branch_summary":
            if (!record.summary) return undefined;
            return message.role === "branchSummary" &&
                message.summary === record.summary &&
                message.fromId === record.fromId
                ? reservedPiId("branchSummary", entry.id)
                : null;
        default:
            return undefined;
    }
}

/** The first text of `message`, in which alone the daemon looks for given files. */
function firstText({ content }: Json): string {
    const texts = Array.isArray(content) ? content.filter((part) => part?.type === "text") : [];
    return piMessageText({ content: Array.isArray(content) ? texts.slice(0, 1) : content });
}

/**
 * A row carries the `type` and `parentId` of the session entry it was built from, so the daemon
 * reads native entry identity from the wire; a row whose entry cannot be read keeps its id and
 * message alone. For a message entry, `type` and `parentId` identify a match between the
 * handler's message and the stored message: `allowance` admits both and their JSON
 * serializations match, which {@link sameJsonText} decides from the two values.
 * The allowance bounds the comparison's work. The row of a matched user message carries
 * `userTyped: false` where `userOffer`, given the entry's id and stored text, offers anything
 * other than that text, and beside it the offer as `typedLine` where it is a well-formed string
 * that is not blank and the text begins with it, in both without the files that were given with the message. Its `typedAt`
 * is the offer's time, where it has one. With `filesIn` the row says where those files stand, also where the message is
 * not the stored one: where they stand no longer as they were given, `filesIn` looks for them in its first text.
 */
export function entryRow(
    id: string,
    message: Json,
    reader: PiBranchReader,
    allowance: ReferenceableAllowance,
    userOffer?: (entryId: string, stored: string) => PiTyped,
    filesIn?: PiPassInputs["filesIn"],
): PiRow {
    const entryId = rowEntry(id)?.entryId;
    const entry = entryId === undefined ? undefined : reader.getEntry(entryId);
    if (!entry) return { id, message };
    const row = { id, type: entry.type, parentId: entry.parentId ?? null };
    if (entry.type === "message") {
        const stored = (entry as unknown as Json).message as Json | undefined;
        const matches = allowance.admits(message, stored) && sameJsonText(message, stored);
        if (!matches) {
            const files = filesIn && userOffer?.(entry.id, "").files;
            // What the comparison has refused can hold an accessor, and only plain data is read.
            if (!files || !new ReferenceableAllowance().admits(message, stored))
                return { id, message };
            const shown = firstText(message);
            const now = filesAgain(shown, firstText(stored ?? {}), files) ?? filesIn(shown, id);
            return { id, ...(now && { givenFiles: filesInBytes(shown, now) }), message };
        }
        if (stored?.role === "user" && userOffer) {
            const text = piMessageText(stored);
            const { text: offer, at, files: given } = userOffer(entry.id, text);
            const typedAt = at === undefined ? {} : { typedAt: at };
            const own = besideGivenFiles(text, given);
            const files = filesIn && given && { givenFiles: filesInBytes(text, given) };
            if (offer !== own) {
                // An offer that ends inside a surrogate pair has no UTF-8 form, and the host refuses a body that holds one.
                const line =
                    offer?.trim() &&
                    own.startsWith(offer) &&
                    (offer as string & { isWellFormed(): boolean }).isWellFormed()
                        ? { typedLine: text.slice(0, text.length - own.length + offer.length) }
                        : {};
                return { ...row, userTyped: false, ...line, ...typedAt, ...files, message };
            }
            return { ...row, ...typedAt, ...files, message };
        }
    }
    return { ...row, message };
}

function isMessageEntry(entry: SessionEntry | undefined, role: string): boolean {
    return (
        entry?.type === "message" &&
        ((entry as unknown as Json).message as Json | undefined)?.role === role
    );
}

function separatesResultFromCall(entry: SessionEntry | undefined): boolean {
    if (entry === undefined) return false;
    switch (entry.type) {
        case "message":
            return isMessageEntry(entry, "toolResult") || isMessageEntry(entry, "system");
        case "custom_message":
        case "branch_summary":
        case "compaction":
            return false;
        default:
            return true;
    }
}

function failedAssistant(entry: SessionEntry): boolean {
    const message = (entry as unknown as Json).message as Json | undefined;
    return (
        entry.type === "message" && message?.role === "assistant" && message.stopReason === "error"
    );
}

/** The newest entry whose message Pi sends. A failed answer is none: Pi drops it and sends the same request again. */
function newestSent(branch: PiBranchIndex, reader: PiBranchReader): string | undefined {
    for (let at = branch.length - 1; at >= 0; at -= 1) {
        const id = branch.idAt(at);
        const entry = id === undefined ? undefined : reader.getEntry(id);
        const isSent =
            entry?.type === "custom_message" ||
            entry?.type === "branch_summary" ||
            (entry?.type === "message" &&
                entry.message.role !== "system" &&
                !failedAssistant(entry));
        if (isSent) return id;
    }
    return undefined;
}

export class PiAlignment {
    /** Ids from the end: `fromEnd[k]` names message `messages.length - 1 - k`. */
    private readonly fromEnd: string[] = [];
    private cursor: number;
    private failed = false;
    entriesRead = 0;

    constructor(
        private readonly messages: readonly Json[],
        private readonly branch: PiBranchIndex,
        private readonly reader: PiBranchReader,
    ) {
        this.cursor = branch.length - 1;
    }

    idAt(index: number): string | undefined {
        const k = this.messages.length - 1 - index;
        if (k < 0) return undefined;
        while (!this.failed && this.fromEnd.length <= k) this.step();
        return this.fromEnd[k];
    }

    holds(id: string): boolean {
        const row = rowEntry(id);
        if (!row) return false;
        const position = this.branch.indexOf(row.entryId);
        if (position === undefined || this.branch.omits(row.entryId)) return false;
        const compaction = this.branch.latestCompaction();
        if (row.role === "compactionSummary") return position === compaction;
        if (compaction === undefined || position >= compaction) return true;
        const compactionId = this.branch.idAt(compaction);
        const entry = compactionId === undefined ? undefined : this.reader.getEntry(compactionId);
        const firstKept = (entry as { firstKeptEntryId?: unknown } | undefined)?.firstKeptEntryId;
        const keptFrom = typeof firstKept === "string" ? this.branch.indexOf(firstKept) : undefined;
        return keptFrom === undefined || position >= keptFrom;
    }

    private step(): void {
        const next = this.messages.length - 1 - this.fromEnd.length;
        const message = this.messages[next] as Json;
        if (next === 0 && message.role === "compactionSummary") {
            const compaction = this.branch.latestCompaction();
            const id = compaction === undefined ? undefined : this.branch.idAt(compaction);
            if (id === undefined) this.failed = true;
            else this.fromEnd.push(reservedPiId("compactionSummary", id));
            return;
        }
        while (this.cursor >= 0) {
            const id = this.branch.idAt(this.cursor);
            this.cursor -= 1;
            this.entriesRead += 1;
            const entry = id === undefined ? undefined : this.reader.getEntry(id);
            if (!entry) break;
            let matched: ReturnType<typeof entryIdFor>;
            try {
                matched = entryIdFor(this.branch.projected(entry), message);
            } catch {
                // What is no JSON, as a ring in another extension's note, stands in no entry.
                break;
            }
            if (matched === undefined) continue;
            if (matched !== null) {
                this.fromEnd.push(matched);
                return;
            }
            if (failedAssistant(entry)) continue;
            break;
        }
        this.failed = true;
    }
}

export interface PiPassInputs {
    sessionId: string;
    messages: readonly Json[];
    reader: PiBranchReader;
    /** The session's own messages, as Pi has them ahead of every extension's change. */
    sessionMessages?: () => readonly Json[];
    projectRoot: string;
    /**
     * Whether the session's project configuration lets Eidnara fold. Only then does a window end at
     * the daemon's cap; otherwise the pass submits the array to its end.
     */
    eidnaraFolds: boolean;
    /** Looks for given files in the text of a row, where the user's list of transient tools takes one for a result. */
    filesIn?: ((text: string, row: string) => GivenFiles | undefined) | undefined;
    contextLimit: number | undefined;
    /** The whole window of the model. No room for the answer is taken off, and the provider can count a request up to it. */
    longestInput?: number | undefined;
    /**
     * The selected model routes each request to another one, whose window nobody names here. The
     * limit is then no measure of what may be added to a request that is over it.
     */
    routed?: boolean;
    /** The model that the request goes to. */
    model?: { provider: string; id: string } | undefined;
    /** Called when the request begins to wait for a running summary or for the daemon, and when that was in vain. */
    waits?: (wait: SummaryWait) => void;
    /** Pi's own signal of the turn, aborted when the user stops it. */
    turn?: AbortSignal | undefined;
    /** `completedAtMs(index)` returns the session-write timestamp for the message at `index`. */
    fields(
        messages: readonly Json[],
        completedAtMs: (index: number) => number | undefined,
    ): Record<string, unknown>;
}

export interface PiPassResult {
    /** Pi's replacement array; present only when this pass applied the daemon's output. */
    messages?: Json[];
    outcome?: TransformPassOutcome;
    /**
     * What {@link missingTurns} found, where this pass asked for the summaries' ends, began at the newest of them and was
     * applied. Without that the agent got other messages than those behind it.
     */
    missing?: MissingTurns;
    /** Work counters: branch entries the index sync and the alignment read. */
    branchEntriesVisited: number;
    entriesAligned: number;
}

/**
 * The compaction Pi commits for an eviction (spec D3, D13). The digest of `summary` in `details`
 * marks the committed entry as Eidnara's own.
 */
export interface PiEviction {
    summary: string;
    firstKeptEntryId: string;
    tokensBefore: number;
    details: { sequence: number; eidnaraSummarySha256: string };
}

/** The rendered boundary the daemon acknowledged and what an eviction through it writes. */
interface Acknowledged {
    boundary: TransformBoundary;
    summary: string;
}

/**
 * An m0 text without the `<user-profile>` block, or `undefined` where the block or the documents
 * ahead of it do not end. The wire document gives the block its place: at the start, or right behind
 * the project documents. A system message further on can quote the same tags. The daemon escapes the
 * rest, so each first closing tag is the block's own, and a text with neither tag has no profile. The
 * daemon masks a secret in m0 as a whole, and the mask can take the end of a block along. A closing tag behind the
 * opening one of a later section is then none of the block: no section has such a tag in it as it is, but for a system
 * message.
 */
function withoutProfile(m0: string): string | undefined {
    if (!m0.includes("user-profile>\n")) return m0;
    const isAheadOf = (section: RegExp) => (at: number) => {
        const opening = m0.search(section);
        return opening < 0 || at <= opening + 1;
    };
    const isDocsEnd = isAheadOf(/\n<(?:user-profile|covered-system-messages)>\n/);
    const isProfileEnd = isAheadOf(/\n<covered-system-messages>\n/);
    const from = behindBlock(m0, "project-docs", 0, "\n\n", isDocsEnd);
    const end = from < 0 ? -1 : behindBlock(m0, "user-profile", from, "\n\n", isProfileEnd);
    return end < 0 ? undefined : m0.slice(0, from) + m0.slice(end);
}

/**
 * What an eviction writes of an m0 text: all but the user's profile and the project memory. Pi keeps
 * the text in its session file, shares and exports it with the session, and hands it to its own model
 * when it compacts by itself; the two hold what the user said in other sessions. Where the latest
 * compaction is one that this wrote, a declined pass therefore sends neither. A text that is the
 * memory block alone leaves nothing to write, and `undefined` says that a profile or a memory cannot
 * be told from the rest, or that m0 lacks its history. Pi would drop the folded turns for what is left.
 */
function historyOf(m0: string): string | undefined {
    if (lacksHistory(m0)) return undefined;
    const withoutMemory = withoutMemoryBlock(m0);
    return withoutMemory === undefined ? undefined : withoutProfile(withoutMemory);
}

/**
 * The ranges of the summaries that `text` tells, by the line that each begins with. The daemon
 * indents such a line inside a summary.
 */
function toldRanges(text: string): Set<string> {
    return new Set(Array.from(text.matchAll(/^## (\d+-\d+) ·/gm), ([, range]) => range as string));
}

/** The text behind the first kept entry that Pi wants before it compacts again, where no setting says otherwise: 20,000 tokens of four characters. */
const PI_KEPT_CHARS = 80_000;

function sha256Hex(text: string): string {
    return createHash("sha256").update(text).digest("hex");
}

function textOf(message: Json | undefined): string | undefined {
    const content = message?.content;
    if (typeof content === "string") return content;
    if (!Array.isArray(content)) return undefined;
    return content
        .map((part) => ((part as Json).type === "text" ? String((part as Json).text) : ""))
        .join("");
}

export interface PiTransformOptions {
    moduleClient: RustModeModuleClient;
    branchOf: (sessionId: string) => PiBranchIndex;
    captureAdmission?: TransformCaptureAdmission;
    /**
     * The texts this process paired with a session's user entries, as the checkpoint reads them.
     * Without it a row reads the branch's records alone, so a pairing that outranks a record, or
     * a record not yet written, does not reach the row.
     */
    typedFor?: (sessionId: string) => (entryId: string) => PiTyped | undefined;
}

/** The latest compaction entry on `branch`, read through `reader`. */
function latestCompaction(
    branch: PiBranchIndex,
    reader: PiBranchReader,
): CompactionEntry | undefined {
    const latest = branch.latestCompaction();
    const entry = latest === undefined ? undefined : reader.getEntry(branch.idAt(latest) ?? "");
    return entry?.type === "compaction" ? entry : undefined;
}

/** Characters of a summary that are hashed at most; a longer one is not taken for an eviction's. */
const MAX_MARKED_SUMMARY_CHARS = 4 * 1024 * 1024;

/**
 * The summary of `committed`, a compaction entry, where an Eidnara eviction wrote it: a hook gave
 * it, and its `details` hold the sequence and the digest of that text. Any other compaction gives
 * `undefined`. Its fields are another program's and can hold anything, so each is read as own data,
 * and the text is hashed only once everything else fits.
 */
function evictedSummary(committed: CompactionEntry | undefined): string | undefined {
    const summary = readOwnDataProperty(committed, "summary");
    const details = readOwnDataProperty(committed, "details");
    const digest = readOwnDataProperty(details, "eidnaraSummarySha256");
    return readOwnDataProperty(committed, "fromHook") === true &&
        typeof summary === "string" &&
        summary.length <= MAX_MARKED_SUMMARY_CHARS &&
        Number.isSafeInteger(readOwnDataProperty(details, "sequence")) &&
        typeof digest === "string" &&
        digest === sha256Hex(summary)
        ? summary
        : undefined;
}

/**
 * The first message from `index` on that may start what stands behind a window: the one behind the
 * last `toolResult` ahead of the next assistant message, or `index` where none comes. Such a result
 * answers a `toolCall` of the assistant message before it, and messages of other roles can stand
 * between the results of one.
 */
export function behindAnswers(messages: readonly unknown[], index: number): number {
    let start = index;
    for (let at = index; at < messages.length; at += 1) {
        const role = (messages[at] as Json | undefined)?.role;
        if (role === "assistant") break;
        if (role === "toolResult") start = at + 1;
    }
    return start;
}

/** Turns of the branch that the agent does not have. */
export interface MissingTurns {
    /** The first prompt behind which some are missing. */
    readonly prompt: string;
    /** The newest end of a summary of another branch: it tells this loss from an earlier one. */
    readonly end: string;
}

/**
 * The turns that are missing from what the agent gets, `undefined` where none is known to be. An earlier build could store a
 * summary of this branch behind those of another one that the user had left. The newest of `anchors`, the ends of the
 * session's summaries from the newest on, is on this branch then, so the daemon takes all of them for sound, and an older
 * one is on none of its entries. Where the newest is not on it either, the user has just moved, and the daemon removes what
 * does not stand. An end whose entry the session no longer has says nothing.
 */
export function missingTurns(
    anchors: readonly TransformBoundary[],
    branch: PiBranchIndex,
    reader: PiBranchReader,
): MissingTurns | undefined {
    const [newest, ...older] = anchors.map(({ mid }) => rowEntry(mid)?.entryId);
    if (newest === undefined || branch.indexOf(newest) === undefined) return undefined;
    let end: string | undefined;
    let parting = branch.length;
    const seen = new Set<string>();
    for (const id of older) {
        if (id === undefined || branch.indexOf(id) !== undefined) continue;
        const at = partingOf(id, branch, reader, seen);
        if (at === undefined) continue;
        end ??= id;
        parting = Math.min(parting, at);
    }
    if (end === undefined) return undefined;
    for (let index = parting; index < branch.length; index += 1) {
        const entry = reader.getEntry(branch.idAt(index) ?? "");
        if (entry?.type === "message" && entry.message.role === "user")
            return { prompt: piMessageText(entry.message), end };
    }
    return undefined;
}

/**
 * Where on the branch the entries begin that are not above `id`. `undefined` where the session lacks one on the way up, and
 * where the way comes to an entry of `seen`: an earlier walk went on from there, or a damaged file leads in a circle.
 */
function partingOf(
    id: string,
    branch: PiBranchIndex,
    reader: PiBranchReader,
    seen: Set<string>,
): number | undefined {
    for (let above: string | null = id; above !== null; ) {
        const index = branch.indexOf(above);
        if (index !== undefined) return index + 1;
        if (seen.has(above)) return undefined;
        seen.add(above);
        const entry = reader.getEntry(above);
        if (!entry) return undefined;
        above = entry.parentId ?? null;
    }
    return 0;
}

/** What the user reads of {@link missingTurns}. */
export function missingTurnsNotice({ prompt }: MissingTurns): string {
    const line = prompt.slice(0, 1_000).replace(/\s+/g, " ").trim();
    const shown = shownPlainText(line, MAX_SHOWN_PROMPT_CHARS);
    const place = shown === "" ? "an earlier prompt of yours" : `your prompt “${shown}”`;
    return `The agent does not have some of the turns behind ${place}. An earlier version of Eidnara put summaries of another branch in their place. Pi still shows them. If the agent needs them, say the essential once more, or go back to that prompt with /tree and go on from there, which leaves what came after it behind.`;
}

/**
 * What Pi gets for `own`, which the daemon had without its `details`: `own` itself, or `served` with them where the
 * daemon edited it.
 */
function withDetailsOf(own: Json, served: Json): Json {
    if (sameJsonText(served, withoutDetails(own))) return own;
    const details = Object.getOwnPropertyDescriptor(own, "details");
    return details ? Object.defineProperty({ ...served }, "details", details) : served;
}

export function createPiTransform(options: PiTransformOptions) {
    const client = createTransformSessionClient({ moduleClient: options.moduleClient });
    const admission = options.captureAdmission ?? defaultTransformCaptureAdmission;
    /** Sessions whose latest admitted pass returned nothing, or an array let grow past the limit. */
    const declined = new Set<string>();
    const acknowledged = new Map<string, Acknowledged>();

    async function run(inputs: PiPassInputs): Promise<PiPassResult> {
        let session: readonly Json[] | undefined;
        try {
            session = inputs.sessionMessages?.();
        } catch {
            // Pi cannot read its branch as a whole. The alignment looks at each message by itself.
        }
        let change: ChangedContext | null | undefined;
        try {
            change = session && changedContext(inputs.messages, session);
        } catch {
            // A message that is no JSON is none of the changes that are taken.
            change = null;
        }
        return pass(change ? { ...inputs, messages: change.messages } : inputs, change);
    }

    async function pass(
        inputs: PiPassInputs,
        change: ChangedContext | null | undefined,
    ): Promise<PiPassResult> {
        const branch = options.branchOf(inputs.sessionId);
        const branchEntriesVisited = branch.sync(inputs.reader);
        const hostLength = inputs.messages.length;
        // If options.typedFor throws, the pass exits before admission.admit acquires the session lease.
        const typed = options.typedFor?.(inputs.sessionId);
        const admitted = admission.admit(inputs.sessionId);
        const alignment = new PiAlignment(change?.own ?? inputs.messages, branch, inputs.reader);
        if ("declined" in admitted) {
            // Pi sends its own array, and the next pass has to know of it. A turn that is over sends none.
            if (!inputs.routed && !inputs.turn?.aborted)
                client.sentUnchanged(inputs.sessionId, alignment.idAt(hostLength - 1));
            return { branchEntriesVisited, entriesAligned: alignment.entriesRead };
        }
        // Pi waits for this pass before it goes back to the prompt, so a stop by the user ends the pass.
        // Ahead of the daemon's answer it then says nothing of the session: whether Pi's own compaction may go ahead
        // stays as it was. Behind the answer the pass counts for that as any other.
        const { turn } = inputs;
        const wasDeclined = declined.has(inputs.sessionId);
        const stop = () => {
            admitted.lease.requestCancel(`the turn of ${inputs.sessionId} was stopped`);
            if (!wasDeclined) declined.delete(inputs.sessionId);
        };
        declined.add(inputs.sessionId);
        turn?.addEventListener("abort", stop, { once: true });
        if (turn?.aborted) stop();
        const slotRows = new Map<number, PiRow>();
        // Pi's message of each row that goes without its `details`, by its id: the row can come back from an earlier pass.
        const ownOf = new Map<string, Json>();
        // An attempt compares its rows within its own allowance: the client calls `preflight`
        // once per attempt, before the attempt's first window read.
        let allowance = new ReferenceableAllowance();
        const userOffer = (entryId: string, stored: string) =>
            piUserOffer(stored, typed?.(entryId), branch.recorded(entryId));
        const rows = (start: number, end: number, fresh: boolean): PiRow[] | undefined => {
            const window: PiRow[] = [];
            for (let index = end - 1; index >= start; index -= 1) {
                let row = fresh ? undefined : slotRows.get(index);
                if (!row) {
                    const id = alignment.idAt(index);
                    const message = inputs.messages[index] as Json;
                    if (id === undefined)
                        throw new PassDeclined(inputs.sessionId, "context_changed");
                    if (!isPiRole(message.role)) return undefined;
                    row =
                        message === NOTE_LEFT_OUT
                            ? { id, message }
                            : entryRow(
                                  id,
                                  message,
                                  inputs.reader,
                                  allowance,
                                  userOffer,
                                  inputs.filesIn,
                              );
                    // The row of a message entry has its type only where the message has been read whole.
                    const isRead = row.type === "message";
                    if (!isRead && !new ReferenceableAllowance().admits(message)) {
                        row = { ...row, message: withoutDetails(message) };
                        ownOf.set(id, message);
                    }
                    slotRows.set(index, row);
                }
                window.push(row);
            }
            return window.reverse();
        };
        let replacement: Json[] | undefined;
        // What an eviction would write of the messages that the daemon puts ahead of Pi's.
        let summary = "";
        let missing: MissingTurns | undefined;
        /** The newest end that was listed, and the message that the pass begins at. */
        let newestEnd: string | undefined;
        let beginsAt: string | undefined;
        const passing = client.run(inputs.sessionId, admitted.lease, {
            serializerProfile: "pi",
            invocationProfile: "pi-heuristic",
            host: {
                length: hostLength,
                idAt: (index) => alignment.idAt(index),
                holds: (id) => alignment.holds(id),
                newestHeld: () => newestSent(branch, inputs.reader),
                listed(anchors) {
                    newestEnd = anchors[0]?.mid;
                    // Without folds the pass sends every turn.
                    missing = inputs.eidnaraFolds
                        ? missingTurns(anchors, branch, inputs.reader)
                        : undefined;
                },
            },
            preflight: async () => {
                if (change === null) throw new PassDeclined(inputs.sessionId, "context_changed");
                allowance = new ReferenceableAllowance();
                return inputs.projectRoot;
            },
            readWindow: (start, end) => rows(start, end, true),
            ...(inputs.eidnaraFolds
                ? {
                      measure: () => (index: number) => {
                          const id = alignment.idAt(index);
                          const message = inputs.messages[index] as Json;
                          if (id === undefined || !isPiRole(message.role)) return undefined;
                          return piRowSize({ id, message });
                      },
                  }
                : {}),
            besideBytes: () => change?.otherBytes ?? 0,
            restStart: (index) => behindAnswers(inputs.messages, index),
            idOf: (value) => (value as PiRow).id,
            textAhead: (value) =>
                (value as PiRow).id.startsWith(`${PI_RESERVED_ID_PREFIX}synthetic:`)
                    ? textOf((value as PiRow).message)
                    : undefined,
            liveWindow: (start, end) => rows(start, end, false),
            contextLimit: () => inputs.contextLimit,
            ...(inputs.routed
                ? {}
                : {
                      userBytesAt(index: number) {
                          const message = inputs.messages[index] as Json;
                          if (message.role === "assistant") return null;
                          return message.role === "user"
                              ? Buffer.byteLength(piMessageText(message))
                              : undefined;
                      },
                      requestTokensAt: (index: number) =>
                          piRequestTokens(inputs.messages[index], inputs.model),
                      longestInput: () => inputs.longestInput,
                  }),
            isCompacted: () => inputs.messages[0]?.role === "compactionSummary",
            waits: (wait) => inputs.waits?.(wait),
            turn,
            prepare: async (members, _assertCurrent, end) => {
                const window = members as PiRow[];
                beginsAt = window[0]?.id;
                const writtenAt = (index: number): number | undefined => {
                    const id =
                        index < window.length
                            ? window[index]?.id
                            : alignment.idAt(end + index - window.length);
                    const entry = id === undefined ? undefined : inputs.reader.getEntry(id);
                    return entry ? Date.parse(entry.timestamp) : undefined;
                };
                return {
                    // Through the newest message, which stands behind a window that ends at the cap.
                    fields: inputs.fields(
                        [...window.map((row) => row.message), ...inputs.messages.slice(end)],
                        writtenAt,
                    ),
                };
            },
            publicationRejection: () => null,
            failOpen: false,
            publish(values, _window, boundaryIndex, end) {
                const messages = [
                    ...values.map((value) => {
                        const { id, message } = value as PiRow;
                        const own = ownOf.get(id);
                        return own ? withDetailsOf(own, message) : message;
                    }),
                    ...inputs.messages.slice(end),
                ];
                // Read here and not behind the publication: a first message that does not read
                // fails the pass before anything of it is promoted, and Pi keeps its own array.
                const history = historyOf(textOf(messages[0]) ?? "");
                summary = history ?? "";
                const second = values[1] as PiRow | undefined;
                if (
                    history !== undefined &&
                    second?.id.startsWith(`${PI_RESERVED_ID_PREFIX}synthetic:`)
                ) {
                    const since = summariesSince(textOf(second.message) ?? "");
                    // The boundary covers the summaries of m1 too, so Pi would drop their turns.
                    if (since === undefined) summary = "";
                    else if (since) summary = summary ? `${summary}\n\n${since}` : since;
                }
                if (change) {
                    const places = new Map<string | undefined, number>();
                    for (let index = boundaryIndex; index < end; index += 1)
                        places.set(alignment.idAt(index), index);
                    replacement = withChange(
                        change,
                        messages.map((message, at) => ({
                            message,
                            index:
                                at < values.length
                                    ? places.get((values[at] as PiRow).id)
                                    : end + at - values.length,
                        })),
                    );
                } else replacement = messages;
                return undefined;
            },
            applied({ boundary, grew }) {
                // An applied pass at a rendered boundary leads with m0 and m1, which hold what the
                // boundary covers; one with no boundary, as after a store reset, leaves nothing to
                // evict.
                if (boundary && summary) acknowledged.set(inputs.sessionId, { boundary, summary });
                else acknowledged.delete(inputs.sessionId);
                // A declined pass returns nothing, so Pi keeps its own array. A pass let grow past
                // the limit came with no fold either, so Pi's compaction stays the recovery too.
                if (!grew) declined.delete(inputs.sessionId);
            },
        });
        // One signal spans every pass of a run.
        const outcome = await passing.finally(() => turn?.removeEventListener("abort", stop));
        // Behind a cut of Pi's own or an edit of its context that leaves the newest end out, the pass begins elsewhere.
        const hides = outcome?.kind === "applied" && beginsAt === newestEnd;
        return {
            ...(replacement ? { messages: replacement } : {}),
            outcome,
            ...(missing && hides ? { missing } : {}),
            branchEntriesVisited,
            entriesAligned: alignment.entriesRead,
        };
    }

    /**
     * The compaction that evicts the history before the acknowledged rendered boundary: its end
     * entry is the first kept entry, so the boundary stays in view (C3). `undefined` when no
     * boundary is acknowledged, its end entry is off the branch (as after a navigation), the
     * latest context edit naming its end entry omits it (a later edit with content restores it),
     * or the branch's latest compaction already evicted through it, whichever path committed that
     * one.
     *
     * An eviction of an earlier build can lack summaries, and is then written again at its own cut.
     * Pi refuses a compaction there, and shows that as a failed one, until enough stands behind the
     * cut. So one that Pi has not asked for (`"unasked"`) waits until then. It makes nothing shorter,
     * so an overflow, which Pi tries to mend once, gets none (`"overflow"`).
     */
    function eviction(
        sessionId: string,
        reader: PiBranchReader,
        tokensBefore: number,
        cause: "asked" | "unasked" | "overflow" = "asked",
    ): PiEviction | undefined {
        const ack = acknowledged.get(sessionId);
        if (!ack) return undefined;
        // Eviction keeps from `row.entryId`. A `compactionSummary` row names a compaction entry,
        // so eviction requires a boundary on a message, custom message, or branch summary row.
        const row = rowEntry(ack.boundary.mid);
        if (!row || row.role === "compactionSummary") return undefined;
        const branch = options.branchOf(sessionId);
        branch.sync(reader);
        let keptAt = branch.indexOf(row.entryId);
        // A boundary a context edit omits is out of Pi's context, so it keeps nothing in view.
        if (keptAt === undefined || branch.omits(row.entryId)) return undefined;
        // The walk skips intervening settings, labels, session info, extension entries, system
        // messages, entries a context edit omits, branch summaries with no summary text, and
        // sibling results to keep each `toolResult` with the assistant message carrying its
        // call; Pi can append those while a tool runs. Each contributes no message to Pi's context.
        const passes = (id: string) => {
            const entry = reader.getEntry(id);
            if (entry?.type === "branch_summary" && !entry.summary) return true;
            return branch.omits(id) || separatesResultFromCall(entry);
        };
        while (keptAt > 0 && passes(branch.idAt(keptAt) ?? "")) {
            keptAt -= 1;
        }
        const kept = branch.idAt(keptAt);
        if (kept === undefined) return undefined;
        const committed = latestCompaction(branch, reader);
        if (committed) {
            const committedAt = branch.indexOf(committed.firstKeptEntryId) ?? -1;
            const text = readOwnDataProperty(committed, "summary");
            // An earlier build wrote the profile and the memory as well.
            const written = typeof text === "string" ? (historyOf(text) ?? text) : undefined;
            const details = readOwnDataProperty(committed, "details");
            const lacksSummaries = (): boolean => {
                const told = toldRanges(written ?? "");
                return [...toldRanges(ack.summary)].some((range) => !told.has(range));
            };
            const isRefused = (): boolean => {
                let chars = 0;
                for (let at = branch.length - 1; at > keptAt && chars < PI_KEPT_CHARS; at -= 1) {
                    const entry = reader.getEntry(branch.idAt(at) ?? "");
                    if (entry?.type === "message")
                        chars += piMessageText(entry.message as { content?: unknown }).length;
                }
                return chars < PI_KEPT_CHARS;
            };
            // At the same cut, a compaction with this very text leaves nothing to evict, whoever
            // wrote it and with profile and memory or without, and neither does an eviction of this
            // boundary that tells every summary, whose m0 can have changed since. A sequence without
            // a digest beside it can be another extension's number.
            const repeated =
                written === ack.summary ||
                (readOwnDataProperty(details, "sequence") === ack.boundary.sequence &&
                    readOwnDataProperty(details, "eidnaraSummarySha256") !== undefined &&
                    (cause === "overflow" ||
                        !lacksSummaries() ||
                        (cause === "unasked" && isRefused())));
            // A compaction that keeps less leaves nothing to evict either.
            if (committedAt > keptAt || (committedAt === keptAt && repeated)) return undefined;
        }
        return {
            summary: ack.summary,
            firstKeptEntryId: kept,
            tokensBefore,
            details: {
                sequence: ack.boundary.sequence,
                eidnaraSummarySha256: sha256Hex(ack.summary),
            },
        };
    }

    return {
        run,
        eviction,
        /** The summary of the branch's latest compaction, where an Eidnara eviction committed it. */
        committedEviction(sessionId: string, reader: PiBranchReader): string | undefined {
            const branch = options.branchOf(sessionId);
            branch.sync(reader);
            return evictedSummary(latestCompaction(branch, reader));
        },
        /**
         * `folds` returns `false` after a declined pass, or one let grow past the limit, until
         * another pass supplies replacement messages or `clearSession` clears the session.
         */
        folds(sessionId: string): boolean {
            return !declined.has(sessionId);
        },
        settle: client.settle,
        /** The fold authority the daemon last reported for the session: `true` under native authority, which serves Pi's messages untagged. */
        nativeAuthority(sessionId: string): boolean | undefined {
            return client.state(sessionId).nativeAuthority;
        },
        clearSession(sessionId: string): void {
            declined.delete(sessionId);
            acknowledged.delete(sessionId);
            admission.requestCancel(sessionId, `pi session ${sessionId} cleared`);
            client.clear(sessionId);
        },
    };
}

const isRawJson: (value: unknown) => boolean =
    (JSON as { isRawJSON?: (value: unknown) => boolean }).isRawJSON ?? (() => false);

/**
 * For values admitted by {@link ReferenceableAllowance}, `sameJsonText` tests whether
 * `JSON.stringify` would produce identical text.
 */
function sameJsonText(left: unknown, right: unknown): boolean {
    if (left === right) return true;
    if (isRawJson(left) || isRawJson(right)) return JSON.stringify(left) === JSON.stringify(right);
    if (typeof left !== "object" || typeof right !== "object" || left === null || right === null)
        return false;
    const array = Array.isArray(left);
    if (array !== Array.isArray(right)) return false;
    if (array) {
        const items = left as unknown[];
        const others = right as unknown[];
        if (items.length !== others.length) return false;
        for (let index = 0; index < items.length; index += 1)
            if (!sameJsonText(items[index], others[index])) return false;
        return true;
    }
    const record = left as Json;
    const other = right as Json;
    const keys = Object.keys(record);
    const otherKeys = Object.keys(other);
    let at = 0;
    let otherAt = 0;
    for (;;) {
        while (at < keys.length && record[keys[at] as string] === undefined) at += 1;
        while (otherAt < otherKeys.length && other[otherKeys[otherAt] as string] === undefined)
            otherAt += 1;
        if (at === keys.length || otherAt === otherKeys.length)
            return at === keys.length && otherAt === otherKeys.length;
        const key = keys[at] as string;
        if (key !== otherKeys[otherAt] || !sameJsonText(record[key], other[key])) return false;
        at += 1;
        otherAt += 1;
    }
}
