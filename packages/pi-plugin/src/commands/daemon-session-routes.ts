import { randomUUID } from "node:crypto";
import type { ExtensionContext } from "@earendil-works/pi-coding-agent";
import { COMPACTION_ENABLED_PATH } from "@eidnara/opencode/config/agent-disable";
import { resolveProjectRootDirectory } from "@eidnara/opencode/features/context/project-identity";
import type { RustModeModuleClient } from "@eidnara/opencode/hooks/context/transform-session-client";
import {
    awsCredentialsHealth,
    formatAwsCredentialsHealth,
} from "@eidnara/opencode/shared/source-health";
import { WRAPUP_CANCEL_COMMAND } from "@eidnara/opencode/shared/wrapup-command";
import type { CtxStatusLevel } from "./pi-command-utils";

export const COMPACTION_OFF_COMMAND_UNAVAILABLE = `Unavailable: eidnara is in compaction-off mode (${COMPACTION_ENABLED_PATH}=false).`;

export const RECOMP_USAGE = [
    "Usage:",
    "- `/eidnara-recomp` — full rebuild from message 1 to the protected tail",
].join("\n");

export const RECOMP_RANGE_UNSUPPORTED =
    "The daemon rebuilds the whole session; `session.recomp` accepts no message range.";

export function isInteractiveTui(ctx: {
    mode?: ExtensionContext["mode"] | undefined;
    hasUI: boolean;
}): boolean {
    return ctx.mode === undefined ? ctx.hasUI : ctx.mode === "tui";
}

export async function approvePaidCommand(
    ctx: Pick<ExtensionContext, "ui">,
    title: string,
    message: string,
    closing: AbortSignal | undefined,
): Promise<boolean> {
    const choice = await ctx.ui.select(`${title}\n${message}`, ["No", "Yes"], {
        blockedKind: "permission",
        ...(closing ? { signal: closing } : {}),
    });
    return choice === "Yes";
}

export const RECOMP_CONFIRM_TITLE = "Discard this session's Eidnara folds with /eidnara-recomp?";

export const RECOMP_CONFIRM_MESSAGE =
    "Recomp deletes this session's saved Eidnara folds and their stored transcripts now. Later turns fold again only the history Pi still supplies, which after a Pi compaction begins with Pi's summary of the older messages. A fold can try more than one summarizer model, and each model attempt may be charged at that model's rate. The deleted folds cannot be restored.";

export const RECOMP_DECLINED =
    "## Eidnara Recomp Not Run\n\nRecomp did not run; the saved folds are unchanged.";

export const WRAPUP_CONFIRM_TITLE = "Compact older history with /eidnara-wrapup?";

export function wrapupConfirmMessage(messagesToKeep: number, budgetMs: number): string {
    const minutes = Math.round(budgetMs / 60_000);
    return `Wrapup folds older history in rounds with the summarizer models and keeps at least the newest ${messagesToKeep} messages raw. A round can try more than one summarizer model when a fallback is needed, and each model attempt may be charged at that model's rate. Rounds continue until no unfolded history remains, a round makes no progress, or the ${minutes}-minute budget ends. Run \`${WRAPUP_CANCEL_COMMAND}\` while it runs to request cancellation.`;
}

export const WRAPUP_DECLINED = "## Eidnara Wrapup Not Run\n\nWrapup did not run.";

export interface DaemonSessionDeps {
    moduleClient: RustModeModuleClient;
    /** Command paths use boot-resolved mode and must not reread configuration. */
    compactionOff?: boolean;
    /** Aborts when this runtime's `session_shutdown` begins. */
    runtimeClosing?: AbortSignal;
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
            return "## Eidnara Recomp\n\nHistorySummarizer recomp started. The saved folds are deleted, and later turns fold the history Pi supplies again.";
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
