/**
 * OpenCode and Pi share the host-owned `/eidnara-memory-mark` command. It names a
 * kernel `EventKind`, never a target disposition: the kernel's fixed table
 * decides the resulting state. The daemon previews the event first; the harness asks for confirmation
 * only when a serving surface would display a different state after the event, or a named person marks a project's memory.
 *
 * A dispute (`mark_disputed` or `contradict`) cites evidence: `--evidence <id>`
 * names a live Kernel evidence id, sent byte for byte, and `--path <path>@<oid>`
 * names a repository file at a git object id, split at the last `@`. The daemon
 * validates both; the runner forwards them.
 */

import { randomUUID } from "node:crypto";
import {
    DISPOSITION_EVENTS,
    type DispositionEvent,
    type DispositionOperation,
    type DispositionPreview,
    type DispositionResult,
    type EvidenceRef,
    invalid,
    isAvailable,
    type KernelClient,
    LONE_SURROGATE,
    type MemoryState,
    OPERATION_KEY_SEPARATOR,
    renderToolStateText,
    stateKey,
    unavailable,
} from "./kernel-client";
import { withTimeout } from "./with-timeout";

export const MEMORY_MARK_COMMAND = "eidnara-memory-mark";

export const MEMORY_MARK_DESCRIPTION =
    "List the memories of this project, show where one came from, mark one stale, disputed, rejected, contradicted, or quarantined, or drop the messages that wait to become memories; a dispute or contradiction cites --evidence <id> or --path <path>@<oid>";

/** `--yes` answers ahead the confirmation that a mark would otherwise ask for. */
export const MEMORY_MARK_CONFIRM_FLAG = "--yes";

/** `--evidence <id>` cites a live Kernel evidence id. */
const MEMORY_MARK_EVIDENCE_FLAG = "--evidence";

/** `--path <path>@<oid>` cites a repository file at a git object id. */
const MEMORY_MARK_PATH_FLAG = "--path";

/** The events that must cite evidence. */
const DISPUTE_EVENTS: readonly DispositionEvent[] = ["mark_disputed", "contradict"];

/** The marks whose replies name `mark_stale` as the way back (`takeBack`), so that `judgeWayBack` asks for its verdict. `contradict` hides a memory too, and the way back in its reply is no command. */
const REJECTING_EVENTS: readonly DispositionEvent[] = ["explicit_reject", "quarantine"];

/** What each mark says of a memory and does to it. */
const MARK_MEANINGS: Record<DispositionEvent, string> = {
    mark_stale:
        "it no longer holds. It leaves the block and the ranked search, and stays listed. The plugin's own scan, which answers a search of more than 16 words and any search while ranked search is not available, can still find it, behind the others. Its text stays in the store, and the model that reads your messages for memory can still be given it: `explicit_reject` hides it from every read.",
    mark_disputed:
        "evidence speaks against it. It leaves the block and stays listed, and a search can still find it.",
    explicit_reject:
        "you do not want it. No list and no search shows it, and the same words of a rule that was approved for the block are normally kept out when you state them again.",
    contradict: "evidence shows that it is wrong. No list and no search shows it.",
    quarantine:
        "it should not be used at all. No list and no search shows it, and the same words of a rule that was approved for the block are normally kept out when you state them again.",
};

export const MEMORY_MARK_USAGE = [
    `Usage: /${MEMORY_MARK_COMMAND} list [<page>|<words>], or /${MEMORY_MARK_COMMAND} <${DISPOSITION_EVENTS.join("|")}> <object_id> [${MEMORY_MARK_EVIDENCE_FLAG} <id>] [${MEMORY_MARK_PATH_FLAG} <path>@<oid>] [${MEMORY_MARK_CONFIRM_FLAG}], or /${MEMORY_MARK_COMMAND} show <object_id>\n\`list --all [<words>]\`: every memory of the one read, or every one that holds the words, in one answer.\nshow: says where the memory came from and what replaced it. It changes nothing.`, // Three printed lines, so that the lines below keep the numbers that docs/properties cites.
    `Or /${MEMORY_MARK_COMMAND} drop-waiting [all] [${MEMORY_MARK_CONFIRM_FLAG}]: it drops the messages of this project, or of all, that wait to become memories, also one that a model has read already. A memory that was saved before the drop stays.`,
    ...DISPOSITION_EVENTS.map(markLine),
    "For a memory that no list shows, mark_stale and mark_disputed need a valid approval. With one, they bring it back to the list without a question, but not into the block. After mark_disputed every search can find it again. After mark_stale the plugin's own scan can, and ranked search cannot.",
    `${DISPUTE_EVENTS.join(" and ")} cite evidence with ${MEMORY_MARK_EVIDENCE_FLAG}, ${MEMORY_MARK_PATH_FLAG}, or both; the other events take neither.`,
    `${MEMORY_MARK_EVIDENCE_FLAG} names a live evidence id of this project; ${MEMORY_MARK_PATH_FLAG} names a relative repository path without spaces and a 40- or 64-character lowercase hex git object id.`,
    "Refusals: invalid_input (missing or malformed evidence), not_found (unknown, retired, or foreign evidence or object), admission_policy (also for a mark other than mark_stale, explicit_reject and quarantine where the daemon alone has memory off for this project, and for every mark while the workspace is archived), class_over_declared, operation_key_reused.",
    "The preview reports the named memory's visibility only; a dispute on an approval also demotes the memories that rest on it in the same commit.",
].join("\n");

/** A bare id never begins with a hyphen, so no id a user types as it stands reads as an encoded one. */
const ENCODED_ID_PREFIX = "--id=";

/**
 * An object id as this command takes it back from a user: as it stands, or `--id=` and its percent-
 * encoding where one word of a command line could not hold it, or where `list` would read a page.
 */
export function markableId(objectId: string): string {
    return /^(?!-|\d+$)[!-~]+$/.test(objectId)
        ? objectId
        : `${ENCODED_ID_PREFIX}${encodeURIComponent(objectId)}`;
}

/** The object id a user's word names, `undefined` for one that no id is written as. */
function markedId(word: string): string | undefined {
    if (word.includes(OPERATION_KEY_SEPARATOR)) return undefined;
    let objectId = word;
    if (word.startsWith(ENCODED_ID_PREFIX)) {
        try {
            objectId = decodeURIComponent(word.slice(ENCODED_ID_PREFIX.length));
        } catch {
            return undefined;
        }
    } else if (word.startsWith("-")) {
        return undefined;
    }
    // No stored id holds half of a surrogate pair, and `encodeURIComponent` throws on one.
    return objectId === "" || LONE_SURROGATE.test(objectId) ? undefined : objectId;
}

/**
 * The answer to an id of a named file among `ids`, `undefined` where there is none. The daemon derives such an id as one
 * of two prefixes and 32 hex characters (`crates/daemon/src/named_files.rs`). It refuses the prefixes to every other writer
 * now, but an older store can hold a memory under an id with one and another form, which goes on to the daemon.
 */
export function namedFileAnswer(ids: readonly string[]): string | undefined {
    if (!ids.some((id) => /^(nfu|dnf)_[0-9a-f]{32}$/.test(id))) return undefined;
    return "An id of the form nfu_ or dnf_ and 32 hex characters is a named file's. No mark and no tool takes a named file out: later sessions can be given its path while the file exists, and again when it is back.";
}

export interface MemoryMarkArgs {
    event: DispositionEvent;
    objectId: string;
    /** A live Kernel evidence id, exactly as typed. */
    evidenceId?: string;
    evidenceRef?: EvidenceRef;
    /** Whether the confirmation is answered ahead, as by `--yes` on the line. An answer in a dialog comes through `confirm`. */
    confirmed: boolean;
}

export type ParsedMemoryMarkArgs =
    | { ok: true; args: MemoryMarkArgs }
    /** `help` marks the usage that was asked for. */
    | { ok: false; message: string; help?: true };

/** The answer to a line that names no mark to make. */
export function formatMemoryMarkUsage({ message, help }: { message: string; help?: true }): string {
    return `## Eidnara Memory: ${help ? "Help" : "Invalid Arguments"}\n\n${message}`;
}

function isDispositionEvent(value: string): value is DispositionEvent {
    return (DISPOSITION_EVENTS as readonly string[]).includes(value);
}

/** Splits `<path>@<oid>` at the last `@`; the oid is hex, so it holds none. */
function parseEvidenceRef(value: string): EvidenceRef | null {
    const at = value.lastIndexOf("@");
    if (at <= 0 || at === value.length - 1) return null;
    const path = value.slice(0, at);
    if (path.includes(OPERATION_KEY_SEPARATOR)) return null;
    return { path, git_object_id: value.slice(at + 1) };
}

function isMemoryMarkFlag(word: string): boolean {
    return (
        word === MEMORY_MARK_CONFIRM_FLAG ||
        word === MEMORY_MARK_EVIDENCE_FLAG ||
        word === MEMORY_MARK_PATH_FLAG
    );
}

/** Accepts the wire event spelled with `_` or `-`; the flags may appear anywhere, each at most once. A value is any word other than one of the three flags, so a repository path that begins with `--` is citable. */
export function parseMemoryMarkArgs(raw: string): ParsedMemoryMarkArgs {
    const words = raw
        .trim()
        .split(/\s+/)
        .filter((word) => word.length > 0);
    // Only the first word asks for help: `mark_stale help` marks the object `help`.
    if (words[0]?.toLowerCase() === "help") {
        return { ok: false, message: MEMORY_MARK_USAGE, help: true };
    }
    let confirmed = false;
    const valued = new Map<string, string>();
    const positional: string[] = [];
    for (let index = 0; index < words.length; index += 1) {
        const word = words[index] as string;
        if (word === MEMORY_MARK_CONFIRM_FLAG) {
            confirmed = true;
        } else if (word === MEMORY_MARK_EVIDENCE_FLAG || word === MEMORY_MARK_PATH_FLAG) {
            const value = words[index + 1];
            if (value === undefined || isMemoryMarkFlag(value) || valued.has(word)) {
                return { ok: false, message: MEMORY_MARK_USAGE };
            }
            valued.set(word, value);
            index += 1;
        } else {
            positional.push(word);
        }
    }
    const evidenceId = valued.get(MEMORY_MARK_EVIDENCE_FLAG);
    const evidencePath = valued.get(MEMORY_MARK_PATH_FLAG);
    if (positional.length !== 2) return { ok: false, message: MEMORY_MARK_USAGE };
    const [rawEvent, word] = positional as [string, string];
    const event = rawEvent.replaceAll("-", "_");
    if (!isDispositionEvent(event)) {
        return { ok: false, message: `Unknown event "${rawEvent}". ${MEMORY_MARK_USAGE}` };
    }
    const namedFile = namedFileAnswer([word]);
    if (namedFile !== undefined) return { ok: false, message: namedFile };
    const objectId = markedId(word);
    if (objectId === undefined) {
        return { ok: false, message: `Invalid object id "${word}". ${MEMORY_MARK_USAGE}` };
    }
    if (evidenceId?.includes(OPERATION_KEY_SEPARATOR)) {
        return { ok: false, message: `Invalid evidence id "${evidenceId}". ${MEMORY_MARK_USAGE}` };
    }
    const evidenceRef = evidencePath === undefined ? undefined : parseEvidenceRef(evidencePath);
    if (evidenceRef === null) {
        return {
            ok: false,
            message: `Invalid evidence path "${evidencePath}". ${MEMORY_MARK_USAGE}`,
        };
    }
    const cites = evidenceId !== undefined || evidenceRef !== undefined;
    if (cites !== DISPUTE_EVENTS.includes(event)) return { ok: false, message: MEMORY_MARK_USAGE };
    return {
        ok: true,
        args: {
            event,
            objectId,
            ...(evidenceId === undefined ? {} : { evidenceId }),
            ...(evidenceRef === undefined ? {} : { evidenceRef }),
            confirmed,
        },
    };
}

/** The evidence a dispute cites, as the command line spells it: `--evidence <id>` and `--path <path>@<oid>`, in that order. */
function evidenceFlags(args: MemoryMarkArgs): string[] {
    return [
        ...(args.evidenceId === undefined ? [] : [MEMORY_MARK_EVIDENCE_FLAG, args.evidenceId]),
        ...(args.evidenceRef === undefined
            ? []
            : [
                  MEMORY_MARK_PATH_FLAG,
                  `${args.evidenceRef.path}@${args.evidenceRef.git_object_id}`,
              ]),
    ];
}

/** The command line that names `args`, as a user would type it again. */
export function commandLine(args: MemoryMarkArgs): string {
    const words = [args.event, markableId(args.objectId), ...evidenceFlags(args)];
    return `/${MEMORY_MARK_COMMAND} ${words.join(" ")}`;
}

/** `noWayBack` says of a rejection or a quarantine that the daemon would deny the way back, `mark_stale`, behind it. Without it that is open. */
export type MemoryMarkOutcome = MarkOutcome & BehindMark;

type MarkOutcome =
    /** The mark asks first (see `confirm` of {@link MemoryMarkInput}) and the user has not confirmed. `listed` is the memory as the list shows it. */
    | { kind: "needs_confirmation"; preview: DispositionPreview; listed?: string; open?: "sent" }
    /** The user declined the confirmation; this command wrote nothing. */
    | { kind: "declined"; preview: DispositionPreview; open?: "sent" }
    /** A repeat, or a mark that cites no evidence and has no earlier send open, that would leave the object as it stands; nothing was written. */
    | { kind: "unchanged"; result: DispositionResult }
    /** A relaxation without a valid approval, refused at the preview or recorded as denied by the commit; the disposition is unchanged. */
    | { kind: "denied"; result: DispositionResult; open?: "sent" }
    | {
          kind: "applied";
          result: DispositionResult;
          commitSeq: number;
          replayed: boolean;
          /** Whether the preview reported a served surface changing; absent when the identity replayed and no preview was judged. */
          visibilityChanged?: boolean;
      }
    /**
     * The daemon answered the preview or the commit with a non-available state, or the commit without a
     * verdict. `open`, here and above, says that a send of the mark can have been applied all the same: `recorded` where the
     * daemon holds its receipt and still gives no verdict, so that no further send can bring one.
     */
    | {
          kind: "refused";
          step: "preview" | "commit";
          state: MemoryState;
          open?: "sent" | "recorded";
      };

export interface MemoryMarkInput {
    client: KernelClient;
    /** The operation's stable identity; the command derives it with `memoryMarkOperationId`. */
    operationId: string;
    /**
     * Whether a repeat of a recorded operation is a new wish of the user's, as for the command: it
     * is judged against the object as it stands now, and written only where it changes it. Without
     * it a recorded identity is a retry and always replays.
     */
    repeats?: boolean;
    /** The audit text for `intent.cause`; the command line by default. */
    cause?: string;
    /** The reporter's source kind: `user` for the command by default, `assistant` for the model tool. */
    sourceKind?: "user" | "assistant";
    /** Separator-free identity of the calling surface: `user:opencode` or `user:pi` for the command, the tool actor for a model dispute. */
    actor: string;
    args: MemoryMarkArgs;
    /** Asked for a mark that is not `unchanged`, and once more only where a lost mark that was settled behind the yes changed the memory, with the text of `formatMemoryMarkConfirmation`, when `args.confirmed` is false and the preview reports a visibility change or `readReach` answers. A surface without a dialog leaves it out, and the decision falls to the user's next invocation (`needs_confirmation`). */
    confirm?: (preview: DispositionPreview, question: string) => Promise<boolean>;
    /** Reads the named memory as the list shows it, ahead of the question alone. `undefined` leaves the question with the id. */
    readListed?: () => Promise<string | undefined>;
    /**
     * Reads the sentence for a mark that reaches more people, behind the preview, which can open the route by another name. With one the mark asks first.
     */
    readReach?: () => Promise<string | undefined>;
    /** Checked again before the commit, since the preview and any confirmation take time during which the session can end. */
    isCancelled?: () => boolean;
    /** The caller's abort signal, passed to each preview and the commit. */
    signal?: AbortSignal;
}

/**
 * One identity for each event on an object with the same evidence in one session; other evidence is
 * another dispute. A command given again under it is told apart by `repeats`. The id stands in it as
 * it is stored, so a receipt is found however the id was typed. One that begins with a hyphen or
 * holds the separator goes in encoded, since it could read as a flag or as two fields.
 */
export function memoryMarkOperationId(sessionId: string, args: MemoryMarkArgs): string {
    const { event, objectId } = args;
    const plain = !objectId.startsWith("-") && !objectId.includes(OPERATION_KEY_SEPARATOR);
    const field = plain ? objectId : markableId(objectId);
    return [sessionId, event, field, ...evidenceFlags(args)].join(OPERATION_KEY_SEPARATOR);
}

/** The daemon returns one verdict for each operation sent; `results` holds the one of `operation`, and only a verdict for `operation` may decide the confirmation and the reported outcome. A denial leaves the disposition as it was, so one that names another contradicts itself and is none. */
function verdictFor<R extends DispositionResult>(
    results: readonly R[],
    operation: DispositionOperation,
): R | null {
    const [verdict] = results;
    if (results.length !== 1 || verdict === undefined) return null;
    if (verdict.object_id !== operation.object_id || verdict.event !== operation.event) return null;
    if (verdict.denied && verdict.disposition !== verdict.previous_disposition) return null;
    return verdict;
}

/** Mirrors the kernel's `disposition_restrictiveness` (`crates/kernel/src/admission.rs`): a move to a lower rank is a relaxation. */
const DISPOSITION_RESTRICTIVENESS: ReadonlyMap<string, number> = new Map([
    ["active", 0],
    ["stale", 1],
    ["disputed", 1],
    ["superseded", 1],
    ["rejected", 2],
    ["contradicted", 3],
    ["quarantined", 3],
]);

function relaxes(result: DispositionResult): boolean {
    const before = DISPOSITION_RESTRICTIVENESS.get(result.previous_disposition);
    const after = DISPOSITION_RESTRICTIVENESS.get(result.disposition);
    return before === undefined || after === undefined || after < before;
}

/**
 * The commits whose outcome is not known, by their memory and line, the last one of each line. The line given again settles
 * its own under the identity that it was sent with before it can be a new wish. Another line on the memory settles it ahead
 * of its own commit, which `isRecorded` says. An answer with its verdict takes one out. More of them than the bound, and
 * the end of the process, forget it.
 */
const unsettledCommits = new Map<string, LostCommit>();
type LostCommit = { on: string; commit: MarkCommit; isRecorded?: true };
const MAX_UNSETTLED_COMMITS = 100;
/** The end of the last command on each memory that one is at work on. */
const turns = new Map<string, Promise<void>>();
/** As long as a call of the client waits. */
const MAX_TURN_MS = 10_000;

/** A session can change its project, and the same id in another one names another memory. A receipt is served to the name alone that it was made under. */
function keyOf({ client, args }: MemoryMarkInput, name?: string): string {
    return JSON.stringify([client.projectRoot, args.objectId, name]);
}

function outcomeUnknown(state: MemoryState): boolean {
    return state.kind === "unavailable" && state.reason === "outcome_unknown";
}

/** Takes out the lost mark of this line, and keeps `lost` in its place. */
function setLost(input: MemoryMarkInput, { expectedPerson }: MarkCommit, lost?: MarkCommit): void {
    const on = keyOf(input, expectedPerson?.name);
    unsettledCommits.delete(on + input.operationId);
    if (lost && input.repeats) unsettledCommits.set(on + input.operationId, { on, commit: lost });
    const [oldest] = unsettledCommits.keys();
    if (unsettledCommits.size > MAX_UNSETTLED_COMMITS && oldest) unsettledCommits.delete(oldest);
}

/** One command at a time is at work on a memory, from its first look to its verdict, so that none acts on a look that another made old. The model's tool does not wait: a call of it that is sent again replays beside the first. */
export async function runMemoryMarkCommand(input: MemoryMarkInput): Promise<MemoryMarkOutcome> {
    // Each judgment and the commit go by the arguments of now, whatever the caller makes of them meanwhile.
    const mark = { ...input, args: structuredClone(input.args) };
    const memory = keyOf(mark);
    const ahead = turns.get(memory);
    const work = withTimeout(Promise.resolve(input.repeats && ahead), MAX_TURN_MS, "busy").then(
        () => judgeMark(mark),
        () => refused("preview", unavailable("lane_full")),
    );
    const turn: Promise<void> = Promise.allSettled([ahead, work]).then(() => {
        if (turns.get(memory) === turn) turns.delete(memory);
    });
    turns.set(memory, turn);
    return work;
}

type MarkIntent = Omit<MarkCommit, "operations"> & { sourceKind: "user" | "assistant" };

/**
 * Asks the daemon for its verdict on `mark_stale` behind `mark`, in one preview under a key that nothing commits. Without
 * a verdict on both the way back counts as open: the replies then name its command and say that it can be refused.
 * `before` is the disposition from which the mark's own preview judged it. A receipt has none: the memory can have been
 * brought back since, so there it must be hidden still.
 */
async function judgeWayBack(
    { client, operationId, isCancelled }: MemoryMarkInput,
    intent: MarkIntent,
    mark: DispositionOperation,
    before?: string,
): Promise<{ noWayBack?: true }> {
    // The request would open the route of a session that is gone again.
    if (!REJECTING_EVENTS.includes(mark.event) || isCancelled?.()) return {};
    const back = { ...mark, event: "mark_stale" } as const;
    const judged = await client.previewDispositions({
        ...intent,
        operationId: [operationId, "way-back"].join(OPERATION_KEY_SEPARATOR),
        operations: [mark, back],
    });
    if (!isAvailable(judged)) return {};
    const first = verdictFor(judged.previews.slice(0, 1), mark);
    const second = verdictFor(judged.previews.slice(1), back);
    if (!first || !second?.denied || !UNLISTED.has(second.disposition)) return {};
    const seen = first.previous_disposition;
    const isSame = before === undefined ? UNLISTED.has(seen) : seen === before;
    return isSame && second.previous_disposition === first.disposition ? { noWayBack: true } : {};
}

/** `answeredAs` is the disposition that the yes was for, where a lost mark was settled behind it. */
type JudgedMark = MemoryMarkInput & { answeredAs?: string };

async function judgeMark(input: JudgedMark, isAnew = false): Promise<MemoryMarkOutcome> {
    const { client, args } = input;
    const operation: DispositionOperation = {
        op: "disposition",
        object_id: args.objectId,
        event: args.event,
        ...(args.evidenceId === undefined ? {} : { evidence_id: args.evidenceId }),
        // A copy, so the commit sends the reference the preview judged even if the caller edits its args during the confirmation wait.
        ...(args.evidenceRef === undefined ? {} : { evidence_ref: { ...args.evidenceRef } }),
    };
    const operations: [DispositionOperation] = [operation];
    const sourceKind = input.sourceKind ?? ("user" as const);
    const intent = {
        actor: input.actor,
        operationId: input.operationId,
        cause: input.cause ?? commandLine(args),
        sourceKind,
        ...(input.signal ? { signal: input.signal } : {}),
    };
    const previewedAs = client.person()?.name;
    const on = keyOf(input, previewedAs);
    const unsettled = input.repeats ? unsettledCommits.get(on + input.operationId) : undefined;
    const isOther = (one: LostCommit) => one.on === on && one !== unsettled && !one.isRecorded;
    const others = input.repeats ? [...unsettledCommits.values()].filter(isOther) : [];
    // Under its own identity a lost commit that landed replays, and one that did not is judged and asked about.
    intent.operationId = unsettled?.commit.operationId ?? input.operationId;
    let previewed = await client.previewDispositions({ ...intent, operations });
    const repeated =
        input.repeats === true && isAvailable(previewed) && previewed.receipt !== undefined;
    if (repeated && unsettled === undefined) {
        if (input.isCancelled?.())
            return { kind: "refused", step: "preview", state: { kind: "cancelled" } };
        // No receipt can stand under this identity, so the daemon judges the object as it is now.
        // The client sends it again when a send of the commit below has to be repeated.
        intent.operationId = [input.operationId, "again", randomUUID()].join(
            OPERATION_KEY_SEPARATOR,
        );
        previewed = await client.previewDispositions({ ...intent, operations });
    }
    // An earlier send can still land behind this preview, so nothing but its verdict settles it.
    const earlier = unsettled === undefined ? undefined : ("sent" as const);
    const isOpen = unsettled !== undefined || others.length > 0 || input.answeredAs !== undefined;
    const open = isOpen ? { open: "sent" as const } : {};
    if (!isAvailable(previewed)) return refused("preview", previewed.state, earlier);
    let wayBack: BehindMark | undefined;
    // The preview, or a call that waited behind it, opened the route under another name, so it is judged under that one, once.
    if (client.person()?.name !== previewedAs) {
        if (input.isCancelled?.()) return refused("preview", { kind: "cancelled" }, earlier);
        if (isAnew) return refused("preview", unavailable("snapshot_diverged"), earlier);
        return judgeMark(input, true);
    }
    // A recorded identity replays its receipt whatever the object's state is now, so the preview has nothing to judge and asks nothing.
    let visibilityChanged: boolean | undefined;
    if (previewed.receipt === undefined) {
        const preview = verdictFor(previewed.previews, operation);
        // The reply decoded but does not answer the operation sent: a daemon contract violation.
        if (!preview) return refused("preview", invalid("internal"), earlier);
        if (preview.denied) return { kind: "denied", result: preview, ...open };
        wayBack = await judgeBehind(input, intent, operation, preview.previous_disposition);
        // That read, and the one of the list below, can open the route under another name: no answer tells one reader what the other was served.
        if (client.person()?.name !== previewedAs)
            return refused("preview", unavailable("snapshot_diverged"), earlier);
        // Evidence can be new to a memory that has the disposition already, and a lost send is settled by a commit alone.
        const recordsNothingNew =
            unsettled === undefined && (repeated || !DISPUTE_EVENTS.includes(args.event));
        if (recordsNothingNew && preview.disposition === preview.previous_disposition) {
            return { kind: "unchanged", result: preview, ...wayBack };
        }
        if (sourceKind === "assistant" && relaxes(preview)) {
            return {
                kind: "denied",
                result: {
                    object_id: preview.object_id,
                    event: preview.event,
                    outcome: preview.outcome,
                    previous_disposition: preview.previous_disposition,
                    disposition: preview.previous_disposition,
                    denied: true,
                },
            };
        }
        visibilityChanged = preview.visibility_changes;
        const asks = preview.visibility_changes || wayBack.reach !== undefined || others.length > 0;
        const isMoved = ![undefined, preview.previous_disposition].includes(input.answeredAs);
        if (isMoved || (asks && !args.confirmed)) {
            const isGone = () => input.isCancelled?.() || input.signal?.aborted;
            const listed = isGone() ? undefined : await input.readListed?.().catch(() => undefined);
            if (isGone()) return refused("preview", { kind: "cancelled" }, earlier);
            if (client.person()?.name !== previewedAs)
                return refused("preview", unavailable("snapshot_diverged"), earlier);
            if (!input.confirm)
                return { kind: "needs_confirmation", preview, listed, ...wayBack, ...open };
            const question = formatMemoryMarkConfirmation(preview, listed, wayBack);
            if (!(await input.confirm(preview, question)))
                return { kind: "declined", preview, ...open };
        }
    }
    wayBack ??= await judgeBehind(input, intent, operation);
    // The user said yes to what the mark does under that name, and the session's route has another by now.
    if (client.person()?.name !== previewedAs)
        return refused("commit", unavailable("snapshot_diverged"), earlier);
    const recorded = previewed.receipt !== undefined;
    if (others.length > 0 && !recorded) {
        // None of them may land behind this mark, and each had its yes. Its line still learns its verdict.
        const behind = await client.previewDispositions({
            ...intent,
            operationId: [intent.operationId, "behind"].join(OPERATION_KEY_SEPARATOR),
            operations: [...others.map(({ commit }) => commit.operations[0]), operation],
        });
        const last = isAvailable(behind) ? verdictFor(behind.previews.slice(-1), operation) : null;
        // Where they would have this mark denied, they are left as they are: it may be what takes them back.
        if (last?.denied === false) {
            for (const lost of others) {
                const sent = await client.commit({ ...lost.commit, signal: input.signal });
                if (!isAvailable(sent)) return refused("commit", sent.state, "sent");
                lost.isRecorded = true;
            }
            // Judged by what stands behind them. Where the memory is no longer as the yes was for, it is asked about once more.
            const answeredAs = previewed.previews[0]?.previous_disposition;
            return judgeMark({ ...input, args: { ...args, confirmed: true }, answeredAs }, isAnew);
        }
    }
    // The commit can still open the route anew, under the name configured by then.
    const expectedPerson = { name: previewedAs };
    const outcome = await commitMark(
        input,
        // As the reads of the user's command do, its commit keeps no token: the agent's tool would pass with it over a change that the agent has not read.
        { ...intent, operations, cacheTokens: sourceKind !== "user", expectedPerson },
        recorded ? "recorded" : earlier,
        visibilityChanged,
    );
    return outcome.kind === "applied" ? { ...outcome, ...wayBack } : outcome;
}

type MarkCommit = Parameters<KernelClient["commit"]>[0] & { operations: [DispositionOperation] };

function refused(
    step: "preview" | "commit",
    state: MemoryState,
    open?: "sent" | "recorded",
): MemoryMarkOutcome {
    return { kind: "refused", step, state, ...(open === undefined ? {} : { open }) };
}

/** `earlier` is what an earlier send of this commit left without a verdict: `recorded` where the daemon holds its receipt. */
async function commitMark(
    input: MemoryMarkInput,
    commit: MarkCommit,
    earlier: "sent" | "recorded" | undefined,
    visibilityChanged?: boolean,
): Promise<MemoryMarkOutcome> {
    if (input.isCancelled?.()) return refused("commit", { kind: "cancelled" }, earlier && "sent");
    const committed = await input.client.commit(commit);
    if (!isAvailable(committed)) {
        const lost = outcomeUnknown(committed.state);
        if (lost) setLost(input, commit, commit);
        return refused("commit", committed.state, lost || earlier ? "sent" : undefined);
    }
    const result = verdictFor(committed.dispositions, commit.operations[0]);
    // The receipt exists, so the commit may have been applied; a verdict list that does not answer the operation leaves its effect unknown rather than refused.
    if (!result) {
        // A receipt that brings no verdict the second time brings none at all, so this send is given up.
        const last = earlier === "recorded";
        setLost(input, commit, last ? undefined : commit);
        return refused("commit", unavailable("outcome_unknown"), last ? "recorded" : "sent");
    }
    setLost(input, commit);
    // The object can move between the preview and the commit; the commit's verdict is the one recorded.
    if (result.denied) return { kind: "denied", result };
    return {
        kind: "applied",
        result,
        commitSeq: committed.receipt.commit_seq,
        replayed: committed.receipt.replayed,
        ...(visibilityChanged === undefined ? {} : { visibilityChanged }),
    };
}

/** What the answers to a mark say beside its verdict: that nothing takes it back, and whom it reaches. */
interface BehindMark {
    noWayBack?: true;
    reach?: string;
}

async function judgeBehind(
    input: MemoryMarkInput,
    intent: MarkIntent,
    mark: DispositionOperation,
    before?: string,
): Promise<BehindMark> {
    const wayBack = await judgeWayBack(input, intent, mark, before);
    // Last, so that the caller's look at the name behind it is at the one that the sentence was read under.
    const reach = input.isCancelled?.() ? undefined : await input.readReach?.();
    return reach === undefined ? wayBack : { ...wayBack, reach };
}

const SURFACES = ["auto_inject", "auto_search", "explicit_search"] as const;

/** One line per surface whose verdict the event would change. */
export function formatVisibilityDelta(preview: DispositionPreview): string {
    return SURFACES.filter((surface) => preview.current[surface] !== preview.projected[surface])
        .map(
            (surface) =>
                `- ${surface}: ${preview.current[surface]} -> ${preview.projected[surface]}`,
        )
        .join("\n");
}

const NO_WAY_BACK =
    "This cannot be taken back: the memory has no valid approval, so no mark brings it back.";

/** `listed` is the named memory as the list shows it, where a read serves it. */
export function formatMemoryMarkConfirmation(
    preview: DispositionPreview,
    listed?: string,
    { noWayBack, reach }: BehindMark = {},
): string {
    const delta = formatVisibilityDelta(preview);
    const mark = `${preview.event} on ${markableId(preview.object_id)}`;
    const change = `(${preview.previous_disposition} -> ${preview.disposition})`;
    return [
        ...(listed === undefined ? [] : ["The memory, as the list shows it:", listed, ""]),
        ...(delta === ""
            ? [`${mark} changes how it is marked ${change}.`]
            : [`${mark} changes what is served ${change}:`, delta]),
        ...(noWayBack ? ["", NO_WAY_BACK] : []),
        ...(reach === undefined ? [] : [reach]),
    ].join("\n");
}

/** What the usage's line for a rejecting mark says of the same words. It is not so of a named person's under a mark on the project's memory. */
const KEPT_OUT = /, and the same words of a rule .* when you state them again/;

/** The usage's line for a mark, which the answer to an applied one prints too. */
function markLine(event: DispositionEvent): string {
    return `${event}: ${MARK_MEANINGS[event]}`;
}

/** The dispositions under which no list shows a memory. */
const UNLISTED: ReadonlySet<string> = new Set(["rejected", "contradicted", "quarantined"]);
/** Who finds a memory again that a mark brought back to the list, in the usage's words for that case. */
const FOUND_AGAIN: Partial<Record<DispositionEvent, string>> = {
    mark_disputed: "Every search can find it again.",
    mark_stale: "The plugin's own scan can find it again, and ranked search cannot.",
};

/**
 * The first line of the answer to an applied mark: what the mark did. A mark that brought back a memory that no list
 * showed took it out of no block and off no search, so the usage's line for the mark would name what did not happen.
 */
function appliedLine(event: DispositionEvent, before: string): string {
    const found = UNLISTED.has(before) ? FOUND_AGAIN[event] : undefined;
    if (found === undefined) return markLine(event);
    return `${event}: no list showed this memory, and the mark brings it back to the list, but not into the block. ${found}`;
}

/**
 * The way back for a memory that its user has taken out, and the kept text of a hidden one. Every read hides one that is
 * rejected or quarantined, and holds its words back when they are stated again, so a reply alone has its id. A command in
 * a reply has a line to itself, since a comma copied with an id would be read as part of it. A contradiction
 * holds back no words, so stating them again is the way back, where no other copy that was rejected or quarantined does.
 */
function takeBack(disposition: string, objectId: string, noWayBack?: true): string[] {
    const again = "state the rule again. A rule stored again has a new id.";
    const kept = "The memory's text stays in the store and is hidden from every read";
    const copies = "Another copy of the same words that you took out can still hold them back.";
    if (disposition === "stale") return [`To have it back, ${again}`];
    if (disposition === "contradicted")
        return [`${kept} while the memory is ${disposition}.`, `To have it back, ${again}`, copies];
    if (disposition !== "rejected" && disposition !== "quarantined") return [];
    if (noWayBack) return [`${kept}.`, NO_WAY_BACK];
    return [
        `${kept} while the memory is ${disposition}.`,
        "To take it back, run:",
        commandLine({ event: "mark_stale", objectId, confirmed: false }),
        `Once that is applied, ${again}`,
        "The command is refused when this memory has no valid approval.",
        copies,
    ];
}

/** What stands behind the way back, `back`, of a memory that a mark took from more than the asking person. */
function reachLines(reach: string | undefined, back: readonly string[]): string[] {
    if (reach === undefined) return [];
    if (back.length === 0) return [reach];
    return [
        reach,
        "This mark does not hold the rule back in a session that names a person: captured there again, it is kept under that session's name, and sessions of another name, or of none, stay without it.",
    ];
}

/**
 * Whether the line given again can bring the verdict of an earlier send. It cannot where the same refusal
 * meets it again: memory that is off, a store that this daemon cannot open, a daemon that is not this
 * install's, and each `invalid` but `internal`, which can pass.
 */
function repeatCanTell(state: MemoryState): boolean {
    if (state.kind === "invalid") return state.reason === "internal";
    if (state.kind === "unavailable")
        return state.reason !== "store_unsupported" && state.reason !== "daemon_unconfirmed";
    return state.kind !== "disabled";
}

export function formatMemoryMarkOutcome(outcome: MemoryMarkOutcome, args: MemoryMarkArgs): string {
    const title = "## Eidnara Memory";
    const named = markableId(args.objectId);
    const earlier =
        "open" in outcome && outcome.open === "sent"
            ? "This line wrote nothing, but an earlier send of the mark had no answer and may have been applied. Only this session can settle it. In another session, also one that a shell command starts, and after a restart, the line is a new mark."
            : undefined;
    switch (outcome.kind) {
        case "needs_confirmation":
            return [
                `${title}: Confirmation Needed`,
                "",
                `${earlier ?? "Nothing was written."} To apply it, run:`,
                `${commandLine(args)} ${MEMORY_MARK_CONFIRM_FLAG}`,
                "",
                formatMemoryMarkConfirmation(outcome.preview, outcome.listed, outcome),
            ].join("\n");
        case "declined":
            return `${title}: Not Applied\n\n${args.event} on ${named} was declined. ${earlier ?? "Nothing was written."}`;
        case "unchanged": {
            const { disposition } = outcome.result;
            const back = takeBack(disposition, args.objectId, outcome.noWayBack);
            return [
                `${title}: Unchanged`,
                "",
                `${named} is ${disposition} already, so ${args.event} changes nothing. Nothing was written.`,
                ...back,
                ...reachLines(outcome.reach, back),
            ].join("\n");
        }
        case "denied":
            return [
                `${title}: Denied`,
                "",
                `${args.event} on ${named} moves toward a less restrictive disposition and needs a valid approval; the disposition stays ${outcome.result.disposition}.`,
                ...(earlier === undefined ? [] : [earlier]),
            ].join("\n");
        case "applied": {
            const { event, previous_disposition: before, disposition } = outcome.result;
            const back = takeBack(disposition, args.objectId, outcome.noWayBack);
            const { reach } = outcome;
            // A replayed receipt is of an earlier command, or of this one's first send, whose reply was lost.
            const since = outcome.replayed
                ? " It was recorded before this answer, so the memory may have changed since."
                : "";
            return [
                `${title}: ${outcome.replayed ? "Recorded Before" : "Applied"}`,
                "",
                reach === undefined
                    ? appliedLine(event, before)
                    : appliedLine(event, before).replace(KEPT_OUT, ""),
                `Disposition ${before} -> ${disposition}, by ${event} on ${named}`,
                ...back,
                `Receipt #${outcome.commitSeq}.${since}`,
                ...reachLines(reach, back),
            ].join("\n");
        }
        case "refused": {
            const isBusy = stateKey(outcome.state) === "unavailable:lane_full";
            const held = isBusy ? " An open question about the memory can hold it." : "";
            const needs = outcome.state.kind === "disabled" ? " A mark needs memory on." : held;
            const recorded = outcome.open === "recorded";
            if (recorded || (outcome.open === "sent" && !repeatCanTell(outcome.state))) {
                const what = recorded
                    ? "The mark is recorded, and the daemon does not say what it did."
                    : `An earlier send of the mark had no answer and may have been applied. This line was refused, and a repeat cannot tell. ${renderToolStateText(outcome.state)}${needs}`;
                return [
                    `${title}: Outcome Unknown`,
                    "",
                    `${what} To see how the memory stands, run:`,
                    `/${MEMORY_MARK_COMMAND} list ${named}`,
                    "A memory that is rejected, contradicted or quarantined is not listed.",
                    `(${stateKey(outcome.state)})`,
                ].join("\n");
            }
            if (outcome.open === "sent") {
                return [
                    `${title}: Outcome Unknown`,
                    "",
                    "The mark was sent, and no answer came back that says what it did. It may have been applied. In another session, also one that a shell command starts, and after a restart, the line is a new mark. The list shows there how a memory stands now, but none that is rejected, contradicted or quarantined, and not whether this mark did it. To settle it, run the same command again in this session:",
                    args.confirmed
                        ? `${commandLine(args)} ${MEMORY_MARK_CONFIRM_FLAG}`
                        : commandLine(args),
                    `(${stateKey(outcome.state)})`,
                ].join("\n");
            }
            return [
                `${title}: ${outcome.step === "preview" ? "Preview" : "Commit"} Refused`,
                "",
                `${renderToolStateText(outcome.state)}${needs} (${stateKey(outcome.state)})`,
            ].join("\n");
        }
    }
}

export type ParsedMemoryShowArgs =
    | { ok: true; objectId: string }
    | Extract<ParsedMemoryMarkArgs, { ok: false }>;

/** The `show <object_id>` form; `undefined` for the command's other forms. It takes the id as `mark_stale` does. */
export function parseMemoryShowArgs(raw: string): ParsedMemoryShowArgs | undefined {
    const [first = "", ...rest] = raw.trim().split(/\s+/);
    if (first.toLowerCase() !== "show") return undefined;
    // The mark would take a flag of its own beside the id.
    if (rest.length !== 1) return { ok: false, message: MEMORY_MARK_USAGE };
    const named = parseMemoryMarkArgs(`mark_stale ${rest[0]}`);
    return named.ok ? { ok: true, objectId: named.args.objectId } : named;
}
