import type { ExtensionAPI, ExtensionCommandContext, Theme } from "@earendil-works/pi-coding-agent";
import {
    type Component,
    matchesKey,
    type TUI,
    truncateToWidth,
    visibleWidth,
    wrapTextWithAnsi,
} from "@earendil-works/pi-tui";
import type { LoadedOffSources } from "@eidnara/opencode/config/project-security";
import { resolveProjectRootDirectory } from "@eidnara/opencode/features/context/project-identity";
import {
    MAX_EXECUTE_THRESHOLD,
    resolveExecuteThresholdDetail,
} from "@eidnara/opencode/hooks/context/event-resolvers";
import { estimateTokens } from "@eidnara/opencode/hooks/context/read-session-formatting";
import {
    calibrateBuckets,
    resolveModelCalibration,
} from "@eidnara/opencode/hooks/context/tokenizer-calibration";
import { parseRefusedModels } from "@eidnara/opencode/hooks/context/transform-session-client";
import type { RustSessionStatus } from "@eidnara/opencode/plugin/rpc-handlers";
import { unlessEdited } from "@eidnara/opencode/shared/asked-models";
import type { CaptureQueue } from "@eidnara/opencode/shared/capture-queue";
import { newNameLine } from "@eidnara/opencode/shared/changed-name";
import { summarizerRunning } from "@eidnara/opencode/shared/compaction-timing";
import {
    formatThresholdClampNote,
    formatThresholdPercent,
} from "@eidnara/opencode/shared/format-threshold";
import {
    type KernelClientResolver,
    type KernelMemorySnapshot,
    readSearchMemorySnapshot,
    stateKey,
} from "@eidnara/opencode/shared/kernel-client";
import {
    captureStatusText,
    memoryOffBeside,
    memoryStatusText,
} from "@eidnara/opencode/shared/memory-capture";
import { blockMemoryCount, countMemories } from "@eidnara/opencode/shared/memory-list";
import { sessionProjectLines, shownRootEnd } from "@eidnara/opencode/shared/memory-project";
import { modelUsageLines } from "@eidnara/opencode/shared/model-usage";
import type { UnservedAddresses } from "@eidnara/opencode/shared/moved-address";
import { type NamedPerson, personLine } from "@eidnara/opencode/shared/named-person";
import { formatMemoryStatus, type TailHygieneStatus } from "@eidnara/opencode/shared/rpc-types";
import { DISPLAY_UNSAFE, shellQuote } from "@eidnara/opencode/shared/shell-quote";
import {
    type AwsCredentialsView,
    awsCredentialsHealth,
    formatAwsCredentialsHealth,
} from "@eidnara/opencode/shared/source-health";
import {
    type RefusedModels,
    refusedModelNotices,
    type SummarizerNotice,
    summarizerNotice,
} from "@eidnara/opencode/shared/summarizer-failure";
import { switchedOff } from "@eidnara/opencode/shared/switched-off";
import {
    formatTailHygiene,
    resolveTailHygieneStatus,
} from "@eidnara/opencode/shared/tail-hygiene-status";
import {
    formatWindowDerivationLine,
    noWindowLine,
    type WindowGeometryResult,
    windowUnderFloor,
} from "@eidnara/opencode/shared/window-geometry";
import packageJson from "../../package.json";
import { resolveSessionId } from "../commands/pi-command-utils";
import { resolvePiWindowGeometry } from "../pi-context-limit";
import { piSystemPromptStateFor } from "../system-prompt";
import { inactiveTools } from "../tools";

// `COLORS` mirrors `packages/plugin/src/tui/slots/sidebar-content.tsx` so Pi and OpenCode use the same category palette.
const COLORS = {
    system: "#c084fc", // Purple
    docs: "#22d3ee", // Cyan — <project-docs>
    history_segments: "#60a5fa", // Blue
    memories: "#34d399", // Green
    profile: "#a3e635", // Lime — <user-profile>
    conversation: "#f87171", // Red
    toolCalls: "#fb923c", // Orange
    toolDefs: "#f472b6", // Pink
};

/** The dialog refreshes every 1,000 ms while open. */
const REFRESH_INTERVAL_MS = 1000;

export interface StatusDialogDeps {
    /** Serves the memory count and state the dialog reports. */
    kernelClient: KernelClientResolver;
    projectIdentity: string;
    protectedTags?: number;
    executeThresholdPercentage?: number | { default: number; [modelKey: string]: number };
    historyBudgetPercentage?: number;
    executeThresholdTokens?: {
        default?: number;
        [modelKey: string]: number | undefined;
    };
    /** Says that the plugin's own load reads memory as off. It gives way where `projectCaptureOff` is said, and stands else. */
    memoryOff?: string;
    /** `memoryOff` for the text answer, which the session's entries and the log keep, so it holds no directory. */
    storedMemoryOff?: string;
    /** What stands while the daemon says that capture is off, where the project's file alone turned it off. */
    projectCaptureOff?: string;
    /** `projectCaptureOff` for the text answer, as `storedMemoryOff`. */
    storedProjectCaptureOff?: string;
    /** What `switchedOff` takes of the load, without the project's file outside of a project. */
    loadedOff?: LoadedOffSources;
    /** The mark of the user's file of ahead of the daemon's look at it. An edit since then leaves the word of that look in doubt. */
    mark?: string | undefined;
    /** The settings of the project of now, whose root can change under an open dialog. Each refresh asks for them. */
    projectSettings?: () => Partial<StatusDialogDeps>;
    memoryNotice?: string;
    /** The daemon's capture queue as read behind the last answer of `daemon`, and none behind a read that failed. */
    queue?: () => CaptureQueue | undefined;
    /** Why the session's requests are refused for as long as it stands so. */
    standingNotice?: string | undefined;
    /**
     * Names a project settings file in the session's directory that Pi does not read and, on a line of its own behind it,
     * says that the user's list of transient tools cannot be read; empty where neither stands.
     */
    unreadFileNotice?: string | undefined;
    /** Whether a new session begins with memories, by the user's settings. */
    beginsWithMemories: boolean;
    /** Whether this process hands in what is said in the session. */
    offersCapture?: boolean;
    /** See `DaemonSessionDeps`. */
    unservedAddresses?: (() => UnservedAddresses | undefined) | undefined;
    isNamedDaemon?: boolean | undefined;
    foldsNothing?: (() => boolean) | undefined;
    /** The person whose name the session's route was opened with. */
    person?: ((root: string) => NamedPerson | undefined) | undefined;
}

interface StatusDialogDetail extends ReturnType<typeof memoryCounts> {
    sessionId: string;
    usagePercentage: number;
    inputTokens: number;
    systemPromptTokens: number | null;
    history_segmentCount: number;
    /** The root that the read behind `memoryCount` goes by, and what is said of it; absent for a session without a project. */
    memoryProject?: { root: string; notes: string[] };
    personLine: string;
    pendingOpsCount: number;
    /** Absent where the last read failed. The counts are then those of the read before it. */
    history_summarizerRunning?: boolean;
    /** Why the summarizer's last run gave the session nothing. */
    summarizerNotice?: SummarizerNotice;
    awsCredentials: AwsCredentialsView;
    refusedModels?: RefusedModels;
    lastTransformError: string | null;
    isSubagent: boolean;
    contextLimit: number;
    windowGeometry?: WindowGeometryResult;
    /** What the model states where Eidnara reads no window for it. */
    windowUnderFloor?: number;
    executeThreshold: number;
    /** `executeThresholdMode` identifies whether tokens or a percentage produced `executeThreshold`. */
    executeThresholdMode: "percentage" | "tokens";
    /** `executeThresholdClamped` is true when `executeThreshold` is lower than its configured value. */
    executeThresholdClamped?: boolean;
    /** `executeThresholdConfigured` retains the configured value before clamping. */
    executeThresholdConfigured?: number;
    protectedTagCount: number;
    historyBlockTokens: number;
    compressionBudget: number | null;
    compressionUsage: string | null;
    history_segmentTokens: number;
    factTokens: number;
    memoryTokens: number;
    docsTokens: number;
    profileTokens: number;
    conversationTokens: number;
    toolCallTokens: number;
    toolDefinitionTokens: number | null;
    tailHygiene?: TailHygieneStatus;
    memoryNotice?: string;
    unreadFileNotice?: string | undefined;
    /** Which of Eidnara's tools are off in the session. */
    inactiveToolsLine: string | undefined;
    captureStatus?: string;
    memoryOff?: string;
    /** What the model calls of Eidnara took, as the text status says it, heading first; empty where it says nothing. */
    modelUsage: string[];
    newWorkTokens: number;
    totalInputTokens: number;
}

const DIALOG_WIDTH = 78;

/**
 * Shows the dialog until its user closes it, and answers `true` then. It answers `false` with nothing shown where the
 * terminal has fewer rows than the dialog: Pi leaves out the lines that find no room, and nothing scrolls to them.
 */
export async function showStatusDialog(
    pi: ExtensionAPI,
    ctx: ExtensionCommandContext,
    deps: StatusDialogDeps,
    daemon: DaemonStatusSource | null = null,
): Promise<boolean> {
    const sessionId = resolveSessionId(ctx);
    if (!sessionId) throw new Error("No active Pi session is available.");
    const memory = await readStatusMemory(deps, sessionId, ctx.cwd, ctx.signal);

    return await ctx.ui.custom<boolean>(
        (tui, theme, _keybindings, done) => {
            const dialog = new StatusDialogComponent({
                pi,
                ctx,
                deps,
                daemon,
                sessionId,
                memory,
                theme,
                tui,
                done,
            });
            const { columns, rows } = tui.terminal;
            if (dialog.render(Math.min(DIALOG_WIDTH, columns)).length > rows) {
                dialog.dispose();
                // Pi shows no dialog that is done ahead of its return.
                done(false);
            }
            return dialog;
        },
        {
            overlay: true,
            overlayOptions: { anchor: "center", width: DIALOG_WIDTH },
        },
    );
}

/** Initial daemon status and the reader that refreshes it. */
export interface DaemonStatusSource {
    initial: RustSessionStatus;
    /** Rejects when the daemon cannot answer; the dialog then keeps the previous counts. */
    read: () => Promise<RustSessionStatus>;
}

interface StatusDialogProps {
    pi: ExtensionAPI;
    ctx: ExtensionCommandContext;
    deps: StatusDialogDeps;
    daemon: DaemonStatusSource | null;
    sessionId: string;
    /** The memory read taken before the dialog opened; refresh ticks re-read. */
    memory: KernelMemorySnapshot;
    theme: Theme;
    tui: TUI;
    done: (isShown: boolean) => void;
}

/**
 * The status surface reports what an explicit search would see, lag included,
 * so the dialog shows `stale` when the projector is behind.
 */
export async function readStatusMemory(
    deps: Pick<StatusDialogDeps, "kernelClient">,
    sessionId: string,
    directory: string,
    signal?: AbortSignal,
): Promise<KernelMemorySnapshot> {
    const client = deps.kernelClient({
        sessionId,
        projectRoot: resolveProjectRootDirectory(directory),
    });
    return { ...(await readSearchMemorySnapshot(client, signal)), projectRoot: client.projectRoot };
}

/** What the statuses count of one read of the memories. */
function memoryCounts(
    memory: KernelMemorySnapshot,
    { beginsWithMemories }: Pick<StatusDialogDeps, "beginsWithMemories">,
    now = Date.now(),
) {
    return {
        ...countMemories(memory, now, beginsWithMemories),
        ...(memory.truncated === true ? { memoryTruncated: true } : {}),
        memoryState: stateKey(memory.state),
    };
}

/** The count of the dialog for an answer in text. */
export function memoryCountText(...read: Parameters<typeof memoryCounts>): string {
    return formatMemoryStatus(memoryCounts(...read));
}

/**
 * What the statuses say of Eidnara's four tools that are off in the session, and how to have one on again in the session
 * of `file`. A path with other characters than those of a plain word stands in the shell's quotes. No command stands there
 * without a file, or for a path that cannot be shown as it is.
 */
export function inactiveToolsLine(
    pi: ExtensionAPI,
    compactionOff: boolean,
    file?: string,
): string | undefined {
    const names = inactiveTools(pi, compactionOff);
    if (names.length === 0) return undefined;
    const line = `Tools of Eidnara's that are off in this session: ${names.join(", ")}.`;
    if (file === undefined || DISPLAY_UNSAFE.test(file)) return line;
    const word = /^[\w/.-]+$/.test(file) ? file : shellQuote(file);
    return `${line} To have one on again, open the session once with \`pi --session ${word} --tools +${names[0]}\`.`;
}

/**
 * `handleInput` closes the dialog on Escape, Enter, and Ctrl+C.
 */
class StatusDialogComponent implements Component {
    private readonly props: StatusDialogProps;
    private detail: StatusDialogDetail;
    private daemonStatus: RustSessionStatus | null;
    private refreshTimer: ReturnType<typeof setInterval> | null = null;
    private closed = false;
    private refreshing = false;

    constructor(props: StatusDialogProps) {
        this.props = props;
        this.daemonStatus = props.daemon?.initial ?? null;
        this.detail = buildPiStatusDetail(
            props.pi,
            props.ctx,
            props.deps,
            props.sessionId,
            props.memory,
            this.daemonStatus,
        );
        this.refreshTimer = setInterval(() => {
            void this.refresh();
        }, REFRESH_INTERVAL_MS);
    }

    /** One read in flight at a time; a slow daemon never stacks refreshes. */
    private async refresh(): Promise<void> {
        if (this.closed || this.refreshing) return;
        this.refreshing = true;
        try {
            // Ahead of the two reads, which resolve the root as they begin: all three tell of one project.
            const deps = { ...this.props.deps, ...this.props.deps.projectSettings?.() };
            const [memory, answer] = await Promise.all([
                readStatusMemory(
                    this.props.deps,
                    this.props.sessionId,
                    this.props.ctx.cwd,
                    this.props.ctx.signal,
                ),
                this.readDaemonStatus(),
            ]);
            if (this.closed) return;
            this.daemonStatus = answer ?? this.daemonStatus;
            this.detail = buildPiStatusDetail(
                this.props.pi,
                this.props.ctx,
                deps,
                this.props.sessionId,
                memory,
                this.daemonStatus,
            );
            // Whether a summary runs, and whether capture is on, is known from an answer of now alone.
            if (!answer) {
                this.detail.history_summarizerRunning = undefined;
                this.detail.captureStatus = undefined;
            }
            this.props.tui.requestRender();
        } catch {
            // On refresh failure, retain the previous detail.
        } finally {
            this.refreshing = false;
        }
    }

    /** The daemon's answer, or null where it gives none. */
    private async readDaemonStatus(): Promise<RustSessionStatus | null> {
        try {
            return (await this.props.daemon?.read()) ?? null;
        } catch {
            return null;
        }
    }

    handleInput(data: string): void {
        if (
            matchesKey(data, "escape") ||
            matchesKey(data, "ctrl+c") ||
            matchesKey(data, "return")
        ) {
            this.close();
        }
    }

    private close(): void {
        if (this.closed) return;
        this.closed = true;
        if (this.refreshTimer) {
            clearInterval(this.refreshTimer);
            this.refreshTimer = null;
        }
        this.props.done(true);
    }

    invalidate(): void {
        // Rendering is stateless, so no invalidation is required.
    }

    render(width: number): string[] {
        // `drawBorder` reserves two columns for borders and one for padding.
        // `renderInner` receives the remaining width so the segmented bar fills each row.
        // `renderInner` avoids a fixed 56-character cap so the segmented bar fills the available width.
        const inner = renderInner(this.detail, this.props.theme, innerWidthFor(width));
        return drawBorder(inner, width, this.props.theme);
    }

    dispose(): void {
        this.closed = true;
        if (this.refreshTimer) {
            clearInterval(this.refreshTimer);
            this.refreshTimer = null;
        }
    }
}

function memoryRootRow(root: string, innerWidth: number): string {
    const label = "Memory of ";
    return `${label}${shownRootEnd(root, Math.max(1, innerWidth - label.length), visibleWidth)}`;
}

function renderInner(s: StatusDialogDetail, theme: Theme, innerWidth: number): string[] {
    const pctColor =
        s.usagePercentage >= 80 ? "error" : s.usagePercentage >= 65 ? "warning" : "accent";
    const lines: string[] = [];

    // Header
    lines.push(
        `${theme.fg("accent", theme.bold("⚡ Eidnara Status"))}   ${theme.fg(
            "muted",
            `v${packageJson.version}`,
        )}`,
    );
    lines.push("");

    // Context summary
    lines.push(
        `Context  ${theme.fg(
            pctColor,
            theme.bold(`${s.usagePercentage.toFixed(1)}%`),
        )} · ${fmt(s.inputTokens)} / ${s.contextLimit > 0 ? fmt(s.contextLimit) : "?"} tokens`,
    );
    const tokenCountsAvailable = s.systemPromptTokens !== null && s.toolDefinitionTokens !== null;
    if (!tokenCountsAvailable) lines.push("Token counts unavailable; breakdown unavailable");
    if (s.windowGeometry) {
        lines.push(
            formatWindowDerivationLine(s.inputTokens, s.windowGeometry).replace(
                /^Context:.* — window /,
                "Window ",
            ),
        );
    }
    if (s.windowUnderFloor !== undefined)
        lines.push(...wrapTextWithAnsi(noWindowLine(s.windowUnderFloor), innerWidth));
    if (s.tailHygiene !== undefined) {
        lines.push(`Hygiene ${formatTailHygiene(s.tailHygiene)}`);
    }

    lines.push(renderBar(s, innerWidth));

    // Legend
    for (const seg of breakdownSegments(s)) {
        const pct = ((seg.tokens / (s.inputTokens || 1)) * 100).toFixed(1);
        const left = colorHex(seg.color, `${seg.label}${seg.detail ? ` ${seg.detail}` : ""}`);
        const right = theme.fg("muted", `${fmt(seg.tokens)} (${pct}%)`);
        lines.push(`${left}   ${right}`);
    }
    if (tokenCountsAvailable) {
        lines.push("* With reasoning and memory, not counted apart; hygiene excludes reasoning");
    }
    lines.push(...wrapTextWithAnsi(s.personLine, innerWidth));
    lines.push(
        ...wrapTextWithAnsi(
            `Counts: ${s.history_segmentCount} history_segments · memories ${formatMemoryStatus(s)}`,
            innerWidth,
        ),
    );
    if (s.memoryProject) {
        lines.push(memoryRootRow(s.memoryProject.root, innerWidth));
        for (const note of s.memoryProject.notes) lines.push(...wrapTextWithAnsi(note, innerWidth));
    }
    lines.push(
        `HistorySummarizer: ${
            s.history_summarizerRunning === undefined
                ? theme.fg("muted", "unknown")
                : s.history_summarizerRunning
                  ? theme.fg("warning", "running")
                  : s.summarizerNotice?.unasked
                    ? theme.fg("warning", "no summaries")
                    : s.summarizerNotice?.short || s.refusedModels?.summarizerStopped
                      ? theme.fg("warning", "last try failed")
                      : theme.fg("accent", "idle")
        }`,
    );
    if (s.summarizerNotice) {
        for (const line of wrapTextWithAnsi(s.summarizerNotice.first, innerWidth)) {
            lines.push(theme.fg("warning", line));
        }
    }
    lines.push(`Pending drops: ${s.pendingOpsCount}`);
    lines.push(`AWS credentials: ${formatAwsCredentialsHealth(s.awsCredentials)}`);
    for (const { text } of s.refusedModels ? refusedModelNotices(s.refusedModels) : []) {
        for (const line of wrapTextWithAnsi(text, innerWidth)) {
            lines.push(theme.fg("warning", line));
        }
    }
    if (s.memoryOff) lines.push(...wrapTextWithAnsi(s.memoryOff, innerWidth));
    if (s.captureStatus) lines.push(...wrapTextWithAnsi(s.captureStatus, innerWidth));
    if (s.memoryNotice) {
        for (const line of wrapTextWithAnsi(s.memoryNotice, innerWidth))
            lines.push(theme.fg("warning", line));
    }
    if (s.inactiveToolsLine) lines.push(...wrapTextWithAnsi(s.inactiveToolsLine, innerWidth));
    for (const line of s.unreadFileNotice ? wrapTextWithAnsi(s.unreadFileNotice, innerWidth) : [])
        lines.push(theme.fg("warning", line));
    lines.push("");

    lines.push(theme.fg("muted", "Context"));
    lines.push(
        `Execute threshold ${formatThresholdPercent(s.executeThreshold)}%${formatThresholdClampNote(
            {
                clamped: s.executeThresholdClamped,
                mode: s.executeThresholdMode,
                configuredValue: s.executeThresholdConfigured,
                contextLimit: s.contextLimit,
                maxPercentage: MAX_EXECUTE_THRESHOLD,
            },
        )}`,
    );
    lines.push(
        `Protected tags ${s.protectedTagCount} · Subagent ${s.isSubagent ? "yes" : "no"} · History block ~${fmt(s.historyBlockTokens)} tok`,
    );
    if (s.compressionBudget) {
        lines.push(
            `History compression budget ~${fmt(s.compressionBudget)} tok (${s.compressionUsage} used)`,
        );
    }

    if (s.lastTransformError) lines.push(theme.fg("error", `⚠ ${s.lastTransformError}`));

    const [heading, ...usage] = s.modelUsage;
    if (heading !== undefined) {
        lines.push("", theme.fg("muted", heading.replace(/^#+ /, "")));
        for (const line of usage)
            lines.push(...wrapTextWithAnsi(line.replace(/^( *)- /, "$1"), innerWidth));
    }

    lines.push("");
    lines.push(theme.fg("muted", "Press Escape to close"));
    return lines;
}

function innerWidthFor(width: number): number {
    // 2 chars border + 1 padding each side
    return Math.max(1, width - 4);
}

/**
 * The `borderMuted` border distinguishes the overlay from its background.
 */
function drawBorder(inner: string[], width: number, theme: Theme): string[] {
    const innerWidth = innerWidthFor(width);
    const border = (s: string) => theme.fg("borderMuted", s);

    const top = border(`╭${"─".repeat(innerWidth + 2)}╮`);
    const bottom = border(`╰${"─".repeat(innerWidth + 2)}╯`);
    const side = border("│");

    const out: string[] = [];
    out.push(top);
    for (const raw of inner) {
        const line = truncateToWidth(raw, innerWidth, "…");
        const visible = visibleWidth(line);
        const pad = " ".repeat(Math.max(0, innerWidth - visible));
        out.push(`${side} ${line}${pad} ${side}`);
    }
    out.push(bottom);
    return out;
}

function positiveNumber(value: unknown): number | undefined {
    return typeof value === "number" && Number.isFinite(value) && value > 0 ? value : undefined;
}

export function buildPiStatusDetail(
    pi: ExtensionAPI,
    ctx: ExtensionCommandContext,
    deps: StatusDialogDeps,
    sessionId: string,
    memory: KernelMemorySnapshot,
    daemonStatus: RustSessionStatus | null = null,
): StatusDialogDetail {
    const usage = ctx.getContextUsage?.();
    const daemonInputTokens = positiveNumber(daemonStatus?.usage?.current_total_input_tokens);
    const daemonContextLimit = positiveNumber(daemonStatus?.usage?.context_limit_tokens);
    const inputTokens = daemonInputTokens ?? (typeof usage?.tokens === "number" ? usage.tokens : 0);
    // A pass goes by what the model states, also where a virtual model's last answer had a larger window.
    const statedWindow = windowUnderFloor(ctx.model?.contextWindow);
    const windowGeometry =
        statedWindow === undefined
            ? resolvePiWindowGeometry({
                  rawContextWindow: usage?.contextWindow ?? ctx.model?.contextWindow,
                  model: ctx.model,
              })
            : undefined;
    const contextLimit = daemonContextLimit ?? windowGeometry?.usableSoft ?? 0;
    const usagePercentage =
        contextLimit > 0 && inputTokens > 0 ? (inputTokens / contextLimit) * 100 : 0;
    // The derivation line divides by `usableSoft`; a daemon limit that differs from it would put
    // two denominators on one dialog, so the line renders only when both agree.
    const displayedWindowGeometry =
        windowGeometry && windowGeometry.usableSoft === contextLimit ? windowGeometry : undefined;

    const history_segmentCount = positiveNumber(daemonStatus?.history_segment_count) ?? 0;
    const history_segmentTokens = positiveNumber(daemonStatus?.history_segment_tokens) ?? 0;
    const pendingOpsCount = positiveNumber(daemonStatus?.pending_drop_count) ?? 0;
    const history_summarizerRunning = summarizerRunning(daemonStatus);
    const refusedModels = parseRefusedModels(daemonStatus?.refused_models);
    const notice = summarizerNotice(
        daemonStatus?.history_summarizer,
        "Pi",
        refusedModels,
        deps.unservedAddresses?.(),
        deps.isNamedDaemon,
    );
    const tailHygiene = resolveTailHygieneStatus(daemonStatus?.tail_hygiene);

    const storedSystemPromptTokens = piSystemPromptStateFor(sessionId)?.systemPromptTokens;
    let systemPromptTokens: number | null =
        storedSystemPromptTokens === undefined ? 0 : storedSystemPromptTokens;
    try {
        const sysPrompt =
            typeof ctx.getSystemPrompt === "function" ? ctx.getSystemPrompt() : undefined;
        if (typeof sysPrompt === "string" && sysPrompt.length > 0) {
            systemPromptTokens = estimateTokens(sysPrompt);
        }
    } catch {
        systemPromptTokens = null;
    }

    // Provider tool-definition token counts are estimates, not wire-payload counts.
    let toolDefinitionTokens: number | null = 0;
    try {
        const tools = pi.getAllTools?.() ?? [];
        for (const tool of tools) {
            toolDefinitionTokens += estimateTokens(
                `${tool.name ?? ""}\n${tool.description ?? ""}\n${safeStringify(tool.parameters)}`,
            );
        }
    } catch {
        toolDefinitionTokens = null;
    }

    const modelKey = ctx.model ? `${ctx.model.provider}/${ctx.model.id}` : undefined;
    const calibrated = calibrateBuckets({
        inputTokens,
        systemLocal: systemPromptTokens ?? 0,
        toolDefsLocal: toolDefinitionTokens ?? 0,
        history_segmentsLocal: history_segmentTokens,
        factsLocal: 0,
        memoriesLocal: 0,
        docsLocal: 0,
        profileLocal: 0,
        conversationLocal: 0,
        toolCallsLocal: 0,
        calibration: resolveModelCalibration(ctx.model?.provider, ctx.model?.id),
    });

    const threshold = resolveExecuteThresholdDetail(
        deps.executeThresholdPercentage ?? 65,
        modelKey,
        65,
        {
            tokensConfig: deps.executeThresholdTokens,
            contextLimit: contextLimit || undefined,
            sessionId,
        },
    );
    const historyBlockTokens = calibrated.history_segmentTokens + calibrated.factTokens;
    const historyBudgetPercentage = deps.historyBudgetPercentage ?? 0.15;
    const compressionBudget =
        contextLimit > 0
            ? Math.floor(contextLimit * (threshold.percentage / 100) * historyBudgetPercentage)
            : null;
    const off = switchedOff(deps.loadedOff, daemonStatus?.summary);
    const projectOff = off.tellsLater ? deps.projectCaptureOff : undefined;
    const memoryText =
        [
            deps.standingNotice,
            memoryStatusText(
                daemonStatus,
                deps.memoryNotice,
                projectOff,
                undefined,
                !off.tellsSummaries || deps.foldsNothing?.(),
                deps.offersCapture === false ? undefined : deps.queue?.(),
            ),
            off.text || undefined,
        ]
            .filter((text) => text !== undefined)
            .join(" ") || undefined;
    const root = memory.projectRoot ?? resolveProjectRootDirectory(ctx.cwd);
    const person = deps.person?.(root);
    const changed = newNameLine(person, "tui");
    const isUnnamed = !person && !changed;
    const asked = unlessEdited(daemonStatus, off.isOther ? undefined : deps.mark);
    const captureText = captureStatusText(asked, deps.offersCapture === true, isUnnamed);
    const now = Date.now();
    const blockMemories = blockMemoryCount(memory.rows);

    return {
        sessionId,
        usagePercentage,
        inputTokens,
        systemPromptTokens: systemPromptTokens === null ? null : calibrated.systemTokens,
        history_segmentCount,
        ...memoryCounts(memory, deps, now),
        ...(deps.projectIdentity
            ? { memoryProject: { root, notes: sessionProjectLines(ctx.cwd, root, blockMemories) } }
            : {}),
        personLine: personLine(person) + changed,
        pendingOpsCount,
        history_summarizerRunning,
        ...(notice === undefined ? {} : { summarizerNotice: notice }),
        awsCredentials: awsCredentialsHealth(daemonStatus?.aws_credentials),
        ...(refusedModels ? { refusedModels } : {}),
        lastTransformError: null,
        isSubagent: false,
        contextLimit,
        windowGeometry: displayedWindowGeometry,
        windowUnderFloor: statedWindow,
        executeThreshold: threshold.percentage,
        executeThresholdMode: threshold.mode,
        executeThresholdClamped: threshold.clamped,
        executeThresholdConfigured: threshold.configuredValue,
        protectedTagCount: deps.protectedTags ?? 20,
        historyBlockTokens,
        compressionBudget,
        compressionUsage:
            compressionBudget && compressionBudget > 0
                ? `${((historyBlockTokens / compressionBudget) * 100).toFixed(0)}%`
                : null,
        history_segmentTokens: calibrated.history_segmentTokens,
        factTokens: calibrated.factTokens,
        memoryTokens: calibrated.memoryTokens,
        docsTokens: calibrated.docsTokens,
        profileTokens: calibrated.profileTokens,
        conversationTokens: calibrated.conversationTokens,
        toolCallTokens: calibrated.toolCallTokens,
        toolDefinitionTokens:
            toolDefinitionTokens === null ? null : calibrated.toolDefinitionTokens,
        ...(tailHygiene === undefined ? {} : { tailHygiene }),
        ...(memoryText === undefined ? {} : { memoryNotice: memoryText }),
        unreadFileNotice: deps.unreadFileNotice,
        // The dialog opens only while compaction is on.
        inactiveToolsLine: inactiveToolsLine(pi, false, ctx.sessionManager.getSessionFile?.()),
        ...(captureText === undefined ? {} : { captureStatus: captureText }),
        memoryOff: memoryOffBeside(daemonStatus, deps.memoryOff, projectOff),
        modelUsage: modelUsageLines(daemonStatus, true),
        newWorkTokens: 0,
        totalInputTokens: 0,
    };
}

function safeStringify(value: unknown): string {
    try {
        if (value === undefined || value === null) return "";
        return typeof value === "string" ? value : JSON.stringify(value);
    } catch {
        return "";
    }
}

function breakdownSegments(s: StatusDialogDetail): Array<{
    label: string;
    tokens: number;
    color: string;
    detail?: string;
}> {
    const segs: Array<{
        label: string;
        tokens: number;
        color: string;
        detail?: string;
    }> = [];
    if (s.systemPromptTokens === null || s.toolDefinitionTokens === null) return segs;
    if (s.systemPromptTokens > 0)
        segs.push({
            label: "System",
            tokens: s.systemPromptTokens,
            color: COLORS.system,
        });
    if (s.docsTokens > 0) segs.push({ label: "Docs", tokens: s.docsTokens, color: COLORS.docs });
    if (s.history_segmentTokens > 0)
        segs.push({
            label: "HistorySegments",
            tokens: s.history_segmentTokens,
            color: COLORS.history_segments,
            detail: `(${s.history_segmentCount})`,
        });
    if (s.memoryTokens > 0)
        segs.push({
            label: "Memories",
            tokens: s.memoryTokens,
            color: COLORS.memories,
        });
    if (s.profileTokens > 0)
        segs.push({
            label: "User Profile",
            tokens: s.profileTokens,
            color: COLORS.profile,
        });
    if (s.conversationTokens > 0)
        segs.push({
            label: "Conversation and tool calls*",
            tokens: s.conversationTokens,
            color: COLORS.conversation,
        });
    if (s.toolCallTokens > 0)
        segs.push({
            label: "Tool Calls",
            tokens: s.toolCallTokens,
            color: COLORS.toolCalls,
        });
    if (s.toolDefinitionTokens > 0)
        segs.push({
            label: "Tool Defs",
            tokens: s.toolDefinitionTokens,
            color: COLORS.toolDefs,
        });
    return segs;
}

function renderBar(s: StatusDialogDetail, innerWidth: number): string {
    const barWidth = Math.max(1, innerWidth);
    const segs = breakdownSegments(s);
    if (segs.length === 0) return "";
    const widths = segs.map((seg) =>
        Math.max(1, Math.round((seg.tokens / (s.inputTokens || 1)) * barWidth)),
    );
    let sum = widths.reduce((a, b) => a + b, 0);
    while (sum > barWidth) {
        const maxIdx = widths.indexOf(Math.max(...widths));
        if ((widths[maxIdx] ?? 0) > 1) {
            widths[maxIdx] -= 1;
            sum--;
        } else break;
    }
    while (sum < barWidth) {
        const maxIdx = widths.indexOf(Math.max(...widths));
        widths[maxIdx] = (widths[maxIdx] ?? 0) + 1;
        sum++;
    }
    return segs.map((seg, i) => colorHex(seg.color, "█".repeat(widths[i] ?? 0))).join("");
}

function fmt(n: number): string {
    const abs = Math.abs(n);
    if (abs >= 1_000_000) return `${trim1(n / 1_000_000)}M`;
    if (abs >= 1_000) return `${trim1(n / 1_000)}K`;
    return String(Math.round(n));
}

function trim1(n: number): string {
    const rounded = n.toFixed(1);
    return rounded.endsWith(".0") ? rounded.slice(0, -2) : rounded;
}

function colorHex(hex: string, text: string): string {
    const clean = hex.replace("#", "");
    const r = Number.parseInt(clean.slice(0, 2), 16);
    const g = Number.parseInt(clean.slice(2, 4), 16);
    const b = Number.parseInt(clean.slice(4, 6), 16);
    return `\x1b[38;2;${r};${g};${b}m${text}\x1b[39m`;
}
