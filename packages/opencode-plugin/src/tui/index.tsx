/** @jsxImportSource @opentui/solid */

import { isAbsolute } from "node:path";
import type { TuiPlugin, TuiPluginApi, TuiThemeCurrent } from "@opencode-ai/plugin/tui";
import { createMemo } from "solid-js";
import packageJson from "../../package.json";
import { inspectPluginConfig, loadPluginConfig } from "../config";
import { isCompactionEnabled } from "../config/agent-disable";
import { shownPlainText, UnknownConfigKeyError } from "../config/schema/eidnara";
import { sessionDirectoryResolvesToHome } from "../features/context/project-identity";
import { openCodeConfigFileNotice } from "../shared/config-refusal-notice";
import {
    type ConflictResult,
    detectConflicts,
    resolveCompactionForBoot,
} from "../shared/conflict-detector";
import { fixConflicts } from "../shared/conflict-fixer";
import { formatThresholdPercent } from "../shared/format-threshold";
import { claimHomeDirectoryNotice, homeDirectoryNotice } from "../shared/home-directory-notice";
import { formatMemoryCount, formatMemoryStatus } from "../shared/rpc-types";
import { formatTailHygiene } from "../shared/tail-hygiene-status";
import { formatWindowDerivationLine } from "../shared/window-geometry";
import { HOST_SDK_READ_TIMEOUT_MS, withTimeout } from "../shared/with-timeout";
import { compactionOffSidebarRows, nativeCompactionContextLabel } from "./compaction-off";
import {
    type SocketNotification,
    startNotificationSocket,
    stopNotificationSocket,
} from "./data/notification-socket";
import {
    closeRpc,
    getRpcGeneration,
    hasLiveEndpoint,
    initRpcClient,
    loadStatusDetail,
    loadToastDurationMs,
    type StatusDetail,
} from "./data/session-rpc";
import {
    createSidebarContentSlot,
    kickRecompProgressRefresh,
    refreshSidebarSnapshot,
} from "./slots/sidebar-content";

const DEFAULT_TOAST_DURATION_MS = 5000;
let unifiedToastDurationMs = DEFAULT_TOAST_DURATION_MS;

async function refreshToastDurationMs(): Promise<void> {
    try {
        const resolved = await loadToastDurationMs();
        if (typeof resolved === "number" && Number.isFinite(resolved)) {
            unifiedToastDurationMs = resolved;
        }
    } catch {
        // The catch preserves the current value so later refreshes can retry.
    }
}

function getToastDurationMs(): number {
    return unifiedToastDurationMs;
}

const MAX_SHOWN_CONFIG_WARNINGS = 5;
const MAX_SHOWN_CONFIG_WARNING_CHARS = 512;

/** The remedy and any shown/total summary appear above the warning list, so both stay above wrapped warning text. */
function configWarningToastMessage(warnings: readonly string[]): string {
    const listed = warnings
        .slice(0, MAX_SHOWN_CONFIG_WARNINGS)
        .map((warning) => `- ${shownPlainText(warning, MAX_SHOWN_CONFIG_WARNING_CHARS)}`);
    return [
        "Eidnara config warning:",
        "Run `eidnara doctor --harness opencode` from this project to find its config files and the plugin log, then fix the settings and restart OpenCode.",
        ...(listed.length < warnings.length
            ? [`Showing ${listed.length} of ${warnings.length} warnings.`]
            : []),
        ...listed,
    ].join("\n");
}

function showConfigWarningsOnMount(
    api: TuiPluginApi,
    warnings: readonly string[],
    toastDurationMs: number | undefined,
): void {
    const message = configWarningToastMessage(warnings);
    // Startup config warnings use `DEFAULT_TOAST_DURATION_MS` when `toast_duration_ms` is 0 so the diagnostic stays visible.
    const durationOverrideMs =
        typeof toastDurationMs === "number" && toastDurationMs > 0
            ? toastDurationMs
            : DEFAULT_TOAST_DURATION_MS;
    let shown = false;
    api.slots.register({
        slots: {
            app() {
                if (!shown) {
                    shown = true;
                    queueMicrotask(() => {
                        if (api.lifecycle.signal.aborted) return;
                        showToast(api, { message, variant: "warning", durationOverrideMs });
                    });
                }
                return null;
            },
        },
    });
}

function showToast(
    api: TuiPluginApi,
    input: {
        message: string;
        variant: "info" | "warning" | "error" | "success";
        durationOverrideMs?: number;
    },
): void {
    const duration =
        typeof input.durationOverrideMs === "number" && Number.isFinite(input.durationOverrideMs)
            ? input.durationOverrideMs
            : getToastDurationMs();
    // A positive per-call override still shows a toast when toast_duration_ms is 0.
    if (!(duration > 0)) {
        return;
    }
    api.ui.toast({
        message: input.message,
        variant: input.variant,
        duration,
    });
}

function showConflictDialog(
    api: TuiPluginApi,
    directory: string,
    result: ConflictResult,
    redetect: () => ConflictResult,
) {
    const disabled = result.disposition === "disable";
    const findings = [...result.reasons, ...result.unresolved].join("\n");
    const stillWord = disabled ? "Disabled" : "Warning";
    api.ui.dialog.replace(() => (
        <api.ui.DialogConfirm
            title={disabled ? "⚠️ Eidnara Disabled" : "⚠️ Eidnara Warning"}
            message={`${findings}\n\nFix these conflicts automatically?`}
            onConfirm={() => {
                // `fixConflicts` edits only existing files and lets `writeFileSync` errors escape, so both
                // an empty action list and a thrown error mean the conflict stands.
                let actions: string[] = [];
                let failure: string | null = null;
                try {
                    actions = fixConflicts(directory, result);
                } catch (error) {
                    failure = error instanceof Error ? error.message : String(error);
                }
                // DialogConfirm calls dialog.clear() after onConfirm, so defer the next dialog
                setTimeout(() => {
                    if (failure !== null || actions.length === 0) {
                        const outcome =
                            failure !== null
                                ? `Editing the configuration failed: ${failure}\nEdits made before the failure were kept.`
                                : "No configuration file could be edited, so nothing changed.";
                        api.ui.dialog.replace(() => (
                            <api.ui.DialogAlert
                                title={`⚠️ Eidnara Still ${stillWord}`}
                                message={`${outcome}\n\n${findings}\n\nResolve these by hand, then restart OpenCode. Run \`eidnara doctor\` for the settings each conflict needs.`}
                                onConfirm={() => {
                                    showToast(api, {
                                        message: disabled
                                            ? "Eidnara remains disabled. Run: eidnara doctor"
                                            : "The configuration warning remains. Run: eidnara doctor",
                                        variant: "warning",
                                    });
                                }}
                            />
                        ));
                        return;
                    }
                    const actionSummary = actions.map((a) => `• ${a}`).join("\n");
                    const remaining = redetect();
                    // An unresolved source outlives any file edit, including one only the host observed.
                    const remainingFindings = [
                        ...remaining.reasons,
                        ...new Set([...result.unresolved, ...remaining.unresolved]),
                    ];
                    api.ui.dialog.replace(() => (
                        <api.ui.DialogAlert
                            title={
                                remainingFindings.length === 0
                                    ? "✅ Configuration Fixed"
                                    : "⚠️ Configuration Partly Fixed"
                            }
                            message={`${actionSummary}${
                                remainingFindings.length > 0
                                    ? `\n\nStill unresolved:\n${remainingFindings.map((f) => `• ${f}`).join("\n")}`
                                    : ""
                            }\n\nPlease restart OpenCode for changes to take effect.`}
                            onConfirm={() => {
                                showToast(api, {
                                    message: disabled
                                        ? "Restart OpenCode to enable Eidnara"
                                        : "Restart OpenCode to apply the fix",
                                    variant: "warning",
                                    durationOverrideMs: 10_000,
                                });
                            }}
                        />
                    ));
                }, 50);
            }}
            onCancel={() => {
                showToast(api, {
                    message: disabled
                        ? "Eidnara remains disabled. Run: eidnara doctor"
                        : "The configuration warning remains. Run: eidnara doctor",
                    variant: "warning",
                });
            }}
        />
    ));
}

function fmt(n: number): string {
    if (n >= 1_000_000) return `${(n / 1_000_000).toFixed(1)}M`;
    if (n >= 1_000) return `${Math.round(n / 1_000)}K`;
    return String(n);
}

function fmtBytes(n: number): string {
    if (n >= 1_048_576) return `${(n / 1_048_576).toFixed(1)} MB`;
    if (n >= 1_024) return `${Math.round(n / 1_024)} KB`;
    return `${n} B`;
}

function relTime(ms: number): string {
    const d = Date.now() - ms;
    if (d < 60_000) return "just now";
    if (d < 3_600_000) return `${Math.floor(d / 60_000)}m ago`;
    if (d < 86_400_000) return `${Math.floor(d / 3_600_000)}h ago`;
    return `${Math.floor(d / 86_400_000)}d ago`;
}

function getSessionId(api: TuiPluginApi): string | null {
    try {
        const route = api.route.current;
        if (route?.name === "session" && route.params?.sessionID) {
            return String(route.params.sessionID);
        }
    } catch {
        // ignore
    }
    return null;
}

const R = (props: { t: TuiThemeCurrent; l: string; v: string; fg?: string }) => (
    <box width="100%" flexDirection="row" justifyContent="space-between">
        <text fg={props.t.textMuted}>{props.l}</text>
        <text fg={props.fg ?? props.t.text}>{props.v}</text>
    </box>
);

const StatusDialog = (props: { api: TuiPluginApi; s: StatusDetail }) => {
    const theme = createMemo(() => (props.api as any).theme.current);
    const t = () => theme();
    const s = () => props.s;
    const compactionOff = () => s().compaction_enabled === false;

    const contextLimit = () =>
        s().contextLimit > 0
            ? s().contextLimit
            : s().usagePercentage > 0
              ? Math.round(s().inputTokens / (s().usagePercentage / 100))
              : 0;

    const elapsed = () => (s().lastResponseTime > 0 ? Date.now() - s().lastResponseTime : 0);

    const COLORS = {
        system: "#c084fc",
        docs: "#22d3ee",
        history_segments: "#60a5fa",
        facts: "#fbbf24",
        memories: "#34d399",
        profile: "#a3e635",
        conversation: "#f87171",
        toolCalls: "#fb923c",
        toolDefs: "#f472b6",
    };

    const breakdownSegments = () => {
        const d = s();
        const total = d.inputTokens || 1;
        const segs: Array<{ label: string; tokens: number; color: string; detail?: string }> = [];

        if (d.systemPromptTokens > 0)
            segs.push({ label: "System", tokens: d.systemPromptTokens, color: COLORS.system });
        if (d.docsTokens > 0)
            segs.push({ label: "Docs", tokens: d.docsTokens, color: COLORS.docs });
        if (!compactionOff() && d.history_segmentTokens > 0)
            segs.push({
                label: "HistorySegments",
                tokens: d.history_segmentTokens,
                color: COLORS.history_segments,
                detail: `(${d.history_segmentCount})`,
            });
        if (d.factTokens > 0)
            segs.push({
                label: "Facts",
                tokens: d.factTokens,
                color: COLORS.facts,
            });
        if (d.memoryTokens > 0)
            segs.push({
                label: "Memories",
                tokens: d.memoryTokens,
                color: COLORS.memories,
                detail: `(${d.memoryBlockCount})`,
            });
        if (d.profileTokens > 0)
            segs.push({ label: "User Profile", tokens: d.profileTokens, color: COLORS.profile });

        if (d.conversationTokens > 0)
            segs.push({
                label: "Conversation*",
                tokens: d.conversationTokens,
                color: COLORS.conversation,
            });
        if (d.toolCallTokens > 0)
            segs.push({ label: "Tool Calls", tokens: d.toolCallTokens, color: COLORS.toolCalls });
        if (d.toolDefinitionTokens > 0)
            segs.push({
                label: "Tool Defs",
                tokens: d.toolDefinitionTokens,
                color: COLORS.toolDefs,
            });

        return { segs, total };
    };

    const barSegments = () => breakdownSegments().segs.filter((seg) => seg.tokens > 0);

    return (
        <box
            flexDirection="column"
            width="100%"
            paddingLeft={2}
            paddingRight={2}
            paddingTop={1}
            paddingBottom={1}
        >
            {/* Title */}
            <box justifyContent="center" width="100%" marginBottom={1} flexDirection="row" gap={2}>
                <text fg={t().accent}>
                    <b>⚡ Eidnara Status</b>
                </text>
                <text fg={t().textMuted}>v{packageJson.version}</text>
            </box>

            <box flexDirection="row" justifyContent="space-between" width="100%">
                {compactionOff() ? (
                    <text fg={t().accent}>
                        <b>{nativeCompactionContextLabel(s())}</b>
                    </text>
                ) : (
                    <text
                        fg={
                            s().usagePercentage >= 80
                                ? t().error
                                : s().usagePercentage >= 65
                                  ? t().warning
                                  : t().accent
                        }
                    >
                        <b>{s().usagePercentage.toFixed(1)}%</b> /{" "}
                        {formatThresholdPercent(s().executeThreshold)}%
                        {s().executeThresholdClamped ? "*" : ""}
                    </text>
                )}
                <text
                    fg={
                        compactionOff()
                            ? t().accent
                            : s().usagePercentage >= 80
                              ? t().error
                              : s().usagePercentage >= 65
                                ? t().warning
                                : t().accent
                    }
                >
                    {fmt(s().inputTokens)} / {contextLimit() > 0 ? fmt(contextLimit()) : "?"} tokens
                </text>
            </box>
            {s().windowGeometry && (
                <text fg={t().textMuted}>
                    {formatWindowDerivationLine(s().inputTokens, s().windowGeometry!)}
                </text>
            )}

            {/* Segmented breakdown bar: flex row of colored boxes filling
                the dialog width. See barSegments comment above. */}
            <box width="100%" flexDirection="row" height={1}>
                {barSegments().map((seg) => (
                    <box
                        flexGrow={Math.max(1, seg.tokens)}
                        flexBasis={0}
                        height={1}
                        backgroundColor={seg.color}
                    />
                ))}
            </box>

            {/* Breakdown legend */}
            <box flexDirection="column">
                {breakdownSegments().segs.map((seg) => {
                    const pct = ((seg.tokens / breakdownSegments().total) * 100).toFixed(1);
                    return (
                        <box width="100%" flexDirection="row" justifyContent="space-between">
                            <text fg={seg.color}>
                                {seg.label} {seg.detail ?? ""}
                            </text>
                            <text fg={t().textMuted}>
                                {fmt(seg.tokens)} ({pct}%)
                            </text>
                        </box>
                    );
                })}
                <text fg={t().textMuted}>
                    * Conversation includes Reasoning; hygiene excludes it
                </text>
                {s().tailHygiene !== undefined && (
                    <R
                        t={t()}
                        l="Hygiene"
                        v={formatTailHygiene(s().tailHygiene!)}
                        fg={s().tailHygiene!.evaluable ? t().accent : t().warning}
                    />
                )}
            </box>

            {/* HistorySummarizer progress, full width; the server reports it only while a
                run is active or has just finished. */}
            {!compactionOff() &&
                s().recompProgress &&
                (() => {
                    const p = s().recompProgress!;
                    const verb =
                        p.kind === "upgrade" ? "Upgrade" : p.kind === "embed" ? "Embed" : "Recomp";
                    return (
                        <box marginTop={1} width="100%" flexDirection="column">
                            <text fg={t().text}>
                                <b>{verb}</b>
                            </text>
                            {(() => {
                                if (p.phase === "recomp") {
                                    const frac =
                                        p.totalMessages > 0
                                            ? p.processedMessages / p.totalMessages
                                            : 0;
                                    const width = 24;
                                    const filled = Math.round(
                                        Math.max(0, Math.min(1, frac)) * width,
                                    );
                                    const bar =
                                        p.totalMessages > 0
                                            ? `[${"█".repeat(filled)}${"░".repeat(width - filled)}]`
                                            : "(starting…)";
                                    const activeLabel =
                                        p.kind === "upgrade"
                                            ? "upgrading"
                                            : p.kind === "embed"
                                              ? "embedding"
                                              : "comparting";
                                    return (
                                        <>
                                            <R
                                                t={t()}
                                                l={activeLabel}
                                                v={
                                                    p.totalMessages > 0
                                                        ? `${bar} ${Math.round(frac * 100)}%`
                                                        : bar
                                                }
                                                fg={t().warning}
                                            />
                                            {p.note ? (
                                                <R
                                                    t={t()}
                                                    l="Status"
                                                    v={p.note}
                                                    fg={t().textMuted}
                                                />
                                            ) : null}
                                            {p.kind === "embed" ? (
                                                <R
                                                    t={t()}
                                                    l="HistorySegments"
                                                    v={`${p.processedMessages}/${p.totalMessages} embedded`}
                                                    fg={t().textMuted}
                                                />
                                            ) : (
                                                <R
                                                    t={t()}
                                                    l="HistorySegments"
                                                    v={`${p.history_segmentsCreated} (${p.passCount} pass${p.passCount === 1 ? "" : "es"})`}
                                                    fg={t().textMuted}
                                                />
                                            )}
                                        </>
                                    );
                                }
                                if (p.phase === "migration")
                                    return (
                                        <R
                                            t={t()}
                                            l="Status"
                                            v={p.note ?? "Migrating memories ⟳"}
                                            fg={t().warning}
                                        />
                                    );
                                if (p.phase === "done")
                                    return (
                                        <R
                                            t={t()}
                                            l="Status"
                                            v={`✓ ${verb} complete`}
                                            fg={t().accent}
                                        />
                                    );
                                if (p.phase === "skipped")
                                    return (
                                        <R
                                            t={t()}
                                            l="Status"
                                            v={p.message ?? `${verb} stopped early`}
                                            fg={t().textMuted}
                                        />
                                    );
                                return (
                                    <R
                                        t={t()}
                                        l="Status"
                                        v={`✗ ${verb} failed${p.message ? `: ${p.message}` : ""}`}
                                        fg={t().error}
                                    />
                                );
                            })()}
                        </box>
                    );
                })()}

            <box flexDirection="row" width="100%" marginTop={1} gap={4}>
                {compactionOff() ? (
                    <box flexDirection="column" flexGrow={1} flexBasis={0}>
                        <text fg={t().text}>
                            <b>Knowledge</b>
                        </text>
                        {compactionOffSidebarRows(s()).map((row) => (
                            <R
                                t={t()}
                                l={row.label}
                                v={row.value}
                                fg={row.label === "Memories" ? t().accent : t().textMuted}
                            />
                        ))}
                        {s().readyConditionalNoteCount > 0 && (
                            <R
                                t={t()}
                                l="Conditional Notes"
                                v={`${s().readyConditionalNoteCount} ready`}
                                fg={t().accent}
                            />
                        )}
                        {s().lastMemoryClassifierRunAt && (
                            <R
                                t={t()}
                                l="MemoryClassifier"
                                v={`last ${relTime(s().lastMemoryClassifierRunAt!)}`}
                                fg={t().textMuted}
                            />
                        )}
                    </box>
                ) : (
                    <>
                        <box flexDirection="column" flexGrow={1} flexBasis={0}>
                            <text fg={t().text}>
                                <b>Tags</b>
                            </text>
                            <R
                                t={t()}
                                l="Active"
                                v={`${s().activeTags} (~${fmtBytes(s().activeBytes)})`}
                            />
                            <R t={t()} l="Dropped" v={String(s().droppedTags)} />
                            <R t={t()} l="Total" v={String(s().totalTags)} fg={t().textMuted} />
                            <box marginTop={1}>
                                <text fg={t().text}>
                                    <b>Pending Queue</b>
                                </text>
                            </box>
                            <R
                                t={t()}
                                l="Drops"
                                v={String(s().pendingOpsCount)}
                                fg={s().pendingOpsCount > 0 ? t().warning : t().textMuted}
                            />
                            <box marginTop={1}>
                                <text fg={t().text}>
                                    <b>Cache TTL</b>
                                </text>
                            </box>
                            <R t={t()} l="Configured" v={s().cacheTtl} />
                            <R
                                t={t()}
                                l="Last response"
                                v={
                                    s().lastResponseTime > 0
                                        ? `${Math.round(elapsed() / 1000)}s ago`
                                        : "never"
                                }
                            />
                            <R
                                t={t()}
                                l="Remaining"
                                v={
                                    s().cacheExpired
                                        ? "expired"
                                        : s().cacheNeverExpires
                                          ? "never expires (always-warm lane)"
                                          : `${Math.round(s().cacheRemainingMs / 1000)}s`
                                }
                                fg={s().cacheExpired ? t().warning : t().textMuted}
                            />
                            <R
                                t={t()}
                                l="Auto-execute"
                                v={
                                    s().cacheExpired
                                        ? "yes (expired)"
                                        : s().cacheNeverExpires
                                          ? `at ≥${formatThresholdPercent(s().executeThreshold)}%`
                                          : `at TTL or ≥${formatThresholdPercent(s().executeThreshold)}%`
                                }
                                fg={t().textMuted}
                            />
                            <box marginTop={1}>
                                <text fg={t().text}>
                                    <b>Memory</b>
                                </text>
                            </box>
                            <R
                                t={t()}
                                l="Active"
                                v={
                                    s().memoryState && s().memoryState !== "available"
                                        ? formatMemoryStatus(s())
                                        : formatMemoryCount(s())
                                }
                                fg={
                                    s().memoryState && s().memoryState !== "available"
                                        ? t().warning
                                        : t().accent
                                }
                            />
                            <R
                                t={t()}
                                l="Injected"
                                v={String(s().memoryBlockCount)}
                                fg={t().textMuted}
                            />
                        </box>
                        <box flexDirection="column" flexGrow={1} flexBasis={0}>
                            <text fg={t().text}>
                                <b>Reductions</b>
                            </text>
                            <R
                                t={t()}
                                l="Execute threshold"
                                v={`${formatThresholdPercent(s().executeThreshold)}%${s().executeThresholdClamped ? "*" : ""}`}
                            />
                            <R
                                t={t()}
                                l="Last reduce anchor"
                                v={`${fmt(s().lastNudgeTokens)} tok`}
                            />
                            <box marginTop={1}>
                                <text fg={t().text}>
                                    <b>Context Details</b>
                                </text>
                            </box>
                            <R
                                t={t()}
                                l="Protected tags"
                                v={String(s().protectedTagCount)}
                                fg={t().textMuted}
                            />
                            <R
                                t={t()}
                                l="Subagent"
                                v={s().isSubagent ? "yes" : "no"}
                                fg={t().textMuted}
                            />
                            <box marginTop={1}>
                                <text fg={t().text}>
                                    <b>History Compression</b>
                                </text>
                            </box>
                            {typeof s().boundaryPresent === "boolean" && (
                                <R
                                    t={t()}
                                    l="Boundary"
                                    v={s().boundaryPresent ? "present" : "absent"}
                                />
                            )}
                            {s().coverageOrdinal !== undefined && (
                                <R
                                    t={t()}
                                    l="Coverage ordinal"
                                    v={
                                        s().coverageOrdinal == null
                                            ? "none"
                                            : String(s().coverageOrdinal)
                                    }
                                />
                            )}
                            {typeof s().boundaryPresent === "boolean" && (
                                <R
                                    t={t()}
                                    l="HistorySegments"
                                    v={String(s().history_segmentCount)}
                                />
                            )}
                            <R
                                t={t()}
                                l="History block"
                                v={`~${fmt(s().historyBlockTokens)} tok`}
                            />
                            {s().compressionBudget != null && (
                                <R
                                    t={t()}
                                    l="Budget"
                                    v={`~${fmt(s().compressionBudget!)} tok (${s().compressionUsage} used)`}
                                />
                            )}
                            {s().lastMemoryClassifierRunAt && (
                                <R
                                    t={t()}
                                    l="MemoryClassifier"
                                    v={`last ${relTime(s().lastMemoryClassifierRunAt!)}`}
                                    fg={t().textMuted}
                                />
                            )}
                        </box>
                    </>
                )}
            </box>

            {/* Compaction timing, from the same helper the text status uses */}
            {(s().compactionTiming?.length ?? 0) > 0 && (
                <box marginTop={1} width="100%" flexDirection="column">
                    <text fg={t().text}>
                        <b>Compaction Timing</b>
                    </text>
                    {s()
                        .compactionTiming?.slice(1)
                        .map((line) => (
                            <text fg={t().textMuted}>{line.replace(/^- /, "")}</text>
                        ))}
                </box>
            )}

            {(s().foldAuthorityLines?.length ?? 0) > 0 && (
                <box marginTop={1} width="100%" flexDirection="column">
                    <text fg={t().text}>
                        <b>Fold Authority</b>
                    </text>
                    {s()
                        .foldAuthorityLines?.slice(1)
                        .map((line) => (
                            <text fg={line.startsWith("- ⚠") ? t().warning : t().textMuted}>
                                {line.replace(/^- /, "")}
                            </text>
                        ))}
                </box>
            )}

            {/* Error (full width, conditional) */}
            {s().lastTransformError && (
                <box marginTop={1} width="100%">
                    <text fg={t().error}>⚠ {s().lastTransformError}</text>
                </box>
            )}

            <box marginTop={1} width="100%">
                <text fg={t().text}>
                    <b>Model Execution</b>
                </text>
                <R t={t()} l="AWS credentials" v={s().awsCredentials} fg={t().textMuted} />
                {s().searchAdmission && (
                    <R
                        t={t()}
                        l="Search admission"
                        v={s().searchAdmission ?? ""}
                        fg={t().textMuted}
                    />
                )}
            </box>

            <box marginTop={1} width="100%">
                <text fg={t().text}>
                    <b>Logger</b>
                </text>
                <R
                    t={t()}
                    l="Swallowed writes"
                    v={String(s().loggerDiagnostics?.swallowedWriteCount ?? 0)}
                    fg={
                        (s().loggerDiagnostics?.swallowedWriteCount ?? 0) > 0
                            ? t().error
                            : t().textMuted
                    }
                />
                {s().loggerDiagnostics?.lastErrorMessage && (
                    <R
                        t={t()}
                        l="Last error"
                        v={s().loggerDiagnostics?.lastErrorMessage ?? ""}
                        fg={t().error}
                    />
                )}
                {s().loggerDiagnostics?.lastErrorTime && (
                    <R
                        t={t()}
                        l="Last error time"
                        v={s().loggerDiagnostics?.lastErrorTime ?? ""}
                        fg={t().textMuted}
                    />
                )}
            </box>

            {/* Footer */}
            <box marginTop={1} justifyContent="flex-end" width="100%">
                <text fg={t().textMuted}>Esc to close</text>
            </box>
        </box>
    );
};

function getModelKeyFromMessages(api: TuiPluginApi, sessionId: string): string | undefined {
    try {
        const msgs = api.state.session.messages(sessionId);
        for (let i = msgs.length - 1; i >= 0; i--) {
            const msg = msgs[i] as Record<string, unknown>;
            if (msg.role === "assistant" && msg.providerID && msg.modelID) {
                return `${msg.providerID}/${msg.modelID}`;
            }
            if (msg.role === "user") {
                const model = msg.model as Record<string, unknown> | undefined;
                if (model?.providerID && model?.modelID) {
                    return `${model.providerID}/${model.modelID}`;
                }
            }
        }
    } catch {
        // `getModelKeyFromMessages` treats host message state as optional.
    }
    return undefined;
}

async function showStatusDialog(
    api: TuiPluginApi,
    targetSessionId = getSessionId(api),
): Promise<boolean> {
    const sessionId = targetSessionId;
    if (!sessionId) {
        showToast(api, { message: "No active session", variant: "warning" });
        return false;
    }

    const directory = api.state.path.directory ?? "";
    const modelKey = getModelKeyFromMessages(api, sessionId);
    const detail = await loadStatusDetail(sessionId, directory, modelKey);
    if (getSessionId(api) !== sessionId) return false;

    // Resolve only after the dialog closes so callers queue subsequent dialogs afterward.
    return new Promise((resolve) => {
        api.ui.dialog.replace(
            () => <StatusDialog api={api} s={detail} />,
            () => resolve(true),
        );
    });
}

function showResultDialog(api: TuiPluginApi, title: string, message: string): Promise<boolean> {
    return new Promise((resolve) => {
        api.ui.dialog.replace(
            () => <api.ui.DialogAlert title={title} message={message} onConfirm={() => {}} />,
            () => resolve(true),
        );
    });
}

type TuiProbeResult = {
    hostConstructed: boolean;
    hostThrew: string | null;
    customThrew: string | null;
    opencodeVersion: string;
    hostPainted: boolean | null;
    hostPaint: string;
};

function probeErrorMessage(error: unknown): string {
    const message = error instanceof Error ? error.message : String(error);
    return message.replace(/\s+/g, " ").trim() || "unknown error";
}

function probeVersion(api: TuiPluginApi): string {
    try {
        const version = api.app?.version;
        return typeof version === "string" && version.length > 0 ? version : "unavailable";
    } catch {
        return "unavailable";
    }
}

function renderTuiProbeHostArm(api: TuiPluginApi, result: TuiProbeResult): void {
    try {
        api.ui.dialog.replace(() => {
            try {
                const element = (
                    <api.ui.DialogAlert
                        title="Eidnara TUI probe: host arm"
                        message="Host-owned dialog probe is rendering. It will be replaced after 500ms."
                        onConfirm={() => {}}
                    />
                );
                result.hostConstructed = true;
                return element;
            } catch (error) {
                result.hostThrew = probeErrorMessage(error);
                return null;
            }
        });
    } catch (error) {
        result.hostThrew ??= probeErrorMessage(error);
    }
}

function renderTuiProbeCustomArm(api: TuiPluginApi, result: TuiProbeResult): void {
    try {
        api.ui.dialog.replace(() => {
            try {
                return (
                    <box>
                        <text>probe</text>
                    </box>
                );
            } catch (error) {
                result.customThrew = probeErrorMessage(error);
                return null;
            }
        });
    } catch (error) {
        result.customThrew ??= probeErrorMessage(error);
    }
}

async function waitForTuiProbeHostPaint(api: TuiPluginApi, result: TuiProbeResult): Promise<void> {
    if (result.hostThrew !== null) {
        result.hostPainted = false;
        result.hostPaint = "not_reached_host_threw";
        return;
    }

    type ProbeRenderer = {
        once?: (event: string, listener: () => void) => unknown;
        removeListener?: (event: string, listener: () => void) => unknown;
    };
    let renderer: ProbeRenderer | undefined;
    try {
        // SAFETY: the probe reads only `once` and `removeListener`, and checks `once` before use.
        renderer = api.renderer as unknown as ProbeRenderer;
    } catch {
        // The probe treats the host renderer as optional.
    }
    if (!renderer || typeof renderer.once !== "function") {
        await new Promise<void>((resolve) => setTimeout(resolve, 500));
        result.hostPainted = null;
        result.hostPaint = "no_frame_signal_after_500ms_visual_confirmation_required";
        return;
    }

    await new Promise<void>((resolve) => {
        let settled = false;
        const onFrame = () => {
            if (settled) return;
            settled = true;
            if (timer) clearTimeout(timer);
            renderer.removeListener?.("frame", onFrame);
            result.hostPainted = true;
            result.hostPaint = "observed_renderer_frame";
            resolve();
        };
        const timer = setTimeout(() => {
            if (settled) return;
            settled = true;
            renderer?.removeListener?.("frame", onFrame);
            result.hostPainted = null;
            result.hostPaint = "no_frame_after_500ms_visual_confirmation_required";
            resolve();
        }, 500);
        try {
            renderer.once?.("frame", onFrame);
        } catch (error) {
            if (settled) return;
            settled = true;
            clearTimeout(timer);
            renderer.removeListener?.("frame", onFrame);
            result.hostPainted = null;
            result.hostPaint = `frame_signal_error_${probeErrorMessage(error)}`;
            resolve();
        }
    });
}

function tuiProbeSummary(result: TuiProbeResult): string[] {
    return [
        `host_constructed=${String(result.hostConstructed)}`,
        `host_threw=${result.hostThrew ?? "false"}`,
        `custom_threw=${result.customThrew ?? "false"}`,
        `opencode_version=${result.opencodeVersion}`,
        `host_painted=${result.hostPainted === null ? "unknown" : String(result.hostPainted)}`,
        `host_paint=${result.hostPaint}`,
    ];
}

function reportTuiProbe(api: TuiPluginApi, result: TuiProbeResult): void {
    const lines = tuiProbeSummary(result);
    for (const line of lines) {
        console.error(`[eidnara-probe] ${line}`);
    }

    const summary = lines.join("\n");
    if (result.customThrew === null) {
        try {
            api.ui.dialog.replace(() => (
                <box>
                    <text>{summary}</text>
                </box>
            ));
            return;
        } catch (error) {
            console.error(`[eidnara-probe] summary_custom_threw=${probeErrorMessage(error)}`);
        }
    }

    if (result.hostThrew === null) {
        try {
            api.ui.dialog.replace(() => (
                <api.ui.DialogAlert
                    title="Eidnara TUI probe"
                    message={summary}
                    onConfirm={() => {}}
                />
            ));
            return;
        } catch (error) {
            console.error(`[eidnara-probe] summary_host_threw=${probeErrorMessage(error)}`);
        }
    }

    console.error("[eidnara-probe] summary_rendered=console_only");
}

async function runTuiProbe(api: TuiPluginApi): Promise<void> {
    const result: TuiProbeResult = {
        hostConstructed: false,
        hostThrew: null,
        customThrew: null,
        opencodeVersion: probeVersion(api),
        hostPainted: null,
        hostPaint: "not_checked",
    };

    renderTuiProbeHostArm(api, result);
    await waitForTuiProbeHostPaint(api, result);

    renderTuiProbeCustomArm(api, result);
    reportTuiProbe(api, result);
}

/**
 * Registers the palette entries through `api.keymap.registerLayer` and falls
 * back to `api.command.register` on hosts without a keymap layer API. Hosts
 * with neither get no palette entries; the server-registered `/ctx-*` slash
 * commands still reach the same dialogs through notifications.
 */
function registerCommandPaletteEntries(api: TuiPluginApi, options: { status: boolean }): void {
    type ApiAny = {
        keymap?: {
            registerLayer?: (layer: {
                commands: Array<Record<string, unknown>>;
                bindings: Array<Record<string, unknown>>;
            }) => unknown;
        };
        command?: {
            register?: (cb: () => Array<Record<string, unknown>>) => unknown;
        };
    };
    // SAFETY: every entry passed through `ApiAny` sets the required fields of its host entry type:
    // `TuiCommand` for `command.register` and the keymap layer command for `registerLayer`.
    const apiAny = api as unknown as ApiAny;

    if (typeof apiAny.keymap?.registerLayer === "function") {
        try {
            apiAny.keymap.registerLayer({
                commands: [
                    ...(options.status
                        ? [
                              {
                                  namespace: "palette",
                                  name: "eidnara.status",
                                  title: "Eidnara: Status",
                                  category: "Eidnara",
                                  run() {
                                      showStatusDialog(api);
                                  },
                              },
                          ]
                        : []),
                    {
                        namespace: "palette",
                        name: "ctx-tui-probe",
                        title: "Eidnara: TUI Probe",
                        category: "Eidnara",
                        run() {
                            void runTuiProbe(api);
                        },
                    },
                ],
                bindings: [],
            });
            return;
        } catch (err) {
            console.debug(
                "[eidnara-tui] keymap.registerLayer threw; falling back to command.register",
                err,
            );
        }
    }

    if (typeof apiAny.command?.register === "function") {
        apiAny.command.register(() => [
            ...(options.status
                ? [
                      {
                          title: "Eidnara: Status",
                          value: "eidnara.status",
                          category: "Eidnara",
                          onSelect() {
                              showStatusDialog(api);
                          },
                      },
                  ]
                : []),
            {
                title: "Eidnara: TUI Probe",
                value: "ctx-tui-probe",
                category: "Eidnara",
                onSelect() {
                    void runTuiProbe(api);
                },
            },
        ]);
        return;
    }
}

async function resolveInstanceDirectory(api: TuiPluginApi): Promise<string | undefined> {
    const known = api.state.path.directory;
    if (typeof known === "string" && isAbsolute(known)) return known;
    const abort = new AbortController();
    try {
        const reply = await withTimeout(
            api.client.path.get(undefined, { signal: abort.signal }),
            HOST_SDK_READ_TIMEOUT_MS,
            "OpenCode instance path lookup timed out",
        );
        const resolved = reply.data?.directory;
        return typeof resolved === "string" && isAbsolute(resolved) ? resolved : undefined;
    } catch {
        abort.abort();
        return undefined;
    }
}

function showConfigFileDialog(api: TuiPluginApi, message: string): void {
    api.ui.dialog.replace(() => (
        <api.ui.DialogAlert title="Eidnara configuration" message={message} onConfirm={() => {}} />
    ));
}

const HOME_DIRECTORY_NOTICE_TOAST_MS = 15_000;
const HOME_DIRECTORY_NOTICE_WATCH_MS = 1_000;

function homeNoticeTarget(api: TuiPluginApi, launchDirectory: string): string | undefined {
    try {
        if (api.route.current?.name === "home") return launchDirectory;
        const sessionId = getSessionId(api);
        if (sessionId === null) return undefined;
        const sessions = api.state.session as {
            get?: (id: string) => { directory?: unknown } | undefined;
        };
        const saved = sessions.get?.(sessionId)?.directory;
        return typeof saved === "string" && isAbsolute(saved) ? saved : undefined;
    } catch {
        // If a host state lookup throws, a later poll can retry it.
        return undefined;
    }
}

/**
 * When a directory resolves to the home directory and `allow_home_project` is off, the server
 * disables Eidnara for that directory. The TUI evaluates `enabled` and `allow_home_project` using
 * the target directory's config. `servedDirectory` is a launch directory whose live endpoint
 * shows a bound project.
 */
function homeNoticeApplies(target: string, servedDirectory: string | undefined): boolean {
    if (target === servedDirectory || !sessionDirectoryResolvesToHome(target)) return false;
    try {
        const { config } = inspectPluginConfig(target);
        return config.enabled !== false && !config.allow_home_project;
    } catch {
        return false;
    }
}

function homeDirectoryToastMessage(): string {
    return homeDirectoryNotice({
        effect:
            "While allow_home_project is off in the user config this TUI reads, an OpenCode server reading " +
            "the same config turns Eidnara off here, with no context management and no project memory",
        goal: "To turn Eidnara on here",
        harness: "OpenCode",
        reread: "restart OpenCode so its server reads that file",
    });
}

/**
 * On `app` mount, the watch begins polling the visible target. It stops at the first applicable
 * target even if `claimHomeDirectoryNotice()` returns false.
 */
function registerHomeDirectoryNotice(
    api: TuiPluginApi,
    launchDirectory: string,
    servedDirectory: string | undefined,
): void {
    let started = false;
    let checkedTarget: string | undefined;
    let timer: ReturnType<typeof setInterval> | undefined;
    const stop = () => {
        if (timer !== undefined) clearInterval(timer);
        timer = undefined;
    };
    const check = () => {
        if (api.lifecycle.signal.aborted) return stop();
        const target = homeNoticeTarget(api, launchDirectory);
        if (target === undefined || target === checkedTarget) return;
        checkedTarget = target;
        if (!homeNoticeApplies(target, servedDirectory)) return;
        stop();
        if (!claimHomeDirectoryNotice()) return;
        showToast(api, {
            message: homeDirectoryToastMessage(),
            variant: "warning",
            durationOverrideMs: HOME_DIRECTORY_NOTICE_TOAST_MS,
        });
    };
    api.lifecycle.onDispose(stop);
    api.slots.register({
        slots: {
            app() {
                if (!started) {
                    started = true;
                    queueMicrotask(() => {
                        if (api.lifecycle.signal.aborted) return;
                        timer = setInterval(check, HOME_DIRECTORY_NOTICE_WATCH_MS);
                        check();
                    });
                }
                return null;
            },
        },
    });
}

const tui: TuiPlugin = async (api, _options, _meta) => {
    const directory = await resolveInstanceDirectory(api);
    if (directory === undefined) return;
    // The TUI gates RPC discovery and socket startup so disabled installations perform no idle work.
    // `isCompactionEnabled` receives the loaded config to avoid deriving compaction mode from `directory` alone.
    let pluginConfig: ReturnType<typeof loadPluginConfig> | undefined;
    try {
        pluginConfig = loadPluginConfig(directory);
    } catch (error) {
        if (error instanceof UnknownConfigKeyError) {
            showConfigFileDialog(api, openCodeConfigFileNotice(error));
            if (!(await hasLiveEndpoint(directory))) return;
        }
    }
    // The entry reports config warnings even when the plugin is disabled.
    if (pluginConfig?.configWarnings?.length) {
        showConfigWarningsOnMount(api, pluginConfig.configWarnings, pluginConfig.toast_duration_ms);
    }
    if (pluginConfig?.enabled === false) return;
    // `resolveCompactionForBoot` uses host-resolved config because the scanner treats missing config as enabled.
    const resolvedCompaction = await resolveCompactionForBoot(api.client);
    const compactionEnabled = isCompactionEnabled(pluginConfig ?? {});
    const conflictResult = detectConflicts(directory, {
        compactionEnabled,
        resolvedCompaction: resolvedCompaction ?? undefined,
    });
    if (conflictResult.disposition !== "none") {
        // The running host keeps its boot configuration, so the repair is re-checked against the files.
        showConflictDialog(api, directory, conflictResult, () =>
            detectConflicts(directory, { compactionEnabled }),
        );
    }
    if (conflictResult.disposition === "disable") return;
    const refusedHome =
        pluginConfig !== undefined &&
        !pluginConfig.allow_home_project &&
        sessionDirectoryResolvesToHome(directory);
    // A live endpoint confirms that the server bound a project in the launch directory.
    const serverBound = refusedHome && (await hasLiveEndpoint(directory));
    if (pluginConfig !== undefined && !pluginConfig.allow_home_project) {
        registerHomeDirectoryNotice(api, directory, serverBound ? directory : undefined);
    }
    if (refusedHome && !serverBound) {
        registerCommandPaletteEntries(api, { status: false });
        return;
    }

    initRpcClient(directory);

    const sidebarSlot = createSidebarContentSlot(api);
    api.slots.register(sidebarSlot);

    // The server registers the `/ctx-*` slash commands and pushes dialog
    // requests over the notification socket; the palette entries below are the
    // TUI-side shortcuts to the same dialogs.
    registerCommandPaletteEntries(api, { status: true });

    // The server pushes queued notifications over one persistent WebSocket.
    // A persistent WebSocket avoids the idle CPU cost of a 500 ms HTTP poll.
    // The socket includes the active session in its hello so the server scopes delivery.
    // The notification handler rechecks the active session because it can change between queueing and delivery.
    const handleNotification = async (n: SocketNotification): Promise<boolean> => {
        const requestedSessionId = getSessionId(api);
        const generation = getRpcGeneration();
        // The notification handler returns `false` for another session so the notification remains unacknowledged.
        // gets it.
        if (n.sessionId !== undefined && n.sessionId !== requestedSessionId) {
            return false;
        }
        if (n.type === "toast") {
            const p = n.payload;
            showToast(api, {
                message: String(p.message ?? ""),
                variant: (p.variant as "info" | "warning" | "error" | "success") ?? "info",
                durationOverrideMs:
                    typeof p.duration === "number" && Number.isFinite(p.duration)
                        ? p.duration
                        : undefined,
            });
            return true;
        }
        if (n.type !== "action") return false;
        const action = n.payload?.action;
        const stillActive = () =>
            getRpcGeneration() === generation && getSessionId(api) === requestedSessionId;
        if (action === "show-status-dialog") {
            return stillActive() && (await showStatusDialog(api, requestedSessionId));
        }
        if (action === "refresh-sidebar") {
            if (!stillActive()) return false;
            refreshSidebarSnapshot();
            return true;
        }
        if (action === "wrapup-progress-kick") {
            // The wrapup handler starts the fast progress poll after `/eidnara-wrapup` because it emits no message events for the sidebar poll to observe.
            // The start toast arrives through the ignored-message notification path.
            if (!stillActive()) return false;
            kickRecompProgressRefresh();
            return true;
        }
        if (action === "show-flush-dialog") {
            const flushMsg = String(n.payload?.message ?? "Flushed.");
            return stillActive() && (await showResultDialog(api, "Flush", flushMsg));
        }
        if (action === "show-result-dialog") {
            const title = String(n.payload?.title ?? "Eidnara");
            const body = String(n.payload?.message ?? "");
            return stillActive() && (await showResultDialog(api, title, body));
        }
        return false;
    };

    startNotificationSocket({
        getSessionId: () => getSessionId(api),
        onNotification: handleNotification,
        // The socket opens only once the server is reachable, so the configured duration loads then and
        // again after each reconnect; the socket holds that connection's backlog until the load settles.
        onConnected: refreshToastDurationMs,
    });

    api.lifecycle.onDispose(() => {
        sidebarSlot.dispose();
        stopNotificationSocket();
        closeRpc();
    });
};

const id = "eidnara-opencode";

export default {
    id,
    tui,
};
