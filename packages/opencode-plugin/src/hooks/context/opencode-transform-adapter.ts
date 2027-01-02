/**
 * The OpenCode adapter over the transform session client. It owns what only OpenCode has: the
 * `messages.transform` output array it captures and publishes into in place (#824 D21), the
 * session directory, and the OpenCode database reads behind the pass inputs (model, mid-turn
 * state, and the first-user tool policy of #824 D23). Every transform protocol step runs in
 * `transform-session-client`.
 */

import { shownPlainText } from "../../config/schema/eidnara";
import { DEFAULT_PROTECTED_TAGS } from "../../features/context/defaults";
import { BoundedSessionMap } from "../../shared/bounded-session-map";
import { piModelRefToCanonical } from "../../shared/harness-provider-map";
import { sha256Hex } from "../../shared/kernel-client";
import { sessionLog } from "../../shared/logger";
import type { ModelLimits } from "../../shared/models-dev-cache";
import type { PromptSurfaceConfig } from "../../shared/prompt-surface";
import {
    type PromptSurfaceRuntime,
    promptSurfaceWireFields,
} from "../../shared/prompt-surface-runtime";
import { deleteDaemonSession } from "../../shared/session-deletions";
import { stableStringify } from "../../shared/stable-json";
import type { WindowGeometryResult } from "../../shared/window-geometry";
import {
    type AddedParts,
    findAddedParts,
    handOn,
    hasItsBytes,
    partDigest,
    slotsWithout,
} from "./added-parts";
import {
    readSubagentReduceAvailability,
    resolveEidnaraReduceAvailability,
    resolveTodowriteAvailability,
    type ToolAvailabilityVerdict,
    todowritePermissionDenied,
} from "./eidnara-reduce-availability";
import type { ContextUsageEntry } from "./event-handler";
import type { ContextUsage } from "./event-payloads";
import {
    DEFAULT_CONTEXT_LIMIT,
    resolveCacheTtl,
    resolveContextWindowGeometry,
    resolveExecuteThreshold,
    resolveModelKey,
    resolveTrustedContextLimit,
} from "./event-resolvers";
import { encodeOpenCodeMessagesToCk } from "./module-wire";
import {
    findLastAssistantModelFromOpenCodeDb,
    isMidTurn,
    refreshOpenCodeDbPresence,
    withReadOnlySessionDb,
} from "./read-session-db";
import { isRawCompactionSummaryInfo, readStoredPartFromDb } from "./read-session-raw";
import { isLengthRefusal } from "./refusals";
import type { SummaryWait } from "./request-ahead";
import {
    answeredSessionRoot,
    askRootAgain,
    askRootOnceMore,
    deletionRoots,
    knownSessionRoot,
    resolveSessionDirectory,
    type SessionDirectoryDeps,
} from "./session-directory";
import type { MessageLike } from "./tag-content-primitives";
import {
    CaptureBudgetExceeded,
    type CaptureLease,
    copyWindow,
    defaultTransformCaptureAdmission,
    fnv1a32,
    hidesNone,
    inspectReferenceableMessages,
    messageId,
    readOwnDataProperty,
    rejectionText,
    rootArrayRejection,
    type TransformCaptureAdmission,
} from "./transform-capture";
import {
    passUsage,
    resolveHistoryBudgetTokens,
    type TransformPassInputs,
    transformGeometryForWire,
    transformPassFields,
} from "./transform-pass-fields";
import { publicationRejection, publishInPlace } from "./transform-publication";
import {
    applyTransformRecipe,
    buildTransformRequest,
    createTransformSessionClient,
    formatRustPassLog,
    HARNESS_ENDS,
    isTransformPageAttemptMismatch,
    NEWEST_SLOTS,
    PassDeclined,
    RETAINED_OUTPUT_BUDGET_BYTES,
    RETAINED_OUTPUT_SESSION_CAPACITY,
    RetainedOutputs,
    type RustModeModuleClient,
    type TransformBoundary,
    type TransformHostView,
    type TransformPassOutcome,
    type TransformPassSource,
    type TransformSessionClient,
    type TransformSessionState,
} from "./transform-session-client";
import { openCodeSlotSizes } from "./window-cap";

export type { RustModeModuleClient, TransformBoundary };

/** The start of the id of each message that the daemon writes, `RESERVED_ID_PREFIX` of its `transform.rs`. */
const RESERVED_ID_PREFIX = "eidnara_";

export interface RustModeTransformDeps extends SessionDirectoryDeps {
    contextUsageMap: BoundedSessionMap<ContextUsageEntry>;
    protectedTags?: number;
    clearReasoningAge: number;
    executeThresholdPercentage?: number | { default: number; [modelKey: string]: number };
    executeThresholdTokens?: { default?: number; [modelKey: string]: number | undefined };
    historyBudgetPercentage?: number;
    promptSurface?: PromptSurfaceConfig;
    promptSurfaceRuntime?: PromptSurfaceRuntime;
    terse_text_compressionTextCompression?: { enabled: boolean; minChars: number };
    memoryEnabled?: boolean;
    autoSearch?: { enabled: boolean; scoreThreshold: number; minPromptChars: number };
    cacheTtl: string | Record<string, string>;
    compactionOff?: boolean;
    /** Whether this instance registers no `eidnara_reduce`. */
    reduceOff: boolean;
    /** Whether OpenCode's configuration takes the tool from every agent of this instance. */
    isReduceTakenAway?: () => boolean;
    /** Called when a request of the session begins to wait for a running summary, and when that wait ended without it. */
    onSummaryWait?: (sessionId: string, wait: SummaryWait) => void;
    /**
     * Called with each request that goes out without the history, with the first prompt that it still has and the message
     * at which the history ends.
     */
    onNoHistory?: (sessionId: string, prompt: string | undefined, end: string | undefined) => void;
    /** Called with each other request, which goes out with its history or whole. OpenCode's own summary call is none. */
    onHistory?: (sessionId: string) => void;
    /** Called with each request that goes out as OpenCode made it, with no pass begun. */
    onUnprepared?: (sessionId: string) => void;
    /** This instance's model limits; without them no model has a trusted limit. */
    modelLimits?: ModelLimits;
    isSubagentSession: (sessionId: string) => boolean;
    systemPromptHashFor: (sessionId: string) => string;
    /** A session deleted while its directory resolved declines without dispatch. */
    isSessionDeleted?: (sessionId: string) => boolean;
    onSessionDeletedDuringPreflight?: (sessionId: string) => void;
    /** Hidden `eidnara-` children run Eidnara's own prompts and receive no transform. */
    isInternalChildSession?: (sessionId: string) => boolean;
    /** Aborted when this OpenCode instance is disposed, ahead of the transport. */
    lifetime?: AbortSignal;
}

/** The data of a part as OpenCode has stored it, `undefined` where its database does not say. */
function storedPart(sessionId: string, messageId: string, partId: string): unknown {
    try {
        if (!refreshOpenCodeDbPresence()) return undefined;
        return withReadOnlySessionDb((db) =>
            readStoredPartFromDb(db, sessionId, messageId, partId),
        );
    } catch (error) {
        sessionLog.debug(sessionId, "a stored part of the first prompt cannot be read:", error);
        return undefined;
    }
}

function nonEmptyString(value: unknown): string | undefined {
    return typeof value === "string" && value.length > 0 ? value : undefined;
}

function activeAgentFromMessages(messages: readonly MessageLike[]): string | undefined | null {
    let assistantAgent: string | undefined;
    for (let index = messages.length - 1; index >= 0; index -= 1) {
        const info = messages[index]?.info as
            | { role?: unknown; agent?: unknown; mode?: unknown }
            | undefined;
        if (info?.role === "user") return nonEmptyString(info.agent);
        if (info?.role === "assistant")
            assistantAgent ??= nonEmptyString(info.agent) ?? nonEmptyString(info.mode);
    }
    return assistantAgent ?? null;
}

async function resolveCombinedTodowriteVerdict(
    deps: RustModeTransformDeps,
    sessionId: string,
    activeAgent: string | undefined | null,
    availability: ToolAvailabilityVerdict,
): Promise<boolean> {
    if (
        activeAgent === null ||
        !availability.frozen ||
        !availability.callable ||
        deps.compactionOff === true
    )
        return false;

    return !(await todowritePermissionDenied(deps.client, sessionId, activeAgent));
}

export interface RustSessionState extends TransformSessionState {
    /** Consecutive passes whose newest user message is synthetic. A real user message resets it. */
    syntheticTurnCount: number;
    lastObservedUserMessageId: string | null;
    /** One cascade log per run of synthetic turns; the reset that clears `syntheticTurnCount` re-arms it. */
    syntheticCascadeLogged: boolean;
}

/** The adapter's own per-session turn observation, beside the client's pass state. */
type SyntheticTurnState = Pick<
    RustSessionState,
    "syntheticTurnCount" | "lastObservedUserMessageId" | "syntheticCascadeLogged"
>;

export interface RustModeTransformOptions {
    moduleClient: RustModeModuleClient;
    projectRoot?: string;
    /** Shared admission owner; tests inject one with smaller limits. */
    captureAdmission?: TransformCaptureAdmission;
    /** Retained-output budget across sessions; tests inject a smaller one. */
    retainedOutputBudgetBytes?: number;
    /** Largest transform body sent unpaged; tests inject the page limit to exercise paging. */
    unpagedTransformMaxBytes?: number;
}

function isRecord(value: unknown): value is Record<string, unknown> {
    return value !== null && typeof value === "object";
}

function messageInfo(value: unknown): Record<string, unknown> {
    if (!isRecord(value)) return {};
    return isRecord(value.info) ? value.info : value;
}

function newestUserMessage(messages: MessageLike[]): MessageLike | undefined {
    for (let index = messages.length - 1; index >= 0; index -= 1) {
        if (messageInfo(messages[index]).role === "user") return messages[index];
    }
    return undefined;
}

function isSyntheticUserMessage(message: MessageLike | undefined): boolean {
    if (!message || messageInfo(message).role !== "user" || !Array.isArray(message.parts)) {
        return false;
    }
    return (
        message.parts.length > 0 &&
        message.parts.every(
            (part) => isRecord(part) && (part.synthetic === true || part.ignored === true),
        )
    );
}

/**
 * The input tokens that the provider counted for the request which `row` answered, where the row is
 * a complete answer of `model`. Another model counts the same text otherwise.
 */
function openCodeRequestTokens(
    row: unknown,
    model: { providerID: string; modelID: string } | undefined,
): number | undefined {
    const info = readOwnDataProperty(row, "info");
    // The summary of a compaction answers a request for that summary.
    if (
        readOwnDataProperty(info, "role") !== "assistant" ||
        readOwnDataProperty(info, "summary") === true ||
        typeof readOwnDataProperty(info, "finish") !== "string" ||
        typeof readOwnDataProperty(readOwnDataProperty(info, "time"), "completed") !== "number" ||
        (readOwnDataProperty(info, "error") ?? undefined) !== undefined ||
        !model ||
        readOwnDataProperty(info, "providerID") !== model.providerID ||
        readOwnDataProperty(info, "modelID") !== model.modelID
    )
        return undefined;
    const tokens = readOwnDataProperty(info, "tokens");
    const cache = readOwnDataProperty(tokens, "cache");
    let counted = 0;
    for (const part of [
        readOwnDataProperty(tokens, "input"),
        readOwnDataProperty(cache, "read"),
        readOwnDataProperty(cache, "write"),
    ])
        if (typeof part === "number" && part > 0) counted += part;
    return counted > 0 ? counted : undefined;
}

/**
 * The text of one host row for `TransformPassSource.userBytesAt`. OpenCode writes user rows of its
 * own, to carry on after a compaction or to mark one; a file the user attached is text of theirs.
 * No getter runs: a row with a field that is no plain data can hold any length of text. Neither is
 * there a share behind a row without an id, since the ids tell the answer's row from older ones.
 */
function openCodeUserBytes(row: unknown): number | null | undefined {
    if (messageId(row) === undefined) return Number.POSITIVE_INFINITY;
    const role = readOwnDataProperty(readOwnDataProperty(row, "info"), "role");
    if (role === "assistant") return null;
    if (typeof role !== "string") return Number.POSITIVE_INFINITY;
    if (role !== "user") return undefined;
    const parts = readOwnDataProperty(row, "parts");
    const count = readOwnDataProperty(parts, "length");
    if (typeof count !== "number") return Number.POSITIVE_INFINITY;
    let typed = false;
    let bytes = 0;
    for (let index = 0; index < count; index += 1) {
        const part = readOwnDataProperty(parts, index);
        if (readOwnDataProperty(part, "ignored") === true) continue;
        const type = readOwnDataProperty(part, "type");
        typed ||= readOwnDataProperty(part, "synthetic") !== true && type !== "compaction";
        const text = readOwnDataProperty(part, "text");
        if (typeof text === "string") bytes += Buffer.byteLength(text);
        else if (typeof type !== "string" || type === "text") return Number.POSITIVE_INFINITY;
    }
    return typed ? bytes : undefined;
}

/** The most of a prompt that a notice shows. */
const MAX_SHOWN_PROMPT_CHARS = 60;

/** The first text in `messages` that the user typed. */
function firstPrompt(messages: readonly unknown[]): string | undefined {
    const read = readOwnDataProperty;
    for (const message of messages) {
        const parts = read(message, "parts");
        if (read(read(message, "info"), "role") !== "user" || !Array.isArray(parts)) continue;
        const typed = parts.find((part) => {
            const text = read(part, "text");
            const isOwn = read(part, "synthetic") === true || read(part, "ignored") === true;
            return !isOwn && typeof text === "string" && text.trim() !== "";
        });
        if (typed !== undefined) return String(read(typed, "text"));
    }
    return undefined;
}

/**
 * What the user reads in a terminal that shows the session where the model gets no history, with the first `prompt` that it
 * still has.
 */
export function noHistoryNotice(prompt: string | undefined): string {
    const line = (prompt ?? "").slice(0, 1_000).replace(/\s+/g, " ").trim();
    const shown = shownPlainText(line, MAX_SHOWN_PROMPT_CHARS);
    const kept =
        shown === "" ? "the last messages alone" : `every message from your prompt “${shown}” on`;
    return (
        "Eidnara could not check its summaries of this conversation for passwords and keys, and the whole " +
        `conversation is too long for the model. The model has ${kept}, and not all of what came before. ` +
        "Tell it what it needs from there, or go on in a new session."
    );
}

/** The same for the terminals of other sessions, where none shows that one. They get no word of the prompt. */
export const NO_HISTORY_ELSEWHERE_NOTICE =
    "Eidnara could not check its summaries of a conversation for passwords and keys, and the whole of it is too long " +
    "for the model. The model has the last messages there, and not all of what came before. Tell it there what it " +
    "needs, or go on in a new session.";

function observeSyntheticTurn(state: SyntheticTurnState, messages: MessageLike[]): boolean {
    const newest = newestUserMessage(messages);
    const info = messageInfo(newest);
    const messageId = typeof info.id === "string" ? info.id : null;
    const synthetic = isSyntheticUserMessage(newest);
    const isNewMessage = messageId === null || messageId !== state.lastObservedUserMessageId;

    if (!synthetic) {
        state.syntheticTurnCount = 0;
        state.syntheticCascadeLogged = false;
    } else if (isNewMessage) {
        state.syntheticTurnCount += 1;
    }
    state.lastObservedUserMessageId = messageId;
    return synthetic;
}

function assertNativeBoundary(
    output: readonly unknown[],
    sessionId: string,
    boundaryId: string,
): void {
    const first = output.find((message) => messageInfo(message).role !== "system");
    const info = messageInfo(first);
    const parts = isRecord(first) && Array.isArray(first.parts) ? first.parts : [];
    const synthetic =
        parts.length > 0 && parts.every((part) => isRecord(part) && part.synthetic === true);
    if (info.role === "user" && info.sessionID === sessionId && synthetic) return;
    // The failure arm logs the failed clause and actual head so violations are distinguishable.
    const headSummary = output.slice(0, 3).map((message) => {
        const mi = messageInfo(message);
        const mParts = isRecord(message) && Array.isArray(message.parts) ? message.parts : [];
        const partDesc = mParts
            .slice(0, 5)
            .map((part) =>
                isRecord(part) ? `${String(part.type)}${part.synthetic === true ? "" : "!"}` : "?",
            )
            .join(",");
        return `role=${String(mi.role)} sid=${mi.sessionID === sessionId ? "ok" : String(mi.sessionID ?? "absent")} id=${String(mi.id ?? "-").slice(0, 24)} parts=[${partDesc}]`;
    });
    throw new Error(
        `rust transform wire invariant failed: boundary=${boundaryId} expected a synthetic m0 user message scoped to session ${sessionId}; head: ${headSummary.join(" | ")}`,
    );
}

type PassModel = { providerID: string; modelID: string };

/** How many slots ahead of the window are read for the user row that this request goes by. */
const USER_MODEL_LOOKBACK = 64;

/** How many slots from the end of the array are read for it at most, so that no pass costs more in a longer session. */
const USER_MODEL_SLOTS = 4096;

/**
 * The model of the newest user row that names one, among the window, what stands behind it and the
 * slots just ahead of it. OpenCode asks that model next, whatever model answered last: a sub-task
 * leaves an assistant row of its own model in the parent session. The newest row is the one that
 * OpenCode takes for it, by the time and then by the id, and not by its place in the array. A turn
 * that has run for more slots than are read has none here: the newest answer then names the model.
 */
function lastUserModel(messages: readonly unknown[], windowStart: number): PassModel | undefined {
    let latest: { model: PassModel; created: number; id: string } | undefined;
    const start = Math.max(
        0,
        windowStart - USER_MODEL_LOOKBACK,
        messages.length - USER_MODEL_SLOTS,
    );
    for (let index = messages.length - 1; index >= start; index -= 1) {
        const info = readOwnDataProperty(readOwnDataProperty(messages, index), "info");
        if (readOwnDataProperty(info, "role") !== "user") continue;
        const value = readOwnDataProperty(info, "model");
        const providerID = nonEmptyString(readOwnDataProperty(value, "providerID"));
        const modelID = nonEmptyString(readOwnDataProperty(value, "modelID"));
        if (!providerID || !modelID) continue;
        const created = countOf(readOwnDataProperty(readOwnDataProperty(info, "time"), "created"));
        const id = nonEmptyString(readOwnDataProperty(info, "id")) ?? "";
        if (!latest || created > latest.created || (created === latest.created && id > latest.id))
            latest = { model: { providerID, modelID }, created, id };
    }
    return latest?.model;
}

function modelFromMessages(messages: readonly MessageLike[]): PassModel | undefined {
    for (let index = messages.length - 1; index >= 0; index -= 1) {
        const info = messages[index]?.info as Record<string, unknown> | undefined;
        const model = isRecord(info?.model) ? info.model : undefined;
        if (typeof model?.providerID === "string" && typeof model.modelID === "string") {
            return { providerID: model.providerID, modelID: model.modelID };
        }
        if (
            typeof info?.providerID === "string" &&
            typeof info.modelID === "string" &&
            info.role === "assistant"
        ) {
            return { providerID: info.providerID, modelID: info.modelID };
        }
    }
    return undefined;
}

/**
 * How many slots `sizeByRows` reads at each end of an array, which can be of any length. The newest
 * rows stand at its end. Behind a compaction the summary stands in its second slot, and what OpenCode
 * kept from before it follows, so the first slots tell whether a row at the end is older than a summary,
 * and nothing else: what stands between the two ends is not read.
 */
const HEAD_SLOTS = 4;
const TAIL_SLOTS = 64;

/**
 * What OpenCode's own rows say of the size of the next request to `model`: the tokens of the newest
 * answer that names them, 0 where none does since the last summary, and the id of the newest row that
 * ended where `model` refused that request as too long. Where no request has ended, it is 0 if every
 * row was read and no assistant row hides whether it ended, since a count that the daemon has saved then
 * stands for a row that is gone, and `undefined` if not. A row with another error, or without an end, says
 * nothing, and neither does one without a `finish`, such as that of the user's own shell command: no
 * model answered there. The array is not in the order of time, since OpenCode puts what a compaction
 * keeps behind its summary; the newest row is the one that OpenCode takes for it, by the time and then
 * by the id. It stores the error of a refusal on the row from 1.16.0 on, where its own compaction is
 * off.
 */
function sizeByRows(
    messages: readonly unknown[],
    model: { providerID: string; modelID: string } | undefined,
): { tokens: number; refusedId?: string } | undefined {
    const read = readOwnDataProperty;
    type Row = { id: string; created: number; info: unknown; isRefused: boolean; tokens: number };
    const isNewer = (row: Row, other: Row | undefined) =>
        !other || (row.created === other.created ? row.id > other.id : row.created > other.created);
    let ended: Row | undefined;
    let sized: Row | undefined;
    const tailStart = Math.max(0, messages.length - TAIL_SLOTS);
    let isWhole = tailStart === 0;
    for (let index = messages.length - 1; index >= 0; index -= 1) {
        if (index === tailStart - 1) {
            if (!ended) break;
            index = Math.min(index, HEAD_SLOTS - 1);
        }
        const message = read(messages, index);
        const info = read(message, "info");
        const role = read(info, "role");
        if (role === undefined) isWhole = false;
        if (role !== "assistant") continue;
        const isSummary = read(info, "summary") === true;
        if (index < tailStart && !isSummary) continue;
        const error = read(info, "error");
        const isRefused = isLengthRefusal(error);
        const time = read(info, "time");
        // The fields that tell whether a request ended, and no others: a header can be of any width.
        isWhole &&=
            hidesNone(info, ["error", "finish"]) &&
            hidesNone(time, ["completed"]) &&
            (!error || hidesNone(error, ["name"]));
        const hasEnded = read(time, "completed") && typeof read(info, "finish") === "string";
        if (isRefused ? isSummary : error || !hasEnded) continue;
        const counts = read(info, "tokens");
        const cache = read(counts, "cache");
        const row = {
            id: messageId(message) ?? "",
            created: countOf(read(time, "created")),
            info,
            isRefused,
            tokens: isSummary
                ? 0
                : countOf(read(counts, "input")) +
                  countOf(read(cache, "read")) +
                  countOf(read(cache, "write")),
        };
        if (isNewer(row, ended)) ended = row;
        if (!isRefused && (isSummary || row.tokens > 0) && isNewer(row, sized)) sized = row;
    }
    if (!ended) return isWhole ? { tokens: 0 } : undefined;
    const tokens = sized?.tokens ?? 0;
    const isSame =
        read(ended.info, "providerID") === model?.providerID &&
        read(ended.info, "modelID") === model?.modelID;
    return ended.isRefused && isSame ? { tokens, refusedId: ended.id } : { tokens };
}

function countOf(value: unknown): number {
    return typeof value === "number" && isCount(value) ? value : 0;
}

/** The previous response's reported cache counts, from the same snapshot as its pressure usage; absent until a response reports them. */
function prevResponseCacheUsage(
    usage: ContextUsage | undefined,
): { cache_read_tokens: number; cache_write_tokens: number } | undefined {
    const cache = usage?.cache;
    if (!cache || !isCount(cache.readTokens) || !isCount(cache.writeTokens)) return undefined;
    return { cache_read_tokens: cache.readTokens, cache_write_tokens: cache.writeTokens };
}

function isCount(value: number): boolean {
    return Number.isSafeInteger(value) && value >= 0;
}

function buildTransformBody(
    args: TransformPassInputs & {
        sessionId: string;
        boundary: TransformBoundary | null;
        baseRevision: string;
        previousOutputRevision?: string;
        nativeMessages: readonly unknown[];
    },
): Record<string, unknown> {
    return buildTransformRequest(
        {
            sessionId: args.sessionId,
            boundary: args.boundary,
            baseRevision: args.baseRevision,
            previousOutputRevision: args.previousOutputRevision,
            serializerProfile: "opencode-aisdk",
            nativeMessages: args.nativeMessages,
        },
        transformPassFields(args),
    );
}

/**
 * The CK window of an OpenCode message array, the oracle the daemon's OpenCode codec derives to
 * (`__fixtures__/opencode-codec-parity.json`); a pass sends the native window alone. A compaction
 * summary row stays in the window as its first or second message, where OpenCode's `filterCompacted`
 * puts the newest compaction's, and leaves it at a later position.
 * Every kept message carries its unfiltered window position, which names its synthetic tool calls.
 */
export function encodeOpenCodeWindowToCk(
    messages: readonly unknown[],
): ReturnType<typeof encodeOpenCodeMessagesToCk> {
    const positions: number[] = [];
    const kept = messages.filter(
        (message, i) => (i < 2 || !isRawCompactionSummaryMessage(message)) && positions.push(i + 1),
    );
    return encodeOpenCodeMessagesToCk(kept, positions);
}

function isRawCompactionSummaryMessage(message: unknown): boolean {
    return isRecord(message) && isRawCompactionSummaryInfo(message.info);
}

/**
 * OpenCode's message array as discovery reads it. Each hop is an own data read, so a planted
 * proxy, revoked proxy, or accessor reads as no id and none of its traps or getters runs.
 */
export function openCodeHostView(target: readonly unknown[]): TransformHostView {
    return {
        get length() {
            return target.length;
        },
        idAt: (index) => messageId(readOwnDataProperty(target, index)),
    };
}

/** OpenCode reports a message of the user once more when it has summed it up, so the newest alone does not do. */
const PROMPTS_KEPT = 8;

/** The lifetime signals of the instances whose plugin has begun to end; that end aborts its signal only behind its waits. */
const ending = new WeakSet<AbortSignal>();
/** Notes, as the first step of the plugin's end, that the instance of `lifetime` ends. */
export const pluginEnds = (lifetime: AbortSignal): unknown => ending.add(lifetime);
/** At a quit OpenCode reports the session idle and ends the plugin behind that: 3 ms behind, in seven quits of 1.19.6. */
export const STOP_TO_END_MS = 250;
const endsSoon = (signal?: AbortSignal): Promise<boolean> =>
    new Promise((resolve) => {
        const ends = (): boolean => signal !== undefined && (signal.aborted || ending.has(signal));
        setTimeout(() => resolve(ends()), STOP_TO_END_MS);
    });

/** The id of the newest message of the user in `messages`. */
function newestPromptId(messages: readonly unknown[]): string | undefined {
    const length = readOwnDataProperty(messages, "length");
    for (let index = typeof length === "number" ? length - 1 : -1; index >= 0; index -= 1) {
        const info = readOwnDataProperty(readOwnDataProperty(messages, index), "info");
        if (readOwnDataProperty(info, "role") !== "user") continue;
        const id = readOwnDataProperty(info, "id");
        return typeof id === "string" ? id : undefined;
    }
    return undefined;
}

/**
 * Takes each message of the daemon's own that another plugin has put back out of OpenCode's array, since the daemon writes
 * those anew. What reads the array behind this, the daemon included, takes each message in it for the host's. The look is at
 * the id alone. An array with a slot that cannot be read or written as plain data stays as it is; OpenCode hands out none.
 */
function takeOutOwn(target: unknown[]): void {
    if (publicationRejection(target, Number.POSITIVE_INFINITY)) return;
    const isOwn = (value: unknown) => messageId(value)?.startsWith(RESERVED_ID_PREFIX) === true;
    let at = 0;
    while (at < target.length && !isOwn(readOwnDataProperty(target, at))) at += 1;
    const given = at < target.length ? copyWindow(target, 0, target.length) : undefined;
    if (given)
        publishInPlace(
            target,
            given.filter((value) => !isOwn(value)),
            given,
            0,
        );
}

/**
 * A message of the daemon's that goes out with other parts than the daemon wrote, under an id of what it shows now: a digest
 * of the role and the parts, as the daemon makes its own. One of OpenCode's, or one without an id, stays as it is.
 */
function identifiedAnew(value: unknown): unknown {
    const message = value as MessageLike;
    if (!messageId(value)?.startsWith(RESERVED_ID_PREFIX)) return value;
    // By way of JSON, since an object that two parts share is written once alone otherwise.
    const shown = stableStringify(JSON.parse(JSON.stringify([message.info?.role, message.parts])));
    const id = RESERVED_ID_PREFIX + sha256Hex(shown).slice(0, 24);
    return { ...message, info: { ...message.info, id } };
}

/** How many refusals of a session are remembered as answered with room, the oldest going first. */
const REFUSALS_KEPT = 16;

export function createRustModeTransform(
    deps: RustModeTransformDeps,
    options: RustModeTransformOptions,
): {
    /**
     * Resolves with the pass's outcome, or `undefined` where it says nothing of the session's requests: none was
     * sent, the array is for OpenCode's own summary call, or the user stopped the turn.
     */
    run: (
        sessionId: string,
        output: { messages: unknown[] },
    ) => Promise<TransformPassOutcome | undefined>;
    settle: TransformSessionClient["settle"];
    /** OpenCode is about to summarize the session: the next array it hands over is for that call. */
    compacting: (sessionId: string) => void;
    /** No compaction is under way, so a mark that no array has taken is void. */
    compactionOver: (sessionId: string) => void;
    /** The session's turn is over, or the user stopped it: its request waits for no summary. */
    turnOver: (sessionId: string) => void;
    /** OpenCode has reported a message of the user. */
    promptShown: (sessionId: string, messageId: string) => void;
    clearSession: (sessionId: string) => void;
    getState: (sessionId: string) => Readonly<RustSessionState>;
} {
    const client = createTransformSessionClient({
        moduleClient: options.moduleClient,
        projectRoot: options.projectRoot,
        retainedOutputBudgetBytes: options.retainedOutputBudgetBytes,
        unpagedTransformMaxBytes: options.unpagedTransformMaxBytes,
    });
    const turns = new Map<string, SyntheticTurnState>();
    /** Sessions whose next array is the head that OpenCode is about to summarize. */
    const summarizing = new Set<string>();
    /**
     * The refused requests that published passes have made room for, by model and row, the last one
     * first. One refusal makes room once: it stays the newest that ended while the ones behind it are
     * cancelled, and an undo of a later one makes it the newest again. The notes are bounded and in
     * memory alone, so a refusal whose note is gone can make room once more.
     */
    const madeRoomFor = new BoundedSessionMap<string[]>(RETAINED_OUTPUT_SESSION_CAPACITY);
    /** The digests of the stored parts of a session's first prompt, by the last read of each. */
    const storedDigests = new BoundedSessionMap<{ messageId: string; of: Map<string, string> }>(
        RETAINED_OUTPUT_SESSION_CAPACITY,
    );
    /** Behind a summary nothing but this look brings another plugin's text, so a read that fails takes the last answer. */
    const addedTo = (sessionId: string, target: unknown[]): AddedParts | undefined => {
        const known = storedDigests.get(sessionId);
        return findAddedParts(target, (messageId, shared, present) => {
            const last = known?.messageId === messageId ? [...known.of] : [];
            // Those of the parts that have left the prompt go.
            const of = new Map(last.filter(([partId]) => present.has(partId)));
            for (const partId of shared) {
                const data = storedPart(sessionId, messageId, partId);
                if (data !== null && typeof data === "object") of.set(partId, partDigest(data));
            }
            storedDigests.set(sessionId, { messageId, of });
            return of;
        });
    };
    /** The sessions whose last applied output went out as a subagent's. */
    const servedAsSubagent = new BoundedSessionMap<boolean>(RETAINED_OUTPUT_SESSION_CAPACITY);
    /** The pass of each session that is under way. */
    const running = new Map<
        string,
        { turn: AbortController; over: Promise<void>; prompt: string | undefined }
    >();
    /** The messages of the user that OpenCode reported last, newest first. */
    const shown = new BoundedSessionMap<string[]>(RETAINED_OUTPUT_SESSION_CAPACITY);
    const captureAdmission = options.captureAdmission ?? defaultTransformCaptureAdmission;
    const turnState = (sessionId: string): SyntheticTurnState => {
        let state = turns.get(sessionId);
        if (!state) {
            state = {
                syntheticTurnCount: 0,
                lastObservedUserMessageId: null,
                syntheticCascadeLogged: false,
            };
            turns.set(sessionId, state);
        }
        return state;
    };

    /** The pass source over OpenCode's `messages.transform` output array. */
    const passSource = (
        sessionId: string,
        output: { messages: unknown[] },
        target: unknown[],
        summarizes: boolean,
        turn: AbortSignal,
        lease: CaptureLease,
        added: AddedParts | undefined,
    ): TransformPassSource => {
        // The pass reads the first prompt without what another plugin put there, and puts that into what it publishes.
        // The array is as OpenCode gave it until then, so a pass that gives nothing leaves it whole.
        const slots = (start: number, end: number) => slotsWithout(added, target, start, end);
        const asRead = () => (added && slots(0, target.length)) ?? target;
        let model: PassModel | undefined;
        let preflightError: unknown;
        /** Whether an earlier try of this pass had its say: a request that waits for the daemon asks again at each try. */
        let isAgain = false;
        let resolvedContextLimit: number | undefined;
        let resolvedWindowGeometry: WindowGeometryResult | undefined;
        /** Whose session it is, as far as OpenCode has said by now. `preflight` can be what learns of its parent. */
        const sessionFlags = () => {
            const isSubagent = deps.isSubagentSession(sessionId);
            return {
                is_subagent: isSubagent,
                terse_text_compression_enabled:
                    !isSubagent && deps.terse_text_compressionTextCompression?.enabled === true,
            };
        };
        /** The refusal that this pass makes room for, by the attempt that was prepared last. */
        let refusal: string | undefined;
        let promptSent: (() => string | undefined) | undefined;
        /** Whether the session was a subagent's when this pass began. All that it prepares goes by that. */
        let beganAsSubagent: boolean | undefined;
        /** An event can name the parent while the pass waits, and then nothing of it is for this session. */
        const assertRole = (): void => {
            if (
                beganAsSubagent !== undefined &&
                deps.isSubagentSession(sessionId) !== beganAsSubagent
            )
                throw new PassDeclined(sessionId, "parent_learned");
        };
        const unreadNewest = (): PassDeclined => {
            resolvedContextLimit = undefined;
            resolvedWindowGeometry = undefined;
            return new PassDeclined(
                sessionId,
                "unsupported_source",
                "the newest messages outside the window cannot be read",
            );
        };
        /** The inspected tail, with the newest visible user row if it stands between the tail and the window. */
        const newestBehind = (end: number, inspectTail = false): unknown[] => {
            const length = readOwnDataProperty(target, "length");
            if (typeof length !== "number") throw unreadNewest();
            const isUsers = (index: number) =>
                readOwnDataProperty(
                    readOwnDataProperty(readOwnDataProperty(target, index), "info"),
                    "role",
                ) === "user";
            const from = Math.max(end, length - NEWEST_SLOTS);
            let prompt = length - 1;
            while (prompt >= end && !isUsers(prompt)) prompt -= 1;
            const lone = prompt >= end && prompt < from ? slots(prompt, prompt + 1) : [];
            const tail = slots(from, length);
            if (!lone || !tail) throw unreadNewest();
            // The client inspected the window and the tail but has not read this one prompt.
            // The fallback may know nothing of those reads, so admit its whole sample together.
            const unchecked = inspectTail ? [...lone, ...tail] : lone;
            if (unchecked.length > 0) {
                const read = inspectReferenceableMessages(unchecked, lease.aloneBytes, 0, false);
                if (!read.ok) throw unreadNewest();
                if (read.estimatedBytes > lease.remainingBytes)
                    throw new CaptureBudgetExceeded("newest messages", true);
            }
            return [...lone, ...tail];
        };
        const contextLimit = (
            members: readonly unknown[],
            end: number,
            inspectTail = false,
        ): number | undefined => {
            // Each attempt resolves afresh; a rediscovery rerun calls this again.
            preflightError = undefined;
            resolvedContextLimit = undefined;
            resolvedWindowGeometry = undefined;
            const newest = newestBehind(end, inspectTail);
            // A compaction can ask the model of its own agent, which no user row names.
            model =
                (summarizes ? undefined : lastUserModel(target, end - members.length)) ??
                modelFromMessages([...members, ...newest] as MessageLike[]);
            if (!model) {
                try {
                    model = findLastAssistantModelFromOpenCodeDb(sessionId) ?? undefined;
                } catch (error) {
                    preflightError = error;
                }
            }
            if (model) {
                try {
                    resolvedContextLimit = resolveTrustedContextLimit(
                        model.providerID,
                        model.modelID,
                        deps.modelLimits,
                    );
                    resolvedWindowGeometry = resolveContextWindowGeometry(
                        model.providerID,
                        model.modelID,
                        deps.modelLimits,
                    );
                } catch (error) {
                    preflightError ??= error;
                }
            }
            return resolvedContextLimit && resolvedContextLimit > 0
                ? resolvedContextLimit
                : undefined;
        };
        return {
            serializerProfile: "opencode-aisdk",
            invocationProfile: "opencode-heuristic",
            summarizes,
            host: openCodeHostView(target),
            async preflight() {
                // The root's own `then` and the built-in prototypes are refused before any await.
                const rootRejection = rootArrayRejection(target);
                if (rootRejection)
                    throw new PassDeclined(
                        sessionId,
                        "unsupported_source",
                        rejectionText(rootRejection),
                        rootRejection.reason === "prototype_accessor" ? "warn" : "debug",
                    );
                // The directory names the discovery route, reads no source, and records a host-reported `parentID` the subagent classification reads.
                const began = Date.now();
                if (isAgain) askRootAgain(deps, sessionId);
                isAgain = true;
                const directory = await resolveSessionDirectory(deps, sessionId);
                // The step's own five seconds, as the guidance call has them: see `askRootOnceMore`.
                await askRootOnceMore(deps, sessionId, began);
                if (deps.isSessionDeleted?.(sessionId)) {
                    deps.onSessionDeletedDuringPreflight?.(sessionId);
                    throw new PassDeclined(sessionId, "deleted");
                }
                if (deps.isInternalChildSession?.(sessionId))
                    throw new PassDeclined(sessionId, "internal_child");
                // A summary keeps what stands in its prompt, and another model can write it. A subagent's
                // session has no history here that OpenCode's own messages would lack.
                if (summarizes && deps.isSubagentSession(sessionId))
                    throw new PassDeclined(sessionId, "subagent_summary");
                beganAsSubagent ??= deps.isSubagentSession(sessionId);
                assertRole();
                return answeredSessionRoot(deps, sessionId, directory);
            },
            assertCurrent: assertRole,
            // What went out while the session was taken for the user's own is not for a subagent.
            get failOpen() {
                return (
                    !deps.isSubagentSession(sessionId) || servedAsSubagent.get(sessionId) === true
                );
            },
            readWindow: slots,
            sessionFlags,
            // The window ends at the cap only where Eidnara folds, since a fold moves the next one on.
            // An additive output omits no host message but an older compaction's summary, which the
            // daemon's codec leaves out.
            measure: () => (deps.compactionOff === true ? undefined : openCodeSlotSizes(asRead())),
            idOf: messageId,
            // OpenCode gives each of its messages an id. Those that the daemon puts ahead of them have one with a prefix
            // that is the daemon's alone, and a daemon of an earlier build gives them none.
            textAhead(value) {
                const parts = readOwnDataProperty(value, "parts");
                const isOwn = messageId(value)?.startsWith(RESERVED_ID_PREFIX) ?? true;
                if (!isOwn || !Array.isArray(parts)) return undefined;
                return parts.map((part) => readOwnDataProperty(part, "text") ?? "").join("");
            },
            // The copy shares nothing with the message, which is kept: a later plugin can write into what goes out.
            withTextAhead(value, text) {
                const message = value as MessageLike;
                const [part, ...others] = message.parts as { text?: unknown }[];
                if (others.length > 0) return undefined;
                const copy = structuredClone({ ...message, parts: [{ ...part, text }] });
                return part?.text === text ? copy : identifiedAnew(copy);
            },
            isRefused: () => refusal !== undefined,
            liveWindow: (start, end, hostLength) =>
                readOwnDataProperty(output, "messages") === target &&
                rootArrayRejection(target) === undefined &&
                target.length === hostLength &&
                // A pass is judged with the added parts, which can lie ahead of its window.
                (!added || hasItsBytes(added))
                    ? slots(start, end)
                    : undefined,
            userBytesAt: (index) => openCodeUserBytes(slots(index, index + 1)?.[0]),
            besideBytes: () => added?.bytes ?? 0,
            requestTokensAt: (index) =>
                openCodeRequestTokens(readOwnDataProperty(target, index), model),
            // The row of a compaction and its summary stand ahead of the messages that it keeps.
            isCompacted: () =>
                [0, 1].some(
                    (index) =>
                        readOwnDataProperty(
                            readOwnDataProperty(readOwnDataProperty(target, index), "info"),
                            "summary",
                        ) === true,
                ),
            waits: (wait) => deps.onSummaryWait?.(sessionId, wait),
            endsBehindStop: () => endsSoon(deps.lifetime),
            turn,
            longestInput() {
                // Failure paths can ask before any inspection. Refusal leaves the limit unknown.
                try {
                    const trusted = resolvedContextLimit ?? contextLimit([], 0, true);
                    if (trusted === undefined) return undefined;
                    const { usableHard = 0, derivation } = resolvedWindowGeometry ?? {};
                    return Math.max(trusted, usableHard, derivation?.window ?? 0);
                } catch (error) {
                    if (error instanceof PassDeclined || error instanceof CaptureBudgetExceeded)
                        return undefined;
                    throw error;
                }
            },
            askedModel: () => model && `${model.providerID}/${model.modelID}`,
            contextLimit,
            async prepare(members, assertCurrent, end) {
                const messages = [...members, ...newestBehind(end)] as MessageLike[];
                const reportedContextLimit =
                    resolvedContextLimit && resolvedContextLimit > 0
                        ? resolvedContextLimit
                        : undefined;
                const modelKey = model
                    ? piModelRefToCanonical(resolveModelKey(model.providerID, model.modelID) ?? "")
                    : null;
                const turn = turnState(sessionId);
                const syntheticTurn = observeSyntheticTurn(turn, messages);
                if (syntheticTurn && turn.syntheticTurnCount >= 3 && !turn.syntheticCascadeLogged) {
                    turn.syntheticCascadeLogged = true;
                    sessionLog.warn(
                        sessionId,
                        `rust synthetic-turn cascade: ${turn.syntheticTurnCount} consecutive synthetic user turns with no real user message`,
                    );
                }
                const usageEntry = deps.contextUsageMap.get(sessionId);
                const usage = usageEntry?.usage;
                const usageModel = usageEntry?.model;
                const sameModel =
                    model?.providerID === usageModel?.providerID &&
                    model?.modelID === usageModel?.modelID;
                const usageForWindow = sameModel ? usage : undefined;
                // Both verdicts come from the session's earliest persisted user row, never the window's first user; a missing database freezes fail-open, and an unpersisted row or a read error stays provisional and fails closed.
                let reduceAvailability = resolveEidnaraReduceAvailability(
                    sessionId,
                    !deps.reduceOff,
                    deps.isReduceTakenAway?.(),
                );
                const todoAvailability = resolveTodowriteAvailability(sessionId);
                const activeAgent = activeAgentFromMessages(messages);
                // OpenCode's own array is read, since a row can lie ahead of the window. The daemon saves
                // what a pass sends, so a summary's array, where no request may have ended, brings a 0.
                const byRows =
                    deps.compactionOff === true
                        ? undefined
                        : (sizeByRows(asRead(), model) ?? (summarizes ? { tokens: 0 } : undefined));
                // Every message read above is synchronous; the awaits below read nothing from the source, so a recheck precedes encoding.
                const systemPromptHash = deps.systemPromptHashFor(sessionId);
                const transformGeometry = transformGeometryForWire(resolvedWindowGeometry);
                assertCurrent();
                if (sessionFlags().is_subagent) {
                    reduceAvailability = await readSubagentReduceAvailability(
                        sessionId,
                        !deps.reduceOff,
                        deps.client,
                        activeAgent,
                        assertCurrent,
                    );
                }
                const toolPresent = reduceAvailability.frozen && reduceAvailability.callable;
                // Pass the module one bool combining the frozen map verdict and OpenCode's live permission decision.
                // Synthesis fails closed when host evidence is provisional or missing.
                const todoToolPresent = await resolveCombinedTodowriteVerdict(
                    deps,
                    sessionId,
                    activeAgent,
                    todoAvailability,
                );
                assertCurrent();
                if (preflightError) throw preflightError;
                // A percentage belongs to the answering model. The input count still measures text after a model switch.
                const sampledLimit =
                    usageForWindow && usageForWindow.percentage > 0
                        ? Math.round(usageForWindow.inputTokens / (usageForWindow.percentage / 100))
                        : undefined;
                const contextLimit =
                    reportedContextLimit ??
                    sampledLimit ??
                    (usage && !sameModel ? 0 : DEFAULT_CONTEXT_LIMIT);
                const threshold = resolveExecuteThreshold(
                    deps.executeThresholdPercentage ?? 65,
                    modelKey ?? undefined,
                    65,
                    { tokensConfig: deps.executeThresholdTokens, contextLimit },
                );
                const historyBudgetTokens = resolveHistoryBudgetTokens(
                    deps.historyBudgetPercentage,
                    usageForWindow ?? { percentage: 0, inputTokens: 0 },
                    deps.executeThresholdPercentage,
                    modelKey ?? undefined,
                    deps.executeThresholdTokens,
                    resolvedContextLimit,
                );
                const midTurn = isMidTurn(deps, sessionId);
                const requestObservedAtMs = Date.now();
                const passInputs: Record<string, unknown> = {
                    effective_execute_threshold: threshold,
                    memory_enabled: deps.memoryEnabled,
                    auto_search_enabled: deps.autoSearch?.enabled ?? true,
                    auto_search_score_threshold: deps.autoSearch?.scoreThreshold ?? 0.6,
                    auto_search_min_prompt_chars: deps.autoSearch?.minPromptChars ?? 20,
                    history_budget_tokens: historyBudgetTokens,
                    clear_reasoning_age: deps.clearReasoningAge,
                    // Whose session it is comes from `sessionFlags`, over these fields.
                    terse_text_compression_min_chars:
                        deps.terse_text_compressionTextCompression?.minChars ?? 500,
                    cache_ttl: resolveCacheTtl(deps.cacheTtl, modelKey ?? undefined),
                    tool_present: toolPresent,
                    todo_tool_present: todoToolPresent,
                    ...promptSurfaceWireFields(
                        deps.promptSurfaceRuntime,
                        deps.promptSurface,
                        modelKey,
                    ),
                    protected_tags: deps.protectedTags ?? DEFAULT_PROTECTED_TAGS,
                };
                let tokens = usage?.inputTokens ?? byRows?.tokens;
                let usageLimit = contextLimit;
                refusal = undefined;
                if (byRows?.refusedId !== undefined && !summarizes) {
                    const refused = `${model?.providerID}/${model?.modelID}/${byRows.refusedId}`;
                    if (!madeRoomFor.get(sessionId)?.includes(refused)) {
                        refusal = refused;
                        const hard = Math.max(
                            contextLimit,
                            resolvedWindowGeometry?.usableHard ?? 0,
                        );
                        // A refusal proves overflow even for an unlisted model. Pair the synthetic
                        // sample with a fallback wall only for this pass, not for its history budget.
                        if (hard === 0) usageLimit = DEFAULT_CONTEXT_LIMIT;
                        // The daemon drops old tool output once for one sample of usage, so the id
                        // of the refused row makes the number, wherever the window begins.
                        tokens = (hard || usageLimit) + 1 + (fnv1a32(byRows.refusedId) % 1_000);
                    }
                }
                return {
                    fields: transformPassFields({
                        passInputs,
                        // The daemon keeps its persisted usage when the request carries none; a zero sample with a nonzero limit would replace it.
                        usage:
                            tokens === undefined
                                ? undefined
                                : passUsage({ inputTokens: tokens }, usageLimit),
                        prevResponseCacheUsage: prevResponseCacheUsage(usage),
                        geometry: transformGeometry,
                        modelKey: modelKey ?? null,
                        providerId: model?.providerID ?? null,
                        systemPromptHash,
                        midTurn,
                        prevResponseCompletedAtMs:
                            usageEntry?.lastResponseTime !== undefined &&
                            usageEntry.lastResponseTime > 0
                                ? usageEntry.lastResponseTime
                                : undefined,
                        requestObservedAtMs,
                    }),
                };
            },
            validateOutput: (values, boundaryId) =>
                assertNativeBoundary(values, sessionId, boundaryId),
            publicationRejection: (slots) => publicationRejection(target, slots),
            publish(values, window, boundaryIndex, end) {
                const rest = slots(end, target.length);
                if (!rest) return { detail: "a slot behind the window cannot be read" };
                const sent = [...values, ...rest];
                const own = [...window, ...rest];
                // Of OpenCode's own messages, since the daemon can put a tag ahead of a text.
                promptSent = () => {
                    const ids = new Set(sent.map(messageId));
                    return firstPrompt(own.filter((message) => ids.has(messageId(message))));
                };
                if (!added) return publishInPlace(target, sent, own, boundaryIndex);
                const written = [...sent];
                handOn(sent, added);
                for (const [at, message] of sent.entries())
                    if (message !== written[at]) sent[at] = identifiedAnew(message);
                const given = own.map((message) => (message === added.own ? added.whole : message));
                return publishInPlace(target, sent, given, boundaryIndex);
            },
            // A pass that was declined made no room, and neither did one of a session that OpenCode's own
            // compaction folds, so they use no refusal up.
            applied({ isWithoutHistory, boundary }) {
                servedAsSubagent.set(sessionId, beganAsSubagent === true);
                if (isWithoutHistory) deps.onNoHistory?.(sessionId, promptSent?.(), boundary?.mid);
                else if (!summarizes) deps.onHistory?.(sessionId);
                if (refusal === undefined || client.state(sessionId).nativeAuthority) return;
                const used = madeRoomFor.get(sessionId) ?? [];
                madeRoomFor.set(sessionId, [refusal, ...used].slice(0, REFUSALS_KEPT));
            },
        };
    };

    const run = async (
        sessionId: string,
        output: { messages: unknown[] },
    ): Promise<TransformPassOutcome | undefined> => {
        const summarizes = summarizing.delete(sessionId);
        const target = readOwnDataProperty(output, "messages") as unknown[];
        takeOutOwn(target);
        // OpenCode leaves its newest messages out of the array that it summarizes. A pass over that array would
        // show the daemon a session in which they are gone, and it would take summaries away for it. So the
        // array goes out as OpenCode cut it. The settings can say who folds ahead of the daemon, so only an
        // answer of the daemon's that leaves the folding to OpenCode makes the call a pass.
        if (summarizes && client.state(sessionId).nativeAuthority !== true) return undefined;
        const turn = new AbortController();
        // The plugin's end is nobody's stop of the turn, so its reason tells the two apart.
        const onDispose = (): void => turn.abort(HARNESS_ENDS);
        if (deps.lifetime?.aborted) onDispose();
        else deps.lifetime?.addEventListener("abort", onDispose);
        const { promise: over, resolve: isOver } = Promise.withResolvers<void>();
        // OpenCode leaves its newest prompts out of the array for a summary, so none of that array says whose turn it is.
        const pass = { turn, over, prompt: summarizes ? undefined : newestPromptId(target) };
        /** OpenCode sends the array as it is, and the next pass has to know of it. */
        const sendsOwn = (): void => {
            const length = readOwnDataProperty(target, "length");
            if (summarizes || typeof length !== "number") return;
            client.sentUnchanged(sessionId, messageId(readOwnDataProperty(target, length - 1)));
            deps.onUnprepared?.(sessionId);
        };
        try {
            // OpenCode goes on at once when the user stops a turn, and does not end this hook. So the next
            // prompt can come while the pass of the stopped one still has the session's place. Nobody needs
            // its answer any more, and this prompt would go out without Eidnara beside it. Each call to the
            // daemon ends at the stop. The reads of OpenCode that a pass can be at have two seconds each, and
            // the stopped one ends behind the read that it is at, since this prompt takes its place first.
            const stopped = running.get(sessionId);
            if (stopped?.turn.signal.aborted) {
                // Ahead of the wait, so that a stop of this prompt marks it, and the next one waits for it.
                running.set(sessionId, pass);
                captureAdmission.requestCancel(sessionId, `the turn of ${sessionId} was stopped`);
                await stopped.over;
                // A newer prompt has the place now, and nobody needs this one any more.
                if (running.get(sessionId) !== pass) return undefined;
            }
            // Ahead of the admission, so that a failure here leaves no lease behind.
            const added = addedTo(sessionId, target);
            const admission = captureAdmission.admit(sessionId);
            if ("declined" in admission) {
                // Global count exhaustion is a saturation signal; a same-session supersession is routine.
                sessionLog[admission.declined === "pass_count" ? "warn" : "debug"](
                    sessionId,
                    `rust transform declined before dispatch: ${admission.declined}`,
                );
                sendsOwn();
                return undefined;
            }
            const lease = admission.lease;
            const hostRejection = publicationRejection(target, 0);
            if (hostRejection !== null) {
                sessionLog.debug(
                    sessionId,
                    `rust transform declined before dispatch: host_container ${hostRejection}`,
                );
                sendsOwn();
                lease.release();
                return undefined;
            }
            running.set(sessionId, pass);
            const outcome = await client.run(
                sessionId,
                lease,
                passSource(sessionId, output, target, summarizes, turn.signal, lease, added),
            );
            const isOwn = outcome.kind === "declined" && !outcome.isWithoutHistory;
            if (summarizes || turn.signal.aborted) return undefined;
            if (isOwn) deps.onHistory?.(sessionId);
            return outcome;
        } finally {
            deps.lifetime?.removeEventListener("abort", onDispose);
            if (running.get(sessionId) === pass) running.delete(sessionId);
            isOver();
        }
    };

    return {
        run,
        settle: client.settle,
        compacting(sessionId) {
            summarizing.add(sessionId);
        },
        compactionOver(sessionId) {
            summarizing.delete(sessionId);
        },
        turnOver(sessionId) {
            const pass = running.get(sessionId);
            const prompts = shown.get(sessionId);
            // The report names the session alone. OpenCode reports in the order in which things happen, so one that
            // comes ahead of the message that this pass serves is of the turn before it. Where it has reported no
            // message of the session at all, nothing tells the two apart, and the report counts.
            if (pass?.prompt && prompts && !prompts.includes(pass.prompt)) return;
            pass?.turn.abort();
        },
        promptShown(sessionId, messageId) {
            const others = shown.get(sessionId)?.filter((id) => id !== messageId) ?? [];
            shown.set(sessionId, [messageId, ...others].slice(0, PROMPTS_KEPT));
        },
        clearSession(sessionId: string): void {
            // The root that `run` used. Where none did, or another process went by the other one, the roots below take in both.
            const projectRoot =
                client.clear(sessionId) ?? options.projectRoot ?? knownSessionRoot(deps, sessionId);
            const roots = deletionRoots(deps, sessionId, projectRoot);
            turns.delete(sessionId);
            shown.delete(sessionId);
            summarizing.delete(sessionId);
            madeRoomFor.delete(sessionId);
            storedDigests.delete(sessionId);
            servedAsSubagent.delete(sessionId);
            captureAdmission.requestCancel(sessionId, `rust session ${sessionId} cleared`);
            // Route close asks the host to settle active work within its close budget before deletion acquires the lane; cleanup closes the replacement route.
            const { moduleClient } = options;
            moduleClient.closeSession?.(sessionId);
            let earlier: Promise<void> | undefined;
            for (const root of roots) {
                earlier = deleteDaemonSession(moduleClient, sessionId, root, earlier);
                earlier.catch((error) => {
                    sessionLog.warn(sessionId, "rust module session deletion failed:", error);
                });
            }
        },
        getState(sessionId: string): Readonly<RustSessionState> {
            return { ...client.state(sessionId), ...turnState(sessionId) };
        },
    };
}

export const __rustModeTransformTest = {
    RETAINED_OUTPUT_SESSION_CAPACITY,
    RETAINED_OUTPUT_BUDGET_BYTES,
    RetainedOutputs,
    applyTransformRecipe,
    buildTransformBody,
    transformGeometryForWire,
    formatRustPassLog,
    isTransformPageAttemptMismatch,
    createRustModeTransform,
};
