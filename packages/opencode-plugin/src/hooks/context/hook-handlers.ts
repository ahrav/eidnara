import { clearSessionPollCaches, clearWorkMetricsCarry } from "../../plugin/rpc-handlers";
import { clearSidebarSnapshotCache } from "../../plugin/sidebar-snapshot-cache";
import type { PluginContext } from "../../plugin/types";
import type { BoundedSessionMap } from "../../shared/bounded-session-map";
import { sessionLog } from "../../shared/logger";
import { HOST_SDK_READ_TIMEOUT_MS, withTimeout } from "../../shared/with-timeout";
import {
    resolveTodowriteAvailability,
    todowritePermissionDenied,
} from "./eidnara-reduce-availability";
import { type ContextUsageEntry, isOlderThanNewestResponse } from "./event-handler";
import { getMessageUpdatedAssistantInfo, getSessionProperties } from "./event-payloads";
import { resolveSessionId as resolveEventSessionId } from "./event-resolvers";
import { clearIgnoredMessages, flushIgnoredMessages } from "./send-session-notification";
import { normalizeTodoStateJson, wordOnList } from "./todo-view";

export type LiveModelBySession = Map<string, { providerID: string; modelID: string }>;
export type VariantBySession = Map<string, string | undefined>;
export type AgentBySession = Map<string, string>;

/**
 * Three separate sets keep three independent lifetimes apart; one shared
 * flag would let defer passes blocked by an in-progress history_summarizer keep
 * re-firing the same flush signal across multiple turns. Each set has
 * exactly one consumer and one lifetime.
 *
 * Producers add each session to every set whose consumer must react.
 * Consumers drain their sets after consuming the signal.
 */

/**
 * A `HistoryRefreshSessions` entry requires rebuilding `<session-history>` on the next pass.
 * `<session-history>` contains history_segments, facts, and memories in `message[0]`.
 * `prepareHistorySegmentInjection()` consumes `HistoryRefreshSessions` entries.
 * `prepareHistorySegmentInjection()` drains the entry after invocation, even when no rebuild occurs.
 *
 * `/eidnara-flush`, real variant changes, and system-prompt hash changes add sessions to `HistoryRefreshSessions`.
 * Explicit flush, recomp, variant, and system-prompt-hash refresh paths add sessions to `HistoryRefreshSessions`.
 * Background history_summarizer/compressor publications use DeferredHistoryRefreshSessions.
 *
 * The background compressor does not add sessions to `HistoryRefreshSessions`.
 * The background compressor's output waits for the next natural cache-bust pass.
 */
export type HistoryRefreshSessions = Set<string>;

/** `DeferredHistoryRefreshSessions` persists history-refresh signals from background history_summarizer and compressor publications. */
export type DeferredHistoryRefreshSessions = Set<string>;

/**
 * A `SystemPromptRefreshSessions` entry marks the session's next system-transform call as cache-busting: where the call
 * fetches the daemon's guidance it asks the daemon again, and the sticky date may advance.
 * `system-prompt-hash.ts` consumes the entries. It drains one behind a call that could settle the prompt's hash and raised no
 * refresh itself.
 *
 * `/eidnara-flush`, real variant changes, and system-prompt hash changes add sessions to `SystemPromptRefreshSessions`.
 *
 * HistorySummarizer, compressor, and recomp do not add sessions to `SystemPromptRefreshSessions`.
 * HistorySummarizer, compressor, and recomp change neither the guidance nor the date, so a refresh for them would cost a
 * needless call to the daemon.
 */
export type SystemPromptRefreshSessions = Set<string>;

/**
 * A `PendingMaterializationSessions` entry requires queued `eidnara_reduce` operations and heuristic cleanup to run.
 * The work remains pending when the current pass cannot safely run heuristics.
 * A history_segment run prevents heuristic execution.
 * `transform-postprocess-phase.ts` drains entries only after `shouldRunHeuristics` executes.
 * `PendingMaterializationSessions` entries survive blocked passes until materialization succeeds.
 *
 * `/eidnara-flush`, real variant changes, system-prompt hash changes, and explicit user refresh paths add sessions to `PendingMaterializationSessions`.
 * Background history_summarizer publications use DeferredMaterializationSessions.
 *
 * HistorySummarizer and recomp queue drops via `queueDropsForHistorySegmentalizedMessages`; the next safe pass must materialize them to prevent context accumulation.
 */
export type PendingMaterializationSessions = Set<string>;

/** `DeferredMaterializationSessions` persists deferred drop-materialization signals from background history_summarizer publication. */
export type DeferredMaterializationSessions = Set<string>;

export type LastHeuristicsTurnId = Map<string, string>;

export function createChatMessageHook(args: {
    checkpointUser?: (sessionId: string, output: unknown) => void;
    liveModelBySession: LiveModelBySession;
    variantBySession: VariantBySession;
    agentBySession: AgentBySession;
    upgradeReminder?: (sessionId: string) => Promise<void>;
}) {
    return async (
        input: {
            sessionID?: string;
            variant?: string;
            agent?: string;
            model?: { providerID?: string; modelID?: string };
        },
        output?: unknown,
    ) => {
        const sessionId = input.sessionID;
        if (!sessionId) return;

        if (args.upgradeReminder) {
            void args.upgradeReminder(sessionId);
        }

        if (input.model?.providerID && input.model.modelID) {
            args.liveModelBySession.set(sessionId, {
                providerID: input.model.providerID,
                modelID: input.model.modelID,
            });
        }

        args.variantBySession.set(sessionId, input.variant);
        if (input.agent) {
            args.agentBySession.set(sessionId, input.agent);
        }
        args.checkpointUser?.(sessionId, output);
    };
}

export function createEventHook(args: {
    /** Hears each update of a part of OpenCode's `question` tool, before anything is awaited. */
    checkpointAnswers?: (part: unknown) => void;
    checkpointMemory?: (sessionId: string) => Promise<void>;
    /** Hears of each session that OpenCode has created, and is not waited for. */
    drainForOpening?: (sessionId: string) => void;
    eventHandler: (input: { event: { type: string; properties?: unknown } }) => Promise<void>;
    contextUsageMap: BoundedSessionMap<ContextUsageEntry>;
    liveModelBySession: LiveModelBySession;
    variantBySession: VariantBySession;
    agentBySession: AgentBySession;
    /**
     * sessionDirectoryBySession caches resolved `session.directory` values from `client.session.get(...)`.
     * `session.deleted` clears `sessionDirectoryBySession` to prevent leaks.
     */
    sessionDirectoryBySession: Map<string, string>;
    /** `session.deleted` clears all signal sets to prevent leaks. */
    historyRefreshSessions: HistoryRefreshSessions;
    deferredHistoryRefreshSessions: DeferredHistoryRefreshSessions;
    systemPromptRefreshSessions: SystemPromptRefreshSessions;
    pendingMaterializationSessions: PendingMaterializationSessions;
    deferredMaterializationSessions: DeferredMaterializationSessions;
    lastHeuristicsTurnId: LastHeuristicsTurnId;
    commitSeenLastPass?: Map<string, boolean>;
    client: PluginContext["client"];
    protectedTags: number;
}) {
    return async (input: { event: { type: string; properties?: unknown } }) => {
        // Ahead of the first wait, so that an answer is in the session's line before a prompt whose hook
        // the host calls next. The part names its session; the v1 shape of the event does not.
        if (input.event.type === "message.part.updated") {
            const updated = input.event.properties as { part?: { tool?: unknown } } | undefined;
            if (updated?.part?.tool === "question") args.checkpointAnswers?.(updated.part);
        }
        await args.eventHandler(input);

        if (input.event.type === "message.updated") {
            const assistantInfo = getMessageUpdatedAssistantInfo(input.event.properties);
            // The turn's transform and tool calls changed daemon state after the last poll; the sidebar refresh this event triggers must read the daemon, not a status cached before them.
            if (assistantInfo) clearSessionPollCaches(assistantInfo.sessionID);
            // An edit of an older response must not move the live model off the newest response.
            // Neither must a summary, whose compactor can run on another model.
            if (
                assistantInfo?.providerID &&
                assistantInfo.modelID &&
                !assistantInfo.summary &&
                !isOlderThanNewestResponse(
                    args.contextUsageMap,
                    assistantInfo.sessionID,
                    assistantInfo.messageID,
                )
            ) {
                args.liveModelBySession.set(assistantInfo.sessionID, {
                    providerID: assistantInfo.providerID,
                    modelID: assistantInfo.modelID,
                });
            }
        }

        const properties = getSessionProperties(input.event.properties);
        const sessionId = resolveEventSessionId(properties);
        if (!sessionId) return;
        if (input.event.type === "session.created") args.drainForOpening?.(sessionId);
        if (input.event.type === "session.idle" || input.event.type === "session.compacted") {
            await args.checkpointMemory?.(sessionId);
        }

        if (input.event.type === "session.deleted") {
            args.liveModelBySession.delete(sessionId);
            args.variantBySession.delete(sessionId);
            args.agentBySession.delete(sessionId);
            args.sessionDirectoryBySession.delete(sessionId);
            args.historyRefreshSessions.delete(sessionId);
            args.deferredHistoryRefreshSessions.delete(sessionId);
            args.systemPromptRefreshSessions.delete(sessionId);
            args.pendingMaterializationSessions.delete(sessionId);
            args.deferredMaterializationSessions.delete(sessionId);
            args.lastHeuristicsTurnId.delete(sessionId);
            args.commitSeenLastPass?.delete(sessionId);
            clearIgnoredMessages(sessionId);
            clearSidebarSnapshotCache(sessionId);
            clearWorkMetricsCarry(sessionId);
            clearSessionPollCaches(sessionId);
        }

        if (input.event.type !== "session.deleted") {
            await flushIgnoredMessages(sessionId);
        }
    };
}

export function createCommandExecuteBeforeHook(commandHandler: {
    "command.execute.before": (
        input: import("./command-handler").CommandExecuteInput,
        output: import("./command-handler").CommandExecuteOutput,
        params: { agent?: string; variant?: string; providerId?: string; modelId?: string },
    ) => Promise<unknown>;
}) {
    return async (input: unknown, output: unknown) => {
        const typedInput = input as import("./command-handler").CommandExecuteInput & {
            agent?: string;
            variant?: string;
            providerID?: string;
            modelID?: string;
        };
        const params = {
            agent: typedInput.agent,
            variant: typedInput.variant,
            providerId: typedInput.providerID,
            modelId: typedInput.modelID,
        };
        return commandHandler["command.execute.before"](
            typedInput as import("./command-handler").CommandExecuteInput,
            output as import("./command-handler").CommandExecuteOutput,
            params,
        );
    };
}

export function createToolExecuteAfterHook(args: {
    /** Sessions that OpenCode named with a `parentID`; the hook skips task-list capture for them. */
    subagentSessions: ReadonlySet<string>;
    client?: PluginContext["client"];
    todoStateSet?: (input: {
        sessionId: string;
        stateJson: string;
        ownerMessageId: string;
    }) => Promise<unknown>;
}) {
    /** `output` is what the tool gave, as the model gets it, and what {@link wordOnList} says stands behind it there. */
    return async (input: unknown, output: { output?: unknown } | undefined, withholds: boolean) => {
        const typedInput = input as {
            tool?: string;
            sessionID?: string;
            args?: unknown;
            agent?: string;
        };
        if (!typedInput.sessionID || !typedInput.tool) {
            return;
        }

        await flushIgnoredMessages(typedInput.sessionID);

        if (typedInput.tool !== "todowrite") return;

        const todowriteVerdict = resolveTodowriteAvailability(typedInput.sessionID);
        if (todowriteVerdict.frozen && !todowriteVerdict.callable) return;
        const activeAgent = typedInput.agent || undefined;
        if (args.subagentSessions.has(typedInput.sessionID)) return;
        const todoArgs = typedInput.args as { todos?: unknown } | undefined;
        const todos = todoArgs?.todos;
        if (!Array.isArray(todos)) return;
        const normalizedTodos = normalizeTodoStateJson(todos);
        if (normalizedTodos === null) return;
        const { todoStateSet } = args;
        if (!todoStateSet) return;

        const todoSessionId = typedInput.sessionID;
        const rawArgs =
            typedInput.args && typeof typedInput.args === "object"
                ? (typedInput.args as Record<string, unknown>)
                : {};
        const ownerMessageId =
            (typeof rawArgs.owner_message_id === "string" && rawArgs.owner_message_id) ||
            (typeof rawArgs.message_id === "string" && rawArgs.message_id) ||
            (typeof (typedInput as { messageID?: unknown }).messageID === "string" &&
                (typedInput as { messageID: string }).messageID) ||
            (typeof (typedInput as { callID?: unknown }).callID === "string" &&
                (typedInput as { callID: string }).callID) ||
            typedInput.sessionID;
        const handIn = async () => {
            // Rules that could not be read deny it too. No later request brings the list of a denied tool.
            if (await todowritePermissionDenied(args.client, todoSessionId, activeAgent))
                throw new Error("todowrite is denied, or its rules were not read");
            await todoStateSet({
                sessionId: todoSessionId,
                stateJson: normalizedTodos,
                ownerMessageId,
            });
        };
        try {
            // The agent's step waits no longer than this. The list goes on to the daemon, which can store it.
            await withTimeout(handIn(), HOST_SDK_READ_TIMEOUT_MS, "no answer in time");
        } catch (error) {
            sessionLog(todoSessionId, "rust todo_state.set failed (ignored):", error);
            const word = wordOnList(error, withholds);
            if (word !== undefined && typeof output?.output === "string")
                output.output += `\n\n${word}`;
        }
    };
}
