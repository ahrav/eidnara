import path from "node:path";
import type { Hooks, Plugin, PluginModule } from "@opencode-ai/plugin";

import {
    buildHiddenAgentConfig,
    buildHiddenAgentRegistrations,
} from "./agents/hidden-agent-registrations";
import { denyTaskRoutingToCallerAgents } from "./agents/permissions";
import { type LoadResultDetailed, loadSessionConfigDetailed } from "./config";
import { resolveEidnaraUserConfigPath } from "./config/config-paths";
import { compactionOffText, unresolvedConfigurationWarning } from "./config/fold-authority";
import { logConfiguration } from "./config/log-configuration";
import { RefusedConfigError, shownFilePath, shownPlainText } from "./config/schema/eidnara";
import { getEidnaraBuiltinCommands } from "./features/builtin-commands/commands";
import { CONTEXT_RESEARCHER_SYSTEM_PROMPT } from "./features/context/context-researcher/agent";
import { stopHandledCommand } from "./hooks/context/command-handler";
import { reduceTakenAwayBy } from "./hooks/context/eidnara-reduce-availability";
import { getEventSession } from "./hooks/context/event-payloads";
import { requestSessionId } from "./hooks/context/hook";
import { disconnectKernelTransports } from "./hooks/context/kernel-transport";
import {
    addBoundedSession,
    createLiveSessionState,
    MAX_LIVE_USAGE_SESSIONS,
    recordSession,
} from "./hooks/context/live-session-state";
import {
    disposeNativeCaptureProjects,
    nativeCaptureHooks,
} from "./hooks/context/memory-capture-native";
import {
    configureManagedDemandStart,
    configurePrincipal,
    createHostModuleClient,
    createLazyManagedDemandStart,
    type HostModuleClient,
    type ManagedDemandStart,
    runnerLeftOut,
    withheldRunner,
} from "./hooks/context/module-transport";
import {
    showHostToast,
    showTuiToast,
    type TuiToast,
} from "./hooks/context/send-session-notification";
import { deletionRoots } from "./hooks/context/session-directory";
import {
    cleanupConflictWarnings,
    reconcileFoldAuthorityWarning,
    sendConflictWarning,
} from "./plugin/conflict-warning-hook";
import { createEventHandler } from "./plugin/event";
import { createSessionHooksAsync } from "./plugin/hooks/create-session-hooks";
import { createMessagesTransformHandler } from "./plugin/messages-transform";
import { registerRpcHandlers } from "./plugin/rpc-handlers";
import { createToolRegistry } from "./plugin/tool-registry";
import { namedForDaemon, namesInUserFile, userFileMark } from "./shared/asked-models";
import { openCodeConfigRefusalNotice } from "./shared/config-refusal-notice";
import {
    type ConflictResult,
    extractPluginName,
    type ResolvedCompaction,
} from "./shared/conflict-detector";
import { createRouteNotices, foldsNothing, unservedByAnswer } from "./shared/credential-notice";
import { getEidnaraStorageDir } from "./shared/data-path";
import { pluginFoldAuthority, publishOnChange } from "./shared/fold-authority-status";
import { closeProcessHostClients } from "./shared/host-client/owner";
import { isPersistentStartRefusal } from "./shared/host-lifecycle/contract";
import {
    createStartRefusalAnnouncer,
    newStoreTitle,
    SESSION_OUTDATED,
    START_NOTICE_REMEDY,
    STOP_THE_DAEMON,
    startNoticeRemedy,
    UNCONFIRMED_DAEMON_NOTICE,
} from "./shared/host-lifecycle/start-notice";
import { setKeepSubagents } from "./shared/keep-subagents";
import { flushLogger, log, sessionLog } from "./shared/logger";
import { markShellLineRan } from "./shared/memory-capture";
import { endModelLimits, refreshModelLimitsFromApi } from "./shared/models-dev-cache";
import { TYPE_COMPACT } from "./shared/moved-address";
import { networkNoticeTitle } from "./shared/network-report";
import { MAX_NOTICE_WORDS, wordsIn } from "./shared/notice-limit";
import { endTurns, holdScreen, inTurn, type Turn } from "./shared/notice-turn";
import { createPromptSurfaceRuntime } from "./shared/prompt-surface-runtime";
import { openCodeAddressSource, watchAddresses } from "./shared/provider-address";
import { isTuiConnected, liveNotification, notifySession } from "./shared/rpc-notifications";
import { EidnaraRpcServer } from "./shared/rpc-server";
import { createRunningTurns } from "./shared/running-turns";
import { noteDeletion, settleDeletions } from "./shared/session-deletions";
import { summarizerOffNotice, tellSummarizerOff } from "./shared/summarizer-off-notice";

const startRefusals = createStartRefusalAnnouncer(() => process.env, "opencode");
/**
 * Whether the last word on the daemon was that this process gets none, so that nothing folds here whatever a route was
 * answered before. The next answer to a route takes it back. A start that ran out of its time does not say so.
 */
let isWithoutDaemon = false;
/** A notice that no terminal was there to take. Any instance hands it to the first one that says hello. */
let heldRefusal: { toast: TuiToast; saysNoDaemon: boolean; isOfGoodStart: boolean } | undefined;
/** Whether a terminal has taken the newest notice that this process gets no daemon. A daemon that serves takes it back. */
let isRefusalShown = false;
/** Behind a good start or the answer to a route, what was said of a start before it is over. */
function endRefusal(): void {
    isRefusalShown = false;
    if (!heldRefusal?.isOfGoodStart) heldRefusal = undefined;
}
/** The notice of a new store until it has had its time on the screen. No later start tells of that store. */
let newStoreToast: TuiToast | undefined;
/**
 * Until when it has the screen, by `performance.now()`. -1 while no terminal has had it, 0 where another start notice cut that
 * time off, behind which it comes once more, and 1 when it has.
 */
let newStoreUntil = -1;
/**
 * Tells it by `show` at its turn, and once more behind a start notice that cut it off. The process owns the turns, since the
 * instance that hears of a start can end ahead of them.
 */
function tellNewStore(show: (toast: TuiToast) => boolean): void {
    const tell = (): boolean => {
        // It was shown, and nothing cut it off since.
        if (newStoreUntil > 0) newStoreToast = undefined;
        if (newStoreToast === undefined || !show(newStoreToast)) return false;
        newStoreUntil = newStoreUntil < 0 ? performance.now() + LONG_NOTICE_DURATION_MS : 1;
        return true;
    };
    const turn = { isAhead: true, holds: () => true };
    void inTurn(startRefusals, turn, tell).then((isShown) => isShown && tellNewStore(show));
}
const lazyDemandStart = createLazyManagedDemandStart({
    declaringModuleUrl: import.meta.url,
    parentPackageName: "@eidnara/opencode",
    onRefusal: (reason, ...refusal) => {
        if (isPersistentStartRefusal(reason)) isWithoutDaemon = true;
        startRefusals.refused(reason, ...refusal);
    },
    onStorageUnavailable: () => {
        isWithoutDaemon = true;
        startRefusals.storageUnavailable();
    },
    onForeignDaemon: () => {
        isWithoutDaemon = true;
        startRefusals.foreignDaemon();
    },
    onAbsentConnectionFile: (file) => {
        isWithoutDaemon = true;
        startRefusals.connectionFileAbsent(file);
    },
    onNetworkNotice: (notice) => startRefusals.network(notice),
    onNewStore: (directory) => startRefusals.newStore(directory),
});
const managedDemandStart: ManagedDemandStart = async (request) => {
    const result = await lazyDemandStart(request);
    if (result.ok && result.storage !== "unavailable") endRefusal();
    return result;
};
Object.assign(managedDemandStart, lazyDemandStart);

/**
 * How many instances OpenCode runs in this process, one a directory. They share the daemon
 * connection and the private capture projects, which the last one to end closes. An instance counts
 * from the return of its hooks until its capture has closed and its wait for its deletions has ended.
 * Where OpenCode disposes none, both last as long as the process.
 */
let liveInstances = 0;

/** The notices about a route that this process has shown, whichever of its instances did. */
const shownRouteNotices = new Set<string>();

const MAX_SHOWN_START_NOTICE_CHARS = 512;
/** OpenCode shows a toast for five seconds by default, too short for a text of several sentences that comes once. */
const LONG_NOTICE_DURATION_MS = 20_000;

/** Whether the sessions of `config` go without folds that Eidnara was to make, where no daemon is there to make them. */
const isUnfolded = (config: Parameters<typeof foldsNothing>[0]): boolean =>
    foldsNothing(config, { harnessUnavailable: "no_daemon" });

/** The remedy leads the message, so a clipped notice still shows it. Behind it comes what to do where nothing folds. */
function startRefusalToast(notice: string, unfolded: boolean, isManaged: boolean): TuiToast {
    const byHarness = startNoticeRemedy("opencode");
    const remedy = notice.endsWith(SESSION_OUTDATED)
        ? SESSION_OUTDATED
        : notice.endsWith(UNCONFIRMED_DAEMON_NOTICE)
          ? STOP_THE_DAEMON
          : byHarness;
    // The last one is the remedy of the notice. A path ahead of it can hold the same words, and so can that of a new store,
    // whose notice has none.
    const isOfNewStore = newStoreTitle(notice) !== undefined;
    const at = isOfNewStore ? -1 : notice.lastIndexOf(` ${remedy}`);
    const detail = at < 0 ? notice : notice.slice(0, at) + notice.slice(at + 1 + remedy.length);
    const shown = shownPlainText(detail, MAX_SHOWN_START_NOTICE_CHARS);
    // The doctor finds nothing wrong with a new store.
    const leads = isManaged && !isOfNewStore;
    const message = (lead: string): string =>
        [leads && lead, unfolded && TYPE_COMPACT, shown].filter(Boolean).join("\n");
    // The doctor's sentence is two words shorter without its harness, and leads where the one with it finds no room.
    const isTooLong = remedy === byHarness && wordsIn(message(remedy)) > MAX_NOTICE_WORDS;
    return {
        title: `⚠️ ${networkNoticeTitle(notice) ?? newStoreTitle(notice) ?? "Eidnara is off"}`,
        message: message(isTooLong ? START_NOTICE_REMEDY : remedy),
        variant: "warning",
        duration: LONG_NOTICE_DURATION_MS,
    };
}

/** The home-directory notice shows at most once per process, as Pi's does. */
let homeNoticeShown = false;
/** So does the one on a conflict that leaves the sessions without Eidnara's summaries. */
let conflictNoticeShown = false;

/**
 * An instance whose project root is the home directory gets no Eidnara hook unless the user config
 * allows it. The remedy leads the message, so a reader reaches it first; `ending`, a sentence with a
 * space behind it, follows the remedy.
 */
function homeDirectoryToast(ending = ""): TuiToast {
    const configPath = resolveEidnaraUserConfigPath();
    const file =
        configPath === undefined
            ? "$XDG_CONFIG_HOME/eidnara/eidnara.jsonc"
            : shownFilePath(configPath);
    return {
        title: "⚠️ Eidnara is off in this directory",
        message:
            `To use Eidnara here, set "allow_home_project": true in ${file} and restart OpenCode. ${ending}` +
            "This is your home directory, or its Git repository starts there, and the home directory " +
            "is a project only when your user config allows it. Without a project Eidnara keeps no " +
            "memory here and manages no context, and its tools refuse to run.",
        variant: "warning",
        duration: LONG_NOTICE_DURATION_MS,
    };
}

function routeToast(message: string): TuiToast {
    return {
        title: "⚠️ Eidnara's daemon does less for this session",
        message,
        variant: "warning",
        duration: LONG_NOTICE_DURATION_MS,
    };
}

/** OpenCode 1.19.6 runs what the first matches in a command's text, and writes the second ahead of what it read of an MCP resource. */
const SHELL_LINE = /!`[^`]+`/;
const TYPED_WORDS = /(?:\[Image\s+\d+\]|"[^"]*"|'[^']*'|[^\s"']+)/gi;
const READS_RESOURCE = "Reading MCP resource: ";
/** What a person is told of each: she gave it beside a listed tool, and `retention.transient_tools` does not reach it. */
const KEPT_TITLE = "⚠️ Eidnara keeps this text";
const SHELL_LINE_KEPT =
    "`retention.transient_tools` does not reach what a shell line between backquotes behind `!` in a command's text prints: it stands in your message, and Eidnara keeps it. To keep it out, take the line out of the command and have the agent run it with a tool that you list.";
const RESOURCE_KEPT =
    "`retention.transient_tools` does not reach what a resource of an MCP server holds that you name with `@`: it stands in your message, and Eidnara keeps it. To keep it out, have the agent fetch it with a tool that you list, where the server has one.";

/** The text of a command as OpenCode 1.19.6 fills it ahead of its shell lines, by its own rule: each `$N` takes a typed word, the highest the rest, then `$ARGUMENTS` the whole; where the template has neither, the words follow it. */
function filledCommand(template: string, typed: string): string {
    const words = (typed.match(TYPED_WORDS) ?? []).map((word) => word.replace(/^["']|["']$/g, ""));
    const last = Math.max(0, ...Array.from(template.matchAll(/\$(\d+)/g), ([, at]) => Number(at)));
    const word = (n: number) => (n === last ? words.slice(n - 1).join(" ") : (words[n - 1] ?? ""));
    const filled = template.replaceAll(/\$(\d+)/g, (_, at) => word(Number(at)));
    const isGiven = /\$\d/.test(template) || template.includes("$ARGUMENTS") || !typed.trim();
    return isGiven ? filled.replaceAll("$ARGUMENTS", typed) : `${filled}\n\n${typed}`;
}

function desktopServerUrl(ctx: Parameters<Plugin>[0]): string | undefined {
    const serverUrl = (ctx as Record<string, unknown>).serverUrl;
    return serverUrl instanceof URL ? serverUrl.toString().replace(/\/$/, "") : undefined;
}

const server: Plugin = async (ctx) => {
    const captureHooks = nativeCaptureHooks(ctx.directory);
    if (captureHooks) return captureHooks;
    // ModelExecution child processes must not initialize Eidnara.
    // Do not use the buffered logger: it arms a flush timer and appends to the Eidnara log file.
    if (process.env.EIDNARA_MODEL_EXECUTION_CHILD === "1") {
        console.error(
            "[eidnara] model_execution child detected (EIDNARA_MODEL_EXECUTION_CHILD=1); skipping plugin startup",
        );
        return {};
    }
    const userFile = userFileMark();
    let loadedPluginConfig: LoadResultDetailed;
    try {
        loadedPluginConfig = loadSessionConfigDetailed(ctx.directory);
    } catch (error) {
        if (!(error instanceof RefusedConfigError)) throw error;
        log.error(`[eidnara] ${openCodeConfigRefusalNotice(error)}`);
        return {};
    }
    // The daemon start wiring follows the config load, so a refused instance leaves the listener as it was.
    configureManagedDemandStart(managedDemandStart);
    /** For a notice that is kept beside the queue, whose `show` takes what still holds of it. */
    const atItsTurn: Turn = { isAhead: true, holds: () => true };
    const showLong = (toast: TuiToast): boolean =>
        showTuiToast(toast) && holdScreen(toast.duration);
    startRefusals.listen((notice, logged, saysNoDaemon) => {
        log.error(`[eidnara] ${logged}`);
        const unfolded = saysNoDaemon && isUnfolded(loadedPluginConfig.config);
        // `eidnara doctor` checks no daemon that `host.connection_file` names.
        const isManaged = loadedPluginConfig.config.host?.connection_file === undefined;
        const toast = startRefusalToast(notice, unfolded, isManaged);
        if (newStoreTitle(notice) !== undefined) {
            newStoreToast = toast;
            return tellNewStore(showLong);
        }
        // A start that tells of the network settings is a successful one, so its notice does not go stale by it.
        const isOfGoodStart = networkNoticeTitle(notice) !== undefined;
        // It does not wait: a later one says more, and nothing works meanwhile.
        const isShown = showLong(toast);
        if (isShown && performance.now() < newStoreUntil) newStoreUntil = 0;
        if (saysNoDaemon) isRefusalShown = isShown;
        // A start that only ran out of its time says less than what waits, and the notice of a good start comes once.
        else if (!isShown && !isOfGoodStart && heldRefusal !== undefined) return;
        heldRefusal = isShown ? undefined : { toast, saysNoDaemon, isOfGoodStart };
    });
    const pluginConfig = loadedPluginConfig.config;
    // A user file that cannot be read or parsed says nothing of the name, which instances that run may have read.
    const read = loadedPluginConfig.sources.userConfig;
    if (read !== "project-file-io-error" && read !== "project-file-parse-error")
        configurePrincipal(loadedPluginConfig.person);
    logConfiguration(loadedPluginConfig, pluginConfig.configWarnings?.length ?? 0);
    const foldAuthority = pluginFoldAuthority(
        ctx.directory,
        loadedPluginConfig,
        publishOnChange((warning, sessionId) => {
            if (warning) {
                log(
                    `[eidnara] fold authority warning for ${sessionId}, plugin enabled: ${warning.reasons.join("; ")}`,
                );
            }
            // SAFETY: the conflict helpers read only `session.*` methods off the SDK client by name.
            return reconcileFoldAuthorityWarning(
                ctx.client as unknown as Record<string, unknown>,
                ctx.directory,
                sessionId,
                warning,
                desktopServerUrl(ctx),
            ).catch((error) => {
                sessionLog(sessionId, "fold authority warning failed:", error);
                return false;
            });
        }, MAX_LIVE_USAGE_SESSIONS),
    );
    const promptSurfaceRuntime = createPromptSurfaceRuntime({
        warn: (message) => log(`[eidnara] config warning: ${message}`),
    });
    setKeepSubagents(pluginConfig.keep_subagents === true);

    if (pluginConfig.configWarnings?.length) {
        for (const w of pluginConfig.configWarnings) {
            log.warn(`[eidnara] config warning: ${w}`);
        }
    }

    // This look goes by the configuration files. OpenCode answers no request while a plugin starts, so a
    // question for its resolved configuration would wait here in vain. The `config` hook is handed that one.
    const { admission } = loadedPluginConfig;
    if (pluginConfig.enabled) foldAuthority.judge();

    const liveSessionState = createLiveSessionState(ctx.directory);
    liveSessionState.isNamedDaemon = pluginConfig.host?.connection_file !== undefined;
    const routeNotices = createRouteNotices(withheldRunner, runnerLeftOut, shownRouteNotices);
    /** Tells what the routes were answered with, by one toast behind another. */
    const tellRoutes = (show: (toast: TuiToast) => boolean): void => {
        const deliver = () => routeNotices.deliver((text) => show(routeToast(text)));
        void inTurn(ctx.client, atItsTurn, deliver).then((isShown) => {
            if (isShown) tellRoutes(show);
        });
    };
    let isUnfoldedByRoute = false;
    let isUnserved = false;
    liveSessionState.isUnserved = () => isUnserved;
    const turns = createRunningTurns();
    /** Looks once at what the plugins behind this one have made of OpenCode's configuration: all have run by then. */
    let lookAgain: (() => void) | undefined;
    const look = (): void => {
        const then = lookAgain;
        lookAgain = undefined;
        try {
            then?.();
        } catch (error) {
            // What another plugin has left there is no reason to refuse a message.
            log.warn(
                `[eidnara] the second look at OpenCode's configuration failed: ${String(error)}`,
            );
        }
    };
    // Where the last terminal has gone it took the notice along, so the next word is the toast's.
    liveSessionState.isRefusalShown = () => (isRefusalShown &&= isTuiConnected());
    liveSessionState.foldsNothing = () =>
        isWithoutDaemon ? isUnfolded(pluginConfig) : isUnfoldedByRoute;
    const named = namedForDaemon(pluginConfig, userFile);
    const addresses = openCodeAddressSource(
        () =>
            refreshModelLimitsFromApi(liveSessionState.modelLimits, ctx.client, {
                retries: 3,
                retryDelayMs: 1000,
            }),
        process.env,
        named,
    );
    Object.assign(addresses, { names: namesInUserFile });
    liveSessionState.modelLimits.onProviders = addresses.found;
    // Both transform modes route `eidnara_note`, `eidnara_reduce`, and the session commands through the daemon client; the instance owns the one client every consumer shares so disposal can tear down the connection it dialed.
    const moduleClient: HostModuleClient = createHostModuleClient(
        pluginConfig.host?.connection_file,
        (answer, daemonId, moved) => {
            liveSessionState.unservedAddresses = unservedByAnswer(
                pluginConfig,
                answer,
                moved,
                named,
            );
            isWithoutDaemon = false;
            endRefusal();
            // Without the addresses the route claims no credential that the daemon has.
            isUnserved = moved !== undefined && foldsNothing(pluginConfig, answer);
            isUnfoldedByRoute = moved === undefined || isUnserved;
            // The hook is made with this client, whose first answer cannot come ahead of it.
            void eidnara?.checkpointWaitingSessions();
            const notice = routeNotices.answered(pluginConfig, answer, daemonId, moved);
            if (notice !== undefined) log.warn(`[eidnara] ${notice}`);
            tellRoutes(showLong);
        },
        addresses,
        () => foldAuthority.harnessCompacts === true,
    );
    // The memory tools, commands and sidebar reads share the kernel transports with other instances, so a signal ends them with this one.
    const lifetime = new AbortController();

    const hooks = await createSessionHooksAsync({
        ctx,
        pluginConfig,
        admission,
        liveSessionState,
        rustModeModuleClient: moduleClient,
        lifetime: lifetime.signal,
        promptSurfaceRuntime,
        foldAuthority,
        pluginUrl: import.meta.url,
    });
    const eidnara = hooks.eidnara;

    const registry = {
        directory: ctx.directory,
        named: liveSessionState.namedDirectoryBySession,
        pinned: liveSessionState.sessionDirectoryBySession,
        pluginConfig,
        rustToolBackends: hooks.rustToolBackends ?? {},
        lifetime: lifetime.signal,
        resolveSessionDirectory: hooks.resolveSessionDirectory,
        promptSurfaceRuntime,
        registrationPromptSurface: loadedPluginConfig.registrationPromptSurface,
        withholdsResults: loadedPluginConfig.withholdsResults,
    };
    const tools = createToolRegistry(registry);

    // The function-scope handle lets the `server.instance.disposed` cleanup handler stop the server.
    let rpcServer: EidnaraRpcServer | null = null;

    // Desktop has no dialog surface, so `sendConflictWarning` covers Desktop.
    const serverUrlStr = desktopServerUrl(ctx);

    // A null hook means the directory has no project identity (a home directory without `allow_home_project`); the RPC handlers read kernel memory for their directory, so they honor the same refusal.
    if (pluginConfig.enabled && eidnara) {
        // RPC communication between the TUI and server bypasses the SQLite plugin_messages bus.
        rpcServer = new EidnaraRpcServer(getEidnaraStorageDir(), ctx.directory);
        registerRpcHandlers(rpcServer, {
            directory: ctx.directory,
            config: pluginConfig,
            admission,
            client: ctx.client,
            liveSessionState,
            rustModeModuleClient: moduleClient,
            lifetime: lifetime.signal,
            foldAuthority,
        });
        rpcServer.start().catch((err) => {
            log(`[eidnara] RPC server failed to start: ${err}`);
        });
        rpcServer.onSocketClosed = liveSessionState.isRefusalShown;
        rpcServer.setHelloHandoff((send, sessionId) => {
            if (sessionId !== undefined) eidnara.drainForOpening(sessionId);
            const show = (toast: TuiToast) =>
                send(liveNotification("toast", { ...toast })) && holdScreen(toast.duration);
            // It comes at once here too, and what a route was answered with leaves it its time.
            if (heldRefusal !== undefined && show(heldRefusal.toast)) {
                isRefusalShown ||= heldRefusal.saysNoDaemon;
                heldRefusal = undefined;
                if (performance.now() < newStoreUntil) newStoreUntil = 0;
            }
            // To each terminal: the others can have had it cut off too.
            tellNewStore(showLong);
            tellRoutes(show);
        });

        // Startup warms this instance's model context limits from OpenCode's SDK once.
        // The resolver refreshes model context limits from the OpenCode API.
        // Until refresh completes, resolution uses the persisted last-known-good limit, then 128k.
        //
        // Startup retries up to 3 times when OpenCode's provider service is unavailable.
        // The refresh runs fire-and-forget so it never blocks plugin initialization.
        //
        // Do NOT refresh periodically. A later refresh can lower a limit during an active session.
        const unwatch = watchAddresses(ctx.directory, addresses);
        lifetime.signal.addEventListener("abort", unwatch, { once: true });
        addresses.ask();
    }

    /** The warnings in Desktop's sessions, one behind the other: a second look can find what the first did not. */
    let desktop = Promise.resolve<unknown>(undefined);
    /** Logs what was found in full, and tells the project's last active session in OpenCode Desktop what a person needs. */
    const tellDesktop = (found: ConflictResult): void => {
        // SAFETY: the conflict helpers read only `session.*` methods off the SDK client by name.
        const client = ctx.client as unknown as Record<string, unknown>;
        // A refused file is no conflict. Desktop shows no warning of a configuration, so one that leaves a new session
        // without any compaction is told there in the place of a conflict.
        const isLeftOut = admission.status === "unresolved" && !found.nativeCompaction.auto;
        const refused = isLeftOut ? unresolvedConfigurationWarning(admission.reason) : undefined;
        const isNone = found.disposition === "none";
        const message = foldAuthority.conflict ?? (isNone ? refused : undefined);
        if (message !== undefined || !isNone) {
            const findings = [...found.reasons, ...found.unresolved].join("; ") || message;
            log(`[eidnara] configuration warning, plugin enabled: ${findings}`);
            const reasons = message === undefined ? found.reasons : [message];
            const warned: ConflictResult = { ...found, disposition: "warn", reasons };
            desktop = desktop.then(() =>
                sendConflictWarning(client, ctx.directory, warned, serverUrlStr),
            );
        } else if (admission.status === "admitted") {
            log("[eidnara] no conflicts detected, plugin enabled");
            // Only here, since it then says that Eidnara is enabled.
            desktop = desktop.then(() =>
                cleanupConflictWarnings(client, ctx.directory, serverUrlStr),
            );
        }
    };

    // Only the setup wizard and `doctor` add the TUI sidebar entry; startup must not restore an entry the user removed.

    // An instance with no project runs no RPC server, so this notice goes through OpenCode. It waits
    // for the first message, when the TUI is listening.
    const notifyHomeDirectory = (): void => {
        if (homeNoticeShown || eidnara || !pluginConfig.enabled) return;
        if (loadedPluginConfig.isHomeDeclined) return;
        homeNoticeShown = true;
        const toast = homeDirectoryToast("To end this notice, set it to false. ");
        log.warn(`[eidnara] ${toast.message}`);
        void showHostToast(ctx.client, toast).then((isShown) => {
            homeNoticeShown = isShown;
        });
    };

    /** A terminal without Eidnara's part is told by OpenCode's own toast. */
    const notifyConflict = (): void => {
        const message = foldAuthority.conflict;
        if (conflictNoticeShown || !eidnara || message === undefined) return;
        conflictNoticeShown = true;
        const toast = { ...routeToast(message), title: "⚠️ Eidnara makes no summary here" };
        const show = () =>
            showLong(toast) || (!isTuiConnected() && showHostToast(ctx.client, toast));
        void inTurn(ctx.client, atItsTurn, show).then((isShown) => {
            conflictNoticeShown = isShown;
        });
    };

    // As that one, and only a TUI counts as told: a run without one leaves the notice for the next start.
    const offNotice =
        pluginConfig.enabled && eidnara ? summarizerOffNotice(pluginConfig) : undefined;
    if (offNotice !== undefined) log.warn(`[eidnara] ${offNotice.whole}`);
    const showSummarizerOff = (message: string): boolean =>
        showLong({
            title: "Eidnara: the summarizer is off",
            message,
            variant: "warning",
            duration: LONG_NOTICE_DURATION_MS,
        });
    const notifySummarizerOff = (): void => {
        if (offNotice === undefined) return;
        // The file counts as it was when this process started, so the notice stays true until the next start.
        const show = () => tellSummarizerOff(offNotice.shown, showSummarizerOff);
        void inTurn(ctx.client, { isAhead: true, holds: () => true }, show);
    };
    /** OpenCode's configuration as its `config` hook was handed it: a command's template is read there as it runs. */
    let hostConfig: Parameters<NonNullable<Hooks["config"]>>[0] | undefined;
    const toldKept = new Set<string>();
    const loggedKept = new Set<string>();
    /** Says `message` where `isGiven`, while the list names a tool or cannot be read: once in the log, and in the session's
     * terminal until one has taken it. It holds nothing of what was given, and a notice that fails holds no prompt back. */
    const tellKept = (sessionId: string, message: string, isGiven: () => unknown): void => {
        try {
            const told = `${sessionId} ${message}`;
            const isOff = !eidnara || !loadedPluginConfig.withholdsResults;
            if (isOff || toldKept.has(told) || !isGiven()) return;
            addBoundedSession(toldKept, told);
            if (!loggedKept.has(told)) log.warn(`[eidnara] ${message}`);
            addBoundedSession(loggedKept, told);
            const lasts = { variant: "warning", duration: LONG_NOTICE_DURATION_MS } as const;
            const toast = { title: KEPT_TITLE, message, ...lasts };
            // A terminal without Eidnara's part names no session, and OpenCode's own toast reaches it.
            const show = () =>
                (notifySession("toast", toast, sessionId) && holdScreen(toast.duration)) ||
                (!isTuiConnected() && showHostToast(ctx.client, toast));
            // One that no terminal took is tried again at the next such message.
            void inTurn(ctx.client, atItsTurn, show).then((took) => took || toldKept.delete(told));
        } catch {
            // Nothing of what was thrown is logged: it can quote what was given.
            log.warn("[eidnara] a notice of what the list does not reach was not shown");
        }
    };

    // Disposal matches `ownInstanceDirectory`, not a shared project identity.
    const ownInstanceDirectory = ctx.directory;
    let disposal: Promise<void> | undefined;
    /**
     * Retires this instance, once. OpenCode 1.19.6 calls the plugin's `dispose` hook for that and
     * sends the disposal event past the plugin; the event, where a version sends it, asks for the same.
     */
    const dispose = (): Promise<void> => {
        disposal ??= (async () => {
            // OpenCode deletes a session at a shell and ends at once, so this end waits for the daemon's answer. The wait
            // runs beside the capture's close, which takes most of the time that a quit has.
            const deletionsSettled = settleDeletions(moduleClient);
            endTurns(ctx.client);
            endModelLimits(liveSessionState.modelLimits);
            addresses.end();
            try {
                rpcServer?.stop();
            } catch {
                // best-effort
            }
            log("[eidnara] instance disposed: RPC server stopped; stopping capture");
            // The private projects serve every directory, and OpenCode keeps the sign-in that one was started with. An
            // instance can end since its user has signed in anew, so they end with each, ahead of every wait: from here on
            // no reading takes one of them, whichever directory it is of.
            const endProjects = () =>
                disposeNativeCaptureProjects(ctx.client).catch((error) => {
                    log(`[eidnara] native capture project cleanup failed: ${error}`);
                });
            const projectsEnded = endProjects();
            // A capture drain still running would redial that transport on its next daemon call
            // and prepare fresh private projects nobody disposes, and a user checkpoint still
            // resolving its directory would do the same, so capture stops first. The disposal
            // settles only when this chain does, so the replacement instance never sees this
            // one's projects retired under it.
            await (eidnara?.closeMemoryCapture() ?? Promise.resolve()).catch((error) => {
                log(`[eidnara] native capture drain stop failed: ${error}`);
            });
            const areDeletionsOver = await deletionsSettled;
            // Behind the capture, or its drain would take the connection again. The connection stays open
            // for the instances of other directories, and closes with its last holder. The waits end before
            // the transport does, so a pass that is paused places no call on a client that has ended.
            lifetime.abort();
            moduleClient.end();
            liveInstances -= 1;
            let closed: Promise<unknown> | undefined;
            if (liveInstances === 0) {
                log("[eidnara] last instance disposed: closing the daemon connections");
                heldRefusal = undefined;
                newStoreToast = undefined;
                // The memory tools have a transport of their own, which no instance ends. Left open, its socket,
                // channel poller, route handles, and ring mappings would stay for the process lifetime. A call of
                // theirs that waits for a start check would dial behind the sweep, so their calls end ahead of it.
                disconnectKernelTransports();
                closed = closeProcessHostClients();
                // Nobody is left to end what another directory prepared meanwhile.
                await endProjects();
            }
            await projectsEnded;
            // The next instance can need the place that this process has at the daemon, so it begins behind the close,
            // which has bounds of its own and does not fail. A daemon that left a deletion unanswered can use these up
            // as well, so that close goes on by itself.
            if (areDeletionsOver) await closed;
            // OpenCode can end the process as soon as this settles, ahead of the log's own timer.
            flushLogger();
        })();
        return disposal;
    };

    liveInstances += 1;
    /** A plugin that is off by the user's file notes a session's deletion as one whose daemon did not
     * answer, for the store and at the roots that it names with Eidnara on: the next start with Eidnara on sends the note
     * ahead of any drain, over the same data home, where the notes lie. It starts, asks and shows nothing, and reads no
     * note. So does a plugin with Eidnara on that has no hook, since its directory is a home that is no project. A home's
     * session is noted as any other, whatever the user's file says of the home now, and at the home's own root where that
     * is a checkout: it can have been stored while the file allowed it. */
    const noteDeleted = ({ type, properties }: { type: string; properties?: unknown }): void => {
        const session = type === "session.deleted" ? getEventSession(properties) : null;
        // The hook hears no deletion that names no session.
        if (!session?.id) return;
        const named = new Map<string, string>();
        const deps = { directory: ctx.directory, withHome: true, namedDirectoryBySession: named };
        recordSession(deps, session.id, session);
        noteDeletion(moduleClient.store, session.id, deletionRoots(deps, session.id));
    };
    const transformMessages = createMessagesTransformHandler({
        eidnara,
        getEidnara: () => eidnara,
    });
    return {
        // OpenCode copies them when it first reads them, which can be ahead of the first event.
        get tool() {
            look();
            return tools;
        },
        dispose,
        event: createEventHandler({
            eidnara: {
                event: async (input) => {
                    turns.observe(input.event);
                    look();
                    if (!pluginConfig.enabled || !eidnara) noteDeleted(input.event);
                    await eidnara?.event?.(input);
                },
            },
            onInstanceDisposed: (disposedDirectory: string) => {
                if (path.resolve(disposedDirectory) !== path.resolve(ownInstanceDirectory)) return;
                return dispose();
            },
        }),
        // SAFETY: the wrapper matches the hook's runtime call shape; only its declared input type is narrower than the SDK's.
        "experimental.chat.messages.transform": async (input, output) => {
            turns.sends(requestSessionId(output));
            await transformMessages(input, output as never);
        },
        "experimental.chat.system.transform": async (input, output) => {
            await eidnara?.["experimental.chat.system.transform"]?.(input, output);
        },
        "command.execute.before": async (input, output) => {
            look();
            // An unregistered command is an ordinary prompt, so the words would reach the model.
            // The command stays registered and is answered here only while Eidnara is on and the
            // directory has no project. A plugin that the user switched off leaves a
            // command of the same name alone.
            if (
                pluginConfig.enabled === true &&
                eidnara == null &&
                Object.hasOwn(getEidnaraBuiltinCommands(), input.command)
            ) {
                const off = homeDirectoryToast();
                const unsent =
                    input.command === "eidnara-aug" && input.arguments.trim() !== ""
                        ? " The prompt typed behind it was not sent."
                        : "";
                const message = `/${input.command} did not run.${unsent} ${off.message}`;
                log.warn(`[eidnara] ${message}`);
                showHostToast(ctx.client, { ...off, message });
                stopHandledCommand(input.command, `${off.title}\n\n${message}`);
            }
            const ran = () => {
                // One of Eidnara's own commands takes the typed words as they stand, so what a line in them printed is lost.
                if (Object.hasOwn(getEidnaraBuiltinCommands(), input.command)) return false;
                const template = hostConfig?.command?.[input.command]?.template;
                return SHELL_LINE.test(filledCommand(template ?? "", input.arguments));
            };
            tellKept(input.sessionID, SHELL_LINE_KEPT, ran);
            await eidnara?.["command.execute.before"]?.(input, output);
            markShellLineRan(output, ran);
        },
        "chat.message": async (input, output) => {
            look();
            notifyHomeDirectory();
            notifySummarizerOff();
            notifyConflict();
            const isRead = (part: (typeof output.parts)[number]) =>
                part.type === "text" && part.synthetic && part.text.startsWith(READS_RESOURCE);
            tellKept(input.sessionID, RESOURCE_KEPT, () => output.parts.some(isRead));
            await eidnara?.["chat.message"]?.(input, output);
        },
        "tool.execute.after": async (input, _output) => {
            await eidnara?.["tool.execute.after"]?.(input);
        },
        "experimental.session.compacting": async (input) => {
            await eidnara?.["experimental.session.compacting"]?.(input);
        },
        "experimental.text.complete": async (input, output) => {
            await eidnara?.["experimental.text.complete"]?.(input, output);
        },
        config: async (config) => {
            hostConfig = config;
            try {
                if (pluginConfig.enabled !== true) {
                    return;
                }
                addresses.configuredBy(config);
                // Read with each pass and each call for capture work: what OpenCode resolved for a provider, and this object
                // until its list has come.
                liveSessionState.modelLimits.requestTimeouts = addresses.requestTimeouts;
                // It holds every layer that OpenCode reads, and no value where nobody wrote one.
                const handed = config as { compaction?: ResolvedCompaction; plugin?: unknown };
                // Another plugin can write any value, and OpenCode takes each but `false` for on.
                const word = (written: unknown) =>
                    written === undefined ? undefined : written !== false;
                let auto: boolean | undefined;
                let judged: string | undefined;
                let placed: ReturnType<typeof getEidnaraBuiltinCommands> | undefined;
                // OpenCode asks at each answer, so it compacts wherever Eidnara turns out to make no summary.
                const ours = {
                    enumerable: true,
                    configurable: true,
                    get: () =>
                        liveSessionState.isAutoUnset && eidnara && turns.some(eidnara.summarizes)
                            ? false
                            : auto,
                    // A plugin behind this one can set it, and is then the one who wrote it.
                    set(written: unknown) {
                        auto = word(written);
                        liveSessionState.isAutoUnset &&= auto === undefined;
                        lookAgain = decide;
                    },
                };
                /** Decides who folds, by what OpenCode is left with. The plugins behind this one can change all of it. */
                const decide = () => {
                    const last = handed.compaction;
                    const now = Object.getOwnPropertyDescriptor(last ?? {}, "auto");
                    const isOurs = now?.get === ours.get;
                    if (!isOurs) auto = word(last?.auto);
                    const said = { ...last, auto };
                    const plugins = Array.isArray(handed.plugin) ? handed.plugin : undefined;
                    const names = plugins?.map(extractPluginName);
                    const seen = JSON.stringify([auto, Boolean(said.prune), names]);
                    if (seen === judged && (isOurs || !liveSessionState.isAutoUnset)) return;
                    tellDesktop(foldAuthority.judge(said, plugins));
                    judged = seen;
                    const { kind, reason } = foldAuthority.startup;
                    const isLeft = eidnara != null && kind === "eidnara" && auto === undefined;
                    liveSessionState.isAutoUnset = isLeft;
                    if (isLeft) {
                        handed.compaction = Object.defineProperty(said, "auto", ours);
                        const why = `${reason}; nobody set OpenCode's compaction.auto, so it is off while Eidnara makes the summaries`;
                        foldAuthority.startup = { kind, reason: why };
                    }
                    delete tools.eidnara_reduce;
                    Object.assign(tools, createToolRegistry(registry));
                    log(`[eidnara] ${foldAuthority.startup.reason}`);
                    const builtins = getEidnaraBuiltinCommands(
                        compactionOffText(foldAuthority.startup),
                    );
                    const before = placed;
                    placed = builtins;
                    // The plugins behind this one can have changed a command by now, so its words alone follow.
                    for (const [name, { description }] of Object.entries(before ?? {})) {
                        const command = config.command?.[name];
                        if (command && command.description === description)
                            command.description = builtins[name]?.description;
                    }
                    if (before) return;
                    const commandConfig: NonNullable<typeof config.command> = {
                        ...(config.command ?? {}),
                        ...builtins,
                        ...(pluginConfig.command ?? {}),
                    };
                    // The user may give one of our commands another description, model or agent. Its
                    // template stays ours: OpenCode runs the shell lines of a template and of the
                    // arguments it appends to one, before the hook that answers the command sees them.
                    for (const [name, { template }] of Object.entries(builtins)) {
                        commandConfig[name] = { ...commandConfig[name], template };
                    }

                    config.command = commandConfig;
                };
                decide();
                lookAgain = decide;
                // A refused home has no hook. Registering the commands above is the whole of
                // what this directory gets: no agent is replaced and no Task permission is rewritten.
                if (eidnara == null) return;
                // Hidden-agent overrides remove `thinking_level` because OpenCode does not accept it as an agent config field.
                const context_researcherAgentOverrides = pluginConfig.context_researcher
                    ? (() => {
                          const {
                              timeout_ms: _timeoutMs,
                              system_prompt: _systemPrompt,
                              thinking_level: _thinkingLevel,
                              ...agentOverrides
                          } = pluginConfig.context_researcher;
                          return agentOverrides;
                      })()
                    : undefined;
                const registrations = buildHiddenAgentRegistrations({
                    context_researcherPrompt: CONTEXT_RESEARCHER_SYSTEM_PROMPT,
                    context_researcherOverrides: context_researcherAgentOverrides,
                });

                const agentConfig = { ...(config.agent ?? {}) } as NonNullable<typeof config.agent>;
                const agentConfigRecord = agentConfig as Record<string, Record<string, unknown>>;
                const internalAgentIds = registrations.map((registration) => registration.id);
                // Judged once, at the first request that asks: this hook and those of the plugins behind it still change the object.
                let takenAway: boolean | undefined;
                liveSessionState.isReduceTakenAway = () =>
                    (takenAway ??= reduceTakenAwayBy(config, internalAgentIds));
                for (const reg of registrations) {
                    if (typeof reg.prompt !== "string" || reg.prompt.length === 0) {
                        log(
                            `[eidnara] skipping hidden agent '${reg.id}' — prompt unavailable at config time (dir=${ctx.directory}); will re-register on a later complete pass`,
                        );
                        continue;
                    }
                    agentConfigRecord[reg.id] = buildHiddenAgentConfig(
                        reg.prompt,
                        reg.allowedTools,
                        reg.maxSteps,
                        reg.overrides,
                        reg.id,
                        reg.description,
                    );
                }
                const callerAgentConfig = denyTaskRoutingToCallerAgents(
                    agentConfigRecord,
                    internalAgentIds,
                );
                config.agent = callerAgentConfig as NonNullable<typeof config.agent>;
            } catch (error) {
                // Command and agent registration failures must not prevent plugin loading.
                // Registration failures retain the previous agent configuration.
                const e = error as { message?: string; stack?: string };
                log(
                    `[eidnara] config hook failed (commands/agents NOT registered; transform still active): ${e?.message ?? error}`,
                    e?.stack
                        ? { stackHead: e.stack.split("\n").slice(0, 6).join("\n") }
                        : undefined,
                );
            }
        },
    };
};

const plugin: PluginModule = {
    id: "eidnara-opencode",
    server,
};

export default plugin;
