/**
 * Pi loads this extension once per session from `pi.extensions`.
 *
 * Session state lives in the Rust daemon; this entry reaches it through `HostModuleTransport`.
 * The extension retains per-session state in process memory: UI state, the task-list snapshot, the system prompt hash, and until the runtime shuts down the typed-input state (the waiting events, and at most 1,024 paired texts and 1,024 unwritten records a session).
 *
 * Here `loadPiConfig()` reads project config from `.eidnara/eidnara.jsonc` at the checkout's root, and user config from `~/.config/eidnara/eidnara.jsonc`.
 * `loadPiConfig()` uses schema defaults when neither config file exists.
 */

import { closeSync, existsSync, fstatSync, openSync, readSync, rmSync, statSync } from "node:fs";
import { resolve } from "node:path";
import { getCurrentSystemPrompt } from "@earendil-works/pi-ai";
import type {
    BuildSystemPromptOptions,
    ExtensionAPI,
    ExtensionContext,
    SessionBeforeCompactEvent,
    SessionEntry,
    SessionMessageEntry,
    UsageRecord,
} from "@earendil-works/pi-coding-agent";
import {
    contextResearcherOffText,
    isCompactionEnabled,
    isReduceOffered,
} from "@eidnara/opencode/config/agent-disable";
import { resolveEidnaraUserConfigPath } from "@eidnara/opencode/config/config-paths";
import {
    type ConfigAdmission,
    compactionOffText,
    foldAuthorityOf,
    unresolvedConfigurationWarning,
} from "@eidnara/opencode/config/fold-authority";
import { logConfiguration } from "@eidnara/opencode/config/log-configuration";
import {
    type ContextResearcherConfig,
    type EidnaraConfig,
    RefusedConfigError,
    shownFilePath,
    shownPlainText,
} from "@eidnara/opencode/config/schema/eidnara";
import {
    resolveProjectIdentityForSession,
    resolveProjectRootDirectory,
} from "@eidnara/opencode/features/context/project-identity";
import { endsInMemory } from "@eidnara/opencode/hooks/context/history-blocks";
import {
    closeKernelSession,
    disconnectKernelTransports,
} from "@eidnara/opencode/hooks/context/kernel-transport";
import {
    CONNECTION_BACKOFF_CODE,
    configureManagedDemandStart,
    configurePrincipal,
    createHostModuleClient,
    createLazyManagedDemandStart,
    type HostModuleClient,
    runnerLeftOut,
    withheldRunner,
} from "@eidnara/opencode/hooks/context/module-transport";
import { isBehindUpdate, isCaptureNotUp } from "@eidnara/opencode/hooks/context/not-up";
import {
    isInVain,
    isSummaryRunAlive,
    SUMMARY_WAIT_NOTICES,
} from "@eidnara/opencode/hooks/context/request-ahead";
import { normalizeTodoStateJson } from "@eidnara/opencode/hooks/context/todo-view";
import { readOwnDataProperty } from "@eidnara/opencode/hooks/context/transform-capture";
import {
    ANSWERS_AGAIN_NOTICE,
    BARE_NOTICE,
    NO_ANSWER_NOTICE,
    NOT_UP_NOTICE,
    overLimitNotice,
    refusedNotice,
    UP_AGAIN_NOTICE,
} from "@eidnara/opencode/hooks/context/transform-session-client";
import {
    activeReviewer,
    namedForDaemon,
    namesInUserFile,
    userFileMark,
} from "@eidnara/opencode/shared/asked-models";
import { BoundedSessionMap } from "@eidnara/opencode/shared/bounded-session-map";
import { newNameText } from "@eidnara/opencode/shared/changed-name";
import { createCommandLifetimes } from "@eidnara/opencode/shared/command-lifetimes";
import {
    createRouteNotices,
    foldsNothing,
    unservedByAnswer,
} from "@eidnara/opencode/shared/credential-notice";
import { FLUSH_STATUS_TIMEOUT_MS } from "@eidnara/opencode/shared/flush-answer";
import { pluginFoldAuthority } from "@eidnara/opencode/shared/fold-authority-status";
import { setHarness } from "@eidnara/opencode/shared/harness";
import { piModelRefToCanonical } from "@eidnara/opencode/shared/harness-provider-map";
import { closeProcessHostClients } from "@eidnara/opencode/shared/host-client/owner";
import {
    createStartRefusalAnnouncer,
    newStoreTitle,
    SESSION_STATE_UNSUPPORTED_NOTICE,
    SESSION_UNRESOLVED_NOTICE,
    START_NOTICE_REMEDY,
} from "@eidnara/opencode/shared/host-lifecycle/start-notice";
import { errorFields } from "@eidnara/opencode/shared/log-facts";
import { log, logFact, sessionLog } from "@eidnara/opencode/shared/logger";
import {
    CAPTURE_MAX_AGE_MS,
    type CaptureMessage,
    captureOffCause,
    createMemoryCaptureCheckpoint,
    createMemoryCaptureDrain,
    foreignSessionNotice,
    givenUpNotice,
    givenUpToast,
    type MemoryCaptureDrain,
    type MemoryCaptureFlushResult,
    type MemoryCaptureScope,
    memoryAutoCaptureEnabled,
    memoryExtractionNotice,
    memoryExtractionStatus,
    memoryOffNotice,
    memoryToolLeftOut,
    NativeCaptureError,
    noteLossTold,
    noticeFailedExtraction,
    noticeUnreadText,
    type PiTyped,
    type PiTypedRecordData,
    piCaptureMessages,
    piMessageText,
    piTypedRecord,
    piTypedRecordData,
    piTypedWords,
    projectCaptureOffText,
    refusesForeignSession,
    rejectedRepeatNotice,
    storedMemoryOffNotice,
    TYPED_RECORD,
    tellingOfTheSwitch,
} from "@eidnara/opencode/shared/memory-capture";
import { beginsWithMemories } from "@eidnara/opencode/shared/memory-list";
import { sharedFolderNotice } from "@eidnara/opencode/shared/memory-project";
import {
    createReviewClassifierPump,
    type ReviewClassifierPump,
} from "@eidnara/opencode/shared/memory-review-classifier";
import type { UnservedAddresses } from "@eidnara/opencode/shared/moved-address";
import {
    createPromptSurfaceRuntime,
    promptSurfaceWireFields,
} from "@eidnara/opencode/shared/prompt-surface-runtime";
import {
    type AddressSource,
    piAddresses,
    watchAddresses,
} from "@eidnara/opencode/shared/provider-address";
import { readRegularFileBytesSync } from "@eidnara/opencode/shared/regular-file";
import { resolveFallbackChain } from "@eidnara/opencode/shared/resolve-fallbacks";
import {
    isChainRefused,
    KEEPS_FAILING_NOTICE,
    refusedModelNotices,
} from "@eidnara/opencode/shared/summarizer-failure";
import {
    summarizerOffNotice,
    tellSummarizerOff,
} from "@eidnara/opencode/shared/summarizer-off-notice";
import { noWindowNotice, windowUnderFloor } from "@eidnara/opencode/shared/window-geometry";
import { eidnaraMemoryActions } from "@eidnara/opencode/tools/eidnara-memory/types";
import { calledModels, listedForSession } from "./called-models";
import { handlePiCloneSessionStart } from "./clone-inheritance";
import { callDaemonSession, type DaemonSessionDeps } from "./commands/daemon-session-routes";
import { type PiContextResearcherConfig, registerCtxAugCommand } from "./commands/eidnara-aug";
import { registerCtxFlushCommand } from "./commands/eidnara-flush";
import { registerEidnaraForgetCommand } from "./commands/eidnara-forget";
import { registerEidnaraMemoryMarkCommand } from "./commands/eidnara-memory-mark";
import { registerCtxRecompCommand } from "./commands/eidnara-recomp";
import { registerCtxStatusCommand } from "./commands/eidnara-status";
import { registerCtxWrapupCommand } from "./commands/eidnara-wrapup";
import { registerCtxStatusEntryRenderer } from "./commands/pi-command-utils";
import { type LoadPiConfigResult, loadPiConfig, unreadProjectFileNotice } from "./config";
import { createPiKernelClientResolver, forgetPiSessionKernelTokens } from "./kernel-client-pi";
import { isVirtualModel, listedModels, piMemoryCaptureExecutor } from "./memory-capture-native";
import { piHasReviewClassifier, piReviewClassifierExecutor } from "./memory-review-classifier";
import { piNetworkEnvironment, piSettings } from "./network-environment";
import {
    goneNotice,
    noteGoneTold,
    noteOpened,
    toldFile,
    untoldGoneSessions,
} from "./opened-sessions";
import { resolvePiWindowGeometry } from "./pi-context-limit";
import { createPiRustToolBackends } from "./rust-tool-backends";
import { registerStatusLine, showPass } from "./status-line";
import { stripStreamedTags } from "./stream-tag-strip";
import { stripTagPrefixFromAssistantMessage } from "./strip-tag-prefix";
import { configurePiSubagentExtensions, EIDNARA_PI_SUBAGENT_ENV } from "./subagent-runner";
import { unbookedSummaries } from "./summary-usage";
import { clearPiSystemPromptSession, observePiSystemPrompt } from "./system-prompt";
import {
    giveBackTools,
    hostKeepsTool,
    isTodowriteTaken,
    keepsOwnTodowrite,
    markMemoryToolLeftOut,
    registerEidnaraTools,
} from "./tools";
import {
    parseTodos,
    registerTodoOverlay,
    registerTodoStateLifecycle,
    rememberTodowriteToolCallTodos,
    setTodoSnapshot,
} from "./tools/todo-view-pi";
import { PiBranchIndex, type PiBranchReader } from "./transform/pi-branch";
import { cacheWarmedAt, piPassFields, projectRelativeDirectory } from "./transform/pi-pass-inputs";
import {
    createPiTransform,
    type MissingTurns,
    missingTurnsNotice,
    type PiEviction,
} from "./transform/pi-transform";

const PREFIX = "[eidnara][pi]";
/**
 * The Pi `context` handler folds history through the daemon's window protocol and serves
 * `§N§` tags, so the compaction setting decides whether Eidnara owns compaction on Pi.
 */
export const PI_TRANSFORM_AVAILABLE: boolean = true;
const startRefusals = createStartRefusalAnnouncer(() => process.env, "pi");
const routeNotices = createRouteNotices(withheldRunner, runnerLeftOut);
let pendingStartNotices: { notice: string; saysNoDaemon: boolean }[] = [];
let startNoticeContext: ExtensionContext | undefined;
function showCurrentStartNotices(): void {
    if (startNoticeContext) showPendingStartNotices(startNoticeContext);
}

/**
 * The process's notice of a new store. Module instances share it across `/reload`: a start can end behind the instance that
 * made it, and no later start tells of that store. `null` once a UI has taken it.
 */
const PI_NEW_STORE = Symbol.for("eidnara.pi.new-store-notice");
const newStore = ((globalThis as Record<symbol, unknown>)[PI_NEW_STORE] ??= {}) as {
    notice?: string | null;
    /** Shows what waits to the session that is open. */
    show?: () => void;
};

startRefusals.listen((notice, logged, saysNoDaemon) => {
    log.warn(`[eidnara] ${logged}`);
    if (newStoreTitle(notice) === undefined) pendingStartNotices.push({ notice, saysNoDaemon });
    else if (newStore.notice === undefined) newStore.notice = notice;
});
const managedDemandStart = createLazyManagedDemandStart({
    declaringModuleUrl: import.meta.url,
    parentPackageName: "@eidnara/pi",
    startedEnvironment: piNetworkEnvironment,
    onRefusal: (...args) => {
        startRefusals.refused(...args);
        showCurrentStartNotices();
    },
    onStorageUnavailable: () => {
        startRefusals.storageUnavailable();
        showCurrentStartNotices();
    },
    onForeignDaemon: () => {
        startRefusals.foreignDaemon();
        showCurrentStartNotices();
    },
    onAbsentConnectionFile: (file) => {
        startRefusals.connectionFileAbsent(file);
        showCurrentStartNotices();
    },
    onNetworkNotice: (notice) => {
        startRefusals.network(notice);
        showCurrentStartNotices();
    },
    onNewStore: (directory) => {
        startRefusals.newStore(directory);
        newStore.show?.();
    },
});

/** Notices stay queued until a live UI accepts them. */
export function showPendingStartNotices(ctx: Pick<ExtensionContext, "ui" | "hasUI">): void {
    try {
        if (!ctx.hasUI) return;
        if (newStore.notice) {
            ctx.ui.notify(newStore.notice, "warning");
            newStore.notice = null;
        }
        for (let next = pendingStartNotices[0]; next; next = pendingStartNotices[0]) {
            ctx.ui.notify(next.notice, "warning");
            pendingStartNotices.shift();
        }
        const show = (notice: string): boolean => {
            ctx.ui.notify(notice, "warning");
            return true;
        };
        while (routeNotices.deliver(show));
    } catch (error) {
        // Pi throws on a context it has replaced. The notice waits for the next one, and the hook goes on.
        // Its message can hold the notice, and the notice a path.
        warn(`notice not shown: ${error instanceof Error ? error.name : typeof error}`);
    }
}

const PI_RELOAD_RETRY = "Run /reload after fixing the file.";
const PI_RESTART_RETRY = "Restart Pi after fixing the file to retry loading it.";
const PI_RERUN_RETRY = "Run the command again after fixing the file to retry loading it.";
const MAX_SHOWN_REFUSAL_CHARS = 512;

/**
 * The configuration notice stays in this run's `session_start` handler: `pendingStartNotices` has
 * module scope, and the configuration refusal belongs to the `pi` instance that registered the
 * handler. The handler calls `showPendingStartNotices` on each `session_start`, even after it has
 * reported the configuration refusal.
 */
function announceConfigRefusal(
    pi: ExtensionAPI,
    error: RefusedConfigError,
    firstFactoryRun: boolean,
): void {
    const refusal = configRefusal(error);
    log.error(`${PREFIX} ${refusal} ${PI_RELOAD_RETRY}`);
    let reported = false;
    pi.on("session_start", (_event, ctx) => {
        newStore.show = () => showPendingStartNotices(ctx);
        showPendingStartNotices(ctx);
        if (reported) return;
        if (ctx.hasUI) {
            reported = true;
            ctx.ui.notify(
                `${refusal} ${ctx.mode === "rpc" ? PI_RESTART_RETRY : PI_RELOAD_RETRY}`,
                "warning",
            );
        } else if (firstFactoryRun && (ctx.mode === "print" || ctx.mode === "json")) {
            // stdout carries print output and the JSON event stream.
            reported = true;
            console.error(`[eidnara] ${refusal} ${PI_RERUN_RETRY}`);
        }
    });
}

const configRefusal = (error: RefusedConfigError) => `Eidnara is off: ${error.message}`;

/** Module instances share the `globalThis` flag across `/reload`, so Pi shows the home-directory warning at most once per process. */
const PI_HOME_NOTICE_SHOWN = Symbol.for("eidnara.pi.home-notice-shown");

function notifyHomeDirectorySession(
    ctx: ExtensionContext,
    deps: { projectIdentity: string; config: EidnaraConfig },
    isDeclined: boolean,
): void {
    if (deps.projectIdentity || !deps.config.memory.enabled || isDeclined) return;
    const configPath = resolveEidnaraUserConfigPath();
    const file =
        configPath === undefined
            ? "$XDG_CONFIG_HOME/eidnara/eidnara.jsonc"
            : shownFilePath(configPath);
    const mode: ExtensionContext["mode"] | undefined = ctx.mode;
    ctx.ui.notify(
        "Eidnara has no project for this session, since its project root is your home directory. To give it one, set " +
            `"allow_home_project": true in ${file}, then ${mode === "tui" ? "run /reload" : "restart Pi"}. ` +
            "To end this notice, set it to false. Until then Pi skips its own turn checkpoint and memory " +
            "extraction here, and the eidnara_search, eidnara_memory and eidnara_note tools refuse to run. When " +
            "Eidnara compaction is on, its passes still reach the daemon.",
        "warning",
    );
    (globalThis as Record<symbol, unknown>)[PI_HOME_NOTICE_SHOWN] = true;
}

/** As the one above, for the notice that another extension has the task list's name. */
const PI_TODOWRITE_NOTICE_SHOWN = Symbol.for("eidnara.pi.todowrite-notice-shown");

/** Told once in a process, so that nobody looks for a list that is not there. The key ends it for good. */
function notifyTodowriteTaken(ctx: ExtensionContext): void {
    const shown = globalThis as Record<symbol, unknown>;
    if (!ctx.hasUI || shown[PI_TODOWRITE_NOTICE_SHOWN] === true) return;
    const configPath = resolveEidnaraUserConfigPath();
    const file =
        configPath === undefined
            ? "$XDG_CONFIG_HOME/eidnara/eidnara.jsonc"
            : shownFilePath(configPath);
    ctx.ui.notify(
        "Another extension has a tool named todowrite, so Eidnara adds no to-do list of its own. " +
            `To end this notice, set "todowrite": { "enabled": false } in ${file}.`,
        "warning",
    );
    shown[PI_TODOWRITE_NOTICE_SHOWN] = true;
}

/** As the ones above, for the notice of a list of transient tools that cannot be read. */
const PI_UNREAD_LIST_NOTICE_SHOWN = Symbol.for("eidnara.pi.unread-list-notice-shown");

/** The process's set of the warnings on a name that Pi has shown. `/reload` empties it, since a file can have been corrected ahead of it. */
const PI_NAME_WARNINGS_SHOWN = Symbol.for("eidnara.pi.name-warnings-shown");

/** As the ones above, for the notice that the user's file names another person than the session goes by. */
const PI_NEW_NAME_NOTICE_SHOWN = Symbol.for("eidnara.pi.new-name-notice-shown");

/** What a run is told once in a session of a file given beside piped input, while the list names a tool or cannot be read. */
const PIPED_FILE_KEPT =
    "`retention.transient_tools` does not reach a file that you give beside piped input: Eidnara keeps the whole file. To keep a file out from now on, list `read`, leave the file out of the command, and have the agent read it with that tool.";

const PI_FACTORY_SEEN = Symbol.for("eidnara.pi.factory-seen");

/**
 * `claimFirstFactoryRun` returns `true` once per process. Factory calls across sessions share the
 * same process-wide flag.
 */
function claimFirstFactoryRun(): boolean {
    const globals = globalThis as Record<symbol, unknown>;
    if (globals[PI_FACTORY_SEEN] === true) return false;
    globals[PI_FACTORY_SEEN] = true;
    return true;
}

// ---------------------------------------------------------------------------
//
// `@gotgenes/pi-subagents` creates child sessions in the parent process, so a process-global latch prevents duplicate initialization.
// `EIDNARA_PI_SUBAGENT=1` excludes spawned subagents but not in-process children, which inherit the parent environment.
//
// The latch uses `Symbol.for` on `globalThis` so duplicate module instances share it.
// Later initializations register no watchers, timers, or background scans.
// The parent's already-registered extension instance keeps serving its session.
//
// Pi clears the parent's latch on `session_shutdown` so `/reload` can initialize a new extension.
// Child `session_shutdown` events cannot invoke the parent's handlers.
// A no-op child registers no shutdown handler and cannot clear the parent's latch.
// ---------------------------------------------------------------------------
const PI_ACTIVE_LATCH = Symbol.for("eidnara.pi.active");

function isPiEidnaraActiveInProcess(): boolean {
    return (globalThis as Record<symbol, unknown>)[PI_ACTIVE_LATCH] === true;
}

function markPiEidnaraActive(): void {
    (globalThis as Record<symbol, unknown>)[PI_ACTIVE_LATCH] = true;
}

function clearPiEidnaraActive(): void {
    startNoticeContext = undefined;
    try {
        delete (globalThis as Record<symbol, unknown>)[PI_ACTIVE_LATCH];
    } catch {
        // Some runtimes disallow delete on globalThis; fall back to overwrite.
        (globalThis as Record<symbol, unknown>)[PI_ACTIVE_LATCH] = undefined;
    }
}

/**
 * Eidnara answers every compaction reason (manual, threshold, overflow) with the eviction of its
 * acknowledged rendered boundary when that boundary's end entry is on the branch. Without an
 * eviction it cancels, so no Pi LLM summary hides the boundary, unless `handBack` is set.
 * Compaction-off mode lets Pi's native compaction proceed. `handBack` is set for an overflow,
 * whose request the provider already refused, and, for a session with no Eidnara compaction, after
 * a pass that was declined or let grow past the limit: Pi's compaction is then that session's only
 * recovery. Of a cancelled `/compact` the hook asks the user where the session's requests are refused.
 */
export async function handlePiSessionBeforeCompact(args: {
    compactionOff: boolean;
    handBack?: boolean;
    eviction?: () => PiEviction | undefined;
}): Promise<{ cancel: true } | { compaction: PiEviction } | undefined> {
    if (args.compactionOff) {
        info("session_before_compact: native Pi compaction proceeds (compaction-off mode)");
        return;
    }
    const compaction = args.eviction?.();
    if (compaction) {
        info(`session_before_compact: evicting through ${compaction.firstKeptEntryId}`);
        return { compaction };
    }
    if (args.handBack) {
        info("session_before_compact: native Pi compaction proceeds after a declined pass");
        return;
    }
    info("session_before_compact: cancelling — no acknowledged boundary on the branch");
    return { cancel: true };
}

/** The session id of the route that is opened to ask whether the daemon can run Pi. No session of Pi's has such an id. */
const RUNNER_QUESTION = "eidnara-runner-question";

/** The entry that says which loss of turns the user has been told of. */
const MISSING_TURNS_TOLD = "eidnara-missing-turns";

/** What a `/compact` that Eidnara would cancel asks in a session whose requests it refuses. */
const OWN_COMPACTION_QUESTION =
    "Eidnara takes in nothing more of this session as it is, and Pi's own summary can end that. Once Eidnara can take the session in again, its own summaries of it are deleted. Your memories stay. Go on?";

/** How long the question waits. A client of Pi's RPC mode has an interface and can leave every question unanswered. */
const OWN_COMPACTION_QUESTION_MS = 120_000;

/**
 * What the user says to leaving this compaction to Pi: "Yes", "No", or nothing where nobody can be asked, and where the
 * question is left, runs out, ends with `event` or fails. Pi compacts by itself behind a hook that throws, so a question
 * that fails is one without an answer. A client of Pi's RPC mode can also answer with a text of its own, which the
 * hook takes for no answer.
 */
async function askWhetherLeftToPi(
    event: SessionBeforeCompactEvent,
    ctx: ExtensionContext,
): Promise<string | undefined> {
    try {
        if (!ctx.hasUI) return undefined;
        const until = { signal: event.signal, timeout: OWN_COMPACTION_QUESTION_MS };
        return await ctx.ui.select(OWN_COMPACTION_QUESTION, ["No", "Yes"], until);
    } catch (error) {
        warnFailed(undefined, "the question about Pi's own compaction failed:", error);
        return undefined;
    }
}

const COMPACT_INSTRUCTIONS_UNUSED_NOTICE =
    "Eidnara manages this session's context, so the instructions you gave /compact were not used.";

/**
 * Tells the user that the instructions given to `/compact` were not used: neither an eviction nor
 * a cancel reads them. A failure is logged and never thrown, since Pi drops the answer of a hook
 * that throws and compacts by itself.
 */
function notifyUnusedCompactInstructions(
    sessionId: string | undefined,
    ctx: Pick<ExtensionContext, "ui" | "hasUI">,
): void {
    info("the instructions given to /compact were not used");
    try {
        if (ctx.hasUI) ctx.ui.notify(COMPACT_INSTRUCTIONS_UNUSED_NOTICE, "warning");
    } catch (error) {
        warnFailed(sessionId, "unused /compact instructions notice not shown:", error);
    }
}

const COMPACT_CANCELLED_NOTICE =
    "Eidnara manages this session's context, so /compact was cancelled: there is nothing for it to compact now, and nothing was lost.";
const COMPACT_UNANSWERED_NOTICE =
    "Eidnara manages this session's context, so /compact was cancelled: its question got no answer, and nothing was lost.";

/** Once in a session that nothing compacts, from where Pi would have. */
const UNCOMPACTED_NOTICE =
    "Nothing compacts this session: Eidnara can make no summary in it (/eidnara-status says why), and Pi's Auto-compact is off. Type /compact now, while the conversation still fits the model. To have Pi compact by itself, turn Auto-compact on in /settings.";

/** {@link KEEPS_FAILING_NOTICE} where each model waits for the user: Pi's own compaction goes ahead there. */
const LEFT_TO_PI_NOTICE =
    "Eidnara got no summary of this session in its last eight tries. It tries again by itself. Until one succeeds Pi compacts by itself unless you turned that off in its own settings. /eidnara-status says why the last try failed and what helps.";

/** The room for an answer that Pi leaves free where no setting says otherwise: it compacts from there on. */
const PI_RESERVED_TOKENS = 16_384;

/** Whether the session has come to where Pi compacts by itself and its user has turned that off. */
function isLeftByPi(ctx: ExtensionContext): boolean {
    const { compaction } = piSettings(process.env, process.env.PI_CODING_AGENT_DIR);
    const { enabled, reserveTokens } = Object(compaction);
    // Ahead of the count, for which Pi goes through the whole session.
    if (enabled !== false) return false;
    const { tokens, contextWindow } = ctx.getContextUsage?.() ?? {};
    if (!tokens || !contextWindow) return false;
    const reserved = typeof reserveTokens === "number" ? reserveTokens : PI_RESERVED_TOKENS;
    return tokens > contextWindow - reserved;
}

/** How an answer ends by itself, and the one end that is the user's own. */
const ANSWERS: ReadonlySet<string> = new Set(["stop", "toolUse", "aborted"]);

export function canonicalPiModelKey(provider: string, model: string): string {
    return piModelRefToCanonical(`${provider}/${model}`);
}

type TodoOverlayUpdater = { update: (sessionId?: string) => void };

type CompatiblePiTodoCapture = {
    todos: Exclude<ReturnType<typeof parseTodos>, null>;
};

function getCompatiblePiTodoCapture(todos: unknown): CompatiblePiTodoCapture | null {
    if (!Array.isArray(todos)) return null;
    if (normalizeTodoStateJson(todos) === null) return null;
    const parsed = parseTodos(todos);
    if (parsed === null) return null;
    return { todos: parsed };
}

function applyCompatiblePiTodoCapture(args: {
    sessionId: string;
    todowriteEnabled: boolean;
    todoOverlay?: TodoOverlayUpdater;
    toolCallId?: string;
    capture: CompatiblePiTodoCapture;
}): void {
    rememberTodowriteToolCallTodos(args.toolCallId, args.capture.todos);
    if (args.todowriteEnabled) {
        setTodoSnapshot(args.sessionId, args.capture.todos);
        args.todoOverlay?.update(args.sessionId);
    }
}

/**
 * Capture `todowrite` payloads only when they match Eidnara's task-list enum contract.
 * Third-party Pi extensions can reuse the `todowrite` tool name.
 * Incompatible `todowrite` payloads must not update the transcript render cache.
 */
export function capturePiTodowriteArgsIfCompatible(args: {
    sessionId: string;
    todos: unknown;
    todowriteEnabled: boolean;
    todoOverlay?: TodoOverlayUpdater;
    toolCallId?: string;
}): boolean {
    const capture = getCompatiblePiTodoCapture(args.todos);
    if (capture === null) return false;
    applyCompatiblePiTodoCapture({ ...args, capture });
    return true;
}

/**
 * Capture only the first compatible `todowrite` call from an assistant `message_end` payload.
 * Accepting compatible payloads preserves interoperation with third-party tools that share the `todowrite` name.
 */
export function capturePiTodowriteMessageIfCompatible(args: {
    sessionId: string;
    message: unknown;
    todowriteEnabled: boolean;
    todoOverlay?: TodoOverlayUpdater;
}): boolean {
    const msg = args.message as { role?: unknown; content?: unknown } | undefined;
    if (msg?.role !== "assistant" || !Array.isArray(msg.content)) {
        return false;
    }

    for (const block of msg.content) {
        if (!block || typeof block !== "object") continue;
        const b = block as {
            type?: unknown;
            name?: unknown;
            arguments?: unknown;
        };
        if (b.type !== "toolCall") continue;
        if (typeof b.name !== "string") continue;
        if (b.name !== "todowrite") continue;
        const capture = getCompatiblePiTodoCapture(
            (b.arguments as { todos?: unknown } | null | undefined)?.todos,
        );
        if (capture === null) continue;
        applyCompatiblePiTodoCapture({ ...args, capture });
        return true;
    }

    return false;
}

function info(message: string): void {
    log(`${PREFIX} ${message}`);
}

function warn(message: string): void {
    log(`${PREFIX} WARN ${message}`);
}

/**
 * Logs what failed for `sessionId`, which is `undefined` where it could not be read. A public report on one session
 * takes the class of an error by that name, and leaves an error without one out.
 */
function warnFailed(sessionId: string | undefined, message: string, error: unknown): void {
    if (sessionId === undefined) log(`${PREFIX} WARN ${message}`, error);
    else sessionLog.info(sessionId, `WARN ${message}`, error);
}

// Deduplicate config summaries and warnings by resolved directory when `args.dedupe` is true.
const loggedPiConfigDirs = new Set<string>();

let activeMemoryCaptureDrains: () => Iterable<MemoryCaptureDrain> = () => [];

function logPiConfigLoad(args: {
    dir: string;
    loadedFromPaths: string[];
    warnings: string[];
    dedupe?: boolean;
}): void {
    const key = resolve(args.dir);
    if (args.dedupe && loggedPiConfigDirs.has(key)) return;
    if (args.dedupe) {
        loggedPiConfigDirs.add(key);
    }
    if (args.loadedFromPaths.length > 0) {
        info(`config loaded from: ${args.loadedFromPaths.join(", ")}`);
    } else {
        info("config: no eidnara.jsonc found, using schema defaults");
    }
    for (const warning of args.warnings) {
        warn(`config: ${warning}`);
    }
}

/** How long the end of a session waits for the daemon, all of its steps together. Pi's prompt is gone for that time. */
const endWait = { forMs: 3_000 };
/** What that wait has more while the daemon's first start under its data root still copies its files. */
const FIRST_START_END_MS = 3_000;
/** The same at a quit of Pi's terminal. Pi ends its process five seconds after its terminal is lost, and calls that a quit too. */
const FIRST_START_TERMINAL_END_MS = 1_000;
/** A quit in the middle of an answer has Pi stop the run first, and the session ends right behind the run's last wait. */
const STOP_TO_END_MS = 250;

export const __test = {
    logPiConfigLoad,
    endWait,
    resetLoggedPiConfigDirs(): void {
        loggedPiConfigDirs.clear();
    },
    isPiEidnaraActiveInProcess,
    markPiEidnaraActive,
    clearPiEidnaraActive,
    resetFirstFactoryRun(): void {
        delete (globalThis as Record<symbol, unknown>)[PI_FACTORY_SEEN];
    },
    resetHomeDirectoryNotice(): void {
        delete (globalThis as Record<symbol, unknown>)[PI_HOME_NOTICE_SHOWN];
    },
    resetUnreadListNotice(): void {
        delete (globalThis as Record<symbol, unknown>)[PI_UNREAD_LIST_NOTICE_SHOWN];
    },
    raiseStartRefusal(reason: string, remediation: string | null): void {
        startRefusals.refused(reason, remediation);
    },
    /** Settles every memory capture drain of the registered runtime. */
    async settleMemoryCapture(): Promise<void> {
        for (const drain of activeMemoryCaptureDrains()) await drain.settle();
    },
};

setHarness("pi");

// ---------------------------------------------------------------------------
// Config-driven resolvers
//
// Each resolver returns `undefined` when its feature is disabled, allowing registration helpers to short-circuit.
// ---------------------------------------------------------------------------

export function resolveContextResearcherFromConfig(
    config: EidnaraConfig,
): PiContextResearcherConfig | undefined {
    const context_researcher = config.context_researcher as ContextResearcherConfig | undefined;
    if (!context_researcher || context_researcher.disable === true) return undefined;
    const model = context_researcher.model?.trim();
    if (!model || model.length === 0) return undefined;
    return {
        model,
        systemPrompt: context_researcher.system_prompt,
        timeoutMs: context_researcher.timeout_ms,
        thinking_level: context_researcher.thinking_level,
        fallbackModels: resolveFallbackChain(context_researcher.fallback_models),
        language: config.language,
        allowHomeProject: config.allow_home_project,
    };
}

export default async function (pi: ExtensionAPI): Promise<void> {
    const firstFactoryRun = claimFirstFactoryRun();
    if (process.env[EIDNARA_PI_SUBAGENT_ENV] === "1") {
        log(
            `${PREFIX} subagent child detected (${EIDNARA_PI_SUBAGENT_ENV}=1); skipping full extension registration`,
        );
        return;
    }
    // `@gotgenes/pi-subagents` runs child agent sessions in the parent process.
    // Child sessions inherit the parent's environment and re-run this factory, so the spawned-child guard does not run.
    // The process-global latch records that the full Eidnara runtime is active in this process.
    // A second initialization starts no watchers, timers, or background scans.
    // Disposal and `/reload` re-arm the latch for a later registration.
    if (isPiEidnaraActiveInProcess()) {
        log(
            `${PREFIX} in-process re-init detected (Eidnara already active in this process); skipping full extension registration`,
        );
        return;
    }
    configureManagedDemandStart(managedDemandStart);
    markPiEidnaraActive();

    // Only a registered runtime installs the `session_shutdown` handler that clears the latch.
    // A disabled or failed startup therefore clears it here, or `/reload` could never initialize a later enabled configuration.
    let registered = false;
    try {
        registered = await startPiEidnaraRuntime(pi, firstFactoryRun);
    } finally {
        if (!registered) clearPiEidnaraActive();
    }
}

/** As `PI_HOME_NOTICE_SHOWN`, for the notice that a session has its tools again. */
const PI_TOOLS_BACK_NOTICE_SHOWN = Symbol.for("eidnara.pi.tools-back-notice-shown");
/** The same for `eidnara_memory` behind an opening with memory off. */
const PI_MEMORY_TOOL_BACK_NOTICE_SHOWN = Symbol.for("eidnara.pi.memory-tool-back-notice-shown");

/** Returns `true` once every hook, tool, and command is registered; `false` when configuration disables the runtime. */
async function startPiEidnaraRuntime(pi: ExtensionAPI, firstFactoryRun: boolean): Promise<boolean> {
    // The boot project affects only initial config loading and logging.
    // Identity and path resolution use `ctx.cwd` for each hook and command, so cwd switches follow the active project without reloading config.
    // Project config lives at `<root>/.eidnara/`, so a nested start directory resolves to the checkout root the daemon routes also bind.
    const projectDir = resolveProjectRootDirectory(process.cwd());
    // Invalid config fields use defaults per key.
    //
    // `warn()` surfaces invalid-config warnings to users.
    const userFile = userFileMark();
    let loaded: LoadPiConfigResult;
    try {
        loaded = loadPiConfig({ cwd: projectDir });
    } catch (error) {
        if (!(error instanceof RefusedConfigError)) throw error;
        announceConfigRefusal(pi, error, firstFactoryRun);
        return false;
    }
    const { config, warnings, loadedFromPaths, registrationPromptSurface } = loaded;
    configurePrincipal(loaded.person);
    const promptSurfaceRuntime = createPromptSurfaceRuntime({
        warn: (message) => warn(`config: ${message}`),
    });
    const projectIdentity =
        resolveProjectIdentityForSession(projectDir, config.allow_home_project) ?? "";
    info(`loaded | harness=pi | project=${projectIdentity} | dir=${projectDir}`);
    // Pi registers tools once per process, so compaction registration does not follow later /cd config changes.
    const compactionRequested = isCompactionEnabled(config);
    const compactionOff = !PI_TRANSFORM_AVAILABLE || !compactionRequested;
    const reduceOff = !PI_TRANSFORM_AVAILABLE || !isReduceOffered(config);
    // Pi configures child-runner extensions once at boot because the allowlist is user-tier only.
    // The returned merged config strips project-level subagent extension settings.
    configurePiSubagentExtensions(config.pi?.subagent_extensions);
    logPiConfigLoad({
        dir: projectDir,
        loadedFromPaths,
        warnings,
        dedupe: true,
    });
    logConfiguration(loaded, warnings.length);

    if (!config.enabled) {
        info("plugin DISABLED via config (enabled: false) — skipping registration");
        return false;
    }

    // Ahead of every other handler, so that no route opens before Pi's models are known.
    let session: ExtensionContext | undefined;
    pi.on("session_start", (_event, ctx) => {
        session = ctx;
    });
    const environment = piNetworkEnvironment();
    const named = namedForDaemon(config, userFile);
    const addresses: AddressSource = {
        current: () => session && piAddresses(calledModels(session), environment, named()),
        listed: () => listedForSession(session),
        names: namesInUserFile,
        environment,
    };
    let unserved: (() => UnservedAddresses) | undefined;
    let isUnfolded = false;
    // The connection file is user-tier configuration, so one daemon client serves every project in this process.
    const moduleClient: HostModuleClient = createHostModuleClient(
        config.host?.connection_file,
        (answer, daemonId, moved) => {
            unserved = unservedByAnswer(config, answer, moved, named);
            // Without the addresses the daemon calls no model for the session.
            isUnfolded = moved === undefined || foldsNothing(config, answer);
            const notice = routeNotices.answered(config, answer, daemonId, moved);
            if (notice !== undefined) log.warn(`[eidnara] ${notice}`);
            // A daemon serves this process, so what waits and says that it gets none is over.
            pendingStartNotices = pendingStartNotices.filter(({ saysNoDaemon }) => !saysNoDaemon);
            showCurrentStartNotices();
        },
        addresses,
    );
    const rustToolBackends = createPiRustToolBackends(moduleClient);
    // Each command routes on its own `ctx.cwd`, so the deps carry no project root.
    const daemonSessionDeps: DaemonSessionDeps = {
        moduleClient,
        compactionOff: compactionOffText(foldAuthorityOf(loaded)),
        foldAuthority: pluginFoldAuthority(projectDir, loaded, () => {}),
        unservedAddresses: () => unserved?.(),
        isNamedDaemon: config.host?.connection_file !== undefined,
        foldsNothing: () => isUnfolded,
    };

    type ResolvedPiProjectDeps = {
        projectDir: string;
        projectIdentity: string;
        config: LoadPiConfigResult["config"];
        admission: ConfigAdmission;
        unreadTransientTools: LoadPiConfigResult["unreadTransientTools"];
        nameWarnings: string[];
        withholdsResults: boolean;
        context_researcherConfig: PiContextResearcherConfig | undefined;
    };

    // Pi resolves runtime dependencies per cwd because /cd and multi-root sessions can switch projects while registrations remain process-wide.
    // The memoized project-dependency accessor resolves project-sensitive configuration for the active cwd.
    const projectDepsByDir = new Map<string, ResolvedPiProjectDeps>();

    // One resolver serves every memory surface; it reads the configuration of the
    // project root it is asked about, so a `/cd` into another project dials with
    // that project's settings.
    const lifetime = new AbortController();
    const unwatch = watchAddresses(projectDir, addresses);
    lifetime.signal.addEventListener("abort", unwatch, { once: true });
    const kernelClient = createPiKernelClientResolver(
        (projectRoot) => resolveProjectDepsForDir(projectRoot).config,
        lifetime.signal,
    );

    function buildProjectDeps(
        dir: string,
        identity: string,
        {
            config: cfg,
            admission,
            unreadTransientTools,
            nameWarnings,
            withholdsResults,
        }: LoadPiConfigResult,
    ): ResolvedPiProjectDeps {
        return {
            projectDir: dir,
            projectIdentity: identity,
            config: cfg,
            admission,
            unreadTransientTools,
            nameWarnings,
            withholdsResults,
            context_researcherConfig: resolveContextResearcherFromConfig(cfg),
        };
    }

    // Keyed by the checkout root, so every nested cwd in one project shares one config load and one cache entry.
    function resolveProjectDepsForDir(rawDir: string): ResolvedPiProjectDeps {
        const dir = resolveProjectRootDirectory(rawDir);
        const cached = projectDepsByDir.get(dir);
        if (cached) return cached;
        const switchedLoad = loadPiConfig({ cwd: dir, unreadAtStart: loaded.unreadUserFile });
        // The routes keep the name of the start, so a load that reads another one says nothing of the name in force.
        if (switchedLoad.person?.name !== loaded.person?.name)
            switchedLoad.warnings.splice(0, switchedLoad.nameWarnings.splice(0).length);
        logPiConfigLoad({
            dir,
            loadedFromPaths: switchedLoad.loadedFromPaths,
            warnings: switchedLoad.warnings,
            dedupe: true,
        });
        logConfiguration(switchedLoad, switchedLoad.warnings.length);
        const switchedConfig = switchedLoad.config;
        const switchedIdentity =
            resolveProjectIdentityForSession(dir, switchedConfig.allow_home_project) ?? "";
        const built = buildProjectDeps(dir, switchedIdentity, switchedLoad);
        projectDepsByDir.set(dir, built);
        return built;
    }

    function resolveCurrentProjectDeps(ctx: { cwd: string }): ResolvedPiProjectDeps {
        return resolveProjectDepsForDir(ctx.cwd);
    }

    /** The project of `ctx`, or what the start says of a root whose file it refuses, for a status that names the state. */
    function resolveProjectDepsOrRefusal(ctx: { cwd: string }): ResolvedPiProjectDeps | string {
        try {
            return resolveCurrentProjectDeps(ctx);
        } catch (error) {
            if (error instanceof RefusedConfigError) return configRefusal(error);
            throw error;
        }
    }

    /**
     * Whether Eidnara folds in the project of `ctx`. Where its file is refused Eidnara is off, and the footer says why;
     * Pi would write a hook that throws there into the chat at each turn.
     */
    function foldsIn(ctx: { cwd: string }): boolean {
        const deps = resolveProjectDepsOrRefusal(ctx);
        return typeof deps !== "string" && isCompactionEnabled(deps.config);
    }

    const bootProjectDeps = buildProjectDeps(projectDir, projectIdentity, loaded);
    projectDepsByDir.set(projectDir, bootProjectDeps);
    const todowriteEnabled = bootProjectDeps.config.todowrite.enabled !== false;
    const todowriteOverlayEnabled =
        todowriteEnabled && bootProjectDeps.config.todowrite.overlay !== false;

    const memoryLeftOut = memoryToolLeftOut(config);
    if (memoryLeftOut) info(memoryLeftOut);
    // Pi registers tools and slash commands once per process.
    registerEidnaraTools(pi, {
        kernelClient,
        rustToolBackends,
        // By the user's own file, which holds for each project that /cd can go to.
        memoryToolEnabled: !memoryLeftOut,
        resolveProjectIdentity: (ctx) => resolveCurrentProjectDeps(ctx).projectIdentity,
        sessionScopedToolsDisabled: false,
        isLoading: true,
        todowriteEnabled,
        todowriteCommandEnabled: true,
        compactionOff: reduceOff,
        editsAlone: daemonSessionDeps.foldAuthority?.editsAlone,
        foldsIn: (projectRoot) =>
            PI_TRANSFORM_AVAILABLE &&
            isCompactionEnabled(resolveProjectDepsForDir(projectRoot).config),
        promptSurface: registrationPromptSurface,
        withholdsResults: (projectRoot) => resolveProjectDepsForDir(projectRoot).withholdsResults,
        promptSurfaceRuntime,
        memoryActions: eidnaraMemoryActions(bootProjectDeps.config),
        // The client of the same call has put the entry there, so no root is resolved and no file read behind its commit.
        captureOff: (projectRoot) => {
            const deps = projectDepsByDir.get(projectRoot);
            return deps && captureOffCause(deps.config);
        },
        namesPerson: loaded.person !== undefined,
    });
    const always = `eidnara_search,${memoryLeftOut ? "" : " eidnara_memory,"} eidnara_note`;
    info(
        reduceOff
            ? todowriteEnabled
                ? `registered tools: ${always}, todowrite; registered /todos (eidnara_reduce unavailable in compaction-off mode)`
                : `registered tools: ${always} (eidnara_reduce unavailable in compaction-off mode; todowrite disabled)`
            : todowriteEnabled
              ? `registered tools: ${always}, todowrite, eidnara_reduce; registered /todos`
              : `registered tools: ${always}, eidnara_reduce (todowrite disabled)`,
    );

    // Behind the handler that registers todowrite, by which the name is Eidnara's or taken. A step in the tree restores the
    // tools of its point, which can lie where the session had lost them. Pi's terminal draws the chat anew behind such a
    // step, and a notice of it would be gone.
    const giveBack = (event: { type: string }, ctx: ExtensionContext, isLeftOut = false): void => {
        const isStart = event.type === "session_start";
        try {
            const back = isLeftOut ? "leftOut" : "lost";
            const names = giveBackTools(pi, ctx, back, { isStart, compactionOff: reduceOff }).join(
                ", ",
            );
            if (names === "") return;
            const [cause, notice, mark] = isLeftOut
                ? [
                      "left out at an opening with memory off",
                      "This session was opened once with memory off in your own settings file and was not offered eidnara_memory. It is on again.",
                      PI_MEMORY_TOOL_BACK_NOTICE_SHOWN,
                  ]
                : [
                      "they were off in this session",
                      `Eidnara's tools were off in this session and are on again: ${names}. To keep one off, open the session with \`--tools -<name>\` each time.`,
                      PI_TOOLS_BACK_NOTICE_SHOWN,
                  ];
            info(`gave back tools: ${names} (${cause})`);
            const shown = globalThis as Record<symbol, unknown>;
            const isRedrawn = !isStart && ctx.mode === "tui";
            if (isRedrawn || !ctx.hasUI || shown[mark]) return;
            ctx.ui.notify(notice, "warning");
            shown[mark] = true;
        } catch (error) {
            warnFailed(readableSessionId(ctx), "tools not given back, or not said:", error);
        }
    };
    pi.on("session_start", giveBack);
    pi.on("session_tree", giveBack);
    pi.on("session_start", (event, ctx) => giveBack(event, ctx, true));
    pi.on("session_tree", (event, ctx) => giveBack(event, ctx, true));

    pi.on("session_start", async (event, ctx) => {
        await handlePiCloneSessionStart(event, ctx, {});
    });

    if (todowriteEnabled) {
        registerTodoStateLifecycle(pi, (sessionId, todos) =>
            capturePiTodowriteArgsIfCompatible({ sessionId, todos, todowriteEnabled }),
        );
        // Behind the handler of the tools, which has asked for the name by then.
        pi.on("session_start", (_event, ctx) => {
            if (!isTodowriteTaken(pi)) return;
            info("todowrite is a tool of another extension, so Eidnara adds none");
            try {
                notifyTodowriteTaken(ctx);
            } catch (error) {
                warnFailed(readableSessionId(ctx), "todowrite notice not shown:", error);
            }
        });
    }
    const todoOverlay = todowriteOverlayEnabled ? registerTodoOverlay(pi) : undefined;
    info(
        todowriteOverlayEnabled
            ? "registered todowrite overlay"
            : "registered todowrite overlay: DISABLED (todowrite.enabled=false or todowrite.overlay=false)",
    );

    /**
     * What counts as typed, read from Pi's `input` event or, for the text the product's own
     * `/eidnara-aug` sends, from the prompt the command was given: Pi fires the event with the
     * submitted text and its source before it expands a skill or a prompt template into the message
     * it stores. The sources `interactive` and `rpc` type where the session has an interface
     * (`hasUI`), as does a text `/eidnara-aug` sends; no other `extension` text does. An event older
     * than a settling run goes where Pi's queue is empty; `MAX_WAITING_INPUTS` wait, oldest dropped.
     * The state lives until the session's runtime shuts down, so a switch that another extension
     * cancels, or whose run ends after it, keeps its events.
     */
    interface TypingEvent {
        /** The line as Pi gave it, which the pairing compares. */
        text: string;
        /** What of it is offered where `typed`: {@link piTypedWords}. */
        words: string | null;
        /**
         * The prompt given to `/eidnara-aug`, which sent `text`, and when it was typed: offered in the
         * event's place where `typed`, and of that time in the place of the event's.
         */
        given?: { prompt: string; at: number };
        typed: boolean;
        at: number;
        /** Its place among the session's events, which a step of the wall clock cannot reorder. */
        seq: number;
        /**
         * A candidate of an entry that no rule could pair, which is offered nothing: it pairs by
         * equal text alone. An entry offered nothing by the event it takes marks none.
         */
        marked?: boolean;
        /**
         * On an event an entry took by its text, the `seq` behind the newest candidate that entry
         * had: an event from there on was no candidate of the entry, so it is not the event the
         * entry left behind. Unset on an event taken by age.
         */
        takenSeq?: number;
    }
    interface SessionTyping {
        waiting: TypingEvent[];
        /** The last entry the pairing read; none until the first read of a session begun empty. */
        readLeaf?: string;
        /** The `seq` the next event takes. */
        nextSeq: number;
        /** The `seq` of the first event after the current run's start; earlier ones go when it settles. */
        runStartSeq?: number;
        /** What each user entry offers; the oldest pairings drop first. */
        paired: BoundedSessionMap<PiTyped>;
        /** Records not yet written, one write having failed; tried again at the next pairing. */
        unwritten: PiTypedRecordData[];
        /**
         * What `/eidnara-aug` is sending: Pi's `extension` event of `text` has a typing source, and
         * the adapter keeps `given` beside it.
         */
        own: { text: string; given: { prompt: string; at: number } }[];
        /**
         * The events `waiting` dropped for its length since the mark was set: the earliest time
         * among them, which floors a read of the branch whose cursor it no longer holds, and the
         * `seq` of the newest, never moved back. While it stands an entry that takes no event by
         * its text is offered nothing, neither paired by age nor left unpaired: it may be one whose
         * event the bound dropped, and its stored text a template's body. A settle clears it where
         * Pi's queue is empty and the settling run started after the newest.
         */
        lost?: { at: number; seq: number };
        /**
         * How many entries that no rule could pair were offered nothing among the marked events
         * since they last went; the marked go once it reaches their number. A settle or the bound
         * that drops a marked event counts one entry fewer, never below none, so a drop by age or
         * by the bound lets no other marked event go. A pairing that takes a marked event by its
         * text keeps the count. An entry offered nothing because no rule tells its event counts
         * where it has a candidate, whether or not its own event is among them; one with no
         * candidate counts nothing, and so do one that takes an event of no typing source and one
         * whose candidates each came behind those of every taker of a kept event of its text. The
         * count's known limit: an entry that counts and owns none of the marked events can let the
         * event of a template still in its handlers go, and that template, where a later read
         * finds its entry, is then offered its body, or what a lone event that waits offers.
         */
        silenced: number;
        /**
         * The events an entry took by its text beside another candidate, under the loss mark,
         * whose dropped event counts as one, or with no candidate of its own, inside the later of
         * its two times: the taker may hold the event of a later entry that
         * stores the same text. A settle drops them as it drops the waiting. An event taken by age
         * is kept with them, with no `takenSeq`: the taker may be an entry no input preceded, and
         * the event that of a later entry. `MAX_WAITING_INPUTS` of each of the two kinds are kept,
         * and past it the oldest of the kind goes.
         */
        spent: TypingEvent[];
    }
    const MAX_WAITING_INPUTS = 64;
    const MAX_OWN_SENDS = 8;
    const MAX_PAIRED_ENTRIES = 1024;
    /**
     * How far Pi's stamp can lie behind the input and still stand for it. What is sent that short
     * ahead of capture coming on can be read.
     */
    const LATE_STAMP_MS = 1_000;
    const typingBySession = new Map<string, SessionTyping>();
    /**
     * The early offers of `context` still in flight, by session: a run's end that Pi waits for, a
     * switch and the shutdown await them before they read the branch or close the session's routes,
     * and any other run's end before it sends.
     */
    const typedOffers = new Map<string, Promise<void>>();
    function typingOf(sessionId: string, reader: PiBranchReader): SessionTyping {
        let typing = typingBySession.get(sessionId);
        if (!typing) {
            // The pairing reads the entries appended after the leaf this first use found.
            typing = {
                waiting: [],
                paired: new BoundedSessionMap(MAX_PAIRED_ENTRIES),
                unwritten: [],
                own: [],
                silenced: 0,
                spent: [],
                nextSeq: 0,
                readLeaf: reader.getLeafId() ?? undefined,
            };
            typingBySession.set(sessionId, typing);
        }
        return typing;
    }
    /** Drops the waiting events `drops` names; each marked one counts one entry fewer. */
    function dropWaiting(typing: SessionTyping, drops: (input: TypingEvent) => boolean): void {
        const kept = typing.waiting.filter((input) => !drops(input));
        const marked = (events: TypingEvent[]) => events.filter((input) => input.marked).length;
        typing.silenced = Math.max(0, typing.silenced - marked(typing.waiting) + marked(kept));
        typing.waiting = kept;
    }
    /**
     * Aborts as the session ends, ahead of all that its end waits for. It ends the researcher's call of `/eidnara-aug`,
     * and the call of a turn's checkpoint, which holds the lane that the last checkpoint needs.
     */
    const turnsOver = new AbortController();
    registerCtxAugCommand(
        pi,
        (ctx) => resolveCurrentProjectDeps(ctx).context_researcherConfig,
        (ctx) => contextResearcherOffText(resolveCurrentProjectDeps(ctx).config),
        (text, given, ctx) => {
            const sessionId = sessionIdFromContext(ctx);
            if (!sessionId) return;
            const own = typingOf(sessionId, ctx.sessionManager).own;
            own.push({ text, given });
            if (own.length > MAX_OWN_SENDS) own.shift();
        },
        turnsOver.signal,
    );
    info(
        bootProjectDeps.context_researcherConfig
            ? `registered /eidnara-aug (context_researcher model=${bootProjectDeps.context_researcherConfig.model})`
            : "registered /eidnara-aug (context_researcher disabled — set context_researcher.disable=false and context_researcher.model in config)",
    );

    const statusEntryRendererAvailable = registerCtxStatusEntryRenderer(pi);
    info(
        statusEntryRendererAvailable
            ? "registered model-invisible eidnara-status entry renderer"
            : "eidnara-status entry renderer unavailable; using visible-message fallback",
    );

    registerCtxStatusCommand(pi, {
        ...daemonSessionDeps,
        kernelClient,
        resolveProjectSettings: (ctx) => {
            const deps = resolveProjectDepsOrRefusal(ctx);
            if (typeof deps === "string") return deps;
            const { projectIdentity: identity, config: cfg, admission } = deps;
            return {
                projectIdentity: identity,
                protectedTags: cfg.protected_tags,
                executeThresholdPercentage: cfg.execute_threshold_percentage,
                historyBudgetPercentage: cfg.history_budget_percentage,
                executeThresholdTokens: cfg.execute_threshold_tokens,
                memoryOff: memoryOffNotice(cfg),
                storedMemoryOff: storedMemoryOffNotice(cfg),
                // Nothing said outside of a project is taken, whatever a file says.
                projectCaptureOff: identity ? projectCaptureOffText(cfg) : undefined,
                storedProjectCaptureOff: identity ? projectCaptureOffText(cfg, true) : undefined,
                standingNotice: refusedNotices.get(readableSessionId(ctx) ?? ""),
                memoryNotice: memoryExtractionNotice(cfg, admission),
                unreadFileNotice: [
                    unreadProjectFileNotice(ctx.cwd),
                    deps.unreadTransientTools?.stored,
                ]
                    .filter((text) => text !== undefined)
                    .join("\n"),
                beginsWithMemories: beginsWithMemories(cfg),
                offersCapture: Boolean(identity) && memoryAutoCaptureEnabled(cfg),
            };
        },
    });
    info("registered /eidnara-status");
    const paintMemoryNotice = registerStatusLine(pi, {
        projectIdentity,
        memoryNotice: (ctx) => {
            const deps = resolveProjectDepsOrRefusal(ctx);
            if (typeof deps === "string") return deps;
            return (
                // Off is what a file says readably, so it holds also where another part of the settings is refused.
                memoryOffNotice(deps.config) ??
                memoryExtractionStatus(deps.config, deps.admission) ??
                (unreadProjectFileNotice(ctx.cwd) &&
                    "A settings file in this directory is not read: see /eidnara-status.")
            );
        },
    });
    const offNotice = summarizerOffNotice(config);
    if (offNotice !== undefined) log.warn(`${PREFIX} ${offNotice.whole}`);
    pi.on("session_start", (_event, ctx) => {
        startNoticeContext = ctx;
        newStore.show = showCurrentStartNotices;
        showCurrentStartNotices();
        try {
            if (!ctx.hasUI) return;
            tellSummarizerOff(offNotice?.shown, (notice) => {
                ctx.ui.notify(notice, "warning");
                return true;
            });
        } catch (error) {
            warnFailed(readableSessionId(ctx), "summarizer notice not shown:", error);
        }
    });
    /** Says it with what the user has just typed, and not where Eidnara is off in the project. A notice that failed is tried
     * again at the next prompt, and nothing is logged of it: an error can quote the names. */
    const tellNewName = (sessionId: string, ctx: ExtensionContext): void => {
        const shown = globalThis as Record<symbol, unknown>;
        if (!ctx.hasUI || shown[PI_NEW_NAME_NOTICE_SHOWN] === true) return;
        try {
            const person = moduleClient.personOf?.(sessionId, resolveProjectRootDirectory(ctx.cwd));
            const text = newNameText(person, ctx.mode);
            if (text === undefined || typeof resolveProjectDepsOrRefusal(ctx) === "string") return;
            ctx.ui.notify(text, "warning");
            shown[PI_NEW_NAME_NOTICE_SHOWN] = true;
        } catch {}
    };
    info("registered eidnara status line");
    pi.on("session_start", (_event, ctx) => {
        if (!ctx.hasUI || (globalThis as Record<symbol, unknown>)[PI_HOME_NOTICE_SHOWN] === true)
            return;
        try {
            notifyHomeDirectorySession(ctx, resolveCurrentProjectDeps(ctx), loaded.isHomeDeclined);
        } catch (error) {
            warnFailed(readableSessionId(ctx), "home directory notice not shown:", error);
        }
    });

    const refusalsShown = new Set<string>();
    // This runtime's own handler: another instance of the process would show a notice from `pendingStartNotices`.
    pi.on("session_start", (_event, ctx) => {
        if (!ctx.hasUI) return;
        try {
            const { admission } = resolveCurrentProjectDeps(ctx);
            if (admission.status === "admitted" || refusalsShown.has(admission.reason)) return;
            const warning = unresolvedConfigurationWarning(admission.reason);
            ctx.ui.notify(
                `Eidnara config warning: ${shownPlainText(warning, MAX_SHOWN_REFUSAL_CHARS)} ${START_NOTICE_REMEDY} ${ctx.mode === "rpc" ? PI_RESTART_RETRY : PI_RELOAD_RETRY}`,
                "warning",
            );
            refusalsShown.add(admission.reason);
        } catch (error) {
            warnFailed(readableSessionId(ctx), "configuration notice not shown:", error);
        }
    });
    const unreadShownIn = new Set<string>();
    pi.on("session_start", (_event, ctx) => {
        if (!ctx.hasUI) return;
        try {
            const notice = unreadProjectFileNotice(ctx.cwd);
            if (notice === undefined || unreadShownIn.has(ctx.cwd)) return;
            ctx.ui.notify(`Eidnara config warning: ${notice}`, "warning");
            unreadShownIn.add(ctx.cwd);
        } catch (error) {
            warnFailed(readableSessionId(ctx), "unread settings file notice not shown:", error);
        }
    });
    /** Says at each start of a session in a folder of a checkout, but for `/reload`, that it has the checkout's memory. */
    pi.on("session_start", (event, ctx) => {
        if (!ctx.hasUI || event.reason === "reload") return;
        try {
            const { projectIdentity, projectDir: root } = resolveCurrentProjectDeps(ctx);
            const notice = projectIdentity && sharedFolderNotice(ctx.cwd, root);
            if (notice) ctx.ui.notify(notice, "info");
        } catch (error) {
            warnFailed(readableSessionId(ctx), "folder notice not shown:", error);
        }
    });
    pi.on("session_start", (_event, ctx) => {
        const shown = globalThis as Record<symbol, unknown>;
        if (!ctx.hasUI || shown[PI_UNREAD_LIST_NOTICE_SHOWN] === true) return;
        try {
            const unread = resolveCurrentProjectDeps(ctx).unreadTransientTools?.shown;
            if (unread === undefined) return;
            ctx.ui.notify(`Eidnara config warning: ${unread}`, "warning");
            shown[PI_UNREAD_LIST_NOTICE_SHOWN] = true;
        } catch (error) {
            warnFailed(readableSessionId(ctx), "transient tools notice not shown:", error);
        }
    });
    pi.on("session_start", (_event, ctx) => {
        if (!ctx.hasUI) return;
        try {
            const globals = globalThis as { [PI_NAME_WARNINGS_SHOWN]?: Set<string> };
            const shown = (globals[PI_NAME_WARNINGS_SHOWN] ??= new Set());
            for (const warning of resolveCurrentProjectDeps(ctx).nameWarnings) {
                if (shown.has(warning)) continue;
                ctx.ui.notify(
                    `Eidnara config warning: ${shownPlainText(warning, MAX_SHOWN_REFUSAL_CHARS)}`,
                    "warning",
                );
                shown.add(warning);
            }
        } catch (error) {
            warnFailed(readableSessionId(ctx), "name notice not shown:", error);
        }
    });
    const pipedFileNoticed = new Set<string>();
    // Pi 1.10.0 puts piped input ahead of the files given with it, and the daemon knows a given file at a message's start
    // alone. Such a run has no interface, and its standard output carries the answer.
    const tellFile = (text: string, ctx: ExtensionContext) => {
        try {
            const at = typeof text === "string" ? text.indexOf('<file name="/') : -1;
            const isBeside = at > 0 && text.includes("</file>", at) && !ctx.hasUI;
            const sessionId = sessionIdFromContext(ctx) ?? "";
            if (!isBeside || pipedFileNoticed.has(sessionId)) return;
            const deps = resolveProjectDepsOrRefusal(ctx);
            if (typeof deps === "string" || !deps.withholdsResults) return;
            // A pass goes to the daemon in the home directory too while folding or the reduce tool is on; nothing is kept only where none goes.
            if (!deps.projectIdentity && !isReduceOffered(deps.config)) return;
            console.error(`[eidnara] ${PIPED_FILE_KEPT}`);
            pipedFileNoticed.add(sessionId);
        } catch {
            // Nothing of what was thrown is logged: it can quote the message.
            warn("the notice of a file beside piped input was not shown");
        }
    };
    // Told as the run starts, since nothing is kept of a prompt that another extension took away at the input; a message that joins a run already going starts none and is told as it comes in.
    pi.on("before_agent_start", (run, ctx) => tellFile("prompt" in run ? run.prompt : "", ctx));
    pi.on("input", (event, ctx) => void (event.streamingBehavior && tellFile(event.text, ctx)));

    registerCtxFlushCommand(pi, daemonSessionDeps);
    info("registered /eidnara-flush");

    registerCtxRecompCommand(pi);
    info("registered /eidnara-recomp");

    registerCtxWrapupCommand(pi, daemonSessionDeps);
    info("registered /eidnara-wrapup");

    const commandLifetimes = createCommandLifetimes();
    const rootOfProject = (ctx: ExtensionContext): string | undefined => {
        const { projectDir: root, projectIdentity: identity } = resolveCurrentProjectDeps(ctx);
        return identity ? root : undefined;
    };
    const nameIn = (session: { sessionId: string; projectRoot: string }): string | undefined =>
        moduleClient.personOf?.(session.sessionId, session.projectRoot)?.name;
    registerEidnaraForgetCommand(pi, {
        client: moduleClient,
        drawsEntries: statusEntryRendererAvailable,
        isNamedDaemon: daemonSessionDeps.isNamedDaemon === true,
        isNameUnread: loaded.unreadUserFile !== undefined,
        lifetimes: commandLifetimes,
        projectRoot: rootOfProject,
    });
    info("registered /eidnara-forget");
    registerEidnaraMemoryMarkCommand(pi, {
        drawsEntries: statusEntryRendererAvailable,
        kernelClient,
        lifetimes: commandLifetimes,
        daemon: daemonSessionDeps,
        projectRoot: rootOfProject,
        memoryNotice: (ctx) => {
            const { config, admission } = resolveCurrentProjectDeps(ctx);
            return memoryExtractionNotice(config, admission);
        },
        offersCapture: (ctx) => memoryAutoCaptureEnabled(resolveCurrentProjectDeps(ctx).config),
        autoInject: bootProjectDeps.config.memory.auto_inject.enabled,
    });
    info("registered /eidnara-memory-mark");

    // Memory capture and the transform read one branch index per session.
    const branchIndexes = new Map<string, PiBranchIndex>();
    function branchOf(sessionId: string): PiBranchIndex {
        let branch = branchIndexes.get(sessionId);
        if (!branch) {
            branch = new PiBranchIndex();
            branchIndexes.set(sessionId, branch);
        }
        return branch;
    }
    const piTransform = createPiTransform({
        moduleClient,
        branchOf,
        typedFor,
    });
    /** Says once in a session, over all its openings, that turns are missing; the session's file holds what was said. */
    function tellMissingTurns(ctx: ExtensionContext, missing: MissingTurns): void {
        try {
            const isTold = ctx.sessionManager
                .getEntries()
                .some(
                    (entry) =>
                        entry.type === "custom" &&
                        entry.customType === MISSING_TURNS_TOLD &&
                        readOwnDataProperty(entry.data, "end") === missing.end,
                );
            if (isTold) return;
            info("a summary of another branch stands under one of this branch");
            ctx.ui.notify(missingTurnsNotice(missing), "warning");
            pi.appendEntry(MISSING_TURNS_TOLD, { end: missing.end });
        } catch (error) {
            // Pi throws on a context it has replaced. The notice waits for the session's next opening.
            warnFailed(readableSessionId(ctx), "notice not shown:", error);
        }
    }
    // Sessions whose latest pass sent tool_present under fold authority: only those hold tags.
    const taggedSessions = new Set<string>();
    const overLimitNoticed = new Set<string>();
    const bareNoticed = new Set<string>();
    const refusedNoticed = new Set<string>();
    /** Of a store that could not be written: a session that was told of another refusal is told of that as well. */
    const unwrittenNoticed = new Set<string>();
    const unresolvedNoticed = new Set<string>();
    /** What the status says of a session for as long as its requests are refused for what stands in it. */
    const refusedNotices = new Map<string, string>();
    /** Sessions whose requests are refused until one is served. A request that meets no daemon says nothing of it. */
    const refusedSessions = new Set<string>();
    const stateNoticed = new Set<string>();
    // A switch leaves them as they are: a session can go on behind one that was called off. The first two let a session go
    // once it was told of the outage's end.
    const notUpNoticed = new Set<string>();
    const noAnswerNoticed = new Set<string>();
    const noWindowNoticed = new Set<string>();
    const keepsFailingNoticed = new Set<string>();
    const uncompactedNoticed = new Set<string>();
    // The names of missing models each session has been told of.
    const refusedModelsNoticed = new Map<string, Set<string>>();
    // Pi shares these options across before_agent_start handlers. Read the override flag only
    // after the last handler, and keep no prompt text while the run continues.
    const runPromptModes = new WeakMap<
        ExtensionContext["sessionManager"],
        WeakRef<BuildSystemPromptOptions> | boolean
    >();
    pi.on("context", async (event, ctx) => {
        const sessionId = sessionIdFromContext(ctx);
        if (!sessionId) return;
        taggedSessions.delete(sessionId);
        // Ahead of the transform, which can wait for the daemon's store. A Pi that is killed during that wait takes with
        // it what it has not sent.
        offerTyped(sessionId, ctx);
        try {
            const deps = resolveCurrentProjectDeps(ctx);
            const eidnaraFolds = isCompactionEnabled(deps.config);
            if (!isReduceOffered(deps.config) && !deps.projectIdentity) {
                showPass(ctx, sessionId, false);
                return undefined;
            }
            const model = ctx.model;
            const geometry = model
                ? resolvePiWindowGeometry({ rawContextWindow: model.contextWindow, model })
                : undefined;
            const modelKey = model ? canonicalPiModelKey(model.provider, model.id) : null;
            const promptSurface = promptSurfaceWireFields(
                promptSurfaceRuntime,
                deps.config.prompt_surface,
                modelKey,
            );
            const reader = ctx.sessionManager;
            const forced = runPromptModes.get(reader) === true;
            const systemPromptHash = observePiSystemPrompt(
                sessionId,
                deps.config.system_prompt_injection,
                promptSurface.prompt_surface_preset,
                () =>
                    forced
                        ? ctx.getSystemPrompt()
                        : getCurrentSystemPrompt(
                              reader
                                  .buildSessionProjection()
                                  .messages.filter((m) => m.role === "system"),
                          ),
                forced ? undefined : () => branchOf(sessionId).systemPromptRevision(reader),
            );
            let sent: Record<string, unknown> = {};
            const { signal } = ctx;
            const result = await piTransform.run({
                sessionId,
                messages: event.messages as unknown as Record<string, unknown>[],
                reader: ctx.sessionManager,
                sessionMessages: () =>
                    ctx.sessionManager.buildSessionProjection().messages as unknown as Record<
                        string,
                        unknown
                    >[],
                projectRoot: deps.projectDir,
                // The daemon's stored authority decides fold versus additive serving; a
                // project whose configuration withdraws fold authority submits its whole
                // array, so an additive pass omits no host message.
                eidnaraFolds,
                contextLimit: geometry?.usableSoft,
                longestInput: geometry && Math.max(geometry.usableHard, geometry.derivation.window),
                routed: model !== undefined && isVirtualModel(model),
                model,
                turn: signal,
                waits: (wait) => {
                    // Pi throws on a context it has replaced; the pass goes on without the notice.
                    try {
                        if (ctx.hasUI)
                            ctx.ui.notify(
                                SUMMARY_WAIT_NOTICES[wait],
                                isInVain(wait) ? "warning" : "info",
                            );
                    } catch (error) {
                        warnFailed(sessionId, "notice not shown:", error);
                    }
                },
                fields: (messages, completedAtMs) =>
                    (sent = piPassFields({
                        config: deps.config,
                        promptSurface,
                        geometry,
                        providerId: model?.provider ?? null,
                        modelKey,
                        systemPromptHash,
                        reduceRegistered: !reduceOff && hostKeepsTool(pi, "eidnara_reduce"),
                        todowriteRegistered: keepsOwnTodowrite(pi),
                        messages,
                        completedAtMs,
                        now: Date.now(),
                        cacheWarmedAtMs: cacheWarmedAt(ctx.sessionManager),
                        // A session with no project identity records no named file, so its
                        // passes carry no working directory.
                        workingDirectory: deps.projectIdentity
                            ? projectRelativeDirectory(deps.projectDir, ctx.cwd)
                            : undefined,
                    })),
            });
            const { outcome } = result;
            showPass(ctx, sessionId, outcome?.kind === "applied");
            const declined = outcome?.kind === "declined" ? outcome : undefined;
            const refused = outcome && refusedNotice(outcome, "pi");
            const overLimit = declined?.overLimit && overLimitNotice(declined.overLimit);
            // A request that the user cut off repeats what was refused before it, which can be at another place of the session.
            if (refused && !ctx.signal?.aborted) {
                refusedNotices.set(sessionId, refused);
                refusedSessions.add(sessionId);
            } else if (outcome && !refused) refusedNotices.delete(sessionId);
            if (outcome?.kind === "applied") refusedSessions.delete(sessionId);
            const keepsFailing = outcome?.kind === "applied" && outcome.keepsFailing;
            // A turn that was stopped while its pass delivered receipts sends nothing.
            const isSent = outcome?.kind === "applied" && !signal?.aborted;
            const isBack = isSent && outcome.hasMemoryBlock && notUpNoticed.has(sessionId);
            const answersAgain = isSent && noAnswerNoticed.has(sessionId);
            // With no project, or with memory or its block off by the user's own setting, no request lacks it.
            const { enabled, auto_inject } = deps.config.memory;
            // A fold that an earlier version wrote has the memory of its day in it, and goes out with Pi's own messages. A
            // summary that is no text has none, as Pi's codec reads it.
            const hasOldMemory = event.messages.some(
                (m) =>
                    m.role === "compactionSummary" &&
                    typeof m.summary === "string" &&
                    endsInMemory(m.summary.trimEnd()),
            );
            const hasMemory = deps.projectIdentity && enabled && auto_inject.enabled;
            const noAnswer = declined?.noAnswer;
            const lacksMemory = (noAnswer || declined?.isNotUp) && hasMemory && !hasOldMemory;
            const unresolved = declined?.sessionUnresolved;
            const statedWindow = windowUnderFloor(model?.contextWindow);
            const noWindow =
                statedWindow === undefined ? undefined : noWindowNotice(statedWindow, "pi");
            const isUnwritten = declined?.refusedFor === "unwritten";
            const isStopped = isLeftByPi(ctx);
            // Only what is still to be told is worth the question.
            const asksWhy =
                (keepsFailing && !keepsFailingNoticed.has(sessionId)) ||
                (isStopped && !isUnfolded && !uncompactedNoticed.has(sessionId));
            const isRefused =
                outcome?.kind === "applied" && asksWhy && (await lastTry(ctx, sessionId)).isRefused;
            // Behind a return that was told, the next outage is told anew.
            for (const [isDue, noticed, notice, told] of [
                [!lacksMemory && overLimit, overLimitNoticed, overLimit ?? ""],
                [refused, isUnwritten ? unwrittenNoticed : refusedNoticed, refused ?? ""],
                [!lacksMemory && declined?.isBareAgain && !refused, bareNoticed, BARE_NOTICE],
                [lacksMemory && !noAnswer, notUpNoticed, NOT_UP_NOTICE],
                [isBack, undefined, UP_AGAIN_NOTICE, notUpNoticed],
                [lacksMemory && noAnswer, noAnswerNoticed, NO_ANSWER_NOTICE],
                [answersAgain, undefined, ANSWERS_AGAIN_NOTICE, noAnswerNoticed],
                [declined?.sessionStateUnsupported, stateNoticed, SESSION_STATE_UNSUPPORTED_NOTICE],
                [unresolved, unresolvedNoticed, `${SESSION_UNRESOLVED_NOTICE} ${unresolved}`],
                [noWindow, noWindowNoticed, noWindow ?? ""],
                [
                    keepsFailing,
                    keepsFailingNoticed,
                    isRefused ? LEFT_TO_PI_NOTICE : KEEPS_FAILING_NOTICE,
                ],
                [isStopped && (isUnfolded || isRefused), uncompactedNoticed, UNCOMPACTED_NOTICE],
            ] as const) {
                if (!isDue || noticed?.has(sessionId)) continue;
                // Pi throws on a context it has replaced. The notice waits for the next pass that
                // ends so, and this one goes on.
                try {
                    if (ctx.hasUI) {
                        ctx.ui.notify(notice, "warning");
                        noticed?.add(sessionId);
                        told?.delete(sessionId);
                    }
                } catch (error) {
                    warnFailed(sessionId, "notice not shown:", error);
                }
            }
            if (outcome?.kind === "applied" && outcome.refusedModels) {
                const noticed = refusedModelsNoticed.get(sessionId) ?? new Set<string>();
                refusedModelsNoticed.set(sessionId, noticed);
                try {
                    for (const { named, text } of refusedModelNotices(outcome.refusedModels)) {
                        if (noticed.has(named) || !ctx.hasUI) continue;
                        ctx.ui.notify(text, "warning");
                        noticed.add(named);
                    }
                } catch (error) {
                    // As above: the notice waits for a later pass.
                    warnFailed(sessionId, "notice not shown:", error);
                }
            }
            if (result.missing && ctx.hasUI) tellMissingTurns(ctx, result.missing);
            if (!result.messages) return undefined;
            // These messages have no project memory; the notice shows at the turn's end.
            if (result.outcome?.kind === "applied" && result.outcome.kernelStoreRefused)
                startRefusals.kernelRefused(result.outcome.kernelStoreRefused);
            if (sent.tool_present === true && piTransform.nativeAuthority(sessionId) !== true)
                taggedSessions.add(sessionId);
            return { messages: result.messages as unknown as typeof event.messages };
        } catch (error) {
            warnFailed(sessionId, "context transform declined:", error);
            showPass(ctx, sessionId, false);
            return undefined;
        }
    });
    info("registered context transform handler");

    pi.on("before_agent_start", (event, ctx) => {
        dropOpeningDrains();
        contextInUse = ctx;
        scheduleMemoryDrainFor(ctx, event.messageType !== "custom");
        runPromptModes.set(ctx.sessionManager, new WeakRef(event.systemPromptOptions));
        if (memoryLeftOut) markMemoryToolLeftOut(pi, ctx);
        // Last, so that an interface that fails costs the prompt nothing.
        paintMemoryNotice(ctx);
    });
    pi.on("agent_start", (_event, ctx) => {
        const reader = ctx.sessionManager;
        const pending = runPromptModes.get(reader);
        if (typeof pending === "object")
            runPromptModes.set(reader, pending.deref()?.forceSystemPrompt !== undefined);
        // Pi starts an agent loop for each prompt and continuation of a run; the run starts at the first.
        const sessionId = sessionIdFromContext(ctx);
        try {
            if (sessionId) {
                const typing = typingOf(sessionId, reader);
                typing.runStartSeq ??= typing.nextSeq;
            }
        } catch (error) {
            warnFailed(sessionId, "typed input run start not recorded:", error);
        }
    });
    pi.on("agent_settled", (_event, ctx) => {
        runPromptModes.delete(ctx.sessionManager);
        // A message Pi still holds in its queue keeps its event for the run that delivers it, and
        // an event that came during the run, its message not yet queued, waits for the next run.
        const typing = typingBySession.get(sessionIdFromContext(ctx) ?? "");
        if (!typing) return;
        const started = typing.runStartSeq;
        typing.runStartSeq = undefined;
        // A settle with no start known, or with a message in Pi's queue, drops and clears nothing.
        // A prompt whose handlers outlast a whole run of a later prompt loses its event here and
        // is offered its stored text, or what a lone event that waits offers when its entry is
        // read, or nothing while an input typed between its message's stamp and its entry waits.
        // The lone event's own entry is then offered nothing where no event waits when it is
        // read, and where one waits, what that event offers: the stated limit of #1477, since
        // a mark at every drop would silence each run behind an input another handler consumed.
        if (started === undefined || ctx.hasPendingMessages()) return;
        dropWaiting(typing, (input) => input.seq < started);
        typing.spent = typing.spent.filter((input) => input.seq >= started);
        if (typing.lost !== undefined && typing.lost.seq < started) typing.lost = undefined;
    });

    /** The context of the latest call of capture, for what an answer of the daemon says to the user. */
    let captureContext: ExtensionContext | undefined;
    const captureClient = tellingOfTheSwitch(moduleClient, config, (notice, isFirst) => {
        const words = notice();
        if (isFirst) warn(words);
        if (!captureContext?.hasUI) return false;
        captureContext.ui.notify(words, "warning");
        return true;
    });
    /** Aborts at the deadline of this runtime's end. No capture waits for the daemon behind it; a start of the daemon
     * that one waited for is shared and goes on. */
    const endOverdue = new AbortController();
    const sendCapture = createMemoryCaptureCheckpoint(captureClient);
    const captureCheckpoint: typeof sendCapture = (input) =>
        sendCapture({ signal: endOverdue.signal, ...input });
    function captureScope(ctx: ExtensionContext): MemoryCaptureScope | undefined {
        captureContext = ctx;
        const sessionId = ctx.sessionManager.getSessionId();
        if (!sessionId) return undefined;
        const deps = resolveCurrentProjectDeps(ctx);
        // An empty `projectIdentity` marks a home-directory session for which Pi skips its turn checkpoint and memory extraction.
        if (!deps.projectIdentity || !memoryAutoCaptureEnabled(deps.config)) return undefined;
        const isUnattended = !ctx.hasUI;
        return {
            sessionId,
            projectRoot: deps.projectDir,
            model: captureModelHint(ctx.model),
            isUnattended: () => isUnattended,
        };
    }
    // Session entries are immutable and append-only, so a branch that still ends in the last
    // stored leaf only has new entries after it. A branch switch that dropped that leaf rescans.
    const checkpointedLeafBySession = new Map<string, string>();
    // The entries that a fork inherited, noted at its first start. They stay for the runtime, which Pi
    // ends at each change of session: the last checkpoint reads the branch behind
    // `session_before_switch`, which has released the session by then.
    const inheritedBySession = new Map<string, ReadonlySet<string>>();
    /**
     * The entry behind which capture reads the branch: the last one on it that is the stored leaf or
     * that a fork inherited. A step in the tree can leave the stored leaf off the branch, or lead to
     * inherited entries that the branch did not hold at the start.
     */
    function captureStart(sessionId: string, reader: PiBranchReader): string | undefined {
        const branch = branchOf(sessionId);
        branch.sync(reader);
        const stored = checkpointedLeafBySession.get(sessionId);
        const inherited = inheritedBySession.get(sessionId);
        const isRead = (id: string) => id === stored || inherited?.has(id) === true;
        let index = branch.length - 1;
        while (index >= 0 && !isRead(branch.idAt(index) as string)) index -= 1;
        return branch.idAt(index);
    }
    // A fork inherits the parent's branch under a new session id. The parent offered those
    // entries, possibly under another project, and keeps any the daemon refused for its own
    // retry, so the fork starts past the fork point. Pi gives that start the reason `fork` only
    // for a fork made inside a session; at every other start `noteInherited` finds what it inherited.
    // The own entries of a resumed or reloaded session that its last checkpoint could not store must
    // stay available for retry, and the daemon replays the rest as no-ops.
    pi.on("session_start", async (event, ctx) => {
        contextInUse = ctx;
        // A session that is open answers classifier work from its start, before its first prompt.
        answerReviewClassifierFor(ctx);
        drainMemoryAfterOpening(ctx);
        const sessionId = ctx.sessionManager.getSessionId();
        if (!sessionId) return;
        noteInherited(event.reason, sessionId, ctx);
        if (event.reason === "fork")
            carryTypedRecords(event.previousSessionFile, sessionId, ctx.sessionManager);
        // Pi has a file of it again: a deletion behind a closing with no turn is told of anew, as behind a turn's end.
        const file = ctx.sessionManager.getSessionFile?.();
        try {
            if (!file || !existsSync(file)) return;
            const projectRoot = resolveProjectRootDirectory(ctx.cwd);
            rmSync(toldFile(sessionId, nameIn({ sessionId, projectRoot })), { force: true });
        } catch (error) {
            warnFailed(sessionId, "mark of a session that has its file again not removed:", error);
        }
    });
    const MAX_PARENT_BYTES = 128 * 1024 * 1024;
    /**
     * The entries of a session's file, a fork's parent or the session's own as another Pi can have
     * written it, which Pi writes one JSON entry a line and which is read
     * and never written, without its header; a line that does not parse is skipped. Throws where the
     * file cannot be read, is past the bound of bytes, gives fewer bytes than its size or, at its end,
     * where it held no session's header. The adapter parses the file itself: Pi's package is an
     * optional peer the built adapter imports no value from.
     */
    function* parentEntries(parentFile: string): Generator<{ id?: unknown } | null> {
        const { size } = statSync(parentFile);
        if (size > MAX_PARENT_BYTES)
            throw new Error(`parent of ${size} bytes, bound ${MAX_PARENT_BYTES}: ${parentFile}`);
        const bytes = readRegularFileBytesSync(parentFile, MAX_PARENT_BYTES);
        if (bytes.length < size) throw new Error(`parent shrank while it was read: ${parentFile}`);
        let isSession = false;
        for (const line of bytes.toString("utf8").split("\n")) {
            let entry: { type?: unknown; id?: unknown } | null;
            try {
                entry = JSON.parse(line);
            } catch {
                continue;
            }
            if (entry?.type === "session") isSession = true;
            else yield entry;
        }
        if (!isSession) throw new Error(`no session in the parent: ${parentFile}`);
    }
    /**
     * Notes what a fork inherited, once in a runtime. At its own start, which Pi names for a fork made
     * inside a session, that is every entry of the session; at any other, each one that the parent's
     * file, which the session's header names, holds too: Pi keeps the id of every inherited entry but a
     * label, which a fork made inside Pi writes again under a new id. Where that file cannot be read,
     * each entry is noted whose time is not later than the header's: Pi stamps the header as it makes
     * the fork, and an inherited entry keeps the time it had in the parent. So the fork offers nothing
     * inherited and still what was typed in it, while no clock stood behind an earlier one between the
     * parent's entries, the fork and what was typed in it; the ids are read first for that reason. A
     * time that is no date, of an entry or of the header, counts as not later.
     * Where no header names a parent, nothing is noted at such another start.
     */
    function noteInherited(reason: string, sessionId: string, ctx: ExtensionContext): void {
        const manager = ctx.sessionManager;
        const header = reason === "fork" ? undefined : manager.getHeader?.();
        const parentFile = header?.parentSession;
        if (inheritedBySession.has(sessionId) || (reason !== "fork" && !parentFile)) return;
        let inherited = manager.getEntries();
        try {
            if (parentFile) {
                const held = new Set<unknown>();
                for (const entry of parentEntries(parentFile)) held.add(entry?.id);
                inherited = inherited.filter(({ id }) => held.has(id));
            }
        } catch (error) {
            const at = (time: unknown) => (typeof time === "string" ? Date.parse(time) : NaN);
            const forkedAt = at(header?.timestamp);
            inherited = inherited.filter(({ timestamp }) => !(at(timestamp) > forkedAt));
            warnFailed(sessionId, "fork's parent not read; capture skips its entries:", error);
        }
        inheritedBySession.set(sessionId, new Set(inherited.map(({ id }) => id)));
    }
    /**
     * A fork whose point stands between an expanded entry and its record keeps the entry and loses
     * the record. Each record in the parent's file, which Pi names in the fork's start, that names an
     * entry of the fork's branch is written again, in the file's order, where the branch held no
     * record for that entry when the read began. A failure is logged and stops the carry; the fork
     * keeps what it holds. Without the record the entry's transform row carries no
     * `userTyped: false`, so the daemon would admit its body as the user's words.
     */
    function carryTypedRecords(parentFile: unknown, sessionId: string, reader: PiBranchReader) {
        if (typeof parentFile !== "string") return;
        try {
            const branch = branchOf(sessionId);
            branch.sync(reader);
            const lost: (PiTyped & { entry: string })[] = [];
            for (const entry of parentEntries(parentFile)) {
                const record = piTypedRecord(entry);
                if (
                    record &&
                    branch.indexOf(record.entry) !== undefined &&
                    branch.recorded(record.entry).length === 0
                )
                    lost.push(record);
            }
            for (const { entry, text, at } of lost)
                pi.appendEntry(TYPED_RECORD, piTypedRecordData(entry, text, at));
        } catch (error) {
            warnFailed(sessionId, "typed record carry to the fork stopped:", error);
        }
    }
    /**
     * The entries of the branch after `leaf`, read from the end through the session's branch
     * index; where `leaf` is not on the branch, the read stops at the first entry older than
     * `notBefore` by its own time and by its message's stamp, or with `past` leaves each such
     * entry out and reads on: a clock that stepped back times a later entry below an earlier one,
     * and one that stepped back behind a message's stamp times the entry below the stamp.
     */
    function entriesAfter(
        sessionId: string,
        reader: PiBranchReader,
        leaf: string | undefined,
        notBefore: number,
        past = false,
    ) {
        const branch = branchOf(sessionId);
        branch.sync(reader);
        const stop = (leaf === undefined ? undefined : branch.indexOf(leaf)) ?? -1;
        const entries: SessionEntry[] = [];
        for (let index = branch.length - 1; index > stop; index -= 1) {
            const entry = reader.getEntry(branch.idAt(index) as string);
            if (!entry) break;
            const time = typeof entry.timestamp === "string" ? Date.parse(entry.timestamp) : NaN;
            const raw: unknown = entry.type === "message" ? entry.message.timestamp : undefined;
            const stamp = typeof raw === "number" ? raw : NaN;
            if (stop < 0 && time < notBefore && !(stamp >= notBefore)) {
                if (past) continue;
                break;
            }
            entries.push(entry);
        }
        return { entries: entries.reverse(), leaf: branch.idAt(branch.length - 1) };
    }
    pi.on("input", (event, ctx) => {
        try {
            const sessionId = sessionIdFromContext(ctx);
            if (!sessionId) return;
            const typing = typingOf(sessionId, ctx.sessionManager);
            // With no event waiting, and none kept that may be the event of an entry still to
            // come, the entries already on the branch predate this event.
            if (typing.waiting.length + typing.spent.length === 0 && typing.lost === undefined)
                typing.readLeaf = ctx.sessionManager.getLeafId() ?? typing.readLeaf;
            const own =
                event.source === "extension"
                    ? typing.own.find(({ text }) => text === event.text)
                    : undefined;
            if (own) typing.own.splice(typing.own.indexOf(own), 1);
            // Pi gives every prompt that names no source the source `interactive`, a print-mode prompt,
            // piped input and a brief to a session with no interface among them; `hasUI` says only that
            // a dialog can be answered, and no session without one counts as typed.
            const source =
                event.source === "interactive" || event.source === "rpc" || own !== undefined;
            // A Pi that gives no list, or fails to, keeps every line as typed, and the event is kept in any case.
            let words: string | null = event.text;
            try {
                words = piTypedWords(event.text, pi.getCommands?.() ?? []);
            } catch {}
            typing.waiting.push({
                text: event.text,
                words,
                given: own?.given,
                typed: ctx.hasUI === true && source,
                at: Date.now(),
                seq: typing.nextSeq++,
            });
            if (source) tellNewName(sessionId, ctx);
            if (typing.waiting.length > MAX_WAITING_INPUTS) {
                const dropped = typing.waiting[0] as TypingEvent;
                dropWaiting(typing, (input) => input === dropped);
                if (typing.lost === undefined)
                    warn(
                        `typed input: more than ${MAX_WAITING_INPUTS} events wait; the oldest goes`,
                    );
                typing.lost = {
                    at: Math.min(typing.lost?.at ?? dropped.at, dropped.at),
                    seq: dropped.seq,
                };
            }
        } catch (error) {
            warnFailed(readableSessionId(ctx), "typed input not remembered:", error);
        }
    });
    /**
     * Writes a record; one whose write throws, and every later one while the session has records
     * waiting, is kept to be written at the next pairing.
     */
    function writeTypedRecord(
        sessionId: string,
        typing: SessionTyping,
        record: PiTypedRecordData,
    ): void {
        if (typing.unwritten.length === 0) {
            try {
                pi.appendEntry(TYPED_RECORD, record);
                return;
            } catch (error) {
                warnFailed(sessionId, "typed input record not written:", error);
            }
        }
        typing.unwritten.push(record);
        if (typing.unwritten.length > MAX_PAIRED_ENTRIES) typing.unwritten.shift();
    }
    /**
     * Pairs each user entry appended since the last read once. An entry's candidates are the
     * waiting events not later than the earlier of its message's stamp, which Pi sets when it
     * creates or queues the message, and the entry's own time, which alone bounds a message with
     * no stamp; an entry whose time does not parse has none. Each entry first takes its newest
     * candidate whose text it stores; one with no candidate takes the newest waiting event of its
     * text that is not later than the later of those two times, since a clock that stepped back
     * between a typed line's input and its entry times the entry below its own event. An entry
     * left over takes its candidate by age only where it has exactly one, that event is not
     * marked, and no loss mark stands. An entry that takes an
     * event is offered the prompt the event carries, else the words of the event's text, where the event counts
     * as typing, and nothing otherwise.
     * An entry left over with no candidate, where no loss mark stands, is left unpaired: a later
     * read offers what the latest record on the branch that names it holds, where that is not its
     * stored text, else its stored text. An entry left over takes no event by age and is not left
     * unpaired where it stores the text of an event, not later than it, that another entry took
     * beside a second candidate or a loss mark: it may be its own. Nor is an entry with no
     * candidate left unpaired behind an event, not later than it, that another entry took by age
     * or that the count let go in this read: that event may be its own. Nor while an event waits
     * that is not later than the later of the entry's two times: it may be the entry's own behind
     * such a step of the clock, or an input typed between the message's stamp and the entry. On
     * a read whose cursor the branch no longer holds, an entry with no candidate that the branch
     * holds a record for is left unpaired all the same, also under a loss mark: an earlier read
     * paired it, and the record stands. An entry left over that takes no event and is not left
     * unpaired is one that no rule could pair, and is offered
     * nothing: Pi makes no entry for some events and appends entries out of their events' order,
     * so no rule can tell which of its candidates is its own, and under a loss mark an entry that
     * takes no event by its text may be one whose event the bound dropped, its stored text a
     * template's body. Only such an entry marks its candidates and, where it has one, counts,
     * and one that stores a kept event's text does neither where each of its candidates came
     * behind the candidates of every such taker. The marked pair by equal text alone, until the
     * count reaches their number. Where an entry's offer is not its stored text, a custom entry
     * beside it records the typed text, or no text where nothing is offered, so a later read of
     * the record offers the same. The record of an entry that took an event has the event's time,
     * or that of the command where `/eidnara-aug` sent the text. An entry that is offered as
     * stored gets a record too where that time is more than `LATE_STAMP_MS` ahead of the message's
     * stamp: Pi stamps a prompt once the input handlers, a compaction and the handlers of other
     * extensions are done. Below that the stamp counts, so that not every prompt has a record. An
     * entry that takes no event has no such time. Returns the entries paired, in order.
     */
    function pairTyped(sessionId: string, reader: PiBranchReader): SessionEntry[] {
        const typing = typingBySession.get(sessionId);
        if (!typing) return [];
        for (const record of typing.unwritten.splice(0))
            writeTypedRecord(sessionId, typing, record);
        // A kept event may be that of an entry still to come, so the read goes on while one is held.
        const held = [...typing.waiting, ...typing.spent];
        const lost = typing.lost;
        if (held.length === 0 && lost === undefined) {
            typing.readLeaf = reader.getLeafId() ?? typing.readLeaf;
            return [];
        }
        // A session begun with no entry holds only entries appended behind its first event, so its
        // first read has no floor: one would hide an entry a stepped-back clock timed below it.
        // The floor is the earliest time held: such a clock times a later event below the first.
        const notBefore =
            typing.readLeaf === undefined
                ? Number.NEGATIVE_INFINITY
                : Math.min(lost?.at ?? Number.POSITIVE_INFINITY, ...held.map((input) => input.at));
        const { entries, leaf } = entriesAfter(sessionId, reader, typing.readLeaf, notBefore, true);
        const branch = branchOf(sessionId);
        // A cursor that the branch no longer holds. A read with none yet is taken to meet only new
        // entries, where a record is another writer's.
        const rescan =
            typing.readLeaf !== undefined && branch.indexOf(typing.readLeaf) === undefined;
        const users = entries.filter(
            (entry): entry is SessionMessageEntry =>
                entry.type === "message" &&
                entry.message.role === "user" &&
                !typing.paired.has(entry.id),
        );
        const candidates = (entry: SessionMessageEntry, among = typing.waiting, by = Math.min) => {
            const appended =
                typeof entry.timestamp === "string" ? Date.parse(entry.timestamp) : Number.NaN;
            const stamp = (entry.message as { timestamp?: unknown }).timestamp;
            const bound =
                typeof stamp === "number" && Number.isFinite(stamp)
                    ? by(stamp, appended)
                    : appended;
            return among.filter((input) => input.at <= bound);
        };
        const storedText = (entry: SessionMessageEntry) =>
            piMessageText(entry.message as { content?: unknown });
        const offers = new Map<SessionMessageEntry, PiTyped>();
        const take = (entry: SessionMessageEntry, input: TypingEvent) => {
            typing.waiting.splice(typing.waiting.indexOf(input), 1);
            const { typed, given } = input;
            const text = typed ? (given ? given.prompt : input.words) : null;
            const at = given?.at ?? input.at;
            const stamp = (entry.message as { timestamp?: unknown }).timestamp;
            // The stored message says enough: its text, and a stamp that is not late.
            const isTold =
                text === storedText(entry) &&
                typeof stamp === "number" &&
                stamp - at <= LATE_STAMP_MS;
            offers.set(entry, isTold ? { text } : { text, at });
        };
        // The events taken by age have a bound of their own, so that no take by age drops an
        // event taken by its text: the oldest kept event of the same kind goes.
        const keep = (input: TypingEvent) => {
            const aged = input.takenSeq === undefined;
            const alike = typing.spent.filter((kept) => (kept.takenSeq === undefined) === aged);
            if (alike.length >= MAX_WAITING_INPUTS)
                typing.spent.splice(typing.spent.indexOf(alike[0] as TypingEvent), 1);
            typing.spent.push(input);
        };
        for (const entry of users) {
            const text = storedText(entry);
            // An entry with no candidate looks for its text among the waiting events not later
            // than the later of its two times: a clock that stepped back between a typed line's
            // input and its entry times the entry below its own event.
            const early = candidates(entry);
            const found = early.length > 0 ? early : candidates(entry, typing.waiting, Math.max);
            const same = found.filter((input) => input.text === text).at(-1);
            if (!same) continue;
            take(entry, same);
            same.takenSeq = Math.max(...found.map((input) => input.seq)) + 1;
            if (found.length > 1 || found !== early || lost !== undefined) keep(same);
        }
        // The marked events go once the count of entries that no rule could pair reaches their
        // number: behind the takes by text, which leave fewer marked, and behind the entry that
        // brings it there, so that the pairing's next entry finds none of them among its
        // candidates. An entry of this read whose candidates went that way is not left unpaired.
        const gone: TypingEvent[] = [];
        const release = () => {
            const marked = typing.waiting.filter((input) => input.marked);
            if (typing.silenced < marked.length) return;
            gone.push(...marked);
            typing.waiting = typing.waiting.filter((input) => !input.marked);
            typing.silenced = 0;
        };
        release();
        for (const entry of users) {
            if (offers.has(entry)) continue;
            const found = candidates(entry);
            // A kept event of the text the entry stores, not later than the entry, may have
            // been the entry's own: the adapter cannot tell, so the entry is offered nothing. So
            // is an entry with no candidate behind a kept event that was taken by age, or behind
            // an event that the count let go in this read.
            const text = storedText(entry);
            const kept = candidates(entry, typing.spent);
            const aged = kept.some((input) => input.takenSeq === undefined);
            const takes = kept.flatMap((input) =>
                input.takenSeq !== undefined && input.text === text ? [input.takenSeq] : [],
            );
            // A clock that steps back between an input and its entry times the entry below its
            // own event, and an input can be typed between a message's stamp and its entry: an
            // entry with no candidate is not left unpaired either while an event waits that is
            // not later than the later of the entry's two times.
            const shadowed =
                aged ||
                takes.length > 0 ||
                candidates(entry, gone).length > 0 ||
                candidates(entry, typing.waiting, Math.max).length > 0;
            // A read whose cursor the branch no longer holds meets entries that an earlier read
            // paired: one with no candidate that the branch holds a record for is left unpaired
            // whatever shadows it, also under a loss mark, and that record stands.
            const recorded = rescan && branch.recorded(entry.id).length > 0;
            if (found.length === 0 && (recorded || (lost === undefined && !shadowed))) continue;
            const only = lost === undefined && found.length === 1 ? found[0] : undefined;
            if (only && !only.marked && takes.length === 0) {
                take(entry, only);
                keep(only);
                continue;
            }
            offers.set(entry, { text: null });
            // An entry that stores a kept event's text leaves its candidates as they are where
            // each came behind the candidates of every taker of such an event: none is the event
            // a taker left behind, and one may be that of a template still in its handlers. One
            // may also be an input that another handler consumed, which Pi tells no handler: it
            // then waits until a settle drops it, beside the event of a later entry.
            if (takes.length > 0 && found.every((input) => input.seq >= Math.max(...takes)))
                continue;
            for (const input of found) input.marked = true;
            if (found.length === 0) continue;
            typing.silenced += 1;
            release();
        }
        for (const entry of users) {
            const offer = offers.get(entry);
            if (offer === undefined) continue;
            typing.paired.set(entry.id, offer);
            const { text, at } = offer;
            if (text !== storedText(entry) || at !== undefined)
                writeTypedRecord(sessionId, typing, piTypedRecordData(entry.id, text, at));
        }
        typing.readLeaf = leaf ?? typing.readLeaf;
        return users.filter((entry) => typing.paired.has(entry.id));
    }
    /** Pairs the session's new user entries; a failure leaves them to the next read. */
    function pairTypedSafely(
        sessionId: string | undefined,
        reader: PiBranchReader,
    ): SessionEntry[] {
        try {
            return sessionId ? pairTyped(sessionId, reader) : [];
        } catch (error) {
            warnFailed(sessionId, "typed input not paired:", error);
            return [];
        }
    }
    function typedFor(sessionId: string) {
        const paired = typingBySession.get(sessionId)?.paired;
        return (entryId: string) => paired?.peek(entryId);
    }
    /**
     * Ahead of a model call, pairs the new user entries and starts their offer, so that a run that
     * never ends still has its typed text captured, unless an earlier offer still waits for a daemon
     * that does not serve the session. The offer first holds what the daemon may not have taken of
     * the last 48 hours, so that its queue takes the messages in the branch's order: the entries
     * behind `captureStart`, or from the branch's start where there is none, up to the one the pairing last read. The daemon can still extract out of that order: a source
     * that waits for a retry lets later ones pass, and its clock, which dates each source, can step
     * back between two. Where the branch no longer holds the stored leaf or that last entry, the offer is
     * the new entries alone. Those carry no age bound: the run's end skips one that a clock's step
     * put past 48 hours. Where the daemon refuses an offer for what it holds, the new entries go
     * alone, so that an entry it never takes holds back no newly typed statement; a full queue, a
     * failed store or a lost call keeps the order for a later offer. The offer does not wait for
     * the daemon; a run's end that Pi waits for, a switch and the shutdown await it before they read
     * the branch or close the session's routes, and any other run's end before it sends. The
     * checkpoint's receipts then skip the same message.
     */
    function offerTyped(sessionId: string, ctx: ExtensionContext): void {
        // The pairing moves this mark past the entries it pairs.
        const lastRead = typingBySession.get(sessionId)?.readLeaf;
        const paired = pairTypedSafely(sessionId, ctx.sessionManager);
        if (paired.length === 0) return;
        try {
            const scope = captureScope(ctx);
            if (!scope) return;
            const notBefore = Date.now() - CAPTURE_MAX_AGE_MS;
            const stored = checkpointedLeafBySession.get(sessionId);
            // The pairing has synced the branch's index.
            const switched =
                stored !== undefined && branchOf(sessionId).indexOf(stored) === undefined;
            const start = captureStart(sessionId, ctx.sessionManager);
            const entries = switched
                ? []
                : entriesAfter(sessionId, ctx.sessionManager, start, notBefore).entries;
            const end = entries.findIndex(({ id }) => id === lastRead) + 1;
            // The offer's texts are read now, while this process holds the pairing. The mark bounds
            // the messages, and not the records that say what the user typed in them.
            const typed = typedFor(sessionId);
            const waiting = entries.filter(({ type }, index) => index < end || type === "custom");
            const earlier = [...piCaptureMessages(waiting, { notBefore, typed })];
            const added = [...piCaptureMessages(paired, { typed })];
            const send = (messages: typeof added) => captureCheckpoint({ ...scope, messages });
            const previous = typedOffers.get(sessionId);
            // While no daemon serves the session each offer waits out its time, and a switch and the close
            // wait for them all. The turn's checkpoint reads the entries still on the branch.
            if (previous && moduleClient.hasSessionRoute?.(sessionId) === false) return;
            const offer = (async () => {
                await previous;
                try {
                    await send([...earlier, ...added]).catch((error) => {
                        if (error?.code !== "invalid_params" || earlier.length === 0) throw error;
                        warnFailed(
                            sessionId,
                            "memory capture refused; offering the new input alone:",
                            error,
                        );
                        return send(added);
                    });
                } catch (error) {
                    warnFailed(sessionId, "memory capture of typed input pending:", error);
                    logFact("capture", { event: "pending", ...errorFields(error) }, sessionId);
                }
            })();
            typedOffers.set(sessionId, offer);
            void offer.then(() => {
                if (typedOffers.get(sessionId) === offer) typedOffers.delete(sessionId);
            });
        } catch (error) {
            warnFailed(sessionId, "memory capture of typed input not offered:", error);
            logFact("capture", { event: "lost", ...errorFields(error) }, sessionId);
        }
    }
    function setCaptureStatus(ctx: ExtensionContext, status: string | undefined): void {
        try {
            if (ctx.hasUI) ctx.ui.setStatus("eidnara-capture", status);
        } catch {
            // The status line is informational; a UI that cannot render it does not stop capture.
        }
    }
    /**
     * The context of the session the user is in, whatever its project: that of the latest start of a
     * session or of a run. Only those set it, since the work of a session left behind can end, and
     * schedule its drain, after the next one has begun.
     */
    let contextInUse: ExtensionContext | undefined;
    // The drain reports only a scope, while the model executor and the status line need the
    // harness context, so each project root keeps the context of its latest schedule.
    interface ProjectCapture {
        latest: { ctx: ExtensionContext };
        drain: MemoryCaptureDrain;
    }
    const captureByProject = new Map<string, ProjectCapture>();
    /** Set as this runtime begins to end. From then on nothing claims model work for it. */
    let isEnding = false;
    /** Project roots whose latest checkpoint the daemon refused; a drain finding no pending
     * work says nothing about those entries, so only an accepted checkpoint clears the status. */
    const unconfirmedCheckpoints = new Set<string>();
    /** What the status line says of a checkpoint or a drain that failed with `error`. The word on the start stands until a
     * drain has its answer: the daemon is up then, and a checkpoint that failed leaves "unconfirmed". */
    function captureFailure(sessionId: string | undefined, error: unknown): string {
        if (isBehindUpdate(error)) return "off, close and open Pi again";
        return sessionId && isCaptureNotUp(moduleClient, sessionId, error)
            ? "daemon still starting"
            : "unconfirmed";
    }
    /** The sessions whose messages the daemon refuses, since what was said in them was taken for another folder or name, each with
     * the folder it was refused in and whether its user was told. Pi can take one session through
     * several folders, and its own folder still accepts it. */
    const foreignSessions = new Map<string, { projectRoot: string; told: boolean }>();
    function tellForeignSession(ctx: ExtensionContext, scope: MemoryCaptureScope): void {
        const told = foreignSessions.get(scope.sessionId)?.told ?? false;
        const refused = { projectRoot: scope.projectRoot, told };
        foreignSessions.set(scope.sessionId, refused);
        if (!ctx.hasUI || told) return;
        try {
            ctx.ui.notify(foreignSessionNotice(), "warning");
            refused.told = true;
        } catch {
            // A UI that cannot show it now is asked again at the next checkpoint.
        }
    }
    /** What the status line says of a session while no work is pending for its project. */
    function restingCaptureStatus(
        sessionId: string | undefined,
        projectRoot: string | undefined,
    ): string | undefined {
        const refused = sessionId ? foreignSessions.get(sessionId) : undefined;
        if (projectRoot && refused?.projectRoot === projectRoot)
            return "Memory capture: refused for this session";
        return projectRoot && unconfirmedCheckpoints.has(projectRoot)
            ? "Memory capture: unconfirmed"
            : undefined;
    }
    activeMemoryCaptureDrains = () =>
        [...captureByProject.values()].map((capture) => capture.drain);
    function createProjectCapture(first: ExtensionContext): ProjectCapture {
        const latest = { ctx: first };
        /** What kept the latest attempt from its model. A drain that ends pending can have asked none, as while a message
         * rests, and says nothing of it. */
        let obstacle: string | undefined;
        /** The notice of unread text says more than that of a failed extraction, which is not told beside it. */
        let isUnreadTold = false;
        const tell = (notice: string): boolean => {
            if (latest.ctx.hasUI) latest.ctx.ui.notify(notice, "warning");
            return latest.ctx.hasUI;
        };
        /** Shows `notice` where the session that `asked` is the one on the screen. */
        const tellAsked = (asked: MemoryCaptureScope, notice: string): void => {
            // A session can go on in another folder under its id, and the contexts of a
            // session left behind keep answering.
            const ctx = contextInUse;
            if (!ctx?.hasUI) return;
            const shown = captureScope(ctx);
            if (shown?.sessionId === asked.sessionId && shown.projectRoot === asked.projectRoot)
                ctx.ui.notify(notice, "warning");
        };
        const drain = createMemoryCaptureDrain(
            captureClient,
            async (...asked) => {
                const answer = await piMemoryCaptureExecutor(latest.ctx, (record) =>
                    bookUsage(latest.ctx.sessionManager, record),
                )(...asked);
                obstacle = undefined;
                return answer;
            },
            {
                onSettled: (scope, result: MemoryCaptureFlushResult) => {
                    if (result !== "pending") obstacle = undefined;
                    // With capture off nobody has looked whether work is left.
                    if (result === "ready") isUnreadTold = false;
                    setCaptureStatus(
                        latest.ctx,
                        result === "pending"
                            ? `Memory capture: ${obstacle ?? "pending"}`
                            : restingCaptureStatus(
                                  sessionIdFromContext(latest.ctx),
                                  scope.projectRoot,
                              ),
                    );
                },
                onRepeats: (asked, memories, isUnattended, starts) => {
                    info(rejectedRepeatNotice(memories));
                    if (!isUnattended) tellAsked(asked, rejectedRepeatNotice(memories, starts));
                },
                onCorrection: (asked, { notice }, isUnattended) => {
                    info(notice);
                    if (!isUnattended) tellAsked(asked, notice);
                },
                onFailed: ({ sessionId }, error, isLossTold) => {
                    warnFailed(sessionId, "memory capture remains pending:", error);
                    const failed = error instanceof NativeCaptureError ? error : undefined;
                    obstacle = failed?.obstacle;
                    const failure = obstacle ?? captureFailure(sessionId, error);
                    setCaptureStatus(latest.ctx, `Memory capture: ${failure}`);
                    // A message that was given up is tried no more, and its own notice has just said so.
                    if (failed && !isLossTold && !isUnreadTold)
                        noticeFailedExtraction(failed, tell);
                },
                onUnread: (_scope, unread) => {
                    const { config } = resolveCurrentProjectDeps(latest.ctx);
                    noticeUnreadText({ ...unread, config }, (notice) => {
                        isUnreadTold = tell(notice);
                        return isUnreadTold;
                    });
                },
                onGivenUp: (_scope, loss, isUnattended) => {
                    const { config } = resolveCurrentProjectDeps(latest.ctx);
                    const given = [loss, config] as const;
                    log.warn(`${PREFIX} memory capture: ${givenUpNotice(...given)}`);
                    const { hasUI, mode } = latest.ctx;
                    // The next terminal hears of what an unattended call was told. Who runs Pi by scripts alone opens none.
                    if (hasUI && !isUnattended) {
                        latest.ctx.ui.notify(givenUpToast(...given), "warning");
                        noteLossTold(loss);
                    } else if (mode === "print" || mode === "json")
                        console.error(`[eidnara] ${givenUpNotice(...given)}`);
                },
            },
        );
        return { latest, drain };
    }
    /** Model work runs detached from the lifecycle hook that scheduled it. */
    function scheduleMemoryDrain(ctx: ExtensionContext, scope: MemoryCaptureScope): void {
        if (isEnding) return;
        let capture = captureByProject.get(scope.projectRoot);
        if (!capture) {
            capture = createProjectCapture(ctx);
            captureByProject.set(scope.projectRoot, capture);
        }
        capture.latest.ctx = ctx;
        capture.drain.schedule(scope);
    }
    function scheduleMemoryDrainFor(ctx: ExtensionContext, isPrompt: boolean): void {
        try {
            const scope = captureScope(ctx);
            // A prompt behind a notice ends its hold, and a run that an extension started with a message of its own
            // does not. The prompt or run that makes the opening's look claims nothing where the look tells.
            const isTold = scope && toldAtOpening.get(scope.sessionId)?.length;
            if (scope && (isTold ? isPrompt : !holdsQueueForGone(ctx, scope))) {
                scheduleMemoryDrain(ctx, scope);
                endHoldForGone(ctx, scope);
            }
        } catch (error) {
            warnFailed(readableSessionId(ctx), "memory capture drain not scheduled:", error);
        }
        answerReviewClassifierFor(ctx);
    }
    /**
     * The first call of a drain blocks the thread for a moment, so it waits until Pi has drawn its
     * first screen. A session that has just ended handed its batch back, and the daemon gives that
     * out again a second later, or two where it was handed back before: the second drain is for it.
     */
    const DRAINS_AFTER_OPENING_MS = [250, 2_500];
    const openingDrains: ReturnType<typeof setTimeout>[] = [];
    function dropOpeningDrains(): void {
        for (const timer of openingDrains.splice(0)) clearTimeout(timer);
    }
    /** What the one look of a session's opening found, by {@link holdsQueueForGone}: empty once nothing is held. */
    const toldAtOpening = new Map<string, string[]>();
    /**
     * A session that the user deleted in Pi can still have messages in the queue, and a claim hands what waits to a
     * model before the user can type `/eidnara-forget`, which takes them. So what claims first in an opening, its
     * timer, a prompt, a run or a compaction, looks for such a session ahead of its claim. Behind one that is untold
     * it says so and claims nothing, and nothing claims until a prompt has come behind that notice.
     */
    function holdsQueueForGone(ctx: ExtensionContext, scope: MemoryCaptureScope): boolean {
        const looked = toldAtOpening.get(scope.sessionId);
        if (looked) return looked.length > 0;
        // The command deletes nothing in a named daemon or in a run that could not read whose it is, and without a
        // screen nobody could be told.
        const deletesNone =
            daemonSessionDeps.isNamedDaemon === true || loaded.unreadUserFile !== undefined;
        const isTellable = ctx.hasUI && !deletesNone;
        const untold = isTellable
            ? untoldGoneSessions(scope.projectRoot, scope.sessionId, nameIn(scope))
            : [];
        if (untold.length > 0) ctx.ui.notify(goneNotice(untold.length), "warning");
        toldAtOpening.set(scope.sessionId, untold);
        return untold.length > 0;
    }
    /**
     * The prompt reads what waits, as the notice said, so what its opening told of gets its mark where this Pi names a
     * summarizer model. With none, as in an opening that ends with no prompt, no mark is left: the next tells again.
     */
    function endHoldForGone(ctx: ExtensionContext, scope: MemoryCaptureScope): void {
        const { sessionId, projectRoot } = scope;
        const told = toldAtOpening.get(sessionId);
        toldAtOpening.set(sessionId, []);
        try {
            const { config, admission } = resolveCurrentProjectDeps(ctx);
            if (told?.length && !memoryExtractionNotice(config, admission))
                noteGoneTold(projectRoot, sessionId, nameIn({ sessionId, projectRoot }), told);
        } catch (error) {
            warnFailed(sessionId, "sessions whose files are gone not marked as told of:", error);
        }
    }
    /**
     * Reads what an earlier session left in the queue while the user types, so that the first request
     * can carry it. Nothing waits for it, and the drain of the first prompt takes its place. With no
     * summarizer model no text is read, so the opening then asks nothing and starts no daemon.
     */
    function drainMemoryAfterOpening(ctx: ExtensionContext): void {
        dropOpeningDrains();
        // Print and JSON runs have no idle opening before the user types a prompt.
        if (ctx.mode === "print" || ctx.mode === "json") return;
        const drain = () => {
            try {
                const { config, admission } = resolveCurrentProjectDeps(ctx);
                if (memoryExtractionNotice(config, admission)) return;
                const scope = captureScope(ctx);
                if (scope && !holdsQueueForGone(ctx, scope)) scheduleMemoryDrain(ctx, scope);
            } catch (error) {
                warnFailed(readableSessionId(ctx), "memory capture drain not scheduled:", error);
            }
        };
        for (const [at, delay] of DRAINS_AFTER_OPENING_MS.entries()) {
            const timer = setTimeout(() => {
                drain();
                // What a summary took that ended while no Pi had the session open is added with the first look.
                if (at === 0) void bookSummaries(ctx, true);
            }, delay);
            timer.unref?.();
            openingDrains.push(timer);
        }
    }
    // The daemon's per-memory review (`review: memory`, or `apply: propose`) asks the classifier
    // the user tier names; the plugin answers while a session is open and this Pi can call it.
    const reviewClassifier: { latest?: ExtensionContext; pump?: ReviewClassifierPump } = {};
    function answerReviewClassifierFor(ctx: ExtensionContext): void {
        if (isEnding) return;
        try {
            const sessionId = ctx.sessionManager.getSessionId();
            const deps = resolveCurrentProjectDeps(ctx);
            // At a later root the daemon reads the file that this run's start could not, and would hand out work there.
            const isHeldOff = loaded.unreadUserFile && !deps.config.memory.enabled;
            const reviewer = isHeldOff ? undefined : activeReviewer(deps.config);
            const perMemory = reviewer?.review === "memory" || reviewer?.apply === "propose";
            const named = perMemory ? reviewer?.classifier : undefined;
            const classifier = named?.trim();
            if (!sessionId) return;
            if (!deps.projectIdentity || !classifier || !piHasReviewClassifier(ctx, classifier)) {
                reviewClassifier.pump?.stop(sessionId);
                return;
            }
            reviewClassifier.latest = ctx;
            reviewClassifier.pump ??= createReviewClassifierPump(moduleClient, (work, signal) =>
                piReviewClassifierExecutor(reviewClassifier.latest ?? ctx)(work, signal),
            );
            reviewClassifier.pump.start({ sessionId, projectRoot: deps.projectDir, classifier });
        } catch (error) {
            warnFailed(readableSessionId(ctx), "memory review classifier not started:", error);
        }
    }
    /** A turn's checkpoint sends nothing more once `stop` says so. One that Pi goes on behind reads its
     * scope and messages as the turn ends, and sends them if `isNext` still says so behind its waits. */
    type Turn = { stop?: () => boolean; isNext?: () => Promise<boolean>; isLast?: true };
    /** Resolves after bounded daemon calls. Returns the scope whenever capture applies, even when
     * the daemon refused the checkpoint: draining is what frees a full queue. The one that `isLast`
     * asks for the daemon also right behind a start that failed: nobody hands in what it holds
     * later, unless the session is opened again. */
    async function checkpointMemory(
        ctx: ExtensionContext,
        turn?: Turn,
    ): Promise<MemoryCaptureScope | undefined> {
        let scope: MemoryCaptureScope | undefined;
        const sessionId = readableSessionId(ctx);
        try {
            // Every read of the branch offers what was typed: new user entries pair first.
            pairTypedSafely(sessionId, ctx.sessionManager);
            if (sessionId && !turn?.isNext) await typedOffers.get(sessionId);
            // A host can append a user entry while this checkpoint awaits the early offer.
            pairTypedSafely(sessionId, ctx.sessionManager);
            scope = captureScope(ctx);
            if (!scope) return undefined;
            const notBefore = Date.now() - CAPTURE_MAX_AGE_MS;
            const { entries, leaf } = entriesAfter(
                scope.sessionId,
                ctx.sessionManager,
                captureStart(scope.sessionId, ctx.sessionManager),
                notBefore,
            );
            // By then the user can have gone to another branch, or the folder to another project.
            if (turn?.isNext && !(await turn.isNext())) return undefined;
            // The checkpoint ahead of this one can have stored its leaf, and in another project's root.
            const stored = checkpointedLeafBySession.get(scope.sessionId);
            const left = entries.slice(entries.findIndex(({ id }) => id === stored) + 1);
            const offer = { handed: false, maybeStored: false };
            const typed = typedFor(scope.sessionId);
            let messages: Iterable<CaptureMessage> = piCaptureMessages(left, {
                notBefore,
                typed,
            });
            if (turn?.isLast) {
                const held = [...messages];
                if (held.length > 0) moduleClient.endBackoff?.();
                messages = held;
            }
            const input = {
                ...scope,
                offer,
                ...(turn?.stop ? { stop: turn.stop, signal: turnsOver.signal } : {}),
                messages,
            };
            const accepted = await captureCheckpoint(input).catch((error) => {
                // A start or a dial of before the end can fail during it, and the pause behind that refuses this call unsent.
                if (!turn?.isLast || error?.code !== CONNECTION_BACKOFF_CODE) throw error;
                moduleClient.endBackoff?.();
                return captureCheckpoint(input);
            });
            // A disabled daemon wrote nothing; those entries stay ahead of the stored leaf and a
            // refused earlier checkpoint stays unconfirmed.
            if (accepted === "accepted") {
                if (leaf) checkpointedLeafBySession.set(scope.sessionId, leaf);
                unconfirmedCheckpoints.delete(scope.projectRoot);
                // A checkpoint that had nothing to send asked no daemon whose session it is.
                const refused = foreignSessions.get(scope.sessionId);
                if (offer.maybeStored && refused?.projectRoot === scope.projectRoot)
                    foreignSessions.delete(scope.sessionId);
            }
        } catch (error) {
            warnFailed(sessionId, "memory capture checkpoint pending:", error);
            logFact("capture", { event: "pending", ...errorFields(error) }, sessionId);
            if (scope && refusesForeignSession(error)) {
                tellForeignSession(ctx, scope);
                setCaptureStatus(ctx, restingCaptureStatus(scope.sessionId, scope.projectRoot));
            } else {
                if (scope) unconfirmedCheckpoints.add(scope.projectRoot);
                setCaptureStatus(ctx, `Memory capture: ${captureFailure(scope?.sessionId, error)}`);
            }
        }
        return scope;
    }
    async function checkpointAndDrainMemory(ctx: ExtensionContext, turn?: Turn): Promise<void> {
        const scope = await checkpointMemory(ctx, turn);
        if (!scope || turn?.stop?.()) return;
        try {
            // A compaction can be what claims first in an opening, and behind a deletion's notice it claims nothing.
            if (!holdsQueueForGone(ctx, scope)) scheduleMemoryDrain(ctx, scope);
        } catch (error) {
            warnFailed(scope.sessionId, "memory capture drain not scheduled:", error);
        }
    }
    /**
     * The checkpoint of each session's latest turn, which never rejects. One runs at a time, and a
     * later turn takes the place of one that waits. A compaction can run its own checkpoint beside them.
     */
    const turnCheckpoints = new Map<string, Promise<void>>();
    /** Each session switch increments `switches` to signal earlier turn checkpoints to stop. */
    let switches = 0;
    async function checkpointTurn(sessionId: string, ctx: ExtensionContext): Promise<void> {
        // With no route on the present connection the daemon does not serve the session, as while it
        // starts. The checkpoint can then take the time limits of two calls, for which Pi would hold
        // what the user types, so it goes on behind the turn.
        const isAwaited = moduleClient.hasSessionRoute?.(sessionId) !== false;
        const begunAt = switches;
        const stop = () => isEnding || switches !== begunAt;
        const run = async () => {
            // Pi's settle drops the typing events, and a turn's waits can outlast its handler.
            pairTypedSafely(sessionId, ctx.sessionManager);
            const previous = turnCheckpoints.get(sessionId);
            const isNext = async () => {
                await previous;
                await typedOffers.get(sessionId);
                // A later turn's checkpoint reads the entries still on the branch.
                return turnCheckpoints.get(sessionId) === settled;
            };
            try {
                // Both waits come ahead of the call, so that one which has yet to call can give way.
                if (!isAwaited) await checkpointAndDrainMemory(ctx, { stop, isNext });
                else if (await isNext()) await checkpointAndDrainMemory(ctx, { stop });
            } finally {
                // Also a turn with nothing to send settles behind the one before it, which the next turn
                // waits for through this one.
                await previous;
                // A refusal of the start that this checkpoint asked for is queued by now. If the session
                // ends, the next session in the same module instance reports it.
                if (!isEnding) showPendingStartNotices(ctx);
            }
        };
        const checkpoint = run();
        const settled = checkpoint.catch((error) =>
            warnFailed(sessionId, "memory checkpoint of a turn failed:", error),
        );
        turnCheckpoints.set(sessionId, settled);
        if (isAwaited) await checkpoint;
    }
    /** The wait at the end of the run that was stopped last. The end of the session counts it as its own. */
    let stopWait: { began: number; ended: number } | undefined;
    /** Waits for `checkpoint`, once the run is stopped for `endWait.forMs` at most. The checkpoint goes on by itself. */
    async function untilOverdue(checkpoint: Promise<unknown>, run?: AbortSignal): Promise<void> {
        const wait = { began: 0, ended: 0 };
        const overdue = Promise.withResolvers<void>();
        let timer: ReturnType<typeof setTimeout> | undefined;
        const begin = () => {
            wait.began = performance.now();
            timer = setTimeout(overdue.resolve, endWait.forMs);
        };
        if (run?.aborted) begin();
        run?.addEventListener("abort", begin, { once: true });
        try {
            await Promise.race([checkpoint, overdue.promise]);
        } finally {
            run?.removeEventListener("abort", begin);
            clearTimeout(timer);
            wait.ended = performance.now();
            if (run?.aborted) stopWait = wait;
        }
    }

    /**
     * Whether `manager` stands at the last entry that it holds, and the session's file ends in that entry as a whole
     * line. The look reads the file's end alone: the entry's length as Pi writes it, and 64 KiB more for the start of
     * its line.
     */
    function endsInOwnEntry(manager: ExtensionContext["sessionManager"], file: string): boolean {
        const own = manager.getEntries().at(-1);
        if (manager.getLeafId() !== own?.id) return false;
        let fd: number | undefined;
        try {
            fd = openSync(file, "r");
            const { size } = fstatSync(fd);
            const span = Buffer.byteLength(JSON.stringify(own)) + 65_536;
            const tail = Buffer.alloc(Math.min(size, span));
            readSync(fd, tail, 0, tail.length, size - tail.length);
            const lines = tail.toString("utf8").split("\n");
            return lines.pop() === "" && JSON.parse(lines.pop() ?? "").id === own?.id;
        } catch {
            return false;
        } finally {
            if (fd !== undefined) closeSync(fd);
        }
    }
    /**
     * Adds to Pi's totals what a call took that its own messages do not carry, by Pi's door for it. A host without the
     * door, as a Pi before 1.8, gets nothing. Nor does a session that has an answer, and so a file, where the file does
     * not end in the last entry that this Pi holds, or this Pi does not stand at it. Either the file is gone, and Pi's
     * append would make it anew with the entry alone; or another Pi has written behind this one, or a `/tree` has led
     * this one back, and the entry at the older leaf would be where a resume goes on; or the last line was cut, and the
     * entry would join it. Pi's door takes no open file: one that is deleted between this look and Pi's append is made
     * anew with the entry alone.
     */
    function bookUsage(manager: ExtensionContext["sessionManager"], record: UsageRecord): void {
        if (typeof pi.appendUsage !== "function") return;
        const file = manager.getSessionFile?.();
        const isAnswer = (entry: SessionEntry) =>
            entry.type === "message" && entry.message.role === "assistant";
        const isWritten = file !== undefined && manager.getEntries().some(isAnswer);
        if (!isWritten || endsInOwnEntry(manager, file)) pi.appendUsage(record);
    }
    /**
     * Adds to Pi's totals what the daemon's summaries of the session took, by {@link unbookedSummaries}, where Eidnara
     * folds here; an opening asks for a session that has a file alone, since one without has no summary yet. It asks the
     * daemon once and never rejects: a daemon that does not answer in time is asked at the next turn's end or opening.
     * The session's file on disk is the record beside this Pi's own entries, since another Pi can have the session
     * open. It is read only where the entries in memory lack something, and where it is within the reader's bound:
     * past it memory decides, which a second Pi on such a file can add to twice. What another Pi has added shows in
     * this one's totals when the session opens again. The read waits in the session's lane, as
     * {@link FLUSH_STATUS_TIMEOUT_MS} says. Read and append follow with no wait between them.
     */
    async function bookSummaries(ctx: ExtensionContext, isOpening = false): Promise<void> {
        const sessionId = readableSessionId(ctx);
        try {
            const manager = ctx.sessionManager;
            const named = manager.getSessionFile?.();
            const file = named !== undefined && existsSync(named) ? named : undefined;
            if (typeof pi.appendUsage !== "function" || !sessionId || isEnding) return;
            if (!foldsIn(ctx) || (isOpening && !file)) return;
            const { model_usage: usage } = await callDaemonSession(
                daemonSessionDeps,
                // A turn that the user stopped has taken its summaries as well.
                { cwd: ctx.cwd },
                "session.status",
                { method: "session.status", session_id: sessionId },
                FLUSH_STATUS_TIMEOUT_MS,
            );
            // The daemon runs a `google-antigravity` name under Pi's `google`, and an `openai` one under its Codex login
            // first. The price is that first login's, also where the run took the other one.
            const lacking = (held: readonly unknown[]) =>
                unbookedSummaries(usage, sessionId, held, (model) =>
                    listedModels(ctx, piModelRefToCanonical(model)).at(0),
                );
            const own = manager.getEntries();
            let records = lacking(own);
            if (records.length > 0 && file && statSync(file).size <= MAX_PARENT_BYTES) {
                // An entry of this Pi whose line the file has lost still stands for what it added.
                const all = [...parentEntries(file), ...own].map((one) => [one?.id, one] as const);
                records = lacking([...new Map(all).values()]);
            }
            for (const record of records) bookUsage(manager, record);
        } catch (error) {
            warnFailed(sessionId, "summaries not added to Pi's totals:", error);
        }
    }

    pi.on("agent_end", async (event, ctx) => {
        // A compaction offered during the previous run has committed or failed by now.
        const ended = sessionIdFromContext(ctx) ?? "";
        offered.delete(ended);
        try {
            // For `/eidnara-forget`, which finds a session that the user deleted by its file.
            const [projectRoot, sessionFile] = [
                rootOfProject(ctx),
                ctx.sessionManager.getSessionFile?.(),
            ];
            if (ended && projectRoot && sessionFile)
                noteOpened({
                    sessionId: ended,
                    projectRoot,
                    sessionFile,
                    name: nameIn({ sessionId: ended, projectRoot }),
                });
        } catch (error) {
            warnFailed(ended, "session file not noted:", error);
        }
        // While no daemon serves the session its status would take the call's whole time, so the next end asks.
        const isServed = moduleClient.hasSessionRoute?.(ended) !== false;
        const turnsEnd = Promise.all([checkpointTurn(ended, ctx), isServed && bookSummaries(ctx)]);
        await untilOverdue(turnsEnd, ctx.signal);
        // A run that ended in an error or an abort is Pi's to retry or recover; the eviction
        // waits for an `agent_end` that closes a completed run.
        const last = (event as { messages?: unknown[] }).messages?.at(-1);
        const stop = (last as { stopReason?: unknown } | undefined)?.stopReason;
        if (stop !== "error" && stop !== "aborted") scheduleEviction(ctx);
    });

    /** Sessions whose eviction `ctx.compact()` is running. */
    const evicting = new Set<string>();
    /**
     * Sessions whose `session_before_compact` answered with an eviction that has not committed:
     * Pi appends whatever each answered compaction carries, so only one is offered at a time.
     */
    const offered = new Set<string>();
    /**
     * Per session, Pi's consecutive refusals of the scheduled eviction and the completed
     * `agent_end`s left to skip: Pi shows each refusal as a failed compaction, so the retries
     * back off, doubling up to every 32nd `agent_end`, until one commits.
     */
    const refusals = new Map<string, { count: number; skip: number }>();
    const MAX_REFUSAL_SKIP = 32;
    /**
     * Per session, the summary of an eviction that answered a `/compact` with instructions, until
     * that compaction has ended.
     */
    const unusedInstructions = new Map<string, string>();
    /** Per session, the timer of a notice that waits for Pi to end the compaction it is about. */
    const compactNotices = new Map<string, ReturnType<typeof setTimeout>>();
    const COMPACT_NOTICE_POLL_MS = 50;
    /**
     * Shows the notice once Pi has ended the compaction it has just committed. Pi's TUI clears the
     * chat at that end, which comes behind every extension's handler of the commit. Where a queued
     * message starts a run at once, the notice comes after that run.
     */
    function notifyAfterCompaction(sessionId: string, ctx: ExtensionContext, waitMs = 0): void {
        clearTimeout(compactNotices.get(sessionId));
        const timer = setTimeout(() => {
            compactNotices.delete(sessionId);
            let idle: boolean;
            try {
                idle = ctx.isIdle();
            } catch {
                // The session was replaced.
                return;
            }
            if (idle) notifyUnusedCompactInstructions(sessionId, ctx);
            else notifyAfterCompaction(sessionId, ctx, COMPACT_NOTICE_POLL_MS);
        }, waitMs);
        compactNotices.set(sessionId, timer);
    }
    pi.on("session_compact", async (event, ctx) => {
        const sessionId = sessionIdFromContext(ctx);
        if (!sessionId) return;
        offered.delete(sessionId);
        // An eviction Pi committed on its own path ends the scheduled call's backoff too.
        if (event.fromExtension) refusals.delete(sessionId);
        const evicted = unusedInstructions.get(sessionId);
        unusedInstructions.delete(sessionId);
        // The event names the first entry that holds the summary, which an older eviction can be.
        if (
            evicted !== undefined &&
            piTransform.committedEviction(sessionId, ctx.sessionManager) === evicted
        )
            notifyAfterCompaction(sessionId, ctx);
    });
    // A compaction that ended without a commit leaves its eviction free to be offered again.
    pi.on("session_compact_failed", (_event, ctx) => {
        const sessionId = sessionIdFromContext(ctx);
        if (!sessionId) return;
        offered.delete(sessionId);
        unusedInstructions.delete(sessionId);
    });
    // What was refused can be off the branch now. The next request says whether it still is so.
    pi.on("session_tree", (_event, ctx) => {
        const sessionId = sessionIdFromContext(ctx);
        if (sessionId) {
            refusedNotices.delete(sessionId);
            refusedSessions.delete(sessionId);
        }
    });
    /**
     * The eviction runs once the agent is idle: `ctx.compact()` aborts a running turn, so it
     * starts after `agent_end` returns and only with no queued message. It is due while the
     * acknowledged boundary is on the branch and no compaction has evicted through it; a refusal
     * leaves it due for a later `agent_end`.
     */
    function scheduleEviction(ctx: ExtensionContext): void {
        const sessionId = sessionIdFromContext(ctx);
        if (compactionOff || !sessionId || evicting.has(sessionId)) return;
        const due = () =>
            foldsIn(ctx) &&
            piTransform.eviction(sessionId, ctx.sessionManager, 0, "unasked") !== undefined;
        if (!due()) return;
        const refused = refusals.get(sessionId);
        if (refused && refused.skip > 0) {
            refused.skip -= 1;
            return;
        }
        setTimeout(() => {
            try {
                if (
                    evicting.has(sessionId) ||
                    offered.has(sessionId) ||
                    !ctx.isIdle() ||
                    ctx.hasPendingMessages() ||
                    !due()
                )
                    return;
                evicting.add(sessionId);
                ctx.compact({
                    onComplete: () => {
                        evicting.delete(sessionId);
                        refusals.delete(sessionId);
                    },
                    onError: (error) => {
                        evicting.delete(sessionId);
                        offered.delete(sessionId);
                        const count = (refusals.get(sessionId)?.count ?? 0) + 1;
                        const skip = Math.min(2 ** (count - 1) - 1, MAX_REFUSAL_SKIP - 1);
                        refusals.set(sessionId, { count, skip });
                        info(`eviction deferred: ${error.message}`);
                    },
                });
            } catch (error) {
                // A session replaced or shut down since `agent_end` keeps its eviction due.
                evicting.delete(sessionId);
                warnFailed(sessionId, "eviction deferred:", error);
            }
        }, 0);
    }

    // `tool_execution_start` exposes `event.args` before tool output.
    pi.on("tool_execution_start", async (event, ctx) => {
        try {
            const sessionId = ctx.sessionManager.getSessionId();
            if (event.toolName === "todowrite") {
                const todoArgs = event.args as { todos?: unknown } | undefined;
                const toolCallId =
                    typeof (event as { toolCallId?: unknown }).toolCallId === "string"
                        ? (event as { toolCallId: string }).toolCallId
                        : undefined;
                capturePiTodowriteArgsIfCompatible({
                    sessionId,
                    todos: todoArgs?.todos,
                    todowriteEnabled,
                    todoOverlay,
                    toolCallId,
                });
            }
        } catch (err) {
            // The `tool_execution_start` handler ignores failures to avoid interrupting tool execution.
            log(
                `tool_execution_start hook failed (continuing): ${err instanceof Error ? err.message : String(err)}`,
            );
        }
    });

    /**
     * Whether the daemon can make no summary for a session of this Pi now: it has no copy of Pi to run, or refuses the first
     * model of the chain for its key or its address. It says so as it opens a route, and a route outlasts the answer. So
     * this opens one for the question, of no session. Without an answer in time the last one stands.
     */
    async function foldsNothingNow(ctx: ExtensionContext): Promise<boolean> {
        try {
            await callDaemonSession(
                daemonSessionDeps,
                { cwd: ctx.cwd },
                "session.status",
                { method: "session.status", session_id: RUNNER_QUESTION },
                FLUSH_STATUS_TIMEOUT_MS,
            );
        } catch (error) {
            warnFailed(readableSessionId(ctx), "the daemon's copy of Pi not asked for:", error);
        } finally {
            // The next question opens one anew, also where this one's opens only now.
            await moduleClient.forgetRoute(RUNNER_QUESTION, resolveProjectRootDirectory(ctx.cwd));
        }
        return isUnfolded;
    }

    /**
     * What the daemon says of the session's last try for a summary: whether each model failed for a cause that waits for
     * the user, and whether a run that can still bring one is under way. Without an answer it is neither.
     */
    async function lastTry(ctx: ExtensionContext, sessionId: string) {
        try {
            const status = await callDaemonSession(
                daemonSessionDeps,
                { cwd: ctx.cwd },
                "session.status",
                { method: "session.status", session_id: sessionId },
                FLUSH_STATUS_TIMEOUT_MS,
            );
            return {
                isRefused: isChainRefused(status),
                isOver: isSummaryRunAlive(status) === false,
            };
        } catch (error) {
            warnFailed(sessionId, "the last try for a summary not asked for:", error);
            return { isRefused: false, isOver: false };
        }
    }

    /** Whether no summary of the session is to come before the user has done something, and none is being made. */
    async function isRefusedNow(ctx: ExtensionContext, sessionId = ""): Promise<boolean> {
        const { isRefused, isOver } = await lastTry(ctx, sessionId);
        return isRefused && isOver;
    }

    pi.on("session_before_compact", async (event, ctx) => {
        await checkpointAndDrainMemory(ctx);
        const sessionId = sessionIdFromContext(ctx);
        // Pi's compaction proceeds wherever the context handler leaves folding to Pi, except
        // for the plugin's own eviction, which always commits the plugin's result or cancels.
        const ownEviction = sessionId !== undefined && evicting.has(sessionId);
        // Other extensions can change the event, and a throw here loses the answer, so the two
        // fields the answer needs are read as own data. Pi only displays the count.
        const reason = readOwnDataProperty(event, "reason");
        const tokens = readOwnDataProperty(
            readOwnDataProperty(event, "preparation"),
            "tokensBefore",
        );
        if (reason === "overflow") logFact("overflow", {}, sessionId);
        let answer = await handlePiSessionBeforeCompact({
            compactionOff: compactionOff || (!ownEviction && !foldsIn(ctx)),
            // An overflow proceeds whether or not the last pass folded: the provider refused
            // the served array, so Pi shrinks it to fit the window. After a pass that did not fold,
            // a threshold compaction proceeds only for a session with no Eidnara compaction; over
            // one it cancels, so the fail-open array keeps m0.
            handBack:
                !compactionOff &&
                !ownEviction &&
                sessionId !== undefined &&
                (reason === "overflow" ||
                    (piTransform.folds(sessionId) === false &&
                        !piTransform.committedEviction(sessionId, ctx.sessionManager))),
            eviction: () =>
                sessionId && !offered.has(sessionId)
                    ? piTransform.eviction(
                          sessionId,
                          ctx.sessionManager,
                          typeof tokens === "number" ? tokens : 0,
                          reason === "overflow" ? "overflow" : "asked",
                      )
                    : undefined,
        });
        // Nobody but Pi can make room in such a session. Where Eidnara had folded it before, Pi goes on from its latest summary.
        if (
            answer &&
            "cancel" in answer &&
            !ownEviction &&
            ((await foldsNothingNow(ctx)) || (await isRefusedNow(ctx, sessionId)))
        ) {
            info(
                "session_before_compact: native Pi compaction proceeds while the daemon can make no summary",
            );
            answer = undefined;
        }
        if (sessionId && answer && "compaction" in answer) offered.add(sessionId);
        // Pi gives the plugin's own eviction the reason of a typed /compact.
        const cancelsAsked =
            answer !== undefined && "cancel" in answer && reason === "manual" && !ownEviction;
        // Only a compaction of Pi's own takes what Eidnara refuses out of the session. The daemon deletes the session's
        // summaries at the next request that it takes in, so it is for the user to say. One that Pi begins at its
        // threshold stays cancelled.
        const mayLeaveToPi =
            cancelsAsked && sessionId !== undefined && refusedSessions.has(sessionId);
        const said = mayLeaveToPi ? await askWhetherLeftToPi(event, ctx) : undefined;
        if (said === "Yes") answer = undefined;
        try {
            if (sessionId) unusedInstructions.delete(sessionId);
            // Pi hands on whatever a caller of its `compact()` passed, on an event other extensions
            // can change. A compaction Pi starts itself has no instructions.
            const given: unknown = event.customInstructions ?? "";
            const interrupted = event.signal?.aborted === true;
            if (answer && !interrupted && typeof given === "string") {
                if (given.trim() === "") {
                    if (cancelsAsked && said !== "No" && ctx.hasUI)
                        ctx.ui.notify(
                            mayLeaveToPi ? COMPACT_UNANSWERED_NOTICE : COMPACT_CANCELLED_NOTICE,
                            "info",
                        );
                } else if ("cancel" in answer) notifyUnusedCompactInstructions(sessionId, ctx);
                else if (sessionId) unusedInstructions.set(sessionId, answer.compaction.summary);
            }
        } catch (error) {
            // Pi drops the answer of a hook that throws and compacts by itself.
            warnFailed(sessionId, "/compact notice not shown:", error);
        }
        return answer;
    });

    const servesTags = (ctx: unknown): boolean => {
        if (reduceOff) return false;
        const sessionId = sessionIdFromContext(ctx);
        return sessionId !== undefined && taggedSessions.has(sessionId);
    };
    const stripStream = (
        type: string,
        event: { message: unknown; assistantMessageEvent?: unknown },
        ctx: unknown,
    ) => {
        try {
            if (servesTags(ctx)) stripStreamedTags(event);
        } catch (err) {
            warnFailed(readableSessionId(ctx), `${type}: stripStreamedTags threw:`, err);
        }
    };
    pi.on("message_start", (event, ctx) => stripStream("message_start", event, ctx));
    pi.on("message_update", (event, ctx) => stripStream("message_update", event, ctx));

    // Mutating `event.message` changes the message persisted by `sessionManager.appendMessage`.
    // Unstripped prefixes appear in assistant responses in Pi's UI.
    pi.on("message_end", async (event, ctx) => {
        try {
            const msg = event.message as unknown;
            if (servesTags(ctx) && msg !== null && typeof msg === "object") {
                stripTagPrefixFromAssistantMessage(msg as { role: string; content: unknown });
            }
        } catch (err) {
            warnFailed(
                readableSessionId(ctx),
                "message_end: stripTagPrefixFromAssistantMessage threw:",
                err,
            );
        }

        // `tool_execution_start` fires only for tools registered with Pi.
        // Reading the assistant message at message_end also captures unregistered todowrite-shaped tools.
        try {
            const sm = ctx.sessionManager as
                | { getSessionId?: () => string | undefined }
                | undefined;
            const sessionId = sm?.getSessionId?.();
            if (typeof sessionId !== "string" || sessionId.length === 0) return;
            if (event.message.role === "assistant")
                piTransform.settle(sessionId, ANSWERS.has(event.message.stopReason));
            capturePiTodowriteMessageIfCompatible({
                sessionId,
                message: event.message,
                todowriteEnabled,
                todoOverlay,
            });
        } catch (err) {
            warnFailed(
                readableSessionId(ctx),
                "message_end: synthetic todowrite capture failed:",
                err,
            );
        }
    });

    function sessionIdFromContext(ctx: unknown): string | undefined {
        const sm = (
            ctx as {
                sessionManager?: { getSessionId?: () => string | undefined };
            }
        ).sessionManager;
        const sessionId = typeof sm?.getSessionId === "function" ? sm.getSessionId() : undefined;
        return typeof sessionId === "string" && sessionId.length > 0 ? sessionId : undefined;
    }

    /** Pi throws on a context it has replaced, and what logs a failure must not fail itself. */
    function readableSessionId(ctx: unknown): string | undefined {
        try {
            return sessionIdFromContext(ctx);
        } catch {
            return undefined;
        }
    }

    // Clears one session's prompt state and closes its routes on both daemon transports; a closed route reopens on the session's next call, so no durable state is lost.
    // The kernel transport is shared per connection file, and a session that `/cd`s across projects with distinct connection files holds routes on each, so every project config this process has resolved is released.
    function releaseSessionResources(sessionId: string): void {
        commandLifetimes.end(sessionId);
        checkpointedLeafBySession.delete(sessionId);
        foreignSessions.delete(sessionId);
        branchIndexes.delete(sessionId);
        piTransform.clearSession(sessionId);
        taggedSessions.delete(sessionId);
        overLimitNoticed.delete(sessionId);
        uncompactedNoticed.delete(sessionId);
        bareNoticed.delete(sessionId);
        pipedFileNoticed.delete(sessionId);
        refusedNoticed.delete(sessionId);
        unwrittenNoticed.delete(sessionId);
        refusedNotices.delete(sessionId);
        refusedSessions.delete(sessionId);
        stateNoticed.delete(sessionId);
        unresolvedNoticed.delete(sessionId);
        refusedModelsNoticed.delete(sessionId);
        offered.delete(sessionId);
        refusals.delete(sessionId);
        clearPiSystemPromptSession(sessionId);
        moduleClient.closeSession?.(sessionId);
        for (const deps of projectDepsByDir.values()) {
            closeKernelSession(deps.config, sessionId);
        }
    }

    // `/reload` tears down extensions and re-runs the default export.
    pi.on("session_shutdown", async (event, ctx) => {
        startNoticeContext = undefined;
        isEnding = true;
        dropOpeningDrains();
        contextInUse = undefined;
        const overdue = new Promise<void>((resolve) => {
            endOverdue.signal.addEventListener("abort", () => resolve(), { once: true });
        });
        const now = performance.now();
        const isOneWait = stopWait !== undefined && now - stopWait.ended <= STOP_TO_END_MS;
        const waited = stopWait && isOneWait ? now - stopWait.began : 0;
        const isTerminalQuit = event.reason === "quit" && ctx.mode === "tui";
        const firstStartMs = isTerminalQuit ? FIRST_START_TERMINAL_END_MS : FIRST_START_END_MS;
        const forFirstStart = moduleClient.awaitsFirstStart?.() ? firstStartMs : 0;
        const deadline = setTimeout(
            () => endOverdue.abort(new Error("the session ended ahead of the daemon's answer")),
            Math.max(0, endWait.forMs + forFirstStart - waited),
        );
        // Closing cancels the model work in flight and hands its lease back. It comes ahead of the
        // waits below, so that a claim which is answered during one of them starts no model call.
        const closed = Promise.all([
            ...[...captureByProject.values()].map(({ drain }) => drain.close()),
            reviewClassifier.pump?.close(),
        ]);
        for (const timer of compactNotices.values()) clearTimeout(timer);
        compactNotices.clear();
        unusedInstructions.clear();
        turnsOver.abort(new Error("the session ended ahead of the daemon's answer"));
        // The checkpoint awaits the session's early offer; the runtime's typed input ends here.
        await checkpointMemory(ctx, { isLast: true });
        typingBySession.clear();
        // The disconnect below waits until each lease is handed back. One that is not by the deadline runs out at the
        // daemon, and a call behind the end of the client begins nothing.
        await Promise.race([closed, overdue]);
        // Long-lived Pi processes can reinitialize the extension after `session_shutdown`, so the handler clears per-session state.
        try {
            const sessionId = sessionIdFromContext(ctx);
            if (sessionId) {
                releaseSessionResources(sessionId);
                // A reload re-creates the extension for the same live session, and no `fork` start event follows to isolate it again, so its fork tokens must survive. Every other reason ends this runtime's use of the session.
                if (event.reason !== "reload") forgetPiSessionKernelTokens(sessionId);
            }
        } catch {
            // best-effort cleanup
        }
        // `session_shutdown` ends this runtime: the next runtime builds its own client from its own configuration, so the transport this one dialed is torn down here or its socket, poller, and ring mappings stay cached for the process lifetime.
        moduleClient.end();
        lifetime.abort();
        // The memory tools have a transport of their own on the same connection, which would hold it open, and a call of
        // theirs that waits for a start check would dial behind the close.
        // The next runtime can need the place that this one has at the daemon, so it begins behind the close,
        // which has bounds of its own and does not fail. Behind a quit none begins.
        disconnectKernelTransports();
        const disconnected = closeProcessHostClients();
        await (event.reason === "quit" ? Promise.race([disconnected, overdue]) : disconnected);
        clearTimeout(deadline);
        // `session_shutdown` with reason `reload` fires before `/reload` re-imports the extension.
        clearPiEidnaraActive();
        if (event.reason === "reload")
            delete (globalThis as Record<symbol, unknown>)[PI_NAME_WARNINGS_SHOWN];
    });

    // Each session swap releases the outgoing session's prompt state and daemon routes, or the process retains them for its lifetime.
    pi.on("session_before_switch", async (_event, ctx) => {
        // A timer that fires behind this would open the route of the session again. Where another
        // extension cancels the switch, the session's next prompt claims.
        dropOpeningDrains();
        try {
            const outgoingSessionId = sessionIdFromContext(ctx);
            if (outgoingSessionId) {
                reviewClassifier.pump?.stop(outgoingSessionId);
                // A turn's checkpoint sends nothing more: the session's shutdown makes one. Where the switch
                // is cancelled, the next prompt offers its entries.
                switches += 1;
                // Closing the routes would refuse an early offer still in flight. The typed input
                // stays: the run may end after the switch, and another extension may cancel it.
                await typedOffers.get(outgoingSessionId);
                releaseSessionResources(outgoingSessionId);
            }
        } catch {
            // Releasing the outgoing session is best effort; the switch itself must proceed.
        }
    });
    return true;
}

/**
 * The session model as the capture hint, `provider/id`. A Pi virtual model routes each request
 * to a physical model, so it names no model a capture can run and gives no hint.
 */
function captureModelHint(model: ExtensionContext["model"]): string | undefined {
    return model && !isVirtualModel(model) ? `${model.provider}/${model.id}` : undefined;
}
