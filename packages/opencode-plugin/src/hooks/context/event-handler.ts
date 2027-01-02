import { detectOverflow, type OverflowDetection } from "../../features/context/overflow-detection";
import { clearWorkMetricsCarry, clearWorkMetricsCarryIfFolded } from "../../plugin/rpc-handlers";
import { clearSidebarSnapshotCache } from "../../plugin/sidebar-snapshot-cache";
import type { BoundedSessionMap } from "../../shared/bounded-session-map";
import { log, logFact, sessionLog } from "../../shared/logger";
import { type ModelLimits, refreshModelLimitsAfterAuthOnce } from "../../shared/models-dev-cache";
import { GO_BACK } from "../../shared/moved-address";
import { isRecord } from "../../shared/record-type-guard";
import { removeCompactionMarkerForSession } from "./compaction-marker-manager";
import {
    clearToolPermissionDenied,
    invalidateToolPermissionDenied,
} from "./eidnara-reduce-availability";
import {
    type ContextUsage,
    getEventSession,
    getMessageRemovedInfo,
    getMessageUpdatedAssistantInfo,
    getMessageUpdatedInfo,
    getSessionErrorInfo,
    getSessionProperties,
    type MessageUpdatedAssistantInfo,
} from "./event-payloads";
import { resolveSessionId, shareOfWindow } from "./event-resolvers";
import { type LiveSessionState, recordSession } from "./live-session-state";
import { findLastAssistantModelFromOpenCodeDb } from "./read-session-db";
import { invalidateTrueRawTokenCache } from "./read-session-true-raw-tokens";
import { isLengthRefusal, type Refusals } from "./refusals";

export interface ContextUsageEntry {
    usage: ContextUsage;
    updatedAt: number;
    lastResponseTime?: number;
    hasUsageTokens?: boolean;
    /** The model whose window `usage` was measured against; readers must not pair it with another model's limit. */
    model?: { providerID: string; modelID: string };
    /** The assistant message `usage` came from, so removing that message can discard the entry. */
    messageID?: string;
    /** The newest assistant response seen when it is later than `messageID` and has reported no usage tokens yet. */
    newestResponseID?: string;
}

/** Returns whether `messageID` predates the newest assistant response, with or without usage tokens, using the persisted response when in-memory state is unavailable. OpenCode message ids are time-ordered, so id order tracks response order. */
export function isOlderThanNewestResponse(
    contextUsageMap: BoundedSessionMap<ContextUsageEntry>,
    sessionId: string,
    messageID: string | undefined,
): boolean {
    if (!messageID) return false;
    const entry = contextUsageMap.get(sessionId);
    const newestResponseId =
        entry?.newestResponseID ??
        entry?.messageID ??
        findLastAssistantModelFromOpenCodeDb(sessionId)?.messageID;
    return newestResponseId !== undefined && messageID < newestResponseId;
}

export interface EventHandlerDeps {
    contextUsageMap: BoundedSessionMap<ContextUsageEntry>;
    onSessionCacheInvalidated?: (sessionId: string) => void;
    /**
     * A request of the session is over, or OpenCode sends the latest one again. `answered` is
     * `true` for an assistant message that ended by itself and for one that the user stopped.
     * OpenCode creates that message, `rowId`, ahead of the request, and can update it again once it
     * is complete.
     */
    onRequestOver?: (sessionId: string, answered: boolean, rowId?: string) => void;
    refusals?: Refusals;
    /** The provider refused the session's latest request as too long. Where that `isNew` no more, its message tells of it as well. */
    onRefusedForLength?: (sessionId: string, isNew: boolean) => void;
    /** Called with each answer whose use of the window is known, and where that is counted anew. */
    onUsage?: (sessionId: string) => void;
    /** No compaction of the session is under way. */
    onCompactionOver?: (sessionId: string) => void;
    /** The session's turn is over, or the user stopped it. */
    onTurnOver?: (sessionId: string) => void;
    /** Called with each message of the user that OpenCode reports, ahead of what it reports of the turn behind it. */
    onPromptShown?: (sessionId: string, messageId: string) => void;
    /** Fires when a message at or after the newest usage response is removed; `model` is the newest remaining persisted response's model, or `undefined` when none remains. */
    onNewestResponseRemoved?: (
        sessionId: string,
        model: { providerID: string; modelID: string } | undefined,
    ) => void;
    onSessionDeleted?: (sessionId: string, directory?: string) => void;
    /** The in-process client OpenCode hands the plugin; the post-auth model-limit re-warm reads provider metadata through it. */
    client?: unknown;
    /** This instance's model limits; without them every model counts with the default limit. */
    modelLimits?: ModelLimits;
    /**
     * `internalChildSessions` tracks `eidnara-` child sessions so transform and system-prompt hooks exempt them from the Eidnara pipeline.
     */
    internalChildSessions?: Set<string>;
    /** `subagentSessions` records every session that a record names with a non-empty `parentID`, in memory only. */
    subagentSessions?: Set<string>;
    /** What the session events say of each session; see `recordSession`. */
    sessionOrigins?: LiveSessionState["sessionOrigins"];
    deletedSessions?: LiveSessionState["deletedSessions"];
    namedDirectoryBySession?: Map<string, string>;
    sessionMetadataReadStateBySession?: LiveSessionState["sessionMetadataReadStateBySession"];
}

/** Shown once in a session that Eidnara folds: no compaction of OpenCode's follows a refusal there. */
export const REFUSED_FOR_LENGTH_NOTICE =
    "The model refused this request as too long. Your message is still in the session, so send a short one, " +
    'such as "go on": Eidnara tries to make room ahead of it, and a long session can need a second try. If ' +
    "that does not help, /eidnara-status says whether summaries fail here, and why. Or start a new session.";

/** The same for the terminals of other sessions, where no terminal shows the one that was refused. */
export const REFUSED_ELSEWHERE_NOTICE =
    "The model refused a request as too long. Your message is still in that session, so send a short one " +
    'there, such as "go on": Eidnara tries to make room ahead of it, and a long session can need a second ' +
    "try. If that does not help, /eidnara-status there says whether summaries fail, and why. Or start a new session.";

/** Once in a session that nothing compacts, while its conversation is still under the model's window. */
export const uncompactedNotice = (session: "this" | "one", place: string): string =>
    `Nothing compacts ${session} session: Eidnara can make no summary in it (/eidnara-status says why), and OpenCode's compaction.auto is false by ${place}. Type /compact ${session === "this" ? "now" : "there now"}, while the conversation still fits the model: OpenCode's summary takes the place of any that Eidnara made. To have OpenCode compact by itself, take that out there and restart OpenCode.`;

/** Both again where the daemon can make no summary for the session, or where the provider refused the key at the last run. */
export const REFUSED_UNFOLDED_NOTICE = `The model refused this request as too long, and Eidnara can make no summary in this session. ${GO_BACK} Your messages stay in this session.`;
export const REFUSED_UNFOLDED_ELSEWHERE_NOTICE = `The model refused a request as too long, and Eidnara can make no summary in that session. There ${GO_BACK} Your messages stay in that session.`;

/** Both again where the session's last summary run got no answer from its provider. A short message helps only once the provider answers again. */
export const REFUSED_NO_ANSWER_NOTICE =
    "The model refused this request as too long, and the last try to summarize gave no answer from its provider. " +
    `Send a short message, such as "go on", once the provider answers again. Until then ${GO_BACK}`;
export const REFUSED_NO_ANSWER_ELSEWHERE_NOTICE =
    "The model refused a request as too long, and the last try to summarize gave no answer from its provider. " +
    `Send a short message there, such as "go on", once the provider answers again. Until then ${GO_BACK}`;

/**
 * An error of OpenCode's own is `{ name, data }`, and one with another name can quote the words of a
 * refusal. Those in `detection` serve an error that OpenCode gave no name.
 */
function isRefusedForLength(error: unknown, detection: OverflowDetection): boolean {
    if (isRecord(error) && typeof error.name === "string" && isRecord(error.data))
        return isLengthRefusal(error);
    return detection.isOverflow;
}

/** The next request can be a rebuilt one, so the session's injection cache is stale. */
function invalidateOnOverflow(
    deps: EventHandlerDeps,
    sessionId: string,
    error: unknown,
    via: string,
    info?: MessageUpdatedAssistantInfo,
): void {
    const detection = detectOverflow(error);
    const refused = isRefusedForLength(error, detection);
    if (!detection.isOverflow && !refused) return;
    sessionLog.warn(
        sessionId,
        `overflow detected via ${via}: reportedLimit=${detection.reportedLimit ?? "unknown"} provenance=${detection.reportedLimitProvenance ?? "n/a"} pattern=${detection.matchedPattern ?? "n/a"}`,
    );
    logFact("overflow", { reported_limit: detection.reportedLimit }, sessionId);
    deps.onSessionCacheInvalidated?.(sessionId);
    // The summary of a compaction is no request of the conversation. A fork copies messages with their
    // times, so one that is older than its session by the clock is taken for a copy.
    const sessionCreatedAt = deps.sessionOrigins?.peek(sessionId);
    const isCopy =
        typeof sessionCreatedAt === "number" && (info?.createdAt ?? Infinity) < sessionCreatedAt;
    if (!refused || info?.summary || isCopy) return;
    const isNew = deps.refusals?.refuse(sessionId, info?.messageID);
    if (isNew || info?.messageID) deps.onRefusedForLength?.(sessionId, isNew === true);
}

/**
 * Whether a completed assistant message ended by itself or was stopped by the user. OpenCode
 * completes the message of an overflow with no `finish` and no error, and a refusal by the provider
 * or a reason it does not know has a `finish` of its own.
 */
function answers(info: { finish?: string | undefined; error?: unknown }): boolean {
    if (info.error !== undefined && info.error !== null)
        return isRecord(info.error) && info.error.name === "MessageAbortedError";
    return info.finish === "stop" || info.finish === "tool-calls";
}

/**
 * Counts the share of each held usage anew, for limits that have just come: one that a poll recovered from
 * OpenCode's database, and those of the other sessions, as well as the one whose answer asked for them.
 */
function countAnew(usages: BoundedSessionMap<ContextUsageEntry>, limits: ModelLimits): void {
    for (const [, entry] of usages.entries()) {
        if (!entry.model) continue;
        const percentage = shareOfWindow(entry.usage.inputTokens, entry.model, limits);
        // A pass can hold the usage object, so it is replaced and not changed.
        entry.usage = { ...entry.usage, percentage };
    }
}

export function createEventHandler(deps: EventHandlerDeps) {
    const { modelLimits, contextUsageMap } = deps;
    if (modelLimits)
        modelLimits.onApplied = () => {
            countAnew(contextUsageMap, modelLimits);
            // A read can move an entry to the end, so the list is taken first.
            for (const [sessionId] of [...contextUsageMap.entries()]) deps.onUsage?.(sessionId);
        };
    return async (input: { event: { type: string; properties?: unknown } }): Promise<void> => {
        const properties = getSessionProperties(input.event.properties);

        if (input.event.type === "session.status") {
            const sessionId = resolveSessionId(properties);
            const status = isRecord(input.event.properties) && input.event.properties.status;
            if (sessionId && isRecord(status) && status.type === "retry")
                deps.onRequestOver?.(sessionId, false);
            return;
        }

        // A compaction that is called off, or that has nothing to summarize, ends with the idle
        // session alone. An error can be about something else in the session.
        if (input.event.type === "session.compacted" || input.event.type === "session.idle") {
            const sessionId = resolveSessionId(properties);
            if (sessionId) {
                deps.onCompactionOver?.(sessionId);
                deps.refusals?.compactionOver(sessionId);
            }
            if (sessionId && input.event.type === "session.idle") deps.onTurnOver?.(sessionId);
        }

        if (input.event.type === "session.updated") {
            const sessionId = resolveSessionId(properties);
            if (sessionId) invalidateToolPermissionDenied(sessionId);
            // OpenCode sends the whole session behind each prompt and command it has stored.
            const session = getEventSession(input.event.properties);
            if (session) recordSession(deps, session.id, session);
            return;
        }

        if (input.event.type === "session.created") {
            const session = getEventSession(input.event.properties);
            // Transform and system-prompt hooks exempt hidden `eidnara-` children; the sets are in memory only, and the session-directory read re-derives them after a restart.
            if (session && recordSession(deps, session.id, session).internalChild) {
                sessionLog.debug(
                    session.id,
                    `marked internal eidnara child (title="${session.title}"): exempt from transform + injection`,
                );
            }
            return;
        }

        if (input.event.type === "session.error") {
            const errInfo = getSessionErrorInfo(input.event.properties);
            if (!errInfo) {
                return;
            }
            if (isRecord(errInfo.error) && errInfo.error.name === "MessageAbortedError")
                deps.onTurnOver?.(errInfo.sessionID);
            try {
                invalidateOnOverflow(deps, errInfo.sessionID, errInfo.error, "session.error");
            } catch (error) {
                sessionLog.warn(errInfo.sessionID, "event session.error handling failed:", error);
            }
            return;
        }

        if (input.event.type === "message.updated") {
            const updated = getMessageUpdatedInfo(input.event.properties);
            if (!updated) {
                const sessionId = properties ? resolveSessionId(properties) : null;
                if (sessionId) {
                    sessionLog.debug(
                        sessionId,
                        "event message.updated: no message info extracted from event",
                    );
                } else {
                    log.debug(
                        "[eidnara] event message.updated: no message info extracted from event",
                    );
                }
                return;
            }

            if (updated.role === "user" && updated.messageID)
                deps.onPromptShown?.(updated.sessionID, updated.messageID);

            // Streaming, edited, or retried messages of any role carry stale cached token estimates; a missing message ID widens the invalidation to the whole session.
            invalidateTrueRawTokenCache({
                sessionId: updated.sessionID,
                messageId: updated.messageID,
                reason: "message.updated",
            });

            // Usage and overflow live on assistant messages only.
            const info = getMessageUpdatedAssistantInfo(input.event.properties);
            if (!info) {
                return;
            }

            // The summary of a compaction ends no request of the conversation.
            if (info.completedAt !== undefined && info.messageID && !info.summary) {
                deps.onRequestOver?.(info.sessionID, answers(info), info.messageID);
                // The message of an overflow ends with no `finish`, so any other end says that the request fitted.
                if (info.finish !== undefined && (info.error === undefined || info.error === null))
                    deps.refusals?.answer(info.sessionID, info.messageID);
            }

            // OpenCode may report overflow through `session.error` or the assistant message error; either can arrive first or be absent.
            if (info.error !== undefined && info.error !== null) {
                try {
                    invalidateOnOverflow(deps, info.sessionID, info.error, "message.updated", info);
                } catch (error) {
                    sessionLog.warn(
                        info.sessionID,
                        "event message.updated overflow handling failed:",
                        error,
                    );
                }
            }

            const now = Date.now();
            // An update to a row the work-metrics carry has already folded invalidates the carry.
            if (info.messageID) clearWorkMetricsCarryIfFolded(info.sessionID, info.messageID);
            // A summary measures OpenCode's own call. Its compaction can still fail, and the conversation then goes on from the response ahead of it.
            if (info.summary) return;
            const usageTokens = [
                info.tokens?.input,
                info.tokens?.cache?.read,
                info.tokens?.cache?.write,
            ];
            const hasUsageTokens = usageTokens.some(
                (value) => typeof value === "number" && value > 0,
            );

            sessionLog.debug(
                info.sessionID,
                `event message.updated: provider=${info.providerID} model=${info.modelID} hasUsageTokens=${hasUsageTokens} tokens.input=${info.tokens?.input} cache.read=${info.tokens?.cache?.read} cache.write=${info.tokens?.cache?.write}`,
            );

            if (!hasUsageTokens) {
                // A response without usage is still the newest response; an edit to an older row must not displace the live model or usage while it exists.
                const entry = deps.contextUsageMap.get(info.sessionID);
                if (
                    entry &&
                    info.messageID &&
                    !isOlderThanNewestResponse(deps.contextUsageMap, info.sessionID, info.messageID)
                ) {
                    entry.newestResponseID = info.messageID;
                }
                sessionLog.debug(
                    info.sessionID,
                    "event message.updated: skipping — no usage tokens",
                );
                return;
            }

            try {
                // An edit or retry of an older response updates that older row; its tokens must not replace the newest response's usage.
                if (
                    isOlderThanNewestResponse(deps.contextUsageMap, info.sessionID, info.messageID)
                ) {
                    sessionLog.debug(
                        info.sessionID,
                        `event message.updated: skipping — ${info.messageID} is older than the newest response`,
                    );
                    return;
                }
                const totalInputTokens =
                    (info.tokens?.input ?? 0) +
                    (info.tokens?.cache?.read ?? 0) +
                    (info.tokens?.cache?.write ?? 0);
                const model =
                    info.providerID && info.modelID
                        ? { providerID: info.providerID, modelID: info.modelID }
                        : undefined;
                const percentage = shareOfWindow(totalInputTokens, model, deps.modelLimits);
                sessionLog.debug(
                    info.sessionID,
                    `event message.updated: totalInputTokens=${totalInputTokens} percentage=${percentage.toFixed(1)}%`,
                );

                const cacheRead = info.tokens?.cache?.read;
                const cacheWrite = info.tokens?.cache?.write;
                const entry: ContextUsageEntry = {
                    usage: {
                        percentage,
                        inputTokens: totalInputTokens,
                        ...(typeof cacheRead === "number" && typeof cacheWrite === "number"
                            ? { cache: { readTokens: cacheRead, writeTokens: cacheWrite } }
                            : {}),
                    },
                    updatedAt: now,
                    lastResponseTime: now,
                    hasUsageTokens: true,
                    model,
                    messageID: info.messageID,
                };
                deps.contextUsageMap.set(info.sessionID, entry);
                deps.onUsage?.(info.sessionID);

                // The model limits re-warm once after the instance's first usage-bearing response so authenticated limits replace the startup catalog values.
                // The usage does not wait for them: `countAnew` runs over what is held once they are there.
                if (deps.client && deps.modelLimits) {
                    void refreshModelLimitsAfterAuthOnce(
                        deps.modelLimits,
                        deps.client as Parameters<typeof refreshModelLimitsAfterAuthOnce>[1],
                    );
                }
            } catch (error) {
                sessionLog.warn(
                    info.sessionID,
                    "event message.updated usage tracking failed:",
                    error,
                );
            }
            return;
        }

        if (input.event.type === "message.removed") {
            const info = getMessageRemovedInfo(input.event.properties);
            if (!info) {
                const sessionId = properties ? resolveSessionId(properties) : null;
                if (sessionId) {
                    sessionLog.debug(
                        sessionId,
                        "event message.removed: no message removal info extracted from event",
                    );
                } else {
                    log.debug(
                        "[eidnara] event message.removed: no message removal info extracted from event",
                    );
                }
                return;
            }

            sessionLog.debug(
                info.sessionID,
                `event message.removed: invalidating state for message ${info.messageID}`,
            );

            try {
                // Marker removal matches only plugin-owned rows by signature and is idempotent, so it runs on every removal without knowing whether the removed message was the marker boundary.
                removeCompactionMarkerForSession(info.sessionID);

                invalidateTrueRawTokenCache({
                    sessionId: info.sessionID,
                    messageId: info.messageID,
                    reason: "message.removed",
                });
                // The removed row may sit below the work-metrics watermark; the next poll re-reads the session.
                clearWorkMetricsCarry(info.sessionID);
                // Live usage describes one assistant response; once that response is gone, so is the usage, and the sticky snapshot must not restore it.
                if (deps.contextUsageMap.get(info.sessionID)?.messageID === info.messageID) {
                    deps.contextUsageMap.delete(info.sessionID);
                    clearSidebarSnapshotCache(info.sessionID);
                }
                // The live model follows every assistant response, including one with no usage tokens, so a removal at or after the newest usage response re-derives it from the newest remaining persisted response.
                if (
                    !isOlderThanNewestResponse(deps.contextUsageMap, info.sessionID, info.messageID)
                ) {
                    const remaining = findLastAssistantModelFromOpenCodeDb(info.sessionID);
                    const entry = deps.contextUsageMap.get(info.sessionID);
                    if (entry) {
                        entry.newestResponseID =
                            remaining && entry.messageID && remaining.messageID > entry.messageID
                                ? remaining.messageID
                                : undefined;
                    }
                    deps.onNewestResponseRemoved?.(
                        info.sessionID,
                        remaining
                            ? { providerID: remaining.providerID, modelID: remaining.modelID }
                            : undefined,
                    );
                }

                deps.onSessionCacheInvalidated?.(info.sessionID);
                sessionLog.debug(
                    info.sessionID,
                    "event message.removed: cleared session injection cache",
                );
            } catch (error) {
                sessionLog.warn(info.sessionID, "event message.removed cleanup failed:", error);
            }
            return;
        }

        if (input.event.type === "session.compacted") {
            const sessionId = resolveSessionId(properties);
            if (!sessionId) {
                return;
            }

            invalidateToolPermissionDenied(sessionId);

            // Native compaction deletes the boundary message, so the marker rows would otherwise be orphaned.
            try {
                removeCompactionMarkerForSession(sessionId);
            } catch (error) {
                sessionLog.warn(sessionId, "event session.compacted marker cleanup failed:", error);
            }
            invalidateTrueRawTokenCache({ sessionId, reason: "session.compacted" });
            // Compaction replaces the context the live usage measured, so the pre-compaction count must not carry over.
            deps.contextUsageMap.delete(sessionId);
            deps.refusals?.compacted(sessionId);
            clearSidebarSnapshotCache(sessionId);
            deps.onSessionCacheInvalidated?.(sessionId);
            return;
        }

        if (input.event.type === "session.deleted") {
            const sessionId = resolveSessionId(properties);
            if (!sessionId) {
                return;
            }
            clearToolPermissionDenied(sessionId);
            const eventDirectory =
                typeof properties?.info === "object" &&
                properties.info !== null &&
                "directory" in properties.info &&
                typeof properties.info.directory === "string" &&
                properties.info.directory.length > 0
                    ? properties.info.directory
                    : undefined;

            try {
                removeCompactionMarkerForSession(sessionId);
            } catch (error) {
                sessionLog.warn(sessionId, "event session.deleted marker cleanup failed:", error);
            }
            deps.onSessionCacheInvalidated?.(sessionId);
            deps.onSessionDeleted?.(sessionId, eventDirectory);
            deps.contextUsageMap.delete(sessionId);
            deps.refusals?.end(sessionId);
            deps.subagentSessions?.delete(sessionId);
            deps.internalChildSessions?.delete(sessionId);
            invalidateTrueRawTokenCache({ sessionId, reason: "session.deleted" });
            return;
        }
    };
}
