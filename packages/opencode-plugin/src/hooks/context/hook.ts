import { randomUUID } from "node:crypto";
import { setTimeout as delay } from "node:timers/promises";
import {
    contextResearcherOffText,
    isCompactionEnabled,
    isContextResearcherRunnable,
    isReduceOffered,
} from "../../config/agent-disable";
import { type ConfigAdmission, compactionOffText } from "../../config/fold-authority";
import type { LoadedOffSources } from "../../config/project-security";
import type { ContextResearcherConfig, HistorySummarizerConfig } from "../../config/schema/eidnara";
import {
    clearHookInitFailure,
    recordHookInitFailure,
} from "../../features/context/fail-closed-block";
import {
    goesByHome,
    resolveProjectIdentityForSession,
} from "../../features/context/project-identity";
import {
    type RustToolBackends,
    RustToolSessionDeletedError,
} from "../../plugin/rust-tool-backends";
import type { PluginContext } from "../../plugin/types";
import { BoundedSessionMap } from "../../shared/bounded-session-map";
import { newNameText } from "../../shared/changed-name";
import { createCommandLifetimes } from "../../shared/command-lifetimes";
import { projectConfigDisabled } from "../../shared/conflict-detector";
import { FLUSH_STATUS_TIMEOUT_MS } from "../../shared/flush-answer";
import type { PluginFoldAuthority } from "../../shared/fold-authority-status";
import { caughtField } from "../../shared/guarded-read";
import { isHostCallError } from "../../shared/host-client/errors";
import {
    type KernelStoreRefusal,
    SESSION_STATE_UNSUPPORTED_NOTICE,
    SESSION_UNRESOLVED_NOTICE,
} from "../../shared/host-lifecycle/start-notice";
import { errorFields } from "../../shared/log-facts";
import { flushLogger, log, logFact, sessionLog } from "../../shared/logger";
import {
    CAPTURE_MAX_AGE_MS,
    type CaptureMessage,
    type CaptureOffer,
    captureNoStands,
    createMemoryCaptureCheckpoint,
    createMemoryCaptureDrain,
    currentExtractionNotice,
    FOREIGN_SESSION_ELSEWHERE_NOTICE,
    foreignSessionNotice,
    givenUpNotice,
    givenUpToast,
    isOfLoadedProject,
    type MemoryCaptureDrain,
    type MemoryCaptureScope,
    markEditorAttachments,
    markOpenCodeUntypedParts,
    NativeCaptureError,
    noteLossTold,
    noticeFailedExtraction,
    noticeUnreadText,
    openCodeCaptureMessages,
    openCodeLastFinalMessageId,
    openCodeMessagesSince,
    openCodeQuestionAnswers,
    projectCaptureOffText,
    refusesForeignSession,
    rejectedRepeatNotice,
    sessionMemoryOff,
    tellingOfTheSwitch,
    unlistedCommandNotice,
} from "../../shared/memory-capture";
import { MEMORY_MARK_COMMAND } from "../../shared/memory-mark-command";
import { folderNotice } from "../../shared/memory-project";
import { createModelLimits, getSdkWindowUnderFloor } from "../../shared/models-dev-cache";
import { personLine, sessionNameLines } from "../../shared/named-person";
import { normalizeSDKResponse } from "../../shared/normalize-sdk-response";
import { hasEnded, holdScreen, inTurn, type Turn } from "../../shared/notice-turn";
import { openCodeCommandWord } from "../../shared/opencode-command-word";
import type { PromptSurfaceConfig } from "../../shared/prompt-surface";
import type { PromptSurfaceRuntime } from "../../shared/prompt-surface-runtime";
import { isFolderOf } from "../../shared/provider-address";
import {
    ANSWER_WAIT_MS,
    answerSession,
    dropWaitingAnswers,
    isTuiConnected,
    notifySession,
} from "../../shared/rpc-notifications";
import {
    HELD_NOTICE,
    isDeletionOpen,
    openDeletionOf,
    otherStoreNotice,
    physical,
    ROUND_MS,
    resendDeletionOf,
    resendDeletions,
} from "../../shared/session-deletions";
import {
    KEEPS_FAILING_ELSEWHERE_NOTICE,
    KEEPS_FAILING_NOTICE,
    summaryOutage,
} from "../../shared/summarizer-failure";
import {
    dropUnconfirmed,
    noteUnconfirmed,
    type OfferedFrom,
    unconfirmedAnywhere,
    unconfirmedSessions,
} from "../../shared/unconfirmed-sessions";
import { noWindowNotice } from "../../shared/window-geometry";
import { CLOSE_WAIT_MS, HOST_SDK_READ_TIMEOUT_MS, withTimeout } from "../../shared/with-timeout";
import { summariesCall } from "../../tools/eidnara-search/session-summaries";
import { createEidnaraCommandHandler, moduleResponseValue } from "./command-handler";
import { invalidateToolPermissionDenied, reduceAbsent } from "./eidnara-reduce-availability";
import {
    type ContextUsageEntry,
    createEventHandler,
    REFUSED_ELSEWHERE_NOTICE,
    REFUSED_FOR_LENGTH_NOTICE,
    REFUSED_NO_ANSWER_ELSEWHERE_NOTICE,
    REFUSED_NO_ANSWER_NOTICE,
    REFUSED_UNFOLDED_ELSEWHERE_NOTICE,
    REFUSED_UNFOLDED_NOTICE,
} from "./event-handler";
import { getSessionProperties } from "./event-payloads";
import { resolveSessionId as resolveEventSessionId } from "./event-resolvers";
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
import { answersLater } from "./module-transport";
import { isCaptureNotUp, isToldByNotice } from "./not-up";
import {
    createRustModeTransform,
    NO_HISTORY_ELSEWHERE_NOTICE,
    noHistoryNotice,
} from "./opencode-transform-adapter";
import { findLastAssistantModelFromOpenCodeDb } from "./read-session-db";
import { createRefusals } from "./refusals";
import { isInVain, SUMMARY_WAIT_NOTICES, type SummaryWait } from "./request-ahead";
import { showHostToast, showKernelRefusal, type TuiToast } from "./send-session-notification";
import {
    answeredSessionRoot,
    askRootAgain,
    askRootOnceMore,
    folderFileSaysNo,
    folderUse,
    knownSessionDirectory,
    knownSessionRoot,
    resolveSessionDirectory,
    type SessionDirectoryResolver,
} from "./session-directory";
import { createSystemPromptHashHandler } from "./system-prompt-hash";
import type { MessageLike } from "./tag-content-primitives";
import { createTextCompleteHandler } from "./text-complete";
import { readOwnDataProperty } from "./transform-capture";
import {
    ANSWERS_AGAIN_NOTICE,
    BARE_NOTICE,
    NO_ANSWER_LAST_FORM_NOTICE,
    NO_ANSWER_NOTICE,
    NOT_UP_LAST_FORM_NOTICE,
    NOT_UP_NOTICE,
    overLimitNotice,
    type RustModeModuleClient,
    refusedNotice,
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
/** How long the closes of a quit wait for the daemon to take what was said last; the steps behind it need the rest.
 * OpenCode 1.19.6 ends its instances one behind the other, so all of them share the wait of the first, which `began`. */
const closeWait = { forMs: CLOSE_WAIT_MS, began: Number.NEGATIVE_INFINITY };
/** What `opencode run` says at its end where the daemon has not confirmed all that memory capture had to hand in. */
const UNREAD_AT_END =
    "Eidnara's daemon had not confirmed this session when OpenCode closed, so the agent's last answer may not be read for memory.";
const OFFERED_AGAIN = "OpenCode offers it again once it is used in this folder within 48 hours.";
/** The last part of that wait, in which a session with no answer to the question of its folder is handed in unasked. */
const HAND_IN_MS = 1_000;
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

/** A session whose checkpoint found no daemon is checkpointed again so long behind that failure, then at twice the
 * wait each time, up to the most, and for so long in all. */
const FURTHER_FIRST_MS = 5_000;
const FURTHER_MOST_MS = 60_000;
const FURTHER_FOR_MS = 30 * 60_000;
/** How long answered routes begin no round behind one that they began and that left a session waiting. The drain behind
 * each checkpoint opens a route anew, so a daemon that answers a route and is lost at a call would be asked without a
 * pause. */
const HOLD_MS = 60_000;
/** Of each model that OpenCode does not list, what a terminal of this process was told: each directory has an instance of
 * its own, and a toast reaches every terminal. */
const UNLISTED_TOLD: unique symbol = Symbol.for("eidnara.unlisted-models-told") as never;
/** How many waiting sessions a close tries at once. Each try reads a transcript, which can hold the event loop and with it
 * the timer of the close's wait. */
const CLOSE_ATTEMPTS_AT_ONCE = 8;

/** Long enough to copy a memory's id out of the toast that names it. */
const REPEATS_TOAST_MS = 30_000;
/** The list of memories is cut to a small terminal, and these stand ahead of it. */
const MAX_LISTED_REPEATS = 2;

export interface EidnaraDeps {
    client: PluginContext["client"];
    directory: string;
    onSessionCacheInvalidated?: (sessionId: string) => void;
    liveSessionState?: LiveSessionState;
    config: LoadedOffSources & {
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
            statement_reading?: { enabled: boolean; model?: string };
        };
        context_researcher?: ContextResearcherConfig;
        /** Optional because Zod `.default()` supplies it in loaded configs. */
        system_prompt_injection?: { enabled: boolean; skip_signatures: string[] };
        terse_text_compression?: {
            enabled: boolean;
            min_chars: number;
        };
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

function storedRole(message: unknown): unknown {
    return (message as { info?: { role?: unknown } } | null)?.info?.role;
}

function storedAt(message: unknown): unknown {
    return (message as { info?: { time?: { created?: unknown } } } | null)?.info?.time?.created;
}

type Declined = Extract<TransformPassOutcome, { kind: "declined" }>;

/** The notice of one kind that each session was told or waits for. */
type Noticed = BoundedSessionMap<object>;

/** What each session of this process was told of its folder. A terminal can show a session of another directory's instance. */
const folderNoticed: Noticed = new BoundedSessionMap(MAX_TRACKED_SESSIONS);

/**
 * Notes a notice for the session. The answer says whether it is still the one that is noted there: while it waits it can
 * be taken back, and another one noted in its place.
 */
function note(noticed: Noticed, sessionId: string): () => boolean {
    const own = {};
    noticed.set(sessionId, own);
    return () => noticed.peek(sessionId) === own;
}

/** The sessions that were told that they are held, and the projects of which one was told that another store holds a
 * deleted one. Each directory has an instance of its own in the process. */
const heldNoticed: Noticed = new BoundedSessionMap(MAX_TRACKED_SESSIONS);
const otherStoreNoticed: Noticed = new BoundedSessionMap(MAX_TRACKED_SESSIONS);

/** The notice of a changed name, once in the process. Each directory has an instance of its own there. */
export const newNameNoticed: Noticed = new BoundedSessionMap(1);

const LAST_FORM_NOTICES = [NO_ANSWER_LAST_FORM_NOTICE, NOT_UP_LAST_FORM_NOTICE];
/** An outage that is pushed out is told anew. An entry of a session that nobody goes on with has no other end. */
const MAX_OPEN_OUTAGES = 10 * MAX_TRACKED_SESSIONS;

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
    const projectRootBySession =
        deps.liveSessionState?.projectRootBySession ??
        (new Map() as LiveSessionState["projectRootBySession"]);
    const namedDirectoryBySession =
        deps.liveSessionState?.namedDirectoryBySession ?? new Map<string, string>();
    const sessionMetadataReadStateBySession =
        deps.liveSessionState?.sessionMetadataReadStateBySession ?? new Map();
    const internalChildSessions = deps.liveSessionState?.internalChildSessions ?? new Set<string>();
    const subagentSessions = deps.liveSessionState?.subagentSessions ?? new Set<string>();
    const sessionOrigins =
        deps.liveSessionState?.sessionOrigins ??
        new BoundedSessionMap<string | number>(MAX_TRACKED_SESSIONS);
    // Sessions deleted in this process, and those of `heldSessions`; a detached write that resolves after the deletion must not recreate daemon state for them.
    const deletedSessions = deps.liveSessionState?.deletedSessions ?? new Set<string>();
    const modelLimits = deps.liveSessionState?.modelLimits ?? createModelLimits(deps.directory);
    const standingNotices =
        deps.liveSessionState?.standingNotices ??
        new BoundedSessionMap<string>(MAX_TRACKED_SESSIONS);
    const unreadCommandLines =
        deps.liveSessionState?.unreadCommandLines ??
        new BoundedSessionMap<Map<string, string>>(MAX_TRACKED_SESSIONS);
    // One resolver serves the transform, the commands, the todo snapshots, and the ContextResearcher child, so every daemon call for a session shares one route root and OpenCode is asked by one directory.
    /** The question of a session's folder, which ends with no answer in the last second of a quit: see `captureClosing`. */
    const askFolder = folderUse(deps.rustModeModuleClient);
    const isFolderUsed: typeof askFolder = (...asked) =>
        areQuestionsOver
            ? captureClosing.promise
            : Promise.race([askFolder(...asked), captureClosing.promise]);
    const sessionDirectoryDeps = {
        client: deps.client,
        directory: deps.directory,
        sessionDirectoryBySession,
        projectRootBySession,
        withHome: deps.config.allow_home_project,
        isFolderUsed,
        namedDirectoryBySession,
        sessionMetadataReadStateBySession,
        subagentSessions,
        internalChildSessions,
        sessionOrigins,
        deletedSessions,
    };
    const sessionDirectoryFor: SessionDirectoryResolver = (sessionId, fallbackDirectory) =>
        resolveSessionDirectory(sessionDirectoryDeps, sessionId, fallbackDirectory);
    const sessionRootFor = async (sessionId: string, fallbackDirectory?: string) => {
        const directory = await sessionDirectoryFor(sessionId, fallbackDirectory);
        return answeredSessionRoot(sessionDirectoryDeps, sessionId, directory);
    };
    const commandLifetimes = createCommandLifetimes();
    const clearDeletedSessionRoutingState = (sessionId: string): void => {
        sessionDirectoryBySession.delete(sessionId);
        projectRootBySession.delete(sessionId);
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
        isRead = false,
    ): Promise<string> => {
        await meetSession(sessionId);
        // A deleted session stops here, and a held one too unless its caller only reads. No such caller asks the daemon for
        // what is the session's own there, its notes and its summaries.
        const isStopped = () =>
            deletedSessions.has(sessionId) && !(isRead && heldSessions.has(sessionId));
        if (isStopped()) throw new RustToolSessionDeletedError(heldSessions.has(sessionId));
        // A held session's read goes by the project that its note names, unless a root is pinned for it: the caller's
        // directory can lie in another project.
        const noted = heldSessions.get(sessionId)?.deletion.projectRoot;
        const projectRoot = await sessionRootFor(sessionId, noted ?? fallbackDirectory);
        if (isStopped()) {
            clearDeletedSessionRoutingState(sessionId);
            throw new RustToolSessionDeletedError();
        }
        return projectRoot;
    };
    const projectRootForCommand = async (sessionId: string): Promise<string> => {
        const directory = await sessionDirectoryFor(sessionId);
        const projectRoot = knownSessionRoot(sessionDirectoryDeps, sessionId, directory);
        if (deletedSessions.has(sessionId)) clearDeletedSessionRoutingState(sessionId);
        return projectRoot;
    };
    /** The search and the memory tool go by the checkout around the root, whatever the answer of its question is. */
    const projectRootForMemoryTool: SessionDirectoryResolver = (sessionId, fallback, isRead) =>
        Promise.resolve(projectRootForLiveSession(sessionId, fallback, isRead)).catch((error) => {
            if (error instanceof RustToolSessionDeletedError) throw error;
            return projectRootForCommand(sessionId);
        });
    const hasRoot = (sessionId: string): boolean =>
        typeof projectRootBySession.get(sessionId) === "string";
    // A read that failed pins the launch directory, and one that comes later names another: then neither is certain.
    const namedProjectRoot = async (sessionId: string): Promise<string | undefined> => {
        const projectRoot = await projectRootForCommand(sessionId);
        const named = namedDirectoryBySession.get(sessionId);
        const isCertain = named !== undefined && named === sessionDirectoryBySession.get(sessionId);
        return isCertain ? projectRoot : undefined;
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
    const reduceOff = !isReduceOffered(deps.config);
    const isReduceTakenAway = () => deps.liveSessionState?.isReduceTakenAway?.() === true;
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
    /** OpenCode's limits on a whole request to a provider, as a pass and a drain's call for work tell them to the daemon.
     * This instance read those of its own folder, so a session that OpenCode names in another folder has none. One whose
     * folder it has not named goes by the directory that its calls are routed under. */
    const requestTimeoutsOf = (sessionId: string) => {
        const named = namedDirectoryBySession.get(sessionId);
        const folder = named ?? knownSessionDirectory(sessionDirectoryDeps, sessionId);
        return isFolderOf(folder, deps.directory) ? modelLimits.requestTimeouts?.() : undefined;
    };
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
    const readForMemory = openCodeMemoryCaptureExecutor(deps.client, deps.pluginUrl, deps.config);
    const latest: Pick<LiveSessionState, "unlistedReader"> = deps.liveSessionState ?? {
        unlistedReader: undefined,
    };
    const executeCapture: typeof readForMemory = async (...asked) => {
        const answer = await readForMemory(...asked);
        latest.unlistedReader = undefined;
        return answer;
    };
    const shared = globalThis as { [UNLISTED_TOLD]?: Set<string> };
    const unlistedTold = (shared[UNLISTED_TOLD] ??= new Set());
    let unlistedLogged: string | undefined;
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
        if (isToldByNotice(deps.liveSessionState, error)) return;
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
            // At its turn a terminal can have the notice of a refused start, which tells of this one.
            () => holds() && !isToldByNotice(deps.liveSessionState, error),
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
     * first two ask nothing of the user. The log has each. From the third on they are told, once in a process, unless
     * the notice of unread text was. That leaves `captureWarned` alone: a store that fails or a full queue behind it is
     * another loss. */
    const failedExtractions = new Map<string, { count: number; isUnreadTold?: boolean }>();
    const FAILED_EXTRACTIONS_TOLD = 3;
    /** The failures of a project, and whether a notice of them still holds as its turn comes: a drain that ends with no work
     * left takes them away, since the model has answered, and the last terminal can leave. */
    const failuresOf = (projectRoot: string) => {
        const failed = failedExtractions.get(projectRoot) ?? { count: 0 };
        failedExtractions.set(projectRoot, failed);
        const holds = () => failedExtractions.get(projectRoot) === failed && !isUnattended();
        return { failed, holds };
    };
    /** The rejected memories whose rules a session's user stated again, the newest first. The daemon
     * names each once, and the list of memories shows them until the session ends or this process. */
    const rejectedRepeats = new BoundedSessionMap<string[]>(MAX_LIVE_USAGE_SESSIONS);
    /** Sessions in whose terminal the user was told that their messages are refused for memory: the refusal lasts, so it
     * is named once. Where the other terminals alone could be told, the first one that shows the session is told as well. */
    const foreignWarned: Noticed = new BoundedSessionMap(MAX_LIVE_USAGE_SESSIONS);
    const foreignWarnedElsewhere: Noticed = new BoundedSessionMap(MAX_LIVE_USAGE_SESSIONS);
    const warnForeignSession = (sessionId: string): void => {
        if (foreignWarned.has(sessionId)) return;
        const here = foreignSessionNotice;
        const elsewhere = FOREIGN_SESSION_ELSEWHERE_NOTICE;
        noticeSessionOnce(sessionId, foreignWarned, here, foreignWarnedElsewhere, elsewhere, true);
    };
    /** Shows `message` in a terminal of its session while `isHeld`. Where none answers, every terminal of the server is
     * shown `elsewhere`, which quotes nothing and names no memory. */
    const tellSession = (
        [command, sessionId]: [string, string],
        message: string,
        elsewhere: string,
        isHeld: () => boolean,
        duration?: number,
    ): void => {
        let isShown = false;
        const turn: Turn = { isAhead: false, holds: () => !isShown && isHeld() };
        const copy = { title: "Eidnara memory", message: elsewhere, variant: "warning" } as const;
        const toast = duration === undefined ? copy : { ...copy, duration };
        void inTurn(deps.client, turn, () => {
            // Until a terminal has said that it shows it, it has the screen for that answer alone.
            holdScreen(ANSWER_WAIT_MS);
            answerSession({
                command,
                sessionId,
                type: "toast",
                payload: { message, variant: "warning", duration: REPEATS_TOAST_MS },
                onShown: () => {
                    isShown = true;
                    holdScreen(REPEATS_TOAST_MS);
                },
                // This one reaches every terminal of the server, so it quotes nothing. A loss can have come meanwhile, so
                // it waits for a turn too.
                onUnshown: () => void showHostToast(deps.client, toast, turn),
            });
            return true;
        });
    };
    // Model batches run detached from the checkpoint or the opening that schedules them, so the event
    // returns before any extraction work. The drain of a completed turn sees the user's message and the
    // answer together. That of an opening can meet the session's first prompt by itself, ahead of its answer.
    let isUnreadLogged = false;
    const memoryCaptureDrain = createMemoryCaptureDrain(captureClient, executeCapture, {
        onSettled: (scope, result) => {
            // With capture off nobody has looked whether work is left.
            if (result !== "ready") return;
            // What is told by now comes again with the next outage. An empty queue makes nothing good that never came there.
            if (captureWarned.get(scope.projectRoot)?.isTold)
                captureWarned.delete(scope.projectRoot);
            endCaptureOutage(scope.projectRoot, DRAIN);
            failedExtractions.delete(scope.projectRoot);
        },
        // This comes by itself. A row of the session would make an undo final that still waits, and a
        // dialog would take the keys from a user who types, so it is a toast that waits for the session.
        onRepeats: ({ sessionId }, memories, isAskedUnattended, starts) => {
            sessionLog(sessionId, rejectedRepeatNotice(memories));
            if (deletedSessions.has(sessionId)) return;
            const earlier = rejectedRepeats.get(sessionId) ?? [];
            const named = [...new Set([...memories, ...earlier])].slice(0, MAX_LISTED_REPEATS);
            rejectedRepeats.set(sessionId, named);
            // The daemon tells the next terminal of it.
            if (isAskedUnattended) return;
            const list = `/${MEMORY_MARK_COMMAND}`;
            tellSession(
                ["rejected-rule", sessionId],
                `${rejectedRepeatNotice(memories, starts)}\nYou find this again behind ${list}`,
                `You stated a rule that you had taken out of memory, so it stays out. ${list} in that session names it and the way back.`,
                () => rejectedRepeats.has(sessionId),
            );
        },
        onCorrection: ({ sessionId }, { notice, elsewhere }, isAskedUnattended) => {
            sessionLog(sessionId, notice);
            const isHeld = () => !deletedSessions.has(sessionId);
            // A later notice of the session takes an unseen one's place, so none of its own says that a rule stands
            // behind the word that it went.
            if (!isAskedUnattended)
                tellSession(["correction", sessionId], notice, elsewhere, isHeld, 20_000);
        },
        onFailed: (scope, error, isLossTold) => {
            sessionLog.warn(scope.sessionId, "memory capture drain failed:", error);
            const unlisted = error instanceof NativeCaptureError ? error.obstacle : undefined;
            if (unlisted) latest.unlistedReader = unlisted;
            // The loss is told in one notice alone. Nothing is noted as told or counted here then, so a later failure is
            // told as if it were this one.
            if (isLossTold) return;
            if (!(error instanceof NativeCaptureError)) {
                // Nothing of a session that has only been opened was handed in, so nothing is unconfirmed.
                if (!scope.isOpening)
                    warnCaptureIncomplete(scope.projectRoot, DRAIN, scope.sessionId, error);
                return;
            }
            if (unlisted) {
                if (unlistedTold.has(unlisted)) return;
                if (unlistedLogged !== unlisted)
                    sessionLog.warn(scope.sessionId, `memory capture: ${unlisted}`);
                unlistedLogged = unlisted;
                if (isUnattended()) return;
                unlistedTold.add(unlisted);
                void showCaptureWarning(
                    () => unlisted,
                    () => latest.unlistedReader === unlisted,
                    20_000,
                ).then((isShown) => isShown || unlistedTold.delete(unlisted));
                return;
            }
            // Its private project had ended, or OpenCode aborted the call. The model is not at fault, and the message waits.
            if (error.code === "cancelled") return;
            const { failed, holds } = failuresOf(scope.projectRoot);
            failed.count += 1;
            if (failed.count < FAILED_EXTRACTIONS_TOLD || failed.isUnreadTold) return;
            if (captureWarned.has(scope.projectRoot)) return;
            const show = (text: string) => holds() && showCaptureWarning(() => text, holds, 20_000);
            noticeFailedExtraction(error, show);
        },
        onGivenUp: (scope, loss, isAskedUnattended) => {
            sessionLog.warn(scope.sessionId, `memory capture: ${givenUpNotice(loss, deps.config)}`);
            // The daemon tells the next terminal of it.
            if (isAskedUnattended) return;
            // What waits is lost when the instance ends, and the daemon says it to one more call at most. So this comes at once,
            // and it stays long enough for its length.
            holdScreen(20_000);
            void showCaptureWarning(() => givenUpToast(loss, deps.config), undefined, 20_000).then(
                (isShown) => isShown && noteLossTold(loss),
            );
        },
        onUnread: (scope, unread, isAskedUnattended) =>
            noticeUnreadText({ ...unread, config: deps.config }, async (message) => {
                // Each later answer says it again.
                if (!isAskedUnattended || !isUnreadLogged) log.warn(`[eidnara] ${message}`);
                isUnreadLogged = true;
                if (isAskedUnattended) return false;
                // It says more than the notice of a failed extraction, which is not told beside it.
                const { failed, holds } = failuresOf(scope.projectRoot);
                failed.isUnreadTold = true;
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
                // One that was not shown leaves the other its turn.
                failed.isUnreadTold = isShown;
                return isShown;
            }),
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
    /** Whether nothing of the session is offered now. `unnamed` stands for its folder where OpenCode has named none yet, for
     * a caller that asks again later. */
    const captureDisabled = (sessionId: string, unnamed?: string): boolean => {
        const named = namedDirectoryBySession.get(sessionId) ?? unnamed;
        const route = sessionDirectoryBySession.get(sessionId) ?? named;
        // The private capture project is configured through its own `opencode.json`; without
        // project config layers the capture agent does not exist, so nothing is queued for it.
        if (projectConfigDisabled() || excludedFromCapture(sessionId)) return true;
        return captureNoStands(deps.config, deps.directory, named, route);
    };
    /** Set as `closeMemoryCapture` begins; nothing new is offered from then on. */
    let isCaptureClosing = false;
    /** Rejects, with `areQuestionsOver` set, where the wait of a quit has its last second left. The question of a folder
     * stays out until then and its answer decides; from then on it is asked no more and one that is out is waited for no
     * longer, so that what was typed is handed in while a daemon that an update brings can still take it. */
    const captureClosing = Promise.withResolvers<never>();
    captureClosing.promise.catch(() => undefined);
    let areQuestionsOver = false;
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
    /** Whether `directory` can be another folder than the session's while capture closes. Where OpenCode gives no answer,
     * as one that ends can, the session is taken for one of the folder in which OpenCode was started. */
    const isUnsureAtClose = (sessionId: string, directory: string): boolean =>
        isCaptureClosing && namedDirectoryBySession.get(sessionId) !== directory;
    /** The root that an offer is handed in under: the session's own. At the end of its instance the question of its folder
     * is tried again until the last second of the quit's wait; with no answer by then it is the root of its checkout, so
     * that the call stands in the transport as one at a checkout's root does. A folder whose own settings file says no or
     * cannot be read counts as in use by the question's own look at it, so ahead of that last second the daemon is asked
     * under the folder's key, where it reads that file. To a no it answers `disabled`, and nothing is stored under either
     * key. For a file that cannot be read now and stood whole before, the earlier version stands in, and the message is
     * stored under the folder's key. In the last second no question is asked and nothing is handed in, since under the
     * folder's key a guess would keep the folder apart. */
    const rootForOffer = async (sessionId: string, directory: string) => {
        while (isCaptureClosing && !areQuestionsOver && !hasRoot(sessionId)) {
            askRootAgain(sessionDirectoryDeps, sessionId);
            await sessionDirectoryFor(sessionId);
            // A daemon that is away answers at once, and is asked again as one that starts is.
            const pause = Promise.race([delay(250), captureClosing.promise]).catch(() => undefined);
            if (!hasRoot(sessionId)) await pause;
        }
        if (!isCaptureClosing || hasRoot(sessionId))
            return answeredSessionRoot(sessionDirectoryDeps, sessionId, directory);
        if (folderFileSaysNo(directory)) return undefined;
        return knownSessionRoot(sessionDirectoryDeps, sessionId, directory);
    };
    /** Offers `messages` detached, behind the session's earlier offers, and answers the outcome. They
     * wait in hand for the session's name. `"unnamed"` says that they were let go without one: a
     * checkpoint of the named session reads them from the transcript. A command's line, whose caller
     * passes `offer`, is not there, and an agent posts none, so it asks for no name and waits only
     * for what was typed ahead of it. `"copied"` says that text written at `writtenAt` is older than
     * the session, so a fork copied it. `"held"` says that capture is off for the session here before
     * all of it was sent. */
    const offerUserMessages = (
        sessionId: string,
        messages: CaptureMessage[],
        { offer, writtenAt }: { offer?: CaptureOffer; writtenAt?: number } = {},
    ): Promise<
        "accepted" | "disabled" | "held" | "deleted" | "closed" | "excluded" | "unnamed" | "copied"
    > => {
        const until = Date.now() + nameWait.forMs;
        const entry = { sessionId, messages };
        inHand.add(entry);
        // The guard stands before the wait, so a deletion during it stops the offer.
        const guard = guardCheckpoint(sessionId);
        return inOrder(sessionId, async () => {
            try {
                if (guard.stop()) return guard.stoppedBy();
                const directory = await sessionDirectoryFor(sessionId);
                // An offer waits for a slow start about as long as its own call would, so that a quit finds it open and waits
                // for it: nothing offers a command's line again, and a message typed last ahead of a quit neither.
                for (let n = 2; n > 0 && !hasRoot(sessionId) && !guard.stop(); n--) {
                    askRootAgain(sessionDirectoryDeps, sessionId);
                    await sessionDirectoryFor(sessionId);
                }
                const createdAt = offer ? 0 : await namedOwnSession(sessionId, until, guard.stop);
                if (guard.stop()) return guard.stoppedBy();
                if (createdAt === undefined) return "unnamed";
                if (isUnsureAtClose(sessionId, directory)) return "closed";
                if (writtenAt !== undefined && writtenAt < createdAt) return "copied";
                const model = liveModelBySession.get(sessionId);
                const projectRoot = await rootForOffer(sessionId, directory);
                if (projectRoot === undefined) return "held";
                const isGuess = isCaptureClosing && !hasRoot(sessionId);
                // The one call of such a hand-in is not to meet the pause that the question's tries left in the transport.
                if (isGuess) moduleClient.endBackoff?.();
                const handed = {
                    sessionId,
                    projectRoot,
                    model: model ? `${model.providerID}/${model.modelID}` : undefined,
                    messages,
                    stop: () => guard.stop() || captureDisabled(sessionId),
                    signal: captureStop.signal,
                    offer,
                };
                // Where the store keeps the session's earlier messages for another project, its refusal is the answer that
                // the question did not give: the session is the folder's, and the folder is asked once, and no other root.
                const outcome = await captureCheckpoint(handed).catch((error) => {
                    if (!isGuess || !refusesForeignSession(error)) throw error;
                    return captureCheckpoint({ ...handed, projectRoot: physical(directory) });
                });
                return outcome !== "stopped" ? outcome : guard.stop() ? guard.stoppedBy() : "held";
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
     * Offers the words typed behind the name of a command that runs in a subagent, as the user submits it. OpenCode
     * gives the hook no message id, so the line gets one of its own, new for each submission.
     * It is offered once, with no copy for a second try. The log says when that offer ends without
     * the daemon's yes: as lost where the daemon cannot hold it, as unconfirmed where it may.
     */
    const offerCommandLine = (sessionId: string, words: string): void => {
        if (untypedRun) return;
        void tellNewName(sessionId).catch(() => undefined);
        // Nothing else holds the line. So where the session has no name yet this folder stands for it, and the offer asks
        // again behind its one read of the session.
        if (captureDisabled(sessionId, deps.directory)) return;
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
        const said = { id, role: "user", text: words, created_at_ms: Date.now() } as const;
        void offerUserMessages(sessionId, [said], { offer })
            .then(
                (outcome) => {
                    if (outcome === "accepted" && onItsWay.isNamed)
                        log("memory capture took a command's line that was on its way at a close");
                    if (outcome === "closed") closed();
                    else if (outcome === "deleted") stopped("its session was deleted");
                    else if (outcome === "disabled") tell("capture is off in the daemon");
                    else if (outcome === "held") tell("capture is off for its session here");
                },
                (error) => {
                    if (captureClosed && !offer.handed) return closed();
                    tell(failureName(error), error);
                    if (isCaptureClosing) return;
                    if (refusesForeignSession(error)) warnForeignSession(sessionId);
                    else
                        warnCaptureIncomplete(
                            knownSessionRoot(sessionDirectoryDeps, sessionId),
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
            void tellNewName(sessionId).catch(() => undefined);
            if (isCaptureClosing || captureDisabled(sessionId)) return;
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
        void meetSession(sessionId);
        if (excludedFromCapture(sessionId)) return;
        const messages = openCodeQuestionAnswers(part, sessionId, {
            notBefore: Date.now() - CAPTURE_MAX_AGE_MS,
        });
        if (messages.length === 0) return;
        markUnconfirmed(sessionId);
        if (isCaptureClosing) return;
        void tellNewName(sessionId, state?.time?.end).catch(() => undefined);
        const readAgain = (): void => {
            const before = readAgainFrom.peek(sessionId);
            const alone = before === undefined || before.messageId === messageId;
            readAgainFrom.set(sessionId, alone ? { messageId } : {});
        };
        if (captureDisabled(sessionId)) {
            readAgain();
            return;
        }
        void offerUserMessages(sessionId, messages, { writtenAt: state?.time?.end }).then(
            (outcome) => {
                if (["unnamed", "disabled", "held"].includes(outcome)) readAgain();
            },
            (error) => {
                readAgain();
                log(
                    `memory capture answer checkpoint pending: ${error instanceof Error ? error.message : "unknown error"}`,
                );
            },
        );
    };
    /** The sessions whose checkpoint failed where `answersLater` says that the daemon is on its way up or absent, which it
     * says of a busy one too. Each has an entry of its latest such failure, so that an accepted checkpoint takes out only
     * the one it began with. A deletion, an exclusion and the store's word that the session is another folder's take it
     * out as well, and past the bound the one that failed the longest ago goes. */
    const waitingSessions = new BoundedSessionMap<object>(MAX_LIVE_USAGE_SESSIONS);
    /** Those of them that have a route. A call that meets a lost connection takes every route of it away. */
    const routedSessions = (): string[] =>
        [...waitingSessions.entries()]
            .map(([id]) => id)
            .filter((id) => moduleClient.hasSessionRoute?.(id) === true);
    /** By session, what the end of its turn began, its checkpoint among that, until it is over. */
    const turnEnds = new Map<string, Promise<void>>();
    /** The sessions in which something was said here that no whole checkpoint has confirmed, each with a mark of the latest
     * of that, so that an accepted checkpoint takes out only the mark that it began with. `isOff` says that the daemon
     * answered `disabled`, which can be the user's no and a file that was read too late. `person` is whose words they
     * are, and `null` where they are those of two. */
    const unconfirmed = new Map<
        string,
        { person: { name: string | undefined } | null; isOff?: true }
    >();
    const markUnconfirmed = (sessionId: string): void => {
        if (captureDisabled(sessionId, deps.directory)) return;
        const { person: name } = offeredFrom(sessionId);
        const before = unconfirmed.get(sessionId)?.person;
        const isOfTwo = before === null || (before !== undefined && before.name !== name);
        unconfirmed.set(sessionId, { person: isOfTwo ? null : { name } });
        // The close has written its notes by then.
        if (captureClosed) sayUnread(noteLeft(sessionId));
    };
    let isUnreadSaid = false;
    /** No screen of OpenCode's shows a notice of such a run. */
    const sayUnread = (areNoted: boolean): void => {
        if (!untypedRun || isUnreadSaid) return;
        isUnreadSaid = true;
        console.error(`[eidnara] ${UNREAD_AT_END}${areNoted ? ` ${OFFERED_AGAIN}` : ""}`);
    };
    /** Whether the next opening in the session's folder offers what is not confirmed of it. */
    const noteLeft = (sessionId: string): boolean => {
        const person = unconfirmed.get(sessionId)?.person;
        const from = person && { ...offeredFrom(sessionId), person: person.name };
        return from ? noteUnconfirmed(sessionId, from) : false;
    };
    /** Whether the daemon took a session for another folder's here. */
    let hasForeignSession = false;
    /** The sessions whose opening here has the notes of earlier ends read, and those for which that is to come, each with
     * whether the queue is read behind it. */
    const openings = new BoundedSessionMap<true>(MAX_TRACKED_SESSIONS);
    const openers = new Map<string, boolean>();
    /** Whether OpenCode has named the session's folder and the session is routed there. A read that failed pins the folder
     * that OpenCode was started in. */
    const isInItsFolder = (sessionId: string): boolean => {
        const named = namedDirectoryBySession.get(sessionId);
        return named !== undefined && named === sessionDirectoryBySession.get(sessionId);
    };
    const offeredFrom = (sessionId: string): OfferedFrom => ({
        folder: physical(namedDirectoryBySession.get(sessionId) ?? deps.directory),
        store: moduleClient.store,
        person: moduleClient.personOf?.(
            sessionId,
            knownSessionRoot(sessionDirectoryDeps, sessionId),
        )?.name,
    });
    /** The sessions that have a checkpoint under way, each with the guard of the one that began last. */
    const readingSessions = new Map<string, object>();
    /** A round of further checkpoints: the session it is at, and whether a route was answered at its start or since, so
     * that the daemon serves. */
    let furtherRound: { done: Promise<void>; isAnswered: boolean; sessionId?: string } | undefined;
    /** From when on an answered route begins a round, by `performance.now()`. */
    let answersFrom = 0;
    let furtherTimer: ReturnType<typeof setTimeout> | undefined;
    let furtherWaitMs = FURTHER_FIRST_MS;
    /** When the armed timer fires and when the last one may, by `performance.now()`. A further checkpoint that fails
     * does not move the second one. */
    let furtherDue = Number.POSITIVE_INFINITY;
    let furtherUntil = 0;
    /** A daemon with no place, or whose start failed, makes no session wait, but one that waits waits on. */
    const failsForWantOfDaemon = (error: unknown, isWaiting: boolean): boolean => {
        try {
            // The refusal of a full queue is the daemon's own answer, and the transport has the same word.
            if (!isHostCallError(error) && caughtField(error, "code") === "queue_full")
                return false;
            const later = answersLater(error);
            return later === "starting" || later === "absent" || (isWaiting && later !== undefined);
        } catch {
            // An error whose members cannot be read says nothing of the daemon.
            return false;
        }
    };
    /** Answers `"no_daemon"` where its offer failed so that the session waits, and nothing else. One that is `noted` is a
     * session of an earlier process: it goes to the folder and the person of its note alone, with nothing that was said
     * behind the note, waits for no name, and has nothing read under its name. */
    const checkpointMemory = async (
        sessionId: string,
        isFurther = false,
        noted?: OfferedFrom & { notedAt: number },
    ) => {
        // A close makes attempts of its own, which are further checkpoints, and waits for those of turns that had ended.
        if (captureClosed || (isCaptureClosing && !isFurther && !turnEnds.has(sessionId))) return;
        // A session with no name yet gets it below, and each batch asks again.
        if (captureDisabled(sessionId, deps.directory)) return;
        const failureBefore = waitingSessions.peek(sessionId);
        const mark = unconfirmed.get(sessionId);
        const readAt = Date.now();
        const offered = () => ({ from: noted ?? offeredFrom(sessionId), readAt });
        const until = noted ? 0 : Date.now() + nameWait.forMs;
        const guard = guardCheckpoint(sessionId);
        let scope: MemoryCaptureScope | undefined;
        let isOffering = false;
        readingSessions.set(sessionId, guard);
        try {
            const model = liveModelKey(sessionId);
            if (guard.stop()) return;
            askRootAgain(sessionDirectoryDeps, sessionId);
            const directory = await sessionDirectoryFor(sessionId);
            // That read can say that this session is a subagent's; such a one never checkpoints or drains.
            if (guard.stop()) return;
            const isElsewhere = () =>
                !isInItsFolder(sessionId) || physical(directory) !== noted?.folder;
            if (noted && isElsewhere()) return;
            // A question that a daemon on its way up did not answer fails as its call would, so the session waits.
            isOffering = true;
            const projectRoot = await rootForOffer(sessionId, directory);
            isOffering = false;
            if (projectRoot === undefined) return;
            // A command's line, or a prompt offered while the session had its name, may have queued a
            // source, so the drain runs whatever happens to the naming, the transcript read or this
            // checkpoint.
            // It could read what a session has said whose deletion is noted. The next turn's end asks again.
            const isOver = () => isDeletionOpen(moduleClient, projectRoot, false);
            const requestTimeouts = () => requestTimeoutsOf(sessionId);
            scope = { sessionId, projectRoot, model, isUnattended, isOver, requestTimeouts };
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
            // The name can be that of a session whose capture stays off, and its transcript is not read.
            if (captureDisabled(sessionId)) return;
            // What was typed by now is acknowledged first, so the transcript read does not resend it.
            await pendingUserCaptures.get(sessionId)?.catch(() => undefined);
            if (guard.stop()) return;
            const readTranscript = async (limit?: number): Promise<unknown[]> =>
                normalizeSDKResponse(
                    await withTimeout(
                        Promise.resolve(
                            deps.client.session.messages({
                                path: { id: sessionId },
                                query: { directory, limit },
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
            const isTail =
                since !== undefined && (again === undefined || again.messageId !== undefined);
            const tail = isTail ? await readTranscript(CAPTURE_TAIL_MESSAGES) : [];
            const read =
                (isTail
                    ? openCodeMessagesSince(tail, since, CAPTURE_TAIL_MESSAGES, again?.messageId)
                    : undefined) ?? (await readTranscript());
            // Another person can have gone on in the session behind the note.
            const stored = noted
                ? read.filter((message) => !(Number(storedAt(message)) > noted.notedAt))
                : read;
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
            const listed = await listCommands(directory).then(
                () => true,
                () => false,
            );
            // A deletion observed during the read fences this session; nothing may re-enqueue it.
            if (guard.stop() || isUnsureAtClose(sessionId, directory)) return;
            // The messages whose command no listing has named, in order, each with that name.
            const unknownCommands = new Map<string, string | undefined>();
            isOffering = true;
            const isHeld = () =>
                guard.stop() ||
                captureDisabled(sessionId) ||
                (noted !== undefined &&
                    (isElsewhere() ||
                        isDeletionOpen(moduleClient, projectRoot) ||
                        openDeletionOf(moduleClient, sessionId) !== undefined));
            const accepted = await captureCheckpoint({
                ...scope,
                messages: openCodeCaptureMessages(sourceMessages, {
                    sessionId,
                    // A fork holds copies of the messages of the session that it came from, dated as
                    // they were and with no parent to tell an agent's prompt by, so nothing older than
                    // the session itself is offered.
                    notBefore: Math.max(Date.now() - CAPTURE_MAX_AGE_MS, createdAt),
                    ...captureSources(),
                    unknown: (id, name) => {
                        unknownCommands.set(id, name);
                    },
                }),
                stop: isHeld,
                signal: captureStop.signal,
                ...(noted && {
                    only: { expectedPerson: { name: noted.person }, mayGo: () => !isHeld() },
                }),
            });
            // A disabled daemon wrote nothing and a stopped checkpoint left batches unsent; those
            // messages stay ahead of the watermark.
            if (accepted === "disabled" && mark) mark.isOff = true;
            if (accepted !== "accepted") return;
            endCaptureOutage(projectRoot, sessionId);
            // The daemon can still refuse what is in hand, and a message that the store did not hold yet
            // can come to stand ahead of others that it did. So the next read begins where this one did.
            if (stillInHand.size > 0) return;
            // An empty transcript offered nothing of what the session waits with, and a command that a failed listing left
            // unknown is still to come.
            const isWhole = stored.length > 0 && (listed || unknownCommands.size === 0);
            // An answer that is still being written is not confirmed, and neither is what was said since the read.
            const answer = stored.filter((one) => storedRole(one) === "assistant").at(-1);
            const isAtRest = !answer || openCodeLastFinalMessageId([answer]) !== undefined;
            const isRead = stored.every(
                (message) =>
                    storedId(message) !== undefined &&
                    Array.isArray((message as { parts?: unknown }).parts),
            );
            // Nothing came behind what the daemon has.
            const isOld = since !== undefined && storedId(tail.at(-1)) === since;
            const isConfirmed = (isWhole && isRead && isAtRest) || (isOld && !again);
            if (isConfirmed && unconfirmed.get(sessionId) === mark) {
                unconfirmed.delete(sessionId);
                dropUnconfirmed(sessionId, offered());
            }
            if (isWhole && waitingSessions.peek(sessionId) === failureBefore)
                waitingSessions.delete(sessionId);
            // This one can run during a turn, whose answer it does not offer while a prompt stands behind it already.
            // So the end of the turn reads from where the last one did.
            if (isFurther) return;
            if (stored.length > 0 && readAgainFrom.peek(sessionId) === again)
                readAgainFrom.delete(sessionId);
            // An accepted checkpoint read every message, so the first unknown command is the transcript's.
            // Behind a failed listing the watermark stays at the last final message ahead of it,
            // so the next checkpoint reads that command again.
            const waits = watermark?.waits ?? 0;
            const [firstUnknown] = unknownCommands.keys();
            const held =
                !listed && firstUnknown !== undefined && waits < CAPTURE_WAITS
                    ? sourceMessages.findIndex((message) => storedId(message) === firstUnknown)
                    : -1;
            const final = openCodeLastFinalMessageId(
                held >= 0 ? sourceMessages.slice(0, held) : sourceMessages,
            );
            if (final !== undefined || held >= 0)
                captureWatermark.set(sessionId, {
                    since: final ?? since,
                    waits: held >= 0 ? waits + 1 : waits,
                });
            // A listing that failed tells nothing of a command, so what passes behind one is not counted.
            if (listed && !guard.stop()) noteUnlistedCommands(sessionId, unknownCommands);
        } catch (error) {
            // A held checkpoint whose read or batch failed is charged a wait as well, so the hold
            // ends behind two checkpoints of either kind. A further one charges none, as it leaves the
            // watermark where it is accepted.
            const held = captureWatermark.peek(sessionId);
            if (!isFurther && held && held.waits > 0 && held.waits < CAPTURE_WAITS)
                captureWatermark.set(sessionId, { ...held, waits: held.waits + 1 });
            log(`memory capture checkpoint pending: ${failureMessage(error)}`);
            logFact("capture", { event: "pending", ...errorFields(error) }, sessionId);
            // A root that is a guess decides nothing of the session.
            if (refusesForeignSession(error) && hasRoot(sessionId) && isInItsFolder(sessionId)) {
                hasForeignSession ||= !noted;
                unconfirmed.delete(sessionId);
                dropUnconfirmed(sessionId, offered());
            }
            if (isCaptureClosing || noted) return;
            // Where the session's own checkpoint was accepted meanwhile, a further one that fails brings no new wait.
            const mayWait = isOffering && (!isFurther || waitingSessions.has(sessionId));
            const waits = mayWait && !guard.stop() && failsForWantOfDaemon(error, isFurther);
            if (waits) waitingSessions.set(sessionId, {});
            if (waits && !isFurther) {
                furtherUntil = performance.now() + FURTHER_FOR_MS;
                furtherWaitMs = FURTHER_FIRST_MS;
                armFurtherCheckpoints();
            }
            if (refusesForeignSession(error)) {
                warnForeignSession(sessionId);
                // Each later checkpoint would meet this refusal again.
                waitingSessions.delete(sessionId);
            } else if (!isFurther) {
                const root = knownSessionRoot(sessionDirectoryDeps, sessionId);
                // A waiting session's user was told at the end of the turn that failed. A read of OpenCode's own that
                // failed says nothing of the daemon.
                warnCaptureIncomplete(root, sessionId, sessionId, isOffering && error);
            }
            if (waits) return "no_daemon";
        } finally {
            if (readingSessions.get(sessionId) === guard) readingSessions.delete(sessionId);
            guard.release();
            // Draining is what frees a full queue, so a refused checkpoint must not skip it; a
            // session deleted meanwhile must not be drained under, nor one whose capture is off here by now.
            if (
                scope &&
                !noted &&
                !guard.stop() &&
                !captureDisabled(sessionId) &&
                !scope.isOver?.()
            )
                memoryCaptureDrain.schedule(scope);
        }
    };
    /** The sessions whose opening this instance has heard of. */
    const openedSessions = new BoundedSessionMap<true>(MAX_TRACKED_SESSIONS);
    const scheduleOpeningDrain = async (sessionId: string): Promise<void> => {
        const guard = guardCheckpoint(sessionId);
        try {
            // Ahead of the resend, during which the instance can close: OpenCode is asked nothing behind that.
            const projectRoot = await sessionRootFor(sessionId);
            void noticeFolder(sessionId);
            // That read can say that this session is a subagent's.
            if (isCaptureClosing || guard.stop()) return;
            // A terminal can show a session of the home directory in an instance of another one.
            if (goesByHome(projectRoot) && !deps.config.allow_home_project) return;
            // As at the end of a turn, since the drain could read a deleted session's messages.
            await resendDeletions(moduleClient);
            // Where one is not confirmed, or capture is off for the session here by its turn, an opening leaves the queue to
            // that, and the next hello of its session asks again: the read above can name no folder yet, and a file can say no.
            const isLeft = () =>
                (isDeletionOpen(moduleClient, projectRoot) || captureDisabled(sessionId)) &&
                (openedSessions.delete(sessionId) || true);
            const isOver = () => excludedFromCapture(sessionId) || isLeft();
            const scope = {
                sessionId,
                projectRoot,
                isUnattended,
                isOpening: true,
                isOver,
                requestTimeouts: () => requestTimeoutsOf(sessionId),
            };
            if (!guard.stop() && !isOver()) memoryCaptureDrain.schedule(scope);
        } finally {
            if (!hasRoot(sessionId)) openedSessions.delete(sessionId);
            guard.release();
        }
    };
    /** Has what waits read as a session opens, so that a later request of it can carry that. Nobody waits for it, and it
     * comes once for each session. With no summarizer model no text is read, so it asks nothing and starts no daemon, but for
     * a session that came back, whose own deletion is tried first in any case. The sentence of the session's folder goes
     * ahead of all that, also where capture is off. */
    const drainForOpening = (sessionId: string): void => {
        askRootAgain(sessionDirectoryDeps, sessionId);
        void noticeFolder(sessionId);
        if (isCaptureClosing || openedSessions.has(sessionId)) return;
        const met = meetSession(sessionId, true);
        if (met)
            return void met.then(() => heldSessions.has(sessionId) || drainForOpening(sessionId));
        // A session with no name yet gets it behind this, where the drain asks again.
        if (captureDisabled(sessionId, deps.directory)) return;
        if (!openings.has(sessionId)) openers.set(sessionId, true);
        openings.set(sessionId, true);
        const waits = currentExtractionNotice(deps.config, deps.admission, deps.directory);
        if (waits !== undefined) return;
        openedSessions.set(sessionId, true);
        void scheduleOpeningDrain(sessionId).catch((error) =>
            log(`memory capture drain not scheduled: ${failureMessage(error)}`),
        );
    };
    /** Checkpoints the waiting sessions once more, one after another, since each reads its transcript first. It stops at
     * a failure behind which no waiting session has a route, as where the connection is gone, and the session that met that
     * goes behind the others. One round runs at a time. */
    const checkpointAgain = (byAnswer: boolean): Promise<void> => {
        if (isCaptureClosing || waitingSessions.size === 0) return Promise.resolve();
        if (furtherRound) {
            furtherRound.isAnswered ||= byAnswer;
            return furtherRound.done;
        }
        furtherRound = { done: Promise.resolve(), isAnswered: byAnswer };
        const round = furtherRound;
        round.done = (async () => {
            // As at the end of a turn, since the drain behind a checkpoint could read a deleted session's messages.
            await resendDeletions(moduleClient);
            for (const [id] of [...waitingSessions.entries()]) {
                if (isCaptureClosing) break;
                // The session's own checkpoint can have been accepted by now, or be under way.
                if (!waitingSessions.has(id) || readingSessions.has(id)) continue;
                round.sessionId = id;
                const outcome = await checkpointMemory(id, true);
                // While a project's file says no the session waits on, since it can have no later turn.
                if (projectConfigDisabled() || excludedFromCapture(id)) waitingSessions.delete(id);
                if (byAnswer && waitingSessions.has(id)) answersFrom = performance.now() + HOLD_MS;
                if (outcome !== "no_daemon") continue;
                // Where a route stands, the connection does too, and the failure is this session's own.
                if (routedSessions().length === 0) break;
            }
        })()
            .catch((error) => log(`memory capture round failed: ${failureMessage(error)}`))
            .finally(() => {
                furtherRound = undefined;
            });
        return round.done;
    };
    /** For the plugin's entry, which hears of each answered route of this instance. */
    const checkpointWaitingSessions = async (): Promise<void> => {
        void offerNotedSoon();
        // A round that is out learns of each answer, for a close that would wait for it.
        if (furtherRound || performance.now() >= answersFrom) await checkpointAgain(true);
    };
    /** Offers what earlier ends of OpenCode in the folder of an opened session left unconfirmed, each session once for that
     * opening. An answered route or an accepted checkpoint begins it, so it starts no daemon. What a close cuts off stays
     * noted. */
    const offerNoted = async (): Promise<void> => {
        for (const [opener, isOpened] of openers) {
            if (isCaptureClosing) return;
            await sessionDirectoryFor(opener);
            // A folder that OpenCode names later has its turn behind the next answer.
            if (!isInItsFolder(opener)) continue;
            openers.delete(opener);
            if (excludedFromCapture(opener)) continue;
            const from = offeredFrom(opener);
            const isAway = goesByHome(knownSessionRoot(sessionDirectoryDeps, opener));
            if (isAway && !deps.config.allow_home_project) continue;
            // The opened session hands its own words in at the end of its turn.
            const noted = unconfirmedSessions(from);
            noted.delete(opener);
            if (noted.size === 0) continue;
            await resendDeletions(moduleClient);
            for (const [id, notedAt] of noted) {
                if (isCaptureClosing) return;
                if (readingSessions.has(id)) continue;
                const isRouted = moduleClient.hasSessionRoute?.(id);
                await checkpointMemory(id, true, { ...from, notedAt });
                // The question of its folder can have opened one more.
                if (!isRouted && !openings.has(id)) moduleClient.closeSession?.(id);
            }
            const waits = currentExtractionNotice(deps.config, deps.admission, deps.directory);
            if (isOpened && waits === undefined) await scheduleOpeningDrain(opener);
        }
    };
    let offering = Promise.resolve();
    /** One round at a time, so that who waits for his own has waited for one that is out. */
    const offerNotedSoon = (): Promise<void> => {
        offering = offering
            .then(offerNoted)
            .catch((error) =>
                log(`memory capture offers no session again: ${failureMessage(error)}`),
            );
        return offering;
    };
    /** Ahead of a count or a drop of what waits, so that both hold what is noted in the session's folder. */
    const queueNoted = async (sessionId: string): Promise<void> => {
        if (captureDisabled(sessionId, deps.directory)) return;
        openers.set(sessionId, openers.get(sessionId) ?? false);
        await withTimeout(offerNotedSoon(), QUIT_MS, "the offer is still out").catch((error) =>
            log(`memory capture counts without what is noted: ${failureMessage(error)}`),
        );
        // The terminal's dialog reads the status by itself.
        deps.liveSessionState?.notedLeft.set(sessionId, notedText(sessionId, false) ?? "");
    };
    /** Of the sessions that are still noted behind {@link queueNoted}, as those of other folders. With `isOver` they go. */
    const notedText = (sessionId: string, isOver: boolean): string | undefined => {
        const count = unconfirmedAnywhere(offeredFrom(sessionId), isOver);
        if (count === 0) return undefined;
        const which = `The daemon had not confirmed ${count} ${count === 1 ? "session" : "sessions"} when OpenCode closed, which no count holds.`;
        return isOver
            ? `${which} No other session offers what was said there any more.`
            : `${which} What was said there can still be offered from another session of the same folder, within 48 hours. To leave it out, run \`/eidnara-memory-mark drop-waiting all --yes\`.`;
    };
    /** For an instance in which nothing asks the daemon, so that no answer to a route begins a round. A timer that is armed
     * and fires sooner stands. */
    const armFurtherCheckpoints = (): void => {
        const due = performance.now() + furtherWaitMs;
        if (
            isCaptureClosing ||
            waitingSessions.size === 0 ||
            due > furtherUntil ||
            due >= furtherDue
        )
            return;
        clearTimeout(furtherTimer);
        furtherDue = due;
        furtherTimer = setTimeout(() => {
            furtherDue = Number.POSITIVE_INFINITY;
            if (waitingSessions.size === 0) return;
            // This paces itself, so its failures are not to lengthen the pause in which the user's own calls are refused.
            moduleClient.endBackoff?.();
            furtherWaitMs = Math.min(furtherWaitMs * 2, FURTHER_MOST_MS);
            void checkpointAgain(false).finally(armFurtherCheckpoints);
        }, furtherWaitMs);
        furtherTimer.unref();
    };
    /** One attempt for each waiting session that has a route, for `forMs` at most. Where no route was answered, none can
     * arrive. So a round that the timer began is waited for only where a waiting session has a route or one was answered
     * since. */
    const attemptAtClose = (forMs: number): Promise<unknown> | undefined => {
        const reachable = routedSessions();
        const round = furtherRound;
        if (forMs <= 0 || (reachable.length === 0 && !round?.isAnswered)) return undefined;
        const left = reachable.values();
        const attempt = async (): Promise<void> => {
            for (const id of left) {
                // The one that is out can have read the transcript ahead of a newer failure.
                if (id === round?.sessionId) await round.done;
                if (waitingSessions.has(id)) await checkpointMemory(id, true);
            }
        };
        const all = [round?.done, ...Array.from({ length: CLOSE_ATTEMPTS_AT_ONCE }, attempt)];
        return withTimeout(Promise.all(all), forMs, "the waiting sessions are still out").catch(
            () => undefined,
        );
    };
    /** Stops capture for this hook before its transport is torn down: later checkpoints write
     * nothing, what the user has typed and what a turn that has ended left have {@link closeWait} to reach the daemon and
     * are not sent behind it, a session with something that is not confirmed by then is noted, a session that waits for the daemon and has a route to it is checkpointed once more inside that wait, pending user checkpoints settle, and the drain cancels its batch in flight. A call of the drain that waits in the transport is not
     * stopped: it is sent in its turn. */
    const closeMemoryCapture = async (): Promise<void> => {
        isCaptureClosing = true;
        // Ahead of the waits below, so that a claim which is answered during one of them starts no model call.
        const drained = memoryCaptureDrain.close();
        clearTimeout(furtherTimer);
        const now = performance.now();
        // A close that begins later than a quit can last belongs to another one.
        if (now - closeWait.began > QUIT_MS) closeWait.began = now;
        const leftMs = closeWait.began + closeWait.forMs - now;
        const endQuestions = (): void => {
            areQuestionsOver = true;
            captureClosing.reject(new Error("the instance is ending"));
        };
        if (leftMs > HAND_IN_MS) setTimeout(endQuestions, leftMs - HAND_IN_MS).unref();
        else endQuestions();
        if (leftMs > 0) nameLinesOnTheirWay();
        // The close's own try of a waiting session lasts as long as the wait: the question of its folder holds it to the
        // last second, in which it is handed in.
        const attempted = attemptAtClose(leftMs);
        // Behind this only another opening hands in what was said last. `opencode run` ends its instance with the turn, so
        // the whole checkpoint of that is still to come then.
        const handedIn = [...pendingUserCaptures.values(), ...turnEnds.values()];
        if (handedIn.length > 0 && leftMs > 0) {
            const taken = new AbortController();
            await Promise.race([
                Promise.allSettled(handedIn),
                delay(leftMs, undefined, { signal: taken.signal }).catch(() => undefined),
            ]);
            taken.abort();
        }
        // The instance ends its transport behind this, and a daemon that it started now would outlive the quit. What the user
        // typed last goes ahead of this, since the start check also finds a daemon that runs.
        moduleClient.endStarts?.();
        if (attempted) await attempted;
        captureClosed = true;
        // The process can end during the waits below, so what is lost is said and written first.
        for (const waiting of waitingLines) waiting();
        captureStop.abort(new Error("memory capture closed"));
        // A call that stood in the transport has ended by the next turn, and its line has said so.
        await new Promise<void>((resolve) => setTimeout(resolve, 0));
        const left = [...unconfirmed].filter(([id]) => !captureDisabled(id));
        const areNoted = left.map(([id]) => noteLeft(id)).every(Boolean);
        if (left.length > 0)
            log(`memory capture left ${left.length} sessions unconfirmed at a close`);
        if (left.some(([, { isOff }]) => !isOff)) sayUnread(areNoted);
        if (untypedRun && hasForeignSession) console.error(`[eidnara] ${foreignSessionNotice()}`);
        flushLogger();
        await Promise.all(
            [...pendingUserCaptures.values()].map((pending) => pending.catch(() => undefined)),
        );
        // A call of the drain that waits for a start of the daemon is over only with that. Behind this the transport ends,
        // and it is not sent. A terminal has other instances to end, and `opencode run` has nothing but this to wait for.
        const restMs = Math.max(0, closeWait.began + closeWait.forMs - performance.now());
        await withTimeout(drained, restMs, "the drain is still out").catch((error) =>
            log(`memory capture close: ${failureMessage(error)}`),
        );
    };

    const rustToolBackends: RustToolBackends = {
        reduce: async ({ sessionId, drop, commandId }) => {
            // Eidnara shows no tag while it takes the tool as absent in a session of the user's own, so it queues no number
            // that comes then. A subagent goes by the rules of its agent, which OpenCode offers the tool by.
            if (!subagentSessions.has(sessionId) && reduceAbsent(sessionId, isReduceTakenAway())) {
                throw new Error(`eidnara_reduce drop request has no valid tags: ${drop} not found`);
            }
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
        // The call has its five seconds from its own begin, as at a checkout's root: the question of the session's folder is
        // asked again here, and once more for what is left where one that the typed message's offer opened runs out inside
        // them. So a quit right behind the answer finds a daemon on its way up. One that is away at once is not asked twice.
        projectRootForSession: async (sessionId) => {
            const began = Date.now();
            askRootAgain(sessionDirectoryDeps, sessionId);
            try {
                return await projectRootForLiveSession(sessionId);
            } catch (error) {
                await askRootOnceMore(sessionDirectoryDeps, sessionId, began);
                if (!hasRoot(sessionId)) throw error;
                return projectRootForLiveSession(sessionId);
            }
        },
        promptSurfaceRuntime: deps.promptSurfaceRuntime,
        promptSurface: deps.config.prompt_surface,
        language: deps.config.language,
    });

    const systemPromptHash = createSystemPromptHashHandler({
        promptSurface: deps.config.prompt_surface,
        compactionOff: reduceOff,
        isReduceTakenAway,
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
    const refusedNoticed: Noticed = new BoundedSessionMap(MAX_TRACKED_SESSIONS);
    /** Of a store that could not be written: a session that was told of another refusal is told of that as well. */
    const unwrittenNoticed: Noticed = new BoundedSessionMap(MAX_TRACKED_SESSIONS);
    const unlistedNoticed: Noticed = new BoundedSessionMap(MAX_TRACKED_SESSIONS);
    const stateNoticed: Noticed = new BoundedSessionMap(MAX_TRACKED_SESSIONS);
    const unresolvedNoticed: Noticed = new BoundedSessionMap(MAX_TRACKED_SESSIONS);
    const noWindowNoticed: Noticed = new BoundedSessionMap(MAX_TRACKED_SESSIONS);
    const keepsFailingNoticed: Noticed = new BoundedSessionMap(MAX_TRACKED_SESSIONS);
    const keepsFailingNoticedElsewhere: Noticed = new BoundedSessionMap(MAX_TRACKED_SESSIONS);
    /** The sessions whose summaries keep failing, by the daemon's latest word on each. */
    const keepsFailing = new BoundedSessionMap<true>(MAX_TRACKED_SESSIONS);
    const noHistoryNoticed: Noticed = new BoundedSessionMap(MAX_LIVE_USAGE_SESSIONS);
    const noHistoryNoticedElsewhere: Noticed = new BoundedSessionMap(MAX_LIVE_USAGE_SESSIONS);
    /** The latest request without its history: where that ends, and the prompt that the model has from then on. */
    const noHistory = new BoundedSessionMap<Record<"end" | "prompt", string | undefined>>(
        MAX_LIVE_USAGE_SESSIONS,
    );
    /** What each session was told last of a request without the project's memory, until it was told of one that has it again. */
    const memoryNoticed = new BoundedSessionMap<string>(MAX_OPEN_OUTAGES);
    /** The same of a daemon that gave no answer, or was lost behind the request, until it was told of one that answers again. */
    const answerNoticed = new BoundedSessionMap<string>(MAX_OPEN_OUTAGES);
    /** Which words of {@link noticeOwn} the latest request of each session ended as, where it ended as one of them. */
    const ended = new BoundedSessionMap<string[]>(MAX_TRACKED_SESSIONS);
    const noticeOnce = (
        noticed: Noticed,
        sessionId: string,
        message: string,
        isAhead: boolean,
        /** Beside that it is noted, which ends with the session. */
        holds: () => boolean,
        /** Whether it is of this session alone, so that a terminal that shows another one does not take it. */
        isOfSession = false,
        /** What it comes once for. */
        key = sessionId,
    ): void => {
        if (subagentSessions.has(sessionId) || noticed.has(key)) return;
        const isNoted = note(noticed, key);
        const toast: TuiToast = {
            title: "Eidnara memory",
            message,
            variant: "warning",
            // It comes once, and it has some fifty words.
            duration: 20_000,
        };
        const isDue = () => isNoted() && !subagentSessions.has(sessionId) && holds();
        const turn: Turn = { isAhead, holds: isDue };
        const shown = inTurn(deps.client, turn, () => {
            if (isOfSession && notifySession("toast", { ...toast }, sessionId))
                return holdScreen(toast.duration);
            // A terminal without Eidnara's part names no session, and OpenCode's own toast reaches it.
            return !(isOfSession && isTuiConnected()) && showHostToast(deps.client, toast);
        });
        // A notice that OpenCode did not take is tried again at the next such request.
        void shown.then((taken) => {
            if (!taken && isNoted()) noticed.delete(key);
        });
    };
    /** Tells the project's sessions once of a deletion that waits for another store, which has no file. */
    const noticeOtherStore = (sessionId: string, projectRoot: string): void => {
        const notice = otherStoreNotice(moduleClient, projectRoot);
        if (!notice) return;
        const { project, message } = notice;
        const holds = () => !isUnattended();
        noticeOnce(otherStoreNoticed, sessionId, message, false, holds, true, project);
    };
    /** The sessions that came back under an id whose deletion is noted, each with that one as it was read last, and with the
     * wait for the try to have it confirmed that is under way. They stand in `deletedSessions` as well, which holds back all that the daemon would store of them. */
    type OpenDeletion = NonNullable<ReturnType<typeof openDeletionOf>>;
    const heldSessions = new Map<string, { deletion: OpenDeletion; trying?: Promise<void> }>();
    const metSessions = new BoundedSessionMap<true>(MAX_TRACKED_SESSIONS);
    const isDeleted = (sessionId: string) =>
        deletedSessions.has(sessionId) && !heldSessions.has(sessionId);
    /** Lets go of a held session. One that was deleted anew meanwhile is held no more, and stays deleted. */
    const release = (sessionId: string) =>
        heldSessions.delete(sessionId) && deletedSessions.delete(sessionId);
    const confirmDeletion = async (sessionId: string, projectRoot: string): Promise<void> => {
        await resendDeletionOf(moduleClient, sessionId).catch(() => {});
        if (openDeletionOf(moduleClient, sessionId, heldSessions.get(sessionId)?.deletion)) {
            const holds = () => heldSessions.has(sessionId) && !isUnattended();
            return noticeOnce(heldNoticed, sessionId, HELD_NOTICE, false, holds, true);
        }
        if (release(sessionId)) noticeOtherStore(sessionId, projectRoot);
    };
    /** Holds a session whose deletion is noted as this instance first sees it, and tries to have that confirmed, then and
     * where the caller asks `again`. It answers with a wait for the try under way, which lasts as long as a round's at most
     * for all who wait. */
    const meetSession = (sessionId: string, again = false): Promise<void> | undefined => {
        const held = heldSessions.get(sessionId);
        const isKnown = metSessions.has(sessionId) || deletedSessions.has(sessionId);
        if (held?.trying || (!held && isKnown)) return held?.trying;
        metSessions.set(sessionId, true);
        const deletion = openDeletionOf(moduleClient, sessionId, held?.deletion);
        // Another process, or another session's round, can have had it confirmed.
        if (!deletion) return void release(sessionId);
        if (held && !again) return;
        addBoundedSession(deletedSessions, sessionId);
        const now: typeof held = { deletion };
        heldSessions.set(sessionId, now);
        const tried = confirmDeletion(sessionId, deletion.projectRoot).finally(() => {
            now.trying = undefined;
        });
        now.trying = withTimeout(tried, ROUND_MS, "its deletion is still out").catch(() => {});
        return now.trying;
    };
    /** Counts the messages that a checkpoint passed over since no listing names their command, each once. The session is
     * told of the first, by its log and by a notice, which a later checkpoint gives where nobody could see it. A bare name
     * that holds no white space lost no word, so it has none here; one that holds some reads as a name with words. */
    const noteUnlistedCommands = (
        sessionId: string,
        passed: ReadonlyMap<string, string | undefined>,
    ): void => {
        const counted = unreadCommandLines.get(sessionId) ?? new Map<string, string>();
        const isUntold = counted.size === 0;
        for (const [id, name] of passed) if (name !== undefined) counted.set(id, name);
        const [first] = counted.values();
        if (first === undefined) return;
        unreadCommandLines.set(sessionId, counted);
        const notice = unlistedCommandNotice(first);
        if (isUntold) sessionLog(sessionId, notice);
        noticeOnce(unlistedNoticed, sessionId, notice, false, () => !isUnattended(), true);
    };
    /** Tells the terminals that show the session `here`, once, or all others `elsewhere` where none does. What it says
     * `here` is asked at its turn, and so is whether it `holds`. One that does not stays untold. */
    const noticeSessionOnce = (
        sessionId: string,
        noticed: Noticed,
        here: () => string,
        noticedElsewhere: Noticed,
        elsewhere: string,
        isAhead: boolean,
        holds: () => boolean = () => true,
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
            noticeOnce(noticedElsewhere, sessionId, elsewhere, isAhead, holds);
            return false;
        };
        const told = inTurn(deps.client, { isAhead, holds: () => isNoted() && holds() }, show);
        void told.then((isTold) => isTold || !isNoted() || noticed.delete(sessionId));
    };
    /** OpenCode takes a toast also where no terminal is left, so the other terminals are told only while one is connected. */
    const noticeKeepsFailing = (sessionId: string): void => {
        if (keepsFailingNoticed.has(sessionId)) return;
        const here = () => KEEPS_FAILING_NOTICE;
        const inOthers = keepsFailingNoticedElsewhere;
        const elsewhere = KEEPS_FAILING_ELSEWHERE_NOTICE;
        const holds = () => keepsFailing.has(sessionId) && !isUnattended();
        noticeSessionOnce(sessionId, keepsFailingNoticed, here, inOthers, elsewhere, false, holds);
    };
    /** For words that say "this request", once for each outage that `noticed` holds of a session: the word on a declined
     * request, and behind it, where it `isReturn`, the one on an applied request. Behind that the next outage is told anew.
     * At its turn the session's own terminals are told, and every terminal only where none of those took it, while the
     * session's latest request has ended as this one. A session that OpenCode has not named as the user's own is told at a
     * later request, and the answer says whether it was named. */
    const noticeOwn = (
        noticed: BoundedSessionMap<string>,
        sessionId: string,
        message: string,
        isReturn = false,
    ): boolean => {
        const isOwn = () =>
            ownSessionCreatedAt(sessionId) !== undefined && !subagentSessions.has(sessionId);
        if (!isOwn()) return false;
        ended.set(sessionId, [...(ended.peek(sessionId) ?? []), message]);
        const holds = () => {
            const last = noticed.peek(sessionId);
            const isLess =
                LAST_FORM_NOTICES.includes(last ?? "") && !LAST_FORM_NOTICES.includes(message);
            const isDue = isReturn ? last !== undefined : last === undefined || isLess;
            return isDue && isOwn() && ended.peek(sessionId)?.includes(message) === true;
        };
        const toast = { title: "Eidnara memory", message, variant: "warning" } as const;
        const show = () =>
            (notifySession("toast", { ...toast }, sessionId) && holdScreen()) ||
            showHostToast(deps.client, toast);
        const told = inTurn(deps.client, { isAhead: false, holds }, show);
        void told.then((isTold) => {
            if (isTold && isReturn) noticed.delete(sessionId);
            else if (isTold) noticed.set(sessionId, message);
        });
        return true;
    };
    /** Says once in a session which memory it has where its folder lies below a checkout's root, as soon as OpenCode has named
     * the folder. It reads nothing ahead of that: a read that fails would choose the session's root. */
    const noticeFolder = async (sessionId: string): Promise<void> => {
        if (folderNoticed.get(sessionId) || isUnattended()) return;
        const isNoted = note(folderNoticed, sessionId);
        const root = namedDirectoryBySession.has(sessionId) && (await namedProjectRoot(sessionId));
        if (!root || !hasRoot(sessionId)) return void folderNoticed.delete(sessionId);
        const message = folderNotice(sessionDirectoryBySession.get(sessionId) ?? root, root);
        if (message === undefined || subagentSessions.has(sessionId)) return;
        const toast = { title: "Eidnara memory", message, variant: "info" } as const;
        const show = () =>
            (notifySession("toast", { ...toast }, sessionId) && holdScreen()) ||
            showHostToast(deps.client, toast);
        const isTold = await inTurn(deps.client, { isAhead: true, holds: isNoted }, show);
        if (!isTold) folderNoticed.delete(sessionId);
    };
    /** Tells the user, once in the process, that the user's file names another person than the session goes by, and as the status
     * does, under whose name its memory commands read where that is another one: in the session's own terminals, and by OpenCode's
     * toast, which reaches each of its terminals, where none has Eidnara's part. It comes with what was typed at `typedAt`, and not
     * ahead of it. A fork copies what was typed before it began, and nobody types in a subagent's session. At its turn the notice
     * is dropped where its words no longer hold, and then, as where nobody could see it, the next typed message tries again. */
    const tellNewName = async (sessionId: string, typedAt = Date.now()): Promise<void> => {
        const text = () => {
            const directory = knownSessionDirectory(sessionDirectoryDeps, sessionId);
            const projectRoot = knownSessionRoot(sessionDirectoryDeps, sessionId, directory);
            const isNamed = namedDirectoryBySession.get(sessionId) === directory;
            const person = moduleClient.personOf?.(sessionId, projectRoot);
            const memory = isNamed ? kernelClient({ sessionId, projectRoot }) : undefined;
            const changed = newNameText(person);
            // Of the status's lines on names, the one of the session's own says nothing new.
            const beside = sessionNameLines(person, memory).replace(personLine(person), "");
            return changed && changed + beside;
        };
        if (newNameNoticed.size > 0 || text() === undefined) return;
        // OpenCode says whose the session is, by a read that pins no root for its route, also where it fails.
        const {
            sessionDirectoryBySession: _,
            sessionMetadataReadStateBySession: __,
            isFolderUsed: ___,
            ...own
        } = sessionDirectoryDeps;
        if (!sessionOrigins.has(sessionId)) await resolveSessionDirectory(own, sessionId);
        const message = text();
        if (message === undefined) return;
        const isOwn = () => (ownSessionCreatedAt(sessionId) ?? Number.POSITIVE_INFINITY) <= typedAt;
        const holds = () => isOwn() && text() === message && !isUnattended();
        // Two sessions can wait for that read at once, and the process has one notice.
        noticeOnce(newNameNoticed, sessionId, message, true, holds, true, "process");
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
        heldSessions.has(sessionId) ||
        rustTransform.getState(sessionId).isUnfoldedByFile === true;
    /** The sessions that were told of a refusal, each with whether what it was told last names `/compact`. */
    const refusalNoticed = new BoundedSessionMap<boolean>(MAX_TRACKED_SESSIONS);
    /** The sessions that are told of a refusal now. One that comes meanwhile is left to the next. */
    const tellingOfRefusal = new Set<string>();
    /** Where Eidnara does not fold, OpenCode's own compaction answers a refusal as it is configured. */
    const isNeverToldOfRefusals = (sessionId: string): boolean =>
        compactionOff || isDeleted(sessionId) || subagentSessions.has(sessionId);
    /** The session's own status, by the read that `/eidnara-flush` makes; `undefined` where it does not come. */
    const statusAtRefusal = async (sessionId: string) => {
        try {
            const answer = await moduleClient.call({
                sessionId,
                projectRoot: await projectRootForLiveSession(sessionId),
                method: "session.status",
                body: { method: "session.status", session_id: sessionId },
                timeoutMs: FLUSH_STATUS_TIMEOUT_MS,
            });
            return moduleResponseValue(answer);
        } catch (error) {
            sessionLog.debug(sessionId, "the status at a refusal:", error);
            return undefined;
        }
    };
    /** Says the way out of a refusal once, and once more where a later one finds that a short message does not help now. */
    const tellOfRefusal = async (sessionId: string, last: boolean | undefined): Promise<void> => {
        const outage = foldsNothing(sessionId)
            ? undefined
            : summaryOutage(await statusAtRefusal(sessionId));
        // A compaction or an answer can have ended the refusal by now.
        if (isNeverToldOfRefusals(sessionId) || !refusals.isRefused(sessionId)) return;
        if (hasEnded(deps.client)) return;
        const [here, elsewhere, namesCompact] =
            foldsNothing(sessionId) || outage === "key_refused"
                ? [REFUSED_UNFOLDED_NOTICE, REFUSED_UNFOLDED_ELSEWHERE_NOTICE, true]
                : outage === "no_answer"
                  ? [REFUSED_NO_ANSWER_NOTICE, REFUSED_NO_ANSWER_ELSEWHERE_NOTICE, true]
                  : [REFUSED_FOR_LENGTH_NOTICE, REFUSED_ELSEWHERE_NOTICE, false];
        if (last === namesCompact) return;
        const toast = { title: "Eidnara", variant: "warning", duration: 20_000 } as const;
        const isTaken =
            (notifySession("toast", { ...toast, message: here }, sessionId) &&
                holdScreen(toast.duration)) ||
            (await showHostToast(deps.client, { ...toast, message: elsewhere }));
        // A notice that OpenCode did not take is tried again at the next refusal.
        if (isTaken && !isDeleted(sessionId)) refusalNoticed.set(sessionId, namesCompact);
    };
    const noticeRefusedForLength = (sessionId: string): void => {
        const last = refusalNoticed.get(sessionId);
        if (last || tellingOfRefusal.has(sessionId) || isNeverToldOfRefusals(sessionId)) return;
        tellingOfRefusal.add(sessionId);
        void tellOfRefusal(sessionId, last).finally(() => tellingOfRefusal.delete(sessionId));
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
            onUnprepared: (sessionId) => ended.delete(sessionId),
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
            reduceOff,
            isReduceTakenAway,
            modelLimits,
            requestTimeouts: requestTimeoutsOf,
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
        // No `projectRoot` option: the transform routes each session by the root of its own directory.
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
        // Nobody waits for it here, where a stop of the turn or another array could come in between.
        void meetSession(sessionId);
        if (deletedSessions.has(sessionId)) return;
        const outcome = await rustTransform.run(sessionId, output);
        void noticeFolder(sessionId);
        // The session can be deleted while the pass delivers its note receipts.
        if (deletedSessions.has(sessionId)) return;
        // A pass that was overtaken or not admitted says nothing of the session.
        if (outcome === undefined) return;
        ended.delete(sessionId);
        // Whatever became of the pass: the model is that of the prompt, and at the notice's turn that of the newest one.
        const statedWindow = () =>
            getSdkWindowUnderFloor(modelLimits, liveModelBySession.get(sessionId));
        const stated = statedWindow();
        if (stated !== undefined) {
            const holds = () => statedWindow() === stated;
            const message = noWindowNotice(stated, "opencode");
            noticeOnce(noWindowNoticed, sessionId, message, false, holds);
        }
        // With memory or its block off by the user's own setting, no request lacks it.
        const { enabled, auto_inject } = deps.config.memory ?? {};
        const hasMemory = enabled !== false && auto_inject?.enabled !== false;
        const without = outcome.kind === "declined" && hasMemory ? outcome : undefined;
        // A last form that holds no memory leaves the request without it.
        const isLast = without?.servedLastApplied && without.hasMemoryBlock;
        const noAnswerNotice = isLast ? NO_ANSWER_LAST_FORM_NOTICE : NO_ANSWER_NOTICE;
        const notUpNotice = isLast ? NOT_UP_LAST_FORM_NOTICE : NOT_UP_NOTICE;
        const isTold = without?.noAnswer
            ? noticeOwn(answerNoticed, sessionId, noAnswerNotice)
            : without?.isNotUp && noticeOwn(memoryNoticed, sessionId, notUpNotice);
        // A daemon that refused the pass is no matter of a request that has its last answer once more.
        if (outcome.kind === "applied" || (outcome.servedLastApplied && !outcome.refusedFor)) {
            declined.delete(sessionId);
            standingNotices.delete(sessionId);
            if (outcome.kind !== "applied") return;
            if (outcome.hasProjectMemory) withoutMemory.delete(sessionId);
            if (outcome.kernelStoreRefused)
                noticeKernelRefusal(sessionId, outcome.kernelStoreRefused);
            if (outcome.hasMemoryBlock) noticeOwn(memoryNoticed, sessionId, UP_AGAIN_NOTICE, true);
            noticeOwn(answerNoticed, sessionId, ANSWERS_AGAIN_NOTICE, true);
            if (outcome.keepsFailing === false) keepsFailing.delete(sessionId);
            else if (outcome.keepsFailing && !subagentSessions.has(sessionId)) {
                keepsFailing.set(sessionId, true);
                noticeKeepsFailing(sessionId);
            }
            return;
        }
        const refused = refusedNotice(outcome, "opencode");
        const before = declined.peek(sessionId);
        // The status names the present cause, and the one before it no longer.
        if (!refused && before?.refusedFor) standingNotices.delete(sessionId);
        declined.set(sessionId, outcome);
        // The word on the daemon stands in its place.
        if (isTold) return void standingNotices.delete(sessionId);
        const tell = (
            reason:
                | "overLimit"
                | "isBareAgain"
                | "sessionStateUnsupported"
                | "sessionUnresolved"
                | "refusedFor",
            noticed: Noticed,
            message: string,
        ) => {
            if (!outcome[reason]) return;
            standingNotices.set(sessionId, message);
            const holds = () => {
                const now = declined.peek(sessionId)?.[reason];
                const isSame = reason === "refusedFor" ? now === outcome.refusedFor : Boolean(now);
                return isSame && !ended.has(sessionId);
            };
            noticeOnce(noticed, sessionId, message, false, holds);
        };
        if (outcome.overLimit)
            tell("overLimit", overLimitNoticed, overLimitNotice(outcome.overLimit));
        const isUnwritten = outcome.refusedFor === "unwritten";
        if (refused) tell("refusedFor", isUnwritten ? unwrittenNoticed : refusedNoticed, refused);
        else tell("isBareAgain", bareNoticed, BARE_NOTICE);
        tell("sessionStateUnsupported", stateNoticed, SESSION_STATE_UNSUPPORTED_NOTICE);
        const unresolved = `${SESSION_UNRESOLVED_NOTICE} ${outcome.sessionUnresolved}`;
        tell("sessionUnresolved", unresolvedNoticed, unresolved);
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
            // Unless this process has served the session, its daemon knows it in the project of its older note there.
            const isServed = metSessions.has(sessionId) && !deletedSessions.has(sessionId);
            const last = heldSessions.get(sessionId)?.deletion;
            const older = isServed ? undefined : openDeletionOf(moduleClient, sessionId, last);
            addBoundedSession(deletedSessions, sessionId);
            if (older && older.store === moduleClient.store)
                sessionDirectoryBySession.set(sessionId, older.projectRoot);
            heldSessions.delete(sessionId);
            // A thousand deletions end no hold.
            for (const held of heldSessions.keys()) addBoundedSession(deletedSessions, held);
            markCheckpointsDeleted(sessionId);
            if (directory) namedDirectoryBySession.set(sessionId, directory);
            rustTransform.clearSession(sessionId);
            foreignWarned.delete(sessionId);
            foreignWarnedElsewhere.delete(sessionId);
            overLimitNoticed.delete(sessionId);
            bareNoticed.delete(sessionId);
            refusedNoticed.delete(sessionId);
            unwrittenNoticed.delete(sessionId);
            unlistedNoticed.delete(sessionId);
            unreadCommandLines.delete(sessionId);
            memoryNoticed.delete(sessionId);
            answerNoticed.delete(sessionId);
            ended.delete(sessionId);
            stateNoticed.delete(sessionId);
            unresolvedNoticed.delete(sessionId);
            noWindowNoticed.delete(sessionId);
            keepsFailingNoticed.delete(sessionId);
            keepsFailingNoticedElsewhere.delete(sessionId);
            keepsFailing.delete(sessionId);
            noHistoryNoticed.delete(sessionId);
            noHistoryNoticedElsewhere.delete(sessionId);
            noHistory.delete(sessionId);
            withoutMemory.delete(sessionId);
            standingNotices.delete(sessionId);
            refusalNoticed.delete(sessionId);
            commandLifetimes.end(sessionId);
            dropWaitingAnswers(sessionId);
            rejectedRepeats.delete(sessionId);
            waitingSessions.delete(sessionId);
            unconfirmed.delete(sessionId);
            dropUnconfirmed(sessionId);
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

    const isOfThisProject = (sessionId: string) =>
        isOfLoadedProject(namedDirectoryBySession.get(sessionId), deps.directory);

    const kernelClient = kernelClientResolver(deps.config, deps.lifetime);
    const commandHandler = createEidnaraCommandHandler({
        moduleClient,
        kernelClient,
        memoryOffSources: deps.config.memoryOffSources,
        compactionOff: compactionOffText(deps.foldAuthority.startup),
        servesEditor,
        foldAuthority: deps.foldAuthority,
        get memoryNotice() {
            const waits = currentExtractionNotice(deps.config, deps.admission, deps.directory);
            return waits ?? deps.liveSessionState?.unlistedReader;
        },
        projectCaptureOff: (sessionId) =>
            isOfThisProject(sessionId) ? projectCaptureOffText(deps.config, true) : undefined,
        memoryOff: (sessionId) => sessionMemoryOff(deps.config, isOfThisProject(sessionId), true),
        autoInject: deps.config.memory?.auto_inject?.enabled,
        offersCapture: (sessionId) => !captureDisabled(sessionId),
        standingNotice: (sessionId) => standingNotices.get(sessionId),
        keepsOldBlock: (sessionId) => {
            const last = declined.peek(sessionId);
            return last?.refusedFor !== undefined && last.servedLastApplied;
        },
        rejectedRepeats: (sessionId) => rejectedRepeats.get(sessionId),
        unreadCommandLines: (sessionId) => unreadCommandLines.get(sessionId)?.size,
        resolveProjectRoot: projectRootForCommand,
        answeredRoot: (sessionId) => answeredSessionRoot(sessionDirectoryDeps, sessionId),
        namedProjectRoot,
        queueNoted,
        notedText,
        sessionDirectory: (id) =>
            hasRoot(id) && namedDirectoryBySession.has(id) && sessionDirectoryBySession.get(id),
        isSessionDeleted: isDeleted,
        heldNotice: (sessionId) => (heldSessions.has(sessionId) ? HELD_NOTICE : undefined),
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
            // has deleted, and also where capture is off. It goes on behind two seconds in any case,
            // and behind four in a held session.
            await meetSession(sessionId, true);
            await resendDeletions(moduleClient);
            // That one can have had the session's own confirmed as well.
            await meetSession(sessionId);
            await checkpointMemory(sessionId);
            if (!unconfirmed.has(sessionId)) void offerNotedSoon();
            const projectRoot = projectRootBySession.get(sessionId);
            if (typeof projectRoot === "string") noticeOtherStore(sessionId, projectRoot);
        },
        drainForOpening,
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

    const hearEvent = (input: Parameters<typeof eventHook>[0]): Promise<void> => {
        const { type, properties } = input.event;
        const sessionId =
            type === "session.idle" && resolveEventSessionId(getSessionProperties(properties));
        // Ahead of the checkpoint, which takes out the mark that it finds.
        if (sessionId) markUnconfirmed(sessionId);
        // A turn that ends behind the start of a close is noted by that, and hands nothing in.
        if (!sessionId || isCaptureClosing) return eventHook(input);
        const over = eventHook(input).finally(() => {
            if (turnEnds.get(sessionId) === over) turnEnds.delete(sessionId);
        });
        turnEnds.set(sessionId, over);
        return over;
    };

    const hooks = {
        "experimental.chat.messages.transform": messagesTransform,
        "experimental.chat.system.transform": systemPromptHash.handler,
        "experimental.session.compacting": async (input: { sessionID: string }) => {
            rustTransform.compacting(input.sessionID);
            refusals.compacting(input.sessionID);
        },
        "experimental.text.complete": createTextCompleteHandler(),
        "chat.message": async (
            input: Parameters<typeof chatMessage>[0],
            output?: Parameters<typeof chatMessage>[1],
        ) => {
            if (input.sessionID) {
                askRootAgain(sessionDirectoryDeps, input.sessionID);
                markUnconfirmed(input.sessionID);
            }
            // A run that goes on with a session creates none, and no terminal names it.
            if (untypedRun && input.sessionID) drainForOpening(input.sessionID);
            // The marks are written whether capture is on or not, so a client opened later on the
            // session offers the same nothing.
            const parts = readOwnDataProperty(output, "parts");
            if (Array.isArray(parts)) {
                if (untypedRun) markOpenCodeUntypedParts(parts);
                if (servesEditor()) markEditorAttachments(parts);
            }
            if (input.sessionID) await meetSession(input.sessionID, true);
            return chatMessage(input, output);
        },
        event: hearEvent,
        "command.execute.before": async (input: unknown, output: unknown) => {
            const name = (input as { command?: unknown } | null)?.command;
            if (typeof name === "string") knownCommands.add(name);
            const sessionId = (input as { sessionID?: unknown } | null)?.sessionID;
            if (typeof sessionId === "string") await meetSession(sessionId, true);
            askRootAgain(sessionDirectoryDeps, String(sessionId));
            return commandExecuteBefore(input, output);
        },
        "tool.execute.after": createToolExecuteAfterHook({
            subagentSessions,
            client: deps.client,
            todoStateSet: async ({ sessionId, stateJson, ownerMessageId }) => {
                await meetSession(sessionId);
                if (deletedSessions.has(sessionId) || subagentSessions.has(sessionId)) {
                    return undefined;
                }
                const projectRoot = await sessionRootFor(sessionId);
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
        resolveSessionDirectory: SessionDirectoryResolver;
        memoryCaptureDrain: MemoryCaptureDrain;
        closeMemoryCapture: () => Promise<void>;
        checkpointWaitingSessions: () => Promise<void>;
        drainForOpening: (sessionId: string) => void;
    };
    Object.defineProperty(hooksWithBackends, "rustToolBackends", {
        value: rustToolBackends,
        enumerable: false,
    });
    Object.defineProperty(hooksWithBackends, "resolveSessionDirectory", {
        value: projectRootForMemoryTool,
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
    Object.defineProperty(hooksWithBackends, "checkpointWaitingSessions", {
        value: checkpointWaitingSessions,
        enumerable: false,
    });
    Object.defineProperty(hooksWithBackends, "drainForOpening", {
        value: drainForOpening,
        enumerable: false,
    });
    return hooksWithBackends;
}

export async function createEidnaraHookAsync(
    deps: EidnaraDeps,
): Promise<ReturnType<typeof createEidnaraHook>> {
    return createEidnaraHook(deps);
}
