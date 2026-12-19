import path from "node:path";
import type { Hooks, Plugin, PluginModule } from "@opencode-ai/plugin";

import {
    buildHiddenAgentConfig,
    buildHiddenAgentRegistrations,
} from "./agents/hidden-agent-registrations";
import { denyTaskRoutingToCallerAgents } from "./agents/permissions";
import { type LoadResultDetailed, loadPluginConfigDetailed } from "./config";
import { isCompactionEnabled } from "./config/agent-disable";
import { UnknownConfigKeyError } from "./config/schema/eidnara";
import { getEidnaraBuiltinCommands } from "./features/builtin-commands/commands";
import { CONTEXT_RESEARCHER_SYSTEM_PROMPT } from "./features/context/context-researcher/agent";
import {
    createLiveSessionState,
    MAX_LIVE_USAGE_SESSIONS,
} from "./hooks/context/live-session-state";
import {
    disposeNativeCaptureProjects,
    isNativeCaptureProject,
} from "./hooks/context/memory-capture-native";
import {
    COMPACTION_OFF_CAPABILITY,
    configureManagedDemandStart,
    createHostModuleClient,
    createLazyManagedDemandStart,
    type HostModuleClient,
} from "./hooks/context/module-transport";
import {
    type ConfigWarningDelivery,
    createConfigWarningDelivery,
    formatConfigWarning,
} from "./plugin/config-warning";
import {
    cleanupConflictWarnings,
    reconcileFoldAuthorityWarning,
    sendConflictWarning,
} from "./plugin/conflict-warning-hook";
import { createEventHandler } from "./plugin/event";
import { createSessionHooksAsync } from "./plugin/hooks/create-session-hooks";
import { createMessagesTransformHandler } from "./plugin/messages-transform";
import { registerRpcHandlers } from "./plugin/rpc-handlers";
import { createStartNoticeDelivery } from "./plugin/start-notice-delivery";
import { createToolRegistry } from "./plugin/tool-registry";
import { openCodeConfigRefusalNotice } from "./shared/config-refusal-notice";
import {
    type ConflictResult,
    detectConflicts,
    type ResolvedCompaction,
    resolveCompactionForBoot,
} from "./shared/conflict-detector";
import { getEidnaraStorageDir } from "./shared/data-path";
import { pluginFoldAuthority, publishOnChange } from "./shared/fold-authority-status";
import { createStartRefusalAnnouncer } from "./shared/host-lifecycle/start-notice";
import { setKeepSubagents } from "./shared/keep-subagents";
import { log } from "./shared/logger";
import { refreshModelLimitsFromApi } from "./shared/models-dev-cache";
import { createPromptSurfaceRuntime } from "./shared/prompt-surface-runtime";
import { EidnaraRpcServer } from "./shared/rpc-server";

const startRefusals = createStartRefusalAnnouncer(() => process.env);
const managedDemandStart = createLazyManagedDemandStart({
    declaringModuleUrl: import.meta.url,
    parentPackageName: "@eidnara/opencode",
    onRefusal: (reason, remediation) => startRefusals.refused(reason, remediation),
});

function desktopServerUrl(ctx: Parameters<Plugin>[0]): string | undefined {
    const serverUrl = (ctx as Record<string, unknown>).serverUrl;
    return serverUrl instanceof URL ? serverUrl.toString().replace(/\/$/, "") : undefined;
}

const server: Plugin = async (ctx) => {
    if (isNativeCaptureProject(ctx.directory)) return {};
    // ModelExecution child processes must not initialize Eidnara.
    // Do not use the buffered logger: it arms a flush timer and appends to the Eidnara log file.
    if (process.env.EIDNARA_MODEL_EXECUTION_CHILD === "1") {
        console.error(
            "[eidnara] model_execution child detected (EIDNARA_MODEL_EXECUTION_CHILD=1); skipping plugin startup",
        );
        return {};
    }
    let loadedPluginConfig: LoadResultDetailed;
    try {
        loadedPluginConfig = loadPluginConfigDetailed(ctx.directory);
    } catch (error) {
        if (!(error instanceof UnknownConfigKeyError)) throw error;
        log.error(`[eidnara] ${openCodeConfigRefusalNotice(error)}`);
        return {};
    }
    // The daemon start wiring follows the config load, so a refused instance leaves the listener as it was.
    configureManagedDemandStart(managedDemandStart);
    const startNotices = createStartNoticeDelivery(ctx.client);
    startRefusals.listen((notice) => {
        log(`[eidnara] ${notice}`);
        void startNotices.announce(notice);
    });
    const pluginConfig = loadedPluginConfig.config;
    const promptSurfaceRuntime = createPromptSurfaceRuntime({
        warn: (message) => log(`[eidnara] config warning: ${message}`),
    });
    setKeepSubagents(pluginConfig.keep_subagents === true);

    let configWarning: ConfigWarningDelivery | null = null;
    if (pluginConfig.configWarnings?.length) {
        for (const w of pluginConfig.configWarnings) {
            log(`[eidnara] config warning: ${w}`);
        }
        configWarning = createConfigWarningDelivery(
            ctx.client,
            formatConfigWarning(pluginConfig.configWarnings),
        );
        // sendIgnoredMessage routes TUI notifications to toasts and Desktop notifications to ignored messages via isTuiConnected().
        // Passing no agent, model, or variant records the ignored message with the defaults.
        // Using the defaults attributes the notice to the default agent rather than the session agent.
        // Using the defaults switches the model on the next user turn and invalidates the prefix cache.
        // `resolvePromptContext` reads real session messages and returns `null` for fresh or empty sessions.
        // A project with no session yet keeps the warning pending; the `chat.message` hook delivers it to the first session the user prompts.
        setTimeout(() => {
            void configWarning?.deliverToFirstSession();
        }, 3000);
    }

    // Pass `resolvedCompaction` explicitly because `detectConflicts` does not re-derive it from config files.
    // When Eidnara compaction is off, native `compaction.auto=true` is not a conflict.
    // When Eidnara compaction is off, native `compaction.auto=true` leaves the plugin enabled.
    //
    // `ctx.client.config.get()` returns the configuration shown by `opencode debug config`.
    // Native compaction state is read from `ctx.client.config.get()`, not re-derived from config files.
    // File-based re-derivation defaults `compaction.auto` to `true` when no configuration file resolves.
    // File-based detection can disable the plugin when `auto=false` is defined in an unresolved configuration layer.
    // If the resolved-config fetch fails or times out, conflict detection uses the file-based check.
    let conflictResult: ConflictResult | null = null;
    let resolvedCompaction: ResolvedCompaction | null = null;
    const consumerCapabilities: string[] = [];
    if (pluginConfig.enabled) {
        resolvedCompaction = await resolveCompactionForBoot(ctx.client);
        if (resolvedCompaction === null) {
            log(
                "[eidnara] resolved-config fetch failed; using file-based compaction detection (the running server's resolved config may differ — `opencode debug config` is authoritative)",
            );
        }
        conflictResult = detectConflicts(ctx.directory, {
            compactionEnabled: isCompactionEnabled(pluginConfig),
            resolvedCompaction: resolvedCompaction ?? undefined,
        });
        const findings = [...conflictResult.reasons, ...conflictResult.unresolved].join("; ");
        if (conflictResult.disposition === "disable") {
            // The `"disable"` disposition turns off Eidnara's context management (compaction and
            // nudges) alone, and `pluginConfig.enabled` stays true. The host module client
            // receives `COMPACTION_OFF_CAPABILITY` for this process.
            pluginConfig.compaction = { ...pluginConfig.compaction, enabled: false };
            consumerCapabilities.push(COMPACTION_OFF_CAPABILITY);
            log(`[eidnara] context management off due to conflicts, memory enabled: ${findings}`);
        } else if (conflictResult.disposition === "warn") {
            log(`[eidnara] configuration warning, plugin enabled: ${findings}`);
        } else {
            log("[eidnara] no conflicts detected, plugin enabled");
        }
    }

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
                log(`[eidnara] fold authority warning for ${sessionId} failed:`, error);
                return false;
            });
        }, MAX_LIVE_USAGE_SESSIONS),
    );

    const liveSessionState = createLiveSessionState();
    // Both transform modes route `eidnara_note`, `eidnara_reduce`, and the session commands through the daemon client; the instance owns the one client every consumer shares so disposal can tear down the connection it dialed.
    const moduleClient: HostModuleClient = createHostModuleClient(
        pluginConfig.host?.connection_file,
        consumerCapabilities,
    );

    const hooks = await createSessionHooksAsync({
        ctx,
        pluginConfig,
        liveSessionState,
        rustModeModuleClient: moduleClient,
        promptSurfaceRuntime,
        foldAuthority,
    });
    const eidnara = hooks.eidnara;

    const tools = createToolRegistry({
        pluginConfig,
        rustToolBackends: hooks.rustToolBackends ?? {},
        resolveSessionDirectory: hooks.resolveSessionDirectory,
        promptSurfaceRuntime,
        registrationPromptSurface: loadedPluginConfig.registrationPromptSurface,
    });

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
            client: ctx.client,
            liveSessionState,
            rustModeModuleClient: moduleClient,
            nativeCompaction: resolvedCompaction ?? undefined,
            foldAuthority,
        });
        rpcServer.start().catch((err) => {
            log(`[eidnara] RPC server failed to start: ${err}`);
        });

        // Startup warms the model-context-limit cache from OpenCode's SDK once.
        // The resolver refreshes model context limits from the OpenCode API.
        // Until refresh completes, resolution uses the persisted last-known-good limit, then 128k.
        //
        // Startup retries up to 3 times when OpenCode's provider service is unavailable.
        // The refresh runs fire-and-forget so it never blocks plugin initialization.
        //
        // Do NOT refresh periodically. A later refresh can lower a limit during an active session.
        void refreshModelLimitsFromApi(ctx.client, { retries: 3, retryDelayMs: 1000 });
    }

    if (conflictResult && conflictResult.disposition !== "none") {
        // The handler sends the warning to the project's last active session without awaiting it.
        // SAFETY: the conflict helpers read only `session.*` methods off the SDK client by name.
        void sendConflictWarning(
            ctx.client as unknown as Record<string, unknown>,
            ctx.directory,
            conflictResult,
            serverUrlStr,
        );
    } else if (pluginConfig.enabled) {
        // The handler removes leftover conflict warnings only when no conflict exists and pluginConfig.enabled.
        // SAFETY: same narrowed SDK-client shape as `sendConflictWarning`.
        void cleanupConflictWarnings(
            ctx.client as unknown as Record<string, unknown>,
            ctx.directory,
            serverUrlStr,
        );
    }

    // Only the setup wizard and `doctor` add the TUI sidebar entry; startup must not restore an entry the user removed.

    // Disposal matches `ownInstanceDirectory`, not a shared project identity.
    const ownInstanceDirectory = ctx.directory;

    return {
        tool: tools,
        event: createEventHandler({
            eidnara: {
                event: async (input) => {
                    await eidnara?.event?.(input);
                },
            },
            onInstanceDisposed: (disposedDirectory: string) => {
                if (path.resolve(disposedDirectory) !== path.resolve(ownInstanceDirectory)) return;
                try {
                    rpcServer?.stop();
                } catch {
                    // best-effort
                }
                log(
                    "[eidnara] instance disposed — stopped RPC server; stopping capture and disconnecting the daemon transport",
                );
                // Every reload builds a new client, so the old one is torn down here; otherwise its socket, channel poller, route handles, and ring mappings stay cached for the process lifetime.
                // A capture drain still running would redial that transport on its next daemon call
                // and prepare fresh private projects nobody disposes, and a user checkpoint still
                // resolving its directory would do the same, so capture stops first. The disposal
                // event settles only when this chain does, so the replacement instance never sees
                // this one's projects retired under it.
                return (eidnara?.closeMemoryCapture() ?? Promise.resolve())
                    .catch((error) => {
                        log(`[eidnara] native capture drain stop failed: ${error}`);
                    })
                    .then(() => {
                        moduleClient.disconnect();
                        // The private projects are process-global; a reloaded instance prepares fresh ones on demand.
                        return disposeNativeCaptureProjects(ctx.client);
                    })
                    .catch((error) => {
                        log(`[eidnara] native capture project cleanup failed: ${error}`);
                    });
            },
        }),
        // SAFETY: the wrapper matches the hook's runtime call shape; only its declared input type is narrower than the SDK's.
        "experimental.chat.messages.transform": createMessagesTransformHandler({
            eidnara,
            getEidnara: () => eidnara,
        }) as unknown as NonNullable<Hooks["experimental.chat.messages.transform"]>,
        "experimental.chat.system.transform": async (input, output) => {
            await eidnara?.["experimental.chat.system.transform"]?.(input, output);
        },
        "command.execute.before": async (input, output) => {
            await eidnara?.["command.execute.before"]?.(input, output);
        },
        "chat.message": async (input, output) => {
            // Fire-and-forget: a pending delivery must not delay the user's prompt.
            if (input.sessionID) {
                if (configWarning?.pending) void configWarning.deliverTo(input.sessionID);
                void startNotices.deliverTo(input.sessionID);
            }
            await eidnara?.["chat.message"]?.(input, output);
        },
        "tool.execute.after": async (input, _output) => {
            await eidnara?.["tool.execute.after"]?.(input);
        },
        "experimental.text.complete": async (input, output) => {
            await eidnara?.["experimental.text.complete"]?.(input, output);
        },
        config: async (config) => {
            try {
                if (pluginConfig.enabled !== true) {
                    return;
                }
                const commandConfig = {
                    ...(config.command ?? {}),
                    ...getEidnaraBuiltinCommands(isCompactionEnabled(pluginConfig)),
                    ...(pluginConfig.command ?? {}),
                };

                config.command = commandConfig;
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
