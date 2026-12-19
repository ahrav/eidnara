import { randomUUID } from "node:crypto";
import type { ExtensionCommandContext, ExtensionContext } from "@earendil-works/pi-coding-agent";
import { COMPACTION_ENABLED_PATH } from "@eidnara/opencode/config/agent-disable";
import { resolveProjectRootDirectory } from "@eidnara/opencode/features/context/project-identity";
import { MAX_WRAPUP_REQUEST_BUDGET_MS } from "@eidnara/opencode/hooks/context/module-transport";
import type { RustModeModuleClient } from "@eidnara/opencode/hooks/context/transform-session-client";
import { sessionLog } from "@eidnara/opencode/shared/logger";
import {
    awsCredentialsHealth,
    formatAwsCredentialsHealth,
} from "@eidnara/opencode/shared/source-health";
import {
    type CtxStatusLevel,
    isInvokingSessionCurrent,
    type PiMessageSender,
    sendCtxStatusMessage,
} from "./pi-command-utils";

export const COMPACTION_OFF_COMMAND_UNAVAILABLE = `Unavailable: eidnara is in compaction-off mode (${COMPACTION_ENABLED_PATH}=false).`;

export const RECOMP_USAGE = [
    "Usage:",
    "- `/eidnara-recomp` — full rebuild from message 1 to the protected tail",
].join("\n");

export const RECOMP_RANGE_UNSUPPORTED =
    "The daemon rebuilds the whole session; `session.recomp` accepts no message range.";

export interface DaemonSessionDeps {
    moduleClient: RustModeModuleClient;
    /** Command paths use boot-resolved mode and must not reread configuration. */
    compactionOff?: boolean;
    /** Aborts when this runtime's `session_shutdown` begins. */
    runtimeClosing?: AbortSignal;
}

/** `asksBeforePaidCommand` implements the paid-command prompt policy in `docs/DECISIONS.md` D25. */
export function asksBeforePaidCommand(ctx: {
    mode?: ExtensionContext["mode"] | undefined;
    hasUI: boolean;
    ui: ExtensionContext["ui"] & { timeoutStartsOnPresentation?: boolean };
}): boolean {
    if (ctx.mode !== undefined) return ctx.mode === "tui";
    return ctx.hasUI && ctx.ui.timeoutStartsOnPresentation === true;
}

export interface PaidCommandPrompt {
    command: "/eidnara-recomp" | "/eidnara-wrapup";
    question: string;
    notRun: string;
}

/**
 * `undefined` permits the caller to use the command's answer or result: the runtime is open and `sessionId` is
 * current.
 */
export function invocationDropReason(
    ctx: ExtensionCommandContext,
    deps: DaemonSessionDeps,
    sessionId: string,
): string | undefined {
    if (deps.runtimeClosing?.aborted) return "the runtime is shutting down";
    return isInvokingSessionCurrent(ctx, sessionId)
        ? undefined
        : "the invoking session is no longer current";
}

/**
 * A `true` result authorizes the caller to dispatch the command. If the runtime is open and the invoking session
 * is current, any answer other than `Yes` posts `prompt.notRun`; otherwise the answer is logged and dropped.
 */
export async function approvePaidCommand(
    pi: PiMessageSender,
    ctx: ExtensionCommandContext,
    deps: DaemonSessionDeps,
    sessionId: string,
    prompt: PaidCommandPrompt,
): Promise<boolean> {
    if (!asksBeforePaidCommand(ctx)) return true;
    const answer = await ctx.ui.select(prompt.question, ["No", "Yes"], {
        blockedKind: "permission",
        ...(deps.runtimeClosing ? { signal: deps.runtimeClosing } : {}),
    });
    const dropReason = invocationDropReason(ctx, deps, sessionId);
    if (dropReason !== undefined) {
        sessionLog(
            sessionId,
            `${prompt.command}: dropped the answer ${answer ?? "(none)"} because ${dropReason}`,
        );
        return false;
    }
    if (answer === "Yes") return true;
    sendCtxStatusMessage(pi, { title: prompt.command, text: prompt.notRun, level: "info" });
    return false;
}

export const RECOMP_PROMPT: PaidCommandPrompt = {
    command: "/eidnara-recomp",
    question: [
        "Discard this session's Eidnara folds and fold its history again with /eidnara-recomp?",
        "Recomp deletes the saved folds now, and later turns run each fold on the summarizer models again.",
        "Each summarizer call is billed at its model's rate. The deleted folds cannot be restored.",
    ].join("\n"),
    notRun: "## Eidnara Recomp Not Run\n\nThe session's folds are unchanged.",
};

export function wrapupPrompt(messagesToKeep: number): PaidCommandPrompt {
    const minutes = Math.round(MAX_WRAPUP_REQUEST_BUDGET_MS / 60_000);
    return {
        command: "/eidnara-wrapup",
        question: [
            "Compact older history with /eidnara-wrapup?",
            `Wrapup folds older history in rounds on the summarizer models and keeps the newest ${messagesToKeep} messages raw.`,
            `Each summarizer call is billed at its model's rate, and the rounds can run for up to ${minutes} minutes.`,
        ].join("\n"),
        notRun: "## Eidnara Wrapup Not Run\n\nThe session's history is unchanged.",
    };
}

export type DaemonSessionMethod = Parameters<RustModeModuleClient["call"]>[0]["method"];

export function moduleResponseValue(response: unknown): Record<string, unknown> {
    if (response && typeof response === "object") {
        const value = response as Record<string, unknown>;
        if (value.result && typeof value.result === "object") {
            return value.result as Record<string, unknown>;
        }
        return value;
    }
    return {};
}

export function rustCommandId(operation: string): string {
    return `opencode-${operation}-${randomUUID()}`;
}

/**
 * The daemon reads `session_id` from the body; the transport routes on the same id.
 *
 * `projectRoot` follows the invocation cwd: session lineage and `session.wrapup` authority are keyed by `(session, root)`, in the same git-root spelling the kernel memory routes bind, so a Pi `/cd` moves later commands with it.
 *
 * `ctx.signal` is the command's abort signal; the transport settles an aborted call without waiting out the request budget.
 */
export async function callDaemonSession(
    deps: DaemonSessionDeps,
    ctx: { cwd: string; signal?: AbortSignal | undefined },
    method: DaemonSessionMethod,
    body: Record<string, unknown>,
    timeoutMs?: number,
): Promise<Record<string, unknown>> {
    return moduleResponseValue(
        await deps.moduleClient.call({
            sessionId: body.session_id as string,
            projectRoot: resolveProjectRootDirectory(ctx.cwd),
            method,
            body,
            ...(ctx.signal ? { signal: ctx.signal } : {}),
            ...(timeoutMs === undefined ? {} : { timeoutMs }),
        }),
    );
}

export function formatRustOperationMessage(
    operation: "wrapup" | "recomp",
    value: Record<string, unknown>,
): string {
    const disposition = typeof value.disposition === "string" ? value.disposition : "failed";
    const summary = typeof value.summary === "string" ? value.summary : "";
    const rounds = typeof value.rounds === "number" ? value.rounds : 0;
    if (operation === "wrapup") {
        switch (disposition) {
            case "completed":
                return `## Eidnara Wrapup\n\n${summary || "Wrapup completed."}${summary && rounds > 0 ? ` (${rounds} round${rounds === 1 ? "" : "s"})` : ""}`;
            case "nothing_to_compact":
                return `## Eidnara Wrapup\n\n${summary || "Nothing to compact."}`;
            case "already_in_progress":
                return `## Eidnara Wrapup — Skipped\n\n/eidnara-wrapup is already running for this session${rounds > 0 ? ` (${rounds} round${rounds === 1 ? "" : "s"} complete)` : ""}. Wait for it to finish, then run /eidnara-wrapup again if more history remains.`;
            case "retryable":
                // A nonterminal disposition indicates that the drain made progress but stopped before the keep watermark for a retryable reason.
                return `## Eidnara Wrapup — Partial\n\n${summary || "Wrapup made progress but stopped before the keep watermark."} Run /eidnara-wrapup again to continue.`;
            default:
                return `## Eidnara Wrapup — Failed\n\n${summary || "Wrapup failed; try /eidnara-wrapup again."}${rounds > 0 ? ` (${rounds} round${rounds === 1 ? "" : "s"})` : ""}`;
        }
    }
    switch (disposition) {
        case "started":
            return "## Eidnara Recomp\n\nHistorySummarizer recomp started. Rebuilding history_segments from raw session history now.";
        case "already_in_progress":
            return "## Eidnara Recomp — Skipped\n\nHistorySummarizer recomp is already running for this session. Wait for it to finish, then try /eidnara-recomp again.";
        case "nothing_to_do":
            return "## Eidnara Recomp\n\nNothing to rebuild: this session has no published history_segments.";
        default:
            return `## Eidnara Recomp — Failed\n\n${summary || "HistorySummarizer recomp failed; try /eidnara-recomp again."}`;
    }
}

function statusUsage(value: Record<string, unknown>): Record<string, unknown> {
    return value.usage && typeof value.usage === "object"
        ? (value.usage as Record<string, unknown>)
        : {};
}

export function statusInputTokens(value: Record<string, unknown>): number {
    const usage = statusUsage(value);
    return typeof usage.current_total_input_tokens === "number"
        ? usage.current_total_input_tokens
        : 0;
}

/** The daemon's context limit, or `undefined` when the status carries none. */
export function statusContextLimitTokens(value: Record<string, unknown>): number | undefined {
    const limit = statusUsage(value).context_limit_tokens;
    return typeof limit === "number" && limit > 0 ? limit : undefined;
}

export function formatRustStatusText(value: Record<string, unknown>): string {
    const tokens = statusInputTokens(value);
    const limit = statusContextLimitTokens(value);
    const coverage = value.coverage_ordinal == null ? "none" : String(value.coverage_ordinal);
    const boundary = value.boundary_present === true ? "present" : "absent";
    const history_segments =
        typeof value.history_segment_count === "number" ? value.history_segment_count : 0;
    return [
        "### Module Cache",
        `- Usage: ${tokens.toLocaleString()}${limit === undefined ? " tokens" : ` / ${limit.toLocaleString()} tokens`}`,
        `- Boundary: ${boundary}`,
        `- Coverage ordinal: ${coverage}`,
        `- HistorySegments: ${history_segments}`,
        `- AWS credentials: ${formatAwsCredentialsHealth(awsCredentialsHealth(value.aws_credentials))}`,
    ].join("\n");
}

export function operationMessageLevel(text: string): CtxStatusLevel {
    const heading = text.split("\n", 1)[0] ?? "";
    if (heading.includes("Failed") || heading.includes("Invalid")) return "error";
    if (
        heading.includes("Skipped") ||
        heading.includes("Partial") ||
        heading.includes("Unsupported")
    )
        return "warning";
    return "info";
}
