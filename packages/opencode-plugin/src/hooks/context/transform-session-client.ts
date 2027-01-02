/**
 * The transform pass core, shared by every harness adapter. One client owns, per
 * session, the declared boundary, the retained output a later pass may keep from or fail open to,
 * and the capture basis that lets a later window skip re-taping its verified prefix. A pass reads
 * plain data through a {@link TransformPassSource}: the host's length and ids for discovery, the
 * window's native values, and the pass inputs the adapter computes. The client builds and pages the
 * request, walks discovery, applies the recipe, and hands the applied values to the source's
 * `publish`; the source alone writes the host's array.
 */

import { randomUUID } from "node:crypto";

import type { CaptureQueue } from "../../shared/capture-queue";
import { isHostCallError } from "../../shared/host-client/errors";
import type { KernelStoreRefusal } from "../../shared/host-lifecycle/start-notice";
import type { PASS_DECLINE_REASONS } from "../../shared/log-facts";
import { logFact, sessionLog } from "../../shared/logger";
import type { NamedPerson } from "../../shared/named-person";
import { MAX_NOTICE_WORDS, wordsIn } from "../../shared/notice-limit";
import type { RefusedModels } from "../../shared/summarizer-failure";
import {
    applyRecipe,
    canonicalJsonLength,
    parseRecipe,
    type RecipeSourceBase,
} from "./edit-recipe";
import {
    endsInHistory,
    endsInMemory,
    isPlaceholder,
    lacksHistory,
    summariesSince,
    withoutMemoryBlock,
    withoutMemoryRows,
} from "./history-blocks";
import {
    BYTE_BUDGET_BYTES_PER_TOKEN,
    chargeInvocation,
    type HarnessProfileIdentity,
    type InvocationValidation,
    MAX_LATEST_INPUT_BYTES,
    validateInvocation,
} from "./invocation-budget";
import {
    firstMet,
    isModuleTransportGenerationChangedResult,
    isNotUp,
    type Met,
    metOf,
    TRANSFORM_SEND_TIMEOUT_MS,
    untilAborted,
} from "./module-transport";
import {
    buildPagedModuleTransformPayloads,
    holdsHalfOfAPair,
    type ModuleMethod,
} from "./module-wire";
import {
    isSummaryRunAlive,
    MOST_BYTES_A_TOKEN,
    namesSummaryRun,
    noteRequest,
    pause,
    type SentRequest,
    SUMMARY_LOOK_MS,
    SUMMARY_WAIT_MS,
    SUMMARY_WAIT_NOTICES,
    type SummaryWait,
    sureTextBytes,
    textBytes,
    textBytesOf,
} from "./request-ahead";
import {
    CaptureBudgetExceeded,
    type CapturedHistory,
    type CapturedMessages,
    type CaptureLease,
    capturedMessagesUnchanged,
    captureHistory,
    captureReserved,
    filterMayHold,
    fnv1a32,
    type HistoryDigest,
    historyDigestsEqual,
    inspectReferenceableMessages,
    rejectionText,
} from "./transform-capture";
import { logTransformTiming } from "./transform-stage-logger";
import { isAtCap, type TransformWindowSize } from "./window-cap";

export interface RustModeModuleClient {
    /**
     * Names the store behind the client by the path of the connection file that it reads now, the same at each start of
     * the daemon. The data home's own file is `managed-default`, also for a setting that spells it by the home's path or
     * by where its links lead, so that the name moves with the home and stands while its root is refused. A client that
     * leaves the name out notes its deletions for no store, and sends only the notes that name none.
     */
    readonly store?: string;
    call(args: {
        sessionId: string;
        projectRoot: string;
        method: ModuleMethod;
        body: unknown;
        signal?: AbortSignal;
        generationSensitive?: boolean;
        /** The name that the route which carries the call has to go by. Over a route of another name nothing is sent. */
        expectedPerson?: { name: string | undefined };
        /** Capture flush waits up to 20 seconds in the daemon; its transport must outlive that wait. */
        timeoutMs?: number;
    }): Promise<unknown>;
    /** Where `mayGo` answers `false` in the moment ahead of the send, the call is rejected with nothing sent. */
    deleteSession?(sessionId: string, projectRoot: string, mayGo?: () => boolean): Promise<void>;
    closeSession?(sessionId: string): void;
    /** Closes the session's route to `projectRoot`, leaves its other ones, and waits a moment for the close. */
    forgetRoute?(sessionId: string, projectRoot: string): Promise<void>;
    /**
     * Whether a route of the session stands or is being opened, under any root. Neither answer says that a daemon runs. A
     * client without it gives each call its usual time, and no failure of it reads as a daemon that is not up yet.
     */
    hasSessionRoute?(sessionId: string): boolean;
    /** The person whose name the session's route to `projectRoot` was opened with; without a route, the one whom the next route names. A client without it names nobody. */
    personOf?(sessionId: string, projectRoot: string): NamedPerson | undefined;
    /**
     * The Kernel's list of the objects that were taken back or changed (`docs/host-wire-protocol.md`, Section 7.10.4):
     * the 16 bytes of its making, its length, and its entries from `from` on, which is its end where none is given.
     * `undefined` where it cannot be read or is shorter than `from`. A client without it can tell nothing.
     */
    takenBack?(from?: number): TakenBack | undefined;
    /** Lets no later call ask for a managed start of the daemon. */
    endStarts?(): void;
    /** A number for the connection that the next call uses. Behind another number the daemon can be another one. */
    generation?(): number;
    /**
     * What the daemon that this client has met last sampled of its capture queue. It waits half a second, never rejects, and
     * answers `undefined` without a live connection and behind a failed or late read.
     */
    captureQueue?(): Promise<CaptureQueue | undefined>;
    /** Lets the next call ask for a daemon that did not answer without waiting out the time between two tries. */
    endBackoff?(): void;
    /** Whether the next call could only wait for the daemon's first start under its data root. */
    awaitsFirstStart?(): boolean;
}

/** Retained outputs are bounded to the sessions one process keeps active. An evicted session captures its next pass in full and has no `previous` source. */
export const RETAINED_OUTPUT_SESSION_CAPACITY = 64;
/** Retained outputs are optional reuse state, budgeted apart from the frame and reconstruction caps. */
export const RETAINED_OUTPUT_BUDGET_BYTES = 64 * 1024 * 1024;
/** Each retained canonical length occupies one number slot. */
const LENGTH_SLOT_BYTES = 8;
/** Each retained message keeps an input length and a wire bound; the history digest is fixed size. */
const HISTORY_ENTRY_RETAINED_BYTES = 2 * LENGTH_SLOT_BYTES;
const CANDIDATE_SLOT_BYTES = 8;
/** Discovery walks from the pass start within the transform deadline less a reserve for the transform itself. */
const DISCOVERY_BUDGET_MS = TRANSFORM_SEND_TIMEOUT_MS - 4_000;
if (DISCOVERY_BUDGET_MS <= 0) throw new Error("the transform deadline leaves no discovery budget");
/**
 * What the first pass of a session has in this process. That pass has no earlier window to serve, and
 * it can be the one that waits for this process to check its start of the daemon. So has a pass behind a
 * request without a boundary that did not fit, since no answer has come since.
 */
const FIRST_DISCOVERY_BUDGET_MS = DISCOVERY_BUDGET_MS + 2_000;
/**
 * What a walk has whose call could only wait for the daemon's first start under its data root: the time to ask for
 * that start, which goes on by itself. It bounds the wait for the start, and not the copy of the launcher that this
 * process makes ahead of its own first one.
 */
const FIRST_START_BUDGET_MS = 100;
/** Charged on top of the heuristic estimate because the estimator undercounts relative to the provider's tokenizer. */
const INVOCATION_HEADROOM_PERMILLE = 250;
const HOST_BYTES_BEFORE_CHUNK = 32;
/**
 * The newest host slots that a pass reads where its window ends ahead of them: the model, the agent
 * and the turn are those of the latest messages.
 */
export const NEWEST_SLOTS = HOST_BYTES_BEFORE_CHUNK;
/** A request count is optional; looking up its receipt must not align the entire host transcript. */
const REQUEST_LOOKBACK_SLOTS = 4096;
/** WIRE_PROJECTION_FACTOR accounts for the native text, the paging parse copy, and the page texts. */
const WIRE_PROJECTION_FACTOR = 3;
/** `transform.boundary` lists at most this many anchors per page (docs/host-wire-protocol.md). */
const MAX_ANCHOR_PAGE = 4096;

/** The size of the first `count` slots of a window. */
interface MeasuredSlots {
    readonly count: number;
    readonly size: TransformWindowSize;
}

/** What {@link RustModeModuleClient.takenBack} reads, in hexadecimal digits: 32 for the making and 32 for an entry. */
export interface TakenBack {
    readonly made: string;
    readonly length: number;
    readonly since: readonly string[];
}

/** What a transform answer names of the list: the session's project, and what each row of its block rests on. */
interface Named {
    readonly project: string | undefined;
    readonly rows: readonly (readonly string[])[];
}

/**
 * What `response` names of the list `made`. Nothing under another list's name, which is the list of another store, and
 * nothing where it does not name the rows, as a daemon of an earlier build does not.
 */
function namedBy(response: Record<string, unknown>, made: string): Named {
    const { taken_back_list, taken_back_project: project, taken_back_rows: rows } = response;
    const isEntry = (entry: unknown) => typeof entry === "string" && /^[0-9a-f]{32}$/.test(entry);
    const areRows =
        Array.isArray(rows) && rows.every((row) => Array.isArray(row) && row.every(isEntry));
    return taken_back_list === made && isEntry(project) && areRows
        ? { project: project as string, rows: rows as string[][] }
        : { project: undefined, rows: [] };
}

/**
 * What a last output that goes out once more holds of the project's memory: the block of then (`kept`), that block
 * without the rows of the memories that the Kernel's list named (`less`), or none of it: as the failure ruled (`ruled`),
 * as the list named its project or each of its rows (`named`), or since that list told nothing (`unread`).
 */
export type LastMemory = "kept" | "less" | "ruled" | "named" | "unread";
/** Whether a last output went out without the project's memory that it had, or with none by the failure's rule. */
export const isLost = (memory: LastMemory | undefined): boolean =>
    memory === "ruled" || memory === "named" || memory === "unread";

/** One successfully applied output, eligible as the `previous` source of the next recipe. */
interface AppliedOutput {
    revision: string;
    values: readonly unknown[];
    lengths: readonly number[];
    capture: CapturedMessages;
    /** Canonical bytes, retained lengths, and snapshots; part of the record's charge. */
    charge: number;
    /** It has a placeholder in the place of the history. */
    isWithoutHistory: boolean;
    /** What the output stood behind: `null` where nothing is folded, `undefined` where the daemon's answer did not say. */
    boundary: TransformBoundary | null | undefined;
    /**
     * The list of taken-back objects as it stood ahead of the pass that gave the output, which is older than the output,
     * with what the daemon's answer named under that list's name: the entry of the session's project, and for each row
     * of the block the entries that it rests on.
     */
    takenBack: (TakenBack & Named) | undefined;
}

/**
 * A session's retained output: the capture basis of the window its last published pass submitted,
 * which lets the next capture of a window declared at the same anchor verify that prefix instead
 * of taping it again and lets a failed pass at that anchor decide whether the applied output is
 * still served, and the output that pass applied.
 */
interface RetainedOutput {
    /** The acknowledgment basis: the anchor the submitted window started at. */
    readonly basis: TransformBoundary | null;
    readonly rawCount: number;
    /** Digest of every submitted message but the last. */
    readonly rawHistory: HistoryDigest;
    /** The former terminal alone; the host may edit it in place, so it is compared separately. */
    readonly rawTerminal?: HistoryDigest;
    /** Inspection wire bounds of the submitted messages, reused for the verified prefix. */
    readonly wireBytes: readonly number[];
    /** Canonical JSON length of each submitted native message, reused for the verified prefix. */
    readonly inputLengths: readonly number[];
    /** The size of the first of them, from which the next window at the basis is measured on. */
    readonly measured?: MeasuredSlots;
    /** The exact request window recorded when this output went out, if any. */
    readonly sentAs?: NonNullable<SentRequest["window"]>;
    /** Cleared only by `RetainedOutputs`, which owns the charge. */
    readonly applied?: AppliedOutput;
    /**
     * Set by `RetainedOutputs` once a pass sourced from this record drew `boundary_unknown`; the
     * daemon may have dropped the basis, so the applied output no longer serves a failed pass.
     */
    readonly disowned?: boolean;
    /** One charge for the whole record, the applied output's included. */
    readonly charge: number;
    /** The name of the person whose route gave this output, and `undefined` for a route that named nobody. */
    readonly person: string | undefined;
}

/** The fields `RetainedOutputs` alone may change, keeping `used` equal to the summed charges. */
type OwnedRetainedOutput = { applied?: AppliedOutput; disowned?: boolean; charge: number };

/**
 * Holds one retained output per session under a session-count and a byte limit, evicting the
 * least recently used record first; a record is used when it is retained or read with `get`.
 * A failed pass reads its record too, so it refreshes its session. Eviction never releases a
 * capture lease.
 */
export class RetainedOutputs {
    private readonly records = new Map<string, RetainedOutput>();
    private used = 0;

    constructor(
        private readonly maxSessions: number,
        private readonly maxBytes: number,
    ) {}

    /** Returns the record and moves it to the back of the eviction order. */
    get(sessionId: string): RetainedOutput | undefined {
        const record = this.records.get(sessionId);
        if (record === undefined) return undefined;
        this.records.delete(sessionId);
        this.records.set(sessionId, record);
        return record;
    }

    /** Returns the record without changing the eviction order. */
    peek(sessionId: string): RetainedOutput | undefined {
        return this.records.get(sessionId);
    }

    /** Retains `record`; one over the whole budget is retained without its applied output, else refused. */
    retain(sessionId: string, record: RetainedOutput): boolean {
        this.release(sessionId);
        if (record.charge > this.maxBytes) {
            if (!record.applied || record.charge - record.applied.charge > this.maxBytes)
                return false;
            this.clearApplied(record);
        }
        for (const [oldest] of this.records) {
            if (this.records.size < this.maxSessions && this.used + record.charge <= this.maxBytes)
                break;
            this.release(oldest);
        }
        this.records.set(sessionId, record);
        this.used += record.charge;
        return true;
    }

    /** Keeps the record's basis and gives back the applied output's share of the charge. */
    dropApplied(sessionId: string, record: RetainedOutput): void {
        if (!record.applied || this.records.get(sessionId) !== record) return;
        this.used -= record.applied.charge;
        this.clearApplied(record);
    }

    /** Bars the record's applied output from fail-open until a publication retains a new record. */
    disown(sessionId: string, record: RetainedOutput): void {
        if (this.records.get(sessionId) === record) (record as OwnedRetainedOutput).disowned = true;
    }

    release(sessionId: string): void {
        const record = this.records.get(sessionId);
        if (record === undefined) return;
        this.records.delete(sessionId);
        this.used -= record.charge;
    }

    private clearApplied(record: RetainedOutput): void {
        const owned = record as OwnedRetainedOutput;
        owned.charge -= owned.applied?.charge ?? 0;
        owned.applied = undefined;
    }

    get usedBytes(): number {
        return this.used;
    }
}

let baseRevisionCounter = 0;
const baseRevisionNonce = randomUUID().slice(0, 8);

/** Names one pass's submitted input; the daemon echoes it so the recipe binds to that snapshot. */
function nextBaseRevision(): string {
    baseRevisionCounter += 1;
    return `${baseRevisionNonce}-${baseRevisionCounter.toString(36)}`;
}

/** A history segment's end message, as `transform.boundary` lists it (Section 7.10.2). */
export interface TransformBoundary {
    readonly mid: string;
    readonly sequence: number;
}

function sameBoundary(left: TransformBoundary | null, right: TransformBoundary | null): boolean {
    return left === right || (left?.mid === right?.mid && left?.sequence === right?.sequence);
}

/** Whether the next request has no boundary, since none is known behind one that had none. */
function asksWhole(unanswered: TransformSessionState["unanswered"]): boolean {
    return unanswered === "again" || unanswered === "refused";
}

/** Whether a request does not fit by itself: more than a pass or a frame may hold, or a message that cannot be read. */
function doesNotFit(error: unknown): boolean {
    if (error instanceof PassDeclined)
        return error.reason === "unsupported_source" || error.reason === "context_changed";
    // What other sessions hold at the moment, of the pool or of the connection's memory, says nothing of this request.
    if (error instanceof CaptureBudgetExceeded) return !error.isShared;
    return (
        isHostCallError(error) && error.kind === "not_sent" && error.code === "frame_body_too_large"
    );
}

/** `undefined` when `value` is neither `null` nor a well-formed anchor. */
export function parseBoundary(value: unknown): TransformBoundary | null | undefined {
    if (value === null) return null;
    if (!isRecord(value) || !value.mid || typeof value.mid !== "string") return undefined;
    return Number.isSafeInteger(value.sequence)
        ? { mid: value.mid, sequence: value.sequence as number }
        : undefined;
}

function reportsNativeAuthority(response: Record<string, unknown>): boolean | undefined {
    const diagnostics = response.history_summarizer;
    return isRecord(diagnostics) ? diagnostics.no_fire === "native_authority" : undefined;
}

/** By `no_fire`, what the user's own file says where it lets no new summary be made, for as long as it stands so. */
const FILE_LETS_NONE: ReadonlySet<unknown> = new Set([
    "no_models",
    "eidnara_off",
    "compaction_off",
    "config_unread",
]);

/**
 * Why the daemon composed no project-memory block, where it did not serve its Kernel store and the user is told. The
 * answer does not tell an open that failed from one read of an open store that failed: both can be
 * `store_unavailable`. A read that met a lock is `store_busy`, which can pass by the next request and is not told.
 */
function reportsKernelStoreRefused(
    response: Record<string, unknown>,
): KernelStoreRefusal | undefined {
    const memory = response.project_memory;
    if (!isRecord(memory) || memory.kind !== "withheld") return undefined;
    if (memory.state === "unavailable:store_unsupported") return "store_unsupported";
    return memory.state === "unavailable:store_unavailable" ? "store_unavailable" : undefined;
}

/** The `refused_models` member of a pass's `history_summarizer` diagnostics and of `session.status`; `undefined` where it names no model. */
export function parseRefusedModels(value: unknown): RefusedModels | undefined {
    if (!isRecord(value) || !Array.isArray(value.models)) return undefined;
    const models = value.models.flatMap((model) =>
        isRecord(model) && typeof model.named === "string" && typeof model.taken === "string"
            ? [{ named: model.named, taken: model.taken }]
            : [],
    );
    if (models.length === 0) return undefined;
    return { models, summarizerStopped: value.summarizer_stopped === true };
}

function reportedRefusedModels(response: Record<string, unknown>): RefusedModels | undefined {
    const diagnostics = response.history_summarizer;
    return isRecord(diagnostics) ? parseRefusedModels(diagnostics.refused_models) : undefined;
}

function reportedKeepsFailing(response: Record<string, unknown>): boolean | undefined {
    const diagnostics = response.history_summarizer;
    const says = isRecord(diagnostics) ? diagnostics.keeps_failing : undefined;
    return typeof says === "boolean" ? says : undefined;
}

/** One `transform.boundary` page, newest first and strictly below `before`; `undefined` when malformed or over the page cap. */
function parseAnchorPage(
    reply: unknown,
    before: number | undefined,
): TransformBoundary[] | undefined {
    const anchors = isRecord(reply) ? reply.anchors : undefined;
    if (!Array.isArray(anchors) || anchors.length > MAX_ANCHOR_PAGE) return undefined;
    const page: TransformBoundary[] = [];
    let bound = before ?? Number.POSITIVE_INFINITY;
    for (const entry of anchors) {
        const anchor = parseBoundary(entry);
        if (!anchor || anchor.sequence >= bound) return undefined;
        bound = anchor.sequence;
        page.push(anchor);
    }
    return page;
}

/**
 * What a request stood behind: the daemon's boundary, and the first id of the harness's own array,
 * which a compaction of the harness's own replaces.
 */
interface RequestFront {
    /** `null` where nothing is folded, `undefined` where the daemon's answer did not say. */
    readonly boundary: TransformBoundary | null | undefined;
    /** `undefined` where the first row could not be named. */
    readonly hostHead: string | undefined;
}

/** Whether `now` is known to stand behind another fold or compaction than `then`. */
export function isOtherFront(then: RequestFront, now: RequestFront): boolean {
    return (
        (then.hostHead !== undefined &&
            now.hostHead !== undefined &&
            then.hostHead !== now.hostHead) ||
        (then.boundary !== undefined &&
            now.boundary !== undefined &&
            !sameBoundary(then.boundary, now.boundary))
    );
}

/** A request that went out by its count alone or as a small growth, so that its length can still be too much. */
interface GrownRequest {
    readonly front: RequestFront;
    /**
     * The id of the newest assistant row in the array, which does not hold the row for the answer
     * yet. The server makes it, while a client can name the user's message.
     */
    readonly newestId: string | undefined;
}

/** The client's per-session pass state. */
export interface TransformSessionState {
    initialized: boolean;
    consecutiveFailures: number;
    passCount: number;
    /**
     * A request without a boundary went out, and no answer has said since what is in use. The next one has
     * none `again`, so that the daemon looks at each message from the first one on. The daemon can answer with
     * an error behind its commit, or for a moment, so one that was `refused` goes out once more. Where such a
     * request does not fit, or is refused a second time, a `walk` over the anchors finds where to begin.
     */
    unanswered: false | "again" | "refused" | "walk";
    /**
     * The declared anchor, which the next window starts at: `null` starts it at the first message, and
     * `undefined` is not yet discovered.
     */
    boundary: TransformBoundary | null | undefined;
    /** `true` when the latest transformed response reported native fold authority. */
    nativeAuthority?: boolean;
    /** Whether the user's own file kept the daemon from a new summary at the latest transformed response. */
    isUnfoldedByFile?: boolean;
    /** The latest requests, the oldest first: also those that brought no answer. */
    requests: SentRequest[];
    /** The boundary that a wait for a summary ran out at. No request waits there again. */
    waitedAt?: { readonly boundary: TransformBoundary | null } | undefined;
    /** The newest message of the request that waited last. Another try of that request does not wait. */
    waitedFor?: string | undefined;
    /**
     * A request waited for the daemon in vain, and `true` where the user was told so. No other one waits until a pass was
     * applied.
     */
    hasWaitedInVain?: boolean;
    /** The daemon has named a fold of the session to this process. A move of the user can have taken it away since. */
    hasFolded?: boolean;
    /**
     * Requests go out with a placeholder for the history: from this many messages on the harness's own array was too long
     * to go out in its place, for this model, which takes `longest` tokens.
     */
    tooLong?:
        | {
              readonly from: number;
              readonly longest: number | undefined;
              readonly model: string | undefined;
          }
        | undefined;
    /**
     * How many requests in a row were left whole though the session has a summary, with nothing said of it, and the newest
     * message of the last one.
     */
    bare?: { readonly count: number; readonly newestId: string | undefined } | undefined;
    /** The same row of requests that went out in the last form, without the project's memory that it had. */
    less?: TransformSessionState["bare"];
    /**
     * How many requests in a row were refused for one cause, the newest message of the last one, and whether they are
     * enough to tell the user of it.
     */
    refused?:
        | {
              readonly cause: RefusalCause;
              readonly count: number;
              readonly newest: string;
              readonly isTold: boolean;
          }
        | undefined;
    /** Set while such a request waits for its answer. */
    grown?: GrownRequest | undefined;
    /** The row that answered the latest one. The harness can still put an error on it. */
    answeredRow?: { readonly id: string; readonly front: RequestFront } | undefined;
    /**
     * Set once such a request was not answered: no other one goes out until a request has fitted
     * behind another front, so an input that a compaction left in place is not refused twice.
     */
    growthHold?: RequestFront | undefined;
    failureCount: number;
    routeRoot: string | null;
}

function isRecord(value: unknown): value is Record<string, unknown> {
    return value !== null && typeof value === "object";
}

/**
 * A failed pass may serve the retained output only when every window message the previous pass
 * submitted is unchanged and in place. A verified capture already proves the members before the
 * terminal, so this checks the terminal; an edit of it leaves the retained output stale.
 */
function isAppendOnlyExtension(previous: RetainedOutput, captured: CapturedHistory): boolean {
    return (
        previous.rawCount === 0 ||
        (previous.rawTerminal !== undefined &&
            captured.boundary !== undefined &&
            historyDigestsEqual(captured.boundary, previous.rawTerminal))
    );
}

/**
 * How many leading values of the applied output a failed pass may serve: every value after an
 * append-only extension, or every value but the last when the last applied value and the former
 * terminal share an ID and every earlier member verified. The fallback then serves the terminal's
 * current copy in that slot. `undefined` when the applied output has no servable prefix.
 */
function failOpenPrefix(
    source: TransformPassSource,
    previous: RetainedOutput,
    captured: CapturedHistory,
): number | undefined {
    const applied = previous.applied;
    if (!applied) return undefined;
    if (isAppendOnlyExtension(previous, captured)) return applied.values.length;
    const rawCount = previous.rawCount;
    const terminal = rawCount > 0 ? captured.members[rawCount - 1] : undefined;
    const last = applied.values.at(-1);
    const terminalId = terminal === undefined ? undefined : source.idOf(terminal);
    if (
        terminalId === undefined ||
        last === undefined ||
        source.idOf(last) !== terminalId ||
        (captured.verified?.count ?? 0) < rawCount - 1
    )
        return undefined;
    return applied.values.length - 1;
}

/**
 * The bytes of a Pi row's `typedLine` in its serialized form. The request alone carries the member and no
 * provider is sent it, so the invocation gate leaves it out of a candidate and of what a decline serves.
 */
function typedLineBytes(row: unknown): number {
    const line = (row as { typedLine?: unknown } | null)?.typedLine;
    return typeof line === "string" ? ',"typedLine":'.length + canonicalJsonLength(line) : 0;
}

function servedBytes(slot: unknown): number {
    return canonicalJsonLength(slot) - typedLineBytes(slot);
}

function hostBytesBetween(
    source: TransformPassSource,
    start: number,
    end: number,
    needed: number,
    lease: Pick<CaptureLease, "reserve" | "giveBack" | "aloneBytes">,
    measure: (slot: unknown) => number = servedBytes,
): number | undefined {
    const reserve = (charge: number): void => {
        if (!lease.reserve(charge))
            throw new CaptureBudgetExceeded("host slots", charge <= lease.aloneBytes);
    };
    let bytes = 0;
    for (let to = end; to > start && bytes < needed; ) {
        const from = Math.max(start, to - HOST_BYTES_BEFORE_CHUNK);
        const slotBytes = (to - from) * CANDIDATE_SLOT_BYTES;
        reserve(slotBytes);
        let charge = slotBytes;
        try {
            const slots = source.readWindow(from, to);
            if (slots === undefined) return undefined;
            const inspection = inspectReferenceableMessages(slots, lease.aloneBytes, 0, false);
            if (!inspection.ok) return undefined;
            reserve(inspection.estimatedBytes);
            charge += inspection.estimatedBytes;
            try {
                for (let index = slots.length - 1; index >= 0 && bytes < needed; index -= 1)
                    bytes += measure(slots[index]);
            } catch (error) {
                if (error instanceof TypeError) return undefined;
                throw error;
            }
        } finally {
            // Nothing of the chunk is kept, even when the caller cannot use its size.
            lease.giveBack(charge);
        }
        to = from;
    }
    return bytes;
}

/**
 * Lengths for the submitted native array: members the capture verified against the retained
 * digest keep the lengths measured when they were first sent, and only the rest are measured.
 */
function measureInputLengths(
    messages: readonly unknown[],
    previous: RetainedOutput | undefined,
    verifiedCount: number,
): number[] {
    const lengths = previous ? previous.inputLengths.slice(0, verifiedCount) : [];
    for (let index = lengths.length; index < messages.length; index += 1)
        lengths.push(canonicalJsonLength(messages[index]));
    return lengths;
}

/**
 * Takes the project's memory out of `values`, which begin with an applied output, but for `rows`: what stays of its block
 * where the Kernel's list names only rows of it. The first message of the daemon's holds
 * a history, with the memory right behind it, so what is left ends with the history. What goes has escaped rows, so no
 * history opens in it and no other memory ends. `false` where the tags that are left say otherwise: a mask has taken the
 * end of the history or a tag of the memory along. A subagent's message, in a session that Eidnara folds, is the memory
 * alone and goes as a whole: nothing of a subagent is folded, so its own messages stand behind it. Of the first values,
 * only the applied output's count, as many as `lengths` has; where `textAhead` reads none there, none is the daemon's.
 */
function cutMemory(
    source: TransformPassSource,
    values: unknown[],
    lengths: number[],
    rows = "",
): boolean {
    const own = values.slice(0, Math.min(MESSAGES_AHEAD, lengths.length));
    const texts = own.map((value) => source.textAhead?.(value));
    const at = texts.findIndex((text) => text !== undefined);
    const m0 = texts[at];
    if (m0 === undefined) return source.textAhead !== undefined;
    if (isPlaceholder(m0)) return true;
    const front = withoutMemoryBlock(m0);
    const isWhole =
        front !== undefined &&
        (front === "" || endsInHistory(front)) &&
        !/<session-history>|<\/project-memory>/.test(m0.slice(front.length, -1));
    const text = isWhole ? front + rows : undefined;
    const cut = text ? source.withTextAhead?.(values[at], text) : undefined;
    if (text === undefined || (text !== "" && cut === undefined)) return false;
    values.splice(at, 1, ...(text === "" ? [] : [cut]));
    lengths.splice(at, 1, ...(text === "" ? [] : [canonicalJsonLength(cut)]));
    return true;
}

export interface RustPassTimings {
    prefixGuard: number;
    /** The source's `prepare`: the harness's pass inputs, read before the wire build. */
    prepare: number;
    wireBuild: number;
    /** The transform body's page series serialized to wire text. */
    serialize: number;
    wireMessages: number;
    transport: number;
    transportPages: number;
    transportBytes: number;
    apply: number;
    /** Host slots the id scans and the membership filter read. */
    scannedItems: number;
    /**
     * The pass's capture-lease charge, at its end or ahead of a wait, whichever is larger, and the
     * retained record's charge.
     */
    chargedBytes: number;
    retainedBytes: number;
}

function emptyRustPassTimings(): RustPassTimings {
    return {
        prefixGuard: 0,
        prepare: 0,
        wireBuild: 0,
        serialize: 0,
        wireMessages: 0,
        transport: 0,
        transportPages: 0,
        transportBytes: 0,
        apply: 0,
        scannedItems: 0,
        chargedBytes: 0,
        retainedBytes: 0,
    };
}

/** How the final-array admission heuristic judged the last validated candidate, and its size. */
interface InvocationAdmission {
    branch: "fits" | "shrinks" | "small_growth" | "limit_unknown" | "declined" | "none";
    bytes: number;
    chargedTokens: number;
}

const NO_ADMISSION: InvocationAdmission = { branch: "none", bytes: 0, chargedTokens: 0 };

function admissionOf(validation: InvocationValidation): InvocationAdmission {
    return {
        branch: validation.ok ? validation.reason : "declined",
        bytes: validation.candidate.bytes,
        chargedTokens: validation.candidate.chargedTokens,
    };
}

/**
 * One finished pass as the plugin measured it: the named plugin stages in milliseconds, the
 * transport round trip they exclude, and the daemon stage ledger the final transform response
 * carried (`undefined` when no response carried one). A measurement driver observes it to build
 * pass rows; a listener's failure is contained, so observing never changes the pass.
 */
export interface PassLedger {
    sessionId: string;
    elapsedMs: number;
    prefixGuardMs: number;
    prepareMs: number;
    wireBuildMs: number;
    serializeMs: number;
    transportMs: number;
    applyMs: number;
    daemonLedger: Record<string, unknown> | undefined;
}

const passLedgerListeners = new Set<(ledger: PassLedger) => void>();

/** Registers `listener` for every finished pass; the returned function unregisters it. */
export function observePassLedgers(listener: (ledger: PassLedger) => void): () => void {
    passLedgerListeners.add(listener);
    return () => {
        passLedgerListeners.delete(listener);
    };
}

export function formatRustPassLog(args: {
    decision: string;
    reason: string;
    projectMemoryEpoch?: string;
    servedFrom: string;
    admission?: InvocationAdmission;
    /** The history body budget the request carried, when it carried one. */
    historyBudgetTokens?: number;
    inputCount: number;
    outputCount: number;
    applied: boolean;
    elapsedMs: number;
    moduleElapsedMs: number;
    rowVersion: number;
    emergencyWaitMs?: number;
    rediscovered?: boolean;
    timings?: RustPassTimings;
}): string {
    const timings = args.timings ?? emptyRustPassTimings();
    const measured =
        timings.prefixGuard +
        timings.prepare +
        timings.wireBuild +
        timings.serialize +
        timings.transport +
        timings.apply;
    const unattributed = Math.max(0, args.elapsedMs - measured);
    const rowVersion = Number.isSafeInteger(args.rowVersion) ? args.rowVersion : 0;
    const admission = args.admission ?? NO_ADMISSION;
    return `rust pass: decision=${args.decision} reason=${args.reason} served_from=${args.servedFrom} in=${args.inputCount} out=${args.outputCount} applied=${args.applied} project_memory_epoch=${args.projectMemoryEpoch ?? "none"} row_version=${rowVersion} emergency_wait=${(args.emergencyWaitMs ?? 0).toFixed(1)} rediscovered=${args.rediscovered === true} admission=${admission.branch} invocation_bytes=${admission.bytes} invocation_charged=${admission.chargedTokens} history_budget=${args.historyBudgetTokens ?? "none"} elapsed=${args.elapsedMs.toFixed(1)} ms module=${args.moduleElapsedMs.toFixed(1)} ms stages=prefix_guard:${timings.prefixGuard.toFixed(1)} prepare:${timings.prepare.toFixed(1)} wire_build:${timings.wireBuild.toFixed(1)} wire_messages:${timings.wireMessages} serialize:${timings.serialize.toFixed(1)} transport:${timings.transport.toFixed(1)} transport_pages:${timings.transportPages} transport_bytes:${timings.transportBytes} apply:${timings.apply.toFixed(1)} other:${unattributed.toFixed(1)} work=scanned:${timings.scannedItems} charged:${timings.chargedBytes} retained:${timings.retainedBytes}`;
}

function responseValue(response: unknown): Record<string, unknown> {
    if (isRecord(response) && isRecord(response.result)) return response.result;
    if (isRecord(response)) return response;
    throw new Error("module transform returned a non-object response");
}

export function isTransformPageAttemptMismatch(error: unknown): boolean {
    let current = error;
    const seen = new Set<unknown>();
    while (isRecord(current) && !seen.has(current)) {
        seen.add(current);
        const code = typeof current.code === "string" ? current.code : "";
        const message = typeof current.message === "string" ? current.message : "";
        if (
            code === "attempt_mismatch" ||
            code === "authority_transform_page_attempt_mismatch" ||
            /\b(?:authority_transform_page_)?attempt_mismatch\b/.test(message)
        ) {
            return true;
        }
        current = current.cause;
    }
    return false;
}

function noteDeliveryPassIds(response: Record<string, unknown>): string[] {
    if (!Array.isArray(response.note_deliveries)) return [];
    return [
        ...new Set(
            response.note_deliveries.flatMap((delivery) => {
                if (!isRecord(delivery)) return [];
                const passId = delivery.transform_pass_id;
                return typeof passId === "string" && passId.length > 0 ? [passId] : [];
            }),
        ),
    ];
}

/**
 * Applies a `status: ok` response's recipe against the submitted input and, when the daemon named
 * it, the retained previous output. The result is a fresh array of shared references, sized and
 * validated before any allocation; nothing is published on failure.
 */
export function applyTransformRecipe(
    response: Record<string, unknown>,
    input: RecipeSourceBase,
    previous: RecipeSourceBase | undefined,
    reserve: (slots: number, insertedSlots: number) => boolean,
): { values: unknown[]; lengths: number[]; bytes: number; outputRevision: string } {
    const parsed = parseRecipe(response);
    if (!parsed.ok) {
        throw new Error(
            `rust transform recipe rejected: ${parsed.rejection.code}: ${parsed.rejection.detail}`,
        );
    }
    let slots = 0;
    let insertedSlots = 0;
    for (const operation of parsed.recipe.operations) {
        slots += operation.op === "keep" ? operation.count : operation.values.length;
        if (operation.op === "insert") insertedSlots += operation.values.length;
    }
    if (!Number.isSafeInteger(slots) || !reserve(slots, insertedSlots))
        throw new CaptureBudgetExceeded("recipe output array");
    const applied = applyRecipe(parsed.recipe, input, previous);
    if (!applied.ok) {
        throw new Error(
            `rust transform recipe rejected: ${applied.rejection.code}: ${applied.rejection.detail}`,
        );
    }
    return { ...applied, outputRevision: parsed.recipe.outputRevision };
}

/** An answer begins with the two messages of the history, behind a system message at the most. */
const MESSAGES_AHEAD = 3;

/** The protocol fields of one transform request, ahead of the adapter's pass inputs. */
export interface TransformRequestCore {
    sessionId: string;
    boundary: TransformBoundary | null;
    baseRevision: string;
    previousOutputRevision?: string;
    serializerProfile: string;
    /** The native window; the daemon derives the pass's CK from it. */
    nativeMessages: readonly unknown[];
    /** The harness's array goes on behind the window and stays in the model's request. */
    suffixFollows?: boolean;
}

export function buildTransformRequest(
    core: TransformRequestCore,
    fields: Record<string, unknown>,
): Record<string, unknown> {
    let passFields = fields;
    if (Object.hasOwn(fields, "previous_output_revision")) {
        const { previous_output_revision: _stripped, ...rest } = fields;
        passFields = rest;
    }
    return {
        ...passFields,
        method: "transform",
        kind: "transform",
        boundary: core.boundary,
        serializer_profile: core.serializerProfile,
        session_id: core.sessionId,
        base_revision: core.baseRevision,
        ...(core.previousOutputRevision
            ? { previous_output_revision: core.previousOutputRevision }
            : {}),
        ...(core.suffixFollows ? { suffix_follows: true } : {}),
        native_messages: core.nativeMessages,
    };
}

export type PassDeclineReason = (typeof PASS_DECLINE_REASONS)[number];

/**
 * Declines that try `serveLastApplied` before raw output, because raw output carries the whole
 * uncompacted history.
 */
const LAST_APPLIED_DECLINES: ReadonlySet<PassDeclineReason> = new Set([
    "capture_bytes",
    "daemon_session_busy",
    "daemon_status_unrecognized",
    "discovery_declined",
    "summary_late",
    "answer_late",
    "history_unreadable",
]);

/**
 * A local refusal prevents publication without counting a daemon failure. Byte pressure and a
 * polluted built-in prototype recur on every call for the affected session, so they log at warn.
 */
export class PassDeclined extends Error {
    readonly logLevel: "debug" | "warn";
    /** What the pass met of the daemon, where it met any. */
    met: Met | undefined;
    /** The failure of the call that the end of a wait cut off. */
    behind: unknown;
    constructor(
        sessionId: string,
        readonly reason: PassDeclineReason,
        detail?: string,
        logLevel: "debug" | "warn" = reason === "capture_bytes" ? "warn" : "debug",
    ) {
        super(`rust session ${sessionId} pass declined: ${reason}${detail ? ` (${detail})` : ""}`);
        this.logLevel = logLevel;
    }
}

interface DeliveryPlan {
    sessionId: string;
    projectRoot: string;
    attempted: Set<string>;
    applied: Set<string>;
    /** The folder's last answer. Behind the time of a wait it holds, so that nothing is asked past that. */
    directory?: string;
    /** A pass that waited ends its wait for the receipts then too, not only with the turn. */
    until?: number;
    outcome: TransformPassOutcome;
}

/**
 * A turn that is over by now has sent no request with these notes, so nothing more is told of them. A note of which
 * the daemon hears nothing is given again.
 */
async function deliverTransformNotes(
    moduleClient: RustModeModuleClient,
    plan: DeliveryPlan,
    turn: AbortSignal | undefined,
): Promise<void> {
    for (const disposition of ["nack", "ack"] as const) {
        const errors: unknown[] = [];
        for (const id of plan.attempted) {
            if (plan.applied.has(id) !== (disposition === "ack")) continue;
            if (turn?.aborted) return;
            const method = `transform.${disposition}` as const;
            try {
                await moduleClient.call({
                    sessionId: plan.sessionId,
                    projectRoot: plan.projectRoot,
                    method,
                    body: { method, session_id: plan.sessionId, transform_pass_id: id },
                    ...(turn ? { signal: turn } : {}),
                });
            } catch (error) {
                if (turn?.aborted) return;
                errors.push(error);
            }
        }
        if (errors.length > 0) {
            sessionLog.warn(
                plan.sessionId,
                `rust note delivery ${disposition} failed (${disposition === "ack" ? "will retry" : "ignored"}):`,
                new AggregateError(errors, `${errors.length} delivery disposition(s) failed`),
            );
        }
    }
}

/** The host's message array as discovery reads it: its length and the id at each slot. */
export interface TransformHostView {
    readonly length: number;
    /** The id at `index`, or `undefined` for a slot without one. */
    idAt(index: number): string | undefined;
    /**
     * `false` when no slot's `idAt` can return `id`, so a lookup skips the backward scan; `true`
     * when a slot may return `id`. Lookups scan hosts that omit `holds`.
     */
    holds?(id: string): boolean;
    /** Told of the newest page of anchors, newest first, each time that a pass asks for them, also of an empty one. */
    listed?(anchors: readonly TransformBoundary[]): void;
    /** The id of the newest message that the session itself holds, for an array whose newest one has none. */
    newestHeld?(): string | undefined;
}

/** What the adapter computed for one pass after the window was captured. */
export interface TransformPassPreparation {
    /** Pass inputs the request carries after its protocol fields. */
    fields: Record<string, unknown>;
}

/**
 * One pass's view of its harness. Every method reads the host or the adapter's own state except
 * `publish`, the one host write, which runs after every check the pass makes.
 *
 * Each attempt calls, in order: `preflight`, `sessionFlags`, `measure` and `restStart` for the window's end,
 * `readWindow` on the newest slots behind the window and on the window, `idOf` on the window,
 * `contextLimit`, `readWindow` on the slots behind the window, `prepare`, `liveWindow` for every recheck, `validateOutput`, `readWindow` on the
 * slots before the window and `userBytesAt` for the invocation gate, `publicationRejection`, and
 * `publish`. A `boundary_unknown` answer starts one more attempt from `preflight`. A failed pass,
 * and one whose answer lacks the history, may call `textAhead`, `withTextAhead`, `liveWindow`, `userBytesAt`, `publicationRejection`,
 * and `publish` after `contextLimit` to fail open.
 */
export interface TransformPassSource {
    readonly serializerProfile: string;
    /** The heuristic the invocation gate charges the candidate output under. */
    readonly invocationProfile: HarnessProfileIdentity;
    readonly host: TransformHostView;
    /**
     * Classifies the session and names the route root; a decline throws {@link PassDeclined}.
     * Runs once per attempt, before discovery.
     */
    preflight(): Promise<string>;
    /**
     * Called behind each wait of the pass and ahead of what it publishes. It throws {@link PassDeclined} where
     * what `preflight` found of the session holds no more.
     */
    assertCurrent?(): void;
    /** Copies host slots `[start, end)`; `undefined` when a slot cannot be read as plain data. */
    readWindow(start: number, end: number): unknown[] | undefined;
    /** The message id of one window value. */
    idOf(value: unknown): string | undefined;
    /** The text of a message that the daemon put ahead of the harness's own, and `undefined` for any other. */
    textAhead?(value: unknown): string | undefined;
    /**
     * A copy of a message that `textAhead` reads, with `text` in the place of its own, and `undefined` where the message
     * has not one part alone. Without it, a failed pass that has to leave the project's memory out serves the harness's
     * own array.
     */
    withTextAhead?(value: unknown, text: string): unknown;
    /**
     * Whether the model has refused the session's latest request as too long. A harness that makes room by itself behind
     * a refusal leaves it out.
     */
    isRefused?(): boolean;
    /**
     * Copies the same window from the live host for a recheck; `undefined` when the host's
     * container, its length from `hostLength`, or its readability changed.
     */
    liveWindow(start: number, end: number, hostLength: number): unknown[] | undefined;
    /**
     * The trusted context limit the invocation gate reads, resolved from the captured members and
     * the host slots from `end` on, before the pass can decline into fail-open.
     */
    contextLimit(members: readonly unknown[], end: number): number | undefined;
    /**
     * UTF-8 bytes of text in host slot `index` where the user wrote it, `Infinity` where they
     * cannot be read, `null` where the row is the assistant's, and `undefined` for any other. A
     * pass without it gets no share over the limit.
     */
    userBytesAt?(index: number): number | null | undefined;
    /** The bytes that go out with either array and stand in no slot that a pass reads. */
    besideBytes?(): number;
    /**
     * `true` for the harness's own summary call. It gets no share over the limit, since a summary
     * refused for its length leaves the session without its compaction, and it says nothing about
     * the session's requests.
     */
    readonly summarizes?: boolean;
    /**
     * The input tokens that the provider counted for the request which host slot `index` answered,
     * `undefined` for any other slot. A source without it sends each request without counting it.
     */
    requestTokensAt?(index: number): number | undefined;
    /**
     * The whole window of the model, where the harness knows it for certain. No room for the answer is taken off: a
     * provider can count a request up to it.
     */
    longestInput?(): number | undefined;
    /** The model that the request goes to, `undefined` where it is not known. It is asked behind `longestInput`. */
    askedModel?(): string | undefined;
    /** Whether the host begins with a summary of the harness, so that an answer in it can be of a longer request. */
    isCompacted?(): boolean;
    /** Called when the pass begins to wait for a running summary or for the daemon, and when that was in vain. */
    waits?(wait: SummaryWait): void;
    /** Aborted when the user stops the turn, which ends a wait at once. */
    readonly turn?: AbortSignal | undefined;
    /**
     * Computes the pass inputs from the captured members and the host slots from `end` on, which
     * hold the newest message where the window ends ahead of the host. `assertCurrent` throws when
     * the pass was cleared or superseded during an await.
     */
    prepare(
        members: readonly unknown[],
        assertCurrent: () => void,
        end: number,
    ): Promise<TransformPassPreparation>;
    /** Throws when an applied output breaks a harness rule the daemon's boundary promises. */
    validateOutput?(values: readonly unknown[], boundaryId: string): void;
    /** Why publishing `slots` values would be refused, or `null`. */
    publicationRejection(slots: number): string | null;
    /**
     * What is known of the session at this attempt, as the request says it. The parent of a session can become known
     * between two attempts of one pass, so it is asked anew for each, once: the end of the window and the request go
     * by the same answer, over what `prepare` gave. No fold moves a subagent's window on, so that one goes to the end
     * of the host.
     */
    sessionFlags?(): {
        readonly is_subagent: boolean;
        readonly terse_text_compression_enabled: boolean;
    };
    /**
     * The returned function gives the CK sizes of host slots for one synchronous walk. A source
     * without `measure`, or one that answers `undefined`, sends its window to the end of the host.
     */
    measure?(): ((index: number) => TransformWindowSize | undefined) | undefined;
    /**
     * The first host slot from `index` on at which what stands behind a window may start: behind the
     * last answer to a tool call ahead of `index`. It is `index` where none comes, and when this is
     * absent. It is asked once for a window, and one read of the slots has to do.
     */
    restStart?(index: number): number;
    /** `false` where the harness's own array goes out on a failed pass instead of the last applied output. */
    readonly failOpen?: boolean;
    /**
     * Publishes `values` in the place of the host slots before `end`, and leaves the slots from `end`
     * on behind them. `window` is the capture of the slots from `boundaryIndex` to `end`. A failure
     * names its cause.
     */
    publish(
        values: readonly unknown[],
        window: readonly unknown[],
        boundaryIndex: number,
        end: number,
    ): { detail: string } | undefined;
    /**
     * Called with the outcome at the publication, while the pass holds its lease. `run` returns
     * behind the delivery of the pass's notes, and a later pass can have published by then. It must
     * not throw.
     */
    applied?(outcome: Extract<TransformPassOutcome, { kind: "applied" }>): void;
}

export interface TransformSessionClientOptions {
    moduleClient: RustModeModuleClient;
    /** A fixed route root for every session; otherwise each pass routes by its preflight root. */
    projectRoot?: string;
    /** Retained-output budget across sessions; tests inject a smaller one. */
    retainedOutputBudgetBytes?: number;
    /** Largest transform body sent unpaged; tests inject the page limit to exercise paging. */
    unpagedTransformMaxBytes?: number;
    /**
     * How long a request that waits for a summary takes, with the `lastMs` of it that are kept for the
     * last answer of the daemon, and how often it looks for the end of the run. Tests inject less.
     */
    summaryWait?: { readonly forMs: number; readonly everyMs: number; readonly lastMs: number };
}

/** Shown once in a session whose pass was declined with `overLimit`. */
export const overLimitNotice = ({ tokens, usable, isAloneOver }: OverLimit): string =>
    "Eidnara's memory and project documents do not fit this model's context window beside this " +
    `session: with them the request is about ${tokens.toLocaleString("en-US")} tokens, and the model can use ` +
    `${usable.toLocaleString("en-US")}, so its requests go out without them. ` +
    (isAloneOver
        ? "They cannot come back while they are this large. "
        : "They come back with a later message that leaves room, or once a summary or a compaction has made room. ") +
    "A smaller memory.injection_budget_tokens, or fewer or shorter files in project_docs.files, " +
    "makes them take less of it.";

/** Shown once in a session whose pass was declined with `isBareAgain`. */
export const BARE_NOTICE =
    "Eidnara left the conversation as it is when it prepared the last two requests, without its " +
    "summaries and memory. The conversation itself can take more tokens. A later request can have " +
    "both again once they are available. `eidnara doctor` says whether Eidnara's daemon runs, and " +
    "Eidnara's log has the reason.";

/** Shown once in a session whose pass was declined with `isLessAgain`. */
export const LAST_FORM_NOTICE =
    "Eidnara sent the last two requests in the form that it prepared last, without the project's memory. " +
    "A later request can have it again once Eidnara's daemon answers. Eidnara's log has the reason.";

const REFUSED_CAUSES = {
    half: "a message in it holds half of a character, as where a program cut an emoji in two",
    form: "something in it has a form that Eidnara does not read",
    large: "it holds more than Eidnara takes in at once, as where many pictures stand in it",
    changed: "another extension of Pi changes what this session sends",
} as const;
type RefusalCause = keyof typeof REFUSED_CAUSES | "failed" | "unwritten";

/** How many requests in a row are refused for a cause before the user is told of it. */
const REFUSALS_TOLD = { half: 1, form: 2, changed: 2, large: 3, failed: 3, unwritten: 3 } as const;

/**
 * How a message with half of a character leaves the session. OpenCode's `/undo` takes files back too, so the notice
 * leaves it out. In Pi `/compact` asks first where Eidnara has folded the session, and says itself what it takes.
 */
const HALF_REMEDIES = {
    opencode:
        "Once a few turns stand behind that message, /compact can take it out, and OpenCode's summary then replaces Eidnara's. Otherwise a new session has both again.",
    pi: "While that message is near, /tree goes back to before it. Otherwise a new session has both again.",
} as const;

const REFUSED_REMEDIES = {
    form: "A new session has both again; where it says the same, another plugin is the cause. Eidnara's log says what it is.",
    large: "A new session has both again.",
    changed: "Without that extension the session has both again.",
} as const satisfies Record<Exclude<keyof typeof REFUSED_CAUSES, "half">, string>;

/**
 * What the user reads where `outcome` names a cause for which the session's requests are refused, shown once in the
 * session, and in its status for as long as it stands so.
 */
export function refusedNotice(
    outcome: TransformPassOutcome,
    harness: keyof typeof HALF_REMEDIES,
): string | undefined {
    if (outcome.kind !== "declined" || !outcome.refusedFor) return undefined;
    const { refusedFor, servedLastApplied } = outcome;
    if (refusedFor === "unwritten") {
        const sent =
            outcome.memory === "kept" || outcome.memory === "less" || outcome.memory === "named"
                ? "with the memory that the session had, less what was taken back or changed since"
                : "without the project's memory";
        return `Eidnara could not write its store, so the last three requests of this session went out ${sent}. The disk of its data root may be full or read-only. Eidnara's log has the reason.`;
    }
    if (refusedFor === "failed") {
        const sent =
            servedLastApplied && !isLost(outcome.memory)
                ? "with the summary and the memory that it had and nothing new. Where a memory was taken back or changed since, they went out without that memory"
                : "without its new summaries and memory";
        return `Eidnara could not prepare the last three requests of this session, so they went out ${sent}. The conversation itself stays as it was. Where a message in it is the cause, a new session has both again. Eidnara's log has the reason.`;
    }
    const left = servedLastApplied
        ? "It keeps the summary and the memory that it has and gets nothing new. Where a memory was taken back or changed since, it goes on without that memory."
        : "It gets no new summary and no memory from here on; the conversation itself stays as it was.";
    const remedy = refusedFor === "half" ? HALF_REMEDIES[harness] : REFUSED_REMEDIES[refusedFor];
    const whole = `Eidnara can take in nothing more of this session, since ${REFUSED_CAUSES[refusedFor]}. ${left}`;
    // The harness's own way out gives way where the notice would pass its limit with it.
    const fits = wordsIn(`${whole} ${remedy}`) <= MAX_NOTICE_WORDS;
    return `${whole} ${fits ? remedy : REFUSED_REMEDIES.large}`;
}

/** Whether a pass ended since the time of its wait was over. */
const isOfTime = (error: unknown): boolean =>
    error instanceof PassDeclined && /^(?:summary|answer)_late$/.test(error.reason);

/** What a pass that ended with `error` met of the daemon. */
const metBy = (error: unknown): Met | undefined =>
    error instanceof PassDeclined ? error.met : metOf(error);

/** What {@link Met} says of a daemon that no wait mends. */
const NO_WAIT_MENDS: readonly (Met | undefined)[] = ["failed", "full", "refused", undefined];

/**
 * SQLite's own sentence where the daemon's store could not be written: behind the words of the storage crate, for the failure
 * or for that of the cleanup behind it. Those words stand ahead of other failures as well, and another message can quote a
 * sentence, as in an id or in the name of a table.
 */
const STORE_UNWRITTEN =
    /^(?:\w+: )*storage backend: (?:.*; storage backend: )?(?:database or disk is full|disk I\/O error|attempt to write a readonly database)(?:;|$)/s;

/** Why a request was refused, where the next one of its session can be refused for the same. */
function refusalCause(error: unknown): Exclude<RefusalCause, "half"> | undefined {
    // What other sessions hold at the moment passes by.
    if (error instanceof CaptureBudgetExceeded) return error.isShared ? undefined : "large";
    if (error instanceof PassDeclined) {
        if (error.reason === "context_changed") return "changed";
        return error.reason === "unsupported_source" ? "form" : undefined;
    }
    if (!isHostCallError(error)) return undefined;
    switch (error.code) {
        case "unrecognized_request_shape":
        case "bad_request":
            return "form";
        // The store or the daemon can fail for another cause as well, and pass by.
        case "transform_failed":
            return STORE_UNWRITTEN.test(error.message) ? "unwritten" : "failed";
        // The read of the project that the pass goes by, ahead of its work.
        case "authority_project_resolution_failed":
            return STORE_UNWRITTEN.test(error.message) ? "unwritten" : undefined;
        case "invalid_params":
        case "internal_error":
            return "failed";
        default:
            return undefined;
    }
}

/** The row of refusals behind `last`, with one for `cause`. The harness can send one request more than once. */
function refusedOnceMore(
    last: TransformSessionState["refused"],
    cause: RefusalCause,
    host: TransformPassSource["host"],
): NonNullable<TransformSessionState["refused"]> {
    // A message that the session does not hold has no id, and its place can be the same in each request.
    const newest =
        host.idAt(host.length - 1) ?? host.newestHeld?.() ?? `the message at ${host.length - 1}`;
    const counted = last?.cause === cause ? last.count : 0;
    const count = counted + (counted === 0 || last?.newest !== newest ? 1 : 0);
    return { cause, count, newest, isTold: count >= REFUSALS_TOLD[cause] };
}

/** Shown once in each outage of a session whose pass was declined with `isNotUp`. */
export const NOT_UP_NOTICE =
    "This request went out without the project's memory: Eidnara's daemon is not up yet.";

/** Shown once behind {@link NOT_UP_NOTICE} or its form for the last output, at the first request that has the memory block. */
export const UP_AGAIN_NOTICE =
    "Eidnara's daemon is up: this request carries the project's memory again.";

/** Shown once in each outage of a session whose pass was declined with `noAnswer`, where the harness's own messages went out. */
export const NO_ANSWER_NOTICE =
    "This request went out without the project's memory: Eidnara's daemon gave no answer.";

/** The same where the last output went out once more. */
export const NO_ANSWER_LAST_FORM_NOTICE =
    "This request went out on the form that Eidnara prepared last, with the project's memory as it was then: Eidnara's daemon gave no answer.";

/** Shown once behind either of them, at the first request that the daemon serves, with a memory block or without one. */
export const ANSWERS_AGAIN_NOTICE =
    "Eidnara's daemon answers again: this request went out as Eidnara prepared it now.";

/** {@link NOT_UP_NOTICE} where the last output went out once more. */
export const NOT_UP_LAST_FORM_NOTICE =
    "This request went out on the form that Eidnara prepared last, with the project's memory as it was then: Eidnara's daemon is not up yet.";

/** Either notice of a last output that went out once more, where the Kernel's list named rows of its block and they went. */
export const lessSince = (notice: string): string =>
    notice.replace(
        " as it was then: ",
        " as it was then, less what was taken back or changed since: ",
    );

/** Shown once in a session whose last output went out without the project's memory, since nothing told whether a memory of it holds. */
export const UNREAD_LAST_FORM_NOTICE =
    "This request went out on the form that Eidnara prepared last, without the project's memory: Eidnara cannot read whether a memory of it was taken back.";

/** What the gate read of a request that it declined, for {@link overLimitNotice}. */
export interface OverLimit {
    /** The request with what Eidnara adds: the provider's count where that decided, and the charge elsewhere. */
    readonly tokens: number;
    readonly usable: number;
    /** What Eidnara adds is over `usable` by itself, so no room that the session makes is enough. */
    readonly isAloneOver: boolean;
}

/** How one pass ended. */
export type TransformPassOutcome =
    | {
          /** The daemon's output was published, and `boundary` is the rendered boundary it acknowledged. */
          readonly kind: "applied";
          readonly boundary: TransformBoundary | null | undefined;
          /** Why the published output has no project-memory block, where the daemon did not serve its Kernel store. */
          readonly kernelStoreRefused?: KernelStoreRefusal;
          /** The output has a block of project memory, so the Kernel store was read for this session. */
          readonly hasProjectMemory?: true;
          /** The output ends its first message with the project-memory block, and goes out as a request of the session. */
          readonly hasMemoryBlock?: true;
          /** Present on a Pi session's pass while its configuration names a model that Pi does not have. */
          readonly refusedModels?: RefusedModels;
          /** Whether eight runs of the summarizer in a row gave this session no summary. Absent where the daemon did not look. */
          readonly keepsFailing?: boolean;
          /** The output went out by its count alone or as a small growth, so that its length can still be too much. */
          readonly grew?: true;
          /** The output has a placeholder in the place of the history, since the conversation is too long to go out whole. */
          readonly isWithoutHistory?: true;
      }
    | {
          /** The pass declined or failed; `servedLastApplied` names a fail-open publication. */
          readonly kind: "declined";
          readonly servedLastApplied: boolean;
          /** What that publication holds of the project's memory; absent where its output held no block for the list to take. */
          readonly memory?: LastMemory;
          /** What was served so has a placeholder in the place of the history. */
          readonly isWithoutHistory?: true;
          /** What Eidnara adds does not fit the model's window. */
          readonly overLimit?: OverLimit;
          /** The daemon's build does not know the session's stored state, and refused the pass for it. */
          readonly sessionStateUnsupported?: true;
          /** The daemon refused the pass, or the discovery ahead of it, with `session_unresolved`, and this is its message. */
          readonly sessionUnresolved?: string;
          /**
           * The harness's own messages were left as they are a second time in a row in a session that is
           * known to have a summary, and nothing was said of it but `isNotUp` or `noAnswer`.
           */
          readonly isBareAgain?: true;
          /** The last form went out a second time in a row without the project's memory that it had. */
          readonly isLessAgain?: true;
          /** The session's requests are refused for this, and the next one will be as well. */
          readonly refusedFor?: RefusalCause;
          /**
           * The daemon is not up yet, whatever went out. A plugin that says so says neither `overLimit` nor `isBareAgain`
           * of the pass.
           */
          readonly isNotUp?: true;
          /**
           * The last run of the pass got no answer, whatever went out. It stands in the place of `isNotUp`, and a plugin that
           * says so says nothing else of what the request lacks.
           */
          readonly noAnswer?: true;
      };

export interface TransformSessionClient {
    /**
     * Runs one pass under `lease` and resolves with its outcome once that is published or
     * declined; note delivery runs after `lease` is released.
     */
    run(
        sessionId: string,
        lease: CaptureLease,
        source: TransformPassSource,
    ): Promise<TransformPassOutcome>;
    /**
     * The harness sends its own array, and no pass was begun for it: another one of the session is under
     * way, or there is no room for one. Only the caller can tell which request that is, since the pass that
     * is under way can have another array. `newestId` is the id of its newest message.
     */
    sentUnchanged(sessionId: string, newestId: string | undefined): void;
    /** Forgets the session's pass state and retained output; returns the root it last routed by. */
    clear(sessionId: string): string | null;
    /**
     * The session's latest request is over, or the harness sends it again. `answered` is `true` for
     * an assistant message that ended by itself and for one that the user stopped. A harness sends
     * one request of a session at a time and reports its end before the next one goes out. `rowId`
     * names the message that ended, where the harness reports the end of any message it has. Such
     * ids are time-ordered, and a message as old as the newest assistant row in the array of the
     * request ends nothing.
     */
    settle(sessionId: string, answered: boolean, rowId?: string): void;
    state(sessionId: string): Readonly<TransformSessionState>;
    readonly retainedOutputs: RetainedOutputs;
}

/** What the gate reads a candidate's tokens from where the provider has counted a request before it. */
interface JudgedText {
    /** Read alone for the size of what the daemon puts ahead of the harness's messages. */
    readonly values: readonly unknown[];
    readonly textBytes: () => number;
    readonly window: CapturedWindow;
    /** Whether the session had a fold ahead of the daemon's answer to this pass. */
    readonly hadFolds: boolean;
}

/** The window as the pass captured it, with the host slot of its first member. */
interface CapturedWindow {
    readonly start: number;
    readonly members: readonly unknown[];
}

/** The largest input of the model as the adapter reports it, which the daemon counts 95 percent of. */
function hardLimitOf(fields: Record<string, unknown>): number | undefined {
    const { geometry } = fields;
    const hard = isRecord(geometry) ? geometry.usable_hard : undefined;
    return typeof hard === "number" && hard > 0 ? hard : undefined;
}

/** `fields` with `tokens` in the place of what the latest answer counted. */
function withUsage(
    fields: Record<string, unknown>,
    tokens: number,
    contextLimit: number | undefined,
): Record<string, unknown> {
    const usage = isRecord(fields.usage) ? fields.usage : { context_limit_tokens: contextLimit };
    return { ...fields, usage: { ...usage, current_total_input_tokens: tokens } };
}

/** The figures of a declined pass for its line, and whether a hold keeps a small addition out. */
function declineDetail(
    invocation: Extract<InvocationValidation, { ok: false }>,
    state: TransformSessionState,
): string {
    const { candidate, incoming, limit, countedTokens } = invocation;
    const counted = countedTokens === undefined ? "" : `, ${countedTokens} counted,`;
    const held = state.growthHold ? " while additions are held back" : "";
    return `${candidate.chargedTokens} charged tokens${counted} over ${limit}, growing from ${incoming.bytes} to ${candidate.bytes} bytes${held}`;
}

/** Keeps further additions over the limit out of a session whose last one got no answer. */
function holdGrowth(sessionId: string, state: TransformSessionState, front: RequestFront): void {
    state.growthHold = front;
    sessionLog.info(
        sessionId,
        "additions over the limit are held back: a request that had one was not answered",
    );
}

function ensureState(
    states: Map<string, TransformSessionState>,
    sessionId: string,
): TransformSessionState {
    let state = states.get(sessionId);
    if (!state) {
        state = {
            initialized: false,
            consecutiveFailures: 0,
            passCount: 0,
            unanswered: false,
            boundary: undefined,
            failureCount: 0,
            routeRoot: null,
            requests: [],
        };
        states.set(sessionId, state);
    }
    return state;
}

/** Scans host ids from the end until `stop` accepts one and returns its index, or -1. */
export function scanHostIds(
    host: TransformHostView,
    stop: (id: string, index: number) => boolean,
): number {
    for (let index = host.length - 1; index >= 0; index -= 1) {
        const id = host.idAt(index);
        if (id !== undefined && stop(id, index)) return index;
    }
    return -1;
}

/** What the filter of {@link hostIdFilter} holds of one slot. */
const HOST_ID_BYTES = Uint32Array.BYTES_PER_ELEMENT;

/**
 * The sorted id hashes of `host`, retaining no id string; `undefined` when `reserve` refuses the
 * four bytes per slot. A hit may be a collision, so the caller verifies it with an id scan.
 */
export function hostIdFilter(
    host: TransformHostView,
    reserve: (bytes: number) => boolean,
): Uint32Array | undefined {
    if (!reserve(host.length * HOST_ID_BYTES)) return undefined;
    const hashes = new Uint32Array(host.length);
    let count = 0;
    scanHostIds(host, (id) => {
        hashes[count++] = fnv1a32(id);
        return false;
    });
    return hashes.subarray(0, count).sort();
}

/**
 * Where the window that starts at `start` ends: behind the slot that carries it to the daemon's window
 * cap, or at the end of the host. The message that a boundary names is folded and does not count towards the
 * cap, or one that reaches it alone would fill the window behind its own fold. What stands behind the window
 * goes out as the harness made it, and each fold moves the next window on, so a host of any length is folded
 * from its first message and no message is left out. The end moves on past slots that answer a tool call of the window. A source
 * that measures nothing has its window whole, and so has one with a slot that `measure` cannot size,
 * which is a slot the source's capture refuses.
 *
 * `known` is measured already. It holds only where the messages are the same still, which the caller
 * finds out by its capture of the window. The answer has what is measured of the window for the next one.
 */
function windowEnd(
    source: TransformPassSource,
    start: number,
    isAnchored: boolean,
    known: MeasuredSlots | undefined,
): { readonly end: number; readonly measured?: MeasuredSlots } {
    const { host } = source;
    const { length } = host;
    const sizeOf = source.measure?.();
    if (!sizeOf || start >= length || host.idAt(start) === undefined) return { end: length };
    let next = start + (known?.count ?? 0);
    let size: TransformWindowSize = known?.size ?? { blocks: 0, bytes: 0 };
    // The newest slot is not measured: the window ends behind it in any case, and it can still grow.
    while (next < length - 1 && !isAtCap(size)) {
        const slot = sizeOf(next);
        if (!slot) return { end: length };
        // The cap bounds what is still to be folded.
        if (!isAnchored || next > start)
            size = { blocks: size.blocks + slot.blocks, bytes: size.bytes + slot.bytes };
        next += 1;
    }
    const measured = { count: next - start, size };
    if (!isAtCap(size)) return { end: length, measured };
    return { end: source.restStart?.(next) ?? next, measured };
}

export function createTransformSessionClient(
    options: TransformSessionClientOptions,
): TransformSessionClient {
    const states = new Map<string, TransformSessionState>();
    const summaryWait = options.summaryWait ?? {
        forMs: SUMMARY_WAIT_MS,
        everyMs: SUMMARY_LOOK_MS,
        lastMs: TRANSFORM_SEND_TIMEOUT_MS,
    };
    const retainedOutputs = new RetainedOutputs(
        RETAINED_OUTPUT_SESSION_CAPACITY,
        options.retainedOutputBudgetBytes ?? RETAINED_OUTPUT_BUDGET_BYTES,
    );
    /** A digest keeps each symbol, and so its description, alive with the record. */
    const retainedSymbolBytes = (digest: HistoryDigest | undefined): number => {
        let bytes = 0;
        for (const symbol of digest?.symbols ?? [])
            bytes += CANDIDATE_SLOT_BYTES + (symbol.description?.length ?? 0) * 2;
        return bytes;
    };

    const logStage = (
        sessionId: string,
        stage: keyof RustPassTimings,
        startedAt: number,
        timings: RustPassTimings,
        extra?: string,
    ): void => {
        const elapsed = Math.max(0, performance.now() - startedAt);
        timings[stage] += elapsed;
        logTransformTiming(
            sessionId,
            `rust.${stage.replace(/[A-Z]/g, (letter) => `_${letter.toLowerCase()}`)}`,
            startedAt,
            extra,
        );
    };

    const markFailure = (
        sessionId: string,
        state: TransformSessionState,
        error: unknown,
        servedLastApplied: boolean,
        isWithoutMemory: boolean,
    ): void => {
        state.consecutiveFailures += 1;
        state.failureCount += 1;
        const lastApplied = isWithoutMemory
            ? "the last applied output without the project's memory"
            : "the last applied output with the messages appended since";
        sessionLog.warn(
            sessionId,
            `rust transform failed; serving ${servedLastApplied ? lastApplied : "the input unchanged"}:`,
            error,
        );
    };

    /** `rerun` resumes a pass on its validated root after its anchor drew `boundary_unknown`. */
    const execute = async (
        sessionId: string,
        source: TransformPassSource,
        lease: CaptureLease,
        rerun?: {
            deliveries: DeliveryPlan;
            timings: RustPassTimings;
            startedAt: number;
            /** The window goes to the end of the host. */
            toEnd?: boolean;
            /** A message was edited since the last pass, and with its size the window ends elsewhere. */
            measuresAnew?: boolean;
            /** The daemon gave no answer to a window from the first message on. What was served last can begin at a fold. */
            ended?: { readonly error: unknown };
            /** The request passes the limit by this count, and the pass can wait `until` then. */
            ahead?: {
                readonly tokens: number;
                readonly until: number;
                readonly preparation: TransformPassPreparation;
                /** The run that was waited for has ended. The next one is waited for only where this attempt brings a fold. */
                readonly hasWaited: boolean;
                /** The user was told of a wait for a run. */
                readonly isTold: boolean;
                /** What the answer before this attempt was folded up to. */
                readonly from: TransformBoundary | null;
                /** The bytes that it had ahead of the harness's own messages, where the session had no fold until then. */
                readonly putAhead: number | undefined;
            };
            /** The daemon did not answer, and the request waits for it `until` then. */
            absent?: {
                readonly until: number;
                readonly isTold: boolean;
                /** The harness's own array is too long for sure, and not only what the daemon was given the count of. */
                readonly isTooLong: boolean;
            };
        },
    ): Promise<DeliveryPlan> => {
        const passStartedAt = rerun?.startedAt ?? performance.now();
        const deliveries: DeliveryPlan = rerun?.deliveries ?? {
            sessionId,
            projectRoot: "",
            attempted: new Set(),
            applied: new Set(),
            outcome: { kind: "declined", servedLastApplied: false },
        };
        const { host } = source;
        const state = ensureState(states, sessionId);
        const timings = rerun?.timings ?? emptyRustPassTimings();
        let inputCount = 0;
        let decision = "error";
        let materializeReason = "none";
        let projectMemoryEpoch = "none";
        let servedFrom = "none";
        let admission = NO_ADMISSION;
        let overLimit: OverLimit | undefined;
        let historyBudgetTokens: number | undefined;
        let moduleElapsedMs = 0;
        let emergencyWaitMs = 0;
        let rowVersion = 0;
        let daemonLedger: Record<string, unknown> | undefined;
        let summarizer: Record<string, unknown> | undefined;
        let appliedAt: number | undefined;
        const finishPass = (applied: boolean): void => {
            const elapsedAt = applied && appliedAt !== undefined ? appliedAt : performance.now();
            const elapsedMs = Math.max(0, elapsedAt - passStartedAt);
            timings.chargedBytes = Math.max(timings.chargedBytes, lease.chargedBytes);
            const ledger: PassLedger = {
                sessionId,
                elapsedMs,
                prefixGuardMs: timings.prefixGuard,
                prepareMs: timings.prepare,
                wireBuildMs: timings.wireBuild,
                serializeMs: timings.serialize,
                transportMs: timings.transport,
                applyMs: timings.apply,
                daemonLedger,
            };
            for (const listener of passLedgerListeners) {
                try {
                    listener(ledger);
                } catch (error) {
                    sessionLog.debug(sessionId, "pass ledger listener failed:", error);
                }
            }
            sessionLog.debug(
                sessionId,
                formatRustPassLog({
                    decision,
                    reason: materializeReason,
                    projectMemoryEpoch,
                    servedFrom,
                    admission,
                    historyBudgetTokens,
                    inputCount,
                    outputCount: host.length,
                    applied,
                    elapsedMs,
                    moduleElapsedMs,
                    rowVersion,
                    emergencyWaitMs,
                    rediscovered: rerun?.toEnd === true,
                    timings,
                }),
            );
            const [outcome, declined] = decision.split(":");
            const noFire = summarizer?.no_fire;
            logFact(
                "pass",
                {
                    decision: outcome,
                    declined,
                    served_from: servedFrom,
                    applied,
                    // `started: false` says that the run which this pass sent out never began. A run behind the pass
                    // has no `started`, and can still begin.
                    summary_begun:
                        typeof summarizer?.fired === "boolean"
                            ? summarizer.fired && summarizer.started !== false
                            : undefined,
                    // What stands behind the first word tells of this session.
                    no_summary:
                        typeof noFire === "string" ? /^[a-z_]+/.exec(noFire)?.[0] : undefined,
                    elapsed_ms: elapsedMs,
                    daemon_ms: moduleElapsedMs,
                    messages: host.length,
                },
                sessionId,
            );
        };
        const captureResponseTelemetry = (response: Record<string, unknown>): void => {
            decision =
                typeof response.decision === "string"
                    ? response.decision
                    : typeof response.action === "string"
                      ? response.action
                      : typeof response.status === "string"
                        ? response.status
                        : "unknown";
            servedFrom =
                typeof response.served_from === "string" ? response.served_from : "unknown";
            materializeReason =
                typeof response.materialize_reason === "string" &&
                response.materialize_reason.length > 0
                    ? response.materialize_reason
                    : "none";
            projectMemoryEpoch =
                typeof response.project_memory_epoch === "string" &&
                /^[a-z_]{1,32}$/.test(response.project_memory_epoch)
                    ? response.project_memory_epoch
                    : "none";
            const timings = isRecord(response.timings) ? response.timings : undefined;
            daemonLedger = isRecord(timings?.ledger) ? timings.ledger : undefined;
            summarizer = isRecord(response.history_summarizer)
                ? response.history_summarizer
                : undefined;
            const applyOnceTotal = timings?.total;
            emergencyWaitMs =
                typeof timings?.emergency_wait === "number" &&
                Number.isFinite(timings.emergency_wait)
                    ? timings.emergency_wait
                    : 0;
            const handlerTotal = timings?.handler_total;
            moduleElapsedMs =
                typeof handlerTotal === "number" && Number.isFinite(handlerTotal)
                    ? handlerTotal
                    : typeof applyOnceTotal === "number" && Number.isFinite(applyOnceTotal)
                      ? applyOnceTotal
                      : 0;
            rowVersion =
                typeof response.row_version === "number" &&
                Number.isSafeInteger(response.row_version)
                    ? response.row_version
                    : 0;
            if (
                timings &&
                (typeof timings.handler_total === "number" ||
                    typeof timings.native_cache_reused_messages === "number" ||
                    typeof timings.native_cache_encoded_messages === "number")
            ) {
                const stage = (name: string): string => {
                    const value = timings[name];
                    return typeof value === "number" && Number.isFinite(value)
                        ? value.toFixed(1)
                        : "n/a";
                };
                sessionLog.debug(
                    sessionId,
                    `rust module stages: handler=${stage("handler_total")} apply_once=${stage("total")} ` +
                        `request_to_handler=${stage("request_observed_to_handler")} ` +
                        `projection_cache_lookup=${stage("projection_cache_lookup")} projection=${stage("projection")} ` +
                        `selection=${stage("selection")} build_output=${stage("build_output")} ` +
                        `store_commit=${stage("store_commit")} trigger=${stage("trigger_ms")} ` +
                        `trigger_boundary=${stage("trigger_boundary_build")} trigger_eval=${stage("trigger_eval")} ` +
                        `projection_cache_store=${stage("projection_cache_store")} native_attach=${stage("native_attach")} ` +
                        `retained_size=${stage("retained_size")} snapshot_store=${stage("snapshot_store")} ` +
                        `post_attach=${stage("post_attach")} response_encode=${stage("response_encode")} ` +
                        `response_meta_encode=${stage("response_meta_encode")} response_splice=${stage("response_splice")} ` +
                        `native_cache_reused=${stage("native_cache_reused_messages")} ` +
                        `native_cache_encoded=${stage("native_cache_encoded_messages")}`,
                );
            }
            // Log numeric timing fields to identify the slow stage.
            if (timings && moduleElapsedMs >= 1000) {
                const detail = Object.entries(timings)
                    .filter(
                        ([key, value]) =>
                            key !== "total" && key !== "handler_total" && typeof value === "number",
                    )
                    .map(([key, value]) => `${key}:${(value as number).toFixed(1)}`)
                    .join(" ");
                if (detail)
                    sessionLog.debug(sessionId, `rust module stages (slow pass): ${detail}`);
            }
        };
        if (!rerun) state.passCount += 1;
        // A shorter conversation is judged anew, whatever becomes of this pass. That of a summary call is always shorter.
        if (!source.summarizes && host.length < (state.tooLong?.from ?? 0))
            state.tooLong = undefined;
        // A harness reports the end of a request before it prepares the next one. A record that is
        // open here is of a request whose end nobody reported, which counts as no answer.
        if (state.grown && !source.summarizes) {
            holdGrowth(sessionId, state, state.grown.front);
            state.grown = undefined;
            state.answeredRow = undefined;
        }
        // Only a pass that waits ends with the turn, and at the end of its time. Any other one is
        // over sooner than its answer.
        const inTime = (until: number): AbortSignal =>
            AbortSignal.any([
                lease.signal,
                ...(source.turn ? [source.turn] : []),
                AbortSignal.timeout(Math.max(0, Math.ceil(until - performance.now()))),
            ]);
        const waitsUntil = rerun?.ahead?.until ?? rerun?.absent?.until;
        const signal = waitsUntil === undefined ? lease.signal : inTime(waitsUntil);
        /** What the harness is asked for holds no request past the time of its wait. */
        const withinWait = <T>(asked: Promise<T>): Promise<T> =>
            waitsUntil === undefined ? asked : untilAborted(asked, signal);
        /** The time is read as well, since a timer does not fire within a long synchronous step. */
        const isTimeUp = (): boolean =>
            signal.aborted || performance.now() >= (waitsUntil ?? Infinity);
        /** What the pass holds, or what was served last, can still go out behind the time of the wait. */
        let isLate = isOfTime(rerun?.ended?.error);
        /** Whether what went out last went out once more, where this attempt has tried that. */
        let hasServedLast: boolean | undefined;
        /** What the last output that went out once more holds of the project's memory, where it went out. */
        let lastMemory: LastMemory | undefined;
        // Ahead of every call of the pass: what the daemon then takes back, it appends behind this.
        const takenBackAhead = options.moduleClient.takenBack?.();
        let rawOverLimitAfterWait = false;
        /**
         * Whether an attempt before this one found the harness's own array too long: by its text, or by a count of an
         * answer with a fold, since the array is the longer one then. Without a fold what the daemon puts ahead can alone
         * bring that count over the limit.
         */
        const isKnownTooLong = Boolean(rerun?.absent?.isTooLong || rerun?.ahead?.from);
        /** Why a pass that waited was ended, behind the call that failed with `cut` where one was under way. */
        const endOfWait = (cut?: unknown): PassDeclined => {
            const end = new PassDeclined(
                sessionId,
                source.turn?.aborted ? "stopped" : rerun?.ahead ? "summary_late" : "answer_late",
            );
            if (!source.turn?.aborted) end.behind = cut;
            return end;
        };
        // Clearing a session replaces its state object; supersession, clearing, and ordinal invalidation abort the capture lease.
        const assertCurrentPass = (cut?: unknown): void => {
            if (states.get(sessionId) !== state) throw new PassDeclined(sessionId, "cleared");
            if (lease.signal.aborted) throw new PassDeclined(sessionId, "superseded");
            source.assertCurrent?.();
            if (isTimeUp() && !isLate) throw endOfWait(cut);
        };
        let hasTold: SummaryWait | undefined;
        /** The log has it too, for a harness that runs without a screen. */
        const tellWait = (wait: SummaryWait): void => {
            hasTold = wait;
            sessionLog.info(sessionId, SUMMARY_WAIT_NOTICES[wait]);
            logFact("summary_wait", { event: wait }, sessionId);
            source.waits?.(wait);
        };
        const charge = (bytes: number, detail: string): void => {
            if (!lease.reserve(bytes))
                throw new CaptureBudgetExceeded(detail, bytes <= lease.aloneBytes);
        };
        let newestAnswer = -1;
        /** The text of the user rows that came together last, whether the window holds them or not. */
        const latestInputBytes = (): number | undefined => {
            newestAnswer = -1;
            let bytes: number | undefined;
            for (let index = host.length - 1; index >= 0; index -= 1) {
                const found = source.userBytesAt?.(index);
                if (found === null) {
                    if (newestAnswer < 0) newestAnswer = index;
                    if (bytes !== undefined) break;
                }
                if (typeof found === "number") bytes = (bytes ?? 0) + found;
                if (bytes !== undefined && bytes > MAX_LATEST_INPUT_BYTES) break;
            }
            return bytes;
        };
        /** What `count` says. No pass ends for a count: where the pool has no room for one, it is `undefined`. */
        const unlessShort = (count: () => number | undefined): number | undefined => {
            try {
                return count();
            } catch (error) {
                if (error instanceof CaptureBudgetExceeded) return undefined;
                throw error;
            }
        };
        /** What was judged last goes out by its count alone or as a small growth, and is no shorter than what came in. */
        let grows = false;
        let hostHead: string | undefined;
        let newestId: string | undefined;
        /** The size of what stands behind the window and goes out with it, up to the context limit. */
        let restBytes = 0;
        /**
         * What `measure` says of the values between two host slots, no further than `needed`. A slot of the `window` is
         * read from its capture: a source can make a value anew at each read, and the window would then no longer be the
         * live one.
         */
        const bytesBetween = (
            start: number,
            end: number,
            window: CapturedWindow | undefined,
            measure: (value: unknown) => number,
            held: Pick<CaptureLease, "reserve" | "giveBack" | "aloneBytes">,
            needed = Number.POSITIVE_INFINITY,
        ): number | undefined => {
            const windowStart = window?.start ?? end;
            const members = window?.members ?? [];
            let bytes = members
                .slice(Math.max(0, start - windowStart), Math.max(0, end - windowStart))
                .reduce<number>((sum, value) => sum + measure(value), 0);
            for (const [from, to] of [
                [start, Math.min(end, windowStart)],
                [Math.max(start, windowStart + members.length), end],
            ] as const) {
                if (from >= to || bytes >= needed) continue;
                const outside = hostBytesBetween(source, from, to, needed - bytes, held, measure);
                if (outside === undefined) return undefined;
                bytes += outside;
            }
            return bytes;
        };
        /** The newest message with the provider's count of its request, and that count. */
        const latestCount = (): { answer: number; counted: number | undefined } => {
            if (!source.requestTokensAt) return { answer: -1, counted: undefined };
            let answer = host.length - 1;
            let counted: number | undefined;
            for (; answer >= 0; answer -= 1) {
                counted = source.requestTokensAt(answer);
                if (Number.isFinite(counted)) break;
            }
            return { answer, counted };
        };
        /**
         * The bytes of {@link sureTextBytes} between two host slots, no further than `needed`. What is read is let go of
         * at once, so nothing is charged. `undefined` where a slot cannot be read or is over what the pass may hold.
         */
        const sureBytesBetween = (
            from: number,
            to: number,
            window?: CapturedWindow,
            needed?: number,
        ): number | undefined => {
            const { remainingBytes } = lease;
            const held = {
                aloneBytes: remainingBytes,
                reserve: (bytes: number) => bytes <= remainingBytes,
                giveBack: () => undefined,
            };
            return unlessShort(() => bytesBetween(from, to, window, sureTextBytes, held, needed));
        };
        /**
         * The tokens that the provider would count for this request, where they pass `limit`: its own
         * count of the latest answered one, with the text that came since and what this pass puts in,
         * and without what it takes out. Where the two requests cannot be compared, as behind a return to
         * another branch or a start, the text of one with a history counts alone, by the measure that a wait
         * for the daemon goes by. `bytesOfRequest` is the text of what goes out up to the end of the window, and
         * `valuesOfRequest` are its values, `undefined` where the harness's own array goes out.
         * `undefined` too where the provider has already taken a longer one than `limit`.
         */
        const countPast = (
            limit: number | undefined,
            captured: CapturedWindow,
            hadFolds: boolean,
            bytesOfRequest: () => number | undefined,
            valuesOfRequest: () => readonly unknown[] | undefined,
        ): number | undefined => {
            if (limit === undefined || source.summarizes || state.nativeAuthority === true)
                return undefined;
            const { answer, counted } = latestCount();
            const known = counted !== undefined && counted <= limit ? counted : undefined;
            const tokens =
                countSince(answer, known, captured, hadFolds, bytesOfRequest) ??
                (state.hasFolded ? countSure(counted, captured, valuesOfRequest) : undefined);
            return tokens !== undefined && tokens > limit ? Math.ceil(tokens) : undefined;
        };
        /** The tokens of a request by its text alone, where they pass what the model takes. */
        const countSure = (
            counted: number | undefined,
            captured: CapturedWindow,
            valuesOfRequest: () => readonly unknown[] | undefined,
        ): number | undefined => {
            const longest = source.longestInput?.();
            // The provider has taken more than that, so it is no measure.
            if (longest === undefined || (counted ?? 0) > longest) return undefined;
            const values = valuesOfRequest();
            const bytes = (values ?? []).reduce<number>(
                (sum, value) => sum + sureTextBytes(value),
                0,
            );
            // What stands behind the window goes out with it.
            const from = values ? captured.start + captured.members.length : 0;
            const rest = sureBytesBetween(from, host.length, captured);
            if (rest === undefined) return undefined;
            const tokens = (bytes + rest) / MOST_BYTES_A_TOKEN;
            return tokens > longest ? tokens : undefined;
        };
        /**
         * The latest request ahead of the host's slot `answer`, which is the one that was counted there: those
         * behind it brought none. `newest` is the slot of its newest message, and -1 where none is known.
         */
        const requestOf = (answer: number): { newest: number } & Partial<SentRequest> => {
            const from = Math.max(0, host.length - REQUEST_LOOKBACK_SLOTS);
            if (state.requests.length === 0 || answer <= from) return { newest: -1 };
            const requests = new Map<string, SentRequest>();
            for (const request of state.requests)
                if (host.holds?.(request.newestId) !== false)
                    requests.set(request.newestId, request);
            if (requests.size > 0) {
                for (let index = answer - 1; index >= from; index -= 1) {
                    const id = host.idAt(index);
                    const request = id === undefined ? undefined : requests.get(id);
                    // An untransformed receipt still takes precedence over an older windowed one.
                    if (request) return { newest: index, ...request };
                }
            }
            return { newest: -1 };
        };
        /** The first id of the harness's own array behind a compaction. It can cost the host a walk over the session. */
        const compactedHead = (): string | undefined => {
            try {
                return source.isCompacted?.() ? host.idAt(0) : undefined;
            } catch {
                return undefined;
            }
        };
        /**
         * The tokens of a request by the provider's count of the one before it, where the two can be compared. Where
         * no record says what that one held, what this one puts in is left out unless `countsAll`. The gate asks so, and
         * it alone gets the count of a request that went out bare behind the compaction that the session begins with.
         */
        const countSince = (
            answer: number,
            counted: number | undefined,
            captured: CapturedWindow,
            hadFolds: boolean,
            bytesOfRequest: () => number | undefined,
            countsAll = false,
        ): number | undefined => {
            if (counted === undefined) return undefined;
            const { newest: known, window: sent, hostHead: sentHead } = requestOf(answer);
            // Of any other one the client knows nothing more. The harness sent its own array, or, where the session
            // had folds, what went out can have held already what the daemon puts in.
            if (!sent && hadFolds) return undefined;
            // Behind a compaction the answer can be to a longer request from before it, or to one that left no record. A
            // record that does not stand right ahead of the answer can be of another request than the counted one.
            const isBareSince = () =>
                countsAll &&
                known === answer - 1 &&
                sentHead !== undefined &&
                sentHead === compactedHead();
            if (!sent && source.isCompacted?.() && !isBareSince()) return undefined;
            const newest = sent ? known : answer - 1;
            const window = captured.members;
            const since = unlessShort(() =>
                bytesBetween(newest + 1, host.length, captured, textBytes, lease),
            );
            const inTokens = (bytes: number): number => bytes / BYTE_BUDGET_BYTES_PER_TOKEN;
            if (since === undefined) return undefined;
            const windowEnd = sent
                ? window.findIndex((message) => source.idOf(message) === sent.endId)
                : -1;
            if (sent && windowEnd < 0) return undefined;
            const before = sent
                ? sent.bytes + textBytesOf(window.slice(windowEnd + 1))
                : textBytesOf(window);
            const bytes = bytesOfRequest();
            if (bytes === undefined) return undefined;
            const grown = bytes - before;
            // Without `sent` what is put in can stand in the counted request already.
            return counted + inTokens(since + (sent || countsAll ? grown : Math.min(grown, 0)));
        };
        /**
         * The tokens of a candidate for the gate. What it puts in and what another plugin put beside the window count
         * whole where the request before can have held them already, so those are rather too many than too few.
         */
        const countOf = ({ window, hadFolds, textBytes }: JudgedText): number | undefined => {
            if (source.summarizes) return undefined;
            const { answer, counted } = latestCount();
            const bytes = (): number => textBytes() + (source.besideBytes?.() ?? 0);
            const tokens = countSince(answer, counted, window, hadFolds, bytes, true);
            return tokens === undefined ? undefined : Math.ceil(tokens);
        };
        /** The texts of the messages that the daemon put ahead of the harness's own. */
        const textsAhead = (values: readonly unknown[]): string[] =>
            values.slice(0, MESSAGES_AHEAD).flatMap((value) => source.textAhead?.(value) ?? []);
        /** Judges whether a candidate may go out in the place of what came in, and keeps what the pass says of that. */
        const judge = (
            candidateLengths: readonly number[],
            incomingLengths: readonly number[],
            maxTokens: number | undefined,
            servedBefore: (needed: number) => number | undefined,
            text: JudgedText,
        ): InvocationValidation => {
            // A note is acknowledged once it is published, so a pass that carries one takes no
            // chance on its answer by a small growth. What fits by its count or its charge goes out with it.
            const mayGrow =
                !state.growthHold && !source.summarizes && deliveries.attempted.size === 0;
            const lengths = [
                [...candidateLengths, restBytes],
                [...incomingLengths, restBytes],
            ] as const;
            const byCharge = {
                maxTokens,
                headroomPermille: INVOCATION_HEADROOM_PERMILLE,
                profile: source.invocationProfile,
            };
            const invocation = validateInvocation(
                ...lengths,
                {
                    ...byCharge,
                    ...(mayGrow ? { latestInputBytes } : {}),
                    // While additions are held back, the count alone lets nothing in.
                    countedTokens: () => {
                        const counted = countOf(text);
                        const isLetIn = counted !== undefined && counted <= (maxTokens ?? 0);
                        return state.growthHold && isLetIn ? undefined : counted;
                    },
                },
                servedBefore,
            );
            admission = admissionOf(invocation);
            overLimit = invocation.ok
                ? undefined
                : {
                      tokens: invocation.countedTokens ?? invocation.candidate.chargedTokens,
                      usable: invocation.limit,
                      // The charge with its headroom decides for good where no request is ever counted, and during a hold.
                      isAloneOver:
                          chargeInvocation(
                              textsAhead(text.values).map((ahead) => Buffer.byteLength(ahead)),
                              {
                                  headroomPermille:
                                      source.requestTokensAt && !state.growthHold
                                          ? 0
                                          : INVOCATION_HEADROOM_PERMILLE,
                                  profile: source.invocationProfile,
                              },
                          ).chargedTokens > invocation.limit,
                  };
            // A fold that makes the request shorter goes out by the charge as well, so it is no growth.
            const isByCount =
                admission.branch === "fits" &&
                !validateInvocation(...lengths, byCharge, servedBefore).ok;
            grows = admission.branch === "small_growth" || isByCount;
            if (isByCount)
                for (newestAnswer = host.length - 1; newestAnswer >= 0; newestAnswer -= 1)
                    if (source.userBytesAt?.(newestAnswer) === null) break;
            // Read ahead of the publication, which can write into the host's own array, and only
            // where `noteServed` asks: the first id can be a walk over the whole session.
            newestId = grows && newestAnswer >= 0 ? host.idAt(newestAnswer) : undefined;
            hostHead =
                grows || (state.growthHold && admission.branch === "fits")
                    ? host.idAt(0)
                    : undefined;
            return invocation;
        };
        /**
         * Records what has just gone out behind `boundary`. A candidate that was not published says
         * nothing, and neither does a summary call, whose compaction can still fail, or a turn that the user stopped.
         */
        const noteServed = (
            invocation: InvocationValidation,
            boundary: TransformBoundary | null | undefined,
        ): void => {
            if (!invocation.ok || source.summarizes || source.turn?.aborted) return;
            const front = { boundary, hostHead };
            state.grown = grows ? { front, newestId } : undefined;
            const hold = state.growthHold;
            if (hold && invocation.reason === "fits" && isOtherFront(hold, front)) {
                state.growthHold = undefined;
                sessionLog.info(
                    sessionId,
                    "additions over the limit are allowed again: a request fitted behind another fold or compaction",
                );
            }
        };
        let sentMembers: readonly unknown[] = [];
        /** What the last output stood for where it went out again, as the record of a request has it. */
        let servedAs: SentRequest["window"];
        let failOpenSource:
            | {
                  previous: RetainedOutput;
                  captured: CapturedHistory;
                  boundaryIndex: number;
                  end: number;
                  recheck: (phase: string) => void;
                  servedBeforeWindow: (needed: number) => number | undefined;
                  /** The trusted limit the main publication's invocation gate reads. */
                  contextLimit: number | undefined;
                  /** Whether the session had a fold ahead of the daemon's answer. */
                  hadFolds: boolean;
                  /** Leading applied values the fallback serves; the rest come from the capture. */
                  prefix: number;
                  /** The pass's measured lengths of `captured.members`. */
                  inputLengths?: readonly number[];
              }
            | undefined;
        /** The root of this pass's route, as soon as it is known. */
        let routeRoot = options.projectRoot;
        const personNow = (): string | undefined =>
            options.moduleClient.personOf?.(sessionId, routeRoot ?? "")?.name;
        /**
         * What this session was served last, for the person whom its route names by now. A route can be opened anew under
         * another name while the plugin runs, and one person's summaries and memory go to no other.
         */
        const lastOutput = (): RetainedOutput | undefined => {
            const last = retainedOutputs.peek(sessionId);
            return last?.person === personNow() ? last : undefined;
        };
        /**
         * Without native compaction a raw fail-open can overflow the provider window, so a failed
         * pass declared at the retained basis republishes the applied output followed by the window
         * messages after the acknowledged prefix. Messages are appended whole, so a tool part keeps
         * its call and result together. No basis is promoted; any doubt serves the input unchanged.
         * The project's memory of that time stays out of it with `isWithoutMemory`, and where the Kernel's list names its
         * project since the output was prepared, or cannot tell. A memory that the list names goes alone, with each row
         * that holds its id. Without that memory it is judged as it
         * goes out, so the growth that the session keeps is the request's.
         */
        const serveLastApplied = (isWithoutMemory = false): boolean => {
            const failOpen = failOpenSource;
            const applied = failOpen?.previous.applied;
            if (!failOpen || !applied || source.failOpen === false) return false;
            // The harness keeps what comes of its summary call. Any other request gets it only while nothing better fits.
            if (applied.isWithoutHistory && (source.summarizes || !isStillTooLong())) return false;
            try {
                if (lastOutput() !== failOpen.previous) return false;
                const { members } = failOpen.captured;
                const { prefix } = failOpen;
                const from = failOpen.previous.rawCount - (applied.values.length - prefix);
                const served = [...applied.values.slice(0, prefix), ...members.slice(from)];
                const lengths = applied.lengths.slice(0, prefix);
                const list = applied.takenBack;
                // No list, another list than the one of that time, and a block of which the answer named nothing tell
                // nothing. The file is read here, behind the look at what was captured.
                let rows = "";
                const taken = (): LastMemory | undefined => {
                    const since = list && options.moduleClient.takenBack?.(list.length);
                    if (!since || since.made !== list.made) return "unread";
                    const [m0] = textsAhead(served.slice(0, prefix));
                    if (m0 === undefined) return since.since.length === 0 ? undefined : "unread";
                    // The list vouches for a block where its answer named the project and nothing was appended since.
                    const isAsThen = list.project !== undefined && since.since.length === 0;
                    // A mask can have taken the block's closing tag: no row of what is left can be told from another.
                    if (!endsInMemory(m0))
                        return isAsThen || !m0.includes("<project-memory>\n")
                            ? undefined
                            : "unread";
                    if (isAsThen) return undefined;
                    if (list.project === undefined) return "unread";
                    if (since.since.includes(list.project)) return "named";
                    const block = m0.slice(withoutMemoryBlock(m0)?.length ?? 0);
                    const less = withoutMemoryRows(block, list.rows, new Set(since.since));
                    // A block with other rows than the answer named tells nothing of them.
                    if (less === undefined) return "unread";
                    rows = less;
                    return rows === block ? undefined : rows ? "less" : "named";
                };
                // The list is judged by the output's text, which is read only behind the look at what was captured.
                let cut: LastMemory | undefined;
                const isCutNow = (): boolean => {
                    cut = isWithoutMemory ? "ruled" : taken();
                    return cut === undefined || cutMemory(source, served, lengths, rows);
                };
                const gated = failOpen.contextLimit !== undefined;
                if (
                    !lease.reserve(
                        served.length * CANDIDATE_SLOT_BYTES +
                            (gated ? members.length * LENGTH_SLOT_BYTES : 0),
                    )
                )
                    return false;
                // The fallback is a candidate too: it may not grow past the limit the pass would refuse.
                let judged: InvocationValidation | undefined;
                if (gated) {
                    // The count reads the messages plainly, as ahead of the normal path's verdict.
                    failOpen.recheck("fail-open-count");
                    if (!capturedMessagesUnchanged(applied.values, applied.capture, prefix))
                        return false;
                    if (!isCutNow()) return false;
                    const incoming =
                        failOpen.inputLengths ??
                        measureInputLengths(
                            members,
                            failOpen.previous,
                            failOpen.captured.verified?.count ?? 0,
                        );
                    const invocation = judge(
                        [...lengths, ...incoming.slice(from)],
                        incoming,
                        failOpen.contextLimit,
                        failOpen.servedBeforeWindow,
                        {
                            values: served,
                            textBytes: () => textBytesOf(served),
                            window: { start: failOpen.boundaryIndex, members },
                            hadFolds: failOpen.hadFolds,
                        },
                    );
                    judged = invocation;
                    if (!invocation.ok) {
                        sessionLog.debug(
                            sessionId,
                            `rust transform fail-open declined: invocation_budget (${declineDetail(invocation, state)})`,
                        );
                        return false;
                    }
                }
                // Final synchronous guards, after the last read of host values: the served prefix
                // must match its capture; the kept terminal is the host's object, which it may have
                // grown in place.
                failOpen.recheck("fail-open");
                if (!capturedMessagesUnchanged(applied.values, applied.capture, prefix)) {
                    retainedOutputs.dropApplied(sessionId, failOpen.previous);
                    return false;
                }
                if (!gated && !isCutNow()) return false;
                const { boundaryIndex, end } = failOpen;
                if (source.publicationRejection(served.length + host.length - end) !== null)
                    return false;
                const failure = source.publish(served, members, boundaryIndex, end);
                if (failure) {
                    sessionLog.warn(
                        sessionId,
                        `rust transform fail-open publication failed: ${failure.detail}`,
                    );
                    return false;
                }
                if (judged) noteServed(judged, applied.boundary);
                const endId = source.requestTokensAt ? source.idOf(members.at(-1)) : undefined;
                if (endId !== undefined) servedAs = { endId, bytes: textBytesOf(served) };
                // A form that held no block lost none to the list, whatever that tells.
                const hadBlock = textsAhead(applied.values.slice(0, prefix)).some(endsInMemory);
                lastMemory = cut === "ruled" ? cut : hadBlock ? (cut ?? "kept") : undefined;
                return true;
            } catch (error) {
                sessionLog.debug(sessionId, "rust transform fail-open reuse declined:", error);
                return false;
            }
        };
        /**
         * Waits for the end of the session's run: `late` where it has not come by `until` or the turn is
         * over, `unknown` as soon as the daemon does not say whether the run is alive. It looks by a call
         * that begins no pass, since a pass reads the whole window.
         */
        const runEnds = async (until: number): Promise<"ended" | "late" | "unknown"> => {
            const wait = inTime(until);
            try {
                for (;;) {
                    const left = Math.ceil(until - performance.now());
                    if (left <= 0 || wait.aborted) return "late";
                    const status = await options.moduleClient.call({
                        sessionId,
                        projectRoot: state.routeRoot ?? "",
                        method: "session.status",
                        body: { method: "session.status", session_id: sessionId },
                        signal: wait,
                        timeoutMs: left,
                    });
                    const isAlive = isSummaryRunAlive(status);
                    if (isAlive === undefined) return "unknown";
                    if (!isAlive) return "ended";
                    await pause(summaryWait.everyMs, wait);
                }
            } catch (error) {
                if (wait.aborted) return "late";
                sessionLog.debug(sessionId, "the summary that is waited for:", error);
                return "unknown";
            }
        };
        /**
         * Whether the harness's own array is longer than the model takes, as far as its text can say that. A wrong yes lets
         * the user wait for a request that fits, so the text counts at more bytes a token than text has, and the system
         * prompt and the tools do not count. They do where the provider has counted the request before this one: then only
         * the text is counted that the array has and that request had not. Every charge of the pass is given back, unless its
         * window is `held` and can still go out.
         */
        const isTooLongForSure = (held: CapturedWindow | undefined): boolean => {
            const longest = source.longestInput?.();
            if (longest === undefined) return false;
            const { answer, counted = 0 } = latestCount();
            if (counted > longest) return false;
            if (!held) lease.refund();
            const needed = longest * MOST_BYTES_A_TOKEN;
            const whole = sureBytesBetween(0, host.length, held, needed);
            if (whole === undefined || whole >= needed) return whole !== undefined;
            const { newest, window: sent } = requestOf(answer);
            const putAhead = rerun?.ahead?.putAhead;
            if (!sent && putAhead !== undefined) {
                // The request before this one was the harness's own array, or that with what the daemon puts ahead.
                const since = sureBytesBetween(answer, host.length, held) ?? 0;
                const own = counted - putAhead / BYTE_BUDGET_BYTES_PER_TOKEN;
                return own + since / MOST_BYTES_A_TOKEN > longest;
            }
            const retained = retainedOutputs.peek(sessionId);
            if (!sent || !retained?.applied || retained.sentAs !== sent) return false;
            const { values, capture } = retained.applied;
            if (!capturedMessagesUnchanged(values, capture)) return false;
            const windowEnd = scanHostIds(host, (id) => id === sent.endId);
            if (windowEnd < 0 || newest < windowEnd || newest >= answer) return false;
            const behind = sureBytesBetween(windowEnd + 1, newest + 1, held);
            if (behind === undefined) return false;
            const own = new Set<string>();
            scanHostIds(host, (id) => {
                own.add(id);
                return false;
            });
            const isOwn = (value: unknown): boolean => own.has(source.idOf(value) ?? "");
            const kept = values
                .filter(isOwn)
                .reduce<number>((sum, value) => sum + sureTextBytes(value), 0);
            const added = textBytesOf(values.filter((value) => !isOwn(value)));
            const tokens =
                counted +
                (whole - behind - kept) / MOST_BYTES_A_TOKEN -
                added / BYTE_BUDGET_BYTES_PER_TOKEN;
            return tokens > longest;
        };
        /** The same where the pass has failed, maybe by the very messages that are read here, or may still. */
        const looksTooLong = (held?: CapturedWindow): boolean => {
            try {
                return isTooLongForSure(held);
            } catch (error) {
                sessionLog.debug(sessionId, "the length of the request is not known:", error);
                return false;
            }
        };
        /** Whether Eidnara folds the session. It measures no window of one that it leaves to the harness. */
        const isFolding = (): boolean =>
            source.measure?.() !== undefined && !source.sessionFlags?.().is_subagent;
        /** Whether `state.tooLong` holds for this request. Where it does not, it is let go of and the array is judged anew. */
        const isStillTooLong = (): boolean => {
            const { tooLong } = state;
            if (!tooLong) return false;
            const longest = source.longestInput?.() ?? 0;
            const model = source.askedModel?.() ?? tooLong.model;
            const holds = longest <= (tooLong.longest ?? 0) && model === tooLong.model;
            if (!holds) state.tooLong = undefined;
            return holds;
        };
        /**
         * Whether an answer without the history goes out as it is. What went out last goes first, unless the model has
         * refused that, and then the harness's own array where it is not too long. The pass that has the answer decides it, so
         * that none is made twice.
         */
        const goesWithoutHistory = (
            window: CapturedWindow,
            recheck: (phase: string) => void,
        ): boolean => {
            // The harness keeps what comes of its summary call. It makes room by itself where it has no `isRefused`, and in a
            // session that Eidnara does not fold.
            if (source.summarizes || !source.isRefused || !isFolding()) return false;
            // A wait is over with the answer.
            isLate = true;
            if (isStillTooLong()) return true;
            // What went out last can be the very request that the model refused. It is over the limit too where the count
            // of an answer with a fold is.
            if (!source.isRefused() && !rerun?.ahead?.from) {
                hasServedLast = serveLastApplied();
                if (hasServedLast) return false;
                if (!isKnownTooLong) {
                    recheck("without-history");
                    if (!looksTooLong(window)) return false;
                }
            }
            sessionLog.warn(
                sessionId,
                "the model gets no history: no scan could read it, and the whole conversation is too long",
            );
            return true;
        };
        /** Whether the harness's own array lacks a summary that the session is known to have. */
        const lacksSummary = (hasSummary: boolean): boolean =>
            hasSummary &&
            state.nativeAuthority !== true &&
            isFolding() &&
            // The row of a compaction can hold the history itself.
            !source.isCompacted?.();
        const scan = (stop: (id: string, index: number) => boolean): number => {
            const index = scanHostIds(host, stop);
            timings.scannedItems += host.length - Math.max(index, 0);
            return index;
        };
        /**
         * Walks `transform.boundary` newest first to an anchor the host holds; an empty
         * page sends `null`. Budget (from the pass start, so a rerun gets what is left; from the walk's
         * own where it only asks for a first start), timeout, a
         * malformed or repeated page, or a daemon without the method declines, never `null`. The daemon's
         * refusal of the session is thrown as it came.
         */
        const discover = async (
            projectRoot: string,
        ): Promise<{ boundary: TransformBoundary | null; index: number }> => {
            const waitsLonger = state.passCount === 1 || state.unanswered !== false;
            const deadline = rerun?.absent
                ? // A daemon that needs longer than a look has would never answer one that waits for it.
                  passStartedAt + TRANSFORM_SEND_TIMEOUT_MS
                : options.moduleClient.awaitsFirstStart?.()
                  ? // Also behind a slow step: with no time left the walk would place no call.
                    performance.now() + FIRST_START_BUDGET_MS
                  : passStartedAt + (waitsLonger ? FIRST_DISCOVERY_BUDGET_MS : DISCOVERY_BUDGET_MS);
            let filter: Uint32Array | undefined;
            let before: number | undefined;
            for (;;) {
                assertCurrentPass();
                const remainingMs = Math.floor(deadline - performance.now());
                if (remainingMs <= 0) {
                    const late = new PassDeclined(sessionId, "discovery_declined", "time budget");
                    late.met = before === undefined ? "unasked" : "absent";
                    throw late;
                }
                let reply: unknown;
                try {
                    reply = await options.moduleClient.call({
                        sessionId,
                        projectRoot,
                        method: "transform.boundary",
                        body: {
                            method: "transform.boundary",
                            session_id: sessionId,
                            ...(before === undefined ? {} : { before_sequence: before }),
                        },
                        signal,
                        timeoutMs: remainingMs,
                    });
                } catch (error) {
                    assertCurrentPass(error);
                    // The daemon refuses the session to this route, so the pass ends as one that it refuses.
                    if (isHostCallError(error) && error.code === "session_unresolved") throw error;
                    const failed = new PassDeclined(
                        sessionId,
                        "discovery_declined",
                        String(error),
                        "warn",
                    );
                    failed.met = metOf(error);
                    throw failed;
                }
                assertCurrentPass();
                const page = parseAnchorPage(reply, before);
                if (!page)
                    throw new PassDeclined(sessionId, "discovery_declined", "malformed page");
                if (before === undefined) host.listed?.(page);
                const last = page.at(-1);
                if (!last) return { boundary: null, index: 0 };
                state.hasFolded = true;
                // Both paths declare the held anchor latest in the host, the newest by sequence
                // when two share a mid. Host order follows segment sequence (D16: writers append
                // or truncate a suffix), so that is the newest held anchor; if a host breaks the
                // order, the daemon re-validates the declared anchor (D10) and reverts to it.
                if (!filter) {
                    // D17: one backward id scan against the first page stops at the first hit.
                    const anchors = new Map<string, TransformBoundary>();
                    for (const anchor of page)
                        if (!anchors.has(anchor.mid) && host.holds?.(anchor.mid) !== false)
                            anchors.set(anchor.mid, anchor);
                    let hit: TransformBoundary | undefined;
                    const index =
                        anchors.size === 0
                            ? -1
                            : scan((id) => {
                                  hit = anchors.get(id);
                                  return hit !== undefined;
                              });
                    // `hit` is set by the last callback, so it is defined only when the scan stopped on one.
                    if (hit) return { boundary: hit, index };
                    before = last.sequence;
                    if (host.holds) continue;
                    // The whole host holds none of this page; later pages probe the filter.
                    timings.scannedItems += host.length;
                    filter = hostIdFilter(host, (bytes) => lease.reserve(bytes));
                    if (!filter)
                        throw new CaptureBudgetExceeded(
                            "membership filter",
                            host.length * HOST_ID_BYTES <= lease.aloneBytes,
                        );
                    continue;
                }
                const wanted = new Set<string>();
                for (const anchor of page)
                    if (filterMayHold(filter, anchor.mid)) wanted.add(anchor.mid);
                const found = new Map<string, number>();
                if (wanted.size > 0)
                    scan((id, index) => {
                        if (wanted.has(id) && !found.has(id)) found.set(id, index);
                        return found.size === wanted.size;
                    });
                let held: { boundary: TransformBoundary; index: number } | undefined;
                for (const anchor of page) {
                    const index = found.get(anchor.mid);
                    if (index !== undefined && index > (held?.index ?? -1))
                        held = { boundary: anchor, index };
                }
                if (held) return held;
                before = last.sequence;
            }
        };
        /** Where the window of what was served last begins, and `undefined` where the host does not hold it. */
        const lastServedAt = ():
            | { boundary: TransformBoundary | null; index: number }
            | undefined => {
            // A harness that keeps its own array on a failed pass gets nothing from the search.
            if (source.failOpen === false) return undefined;
            const last = lastOutput();
            if (!last?.applied || last.disowned) return undefined;
            const boundary = last.basis;
            if (boundary && host.holds?.(boundary.mid) === false) return undefined;
            const index = boundary === null ? 0 : scan((id) => id === boundary.mid);
            return index < 0 ? undefined : { boundary, index };
        };
        /** The window begins at the first message, and the host is all that this pass has to go by. */
        let startsAtFirst = false;
        /** What the daemon answered in the place of an output, where the pass goes on to look at what was served last. */
        let ended = rerun?.ended;
        try {
            assertCurrentPass();
            // The next prompt waits until a stopped pass has given up its place, so no step of one that
            // has waited goes on behind the stop. This one holds nothing that is charged.
            const directory =
                (isLate && deliveries.directory) || (await withinWait(source.preflight()));
            deliveries.directory = directory;
            assertCurrentPass();
            routeRoot ??= directory;
            // An unknown boundary, or one the scan cannot find, needs a discovery walk.
            const known = asksWhole(state.unanswered) ? null : state.boundary;
            let boundary = known ?? null;
            let boundaryIndex = !known
                ? 0
                : host.holds?.(known.mid) === false
                  ? -1
                  : scan((id) => id === known.mid);
            if (ended) {
                const last = lastServedAt();
                if (!last) throw ended.error;
                ({ boundary, index: boundaryIndex } = last);
            } else if (known === undefined || boundaryIndex < 0) {
                const charged = lease.chargedBytes;
                try {
                    const discovered = await discover(options.projectRoot ?? directory);
                    boundary = discovered.boundary;
                    boundaryIndex = discovered.index;
                } catch (error) {
                    const isDeclined =
                        error instanceof PassDeclined && error.reason === "discovery_declined";
                    // What was served last can go out again from where it began, so the pass goes on to the
                    // capture that shows whether it still fits, and ends behind it. `discover` throws one error of the
                    // daemon as it is, its refusal of the session.
                    const last = isDeclined || isHostCallError(error) ? lastServedAt() : undefined;
                    if (!last) throw error;
                    ended = { error };
                    ({ boundary, index: boundaryIndex } = last);
                }
                // The filter of the host's ids is gone with the walk.
                lease.giveBack(lease.chargedBytes - charged);
            }
            startsAtFirst = boundary === null;
            // A decline serves the whole host array, so the slots before the window weigh with it.
            const servedBeforeWindow = (needed: number): number | undefined =>
                unlessShort(() => hostBytesBetween(source, 0, boundaryIndex, needed, lease));
            // A rerun goes to the end of the host: the daemon takes no message for gone that can stand
            // behind the window, and asks for the whole where it would have to.
            const flags = source.sessionFlags?.();
            const hostLength = host.length;
            const previous = lastOutput() && retainedOutputs.get(sessionId);
            // The pass goes out over a route of this name alone, and its output is kept as this person's. A name that is
            // asked for behind the answer can be another's: a second lane of the session can open the route anew while this
            // one waits, and the answer still comes over the old route.
            const person = personNow();
            const isAtBasis = previous !== undefined && sameBoundary(previous.basis, boundary);
            const isWhole =
                rerun?.toEnd || state.nativeAuthority === true || flags?.is_subagent === true;
            let reused =
                isWhole || rerun?.measuresAnew || !isAtBasis ? undefined : previous.measured;
            if (reused && boundaryIndex + reused.count >= hostLength) reused = undefined;
            const extent: ReturnType<typeof windowEnd> = isWhole
                ? { end: hostLength }
                : windowEnd(source, boundaryIndex, boundary !== null, reused);
            const { end } = extent;
            let { measured } = extent;
            const behindWindow = (from: number, needed: number): number => {
                const bytes = hostBytesBetween(source, from, hostLength, needed, lease);
                if (bytes === undefined)
                    throw new PassDeclined(
                        sessionId,
                        "unsupported_source",
                        "a slot behind the window cannot be read",
                    );
                return bytes;
            };
            const restBeside = (limit: number): number =>
                behindWindow(end, limit * BYTE_BUDGET_BYTES_PER_TOKEN) +
                (source.besideBytes?.() ?? 0);
            // The pass inputs come from the newest messages, wherever the window ends.
            behindWindow(Math.max(end, hostLength - NEWEST_SLOTS), 1);
            // The window is copied, inspected, and taped in one synchronous section.
            const prefixGuardStartedAt = performance.now();
            // The copy holds one slot reference per tail message, charged like a served or candidate array.
            charge((end - boundaryIndex) * CANDIDATE_SLOT_BYTES, "window slots");
            const window = source.readWindow(boundaryIndex, end);
            if (!window)
                throw new PassDeclined(sessionId, "unsupported_source", "window slot accessor");
            // Discovery fixed `boundaryIndex` before an await, so the host may have moved the anchor.
            const head = source.idOf(window[0]);
            if (boundary && head !== boundary.mid)
                throw new PassDeclined(sessionId, "source_changed", "boundary moved");
            // A full fallback inspection walks a superset of the partial one, so it pays only the difference.
            let inspectedBytes = 0;
            const inspect = (skip: number): number[] => {
                const inspection = inspectReferenceableMessages(
                    window,
                    lease.aloneBytes + inspectedBytes,
                    skip,
                );
                if (!inspection.ok) {
                    throw new PassDeclined(
                        sessionId,
                        "unsupported_source",
                        rejectionText(inspection.rejection),
                        inspection.rejection.reason === "prototype_accessor" ? "warn" : "debug",
                    );
                }
                charge(
                    inspection.estimatedBytes - inspectedBytes,
                    `capture charge=${inspection.estimatedBytes}`,
                );
                inspectedBytes = inspection.estimatedBytes;
                return inspection.messageWireBytes;
            };
            /**
             * A window declared at the retained basis checks its history before the former terminal
             * against the digest instead of re-taping it; the former terminal, which the host may still
             * edit in place, is taped again. Any prefix change falls back to a full capture.
             */
            const prefix = isAtBasis ? previous.rawHistory : undefined;
            let verified: CapturedHistory | undefined;
            let messageWireBytes: number[] = [];
            // What the window charges by now, where it is more than the pass may reserve.
            let outgrown: CaptureBudgetExceeded | undefined;
            if (previous && prefix) {
                try {
                    messageWireBytes = inspect(prefix.count);
                    verified = captureHistory(window, lease, prefix, { tapePrefix: true });
                } catch (error) {
                    if (!reused || !(error instanceof CaptureBudgetExceeded)) throw error;
                    outgrown = error;
                }
                for (let index = 0; verified && index < prefix.count; index += 1)
                    messageWireBytes[index] = previous.wireBytes[index] ?? 0;
            }
            // The known size is of the messages as the last published pass had them. The digest proves each but
            // the last of its window, which `isAppendOnlyExtension` compares.
            const isProven =
                verified !== undefined &&
                previous !== undefined &&
                reused !== undefined &&
                (reused.count < previous.rawCount || isAppendOnlyExtension(previous, verified));
            if (reused && !isProven) {
                // Ahead of the full capture: messages that have grown can be more than the pass may reserve, up to
                // an end that was found by what they were.
                const anew = windowEnd(source, boundaryIndex, boundary !== null, undefined);
                if (anew.end !== end) {
                    // As behind `boundary_unknown`, the rerun pays for its own capture alone.
                    lease.refund();
                    return execute(sessionId, source, lease, {
                        ...rerun,
                        ...(ended ? { ended } : {}),
                        deliveries,
                        timings,
                        startedAt: passStartedAt,
                        measuresAnew: true,
                    });
                }
                measured = anew.measured;
            }
            if (outgrown) throw outgrown;
            if (!verified) messageWireBytes = inspect(0);
            const captured = verified ?? captureHistory(window, lease);
            inputCount = messageWireBytes.length;
            // Later reads use the captured window; the live array is only rechecked against it.
            const messages = captured.members;
            sentMembers = messages;
            const ids = new Set<unknown>();
            for (const message of messages) {
                const id = source.idOf(message);
                if (id !== undefined && ids.has(id))
                    throw new PassDeclined(sessionId, "unsupported_source", `duplicate id ${id}`);
                ids.add(id);
            }
            logStage(
                sessionId,
                "prefixGuard",
                prefixGuardStartedAt,
                timings,
                `phase=capture boundary_index=${boundaryIndex} verified=${verified?.verified?.count ?? 0} taped=${captured.verifiedTaped === true}`,
            );
            const recheckCapture = (phase: string): void => {
                assertCurrentPass();
                const startedAt = performance.now();
                const live = source.liveWindow(boundaryIndex, end, hostLength);
                const unchanged = live !== undefined && capturedMessagesUnchanged(live, captured);
                logStage(sessionId, "prefixGuard", startedAt, timings, `phase=${phase}`);
                if (!unchanged) throw new PassDeclined(sessionId, "source_changed", phase);
            };
            // The trusted limit is resolved before the first decline a failed pass can fail open from.
            const reportedContextLimit = source.contextLimit(messages, end);
            // What goes out behind the window counts for the gate, and past the limit it counts no more.
            if (reportedContextLimit !== undefined) restBytes = restBeside(reportedContextLimit);
            // Tapes are never rebased: a verified prefix was declared at the retained basis anchor.
            // A disowned record, which every rerun reads, never fails open.
            const servedPrefix =
                previous && verified && !previous.disowned
                    ? failOpenPrefix(source, previous, captured)
                    : undefined;
            if (previous && servedPrefix !== undefined)
                failOpenSource = {
                    previous,
                    captured,
                    boundaryIndex,
                    end,
                    recheck: recheckCapture,
                    servedBeforeWindow,
                    contextLimit: reportedContextLimit,
                    hadFolds: state.hasFolded === true || boundary !== null,
                    prefix: servedPrefix,
                };
            if (ended) throw ended.error;
            // The wire charge derives from the capture, so byte pressure declines before the next await.
            let wireBytes = 0;
            for (let index = 0; index < messageWireBytes.length; index += 1)
                wireBytes += WIRE_PROJECTION_FACTOR * (messageWireBytes[index] ?? 0);
            charge(wireBytes, "wire projection");
            const prepareStartedAt = performance.now();
            // One request has one set of inputs, however often the daemon is asked for it.
            const preparation =
                rerun?.ahead?.preparation ??
                (await withinWait(source.prepare(messages, assertCurrentPass, end)));
            logStage(sessionId, "prepare", prepareStartedAt, timings);
            recheckCapture("wire-build");
            const projectRoot = options.projectRoot ?? directory;
            state.routeRoot = projectRoot;
            deliveries.projectRoot = projectRoot;
            const wireBuildStartedAt = performance.now();
            timings.wireMessages = messages.length;
            charge(messages.length * LENGTH_SLOT_BYTES, "input lengths");
            const inputLengths = measureInputLengths(
                messages,
                previous,
                captured.verified?.count ?? 0,
            );
            // The fail-open fallback reads the same capture, so it reuses these lengths.
            if (failOpenSource) failOpenSource.inputLengths = inputLengths;
            // The retained output stays reusable only while the record that applied it survives.
            let previousApplied = previous?.applied;
            if (
                previous &&
                previousApplied &&
                !capturedMessagesUnchanged(previousApplied.values, previousApplied.capture)
            ) {
                // A kept terminal the host grew in place leaves the fail-open prefix servable.
                const served = failOpenSource?.prefix ?? previousApplied.values.length;
                if (
                    served === previousApplied.values.length ||
                    !capturedMessagesUnchanged(
                        previousApplied.values,
                        previousApplied.capture,
                        served,
                    )
                )
                    retainedOutputs.dropApplied(sessionId, previous);
                previousApplied = undefined;
            }
            const baseRevision = nextBaseRevision();
            const limit = hardLimitOf(preparation.fields) ?? reportedContextLimit;
            const prepared = flags ? { ...preparation.fields, ...flags } : preparation.fields;
            const fields = rerun?.ahead ? withUsage(prepared, rerun.ahead.tokens, limit) : prepared;
            const budget = fields.history_budget_tokens;
            historyBudgetTokens = typeof budget === "number" ? budget : undefined;
            const body = buildTransformRequest(
                {
                    sessionId,
                    boundary,
                    baseRevision,
                    previousOutputRevision: previousApplied?.revision,
                    serializerProfile: source.serializerProfile,
                    nativeMessages: messages,
                    suffixFollows: end < hostLength,
                },
                fields,
            );
            logStage(sessionId, "wireBuild", wireBuildStartedAt, timings);
            type TransformSeriesRestart = {
                reason: "attempt_mismatch" | "reconnect";
                pages: number;
                atPage: number;
            };
            type TransformSeriesResult =
                | { response: Record<string, unknown> }
                | { restart: TransformSeriesRestart };
            /** Each series freezes its pages from revalidated source values. */
            const sendTransformSeries = async (
                payload: Record<string, unknown>,
                detail: string,
            ): Promise<TransformSeriesResult> => {
                const serializeStartedAt = performance.now();
                const series = buildPagedModuleTransformPayloads(
                    payload,
                    options.unpagedTransformMaxBytes,
                );
                logStage(sessionId, "serialize", serializeStartedAt, timings);
                const paged = series.some(
                    (entry) => typeof entry.page.transform_page_id === "string",
                );
                let response: Record<string, unknown> | undefined;
                for (const [index, { page, bytes }] of series.entries()) {
                    const restart = (
                        reason: TransformSeriesRestart["reason"],
                    ): TransformSeriesResult => ({
                        restart: { reason, pages: series.length, atPage: index },
                    });
                    // A `session.deleted` that landed during preflight or an earlier page has already queued the daemon-side delete; sending now would recreate the session's durable state.
                    // Page bodies are frozen text, so a source walk here cannot change what is sent; the recheck before publication covers the series.
                    assertCurrentPass();
                    const transportStartedAt = performance.now();
                    let moduleResponse: unknown;
                    try {
                        moduleResponse = await options.moduleClient.call({
                            sessionId,
                            projectRoot,
                            method: "transform",
                            body: page,
                            signal,
                            generationSensitive: paged && index > 0,
                            expectedPerson: { name: person },
                        });
                    } catch (error) {
                        if (paged && isTransformPageAttemptMismatch(error))
                            return restart("attempt_mismatch");
                        throw error;
                    }
                    if (isModuleTransportGenerationChangedResult(moduleResponse))
                        return restart("reconnect");
                    if (paged && isTransformPageAttemptMismatch(moduleResponse))
                        return restart("attempt_mismatch");
                    response = responseValue(moduleResponse);
                    for (const id of noteDeliveryPassIds(response)) deliveries.attempted.add(id);
                    timings.transportBytes += bytes;
                    timings.transportPages += 1;
                    logStage(
                        sessionId,
                        "transport",
                        transportStartedAt,
                        timings,
                        `page=${index + 1}/${series.length}${detail}`,
                    );
                }
                if (!response) throw new Error("rust module returned no transform response");
                // session_busy: the daemon's session lane already holds an active and a waiting pass for this session.
                // An unrecognized status is declined the same way (Section 7.10.1 of the wire protocol).
                // boundary_unknown: the declared anchor names no segment; the pass rediscovers once.
                const busy = response.status === "session_busy";
                if (
                    busy ||
                    (response.status !== undefined &&
                        response.status !== "ok" &&
                        response.status !== "boundary_unknown")
                ) {
                    const refused = new PassDeclined(
                        sessionId,
                        busy ? "daemon_session_busy" : "daemon_status_unrecognized",
                    );
                    if (busy) refused.met = "unclear";
                    assertCurrentPass(refused);
                    throw refused;
                }
                return { response };
            };
            let transformSeriesRestarted = false;
            // One bounded series restart is the only permitted page-level recovery; it is a fresh attempt over the same validated capture.
            const sendTransformSeriesWithSingleRestart = async (
                payload: Record<string, unknown>,
                detail: string,
            ): Promise<Record<string, unknown>> => {
                let result = await sendTransformSeries(payload, detail);
                if (!("restart" in result)) return result.response;
                if (transformSeriesRestarted) {
                    throw new Error(
                        `rust transform page series restart exhausted: reason=${result.restart.reason}`,
                    );
                }
                transformSeriesRestarted = true;
                sessionLog.warn(
                    sessionId,
                    `transform_series_restart reason=${result.restart.reason} pages=${result.restart.pages} at_page=${result.restart.atPage}`,
                );
                recheckCapture("series-restart");
                result = await sendTransformSeries(payload, `${detail} restart=series`);
                if ("restart" in result) {
                    throw new Error(
                        `rust transform page series restart exhausted: reason=${result.restart.reason}`,
                    );
                }
                return result.response;
            };
            // This request can put a fold to use, or take away the one that was, and its answer can be lost. So
            // no more is known from here on than a boundary that it declares, until an answer says it.
            if (boundary === null && state.unanswered !== "refused") state.unanswered = "again";
            if (!boundary || !sameBoundary(state.boundary ?? null, boundary))
                state.boundary = undefined;
            const response = await sendTransformSeriesWithSingleRestart(body, "");
            // A pass that a newer one took the place of says nothing over what that one has learned.
            const isLatest = !lease.signal.aborted;
            if (response.status === "boundary_unknown") {
                assertCurrentPass();
                state.boundary = undefined;
                if (previous) retainedOutputs.disown(sessionId, previous);
                // Section 7.10.4: behind the first `boundary_unknown` a boundary is looked for anew, whether or not this
                // attempt walked, and a request without one goes out again without one. The second declines.
                if (rerun?.toEnd) {
                    // It had each message that there is, so another one without a boundary says no more.
                    if (boundary === null) state.unanswered = "walk";
                    throw new PassDeclined(sessionId, "boundary_unknown", "after rediscovery");
                }
                // Nothing of this attempt is kept, so the rerun pays only for its own capture. The
                // `return` is not awaited: this frame, its window, and its capture are gone before the rerun captures.
                lease.refund();
                return execute(sessionId, source, lease, {
                    ...rerun,
                    deliveries,
                    timings,
                    startedAt: passStartedAt,
                    toEnd: true,
                });
            }
            // A missing or malformed boundary says as little as no answer.
            const nextBoundary = parseBoundary(response.boundary);
            if (nextBoundary === undefined && response.boundary !== undefined)
                sessionLog.warn(sessionId, "rust transform response boundary is malformed");
            const hadFolds = state.hasFolded === true || boundary !== null;
            state.hasFolded = hadFolds || Boolean(nextBoundary);
            if (isLatest && nextBoundary !== undefined) state.unanswered = false;
            // Also where the answer does not go into the request after all. A first pass that did not go out begins anew.
            if (isLatest && known !== undefined && state.boundary === undefined)
                state.boundary = nextBoundary;
            captureResponseTelemetry(response);
            const nativeAuthority = reportsNativeAuthority(response);
            if (nativeAuthority !== undefined) state.nativeAuthority = nativeAuthority;
            state.isUnfoldedByFile = FILE_LETS_NONE.has(summarizer?.no_fire);
            // The recipe can keep host objects. Plain reads for history and counts need a fresh
            // capture check after the daemon's await, not just the final publication guard.
            recheckCapture("apply");
            // The apply stage runs in laps around the publish recheck, which the prefix guard
            // times, so the two stages stay disjoint.
            let applyLapFrom: number | undefined = performance.now();
            const applyLap = (extra?: string): void => {
                if (applyLapFrom === undefined) return;
                logStage(sessionId, "apply", applyLapFrom, timings, extra);
                applyLapFrom = undefined;
            };
            try {
                // Previous outputs may share objects with an earlier host array, not this pass's input.
                const assertPreviousOutput = (): void => {
                    if (
                        previousApplied &&
                        response.previous_output_revision !== undefined &&
                        !capturedMessagesUnchanged(previousApplied.values, previousApplied.capture)
                    ) {
                        if (previous) retainedOutputs.dropApplied(sessionId, previous);
                        throw new PassDeclined(sessionId, "source_changed", "previous output");
                    }
                };
                assertPreviousOutput();
                // Recipe validation, sizing, and every boundary check run before the host array is touched.
                const application = applyTransformRecipe(
                    response,
                    { revision: baseRevision, values: messages, lengths: inputLengths },
                    previousApplied,
                    (slots, insertedSlots) => {
                        charge(
                            slots * (CANDIDATE_SLOT_BYTES + LENGTH_SLOT_BYTES) +
                                insertedSlots * LENGTH_SLOT_BYTES,
                            "recipe output array",
                        );
                        return true;
                    },
                );
                const candidate = application.values;
                // The two messages of the history, behind a system message at the most.
                const [m0 = "", m1 = ""] = textsAhead(candidate);
                const passIds = noteDeliveryPassIds(response);
                // The notes stand in m1. Where a placeholder stands for all of it, the model gets none, and the daemon hears
                // nothing of them: by a `nack` it would render m1 anew for each request.
                const lacksNotes = isPlaceholder(m1);
                if (lacksNotes) for (const id of passIds) deliveries.attempted.delete(id);
                const appliedDeliveryPassIds = new Set(lacksNotes ? [] : passIds);
                let textOfCandidate: number | undefined;
                /** Count only when sizing a request or recording that this output went out. */
                const candidateBytes = (): number => {
                    textOfCandidate ??= textBytesOf(candidate);
                    return textOfCandidate;
                };
                // The boundary covers the turns that the two messages tell, so without them nothing does.
                const isWithoutHistory =
                    Boolean(nextBoundary) &&
                    state.nativeAuthority !== true &&
                    (lacksHistory(m0) || summariesSince(m1) === undefined);
                const window = { start: boundaryIndex, members: messages };
                if (isWithoutHistory && !goesWithoutHistory(window, recheckCapture)) {
                    throw new PassDeclined(
                        sessionId,
                        "history_unreadable",
                        "the daemon has a placeholder for it",
                        "warn",
                    );
                }
                const asked = [
                    application.lengths.map((bytes, at) => bytes - typedLineBytes(candidate[at])),
                    inputLengths.map((bytes, at) => bytes - typedLineBytes(messages[at])),
                    reportedContextLimit,
                    servedBeforeWindow,
                    { values: candidate, textBytes: candidateBytes, window, hadFolds },
                ] as const;
                const boundaryId = response.boundary_id;
                if (typeof boundaryId === "string" && boundaryId.length > 0) {
                    source.validateOutput?.(candidate, boundaryId);
                }
                // The prefix read gets the headroom before the optional retained copy. The same
                // verdict decides what to count and what to publish until another wait changes it.
                let invocation = judge(...asked);
                const countOutgoing = (usesCandidate: boolean): number | undefined =>
                    countPast(
                        limit,
                        window,
                        hadFolds,
                        usesCandidate
                            ? candidateBytes
                            : () =>
                                  unlessShort(() => bytesBetween(0, end, window, textBytes, lease)),
                        () => (usesCandidate ? candidate : undefined),
                    );
                // Asked for only where requests are counted: an id can cost the host a walk.
                const newestId = source.requestTokensAt ? host.idAt(hostLength - 1) : undefined;
                const hasWaited =
                    !rerun?.ahead &&
                    ((state.waitedAt && sameBoundary(state.waitedAt.boundary, boundary)) ||
                        (newestId !== undefined && state.waitedFor === newestId));
                const past =
                    hasWaited || appliedDeliveryPassIds.size > 0
                        ? undefined
                        : countOutgoing(invocation.ok);
                let waitedWithoutFold = false;
                if (past !== undefined) {
                    const ahead = rerun?.ahead;
                    // One request waits no longer than that in all, for the daemon and for a summary.
                    const until = waitsUntil ?? performance.now() + summaryWait.forMs;
                    deliveries.until = until;
                    const again = (hasWaited: boolean): Promise<DeliveryPlan> => {
                        applyLap();
                        // `null` is an answer too. Without it the next attempt would walk the anchors again.
                        if (nextBoundary !== undefined) state.boundary = nextBoundary;
                        lease.refund();
                        return execute(sessionId, source, lease, {
                            deliveries,
                            timings,
                            startedAt: performance.now(),
                            ahead: {
                                tokens: past,
                                until,
                                preparation,
                                hasWaited,
                                isTold: ahead?.isTold === true || hasTold === "begins",
                                from: nextBoundary ?? null,
                                putAhead:
                                    hadFolds || source.isCompacted?.()
                                        ? undefined
                                        : Buffer.byteLength(m0 + m1),
                            },
                            ...(rerun?.absent ? { absent: rerun.absent } : {}),
                        });
                    };
                    const follows = namesSummaryRun(response);
                    // One summary takes a part of a long conversation. While each attempt brings one, the
                    // next is asked for, as long as the time is enough for one more pass. What this one has
                    // is given up for that.
                    const hasFolded =
                        ahead?.hasWaited === true &&
                        !sameBoundary(ahead.from, nextBoundary ?? null) &&
                        performance.now() < until - summaryWait.lastMs;
                    // By the count the daemon makes room and begins a run, so without one it is asked
                    // once more.
                    if (!follows && (!ahead || hasFolded)) return again(false);
                    if (follows && (!ahead?.hasWaited || hasFolded)) {
                        // The turn can have ended while the daemon answered, or another call can have the
                        // place of this pass. Then nothing waits, and a later request with the same newest
                        // message still can.
                        if (source.turn?.aborted) throw new PassDeclined(sessionId, "stopped");
                        assertCurrentPass();
                        state.waitedFor = newestId;
                        if (!ahead?.isTold) tellWait("begins");
                        // The time of a wait for the daemon ends with that of this one.
                        isLate = true;
                        // This pass keeps what it has, with its charge. Unless the run is known to have
                        // ended that is what goes out, also behind `until`, since only the array of the
                        // harness could go in its place. No other pass begins while the run can be alive.
                        applyLap();
                        // The pages of the request are gone with the answer to them. What this pass can still
                        // send, and what it was captured from, stays charged.
                        timings.chargedBytes = lease.chargedBytes;
                        lease.giveBack(wireBytes);
                        const end = await runEnds(until - summaryWait.lastMs);
                        if (source.turn?.aborted) throw new PassDeclined(sessionId, "stopped");
                        assertCurrentPass();
                        if (end === "ended") return again(true);
                        // The next pass begins from the boundary of this answer.
                        if (end === "late") state.waitedAt = { boundary: nextBoundary ?? null };
                        waitedWithoutFold = true;
                    } else if (ahead?.isTold) {
                        // A pass that is over sends nothing, and one whose time is over is told of below.
                        assertCurrentPass();
                        waitedWithoutFold = true;
                    }
                }
                if (waitedWithoutFold) {
                    tellWait("without");
                    // The await and notification can change host rows or shared headroom. If the
                    // gate now refuses the candidate, measure the raw array but start no second wait.
                    recheckCapture("after-summary-wait");
                    assertPreviousOutput();
                    if (reportedContextLimit !== undefined)
                        restBytes = restBeside(reportedContextLimit);
                    invocation = judge(...asked);
                    if (!invocation.ok) {
                        try {
                            rawOverLimitAfterWait = countOutgoing(false) !== undefined;
                        } catch (error) {
                            if (!(error instanceof CaptureBudgetExceeded)) throw error;
                        }
                    }
                }
                if (!invocation.ok) {
                    throw new PassDeclined(
                        sessionId,
                        "invocation_budget",
                        `${declineDetail(invocation, state)}, under ${invocation.candidate.profile.identity} ${invocation.candidate.profile.revision}`,
                        "warn",
                    );
                }
                // A reused snapshot is valid only if no source code ran since this check.
                assertPreviousOutput();
                const reserved = captureReserved(
                    candidate,
                    lease,
                    response.previous_output_revision !== undefined ? previousApplied : undefined,
                );
                const applied: AppliedOutput | undefined = reserved && {
                    revision: application.outputRevision,
                    values: candidate,
                    lengths: application.lengths,
                    capture: reserved.capture,
                    charge:
                        application.bytes +
                        application.lengths.length * LENGTH_SLOT_BYTES +
                        reserved.bytes,
                    isWithoutHistory,
                    boundary: nextBoundary,
                    takenBack: takenBackAhead && {
                        ...takenBackAhead,
                        ...namedBy(response, takenBackAhead.made),
                    },
                };
                // Final synchronous guards, after the last read of host values: ownership, source
                // membership and content, and the host container contract.
                applyLap();
                recheckCapture("publish");
                applyLapFrom = performance.now();
                const publishRejection = source.publicationRejection(
                    candidate.length + hostLength - end,
                );
                if (publishRejection !== null) {
                    throw new PassDeclined(sessionId, "host_container", publishRejection);
                }
                const tooLong = isWithoutHistory
                    ? (state.tooLong ?? {
                          from: hostLength,
                          longest: source.longestInput?.(),
                          model: source.askedModel?.(),
                      })
                    : undefined;
                // Publication and state promotion are synchronous from here to the lease release.
                const failure = source.publish(candidate, messages, boundaryIndex, end);
                if (failure)
                    throw new PassDeclined(sessionId, "publication_failed", failure.detail, "warn");
                noteServed(invocation, nextBoundary);
                const endId = source.idOf(messages.at(-1));
                // A turn that was stopped while the daemon answered sends nothing.
                let sentAs: SentRequest["window"];
                if (newestId !== undefined && !source.summarizes && !source.turn?.aborted) {
                    if (endId !== undefined) sentAs = { endId, bytes: candidateBytes() };
                    noteRequest(state.requests, {
                        newestId,
                        ...(sentAs ? { window: sentAs } : {}),
                    });
                }
                const record: RetainedOutput = {
                    basis: boundary,
                    person,
                    ...(sentAs ? { sentAs } : {}),
                    rawCount: messages.length,
                    rawHistory: captured.history,
                    ...(captured.terminal ? { rawTerminal: captured.terminal } : {}),
                    wireBytes: messageWireBytes,
                    inputLengths,
                    ...(measured ? { measured } : {}),
                    ...(applied ? { applied } : {}),
                    charge:
                        messages.length * HISTORY_ENTRY_RETAINED_BYTES +
                        (boundary?.mid.length ?? 0) * 2 +
                        retainedSymbolBytes(captured.history) +
                        retainedSymbolBytes(captured.terminal) +
                        (applied?.charge ?? 0),
                };
                // A refused retention keeps the pass; the next pass loses its verified prefix, or only its `previous` source.
                retainedOutputs.retain(sessionId, record);
                timings.retainedBytes = record.charge;
                state.boundary = nextBoundary;
                state.initialized = true;
                state.consecutiveFailures = 0;
                state.hasWaitedInVain = undefined;
                state.bare = undefined;
                state.less = undefined;
                state.refused = undefined;
                // Only now: until this one has gone out, the one before it stands.
                state.tooLong = tooLong;
                // The place where a wait was in vain is another one now, also where an edit brings its boundary back.
                if (state.waitedAt && !sameBoundary(state.waitedAt.boundary, nextBoundary ?? null))
                    state.waitedAt = undefined;
                deliveries.applied = appliedDeliveryPassIds;
                const kernelStoreRefused = reportsKernelStoreRefused(response);
                const memory = response.project_memory;
                const refusedModels = reportedRefusedModels(response);
                const keepsFailing = reportedKeepsFailing(response);
                const isRequest = !source.summarizes && !source.turn?.aborted;
                const hasMemoryBlock = isRequest && !kernelStoreRefused && endsInMemory(m0);
                const outcome = {
                    kind: "applied" as const,
                    boundary: nextBoundary,
                    ...(kernelStoreRefused ? { kernelStoreRefused } : {}),
                    ...(isRecord(memory) && memory.kind === "canonical"
                        ? { hasProjectMemory: true as const }
                        : {}),
                    ...(hasMemoryBlock ? { hasMemoryBlock } : {}),
                    ...(refusedModels ? { refusedModels } : {}),
                    // That Pi has none of the models is a notice of its own.
                    ...(keepsFailing === undefined
                        ? {}
                        : { keepsFailing: keepsFailing && !refusedModels?.summarizerStopped }),
                    ...(grows ? { grew: true as const } : {}),
                    ...(isWithoutHistory ? { isWithoutHistory } : {}),
                };
                deliveries.outcome = outcome;
                source.applied?.(outcome);
                applyLap();
            } catch (error) {
                applyLap("failed=true");
                throw error;
            }
            appliedAt = performance.now();
            finishPass(true);
        } catch (caught) {
            const error =
                caught instanceof CaptureBudgetExceeded
                    ? new PassDeclined(sessionId, "capture_bytes", caught.message)
                    : !(caught instanceof PassDeclined) && isTimeUp() && !lease.signal.aborted
                      ? endOfWait(caught)
                      : caught;
            if (!ended) {
                // A pass that was stopped or overtaken says nothing of its request.
                const isOver = lease.signal.aborted || source.turn?.aborted === true;
                if (startsAtFirst && asksWhole(state.unanswered) && !isOver) {
                    const isRefused = metOf(caught) === "refused";
                    if (doesNotFit(caught) || (isRefused && state.unanswered === "refused"))
                        state.unanswered = "walk";
                    else if (isRefused) state.unanswered = "refused";
                }
                const isServable =
                    !(error instanceof PassDeclined) || LAST_APPLIED_DECLINES.has(error.reason);
                const last = lastServedAt();
                // What was served last began at a fold, or the time was over ahead of any look at the messages, so those
                // from there on have to be looked at.
                const isUnread = startsAtFirst ? last?.boundary : isOfTime(error) && last;
                if (isServable && !failOpenSource && !isOver && isUnread) {
                    lease.refund();
                    return execute(sessionId, source, lease, {
                        ...rerun,
                        deliveries,
                        timings,
                        startedAt: passStartedAt,
                        ended: { error: isOfTime(error) ? error : caught },
                    });
                }
            }
            servedFrom = "raw";
            materializeReason = "none";
            // Read ahead of the try below with the last output, whose publication can write into the host's own array.
            const lastId =
                source.requestTokensAt && !source.summarizes
                    ? host.idAt(host.length - 1)
                    : undefined;
            const reason = error instanceof PassDeclined ? error.reason : undefined;
            isLate ||= reason === "summary_late" || reason === "answer_late";
            if (reason === "summary_late") state.waitedAt = { boundary: state.boundary ?? null };
            // However a wait ended without the summary, the user is told so, but for a turn that is over.
            const hasBegun = rerun?.ahead?.isTold || hasTold === "begins" || hasTold === "without";
            const isOver = source.turn?.aborted || lease.signal.aborted;
            // Read ahead of the last output, as `lastId` is. A request that another call took over is told by that call.
            const firstId = lastId === undefined || isOver ? undefined : compactedHead();
            const isUnreadable = reason === "history_unreadable";
            // The daemon's word is told also where the look at what was served last has failed since. A pass that was stopped
            // or overtaken ends as that alone.
            const last = ended && !isOver && reason !== "cleared" ? ended.error : error;
            // The end of a wait says less than the call that it cut off.
            const refusal = (last instanceof PassDeclined && last.behind) || last;
            // A wait that told of a daemon without an answer has met none, whatever its last call says beside that.
            const isInVain = reason === "answer_late" && rerun?.absent?.isTold;
            const met = firstMet(metBy(refusal), metBy(error), isInVain && "absent");
            // Until somebody acts no pass can say which memories still hold.
            const isWithoutMemory = met === "failed";
            if (hasBegun && hasTold !== "without" && !isOver) tellWait("without");
            if (error instanceof PassDeclined || signal.aborted) {
                decision = error instanceof PassDeclined ? `declined:${error.reason}` : "cancelled";
                // A request that waits fails once a second. The first line has said it.
                sessionLog[
                    error instanceof PassDeclined && !rerun?.absent ? error.logLevel : "debug"
                ](sessionId, error instanceof Error ? error.message : String(error));
                if (
                    error instanceof PassDeclined &&
                    LAST_APPLIED_DECLINES.has(error.reason) &&
                    // It can be the very request that the model refused.
                    !(isUnreadable && source.isRefused?.()) &&
                    (hasServedLast ?? serveLastApplied(isWithoutMemory))
                ) {
                    servedFrom = "last_applied";
                    if (isLost(lastMemory))
                        sessionLog.warn(
                            sessionId,
                            "rust transform declined; serving the last applied output without the project's memory",
                        );
                }
            } else {
                decision = "error";
                const servedLastApplied = serveLastApplied(isWithoutMemory);
                if (servedLastApplied) servedFrom = "last_applied";
                if (!rerun?.absent)
                    markFailure(sessionId, state, error, servedLastApplied, isLost(lastMemory));
            }
            // The harness sends its own array all the same, of which no more than the first id behind a compaction is told
            // here, or the last output, with what that put in the window's place. Only a turn that is over sends none. Of a
            // call that took the place of this pass `sentUnchanged` tells.
            if (lastId !== undefined && !source.turn?.aborted && states.get(sessionId) === state)
                noteRequest(state.requests, {
                    newestId: lastId,
                    ...(servedAs ? { window: servedAs } : {}),
                    ...(servedFrom === "raw" && firstId !== undefined ? { hostHead: firstId } : {}),
                });
            deliveries.outcome = {
                kind: "declined",
                servedLastApplied: servedFrom === "last_applied",
                ...(servedFrom === "last_applied" && lastMemory ? { memory: lastMemory } : {}),
                ...(servedFrom === "last_applied" &&
                failOpenSource?.previous.applied?.isWithoutHistory
                    ? { isWithoutHistory: true as const }
                    : {}),
                // The last candidate's verdict: a retained output can be the one that is too large.
                ...(servedFrom === "raw" &&
                overLimit &&
                !source.summarizes &&
                deliveries.attempted.size === 0
                    ? { overLimit }
                    : {}),
                ...(isHostCallError(refusal) && refusal.code === "session_state_unsupported"
                    ? { sessionStateUnsupported: true as const }
                    : {}),
                ...(isHostCallError(refusal) && refusal.code === "session_unresolved"
                    ? { sessionUnresolved: refusal.message }
                    : {}),
            };
            // What goes out now is the harness's own array. Where the model may not take that, the request waits for a
            // daemon that can still answer, in a session that Eidnara folds. A request that waited for a summary goes out,
            // and one that the daemon was only asked for by its count has not waited yet.
            const isWhole = servedFrom === "raw" && !isOver;
            const until = waitsUntil ?? performance.now() + summaryWait.forMs;
            const hasTime = performance.now() + summaryWait.everyMs < until;
            const canWait =
                isWhole &&
                state.nativeAuthority !== true &&
                !source.summarizes &&
                !hasBegun &&
                isFolding();
            const isTooLongItself = canWait && (isKnownTooLong || looksTooLong());
            // The count that the daemon was given is over the limit, with what it puts ahead at the most.
            const isTooLong =
                isTooLongItself ||
                (isWhole && rawOverLimitAfterWait) ||
                (canWait && Boolean(rerun?.absent || rerun?.ahead));
            if (
                isTooLong &&
                !NO_WAIT_MENDS.includes(met) &&
                // What the pass read of the messages is at fault, as two of one id, and no daemon mends that.
                reason !== "unsupported_source" &&
                state.hasWaitedInVain === undefined &&
                hasTime
            ) {
                const wasTold = rerun?.absent?.isTold === true;
                if (!wasTold && met !== "unasked") tellWait(met === "starting" ? met : "absent");
                const isTold = wasTold || met !== "unasked";
                deliveries.until = until;
                lease.refund();
                await pause(summaryWait.everyMs, inTime(until));
                // The pause can outlast the session. A cleared one must not be made anew, and a turn
                // that ended, or an instance that was disposed, must not place another call.
                if (states.get(sessionId) !== state || source.turn?.aborted) {
                    decision =
                        states.get(sessionId) !== state ? "declined:cleared" : "declined:stopped";
                    finishPass(false);
                    return deliveries;
                }
                options.moduleClient.endBackoff?.();
                return execute(sessionId, source, lease, {
                    deliveries,
                    timings,
                    startedAt: performance.now(),
                    absent: { until, isTold, isTooLong: isTooLongItself },
                });
            }
            if (isTooLong)
                sessionLog.warn(
                    sessionId,
                    `a request that is too long goes out whole: ${met ?? reason ?? "another failure"}${state.hasWaitedInVain ? ", behind a wait in vain" : ""}`,
                );
            // The last output can go out ahead of the end of the wait, and then the daemon had no time to come back.
            if (rerun?.absent && !isOver && !hasBegun && (isWhole || !hasTime)) {
                state.hasWaitedInVain ||= rerun.absent.isTold;
                if (isWhole && rerun.absent.isTold)
                    tellWait(met === "failed" || met === "full" ? met : "unanswered");
            }
            // A request that never goes out and a summary call of the harness are none of the row.
            if (!isOver && !source.summarizes) {
                if (met === "silent")
                    deliveries.outcome = { ...deliveries.outcome, noAnswer: true };
                else if (isNotUp(options.moduleClient, sessionId, met))
                    deliveries.outcome = { ...deliveries.outcome, isNotUp: true };
                const isQuiet =
                    !isTooLong &&
                    !deliveries.outcome.overLimit &&
                    !deliveries.outcome.sessionStateUnsupported &&
                    !deliveries.outcome.sessionUnresolved &&
                    !hasBegun &&
                    !state.hasWaitedInVain;
                const isMissing = lacksSummary(Boolean(state.boundary) || isUnreadable);
                if (!isWhole || !isQuiet || !isMissing) state.bare = undefined;
                else {
                    const newestId = host.length > 0 ? host.idAt(host.length - 1) : undefined;
                    // The harness can send one request more than once.
                    const isAnother = !state.bare || state.bare.newestId !== newestId;
                    const count = (state.bare?.count ?? 0) + (isAnother ? 1 : 0);
                    state.bare = { count, newestId };
                    if (count > 1)
                        deliveries.outcome = { ...deliveries.outcome, isBareAgain: true };
                }
                // The same row for the last form, where it went out without a memory that the list named.
                const isNamed = lastMemory === "named" || (lastMemory === "unread" && state.less);
                const isLess = servedFrom === "last_applied" && Boolean(isNamed);
                const newest = isLess && host.length > 0 ? host.idAt(host.length - 1) : undefined;
                const more = !state.less || state.less.newestId !== newest ? 1 : 0;
                const again = isLess ? (state.less?.count ?? 0) + more : 0;
                state.less = isLess ? { count: again, newestId: newest } : undefined;
                if (again > 1) deliveries.outcome = { ...deliveries.outcome, isLessAgain: true };
            }
            // Only an answer of the daemon ends the row of refusals. A turn that is over, a summary call of the harness and a
            // failure that refuses nothing, as of a daemon that is not up or gave no answer, leave it as it was.
            const isOfSession = !isOver && !source.summarizes;
            const { isNotUp: isAway, noAnswer } = deliveries.outcome;
            const isCounted = isOfSession && !isAway && !noAnswer;
            const cause = isCounted
                ? refusalCause(refusal === error ? caught : refusal)
                : undefined;
            if (cause) {
                // The store's own words name the cause, whatever has become of the messages since they were sent.
                const half =
                    cause === "unwritten"
                        ? undefined
                        : sentMembers.find((member) => holdsHalfOfAPair(JSON.stringify(member)));
                const last = state.refused;
                const row = refusedOnceMore(last, half ? "half" : cause, host);
                state.refused = row;
                if (row.isTold && !(last?.isTold && last.cause === row.cause)) {
                    const what = half
                        ? `message ${source.idOf(half)} holds half of a surrogate pair`
                        : String((refusal as Error).message);
                    sessionLog.warn(sessionId, `each request of the session is refused: ${what}`);
                }
            }
            if (state.refused?.isTold && (cause || !isOfSession))
                deliveries.outcome = { ...deliveries.outcome, refusedFor: state.refused.cause };
            finishPass(false);
        }
        return deliveries;
    };

    return {
        run(sessionId, lease, source) {
            // execute settles before admission is released; only route metadata reaches delivery.
            return execute(sessionId, source, lease)
                .finally(lease.release.bind(lease))
                .then(async (plan) => {
                    const delivery = deliverTransformNotes(options.moduleClient, plan, source.turn);
                    // The request goes out with the notes behind the ninety seconds of a wait too, so the daemon is told
                    // of each of them all the same, and would give it once more otherwise. Nobody waits for that.
                    const end =
                        plan.until === undefined
                            ? undefined
                            : AbortSignal.timeout(
                                  Math.max(0, Math.ceil(plan.until - performance.now())),
                              );
                    await untilAborted(delivery, end).catch(() => undefined);
                    return plan.outcome;
                });
        },
        sentUnchanged(sessionId, newestId) {
            const requests = states.get(sessionId)?.requests;
            if (requests && newestId !== undefined) noteRequest(requests, { newestId });
        },
        clear(sessionId) {
            const routeRoot = states.get(sessionId)?.routeRoot ?? null;
            states.delete(sessionId);
            retainedOutputs.release(sessionId);
            return routeRoot;
        },
        settle(sessionId, answered, rowId) {
            const state = states.get(sessionId);
            if (!state) return;
            const { grown, answeredRow } = state;
            let failed: RequestFront | undefined;
            if (rowId !== undefined && rowId === answeredRow?.id) {
                if (answered) return;
                failed = answeredRow.front;
                state.answeredRow = undefined;
            } else {
                if (!grown) return;
                const { front, newestId } = grown;
                if (rowId !== undefined && newestId !== undefined && rowId <= newestId) return;
                state.grown = undefined;
                state.answeredRow =
                    answered && rowId !== undefined ? { id: rowId, front } : undefined;
                failed = answered ? undefined : front;
            }
            if (failed) holdGrowth(sessionId, state, failed);
        },
        state(sessionId) {
            return { ...ensureState(states, sessionId) };
        },
        retainedOutputs,
    };
}
