/** @jsxImportSource @opentui/solid */

import type { TuiPluginApi, TuiSlotPlugin, TuiThemeCurrent } from "@opencode-ai/plugin/tui";
import { createEffect, createMemo, createSignal, on, onCleanup } from "solid-js";
import packageJson from "../../../package.json";
import { formatThresholdPercent } from "../../shared/format-threshold";
import { formatTailHygiene } from "../../shared/tail-hygiene-status";
import {
    computeEffectiveOrder,
    DEFAULT_SLOT_ORDER,
    type EidnaraTuiPrefs,
    PLUGIN_KEY,
    queueTuiPreferenceUpdate,
    readTuiPreferencesFile,
    readTuiPreferencesFileSync,
    resolveEidnaraPrefs,
    watchTuiPreferences,
} from "../../shared/tui-preferences";
import { badgeTextColor } from "../badge-contrast";
import { nativeCompactionContextLabel, nativeContextLimit } from "../compaction-off";
import { loadSidebarSnapshot, type SidebarSnapshot } from "../data/session-rpc";
import {
    EVERYTHING_ELSE,
    EVERYTHING_ELSE_NOTE,
    memoryRootRows,
    offRow,
    sidebarValues,
    summarizerState,
} from "../sidebar-values";

const SINGLE_BORDER = { type: "single" } as any;
const REFRESH_DEBOUNCE_MS = 150;
const RUNNING_REFRESH_MS = 5_000;

export interface SidebarController {
    prefs: () => EidnaraTuiPrefs;
    collapsed: () => boolean;
    toggleCollapsed: () => void;
    dispose: () => void;
}

// The TUI may unmount and remount sidebar_content when the user switches views
// (main -> subagent -> main). A remount re-runs the component body, so a signal
// created inside the component would reset to its seed. The controller lives in
// the slot-factory closure (plugin/process lifetime) and owns the durable
// prefs/collapse signals plus the single shared file watcher, so collapse state
// and live pref reloads survive remounts. No Solid effects or memos here: they need
// an owner, and the component is one.
function createSidebarController(initialPrefs: EidnaraTuiPrefs): SidebarController {
    const [prefs, setPrefs] = createSignal<EidnaraTuiPrefs>(initialPrefs);
    const seedCollapsed =
        initialPrefs.rememberCollapsed && initialPrefs.collapsed != null
            ? initialPrefs.collapsed
            : initialPrefs.startCollapsed;
    const [collapsed, setCollapsed] = createSignal(seedCollapsed);
    let lastPersistedCollapsed: boolean | null = initialPrefs.collapsed;
    let lastApplied = JSON.stringify(initialPrefs);

    // The watcher applies `next.collapsed` only when it differs from `lastPersistedCollapsed`, so unrelated preference reloads cannot overwrite an unpersisted click.
    const stopWatchingPreferences = watchTuiPreferences(() => {
        void (async () => {
            const next = resolveEidnaraPrefs(await readTuiPreferencesFile());
            const serialized = JSON.stringify(next);
            if (serialized === lastApplied) return;
            lastApplied = serialized;
            setPrefs(next);
            if (
                next.rememberCollapsed &&
                next.collapsed != null &&
                next.collapsed !== lastPersistedCollapsed
            ) {
                lastPersistedCollapsed = next.collapsed;
                setCollapsed(next.collapsed);
            }
        })();
    });

    function toggleCollapsed() {
        const next = !collapsed();
        setCollapsed(next);
        if (prefs().rememberCollapsed) {
            void queueTuiPreferenceUpdate(PLUGIN_KEY, ["collapsed"], next).then(() => {
                lastPersistedCollapsed = next;
            });
        }
    }

    return {
        prefs,
        collapsed,
        toggleCollapsed,
        dispose: stopWatchingPreferences,
    };
}

function compactTokens(value: number): string {
    if (value >= 1_000_000) return `${(value / 1_000_000).toFixed(1)}M`;
    if (value >= 1_000) return `${(value / 1_000).toFixed(0)}K`;
    return String(value);
}

const COLORS = {
    // Plugin-injected structured traffic occupies `message[0]`.
    system: "#c084fc", // Purple
    docs: "#22d3ee", // Cyan — <project-docs>
    history_segments: "#60a5fa", // Blue
    facts: "#fbbf24", // Yellow/orange
    memories: "#34d399", // Green
    profile: "#a3e635", // Lime — <user-profile>
    conversation: "#f87171", // Red
    toolCalls: "#fb923c", // Orange
    toolDefs: "#f472b6", // Pink
};

interface TokenSegment {
    tokens: number;
    color: string;
    label: string;
}

const TokenBreakdown = (props: {
    theme: TuiThemeCurrent;
    // Null for a moment where the parent takes the rows away: Solid can run a memo of a child ahead of
    // the effect that removes it.
    snapshot: SidebarSnapshot | null;
    // Collapsed mode renders only the proportional bar (no per-category legend
    // rows) so the sidebar shrinks to the progress bar + a few summary lines.
    collapsed?: boolean;
}) => {
    // OpenTUI uses `flexGrow` with `flexBasis={0}` to fill the sidebar proportionally.
    const segments = createMemo<TokenSegment[]>(() => {
        const s = props.snapshot;
        const result: TokenSegment[] = [];
        if (!s) return result;

        if (s.systemPromptTokens > 0) {
            result.push({
                tokens: s.systemPromptTokens,
                color: COLORS.system,
                label: "System",
            });
        }

        // Docs represents the injected `<project-docs>` block.
        if (s.docsTokens > 0) {
            result.push({
                tokens: s.docsTokens,
                color: COLORS.docs,
                label: "Docs",
            });
        }

        // HistorySegments (blue)
        if (s.compaction_enabled !== false && s.history_segmentTokens > 0) {
            result.push({
                tokens: s.history_segmentTokens,
                color: COLORS.history_segments,
                label: "HistorySegments",
            });
        }

        // Facts (yellow/orange)
        if (s.factTokens > 0) {
            result.push({
                tokens: s.factTokens,
                color: COLORS.facts,
                label: "Facts",
            });
        }

        // Memories (green)
        if (s.memoryTokens > 0) {
            result.push({
                tokens: s.memoryTokens,
                color: COLORS.memories,
                label: "Memories",
            });
        }

        // The injected `<user-profile>` block contains promoted user memories.
        if (s.profileTokens > 0) {
            result.push({
                tokens: s.profileTokens,
                color: COLORS.profile,
                label: "User Profile",
            });
        }

        // What the count of the history leaves of the input. The plugin measures no other part, so the row
        // stands for all of them, and it stays where it is zero.
        result.push({
            tokens: s.conversationTokens,
            color: COLORS.conversation,
            label: EVERYTHING_ELSE,
        });

        // `Tool Calls` includes `tool_use`, `tool_result`, `tool`, and `tool-invocation` message parts.
        if (s.toolCallTokens > 0) {
            result.push({
                tokens: s.toolCallTokens,
                color: COLORS.toolCalls,
                label: "Tool Calls",
            });
        }

        // `Tool Definitions` measures tool descriptions and JSON-schema parameters.
        // OpenCode sends each tool in the `tools` request parameter.
        // The `tool.definition` plugin hook records definitions by `{provider, model, agent}`.
        // `toolDefinitionTokens` remains zero until the first turn measures the active agent's tool set.
        if (s.toolDefinitionTokens > 0) {
            result.push({
                tokens: s.toolDefinitionTokens,
                color: COLORS.toolDefs,
                label: "Tool Defs",
            });
        }

        return result;
    });

    const totalTokens = createMemo(() => props.snapshot?.inputTokens || 1);

    // The legend retains zero-token segments to keep its rows stable.
    const barSegments = createMemo(() => segments().filter((seg) => seg.tokens > 0));

    return (
        <box width="100%" flexDirection="column">
            {/* Segmented bar: a width="100%" flex row of colored boxes,
                each with flexGrow proportional to its token count and
                flexBasis=0. opentui distributes the parent's full width
                proportionally, so the bar always fills the sidebar
                regardless of terminal size. Height is fixed at 1 row;
                backgroundColor renders the colored bar. */}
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

            {/* Legend rows — suppressed in collapsed mode (bar only) */}
            {!props.collapsed && (
                <box flexDirection="column" marginTop={0}>
                    {segments().map((seg) => {
                        const pct = ((seg.tokens / totalTokens()) * 100).toFixed(0);
                        return (
                            <box width="100%" flexDirection="row" justifyContent="space-between">
                                <text fg={seg.color}>{seg.label}</text>
                                <text fg={props.theme.textMuted}>
                                    {compactTokens(seg.tokens)} ({pct}%)
                                </text>
                            </box>
                        );
                    })}
                    <text fg={props.theme.textMuted}>{EVERYTHING_ELSE_NOTE}</text>
                </box>
            )}
        </box>
    );
};

const StatRow = (props: {
    theme: TuiThemeCurrent;
    label: string;
    value: string;
    accent?: boolean;
    warning?: boolean;
    dim?: boolean;
}) => {
    const fg = createMemo(() => {
        if (props.warning) return props.theme.warning;
        if (props.accent) return props.theme.accent;
        if (props.dim) return props.theme.textMuted;
        return props.theme.text;
    });

    return (
        <box width="100%" flexDirection="row" justifyContent="space-between" gap={1}>
            <text fg={props.theme.textMuted} flexShrink={0}>
                {props.label}
            </text>
            <text fg={fg()}>
                <b>{props.value}</b>
            </text>
        </box>
    );
};

const SectionHeader = (props: { theme: TuiThemeCurrent; title: string }) => (
    <box width="100%" marginTop={1}>
        <text fg={props.theme.text}>
            <b>{props.title}</b>
        </text>
    </box>
);

const SidebarContent = (props: {
    api: TuiPluginApi;
    sessionID: () => string;
    theme: TuiThemeCurrent;
    controller: SidebarController;
}) => {
    const [answer, setAnswer] = createSignal<SidebarSnapshot | string | null>(null);
    const off = createMemo(() => offRow(answer()));
    const collapsed = props.controller.collapsed;
    const sections = () => props.controller.prefs().sections;
    const headerLabel = () => props.controller.prefs().header.label;
    let refreshTimer: ReturnType<typeof setTimeout> | undefined;
    let snapshotRequestSequence = 0;
    let summaryWasOpen = false;

    const refresh = () => {
        const sid = props.sessionID();
        if (!sid) return;
        const sequence = ++snapshotRequestSequence;
        const directory = props.api.state.path.directory ?? "";
        void loadSidebarSnapshot(sid, directory)
            .then((data) => {
                if (props.sessionID() !== sid || sequence !== snapshotRequestSequence) return;
                // No event tells the end of a summary, which can come long behind the turn, nor that a
                // failed read would succeed by now. So the sidebar asks again behind an answer that leaves
                // it open, and behind none at all. Between a failed model and the next one of the chain the
                // daemon shows no run for a moment, so one more look follows the last open answer. That look
                // can meet another such moment.
                const summaryIsOpen =
                    typeof data === "string" || data?.history_summarizerRunning !== false;
                if ((summaryIsOpen || summaryWasOpen) && !refreshTimer) {
                    scheduleRefresh(RUNNING_REFRESH_MS);
                }
                summaryWasOpen = summaryIsOpen;
                // Behind the timer, so that a drawing that throws does not end the looks.
                setAnswer(data ?? null);
                try {
                    props.api.renderer.requestRender();
                } catch {}
            })
            .catch(() => {});
    };

    const scheduleRefresh = (delay = REFRESH_DEBOUNCE_MS) => {
        if (refreshTimer) clearTimeout(refreshTimer);
        refreshTimer = setTimeout(() => {
            refreshTimer = undefined;
            refresh();
        }, delay);
    };

    onCleanup(() => {
        if (refreshTimer) clearTimeout(refreshTimer);
        // An answer still on its way then finds a newer request and draws nothing.
        snapshotRequestSequence += 1;
    });

    createEffect(
        on(props.sessionID, () => {
            setAnswer(null);
            summaryWasOpen = false;
            refresh();
        }),
    );

    createEffect(
        on(
            props.sessionID,
            (sessionID) => {
                const unsubs = [
                    props.api.event.on("message.updated", (event) => {
                        if (event.properties.info.sessionID !== sessionID) return;
                        scheduleRefresh();
                    }),
                    props.api.event.on("session.updated", (event) => {
                        if (event.properties.info.id !== sessionID) return;
                        scheduleRefresh();
                    }),
                    props.api.event.on("message.removed", (event) => {
                        if (event.properties.sessionID !== sessionID) return;
                        scheduleRefresh();
                    }),
                    // Compaction drops the server's live usage and sticky snapshot; without a re-poll the pre-compaction counts stay on screen.
                    props.api.event.on("session.compacted", (event) => {
                        if (event.properties.sessionID !== sessionID) return;
                        scheduleRefresh();
                    }),
                ];

                onCleanup(() => {
                    for (const unsub of unsubs) unsub();
                });
            },
            { defer: false },
        ),
    );

    const s = createMemo(() => {
        const shown = answer();
        return typeof shown === "string" ? null : shown;
    });
    const values = createMemo(() => sidebarValues(s()));
    const rootRows = () =>
        memoryRootRows(s()).map(({ label, root }) => (
            <StatRow theme={props.theme} label={label} value={root} dim />
        ));
    const compactionOff = () => s()?.compaction_enabled === false;
    const summarizerColor = () => {
        const shown = s();
        return shown && summarizerState(shown).warns ? props.theme.warning : props.theme.textMuted;
    };
    const contextSummaryColor = createMemo(() => {
        if (compactionOff()) return props.theme.accent;
        const usage = s()?.usagePercentage ?? 0;
        if (usage >= 80) return props.theme.error;
        if (usage >= 65) return props.theme.warning;
        return props.theme.accent;
    });

    return (
        <box
            width="100%"
            flexDirection="column"
            border={SINGLE_BORDER}
            borderColor={props.theme.borderActive}
            paddingTop={1}
            paddingBottom={1}
            paddingLeft={1}
            paddingRight={1}
        >
            {/* Header: triangle toggle + badge + version. Clicking the row
                collapses/expands the panel (mirrors OpenCode's native MCP
                sidebar section and AFT's sidebar). */}
            {/* biome-ignore lint/a11y/noStaticElementInteractions: opentui `box` is a terminal layout node, not a DOM element. */}
            <box
                flexDirection="row"
                justifyContent="space-between"
                alignItems="center"
                onMouseDown={() => props.controller.toggleCollapsed()}
            >
                <box paddingLeft={1} paddingRight={1} backgroundColor={props.theme.accent}>
                    <text fg={badgeTextColor(props.theme.accent, props.theme.background)}>
                        <b>
                            {collapsed() ? "▶ " : "▼ "}
                            {headerLabel()}
                        </b>
                    </text>
                </box>
                <text fg={props.theme.textMuted}>v{packageJson.version}</text>
            </box>

            {off() && (
                <box marginTop={1} width="100%">
                    <text fg={props.theme.warning}>⚠ {off()}</text>
                </box>
            )}

            {/* The fence probe writes the failure into the server-owned snapshot,
                so this survives sidebar refreshes and is visible independently of
                the one-shot toast. */}
            {s()?.lastTransformError && (
                <box marginTop={1} width="100%">
                    <text fg={props.theme.error}>⚠ {s()!.lastTransformError}</text>
                </box>
            )}

            {s()?.fold_authority?.label && (
                <box marginTop={1} width="100%">
                    <text fg={props.theme.warning}>⚠ {s()!.fold_authority!.label}</text>
                </box>
            )}

            {s()?.summarizerNotice?.short && (
                <box marginTop={1} width="100%">
                    <text fg={props.theme.warning}>
                        ⚠ {s()!.summarizerNotice!.short}. /eidnara-status says what to do.
                    </text>
                </box>
            )}

            {/* Token breakdown bar. In collapsed mode the header, bar and the
                3 summary rows stack with no vertical padding for a compact look;
                expanded mode keeps the 1-row gap above the bar. */}
            {s() && s()!.inputTokens > 0 && (
                <box marginTop={collapsed() ? 0 : 1} flexDirection="column">
                    {(s()?.contextLimit ?? 0) > 0 && (
                        <box width="100%" flexDirection="row" justifyContent="space-between">
                            {compactionOff() ? (
                                <text fg={contextSummaryColor()}>
                                    <b>{nativeCompactionContextLabel(s()!)}</b>
                                </text>
                            ) : (
                                <text fg={contextSummaryColor()}>
                                    <b>{s()!.usagePercentage.toFixed(1)}%</b> /{" "}
                                    {formatThresholdPercent(s()!.executeThreshold)}%
                                    {s()!.executeThresholdClamped ? "*" : ""}
                                </text>
                            )}
                            {/* Right: absolute token usage against the same window as
                                the percentage on the left: the unreserved model window in
                                compaction-off mode, the usable scheduler window otherwise. */}
                            <text fg={contextSummaryColor()}>
                                {compactTokens(s()!.inputTokens)} /{" "}
                                {compactTokens(
                                    compactionOff() ? nativeContextLimit(s()!) : s()!.contextLimit,
                                )}
                            </text>
                        </box>
                    )}
                    <TokenBreakdown theme={props.theme} snapshot={s()} collapsed={collapsed()} />
                    {s()?.tailHygiene !== undefined && (
                        <StatRow
                            theme={props.theme}
                            label="Hygiene"
                            value={formatTailHygiene(s()!.tailHygiene!)}
                            warning={s()?.tailHygiene?.evaluable === false}
                        />
                    )}
                </box>
            )}

            {/* Collapsed view, below the progress bar: the summarizer, the memories, and one status
                line (C: history segments, Q: queued operations). */}
            {collapsed() && !off() && (
                <box width="100%" flexDirection="column">
                    {compactionOff() ? (
                        <StatRow
                            theme={props.theme}
                            label="Memories"
                            value={values().memories}
                            accent
                        />
                    ) : (
                        <>
                            <box width="100%" flexDirection="row" justifyContent="space-between">
                                <text fg={props.theme.textMuted}>HistorySummarizer</text>
                                <text fg={summarizerColor()}>{values().summarizer}</text>
                            </box>
                            <box
                                width="100%"
                                flexDirection="row"
                                justifyContent="space-between"
                                gap={1}
                            >
                                <text fg={props.theme.textMuted} flexShrink={0}>
                                    Memories
                                </text>
                                <text
                                    fg={
                                        s() && s()?.memoryState !== "available"
                                            ? props.theme.warning
                                            : props.theme.textMuted
                                    }
                                >
                                    {values().memories}
                                </text>
                            </box>
                            {rootRows()}
                            <box width="100%" flexDirection="row" justifyContent="space-between">
                                <text fg={props.theme.textMuted}>Status</text>
                                <text fg={props.theme.textMuted}>{values().status}</text>
                            </box>
                        </>
                    )}
                    {compactionOff() && rootRows()}
                </box>
            )}

            {/* Expanded view — full section grid. */}
            {!collapsed() && !off() && (
                <>
                    {/* HistorySummarizer section */}
                    {!compactionOff() && sections().history_summarizer && (
                        <>
                            <box
                                width="100%"
                                marginTop={1}
                                flexDirection="row"
                                justifyContent="space-between"
                            >
                                <text fg={props.theme.text}>
                                    <b>HistorySummarizer</b>
                                </text>
                                <text fg={summarizerColor()}>{values().summarizer}</text>
                            </box>
                            <StatRow
                                theme={props.theme}
                                label="HistorySegments"
                                value={values().segments}
                            />
                        </>
                    )}

                    {/* Memory section */}
                    {sections().memory && (
                        <>
                            <SectionHeader theme={props.theme} title="Memory" />
                            <StatRow
                                theme={props.theme}
                                label="Memories"
                                value={values().memories}
                                accent
                            />
                            {rootRows()}
                        </>
                    )}

                    {/* Queue & Status */}
                    {sections().status && !compactionOff() && (s()?.pendingOpsCount ?? 0) > 0 && (
                        <>
                            <SectionHeader theme={props.theme} title="Status" />
                            <StatRow
                                theme={props.theme}
                                label="Queue"
                                value={`${s()!.pendingOpsCount} pending`}
                                warning
                            />
                        </>
                    )}

                    {/* Stats — v0.21.8 ships a single "Total tokens" number while we
                figure out how to present the new-work / reprocessed
                categorization without confusing users. The underlying
                snapshot fields (newWorkTokens, totalInputTokens) and the
                session_meta columns are still populated; only the UI is
                simplified for now. */}
                    {sections().stats && s()?.totalInputTokens != null && (
                        <>
                            <SectionHeader theme={props.theme} title="Stats" />
                            <StatRow
                                theme={props.theme}
                                label="Total tokens"
                                value={compactTokens(s()!.totalInputTokens ?? 0)}
                                dim
                            />
                        </>
                    )}
                </>
            )}
        </box>
    );
};

export function createSidebarContentSlot(
    api: TuiPluginApi,
): TuiSlotPlugin & { dispose: () => void } {
    const seedRoot = readTuiPreferencesFileSync();
    const controller = createSidebarController(resolveEidnaraPrefs(seedRoot));
    const effectiveOrder = computeEffectiveOrder(seedRoot, PLUGIN_KEY, DEFAULT_SLOT_ORDER);
    return {
        order: effectiveOrder,
        dispose: controller.dispose,
        slots: {
            sidebar_content: (ctx, value) => {
                const theme = createMemo(() => ctx.theme.current);
                return (
                    <SidebarContent
                        api={api}
                        sessionID={() => value.session_id}
                        theme={theme()}
                        controller={controller}
                    />
                );
            },
        },
    };
}
