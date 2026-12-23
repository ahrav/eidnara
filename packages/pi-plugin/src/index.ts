/**
 * Pi loads this extension once per session from `pi.extensions`.
 *
 * Session state lives in the Rust daemon; this entry reaches it through `HostModuleTransport`.
 * The extension retains per-session state in process memory: UI state, the task-list snapshot, the system prompt hash, and until the runtime shuts down the typed-input state (the waiting events, and at most 1,024 paired texts and 1,024 unwritten records a session).
 *
 * `loadPiConfig()` reads project config from `$cwd/.eidnara/eidnara.jsonc` and user config from `~/.config/eidnara/eidnara.jsonc`.
 * `loadPiConfig()` uses schema defaults when neither config file exists.
 */

import { statSync } from "node:fs";
import { resolve } from "node:path";
import {
    type AssistantMessage,
    getCurrentSystemPrompt,
    isContextOverflow,
} from "@earendil-works/pi-ai";
import type {
    BuildSystemPromptOptions,
    ExtensionAPI,
    ExtensionContext,
    SessionEntry,
    SessionMessageEntry,
} from "@earendil-works/pi-coding-agent";
import { isCompactionEnabled } from "@eidnara/opencode/config/agent-disable";
import { resolveEidnaraUserConfigPath } from "@eidnara/opencode/config/config-paths";
import {
    type ContextResearcherConfig,
    type EidnaraConfig,
    shownFilePath,
    UnknownConfigKeyError,
} from "@eidnara/opencode/config/schema/eidnara";
import {
    limitsUsage,
    mayRefuseLength,
} from "@eidnara/opencode/features/context/overflow-detection";
import {
    resolveProjectIdentityForSession,
    resolveProjectRootDirectory,
} from "@eidnara/opencode/features/context/project-identity";
import { setEidnaraReduceRegisteredGlobally } from "@eidnara/opencode/hooks/context/eidnara-reduce-availability";
import { closeKernelSession } from "@eidnara/opencode/hooks/context/kernel-transport";
import {
    configureManagedDemandStart,
    createHostModuleClient,
    createLazyManagedDemandStart,
    type HostModuleClient,
} from "@eidnara/opencode/hooks/context/module-transport";
import { normalizeTodoStateJson } from "@eidnara/opencode/hooks/context/todo-view";
import { readOwnDataProperty } from "@eidnara/opencode/hooks/context/transform-capture";
import { OVER_LIMIT_NOTICE } from "@eidnara/opencode/hooks/context/transform-session-client";
import { BoundedSessionMap } from "@eidnara/opencode/shared/bounded-session-map";
import { setHarness } from "@eidnara/opencode/shared/harness";
import { piModelRefToCanonical } from "@eidnara/opencode/shared/harness-provider-map";
import { createStartRefusalAnnouncer } from "@eidnara/opencode/shared/host-lifecycle/start-notice";
import { log } from "@eidnara/opencode/shared/logger";
import {
    CAPTURE_MAX_AGE_MS,
    createMemoryCaptureCheckpoint,
    createMemoryCaptureDrain,
    type MemoryCaptureDrain,
    type MemoryCaptureFlushResult,
    type MemoryCaptureScope,
    memoryAutoCaptureEnabled,
    memoryExtractionNotice,
    type PiTypedRecordData,
    piCaptureMessages,
    piMessageText,
    piTypedRecord,
    piTypedRecordData,
    TYPED_RECORD,
} from "@eidnara/opencode/shared/memory-capture";
import {
    createReviewClassifierPump,
    type ReviewClassifierPump,
} from "@eidnara/opencode/shared/memory-review-classifier";
import {
    createPromptSurfaceRuntime,
    promptSurfaceWireFields,
} from "@eidnara/opencode/shared/prompt-surface-runtime";
import { readRegularFileSync } from "@eidnara/opencode/shared/regular-file";
import { resolveFallbackChain } from "@eidnara/opencode/shared/resolve-fallbacks";

import { handlePiCloneSessionStart } from "./clone-inheritance";
import type { DaemonSessionDeps } from "./commands/daemon-session-routes";
import { type PiContextResearcherConfig, registerCtxAugCommand } from "./commands/eidnara-aug";
import { registerCtxFlushCommand } from "./commands/eidnara-flush";
import { registerEidnaraMemoryMarkCommand } from "./commands/eidnara-memory-mark";
import { registerCtxRecompCommand } from "./commands/eidnara-recomp";
import { registerCtxStatusCommand } from "./commands/eidnara-status";
import { registerCtxWrapupCommand } from "./commands/eidnara-wrapup";
import { registerCtxStatusEntryRenderer } from "./commands/pi-command-utils";
import { type LoadPiConfigResult, loadPiConfig } from "./config";
import { createPiKernelClientResolver, forgetPiSessionKernelTokens } from "./kernel-client-pi";
import { isVirtualModel, piMemoryCaptureExecutor } from "./memory-capture-native";
import { piHasReviewClassifier, piReviewClassifierExecutor } from "./memory-review-classifier";
import { resolvePiWindowGeometry } from "./pi-context-limit";
import { createPiRustToolBackends } from "./rust-tool-backends";
import { registerStatusLine } from "./status-line";
import { stripStreamedTags } from "./stream-tag-strip";
import { stripTagPrefixFromAssistantMessage } from "./strip-tag-prefix";
import {
    configurePiSubagentExtensions,
    EIDNARA_PI_SUBAGENT_ENV,
    isOmpHostProcess,
} from "./subagent-runner";
import { clearPiSystemPromptSession, observePiSystemPrompt } from "./system-prompt";
import { registerEidnaraTools } from "./tools";
import {
    parseTodos,
    registerTodoOverlay,
    registerTodoStateLifecycle,
    rememberTodowriteToolCallTodos,
    setTodoSnapshot,
} from "./tools/todo-view-pi";
import { PiBranchIndex, type PiBranchReader } from "./transform/pi-branch";
import { cacheWarmedAt, piPassFields, projectRelativeDirectory } from "./transform/pi-pass-inputs";
import { createPiTransform, type PiEviction } from "./transform/pi-transform";

const PREFIX = "[eidnara][pi]";
/**
 * The Pi `context` handler folds history through the daemon's window protocol and serves
 * `§N§` tags, so the compaction setting decides whether Eidnara owns compaction on Pi.
 */
export const PI_TRANSFORM_AVAILABLE: boolean = true;
const startRefusals = createStartRefusalAnnouncer(() => process.env);
const pendingStartNotices: string[] = [];
startRefusals.listen((notice) => {
    log(`[eidnara] ${notice}`);
    pendingStartNotices.push(notice);
});
const managedDemandStart = createLazyManagedDemandStart({
    declaringModuleUrl: import.meta.url,
    parentPackageName: "@eidnara/pi",
    onRefusal: (reason, remediation) => startRefusals.refused(reason, remediation),
    onStorageUnavailable: () => startRefusals.storageUnavailable(),
});

/** Daemon start refusals stay queued through hooks without a UI and show at the first hook that has one. */
export function showPendingStartNotices(ctx: Pick<ExtensionContext, "ui" | "hasUI">): void {
    if (!ctx.hasUI || pendingStartNotices.length === 0) return;
    try {
        while (pendingStartNotices.length > 0) {
            ctx.ui.notify(pendingStartNotices[0] as string, "warning");
            pendingStartNotices.shift();
        }
    } catch (error) {
        // Pi throws on a context it has replaced. The notice waits for the next one, and the hook goes on.
        warn("notice not shown:", error);
    }
}

const PI_RELOAD_RETRY = "Run /reload after fixing the file (/reload-plugins in OMP).";
const PI_RESTART_RETRY = "Restart Pi after fixing the file to retry loading it.";
const PI_RERUN_RETRY = "Run the command again after fixing the file to retry loading it.";

/**
 * The configuration notice stays in this run's `session_start` handler: `pendingStartNotices` has
 * module scope, and the configuration refusal belongs to the `pi` instance that registered the
 * handler. The handler calls `showPendingStartNotices` on each `session_start`, even after it has
 * reported the configuration refusal.
 */
function announceConfigRefusal(
    pi: ExtensionAPI,
    error: UnknownConfigKeyError,
    firstFactoryRun: boolean,
): void {
    const refusal = `Eidnara is off: ${error.message}`;
    log.error(`${PREFIX} ${refusal} ${PI_RELOAD_RETRY}`);
    let reported = false;
    pi.on("session_start", (_event, ctx) => {
        showPendingStartNotices(ctx);
        if (reported) return;
        // `ctx.mode` evaluates to `undefined` in OMP.
        const mode: ExtensionContext["mode"] | undefined = ctx.mode;
        if (ctx.hasUI) {
            reported = true;
            ctx.ui.notify(
                `${refusal} ${mode === "rpc" ? PI_RESTART_RETRY : PI_RELOAD_RETRY}`,
                "warning",
            );
        } else if (firstFactoryRun && (mode === "print" || mode === "json" || mode === undefined)) {
            // stdout carries print output and the JSON event stream.
            reported = true;
            console.error(`[eidnara] ${refusal} ${PI_RERUN_RETRY}`);
        }
    });
}

/** Module instances share the `globalThis` flag across `/reload`, so Pi shows the home-directory warning at most once per process. */
const PI_HOME_NOTICE_SHOWN = Symbol.for("eidnara.pi.home-notice-shown");

function notifyHomeDirectorySession(
    ctx: ExtensionContext,
    deps: { projectIdentity: string; config: EidnaraConfig },
): void {
    if (deps.projectIdentity || !deps.config.memory.enabled) return;
    const configPath = resolveEidnaraUserConfigPath();
    const file =
        configPath === undefined
            ? "$XDG_CONFIG_HOME/eidnara/eidnara.jsonc"
            : shownFilePath(configPath);
    const mode: ExtensionContext["mode"] | undefined = ctx.mode;
    ctx.ui.notify(
        "Eidnara has no project for this session: its project root is your home directory, and the " +
            "home directory is a project only when your user config allows it. Pi skips its own turn " +
            "checkpoint and memory extraction for this session, and the eidnara_search, eidnara_memory " +
            "and eidnara_note tools refuse to run. When Eidnara compaction is on, its passes still " +
            "reach the daemon. To give this session a project, set " +
            `"allow_home_project": true in ${file}, then ${mode === "tui" ? "run /reload" : "restart Pi"}.`,
        "warning",
    );
    (globalThis as Record<symbol, unknown>)[PI_HOME_NOTICE_SHOWN] = true;
}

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
 * recovery.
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

const COMPACT_INSTRUCTIONS_UNUSED_NOTICE =
    "Eidnara manages this session's context, so the instructions you gave /compact were not used.";

/**
 * Tells the user that the instructions given to `/compact` were not used: neither an eviction nor
 * a cancel reads them. A failure is logged and never thrown, since Pi drops the answer of a hook
 * that throws and compacts by itself.
 */
function notifyUnusedCompactInstructions(ctx: Pick<ExtensionContext, "ui" | "hasUI">): void {
    info("the instructions given to /compact were not used");
    try {
        if (ctx.hasUI) ctx.ui.notify(COMPACT_INSTRUCTIONS_UNUSED_NOTICE, "warning");
    } catch (error) {
        warn("unused /compact instructions notice not shown:", error);
    }
}

/** A rejected request as Pi's text gives it: a status ahead of the body, or Bedrock's name for 400. */
const REJECTED_REQUEST_TEXT = /^[^{]{0,80}?\b(?:400|413|422)\b|^Validation error:/i;
/** Status 429 ahead of the body, and not the end of a count such as 213,429. */
const USAGE_LIMIT_TEXT = /^[^{\d]{0,80}429\b/;

/**
 * Whether an answer can be the provider's refusal of its request for length. Beside an error, that
 * is an answer cut off short of the model's own output limit: a full window leaves no more room,
 * and Pi compacts and asks again. An answer that ended by itself is none, whatever its usage, and
 * neither is one that used up the output limit.
 */
function refusesLength(
    message: AssistantMessage,
    models: Pick<ExtensionContext["modelRegistry"], "find">,
): boolean {
    if (message.stopReason === "length") {
        // The model that answered: a virtual selection has other limits.
        const model = models.find(message.provider, message.model);
        return model !== undefined && message.usage.output < model.maxTokens;
    }
    if (message.stopReason !== "error") return false;
    const text = message.errorMessage ?? "";
    // Pi's own detector takes a quota's "token limit exceeded" for a length, so use is ruled out first.
    if (limitsUsage(text, USAGE_LIMIT_TEXT.test(text) ? 429 : undefined)) return false;
    const status = REJECTED_REQUEST_TEXT.test(text) ? 400 : undefined;
    return isContextOverflow(message) || mayRefuseLength(text, status);
}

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

function info(message: string, data?: unknown): void {
    log(`${PREFIX} ${message}`, data);
}

function warn(message: string, data?: unknown): void {
    log(`${PREFIX} WARN ${message}`, data);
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

export const __test = {
    logPiConfigLoad,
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

/** Returns `true` once every hook, tool, and command is registered; `false` when configuration disables the runtime. */
async function startPiEidnaraRuntime(pi: ExtensionAPI, firstFactoryRun: boolean): Promise<boolean> {
    // The boot project affects only initial config loading and logging.
    // Identity and path resolution use `ctx.cwd` for each hook and command, so cwd switches follow the active project without reloading config.
    // Project config lives at `<root>/.eidnara/`, so a nested start directory resolves to the checkout root the daemon routes also bind.
    const projectDir = resolveProjectRootDirectory(process.cwd());
    // Invalid config fields use defaults per key.
    //
    // `warn()` surfaces invalid-config warnings to users.
    let loaded: LoadPiConfigResult;
    try {
        loaded = loadPiConfig({ cwd: projectDir });
    } catch (error) {
        if (!(error instanceof UnknownConfigKeyError)) throw error;
        announceConfigRefusal(pi, error, firstFactoryRun);
        return false;
    }
    const { config, warnings, loadedFromPaths, registrationPromptSurface } = loaded;
    const promptSurfaceRuntime = createPromptSurfaceRuntime({
        warn: (message) => warn(`config: ${message}`),
    });
    const projectIdentity =
        resolveProjectIdentityForSession(projectDir, config.allow_home_project) ?? "";
    info(`loaded | harness=pi | project=${projectIdentity} | dir=${projectDir}`);
    // Pi registers tools once per process, so compaction registration does not follow later /cd config changes.
    const compactionRequested = isCompactionEnabled(config);
    const compactionOff = !PI_TRANSFORM_AVAILABLE || !compactionRequested;
    setEidnaraReduceRegisteredGlobally(!compactionOff);
    // Pi configures child-runner extensions once at boot because the allowlist is user-tier only.
    // The returned merged config strips project-level subagent extension settings.
    configurePiSubagentExtensions(config.pi?.subagent_extensions);
    logPiConfigLoad({
        dir: projectDir,
        loadedFromPaths,
        warnings,
        dedupe: true,
    });

    if (!config.enabled) {
        info("plugin DISABLED via config (enabled: false) — skipping registration");
        return false;
    }

    // The connection file is user-tier configuration, so one daemon client serves every project in this process.
    const moduleClient: HostModuleClient = createHostModuleClient(config.host?.connection_file);
    const rustToolBackends = createPiRustToolBackends(moduleClient);
    // Each command routes on its own `ctx.cwd`, so the deps carry no project root.
    const daemonSessionDeps: DaemonSessionDeps = {
        moduleClient,
        compactionOff,
    };

    type ResolvedPiProjectDeps = {
        projectDir: string;
        projectIdentity: string;
        config: EidnaraConfig;
        context_researcherConfig: PiContextResearcherConfig | undefined;
    };

    // Pi resolves runtime dependencies per cwd because /cd and multi-root sessions can switch projects while registrations remain process-wide.
    // The memoized project-dependency accessor resolves project-sensitive configuration for the active cwd.
    const projectDepsByDir = new Map<string, ResolvedPiProjectDeps>();

    // One resolver serves every memory surface; it reads the configuration of the
    // project root it is asked about, so a `/cd` into another project dials with
    // that project's settings.
    const kernelClient = createPiKernelClientResolver(
        (projectRoot) => resolveProjectDepsForDir(projectRoot).config,
    );

    function buildProjectDeps(
        dir: string,
        identity: string,
        cfg: EidnaraConfig,
    ): ResolvedPiProjectDeps {
        return {
            projectDir: dir,
            projectIdentity: identity,
            config: cfg,
            context_researcherConfig: resolveContextResearcherFromConfig(cfg),
        };
    }

    // Keyed by the checkout root, so every nested cwd in one project shares one config load and one cache entry.
    function resolveProjectDepsForDir(rawDir: string): ResolvedPiProjectDeps {
        const dir = resolveProjectRootDirectory(rawDir);
        const cached = projectDepsByDir.get(dir);
        if (cached) return cached;
        const switchedLoad = loadPiConfig({ cwd: dir });
        logPiConfigLoad({
            dir,
            loadedFromPaths: switchedLoad.loadedFromPaths,
            warnings: switchedLoad.warnings,
            dedupe: true,
        });
        const switchedConfig = switchedLoad.config;
        const switchedIdentity =
            resolveProjectIdentityForSession(dir, switchedConfig.allow_home_project) ?? "";
        const built = buildProjectDeps(dir, switchedIdentity, switchedConfig);
        projectDepsByDir.set(dir, built);
        return built;
    }

    function resolveCurrentProjectDeps(ctx: { cwd: string }): ResolvedPiProjectDeps {
        return resolveProjectDepsForDir(ctx.cwd);
    }

    const bootProjectDeps = buildProjectDeps(projectDir, projectIdentity, config);
    projectDepsByDir.set(projectDir, bootProjectDeps);
    const todowriteEnabled = bootProjectDeps.config.todowrite.enabled !== false;
    const todowriteOverlayEnabled =
        todowriteEnabled && bootProjectDeps.config.todowrite.overlay !== false;

    // Pi registers tools and slash commands once per process.
    registerEidnaraTools(pi, {
        kernelClient,
        rustToolBackends,
        // Pi registers tools once per process even though /cd can change projects.
        memoryToolEnabled: true,
        resolveProjectIdentity: (ctx) => resolveCurrentProjectDeps(ctx).projectIdentity,
        sessionScopedToolsDisabled: false,
        todowriteEnabled,
        todowriteCommandEnabled: true,
        compactionOff,
        promptSurface: registrationPromptSurface,
        promptSurfaceRuntime,
    });
    info(
        compactionOff
            ? todowriteEnabled
                ? "registered tools: eidnara_search, eidnara_memory, eidnara_note, todowrite; registered /todos (eidnara_reduce unavailable in compaction-off mode)"
                : "registered tools: eidnara_search, eidnara_memory, eidnara_note (eidnara_reduce unavailable in compaction-off mode; todowrite disabled)"
            : todowriteEnabled
              ? "registered tools: eidnara_search, eidnara_memory, eidnara_note, todowrite, eidnara_reduce; registered /todos"
              : "registered tools: eidnara_search, eidnara_memory, eidnara_note, eidnara_reduce (todowrite disabled)",
    );

    pi.on("session_start", async (event, ctx) => {
        await handlePiCloneSessionStart(event, ctx, {});
    });

    if (todowriteEnabled) {
        registerTodoStateLifecycle(pi);
    }
    const todoOverlay = todowriteOverlayEnabled ? registerTodoOverlay(pi) : undefined;
    info(
        todowriteOverlayEnabled
            ? "registered todowrite overlay"
            : "registered todowrite overlay: DISABLED (todowrite.enabled=false or todowrite.overlay=false)",
    );

    /**
     * What the user typed, read from Pi's `input` event: Pi fires it with the submitted text and
     * its source before it expands a skill or a prompt template into the message it stores. The
     * sources `interactive` and `rpc` type where the session has an interface (`hasUI`), as does
     * a text the product's own `/eidnara-aug` sends; no other `extension` text does. An event older
     * than a settling run goes where Pi's queue is empty; `MAX_WAITING_INPUTS` wait, oldest dropped.
     * The state lives until the session's runtime shuts down, so a switch that another extension
     * cancels, or whose run ends after it, keeps its events.
     */
    interface TypingEvent {
        text: string;
        typed: boolean;
        at: number;
    }
    interface SessionTyping {
        waiting: TypingEvent[];
        /** The last entry the pairing read. */
        readLeaf?: string;
        /** When the current run started; events from before it go when it settles. */
        runStartedAt?: number;
        /** The text each user entry offers, `null` for nothing; the oldest pairings drop first. */
        paired: BoundedSessionMap<string | null>;
        /** Records not yet written, one write having failed; tried again at the next pairing. */
        unwritten: PiTypedRecordData[];
        /** Texts `/eidnara-aug` is sending, whose `extension` events count as typing. */
        own: string[];
        /**
         * `lostSince` holds the timestamp of the first event `waiting` drops when its length
         * exceeds `MAX_WAITING_INPUTS`. Pairing records `null` for an unmatched user entry stamped
         * at or after `lostSince`. A settle clears `lostSince` when Pi's queue is empty.
         */
        lostSince?: number;
    }
    const MAX_WAITING_INPUTS = 64;
    const MAX_OWN_SENDS = 8;
    const MAX_PAIRED_ENTRIES = 1024;
    const typingBySession = new Map<string, SessionTyping>();
    const ompHost = isOmpHostProcess();
    /**
     * The early offers of `context` still in flight, by session: the run's end, a switch and the
     * shutdown await them before they read the branch or close the session's routes.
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
                readLeaf: reader.getLeafId() ?? undefined,
            };
            typingBySession.set(sessionId, typing);
        }
        return typing;
    }
    registerCtxAugCommand(
        pi,
        (ctx) => resolveCurrentProjectDeps(ctx).context_researcherConfig,
        (text, ctx) => {
            const sessionId = sessionIdFromContext(ctx);
            if (!sessionId || ompHost) return;
            const own = typingOf(sessionId, ctx.sessionManager).own;
            own.push(text);
            if (own.length > MAX_OWN_SENDS) own.shift();
        },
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
            const { projectIdentity: identity, config: cfg } = resolveCurrentProjectDeps(ctx);
            return {
                projectIdentity: identity,
                protectedTags: cfg.protected_tags,
                executeThresholdPercentage: cfg.execute_threshold_percentage,
                historyBudgetPercentage: cfg.history_budget_percentage,
                executeThresholdTokens: cfg.execute_threshold_tokens,
                memoryNotice: memoryExtractionNotice(cfg),
            };
        },
    });
    info("registered /eidnara-status");
    registerStatusLine(pi, {
        projectIdentity,
        memoryNotice: (ctx) => memoryExtractionNotice(resolveCurrentProjectDeps(ctx).config),
    });
    pi.on("session_start", (_event, ctx) => showPendingStartNotices(ctx));
    info("registered eidnara status line");
    pi.on("session_start", (_event, ctx) => {
        if (!ctx.hasUI || (globalThis as Record<symbol, unknown>)[PI_HOME_NOTICE_SHOWN] === true)
            return;
        try {
            notifyHomeDirectorySession(ctx, resolveCurrentProjectDeps(ctx));
        } catch (error) {
            warn("home directory notice not shown:", error);
        }
    });

    registerCtxFlushCommand(pi, daemonSessionDeps);
    info("registered /eidnara-flush");

    registerCtxRecompCommand(pi, daemonSessionDeps);
    info("registered /eidnara-recomp");

    registerCtxWrapupCommand(pi, daemonSessionDeps);
    info("registered /eidnara-wrapup");

    registerEidnaraMemoryMarkCommand(pi, { kernelClient });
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
        marksUserRows: !ompHost,
    });
    // Sessions whose latest context pass served daemon messages under fold authority, the only
    // passes that tag blocks; any other turn's answer streams and saves as written.
    const taggedSessions = new Set<string>();
    const overLimitNoticed = new Set<string>();
    // Pi shares these options across before_agent_start handlers. Read the override flag only
    // after the last handler, and keep no prompt text while the run continues.
    const runPromptModes = new WeakMap<
        ExtensionContext["sessionManager"],
        WeakRef<BuildSystemPromptOptions> | boolean
    >();
    pi.on("context", async (event, ctx) => {
        const sessionId = sessionIdFromContext(ctx);
        if (!sessionId) return;
        // Ahead of every way out below on which Pi sends its own array.
        piTransform.begin(sessionId);
        taggedSessions.delete(sessionId);
        // The plugin sends the offer for the paired user entries after the transform runs.
        const offerTyped = prepareTypedOffer(sessionId, ctx);
        try {
            const deps = resolveCurrentProjectDeps(ctx);
            const eidnaraFolds = isCompactionEnabled(deps.config);
            if (!eidnaraFolds && !deps.projectIdentity) return undefined;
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
            const result = await piTransform.run({
                sessionId,
                messages: event.messages as unknown as Record<string, unknown>[],
                reader: ctx.sessionManager,
                projectRoot: deps.projectDir,
                // The daemon's stored authority decides fold versus additive serving; a
                // project whose configuration withdraws fold authority submits its whole
                // array, so an additive pass omits no host message.
                eidnaraFolds,
                contextLimit: geometry?.usableSoft,
                fields: (messages, completedAtMs) =>
                    piPassFields({
                        config: deps.config,
                        promptSurface,
                        geometry,
                        providerId: model?.provider ?? null,
                        modelKey,
                        systemPromptHash,
                        // `eidnara_reduce` registration is process-wide and latched at boot.
                        reduceRegistered: !compactionOff,
                        todowriteRegistered: todowriteEnabled,
                        messages,
                        completedAtMs,
                        now: Date.now(),
                        cacheWarmedAtMs: cacheWarmedAt(ctx.sessionManager),
                        // A session with no project identity records no named file, so its
                        // passes carry no working directory.
                        workingDirectory: deps.projectIdentity
                            ? projectRelativeDirectory(deps.projectDir, ctx.cwd)
                            : undefined,
                    }),
            });
            const outcome = result.outcome;
            if (outcome?.kind === "declined" && outcome.overLimit && ctx.hasUI) {
                if (!overLimitNoticed.has(sessionId)) ctx.ui.notify(OVER_LIMIT_NOTICE, "warning");
                overLimitNoticed.add(sessionId);
            }
            if (!result.messages) return undefined;
            // These messages have no project memory; the notice shows at the turn's end.
            if (result.outcome?.kind === "applied" && result.outcome.kernelStoreRefused)
                startRefusals.kernelUnsupported();
            if (piTransform.nativeAuthority(sessionId) !== true) taggedSessions.add(sessionId);
            return { messages: result.messages as unknown as typeof event.messages };
        } catch (error) {
            warn("context transform declined:", error);
            return undefined;
        } finally {
            offerTyped?.();
        }
    });
    info("registered context transform handler");

    pi.on("before_agent_start", (event, ctx) => {
        scheduleMemoryDrainFor(ctx);
        runPromptModes.set(ctx.sessionManager, new WeakRef(event.systemPromptOptions));
    });
    pi.on("agent_start", (_event, ctx) => {
        const reader = ctx.sessionManager;
        const pending = runPromptModes.get(reader);
        if (typeof pending === "object")
            runPromptModes.set(reader, pending.deref()?.forceSystemPrompt !== undefined);
        // Pi starts an agent loop for each prompt and continuation of a run; the run starts at the first.
        const sessionId = sessionIdFromContext(ctx);
        try {
            if (sessionId) typingOf(sessionId, reader).runStartedAt ??= Date.now();
        } catch (error) {
            warn("typed input run start not recorded:", error);
        }
    });
    pi.on("agent_settled", (_event, ctx) => {
        runPromptModes.delete(ctx.sessionManager);
        // A message Pi still holds in its queue keeps its event for the run that delivers it, and
        // an event that came during the run, its message not yet queued, waits for the next run.
        const typing = typingBySession.get(sessionIdFromContext(ctx) ?? "");
        if (!typing) return;
        const started = typing.runStartedAt;
        typing.runStartedAt = undefined;
        if (!ctx.hasPendingMessages()) typing.lostSince = undefined;
        // A settle with no start known drops nothing.
        if (started !== undefined && !ctx.hasPendingMessages())
            typing.waiting = typing.waiting.filter((input) => input.at >= started);
    });

    const captureCheckpoint = createMemoryCaptureCheckpoint(moduleClient);
    function captureScope(ctx: ExtensionContext): MemoryCaptureScope | undefined {
        const sessionId = ctx.sessionManager.getSessionId();
        if (!sessionId) return undefined;
        const deps = resolveCurrentProjectDeps(ctx);
        // An empty `projectIdentity` marks a home-directory session for which Pi skips its turn checkpoint and memory extraction.
        if (!deps.projectIdentity || !memoryAutoCaptureEnabled(deps.config)) return undefined;
        return {
            sessionId,
            projectRoot: deps.projectDir,
            model: captureModelHint(ctx.model),
        };
    }
    // Session entries are immutable and append-only, so a branch that still ends in the last
    // stored leaf only has new entries after it. A branch switch that dropped that leaf rescans.
    const checkpointedLeafBySession = new Map<string, string>();
    // A fork inherits the parent's branch under a new session id. The parent offered those
    // entries, possibly under another project, and keeps any the daemon refused for its own
    // retry, so the fork starts past the fork point. A resumed or reloaded session keeps no
    // leaf: entries its last checkpoint could not store must stay available for retry, and
    // the daemon replays the rest as no-ops.
    pi.on("session_start", async (event, ctx) => {
        // A session that is open answers classifier work from its start, before its first prompt.
        answerReviewClassifierFor(ctx);
        if (event.reason !== "fork") return;
        const sessionId = ctx.sessionManager.getSessionId();
        const leaf = ctx.sessionManager.getLeafId();
        if (sessionId && leaf) checkpointedLeafBySession.set(sessionId, leaf);
        if (sessionId) carryTypedRecords(event.previousSessionFile, sessionId, ctx.sessionManager);
    });
    /**
     * A fork whose point stands between an expanded entry and its record keeps the entry and loses
     * the record. The parent's session file, which Pi names in the fork's start and writes one JSON
     * entry a line, is read and never written: each record in it that names an entry of the fork's
     * branch is written again, in the file's order, where the branch held no record for that entry
     * when the read began; a line that does not parse is skipped. OMP pairs no typed input, so its
     * forks carry nothing. A failure is logged and stops the carry; the fork keeps what it holds.
     * Without the record the entry's transform row carries no `userTyped: false`, so the daemon
     * would admit its body as the user's words. The adapter parses the file itself: Pi's package is
     * an optional peer the built adapter imports no value from. A parent file past the bound of
     * bytes is not read, and the fork stands as before the carry.
     */
    const MAX_CARRIED_PARENT_BYTES = 128 * 1024 * 1024;
    function carryTypedRecords(parentFile: unknown, sessionId: string, reader: PiBranchReader) {
        if (ompHost || typeof parentFile !== "string") return;
        try {
            const size = statSync(parentFile).size;
            if (size > MAX_CARRIED_PARENT_BYTES) {
                warn(
                    `typed records not carried: parent of ${size} bytes, bound ${MAX_CARRIED_PARENT_BYTES}`,
                );
                return;
            }
            const branch = branchOf(sessionId);
            branch.sync(reader);
            const lost: { entry: string; text: string | null }[] = [];
            const lines = readRegularFileSync(parentFile, MAX_CARRIED_PARENT_BYTES).split("\n");
            for (const line of lines) {
                let record: ReturnType<typeof piTypedRecord>;
                try {
                    record = piTypedRecord(JSON.parse(line));
                } catch {
                    continue;
                }
                if (
                    record &&
                    branch.indexOf(record.entry) !== undefined &&
                    branch.recordedTexts(record.entry).length === 0
                )
                    lost.push(record);
            }
            for (const { entry, text } of lost)
                pi.appendEntry(TYPED_RECORD, piTypedRecordData(entry, text));
        } catch (error) {
            warn("typed record carry to the fork stopped:", error);
        }
    }
    /**
     * The entries of the branch after `leaf`, read from the end through the session's branch
     * index; where `leaf` is not on the branch, the read stops at the first entry older than
     * `notBefore`.
     */
    function entriesAfter(
        sessionId: string,
        reader: PiBranchReader,
        leaf: string | undefined,
        notBefore: number,
    ) {
        const branch = branchOf(sessionId);
        branch.sync(reader);
        const stop = (leaf === undefined ? undefined : branch.indexOf(leaf)) ?? -1;
        const entries: SessionEntry[] = [];
        for (let index = branch.length - 1; index > stop; index -= 1) {
            const entry = reader.getEntry(branch.idAt(index) as string);
            if (!entry || (stop < 0 && Date.parse(entry.timestamp) < notBefore)) break;
            entries.push(entry);
        }
        return { entries: entries.reverse(), leaf: branch.idAt(branch.length - 1) };
    }
    pi.on("input", (event, ctx) => {
        // OMP bypasses per-session `input` tracking because it fires `input` for every editor line.
        if (ompHost) return;
        try {
            const sessionId = sessionIdFromContext(ctx);
            if (!sessionId) return;
            const typing = typingOf(sessionId, ctx.sessionManager);
            // With no event waiting, the entries already on the branch predate this event.
            if (typing.waiting.length === 0 && typing.lostSince === undefined)
                typing.readLeaf = ctx.sessionManager.getLeafId() ?? typing.readLeaf;
            const ownIndex = event.source === "extension" ? typing.own.indexOf(event.text) : -1;
            if (ownIndex >= 0) typing.own.splice(ownIndex, 1);
            // Pi gives every prompt that names no source the source `interactive`, a print-mode prompt,
            // piped input and a brief to a session with no interface among them; `hasUI` says only that
            // a dialog can be answered, and no session without one counts as typed.
            const source =
                event.source === "interactive" || event.source === "rpc" || ownIndex >= 0;
            typing.waiting.push({
                text: event.text,
                typed: ctx.hasUI === true && source,
                at: Date.now(),
            });
            if (typing.waiting.length > MAX_WAITING_INPUTS) {
                const dropped = typing.waiting.shift();
                if (typing.lostSince === undefined)
                    warn(
                        `typed input: more than ${MAX_WAITING_INPUTS} events wait; the oldest goes`,
                    );
                typing.lostSince ??= dropped?.at;
            }
        } catch (error) {
            warn("typed input not remembered:", error);
        }
    });
    /**
     * Writes a record; one whose write throws, and every later one while the session has records
     * waiting, is kept to be written at the next pairing.
     */
    function writeTypedRecord(typing: SessionTyping, record: PiTypedRecordData): void {
        if (typing.unwritten.length === 0) {
            try {
                pi.appendEntry(TYPED_RECORD, record);
                return;
            } catch (error) {
                warn("typed input record not written:", error);
            }
        }
        typing.unwritten.push(record);
        if (typing.unwritten.length > MAX_PAIRED_ENTRIES) typing.unwritten.shift();
    }
    /**
     * Pairs as many user entries appended since the last read as the waiting events allow, each
     * once and with an event not later than the entry: an entry takes an event whose text it
     * stores where the pairing allows, else the oldest one; an entry whose time does not parse
     * pairs with no event. An entry no event pairs with offers its record or its stored text, or
     * nothing where it is stamped at or after a set `lostSince`. Where an entry's offer is not its
     * stored text, a custom entry beside it records the typed text, or no text where nothing is
     * offered, so a later read of the record offers the same. Returns the entries paired, in order.
     */
    function pairTyped(sessionId: string, reader: PiBranchReader): SessionEntry[] {
        const typing = typingBySession.get(sessionId);
        if (!typing) return [];
        for (const record of typing.unwritten.splice(0)) writeTypedRecord(typing, record);
        const oldest = typing.waiting[0];
        if (!oldest && typing.lostSince === undefined) {
            typing.readLeaf = reader.getLeafId() ?? typing.readLeaf;
            return [];
        }
        const notBefore = typing.lostSince ?? oldest?.at ?? 0;
        const { entries, leaf } = entriesAfter(sessionId, reader, typing.readLeaf, notBefore);
        const users = entries.filter(
            (entry): entry is SessionMessageEntry =>
                entry.type === "message" &&
                entry.message.role === "user" &&
                !typing.paired.has(entry.id),
        );
        const holder = new Map<TypingEvent, SessionMessageEntry>();
        // Kuhn's augmenting path: an entry takes a free event, or one whose holder moves to another.
        // Within each group, choosing a free event preserves existing pairings.
        const assign = (entry: SessionMessageEntry, seen: Set<TypingEvent>): boolean => {
            const appended = Date.parse(entry.timestamp);
            const stored = piMessageText(entry.message as { content?: unknown });
            const eligible = typing.waiting.filter((input) => input.at <= appended);
            const same = eligible.filter((input) => input.text === stored);
            for (const group of [same, eligible.filter((input) => input.text !== stored)]) {
                const free = group.find((input) => !holder.has(input) && !seen.has(input));
                if (free) {
                    seen.add(free);
                    holder.set(free, entry);
                    return true;
                }
                for (const input of group) {
                    if (seen.has(input)) continue;
                    seen.add(input);
                    const other = holder.get(input);
                    if (other && assign(other, seen)) {
                        holder.set(input, entry);
                        return true;
                    }
                }
            }
            return false;
        };
        for (const entry of users) assign(entry, new Set());
        const pairedTo = new Map([...holder].map(([input, entry]) => [entry, input]));
        const lost = typing.lostSince;
        for (const entry of users) {
            const input = pairedTo.get(entry);
            if (!input) {
                if (lost !== undefined && Date.parse(entry.timestamp) >= lost) {
                    typing.paired.set(entry.id, null);
                    writeTypedRecord(typing, piTypedRecordData(entry.id, null));
                }
                continue;
            }
            const offer = input.typed ? input.text : null;
            typing.waiting.splice(typing.waiting.indexOf(input), 1);
            typing.paired.set(entry.id, offer);
            const stored = piMessageText(entry.message as { content?: unknown });
            if (offer !== stored) writeTypedRecord(typing, piTypedRecordData(entry.id, offer));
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
            warn("typed input not paired:", error);
            return [];
        }
    }
    function typedFor(sessionId: string) {
        const paired = typingBySession.get(sessionId)?.paired;
        return (entryId: string) => paired?.peek(entryId);
    }
    /**
     * Ahead of a model call, pairs the new user entries and returns the start of their offer, so
     * that a run that never ends still has its typed text captured. The offer does not wait for
     * the daemon; the run's end, a switch and the shutdown await it before they read the branch
     * or close the session's routes, and the checkpoint's receipts then skip the same message.
     */
    function prepareTypedOffer(sessionId: string, ctx: ExtensionContext): (() => void) | undefined {
        const entries = pairTypedSafely(sessionId, ctx.sessionManager);
        if (entries.length === 0) return undefined;
        try {
            const scope = captureScope(ctx);
            if (!scope) return undefined;
            // The offer's texts are read now, while this process holds the pairing.
            const messages = [...piCaptureMessages(entries, { typed: typedFor(sessionId) })];
            return () => {
                const previous = typedOffers.get(sessionId);
                const offer = (async () => {
                    await previous;
                    try {
                        await captureCheckpoint({ ...scope, messages });
                    } catch (error) {
                        warn("memory capture of typed input pending:", error);
                    }
                })();
                typedOffers.set(sessionId, offer);
                void offer.then(() => {
                    if (typedOffers.get(sessionId) === offer) typedOffers.delete(sessionId);
                });
            };
        } catch (error) {
            warn("memory capture of typed input not offered:", error);
            return undefined;
        }
    }
    function setCaptureStatus(ctx: ExtensionContext, status: string | undefined): void {
        try {
            if (ctx.hasUI) ctx.ui.setStatus("eidnara-capture", status);
        } catch {
            // The status line is informational; a UI that cannot render it does not stop capture.
        }
    }
    // The drain reports only a scope, while the model executor and the status line need the
    // harness context, so each project root keeps the context of its latest schedule.
    interface ProjectCapture {
        latest: { ctx: ExtensionContext };
        drain: MemoryCaptureDrain;
    }
    const captureByProject = new Map<string, ProjectCapture>();
    /** Project roots whose latest checkpoint the daemon refused; a drain finding no pending
     * work says nothing about those entries, so only an accepted checkpoint clears the status. */
    const unconfirmedCheckpoints = new Set<string>();
    activeMemoryCaptureDrains = () =>
        [...captureByProject.values()].map((capture) => capture.drain);
    function createProjectCapture(first: ExtensionContext): ProjectCapture {
        const latest = { ctx: first };
        const drain = createMemoryCaptureDrain(
            moduleClient,
            (work, signal) => piMemoryCaptureExecutor(latest.ctx)(work, signal),
            {
                onSettled: (scope, result: MemoryCaptureFlushResult) =>
                    setCaptureStatus(
                        latest.ctx,
                        result === "pending"
                            ? "Memory capture: pending"
                            : unconfirmedCheckpoints.has(scope.projectRoot)
                              ? "Memory capture: unconfirmed"
                              : undefined,
                    ),
                onFailed: (_scope, error) => {
                    warn("memory capture remains pending:", error);
                    setCaptureStatus(latest.ctx, "Memory capture: unconfirmed");
                },
            },
        );
        return { latest, drain };
    }
    /** Model work runs detached from the lifecycle hook that scheduled it. */
    function scheduleMemoryDrain(ctx: ExtensionContext, scope: MemoryCaptureScope): void {
        let capture = captureByProject.get(scope.projectRoot);
        if (!capture) {
            capture = createProjectCapture(ctx);
            captureByProject.set(scope.projectRoot, capture);
        }
        capture.latest.ctx = ctx;
        capture.drain.schedule(scope);
    }
    function scheduleMemoryDrainFor(ctx: ExtensionContext): void {
        try {
            const scope = captureScope(ctx);
            if (scope) scheduleMemoryDrain(ctx, scope);
        } catch (error) {
            warn("memory capture drain not scheduled:", error);
        }
        answerReviewClassifierFor(ctx);
    }
    // The daemon's per-memory review (`review: memory`, or `apply: propose`) asks the classifier
    // the user tier names; the plugin answers while a session is open and this Pi can call it.
    const reviewClassifier: { latest?: ExtensionContext; pump?: ReviewClassifierPump } = {};
    function answerReviewClassifierFor(ctx: ExtensionContext): void {
        try {
            const sessionId = ctx.sessionManager.getSessionId();
            const deps = resolveCurrentProjectDeps(ctx);
            const reviewer = deps.config.memory_reviewer;
            const perMemory = reviewer?.review === "memory" || reviewer?.apply === "propose";
            const named = reviewer?.enabled && perMemory ? reviewer.classifier : undefined;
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
            warn("memory review classifier not started:", error);
        }
    }
    /** Resolves after bounded daemon calls. Returns the scope whenever capture applies, even when
     * the daemon refused the checkpoint: draining is what frees a full queue. */
    async function checkpointMemory(
        ctx: ExtensionContext,
    ): Promise<MemoryCaptureScope | undefined> {
        let scope: MemoryCaptureScope | undefined;
        try {
            // Every read of the branch offers what was typed: new user entries pair first.
            const sessionId = sessionIdFromContext(ctx);
            pairTypedSafely(sessionId, ctx.sessionManager);
            if (sessionId) await typedOffers.get(sessionId);
            // A host can append a user entry while this checkpoint awaits the early offer.
            pairTypedSafely(sessionId, ctx.sessionManager);
            scope = captureScope(ctx);
            if (!scope) return undefined;
            const notBefore = Date.now() - CAPTURE_MAX_AGE_MS;
            const { entries, leaf } = entriesAfter(
                scope.sessionId,
                ctx.sessionManager,
                checkpointedLeafBySession.get(scope.sessionId),
                notBefore,
            );
            const accepted = await captureCheckpoint({
                ...scope,
                messages: piCaptureMessages(entries, {
                    notBefore,
                    typed: typedFor(scope.sessionId),
                }),
            });
            // A disabled daemon wrote nothing; those entries stay ahead of the stored leaf and a
            // refused earlier checkpoint stays unconfirmed.
            if (accepted === "accepted") {
                if (leaf) checkpointedLeafBySession.set(scope.sessionId, leaf);
                unconfirmedCheckpoints.delete(scope.projectRoot);
            }
        } catch (error) {
            warn("memory capture checkpoint pending:", error);
            if (scope) unconfirmedCheckpoints.add(scope.projectRoot);
            setCaptureStatus(ctx, "Memory capture: unconfirmed");
        }
        return scope;
    }
    async function checkpointAndDrainMemory(ctx: ExtensionContext): Promise<void> {
        const scope = await checkpointMemory(ctx);
        if (scope) scheduleMemoryDrain(ctx, scope);
    }

    pi.on("agent_end", async (event, ctx) => {
        // A compaction offered during the previous run has committed or failed by now.
        const ended = sessionIdFromContext(ctx);
        if (ended) offered.delete(ended);
        try {
            await checkpointAndDrainMemory(ctx);
        } finally {
            // The checkpoint is this turn's daemon demand, so a refusal it raised is queued by now.
            showPendingStartNotices(ctx);
        }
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
            if (idle) notifyUnusedCompactInstructions(ctx);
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
            isCompactionEnabled(resolveCurrentProjectDeps(ctx).config) &&
            piTransform.eviction(sessionId, ctx.sessionManager, 0) !== undefined;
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
                info("eviction deferred:", error);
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
        const answer = await handlePiSessionBeforeCompact({
            compactionOff:
                compactionOff ||
                (!ownEviction && !isCompactionEnabled(resolveCurrentProjectDeps(ctx).config)),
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
                      )
                    : undefined,
        });
        if (sessionId && answer && "compaction" in answer) offered.add(sessionId);
        try {
            if (sessionId) unusedInstructions.delete(sessionId);
            // Pi hands on whatever a caller of its `compact()` passed, on an event other extensions
            // can change. OMP gives no reason. A compaction Pi starts itself has no instructions.
            const given: unknown = event.customInstructions;
            const interrupted = event.signal?.aborted === true;
            if (answer && !interrupted && typeof given === "string" && given.trim() !== "") {
                if ("cancel" in answer) notifyUnusedCompactInstructions(ctx);
                else if (sessionId) unusedInstructions.set(sessionId, answer.compaction.summary);
            }
        } catch (error) {
            // Pi drops the answer of a hook that throws and compacts by itself.
            warn("the instructions given to /compact could not be read:", error);
        }
        return answer;
    });

    const servesTags = (ctx: unknown): boolean => {
        if (compactionOff) return false;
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
            warn(`${type}: stripStreamedTags threw:`, err);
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
            warn("message_end: stripTagPrefixFromAssistantMessage threw:", err);
        }

        // `tool_execution_start` fires only for tools registered with Pi.
        // Reading the assistant message at message_end also captures unregistered todowrite-shaped tools.
        try {
            const sm = ctx.sessionManager as
                | { getSessionId?: () => string | undefined }
                | undefined;
            const sessionId = sm?.getSessionId?.();
            if (typeof sessionId !== "string" || sessionId.length === 0) return;
            if (
                event.message.role === "assistant" &&
                refusesLength(event.message, ctx.modelRegistry)
            )
                piTransform.refusedForLength(sessionId);
            capturePiTodowriteMessageIfCompatible({
                sessionId,
                message: event.message,
                todowriteEnabled,
                todoOverlay,
            });
        } catch (err) {
            warn("message_end: synthetic todowrite capture failed:", err);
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

    // Clears one session's prompt state and closes its routes on both daemon transports; a closed route reopens on the session's next call, so no durable state is lost.
    // The kernel transport is shared per connection file, and a session that `/cd`s across projects with distinct connection files holds routes on each, so every project config this process has resolved is released.
    // `ends` is `false` for a switch, which Pi or another extension can still call off: then the session goes on, with what a refusal of its request left and with the notice it has seen.
    function releaseSessionResources(sessionId: string, ends: boolean): void {
        checkpointedLeafBySession.delete(sessionId);
        branchIndexes.delete(sessionId);
        piTransform.clearSession(sessionId, !ends);
        taggedSessions.delete(sessionId);
        if (ends) overLimitNoticed.delete(sessionId);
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
        for (const timer of compactNotices.values()) clearTimeout(timer);
        compactNotices.clear();
        unusedInstructions.clear();
        // The transport disconnects below, so no drain starts here.
        // The checkpoint awaits the session's early offer; the runtime's typed input ends here.
        await checkpointMemory(ctx);
        typingBySession.clear();
        // Closing cancels the batch in flight and releases its lease on the still-connected
        // transport; the disconnect below waits for that, so nothing redials afterwards.
        await Promise.all([...captureByProject.values()].map((capture) => capture.drain.close()));
        await reviewClassifier.pump?.close();
        // Long-lived Pi processes can reinitialize the extension after `session_shutdown`, so the handler clears per-session state.
        try {
            const sessionId = sessionIdFromContext(ctx);
            if (sessionId) {
                releaseSessionResources(sessionId, true);
                // A reload re-creates the extension for the same live session, and no `fork` start event follows to isolate it again, so its fork tokens must survive. Every other reason ends this runtime's use of the session.
                if (event.reason !== "reload") forgetPiSessionKernelTokens(sessionId);
            }
        } catch {
            // best-effort cleanup
        }
        // `session_shutdown` ends this runtime: the next runtime builds its own client from its own configuration, so the transport this one dialed is torn down here or its socket, poller, and ring mappings stay cached for the process lifetime.
        moduleClient.disconnect();
        // `session_shutdown` with reason `reload` fires before `/reload` re-imports the extension.
        clearPiEidnaraActive();
    });

    // Each session swap releases the outgoing session's prompt state and daemon routes, or the process retains them for its lifetime.
    pi.on("session_before_switch", async (_event, ctx) => {
        try {
            const outgoingSessionId = sessionIdFromContext(ctx);
            if (outgoingSessionId) {
                reviewClassifier.pump?.stop(outgoingSessionId);
                // Closing the routes would refuse an early offer still in flight. The typed input
                // stays: the run may end after the switch, and another extension may cancel it.
                await typedOffers.get(outgoingSessionId);
                releaseSessionResources(outgoingSessionId, false);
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
