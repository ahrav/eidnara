import { randomUUID } from "node:crypto";
import { setTimeout as delay } from "node:timers/promises";
import {
    contextResearcherOffText,
    isCompactionEnabled,
    isContextResearcherRunnable,
} from "../../config/agent-disable";
import {
    type ConfigAdmission,
    compactionOffText,
    emptyChainCause,
} from "../../config/fold-authority";
import type { MemoryOffSource } from "../../config/project-security";
import type { ContextResearcherConfig, HistorySummarizerConfig } from "../../config/schema/eidnara";
import {
    clearHookInitFailure,
    recordHookInitFailure,
} from "../../features/context/fail-closed-block";
import { resolveProjectIdentityForSession } from "../../features/context/project-identity";
import {
    type RustToolBackends,
    RustToolSessionDeletedError,
} from "../../plugin/rust-tool-backends";
import type { PluginContext } from "../../plugin/types";
import { BoundedSessionMap } from "../../shared/bounded-session-map";
import { createCommandLifetimes } from "../../shared/command-lifetimes";
import { projectConfigDisabled } from "../../shared/conflict-detector";
import type { PluginFoldAuthority } from "../../shared/fold-authority-status";
import { caughtField } from "../../shared/guarded-read";
import { isHostCallError } from "../../shared/host-client/errors";
import {
    type KernelStoreRefusal,
    SESSION_STATE_UNSUPPORTED_NOTICE,
} from "../../shared/host-lifecycle/start-notice";
import { errorFields } from "../../shared/log-facts";
import { flushLogger, log, logFact, sessionLog } from "../../shared/logger";
import {
    CAPTURE_MAX_AGE_MS,
    type CaptureMessage,
    type CaptureOffer,
    createMemoryCaptureCheckpoint,
    createMemoryCaptureDrain,
    FOREIGN_SESSION_ELSEWHERE_NOTICE,
    foreignSessionNotice,
    givenUpNotice,
    isSummarizerTurnedOff,
    type MemoryCaptureDrain,
    type MemoryCaptureScope,
    markEditorAttachments,
    markOpenCodeUntypedParts,
    memoryAutoCaptureEnabled,
    memoryExtractionNotice,
    NativeCaptureError,
    noticeUnreadText,
    openCodeCaptureMessages,
    openCodeLastFinalMessageId,
    openCodeMessagesSince,
    openCodeQuestionAnswers,
    refusesForeignSession,
    rejectedRepeatNotice,
    tellingOfTheSwitch,
} from "../../shared/memory-capture";
import { MEMORY_MARK_COMMAND } from "../../shared/memory-mark-command";
import { createModelLimits } from "../../shared/models-dev-cache";
import { normalizeSDKResponse } from "../../shared/normalize-sdk-response";
import { holdScreen, inTurn, type Turn } from "../../shared/notice-turn";
import { openCodeCommandWord } from "../../shared/opencode-command-word";
import type { PromptSurfaceConfig } from "../../shared/prompt-surface";
import type { PromptSurfaceRuntime } from "../../shared/prompt-surface-runtime";
import {
    ANSWER_WAIT_MS,
    answerSession,
    dropWaitingAnswers,
    isTuiConnected,
    notifySession,
} from "../../shared/rpc-notifications";
import { resendDeletions } from "../../shared/session-deletions";
import { HOST_SDK_READ_TIMEOUT_MS, withTimeout } from "../../shared/with-timeout";
import { summariesCall } from "../../tools/eidnara-search/session-summaries";
import { createEidnaraCommandHandler } from "./command-handler";
import { invalidateToolPermissionDenied } from "./eidnara-reduce-availability";
import {
    type ContextUsageEntry,
    createEventHandler,
    REFUSED_ELSEWHERE_NOTICE,
    REFUSED_FOR_LENGTH_NOTICE,
    REFUSED_UNFOLDED_ELSEWHERE_NOTICE,
    REFUSED_UNFOLDED_NOTICE,
} from "./event-handler";
import { createGuidanceFetcher } from "./guidance-fetch";
import {
    createChatMessageHook,
    createCommandExecuteBeforeHook,
    createEventHook,
    createToolExecuteAfterHook,
} from "./hook-handlers";
import { closeKernelSession, kernelClientResolver } from "./kernel-transport";
import {
    addBoundedSession,
    type LiveSessionState,
    MAX_LIVE_USAGE_SESSIONS,
    MAX_TRACKED_SESSIONS,
} from "./live-session-state";
import { openCodeMemoryCaptureExecutor } from "./memory-capture-native";
import { isCaptureNotUp } from "./not-up";
import {
    createRustModeTransform,
    NO_HISTORY_ELSEWHERE_NOTICE,
    noHistoryNotice,
} from "./opencode-transform-adapter";
import { findLastAssistantModelFromOpenCodeDb } from "./read-session-db";
import { createRefusals } from "./refusals";
import { isInVain, SUMMARY_WAIT_NOTICES, type SummaryWait } from "./request-ahead";
import { showHostToast, showKernelRefusal, type TuiToast } from "./send-session-notification";
import { resolveSessionDirectory, type SessionDirectoryResolver } from "./session-directory";
import { createSystemPromptHashHandler } from "./system-prompt-hash";
import type { MessageLike } from "./tag-content-primitives";
import { createTextCompleteHandler } from "./text-complete";
import { readOwnDataProperty } from "./transform-capture";
import {
    BARE_NOTICE,
    NOT_UP_NOTICE,
    OVER_LIMIT_NOTICE,
    type RustModeModuleClient,
    type TransformPassOutcome,
    UP_AGAIN_NOTICE,
} from "./transform-session-client";

export type { CommandExecuteInput, CommandExecuteOutput } from "./command-handler";

/** How long a prompt or a checkpoint waits for OpenCode to name its session, and how often it looks.
 * The two reads of a session end within five seconds, and its record comes behind every prompt. */
const nameWait = { forMs: 10_000, stepMs: 100 };
/** Tests shorten the wait. */
export const __nameWaitForTest = nameWait;

/** OpenCode's terminal ends the process so long behind the start of a quit. */
const QUIT_MS = 5_000;
/** How long the closes of a quit wait for the daemon to take what the user has typed; the steps behind it need the rest.
 * OpenCode 1.19.6 ends its instances one behind the other, so all of them share the wait of the first, which `began`. */
const closeWait = { forMs: 3_000, began: Number.NEGATIVE_INFINITY };
/** Tests set the wait. */
export const __closeWaitForTest = closeWait;

/** The commands' lines on their way to the daemon, of all instances, and whether a close has named each in the log. */
const linesOnTheirWay = new Set<{ isNamed: boolean }>();
/** Tests drop the lines of an earlier one that has left its offer open. */
export const __linesOnTheirWayForTest = linesOnTheirWay;
/**
 * Writes what a close can lose ahead of its wait. OpenCode can end during that, as by a second Ctrl-C, and a close that
 * hangs keeps the instances behind it from their own.
 */
function nameLinesOnTheirWay(): void {
    const lines = [...linesOnTheirWay].filter(({ isNamed }) => !isNamed);
    if (lines.length === 0) return;
    for (const line of lines) line.isNamed = true;
    log(
        `memory capture closes with a command's line on its way to the daemon (${lines.length} in all). ` +
            "One of which no later word stands here can be lost.",
    );
    flushLogger();
}

/** Long enough to copy a memory's id out of the toast that names it. */
const REPEATS_TOAST_MS = 30_000;
/** The list of memories is cut to a small terminal, and these stand ahead of it. */
const MAX_LISTED_REPEATS = 2;

export interface EidnaraDeps {
    client: PluginContext["client"];
    directory: string;
    onSessionCacheInvalidated?: (sessionId: string) => void;
    liveSessionState?: LiveSessionState;
    config: {
        protected_tags: number;
        /** User-level setting that lets a session started exactly in the canonical home directory use it as the project. */
        allow_home_project?: boolean;
        language?: string;
        toast_duration_ms?: number;
        clear_reasoning_age?: number;
        execute_threshold_percentage?: number | { default: number; [modelKey: string]: number };
        execute_threshold_tokens?: { default?: number; [modelKey: string]: number | undefined };
        cache_ttl: string | Record<string, string>;
        prompt_surface?: PromptSurfaceConfig;
        history_budget_percentage?: number;
        memory?: {
            enabled: boolean;
            auto_promote?: boolean;
            auto_capture?: boolean;
            injection_budget_tokens: number;
            auto_inject?: { enabled: boolean };
            auto_search?: {
                enabled: boolean;
                score_threshold: number;
                min_prompt_chars: number;
            };
        };
        context_researcher?: ContextResearcherConfig;
        /** Optional because Zod `.default()` supplies it in loaded configs. */
        system_prompt_injection?: { enabled: boolean; skip_signatures: string[] };
        terse_text_compression?: {
            enabled: boolean;
            min_chars: number;
        };
        memoryOffSources?: readonly MemoryOffSource[];
        host?: { connection_file: string };
        /** Compaction-off mode gate. Resolved ONCE here at the
         *  session-hook construction boundary via isCompactionEnabled; the
         *  resolved boolean is threaded to the transform phases. */
        compaction?: { enabled?: boolean };
        history_summarizer?: HistorySummarizerConfig;
    };
    /** The loader's word on the files that `config` came from. */
    admission: ConfigAdmission;
    /** Registration owns `promptSurfaceRuntime` and shares it with the tool registry. */
    promptSurfaceRuntime?: PromptSurfaceRuntime;
    foldAuthority: PluginFoldAuthority;
    /** The address of this plugin's file as OpenCode runs it; memory capture loads the plugin by it. */
    pluginUrl?: string;
    /** The daemon client the caller owns and disconnects; the hook never dials a transport of its own. */
    rustModeModuleClient: RustModeModuleClient;
    /** Aborted when the instance ends; the commands begin no kernel call behind that. */
    lifetime?: AbortSignal;
    /** The process's argument list, read once at load; `process.argv` where absent. */
    processArgv?: readonly string[];
}

/**
 * The transform receives no session id of its own; every message carries it in `info.sessionID`.
 * The read goes through own-data descriptors because the source guard has not run yet.
 */
function resolveSessionId(messages: readonly MessageLike[]): string | undefined {
    const sessionId = readOwnDataProperty(
        readOwnDataProperty(readOwnDataProperty(messages, "0"), "info"),
        "sessionID",
    );
    return typeof sessionId === "string" && sessionId.length > 0 ? sessionId : undefined;
}

/** The id of a message as OpenCode's `session.messages` lists it. */
function storedId(message: unknown): unknown {
    return (message as { info?: { id?: unknown } } | null)?.info?.id;
}

type Declined = Extract<TransformPassOutcome, { kind: "declined" }>;

/** The notice of one kind that each session was told or waits for. */
type Noticed = BoundedSessionMap<object>;

/**
 * Notes a notice for the session. The answer says whether it is still the one that is noted there: while it waits it can
 * be taken back, and another one noted in its place.
 */
function note(noticed: Noticed, sessionId: string): () => boolean {
    const own = {};
    noticed.set(sessionId, own);
    return () => noticed.peek(sessionId) === own;
}

export function createEidnaraHook(deps: EidnaraDeps) {
    const contextUsageMap =
        deps.liveSessionState?.contextUsageBySession ??
        new BoundedSessionMap<ContextUsageEntry>(MAX_LIVE_USAGE_SESSIONS);

    clearHookInitFailure();
    const projectPath = resolveProjectIdentityForSession(
        deps.directory,
        deps.config.allow_home_project,
    );
    if (!projectPath) {
        log("[eidnara] not binding a project identity for this directory");
        recordHookInitFailure({ type: "no_project" });
        return null;
    }

    const historyRefreshSessions =
        deps.liveSessionState?.historyRefreshSessions ?? new Set<string>();
    const deferredHistoryRefreshSessions =
        deps.liveSessionState?.deferredHistoryRefreshSessions ?? new Set<string>();
    const systemPromptRefreshSessions =
        deps.liveSessionState?.systemPromptRefreshSessions ?? new Set<string>();
    const pendingMaterializationSessions =
        deps.liveSessionState?.pendingMaterializationSessions ?? new Set<string>();
    const deferredMaterializationSessions =
        deps.liveSessionState?.deferredMaterializationSessions ?? new Set<string>();
    const lastHeuristicsTurnId = new Map<string, string>();
    const variantBySession =
        deps.liveSessionState?.variantBySession ?? new Map<string, string | undefined>();
    const liveModelBySession =
        deps.liveSessionState?.liveModelBySession ??
        new Map<string, { providerID: string; modelID: string }>();
    const agentBySession = deps.liveSessionState?.agentBySession ?? new Map<string, string>();
    const sessionDirectoryBySession =
        deps.liveSessionState?.sessionDirectoryBySession ?? new Map<string, string>();
    const namedDirectoryBySession =
        deps.liveSessionState?.namedDirectoryBySession ?? new Map<string, string>();
    const sessionMetadataReadStateBySession =
        deps.liveSessionState?.sessionMetadataReadStateBySession ?? new Map();
    const internalChildSessions = deps.liveSessionState?.internalChildSessions ?? new Set<string>();
    const subagentSessions = deps.liveSessionState?.subagentSessions ?? new Set<string>();
    const sessionOrigins =
        deps.liveSessionState?.sessionOrigins ??
        new BoundedSessionMap<string | number>(MAX_TRACKED_SESSIONS);
    // Sessions deleted in this process; a detached write that resolves after the deletion must not recreate daemon state for them.
    const deletedSessions = deps.liveSessionState?.deletedSessions ?? new Set<string>();
    const modelLimits = deps.liveSessionState?.modelLimits ?? createModelLimits(deps.directory);
    const standingNotices =
        deps.liveSessionState?.standingNotices ??
        new BoundedSessionMap<string>(MAX_TRACKED_SESSIONS);
    // One resolver serves the transform, the commands, the todo snapshots, and the ContextResearcher child, so every daemon call for a session shares one route root.
    const sessionDirectoryDeps = {
        client: deps.client,
        directory: deps.directory,
        sessionDirectoryBySession,
        namedDirectoryBySession,
        sessionMetadataReadStateBySession,
        subagentSessions,
        internalChildSessions,
        sessionOrigins,
        deletedSessions,
    };
    const sessionDirectoryFor: SessionDirectoryResolver = (sessionId, fallbackDirectory) =>
        resolveSessionDirectory(sessionDirectoryDeps, sessionId, fallbackDirectory);
    const commandLifetimes = createCommandLifetimes();
    const clearDeletedSessionRoutingState = (sessionId: string): void => {
        sessionDirectoryBySession.delete(sessionId);
        namedDirectoryBySession.delete(sessionId);
        sessionMetadataReadStateBySession.delete(sessionId);
        internalChildSessions.delete(sessionId);
        subagentSessions.delete(sessionId);
        sessionOrigins.delete(sessionId);
    };
    // isSubagentSession waits for sessionDirectoryFor because the directory read classifies restored child sessions.
    const isSubagentSession = async (sessionId: string): Promise<boolean> => {
        await sessionDirectoryFor(sessionId);
        if (deletedSessions.has(sessionId)) {
            clearDeletedSessionRoutingState(sessionId);
            return false;
        }
        return subagentSessions.has(sessionId);
    };
    const projectRootForLiveSession: SessionDirectoryResolver = async (
        sessionId,
        fallbackDirectory,
    ): Promise<string> => {
        if (deletedSessions.has(sessionId)) throw new RustToolSessionDeletedError();
        const projectRoot = await sessionDirectoryFor(sessionId, fallbackDirectory);
        if (deletedSessions.has(sessionId)) {
            clearDeletedSessionRoutingState(sessionId);
            throw new RustToolSessionDeletedError();
        }
        return projectRoot;
    };
    const projectRootForCommand = async (sessionId: string): Promise<string> => {
        const projectRoot = await sessionDirectoryFor(sessionId);
        if (deletedSessions.has(sessionId)) clearDeletedSessionRoutingState(sessionId);
        return projectRoot;
    };
    // A read that failed pins the launch directory, and one that comes later names another: then neither is certain.
    const namedProjectRoot = async (sessionId: string): Promise<string | undefined> => {
        const projectRoot = await projectRootForCommand(sessionId);
        return namedDirectoryBySession.get(sessionId) === projectRoot ? projectRoot : undefined;
    };

    /**
     * `resolveLiveModel` prefers entries in `liveModelBySession` populated by chat and event hooks.
     * It falls back to the last assistant model in OpenCode's SQLite DB when `/eidnara-status` runs
     * before any hook populates the map, and caches that result for later calls.
     */
    const resolveLiveModel = (
        sessionId: string,
    ): { providerID: string; modelID: string } | undefined => {
        const cached = liveModelBySession.get(sessionId);
        if (cached) return cached;
        const recovered = findLastAssistantModelFromOpenCodeDb(sessionId);
        if (recovered) {
            liveModelBySession.set(sessionId, recovered);
            return recovered;
        }
        return undefined;
    };

    // Compaction-off mode is resolved once here and threaded to every phase as a boolean.
    const compactionOff = !isCompactionEnabled(deps.config);
    const context_researcherConfig = isContextResearcherRunnable(deps.config)
        ? deps.config.context_researcher
        : undefined;
    const moduleClient = deps.rustModeModuleClient;
    const captureClient = tellingOfTheSwitch(
        moduleClient,
        deps.config,
        (notice, isFirst, holds) => {
            if (isFirst) log(notice());
            // No `told_ms` goes out then, so the daemon says it to the next terminal as well.
            if (isUnattended()) return false;
            return showCaptureWarning(notice, holds, 20_000);
        },
    );
    const captureCheckpoint = createMemoryCaptureCheckpoint(captureClient);
    // The names of this instance's commands, so that capture takes a part's mark only for one: those it
    // ran, and those the server lists, read once a transcript is to be offered.
    const knownCommands = new Set<string>();
    // The directories whose listing answered; another directory's listing is asked on its own.
    const listedDirectories = new BoundedSessionMap<true>(MAX_LIVE_USAGE_SESSIONS);
    /** Whether an editor runs this host. `opencode acp` sets the variable once its plugins have loaded, so it is read at
     * each message and each command, and never when the hook is made. */
    const servesEditor = (): boolean => process.env.OPENCODE_CLIENT === "acp";
    /** Whether nobody sees a toast of this process, whatever OpenCode answers to one. A run draws none. A server can be
     * without a terminal, also under a run that attaches to it, so there a terminal has to be connected now. */
    const isUnattended = (): boolean => untypedRun || (isServer() && !isTuiConnected());
    /** How capture reads user messages, at their arrival and at the idle checkpoint. */
    const captureSources = () => ({ commands: knownCommands, editor: servesEditor() });
    const listCommands = async (directory: string): Promise<void> => {
        if (listedDirectories.has(directory)) return;
        const listed = normalizeSDKResponse<unknown>(
            await withTimeout(
                Promise.resolve(deps.client.command.list({ query: { directory } } as never)),
                HOST_SDK_READ_TIMEOUT_MS,
                "command list read timed out",
            ),
            undefined,
            { preferResponseOnMissingData: true },
        );
        // An answer that is no list, an error envelope among them, is asked again.
        if (!Array.isArray(listed)) throw new Error("command list read failed");
        for (const command of listed) {
            const name = (command as { name?: unknown } | null)?.name;
            if (typeof name === "string") knownCommands.add(name);
        }
        listedDirectories.set(directory, true);
    };
    const executeCapture = openCodeMemoryCaptureExecutor(deps.client, deps.pluginUrl);
    /** One warning per project outage: the toast repeats only after that project's drain ends
     * with no work left. A checkpoint alone, a `pending` drain (retry backoff, another claimant),
     * or another project's recovery cannot re-arm it, or a persistent model outage would warn on
     * every eligible retry. Until it is told it stands for each of its `causes`: a session whose
     * messages were not read or offered, till a later checkpoint of that session is taken; a drain
     * that failed, till one ends with no work left; and a command's line, which is offered once. */
    const captureWarned = new Map<string, { isTold: boolean; causes: Set<string> }>();
    const [DRAIN, LINE] = ["drain", "line"];
    /** Without `holds` it does not wait for its turn. */
    const showCaptureWarning = (
        message: () => string,
        holds: (() => boolean) | undefined,
        duration?: number,
    ): Promise<boolean> => {
        const toast = (): TuiToast => ({
            title: "Eidnara memory capture",
            message: message(),
            variant: "warning",
            ...(duration === undefined ? {} : { duration }),
        });
        return showHostToast(deps.client, toast, holds && { isAhead: true, holds });
    };
    const warnCaptureIncomplete = (
        projectRoot: string,
        cause: string,
        sessionId: string,
        error: unknown,
    ): void => {
        const earlier = captureWarned.get(projectRoot);
        earlier?.causes.add(cause);
        if (earlier) return;
        const own = { isTold: false, causes: new Set([cause]) };
        captureWarned.set(projectRoot, own);
        const holds = () => captureWarned.get(projectRoot) === own;
        void showCaptureWarning(
            // The failure is the one that began the outage. Whether the session has a route is asked at the notice's turn.
            () =>
                isCaptureNotUp(moduleClient, sessionId, error)
                    ? "Not handed in for memory: Eidnara's daemon is still starting."
                    : "Capture incomplete. Some facts are not confirmed saved. See Eidnara logs.",
            holds,
        ).then((isShown) => {
            own.isTold = isShown;
            if (!isShown && holds()) captureWarned.delete(projectRoot);
        });
    };
    /** Takes back what is untold of `cause`, which was made good. */
    const endCaptureOutage = (projectRoot: string, cause: string): void => {
        const warned = captureWarned.get(projectRoot);
        if (warned === undefined || warned.isTold) return;
        if (warned.causes.delete(cause) && warned.causes.size === 0)
            captureWarned.delete(projectRoot);
    };
    /** Each project's failed extractions since its drain last ended with no work left. The daemon
     * keeps the messages of a failed extraction and gives them out again, up to its limits, so the
     * first two ask nothing of the user. The log has each. The third is told once, and leaves
     * `captureWarned` alone: a store that fails or a full queue behind it is another loss. */
    const failedExtractions = new Map<string, { count: number }>();
    const FAILED_EXTRACTIONS_TOLD = 3;
    /** The failures of a project, and whether they are still the ones that count: a drain that ends with no work left
     * takes them away, since the model has answered, and the next one begins anew. */
    const failuresOf = (projectRoot: string) => {
        const failed = failedExtractions.get(projectRoot) ?? { count: 0 };
        failedExtractions.set(projectRoot, failed);
        return { failed, holds: () => failedExtractions.get(projectRoot) === failed };
    };
    /** The rejected memories whose rules a session's user stated again, the newest first. The daemon
     * names each once, and the list of memories shows them until the session ends or this process. */
    const rejectedRepeats = new BoundedSessionMap<string[]>(MAX_LIVE_USAGE_SESSIONS);
    /** Sessions in whose terminal the user was told that their memory belongs to another folder: the refusal lasts, so it
     * is named once. Where the other terminals alone could be told, the first one that shows the session is told as well. */
    const foreignWarned: Noticed = new BoundedSessionMap(MAX_LIVE_USAGE_SESSIONS);
    const foreignWarnedElsewhere: Noticed = new BoundedSessionMap(MAX_LIVE_USAGE_SESSIONS);
    const warnForeignSession = (sessionId: string): void => {
        if (foreignWarned.has(sessionId)) return;
        const here = () => foreignSessionNotice("start a new session");
        const elsewhere = FOREIGN_SESSION_ELSEWHERE_NOTICE;
        noticeSessionOnce(sessionId, foreignWarned, here, foreignWarnedElsewhere, elsewhere, true);
    };
    // Model batches run detached from the idle checkpoint that schedules them, so the idle event
    // returns before any extraction work. One drain per completed turn sees the user's message
    // and the answer together.
    let isUnreadLogged = false;
    const memoryCaptureDrain = createMemoryCaptureDrain(captureClient, executeCapture, {
        onSettled: (scope, result) => {
            if (result === "pending") return;
            // What is told by now comes again with the next outage. An empty queue makes nothing good that never came there.
            if (captureWarned.get(scope.projectRoot)?.isTold)
                captureWarned.delete(scope.projectRoot);
            endCaptureOutage(scope.projectRoot, DRAIN);
            failedExtractions.delete(scope.projectRoot);
        },
        // This comes by itself. A row of the session would make an undo final that still waits, and a
        // dialog would take the keys from a user who types, so it is a toast that waits for the session.
        onRepeats: ({ sessionId }, memories, isAskedUnattended) => {
            const text = rejectedRepeatNotice(memories);
            sessionLog(sessionId, text);
            if (deletedSessions.has(sessionId)) return;
            const earlier = rejectedRepeats.get(sessionId) ?? [];
            const named = [...new Set([...memories, ...earlier])].slice(0, MAX_LISTED_REPEATS);
            rejectedRepeats.set(sessionId, named);
            // The daemon tells the next terminal of it.
            if (isAskedUnattended) return;
            const list = `/${MEMORY_MARK_COMMAND}`;
            let isShown = false;
            const holds = () => !isShown && rejectedRepeats.has(sessionId);
            const turn: Turn = { isAhead: false, holds };
            void inTurn(deps.client, turn, () => {
                // Until a terminal has said that it shows it, it has the screen for that answer alone.
                holdScreen(ANSWER_WAIT_MS);
                answerSession({
                    command: "rejected-rule",
                    sessionId,
                    type: "toast",
                    payload: {
                        message: `${text}\nYou find this again behind ${list}`,
                        variant: "warning",
                        duration: REPEATS_TOAST_MS,
                    },
                    onShown: () => {
                        isShown = true;
                        holdScreen(REPEATS_TOAST_MS);
                    },
                    // This one reaches every terminal of the server, so it quotes nothing. A loss can have come meanwhile, so
                    // it waits for a turn too.
                    onUnshown: () => {
                        const toast: TuiToast = {
                            title: "Eidnara memory",
                            message: `You stated a rule that you had taken out of memory, so it stays out. ${list} in that session names it and the way back.`,
                            variant: "warning",
                        };
                        void showHostToast(deps.client, toast, turn);
                    },
                });
                return true;
            });
        },
        onFailed: (scope, error, isLossTold) => {
            sessionLog.warn(scope.sessionId, "memory capture drain failed:", error);
            // The loss is told in one notice alone. Nothing is noted as told or counted here then, so a later failure is
            // told as if it were this one.
            if (isLossTold) return;
            if (!(error instanceof NativeCaptureError)) {
                warnCaptureIncomplete(scope.projectRoot, DRAIN, scope.sessionId, error);
                return;
            }
            const { failed, holds } = failuresOf(scope.projectRoot);
            failed.count += 1;
            if (failed.count !== FAILED_EXTRACTIONS_TOLD || captureWarned.has(scope.projectRoot))
                return;
            void showCaptureWarning(
                () =>
                    "Memory extraction keeps failing, so some facts are not saved yet. Eidnara tries again by itself, up to a limit. See Eidnara logs.",
                holds,
            );
        },
        onGivenUp: (scope, count, unopened, elsewhere, isAskedUnattended) => {
            const cause = emptyChainCause(deps.config.history_summarizer);
            const notice = givenUpNotice(count, unopened, elsewhere, cause);
            sessionLog.warn(scope.sessionId, `memory capture: ${notice}`);
            // The daemon tells the next terminal of it.
            if (isAskedUnattended) return;
            // The daemon gives the number out once, and no status shows it again. What waits is lost when the instance
            // ends, so this comes at once, and it stays long enough for its length.
            holdScreen(20_000);
            void showCaptureWarning(() => notice, undefined, 20_000);
        },
        onUnread: (scope, unread, isAskedUnattended) =>
            noticeUnreadText(
                { ...unread, isTurnedOff: isSummarizerTurnedOff(deps.config) },
                async (message) => {
                    // Each later answer says it again.
                    if (!isAskedUnattended || !isUnreadLogged) log.warn(`[eidnara] ${message}`);
                    isUnreadLogged = true;
                    if (isAskedUnattended) return false;
                    // It says more than the warning of the third failure, which is not told beside it.
                    const { failed, holds } = failuresOf(scope.projectRoot);
                    const earlier = failed.count;
                    failed.count = FAILED_EXTRACTIONS_TOLD;
                    const toast: TuiToast = {
                        title: "Eidnara memory",
                        message,
                        variant: "warning",
                        duration: 20_000,
                    };
                    const isShown = await showHostToast(deps.client, toast, {
                        isAhead: true,
                        holds,
                    });
                    // One that was not shown leaves the warning its turn.
                    if (!isShown) failed.count = earlier;
                    return isShown;
                },
            ),
    });
    const liveModelKey = (sessionId: string): string | undefined => {
        const model = resolveLiveModel(sessionId);
        return model ? `${model.providerID}/${model.modelID}` : undefined;
    };
    /** Each session's newest offer while it runs. It waits for the one ahead of it, so it covers them
     * all, and the map must drop none that still runs. */
    const pendingUserCaptures = new Map<string, Promise<unknown>>();
    /** Per session, `since`: the final message later checkpoints read past, the last one an idle
     * checkpoint offered or, behind a failed listing, the last one ahead of a command it left
     * unknown; and `waits`: how many checkpoints held it so. Once `CAPTURE_WAITS` have, the
     * session's later checkpoints pass every such command. A session the map drops waits again. */
    const captureWatermark = new BoundedSessionMap<{ since?: string; waits: number }>(
        MAX_LIVE_USAGE_SESSIONS,
    );
    const CAPTURE_WAITS = 2;
    /** Messages read back per later checkpoint before falling back to the whole transcript. */
    const CAPTURE_TAIL_MESSAGES = 32;
    /** Per session, where the next checkpoint reads from, wherever the watermark stands, since the
     * daemon did not take a typed answer or it was let go: from the message of its question on, or the
     * whole transcript, with no message named, behind the answers of several. Each such answer makes a
     * new entry, so an accepted checkpoint takes out only the one it began with. */
    const readAgainFrom = new BoundedSessionMap<{ messageId?: string }>(MAX_LIVE_USAGE_SESSIONS);
    const captureDisabled = (): boolean =>
        !memoryAutoCaptureEnabled(deps.config) ||
        // The private capture project is configured through its own `opencode.json`; without
        // project config layers the capture agent does not exist, so nothing is queued for it.
        projectConfigDisabled();
    /** Set as `closeMemoryCapture` begins; nothing new is offered from then on. */
    let isCaptureClosing = false;
    /** Set by `closeMemoryCapture` behind its wait; checkpoints that resume afterwards write nothing. */
    let captureClosed = false;
    /** Aborted by `closeMemoryCapture` behind its wait: a checkpoint's call that waits in the transport is never sent,
     * and one that was sent waits for its answer no longer. */
    const captureStop = new AbortController();
    /** Capture excludes deleted and child sessions. Callers re-check after `sessionDirectoryFor`
     * because that read can add `sessionId` to the child-session sets. */
    const excludedFromCapture = (sessionId: string): boolean =>
        deletedSessions.has(sessionId) ||
        subagentSessions.has(sessionId) ||
        internalChildSessions.has(sessionId) ||
        typeof sessionOrigins.peek(sessionId) === "string";
    /** When the session was created, once OpenCode has named it as the user's own. One that is not
     * named yet may be a subagent's, whose prompts are an agent's words. */
    const ownSessionCreatedAt = (sessionId: string): number | undefined => {
        const origin = sessionOrigins.peek(sessionId);
        return typeof origin === "number" ? origin : undefined;
    };
    /** `ownSessionCreatedAt`, once OpenCode has named the session, `stop` answers true or `until` has
     * passed. An event can name it meanwhile, and so can the second read of `sessionDirectoryFor`,
     * which is not awaited: while it hangs, the wait still ends in time. */
    const namedOwnSession = async (
        sessionId: string,
        until: number,
        stop: () => boolean,
    ): Promise<number | undefined> => {
        for (;;) {
            const createdAt = ownSessionCreatedAt(sessionId);
            if (createdAt !== undefined || stop() || Date.now() >= until) return createdAt;
            void sessionDirectoryFor(sessionId);
            await delay(nameWait.stepMs);
        }
    };
    /** The offers in hand, each until it ends. */
    const inHand = new Set<{ sessionId: string; messages: CaptureMessage[] }>();
    const unnamedSessionsLogged = new Set<string>();
    /** A checkpoint already sending batches stops at the next one once its session is gone or
     * capture has closed; a batch started after either would re-enqueue fenced text. The mark is
     * pinned per checkpoint because `deletedSessions` is bounded and can forget a deletion while
     * a long checkpoint is still running. */
    const checkpointMarks = new Map<string, Set<{ deleted: boolean }>>();
    const guardCheckpoint = (sessionId: string) => {
        const excluded = excludedFromCapture(sessionId);
        const mark = { deleted: deletedSessions.has(sessionId) };
        let marks = checkpointMarks.get(sessionId);
        if (!marks) checkpointMarks.set(sessionId, (marks = new Set()));
        marks.add(mark);
        const stop = (): boolean =>
            captureClosed || mark.deleted || excluded || excludedFromCapture(sessionId);
        /** Why `stop` answers true. */
        const stoppedBy = (): "deleted" | "closed" | "excluded" =>
            mark.deleted ? "deleted" : captureClosed ? "closed" : "excluded";
        const release = (): void => {
            marks?.delete(mark);
            if (marks?.size === 0) checkpointMarks.delete(sessionId);
        };
        return { stop, stoppedBy, release };
    };
    const markCheckpointsDeleted = (sessionId: string): void => {
        for (const mark of checkpointMarks.get(sessionId) ?? []) mark.deleted = true;
    };
    /** Runs `work` behind the session's earlier offers. */
    const inOrder = <T>(sessionId: string, work: () => Promise<T>): Promise<T> => {
        // Offers of one session run in order, so the newest promise covers every earlier one.
        const previous = pendingUserCaptures.get(sessionId);
        const pending = (async () => {
            await previous?.catch(() => undefined);
            return work();
        })();
        pendingUserCaptures.set(sessionId, pending);
        void pending
            .finally(() => {
                if (pendingUserCaptures.get(sessionId) === pending)
                    pendingUserCaptures.delete(sessionId);
            })
            .catch(() => undefined);
        return pending;
    };
    /** Whether `projectRoot` can be another folder than the session's while capture closes. Where OpenCode gives no answer,
     * as one that ends can, the session is taken for one of the folder in which OpenCode was started. */
    const isUnsureAtClose = (sessionId: string, projectRoot: string): boolean =>
        isCaptureClosing && namedDirectoryBySession.get(sessionId) !== projectRoot;
    /** Offers `messages` detached, behind the session's earlier offers, and answers the outcome. They
     * wait in hand for the session's name. `"unnamed"` says that they were let go without one: a
     * checkpoint of the named session reads them from the transcript. A command's line, whose caller
     * passes `offer`, is not there, and an agent posts none, so it asks for no name and waits only
     * for what was typed ahead of it. `"copied"` says that text written at `writtenAt` is older than
     * the session, so a fork copied it. */
    const offerUserMessages = (
        sessionId: string,
        messages: CaptureMessage[],
        { offer, writtenAt }: { offer?: CaptureOffer; writtenAt?: number } = {},
    ): Promise<
        "accepted" | "disabled" | "deleted" | "closed" | "excluded" | "unnamed" | "copied"
    > => {
        const until = Date.now() + nameWait.forMs;
        const entry = { sessionId, messages };
        inHand.add(entry);
        // The guard stands before the wait, so a deletion during it stops the offer.
        const guard = guardCheckpoint(sessionId);
        return inOrder(sessionId, async () => {
            try {
                if (guard.stop()) return guard.stoppedBy();
                const projectRoot = await sessionDirectoryFor(sessionId);
                const createdAt = offer ? 0 : await namedOwnSession(sessionId, until, guard.stop);
                if (guard.stop()) return guard.stoppedBy();
                if (createdAt === undefined) return "unnamed";
                if (isUnsureAtClose(sessionId, projectRoot)) return "closed";
                if (writtenAt !== undefined && writtenAt < createdAt) return "copied";
                const model = liveModelBySession.get(sessionId);
                const outcome = await captureCheckpoint({
                    sessionId,
                    projectRoot,
                    model: model ? `${model.providerID}/${model.modelID}` : undefined,
                    messages,
                    stop: guard.stop,
                    signal: captureStop.signal,
                    offer,
                });
                return outcome === "stopped" ? guard.stoppedBy() : outcome;
            } finally {
                guard.release();
                inHand.delete(entry);
            }
        });
    };
    /** Names a failure for the log by its kind, code, or class. Its message can quote the text that
     * was sent, and so can a code that the daemon's error carries. */
    const failureName = (error: unknown): string => {
        if (isHostCallError(error)) {
            const kind = caughtField(error, "kind");
            return `daemon call ${typeof kind === "string" ? kind : "failed, and does not say how"}`;
        }
        for (const member of ["code", "name"]) {
            const name = caughtField(error, member);
            if (typeof name === "string") return name;
        }
        return "unknown error";
    };
    /** The message of what a checkpoint threw. The handlers that ask have no caller that would catch a second error. */
    const failureMessage = (error: unknown): string => {
        const message = caughtField(error, "message");
        return typeof message === "string" ? message : "unknown error";
    };
    /** What each command's line that nothing was sent of yet says at a close. */
    const waitingLines = new Set<() => void>();
    /**
     * Offers the typed line of a command that runs in a subagent, as the user submits it. OpenCode
     * gives the hook no message id, so the line gets one of its own, new for each submission.
     * It is offered once, with no copy for a second try. The log says when that offer ends without
     * the daemon's yes: as lost where the daemon cannot hold it, as unconfirmed where it may.
     */
    const offerCommandLine = (sessionId: string, line: string): void => {
        if (captureDisabled() || untypedRun || excludedFromCapture(sessionId)) return;
        const offer: CaptureOffer = { handed: false, maybeStored: false };
        let told = false;
        const tell = (reason: string, cause?: unknown): void => {
            if (told) return;
            told = true;
            log(
                offer.maybeStored
                    ? `memory capture did not confirm a command's line, and the daemon may hold all or part of it: ${reason}`
                    : `memory capture lost a command's line: ${reason}`,
            );
            logFact(
                "capture",
                { event: offer.maybeStored ? "unconfirmed" : "lost", ...errorFields(cause) },
                sessionId,
            );
        };
        const stopped = (reason: string): void =>
            tell(offer.maybeStored ? reason : `${reason} before it was sent`);
        const closed = (): void => stopped("capture closed");
        if (isCaptureClosing) {
            closed();
            return;
        }
        const waiting = (): void => {
            if (!offer.handed) closed();
        };
        waitingLines.add(waiting);
        const onItsWay = { isNamed: false };
        linesOnTheirWay.add(onItsWay);
        const id = `opencode-command-${randomUUID()}`;
        const said = { id, role: "user", text: line, created_at_ms: Date.now() } as const;
        void offerUserMessages(sessionId, [said], { offer })
            .then(
                (outcome) => {
                    if (outcome === "accepted" && onItsWay.isNamed)
                        log("memory capture took a command's line that was on its way at a close");
                    if (outcome === "closed") closed();
                    else if (outcome === "deleted") stopped("its session was deleted");
                    else if (outcome === "disabled") tell("capture is off in the daemon");
                },
                (error) => {
                    if (captureClosed && !offer.handed) return closed();
                    tell(failureName(error), error);
                    if (isCaptureClosing) return;
                    if (refusesForeignSession(error)) warnForeignSession(sessionId);
                    else
                        warnCaptureIncomplete(
                            sessionDirectoryBySession.get(sessionId) ?? deps.directory,
                            LINE,
                            sessionId,
                            error,
                        );
                },
            )
            .finally(() => {
                waitingLines.delete(waiting);
                linesOnTheirWay.delete(onItsWay);
            });
    };
    const checkpointUser = (sessionId: string, output: unknown): void => {
        if (isCaptureClosing || captureDisabled()) return;
        try {
            const messages = [
                ...openCodeCaptureMessages(
                    [
                        {
                            info: readOwnDataProperty(output, "message"),
                            parts: readOwnDataProperty(output, "parts"),
                        },
                    ],
                    captureSources(),
                ),
            ];
            if (messages.length === 0) return;
            void offerUserMessages(sessionId, messages).catch((error) => {
                log(`memory capture user checkpoint pending: ${failureMessage(error)}`);
                logFact("capture", { event: "pending", ...errorFields(error) }, sessionId);
            });
        } catch (error) {
            log(`memory capture user snapshot failed: ${failureMessage(error)}`);
            logFact("capture", { event: "lost", ...errorFields(error) }, sessionId);
        }
    };
    /** Offers what the user typed in answer to OpenCode's `question` tool as its call completes,
     * ahead of the prompt they send behind it. `part` is the stored tool part. */
    const checkpointAnswers = (part: unknown): void => {
        if (isCaptureClosing || captureDisabled()) return;
        const {
            sessionID: sessionId,
            messageID: messageId,
            state,
        } = part as {
            sessionID?: unknown;
            messageID?: unknown;
            state?: { time?: { end?: number } };
        };
        if (typeof sessionId !== "string" || typeof messageId !== "string") return;
        const messages = openCodeQuestionAnswers(part, sessionId, {
            notBefore: Date.now() - CAPTURE_MAX_AGE_MS,
        });
        if (messages.length === 0) return;
        const readAgain = (): void => {
            const before = readAgainFrom.peek(sessionId);
            const alone = before === undefined || before.messageId === messageId;
            readAgainFrom.set(sessionId, alone ? { messageId } : {});
        };
        void offerUserMessages(sessionId, messages, { writtenAt: state?.time?.end }).then(
            (outcome) => {
                if (outcome === "unnamed" || outcome === "disabled") readAgain();
            },
            (error) => {
                readAgain();
                log(
                    `memory capture answer checkpoint pending: ${error instanceof Error ? error.message : "unknown error"}`,
                );
            },
        );
    };
    const checkpointMemory = async (sessionId: string): Promise<void> => {
        if (isCaptureClosing || captureDisabled() || excludedFromCapture(sessionId)) return;
        const until = Date.now() + nameWait.forMs;
        const guard = guardCheckpoint(sessionId);
        let scope: MemoryCaptureScope | undefined;
        let isOffered = false;
        try {
            const model = liveModelKey(sessionId);
            if (guard.stop()) return;
            const projectRoot = await sessionDirectoryFor(sessionId);
            // That read can say that this session is a subagent's; such a one never checkpoints or drains.
            if (guard.stop()) return;
            // A command's line, or a prompt offered while the session had its name, may have queued a
            // source, so the drain runs whatever happens to the naming, the transcript read or this
            // checkpoint.
            scope = { sessionId, projectRoot, model, isUnattended };
            // The watermark stays, so the first checkpoint behind the naming offers what was let go.
            const createdAt = await namedOwnSession(sessionId, until, guard.stop);
            if (guard.stop()) return;
            if (createdAt === undefined) {
                if (!unnamedSessionsLogged.has(sessionId))
                    sessionLog.warn(
                        sessionId,
                        "memory capture waits: OpenCode has not said whether this session has a parent",
                    );
                addBoundedSession(unnamedSessionsLogged, sessionId);
                return;
            }
            // What was typed by now is acknowledged first, so the transcript read does not resend it.
            await pendingUserCaptures.get(sessionId)?.catch(() => undefined);
            if (guard.stop()) return;
            const readTranscript = async (limit?: number): Promise<unknown[]> =>
                normalizeSDKResponse(
                    await withTimeout(
                        Promise.resolve(
                            deps.client.session.messages({
                                path: { id: sessionId },
                                query: { directory: projectRoot, limit },
                            } as never),
                        ),
                        HOST_SDK_READ_TIMEOUT_MS,
                        "memory capture transcript read timed out",
                    ),
                    [] as unknown[],
                    { preferResponseOnMissingData: true },
                );
            // The first checkpoint offers the whole recent transcript; later ones read only the
            // tail past the last final message this process already offered.
            const watermark = captureWatermark.get(sessionId);
            const since = watermark?.since;
            // Taken ahead of the read, which need not hold an answer that is refused during it.
            const again = readAgainFrom.get(sessionId);
            const stored =
                since === undefined || (again !== undefined && again.messageId === undefined)
                    ? await readTranscript()
                    : (openCodeMessagesSince(
                          await readTranscript(CAPTURE_TAIL_MESSAGES),
                          since,
                          CAPTURE_TAIL_MESSAGES,
                          again?.messageId,
                      ) ?? (await readTranscript()));
            // An offer in hand brings the whole text of its message, while the store can hold that
            // without all of its parts, or not yet. So what is in hand and what follows it are left to
            // their own offers and to the next read.
            const stillInHand = new Set<unknown>();
            for (const offer of inHand) {
                if (offer.sessionId !== sessionId) continue;
                for (const { id } of offer.messages) stillInHand.add(id);
            }
            const next = stored.findIndex((message) => stillInHand.has(storedId(message)));
            const sourceMessages = next < 0 ? stored : stored.slice(0, next);
            // A listing that fails leaves the commands this instance ran; the next checkpoint asks again.
            const listed = await listCommands(projectRoot).then(
                () => true,
                () => false,
            );
            // A deletion observed during the read fences this session; nothing may re-enqueue it.
            if (guard.stop() || isUnsureAtClose(sessionId, projectRoot)) return;
            let unknownCommand: string | undefined;
            isOffered = true;
            const accepted = await captureCheckpoint({
                ...scope,
                messages: openCodeCaptureMessages(sourceMessages, {
                    sessionId,
                    // A fork holds copies of the messages of the session that it came from, dated as
                    // they were and with no parent to tell an agent's prompt by, so nothing older than
                    // the session itself is offered.
                    notBefore: Math.max(Date.now() - CAPTURE_MAX_AGE_MS, createdAt),
                    ...captureSources(),
                    unknown: (id) => {
                        unknownCommand ??= id;
                    },
                }),
                stop: guard.stop,
                signal: captureStop.signal,
            });
            // A disabled daemon wrote nothing and a stopped checkpoint left batches unsent; those
            // messages stay ahead of the watermark.
            if (accepted !== "accepted") return;
            endCaptureOutage(projectRoot, sessionId);
            // The daemon can still refuse what is in hand, and a message that the store did not hold yet
            // can come to stand ahead of others that it did. So the next read begins where this one did.
            if (stillInHand.size > 0) return;
            if (stored.length > 0 && readAgainFrom.peek(sessionId) === again)
                readAgainFrom.delete(sessionId);
            // An accepted checkpoint read every message, so `unknownCommand` is the first one.
            // Behind a failed listing the watermark stays at the last final message ahead of it,
            // so the next checkpoint reads that command again.
            const waits = watermark?.waits ?? 0;
            const held =
                !listed && unknownCommand !== undefined && waits < CAPTURE_WAITS
                    ? sourceMessages.findIndex((message) => storedId(message) === unknownCommand)
                    : -1;
            const final = openCodeLastFinalMessageId(
                held >= 0 ? sourceMessages.slice(0, held) : sourceMessages,
            );
            if (final !== undefined || held >= 0)
                captureWatermark.set(sessionId, {
                    since: final ?? since,
                    waits: held >= 0 ? waits + 1 : waits,
                });
        } catch (error) {
            // A held checkpoint whose read or batch failed is charged a wait as well, so the hold
            // ends behind two checkpoints of either kind.
            const held = captureWatermark.peek(sessionId);
            if (held && held.waits > 0 && held.waits < CAPTURE_WAITS)
                captureWatermark.set(sessionId, { ...held, waits: held.waits + 1 });
            log(`memory capture checkpoint pending: ${failureMessage(error)}`);
            logFact("capture", { event: "pending", ...errorFields(error) }, sessionId);
            if (isCaptureClosing) return;
            const root = scope?.projectRoot ?? deps.directory;
            // A read of OpenCode's own that failed says nothing of the daemon.
            if (refusesForeignSession(error)) warnForeignSession(sessionId);
            else warnCaptureIncomplete(root, sessionId, sessionId, isOffered && error);
        } finally {
            guard.release();
            // Draining is what frees a full queue, so a refused checkpoint must not skip it; a
            // session deleted meanwhile must not be drained under.
            if (scope && !guard.stop()) memoryCaptureDrain.schedule(scope);
        }
    };
    /** Stops capture for this hook before its transport is torn down: later checkpoints write
     * nothing, what the user has typed has {@link closeWait} to reach the daemon and is not sent behind
     * it, pending user checkpoints settle, and the drain cancels its batch in flight. A call of the drain that waits in the transport is not
     * stopped: it is sent in its turn. */
    const closeMemoryCapture = async (): Promise<void> => {
        isCaptureClosing = true;
        // Ahead of the waits below, so that a claim which is answered during one of them starts no model call.
        const drained = memoryCaptureDrain.close();
        const now = performance.now();
        // A close that begins later than a quit can last belongs to another one.
        if (now - closeWait.began > QUIT_MS) closeWait.began = now;
        const leftMs = closeWait.began + closeWait.forMs - now;
        if (leftMs > 0) nameLinesOnTheirWay();
        // Nobody else hands in what the user typed last, unless the session is opened again.
        if (pendingUserCaptures.size > 0 && leftMs > 0) {
            const taken = new AbortController();
            await Promise.race([
                Promise.allSettled(pendingUserCaptures.values()),
                delay(leftMs, undefined, { signal: taken.signal }).catch(() => undefined),
            ]);
            taken.abort();
        }
        captureClosed = true;
        // The process can end during the waits below, so what is lost is said and written first.
        for (const waiting of waitingLines) waiting();
        captureStop.abort(new Error("memory capture closed"));
        // A call that stood in the transport has ended by the next turn, and its line has said so.
        await new Promise<void>((resolve) => setTimeout(resolve, 0));
        flushLogger();
        await Promise.all(
            [...pendingUserCaptures.values()].map((pending) => pending.catch(() => undefined)),
        );
        await drained;
    };

    const rustToolBackends: RustToolBackends = {
        reduce: async ({ sessionId, drop, commandId }) => {
            const projectRoot = await projectRootForLiveSession(sessionId);
            return moduleClient.call({
                sessionId,
                projectRoot,
                method: "agent_drops.append",
                body: {
                    method: "agent_drops.append",
                    session_id: sessionId,
                    drop,
                    command_id: commandId,
                },
            });
        },
        note: async ({
            commandId,
            sessionId,
            action,
            content,
            surfaceCondition,
            filter,
            limit,
            offset,
            noteId,
        }) => {
            const projectRoot = await projectRootForLiveSession(sessionId);
            const memoryProject = resolveProjectIdentityForSession(
                projectRoot,
                deps.config.allow_home_project,
            );
            if (memoryProject === undefined) {
                throw new Error("Could not resolve project identity for eidnara_note.");
            }
            return moduleClient.call({
                sessionId,
                projectRoot,
                method: "eidnara_note",
                body: {
                    name: "eidnara_note",
                    arguments: {
                        ...(commandId ? { command_id: commandId } : {}),
                        action,
                        content,
                        memory_project: memoryProject,
                        surface_condition: surfaceCondition,
                        filter,
                        limit,
                        offset,
                        note_id: noteId,
                    },
                },
            });
        },
        summaries: async (request) => {
            const projectRoot = await projectRootForLiveSession(request.sessionId);
            return moduleClient.call(summariesCall({ ...request, projectRoot }));
        },
    };

    // Guidance comes from the daemon, which is already on the prompt path and serves the tags
    // and blocks the guidance explains.
    const fetchGuidance = createGuidanceFetcher({
        moduleClient,
        projectRootForSession: projectRootForLiveSession,
        promptSurfaceRuntime: deps.promptSurfaceRuntime,
        promptSurface: deps.config.prompt_surface,
        language: deps.config.language,
    });

    const systemPromptHash = createSystemPromptHashHandler({
        promptSurface: deps.config.prompt_surface,
        compactionOff,
        resolveModel: resolveLiveModel,
        fetchGuidance,
        isSubagentSession: (sessionId) => subagentSessions.has(sessionId),
        historyRefreshSessions,
        systemPromptRefreshSessions,
        pendingMaterializationSessions,
        lastHeuristicsTurnId,
        injectionEnabled: deps.config.system_prompt_injection?.enabled ?? true,
        injectionSkipSignatures: deps.config.system_prompt_injection?.skip_signatures ?? [
            "<!-- eidnara: skip -->",
        ],
        internalChildSessions,
    });

    /** How the latest request of each session was declined, where it was. */
    const declined = new BoundedSessionMap<Declined>(MAX_LIVE_USAGE_SESSIONS);
    const overLimitNoticed: Noticed = new BoundedSessionMap(MAX_LIVE_USAGE_SESSIONS);
    const bareNoticed: Noticed = new BoundedSessionMap(MAX_LIVE_USAGE_SESSIONS);
    const stateNoticed: Noticed = new BoundedSessionMap(MAX_TRACKED_SESSIONS);
    const noHistoryNoticed: Noticed = new BoundedSessionMap(MAX_LIVE_USAGE_SESSIONS);
    const noHistoryNoticedElsewhere: Noticed = new BoundedSessionMap(MAX_LIVE_USAGE_SESSIONS);
    /** The latest request without its history: where that ends, and the prompt that the model has from then on. */
    const noHistory = new BoundedSessionMap<Record<"end" | "prompt", string | undefined>>(
        MAX_LIVE_USAGE_SESSIONS,
    );
    /** What each session was told last of a request without the project's memory and of one that has it again. */
    const memoryNoticed = new BoundedSessionMap<string>(MAX_TRACKED_SESSIONS);
    /** Which word of {@link noticeOwn} the latest request of each session ended as, where it ended as one of them. */
    const ended = new BoundedSessionMap<string>(MAX_LIVE_USAGE_SESSIONS);
    const noticeOnce = (
        noticed: Noticed,
        sessionId: string,
        message: string,
        isAhead: boolean,
        /** Beside that it is noted, which ends with the session. */
        holds: () => boolean,
    ): void => {
        if (subagentSessions.has(sessionId) || noticed.has(sessionId)) return;
        const isNoted = note(noticed, sessionId);
        const toast: TuiToast = {
            title: "Eidnara memory",
            message,
            variant: "warning",
            // It comes once, and it has some fifty words.
            duration: 20_000,
        };
        const turn: Turn = { isAhead, holds: () => isNoted() && holds() };
        const shown = showHostToast(deps.client, toast, turn);
        // A notice that OpenCode did not take is tried again at the next such request.
        void shown.then((taken) => {
            if (!taken && isNoted()) noticed.delete(sessionId);
        });
    };
    /** Tells the terminals that show the session `here`, once, or all others `elsewhere` where none does. What it says
     * `here` is asked at its turn. */
    const noticeSessionOnce = (
        sessionId: string,
        noticed: Noticed,
        here: () => string,
        noticedElsewhere: Noticed,
        elsewhere: string,
        isAhead: boolean,
    ): void => {
        const isNoted = note(noticed, sessionId);
        const show = () => {
            const toast = {
                title: "Eidnara memory",
                message: here(),
                variant: "warning",
                duration: 20_000,
            };
            if (notifySession("toast", toast, sessionId)) return holdScreen(toast.duration);
            // It waits by the end of this turn, so nothing that says less comes ahead of it.
            noticed.delete(sessionId);
            noticeOnce(noticedElsewhere, sessionId, elsewhere, isAhead, () => true);
            return false;
        };
        void inTurn(deps.client, { isAhead, holds: isNoted }, show);
    };
    /** For words that say "this request", once in a session that was told `behind` last. The first one, with nothing
     * behind it, is of a declined request, and the one behind it of an applied one. At its turn the session's own terminals
     * are told, and every terminal only where none of those took it, while the session's latest request has ended as this
     * one. A session that OpenCode has not named as the user's own is told at a later request. */
    const noticeOwn = (sessionId: string, message: string, behind?: string): void => {
        if (ownSessionCreatedAt(sessionId) === undefined || subagentSessions.has(sessionId)) return;
        ended.set(sessionId, message);
        const holds = () =>
            memoryNoticed.peek(sessionId) === behind && ended.peek(sessionId) === message;
        const toast = { title: "Eidnara memory", message, variant: "warning" } as const;
        const show = () =>
            (notifySession("toast", { ...toast }, sessionId) && holdScreen()) ||
            showHostToast(deps.client, toast);
        const told = inTurn(deps.client, { isAhead: false, holds }, show);
        void told.then((isTold) => isTold && memoryNoticed.set(sessionId, message));
    };
    const noticeSummaryWait = (sessionId: string, wait: SummaryWait): void => {
        if (subagentSessions.has(sessionId)) return;
        void showHostToast(deps.client, {
            title: "Eidnara memory",
            message: SUMMARY_WAIT_NOTICES[wait],
            variant: isInVain(wait) ? "warning" : "info",
            // OpenCode's own time is too short to read them, and nothing else on the screen tells of the wait.
            duration: 20_000,
        });
    };
    const refusals = createRefusals(MAX_LIVE_USAGE_SESSIONS);
    /** Whether no summary can come for the session. The user's file can have changed since this process started. */
    const foldsNothing = (sessionId: string): boolean =>
        deps.liveSessionState?.foldsNothing?.() === true ||
        rustTransform.getState(sessionId).isUnfoldedByFile === true;
    const refusalNoticed = new BoundedSessionMap<true>(MAX_LIVE_USAGE_SESSIONS);
    const noticeRefusedForLength = (sessionId: string): void => {
        // Where Eidnara does not fold, OpenCode's own compaction answers a refusal as it is configured.
        if (compactionOff || deletedSessions.has(sessionId) || subagentSessions.has(sessionId))
            return;
        if (refusalNoticed.has(sessionId)) return;
        refusalNoticed.set(sessionId, true);
        const toast = { title: "Eidnara", variant: "warning", duration: 20_000 } as const;
        const [here, elsewhere] = foldsNothing(sessionId)
            ? [REFUSED_UNFOLDED_NOTICE, REFUSED_UNFOLDED_ELSEWHERE_NOTICE]
            : [REFUSED_FOR_LENGTH_NOTICE, REFUSED_ELSEWHERE_NOTICE];
        if (notifySession("toast", { ...toast, message: here }, sessionId)) {
            holdScreen(toast.duration);
            return;
        }
        const shown = showHostToast(deps.client, { ...toast, message: elsewhere });
        // A notice that OpenCode did not take is tried again at the next refusal.
        void shown.then((taken) => {
            if (!taken) refusalNoticed.delete(sessionId);
        });
    };
    const rustTransform = createRustModeTransform(
        {
            contextUsageMap,
            onSummaryWait: noticeSummaryWait,
            // The first request says it, and so does the first one behind each start: the session stays so. A later fold
            // takes more messages from the model, so the notice comes again with the prompt that it has from then on. Where
            // the other terminals alone could be told, the first one that shows the session is told as well. Behind a request
            // that had everything in it, it comes again.
            onNoHistory(sessionId, prompt, end) {
                if (subagentSessions.has(sessionId)) return;
                if (noHistory.get(sessionId)?.end !== end) {
                    noHistoryNoticed.delete(sessionId);
                    noHistoryNoticedElsewhere.delete(sessionId);
                }
                noHistory.set(sessionId, { end, prompt });
                if (noHistoryNoticed.has(sessionId)) return;
                const here = () => noHistoryNotice(noHistory.peek(sessionId)?.prompt);
                const elsewhere = NO_HISTORY_ELSEWHERE_NOTICE;
                const inOthers = noHistoryNoticedElsewhere;
                noticeSessionOnce(sessionId, noHistoryNoticed, here, inOthers, elsewhere, false);
            },
            onHistory(sessionId) {
                noHistoryNoticed.delete(sessionId);
                noHistoryNoticedElsewhere.delete(sessionId);
            },
            protectedTags: deps.config.protected_tags,
            clearReasoningAge: deps.config.clear_reasoning_age ?? 50,
            executeThresholdPercentage: deps.config.execute_threshold_percentage,
            executeThresholdTokens: deps.config.execute_threshold_tokens,
            historyBudgetPercentage: deps.config.history_budget_percentage,
            promptSurface: deps.config.prompt_surface,
            promptSurfaceRuntime: deps.promptSurfaceRuntime,
            terse_text_compressionTextCompression: compactionOff
                ? undefined
                : deps.config.terse_text_compression?.enabled === true
                  ? {
                        enabled: true,
                        minChars: deps.config.terse_text_compression.min_chars ?? 500,
                    }
                  : undefined,
            memoryEnabled: deps.config.memory?.enabled,
            autoSearch: {
                enabled: deps.config.memory?.auto_search?.enabled ?? true,
                scoreThreshold: deps.config.memory?.auto_search?.score_threshold ?? 0.6,
                minPromptChars: deps.config.memory?.auto_search?.min_prompt_chars ?? 20,
            },
            cacheTtl: deps.config.cache_ttl,
            compactionOff,
            modelLimits,
            ...sessionDirectoryDeps,
            isSubagentSession: (sessionId) => subagentSessions.has(sessionId),
            systemPromptHashFor: (sessionId) =>
                systemPromptHash.promptStateFor(sessionId)?.systemPromptHash ?? "",
            // The transform owns the directory read, so admission precedes it; these gates run once the read classifies the session.
            isSessionDeleted: (sessionId) => deletedSessions.has(sessionId),
            onSessionDeletedDuringPreflight: clearDeletedSessionRoutingState,
            isInternalChildSession: (sessionId) => internalChildSessions.has(sessionId),
            lifetime: deps.lifetime,
        },
        // No `projectRoot` option: the transform routes each session by its own resolved directory.
        { moduleClient },
    );

    const kernelNoticesShown = new Set<KernelStoreRefusal>();
    /** Why each session has no memory, until a request of it has some again. */
    const withoutMemory = new BoundedSessionMap<KernelStoreRefusal>(MAX_LIVE_USAGE_SESSIONS);
    /** The output this pass published has no memory, since the daemon did not serve its Kernel store.
     * One toast for each reason says so, and one that was not shown is sent again at the next such pass. */
    const noticeKernelRefusal = (sessionId: string, refusal: KernelStoreRefusal): void => {
        withoutMemory.set(sessionId, refusal);
        if (kernelNoticesShown.has(refusal)) return;
        kernelNoticesShown.add(refusal);
        const holds = () => [...withoutMemory.entries()].some(([, reason]) => reason === refusal);
        void showKernelRefusal(deps.client, refusal, holds).then((shown) => {
            if (!shown) kernelNoticesShown.delete(refusal);
        });
    };
    const messagesTransform = async (
        _input: unknown,
        output: { messages: unknown[] },
    ): Promise<void> => {
        const messages = readOwnDataProperty(output, "messages") as MessageLike[];
        const sessionId = resolveSessionId(messages);
        if (!sessionId) return;
        if (deletedSessions.has(sessionId)) return;
        const outcome = await rustTransform.run(sessionId, output);
        // The session can be deleted while the pass delivers its note receipts.
        if (deletedSessions.has(sessionId)) return;
        // A pass that was overtaken or not admitted says nothing of the session.
        if (outcome === undefined) return;
        ended.delete(sessionId);
        // A daemon that refused the pass is no matter of a request that has its last answer once more.
        if (outcome.kind === "applied" || outcome.servedLastApplied) {
            declined.delete(sessionId);
            standingNotices.delete(sessionId);
            if (outcome.kind !== "applied") return;
            if (outcome.hasProjectMemory) withoutMemory.delete(sessionId);
            if (outcome.kernelStoreRefused)
                noticeKernelRefusal(sessionId, outcome.kernelStoreRefused);
            if (outcome.hasMemoryBlock) noticeOwn(sessionId, UP_AGAIN_NOTICE, NOT_UP_NOTICE);
            return;
        }
        declined.set(sessionId, outcome);
        // With memory or its block off by the user's own setting, no request lacks it.
        const { enabled, auto_inject } = deps.config.memory ?? {};
        if (outcome.isNotUp && enabled !== false && auto_inject?.enabled !== false)
            return noticeOwn(sessionId, NOT_UP_NOTICE);
        const tell = (
            reason: "overLimit" | "isBareAgain" | "sessionStateUnsupported",
            noticed: Noticed,
            message: string,
        ) => {
            if (!outcome[reason]) return;
            standingNotices.set(sessionId, message);
            const holds = () => declined.peek(sessionId)?.[reason] === true;
            noticeOnce(noticed, sessionId, message, false, holds);
        };
        tell("overLimit", overLimitNoticed, OVER_LIMIT_NOTICE);
        tell("isBareAgain", bareNoticed, BARE_NOTICE);
        tell("sessionStateUnsupported", stateNoticed, SESSION_STATE_UNSUPPORTED_NOTICE);
    };

    const eventHandler = createEventHandler({
        contextUsageMap,
        client: deps.client,
        modelLimits,
        internalChildSessions,
        subagentSessions,
        sessionOrigins,
        deletedSessions,
        namedDirectoryBySession,
        sessionMetadataReadStateBySession,
        onSessionCacheInvalidated: (sessionId: string) => {
            deps.onSessionCacheInvalidated?.(sessionId);
        },
        onRequestOver: rustTransform.settle,
        refusals,
        onRefusedForLength: noticeRefusedForLength,
        onCompactionOver: rustTransform.compactionOver,
        onTurnOver: rustTransform.turnOver,
        onPromptShown: rustTransform.promptShown,
        onNewestResponseRemoved: (sessionId: string, model) => {
            if (model) liveModelBySession.set(sessionId, model);
            else liveModelBySession.delete(sessionId);
        },
        // Deletion prunes per-session state so entries do not outlive the session.
        onSessionDeleted: (sessionId: string, directory?: string) => {
            addBoundedSession(deletedSessions, sessionId);
            markCheckpointsDeleted(sessionId);
            if (directory && !sessionDirectoryBySession.has(sessionId)) {
                sessionDirectoryBySession.set(sessionId, directory);
            }
            rustTransform.clearSession(sessionId);
            foreignWarned.delete(sessionId);
            foreignWarnedElsewhere.delete(sessionId);
            overLimitNoticed.delete(sessionId);
            bareNoticed.delete(sessionId);
            memoryNoticed.delete(sessionId);
            ended.delete(sessionId);
            stateNoticed.delete(sessionId);
            noHistoryNoticed.delete(sessionId);
            noHistoryNoticedElsewhere.delete(sessionId);
            noHistory.delete(sessionId);
            withoutMemory.delete(sessionId);
            standingNotices.delete(sessionId);
            refusalNoticed.delete(sessionId);
            commandLifetimes.end(sessionId);
            dropWaitingAnswers(sessionId);
            rejectedRepeats.delete(sessionId);
            // Memory reads from hooks, tools, and sidebar polls hold kernel routes on the shared transport; host route capacity is finite.
            closeKernelSession(deps.config, sessionId);
            systemPromptHash.clearSession(sessionId);
            fetchGuidance.clearSession(sessionId);
            lastHeuristicsTurnId.delete(sessionId);
            variantBySession.delete(sessionId);
            liveModelBySession.delete(sessionId);
            agentBySession.delete(sessionId);
            clearDeletedSessionRoutingState(sessionId);
        },
    });

    const commandHandler = createEidnaraCommandHandler({
        moduleClient,
        kernelClient: kernelClientResolver(deps.config, deps.lifetime),
        memoryOffSources: deps.config.memoryOffSources,
        compactionOff: compactionOffText(deps.foldAuthority.startup),
        servesEditor,
        foldAuthority: deps.foldAuthority,
        memoryNotice: memoryExtractionNotice(deps.config, deps.admission),
        autoInject: deps.config.memory?.auto_inject?.enabled,
        offersCapture: () => !captureDisabled(),
        standingNotice: (sessionId) => standingNotices.get(sessionId),
        rejectedRepeats: (sessionId) => rejectedRepeats.get(sessionId),
        resolveProjectRoot: projectRootForCommand,
        namedProjectRoot,
        isSessionDeleted: (sessionId) => deletedSessions.has(sessionId),
        lifetimes: commandLifetimes,
        isSubagentSession,
        // The DB fallback gives /eidnara-status the model-specific threshold before the first hook after a restart.
        getLiveModelKey: (sessionId) => {
            const model = resolveLiveModel(sessionId);
            return model ? `${model.providerID}/${model.modelID}` : undefined;
        },
        refusedForLength: refusals.isRefused,
        unservedAddresses: () => deps.liveSessionState?.unservedAddresses?.(),
        isNamedDaemon: () => deps.liveSessionState?.isNamedDaemon === true,
        foldsNothing,
        modelLimits,
        // /eidnara-flush signals history rebuild, system-prompt adjuncts, and forced materialization.
        onFlush: (sessionId) => {
            invalidateToolPermissionDenied(sessionId);
            historyRefreshSessions.add(sessionId);
            systemPromptRefreshSessions.add(sessionId);
            pendingMaterializationSessions.add(sessionId);
        },
        showToast: (toast) => showHostToast(deps.client, toast),
        holdScreen,
        offerCommandLine,
        toastDurationMs: deps.config.toast_duration_ms,
        researcherOffText: contextResearcherOffText(deps.config),
        context_researcher: context_researcherConfig
            ? {
                  config: context_researcherConfig,
                  projectPath,
                  resolveSessionDirectory: sessionDirectoryFor,
                  client: deps.client,
                  language: deps.config.language,
              }
            : undefined,
    });
    const commandExecuteBefore = createCommandExecuteBeforeHook(commandHandler);
    const chatMessage = createChatMessageHook({
        checkpointUser,
        liveModelBySession,
        variantBySession,
        agentBySession,
    });
    // The process's own command, read once. In OpenCode 1.19.6 a `run` hosts its own server and
    // posts the prompt of its command line, joined to any piped input, as the user's message,
    // which nobody typed; the terminal client's server, a worker thread, reads no command word.
    const hostWord = openCodeCommandWord((deps.processArgv ?? process.argv).slice(2)) ?? "";
    const untypedRun = hostWord === "run";
    /** Whether this host can run without a terminal: a server of `opencode serve` or `web`, an editor's, the desktop's. */
    const isServer = (): boolean =>
        ["serve", "web", "acp"].includes(hostWord) ||
        ["acp", "desktop"].includes(process.env.OPENCODE_CLIENT ?? "");

    const eventHook = createEventHook({
        eventHandler,
        checkpointAnswers,
        checkpointMemory: async (sessionId) => {
            // Ahead of the checkpoint, whose drain could read messages of a session that the user
            // has deleted, and also where capture is off. It goes on behind two seconds in any case.
            await resendDeletions(moduleClient);
            await checkpointMemory(sessionId);
        },
        contextUsageMap,
        liveModelBySession,
        variantBySession,
        agentBySession,
        sessionDirectoryBySession,
        historyRefreshSessions,
        deferredHistoryRefreshSessions,
        systemPromptRefreshSessions,
        pendingMaterializationSessions,
        deferredMaterializationSessions,
        lastHeuristicsTurnId,
        client: deps.client,
        protectedTags: deps.config.protected_tags,
    });

    const hooks = {
        "experimental.chat.messages.transform": messagesTransform,
        "experimental.chat.system.transform": systemPromptHash.handler,
        "experimental.session.compacting": async (input: { sessionID: string }) => {
            rustTransform.compacting(input.sessionID);
            refusals.compacting(input.sessionID);
        },
        "experimental.text.complete": createTextCompleteHandler(),
        "chat.message": (
            input: Parameters<typeof chatMessage>[0],
            output?: Parameters<typeof chatMessage>[1],
        ) => {
            // The marks are written whether capture is on or not, so a client opened later on the
            // session offers the same nothing.
            const parts = readOwnDataProperty(output, "parts");
            if (Array.isArray(parts)) {
                if (untypedRun) markOpenCodeUntypedParts(parts);
                if (servesEditor()) markEditorAttachments(parts);
            }
            return chatMessage(input, output);
        },
        event: eventHook,
        "command.execute.before": (input: unknown, output: unknown) => {
            const name = (input as { command?: unknown } | null)?.command;
            if (typeof name === "string") knownCommands.add(name);
            return commandExecuteBefore(input, output);
        },
        "tool.execute.after": createToolExecuteAfterHook({
            subagentSessions,
            client: deps.client,
            todoStateSet: async ({ sessionId, stateJson, ownerMessageId }) => {
                if (deletedSessions.has(sessionId) || subagentSessions.has(sessionId)) {
                    return undefined;
                }
                const projectRoot = await sessionDirectoryFor(sessionId);
                // Session deletion and child classification may complete during the directory read.
                if (deletedSessions.has(sessionId)) {
                    clearDeletedSessionRoutingState(sessionId);
                    return undefined;
                }
                if (subagentSessions.has(sessionId)) {
                    return undefined;
                }
                return moduleClient.call({
                    sessionId,
                    projectRoot,
                    method: "todo_state.set",
                    body: {
                        method: "todo_state.set",
                        session_id: sessionId,
                        state_json: stateJson,
                        owner_message_id: ownerMessageId,
                    },
                });
            },
        }),
    };
    const hooksWithBackends = hooks as typeof hooks & {
        rustToolBackends: RustToolBackends;
        resolveSessionDirectory: typeof sessionDirectoryFor;
        memoryCaptureDrain: MemoryCaptureDrain;
        closeMemoryCapture: () => Promise<void>;
    };
    Object.defineProperty(hooksWithBackends, "rustToolBackends", {
        value: rustToolBackends,
        enumerable: false,
    });
    Object.defineProperty(hooksWithBackends, "resolveSessionDirectory", {
        value: projectRootForLiveSession,
        enumerable: false,
    });
    Object.defineProperty(hooksWithBackends, "memoryCaptureDrain", {
        value: memoryCaptureDrain,
        enumerable: false,
    });
    Object.defineProperty(hooksWithBackends, "closeMemoryCapture", {
        value: closeMemoryCapture,
        enumerable: false,
    });
    return hooksWithBackends;
}

export async function createEidnaraHookAsync(
    deps: EidnaraDeps,
): Promise<ReturnType<typeof createEidnaraHook>> {
    return createEidnaraHook(deps);
}
