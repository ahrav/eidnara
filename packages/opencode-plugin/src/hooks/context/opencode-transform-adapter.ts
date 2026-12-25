/**
 * The OpenCode adapter over the transform session client. It owns what only OpenCode has: the
 * `messages.transform` output array it captures and publishes into in place (#824 D21), the
 * session directory, and the OpenCode database reads behind the pass inputs (model, mid-turn
 * state, and the first-user tool policy of #824 D23). Every transform protocol step runs in
 * `transform-session-client`.
 */

import { DEFAULT_PROTECTED_TAGS } from "../../features/context/defaults";
import type { BoundedSessionMap } from "../../shared/bounded-session-map";
import { piModelRefToCanonical } from "../../shared/harness-provider-map";
import { sessionLog } from "../../shared/logger";
import type { PromptSurfaceConfig } from "../../shared/prompt-surface";
import {
    type PromptSurfaceRuntime,
    promptSurfaceWireFields,
} from "../../shared/prompt-surface-runtime";
import type { WindowGeometryResult } from "../../shared/window-geometry";
import {
    resolveEidnaraReduceAvailability,
    resolveTodowriteAvailability,
    type ToolAvailabilityVerdict,
    todowritePermissionDenied,
} from "./eidnara-reduce-availability";
import type { ContextUsageEntry } from "./event-handler";
import type { ContextUsage } from "./event-payloads";
import {
    resolveCacheTtl,
    resolveContextWindowGeometry,
    resolveExecuteThreshold,
    resolveModelKey,
    resolveTrustedContextLimit,
} from "./event-resolvers";
import { encodeOpenCodeMessagesToCk } from "./module-wire";
import { findLastAssistantModelFromOpenCodeDb, isMidTurn } from "./read-session-db";
import { isRawCompactionSummaryInfo } from "./read-session-raw";
import type { SummaryWait } from "./request-ahead";
import {
    knownSessionDirectory,
    resolveSessionDirectory,
    type SessionDirectoryDeps,
} from "./session-directory";
import type { MessageLike } from "./tag-content-primitives";
import {
    copyWindow,
    defaultTransformCaptureAdmission,
    messageId,
    readOwnDataProperty,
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
    autoSearch?: { enabled: boolean; scoreThreshold: number; minPromptChars: number };
    cacheTtl: string | Record<string, string>;
    compactionOff?: boolean;
    /** Called when a request of the session begins to wait for a running summary, and when that wait ended without it. */
    onSummaryWait?: (sessionId: string, wait: SummaryWait) => void;
    isSubagentSession: (sessionId: string) => boolean;
    systemPromptHashFor: (sessionId: string) => string;
    /** A session deleted while its directory resolved declines without dispatch. */
    isSessionDeleted?: (sessionId: string) => boolean;
    onSessionDeletedDuringPreflight?: (sessionId: string) => void;
    /** Hidden `eidnara-` children run Eidnara's own prompts and receive no transform. */
    isInternalChildSession?: (sessionId: string) => boolean;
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

function modelFromMessages(
    messages: MessageLike[],
): { providerID: string; modelID: string } | undefined {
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

function loadContextUsage(
    deps: RustModeTransformDeps,
    sessionId: string,
): ContextUsage | undefined {
    return deps.contextUsageMap.get(sessionId)?.usage;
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
 * (`__fixtures__/opencode-codec-parity.json`); a pass sends the native window alone. Compaction
 * summary rows leave the window, and every kept message carries its unfiltered window position,
 * which names its synthetic tool calls.
 */
export function encodeOpenCodeWindowToCk(
    messages: readonly unknown[],
): ReturnType<typeof encodeOpenCodeMessagesToCk> {
    const positions: number[] = [];
    const kept = messages.filter(
        (message, i) => !isRawCompactionSummaryMessage(message) && positions.push(i + 1),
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

export function createRustModeTransform(
    deps: RustModeTransformDeps,
    options: RustModeTransformOptions,
): {
    /** Resolves with the pass's outcome, or `undefined` for one declined before it was sent. */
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
    /** The pass of each session that is under way. */
    const running = new Map<
        string,
        { turn: AbortController; over: Promise<void>; waits: boolean }
    >();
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
        pass: { readonly turn: AbortController; waits: boolean },
    ): TransformPassSource => {
        let model: { providerID: string; modelID: string } | undefined;
        let preflightError: unknown;
        let resolvedContextLimit: number | undefined;
        let resolvedWindowGeometry: WindowGeometryResult | undefined;
        /** The captured window and the newest messages behind it, so that the last one is the newest. */
        const throughNewest = (members: readonly unknown[], end: number): MessageLike[] => {
            const from = Math.max(end, target.length - NEWEST_SLOTS);
            return [
                ...members,
                ...(copyWindow(target, from, target.length) ?? []),
            ] as MessageLike[];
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
                        `${rootRejection.reason} at ${rootRejection.path}`,
                        rootRejection.reason === "prototype_accessor" ? "warn" : "debug",
                    );
                // The directory names the discovery route, reads no source, and records a host-reported `parentID` the subagent classification reads.
                const directory = await resolveSessionDirectory(deps, sessionId);
                if (deps.isSessionDeleted?.(sessionId)) {
                    deps.onSessionDeletedDuringPreflight?.(sessionId);
                    throw new PassDeclined(sessionId, "deleted");
                }
                if (deps.isInternalChildSession?.(sessionId))
                    throw new PassDeclined(sessionId, "internal_child");
                return directory;
            },
            readWindow: (start, end) => copyWindow(target, start, end),
            // The window ends at the cap only while Eidnara folds: nothing moves it on otherwise.
            ...(deps.compactionOff === true ? {} : { measure: () => openCodeSlotSizes(target) }),
            idOf: messageId,
            liveWindow: (start, end, hostLength) =>
                readOwnDataProperty(output, "messages") === target &&
                rootArrayRejection(target) === undefined &&
                target.length === hostLength
                    ? copyWindow(target, start, end)
                    : undefined,
            userBytesAt: (index) => openCodeUserBytes(readOwnDataProperty(target, index)),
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
            waits(wait) {
                pass.waits = true;
                deps.onSummaryWait?.(sessionId, wait);
            },
            turn: pass.turn.signal,
            contextLimit(members, end) {
                // Each attempt resolves afresh; a rediscovery rerun calls this again.
                preflightError = undefined;
                resolvedContextLimit = undefined;
                resolvedWindowGeometry = undefined;
                model = modelFromMessages(throughNewest(members, end));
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
                        );
                        resolvedWindowGeometry = resolveContextWindowGeometry(
                            model.providerID,
                            model.modelID,
                        );
                    } catch (error) {
                        preflightError ??= error;
                    }
                }
                return resolvedContextLimit && resolvedContextLimit > 0
                    ? resolvedContextLimit
                    : undefined;
            },
            async prepare(members, assertCurrent, end) {
                const messages = throughNewest(members, end);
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
                const passUsageSnapshot = loadContextUsage(deps, sessionId);
                // Both verdicts come from the session's earliest persisted user row, never the window's first user; a missing database freezes fail-open, and an unpersisted row or a read error stays provisional and fails closed.
                const reduceAvailability = resolveEidnaraReduceAvailability(
                    sessionId,
                    deps.compactionOff !== true,
                );
                const todoAvailability = resolveTodowriteAvailability(sessionId);
                const toolPresent = reduceAvailability.frozen && reduceAvailability.callable;
                const activeAgent = activeAgentFromMessages(messages);
                // Every message read above is synchronous; the awaits below read nothing from the source, so a recheck precedes encoding.
                const isSubagent = deps.isSubagentSession(sessionId);
                const systemPromptHash = deps.systemPromptHashFor(sessionId);
                const transformGeometry = transformGeometryForWire(resolvedWindowGeometry);
                assertCurrent();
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
                const usage = passUsageSnapshot;
                // The usage sample's percentage was computed against `resolveContextLimit`, which substitutes the 128k default for a model models.dev cannot name, so inverting it recovers that default rather than a host report.
                const contextLimit =
                    reportedContextLimit ??
                    (usage && usage.percentage > 0
                        ? Math.round(usage.inputTokens / (usage.percentage / 100))
                        : 128_000);
                const threshold = resolveExecuteThreshold(
                    deps.executeThresholdPercentage ?? 65,
                    modelKey ?? undefined,
                    65,
                    { tokensConfig: deps.executeThresholdTokens, contextLimit },
                );
                const historyBudgetTokens = resolveHistoryBudgetTokens(
                    deps.historyBudgetPercentage,
                    usage ?? { percentage: 0, inputTokens: 0 },
                    deps.executeThresholdPercentage,
                    modelKey ?? undefined,
                    deps.executeThresholdTokens,
                    resolvedContextLimit,
                );
                const midTurn = isMidTurn(deps, sessionId);
                const requestObservedAtMs = Date.now();
                const passInputs: Record<string, unknown> = {
                    effective_execute_threshold: threshold,
                    auto_search_enabled: deps.autoSearch?.enabled ?? true,
                    auto_search_score_threshold: deps.autoSearch?.scoreThreshold ?? 0.6,
                    auto_search_min_prompt_chars: deps.autoSearch?.minPromptChars ?? 20,
                    history_budget_tokens: historyBudgetTokens,
                    clear_reasoning_age: deps.clearReasoningAge,
                    terse_text_compression_enabled:
                        !isSubagent && deps.terse_text_compressionTextCompression?.enabled === true,
                    terse_text_compression_min_chars:
                        deps.terse_text_compressionTextCompression?.minChars ?? 500,
                    cache_ttl: resolveCacheTtl(deps.cacheTtl, modelKey ?? undefined),
                    is_subagent: isSubagent,
                    tool_present: toolPresent,
                    todo_tool_present: todoToolPresent,
                    ...promptSurfaceWireFields(
                        deps.promptSurfaceRuntime,
                        deps.promptSurface,
                        modelKey,
                    ),
                    protected_tags: deps.protectedTags ?? DEFAULT_PROTECTED_TAGS,
                };
                const usageEntry = deps.contextUsageMap.get(sessionId);
                return {
                    fields: transformPassFields({
                        passInputs,
                        // The daemon keeps its persisted usage when the request carries none; a zero sample with a nonzero limit would replace it.
                        usage: usage ? passUsage(usage, contextLimit) : undefined,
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
                const rest = copyWindow(target, end, target.length);
                if (!rest) return { detail: "a slot behind the window cannot be read" };
                return publishInPlace(
                    target,
                    [...values, ...rest],
                    [...window, ...rest],
                    boundaryIndex,
                );
            },
        };
    };

    const run = async (
        sessionId: string,
        output: { messages: unknown[] },
    ): Promise<TransformPassOutcome | undefined> => {
        const summarizes = summarizing.delete(sessionId);
        // OpenCode goes on at once when the user stops a turn, and does not end this hook. So the next
        // prompt can come while the stopped request still gives up its wait and its place. A pass that
        // does not wait goes on to its answer, and nothing is held up behind it.
        const stopped = running.get(sessionId);
        if (stopped?.waits && stopped.turn.signal.aborted) await stopped.over;
        const admission = captureAdmission.admit(sessionId);
        if ("declined" in admission) {
            // Global count exhaustion is a saturation signal; a same-session supersession is routine.
            sessionLog[admission.declined === "pass_count" ? "warn" : "debug"](
                sessionId,
                `rust transform declined before dispatch: ${admission.declined}`,
            );
            return undefined;
        }
        const lease = admission.lease;
        const target = readOwnDataProperty(output, "messages") as unknown[];
        const hostRejection = publicationRejection(target, 0);
        if (hostRejection !== null) {
            sessionLog.debug(
                sessionId,
                `rust transform declined before dispatch: host_container ${hostRejection}`,
            );
            lease.release();
            return undefined;
        }
        const turn = new AbortController();
        const { promise: over, resolve: isOver } = Promise.withResolvers<void>();
        const pass = { turn, over, waits: false };
        running.set(sessionId, pass);
        try {
            return await client.run(
                sessionId,
                lease,
                passSource(sessionId, output, target, summarizes, pass),
            );
        } finally {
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
            running.get(sessionId)?.turn.abort();
        },
        clearSession(sessionId: string): void {
            // Without a `routeRoot`, the fallback is the root `run` would have used, so the daemon's durable state is still addressed.
            const projectRoot =
                client.clear(sessionId) ??
                options.projectRoot ??
                knownSessionDirectory(deps, sessionId);
            turns.delete(sessionId);
            summarizing.delete(sessionId);
            captureAdmission.requestCancel(sessionId, `rust session ${sessionId} cleared`);
            // Route close asks the host to settle active work within its close budget before deletion acquires the lane; cleanup closes the replacement route.
            options.moduleClient.closeSession?.(sessionId);
            if (options.moduleClient.deleteSession) {
                void options.moduleClient
                    .deleteSession(sessionId, projectRoot)
                    .catch((error) => {
                        sessionLog.warn(sessionId, "rust module session deletion failed:", error);
                    })
                    .finally(() => options.moduleClient.closeSession?.(sessionId));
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
