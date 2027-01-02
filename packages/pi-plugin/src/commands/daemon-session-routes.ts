import { randomUUID } from "node:crypto";
import { resolveProjectRootDirectory } from "@eidnara/opencode/features/context/project-identity";
import {
    parseRefusedModels,
    type RustModeModuleClient,
} from "@eidnara/opencode/hooks/context/transform-session-client";
import type { PluginFoldAuthority } from "@eidnara/opencode/shared/fold-authority-status";
import type { UnservedAddresses } from "@eidnara/opencode/shared/moved-address";
import {
    awsCredentialsHealth,
    formatAwsCredentialsHealth,
} from "@eidnara/opencode/shared/source-health";
import { refusedModelNotices, summarizerNotice } from "@eidnara/opencode/shared/summarizer-failure";
import type { CtxStatusLevel } from "./pi-command-utils";

/** What a command that needs compaction answers while it is off. */
export const compactionOffCommandText = (cause: string): string =>
    `Unavailable: Eidnara compaction is disabled (${cause}).`;

export interface DaemonSessionDeps {
    moduleClient: RustModeModuleClient;
    /** Why compaction is off, or `undefined` while it is on. It is fixed at the start, and no command looks for it anew. */
    compactionOff?: string;
    /** The configuration of the start and a look at the user's file, by which the daemon can fold by now. */
    foldAuthority?: PluginFoldAuthority;
    /** What the daemon does not call for this process's sessions, by its answer to their latest route. */
    unservedAddresses?: () => UnservedAddresses | undefined;
    /** Whether `host.connection_file` names the daemon, which `eidnara daemon stop` does not end then. */
    isNamedDaemon?: boolean;
    /** Whether no summary can come for this process's sessions, by the daemon's answer to their latest route or by the user's file. */
    foldsNothing?: () => boolean;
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

export function formatWrapupMessage(value: Record<string, unknown>): string {
    const disposition = typeof value.disposition === "string" ? value.disposition : "failed";
    const summary = typeof value.summary === "string" ? value.summary : "";
    const rounds = typeof value.rounds === "number" ? value.rounds : 0;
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

export function formatRustStatusText(
    value: Record<string, unknown>,
    unserved?: UnservedAddresses,
    isNamedDaemon?: boolean,
): string {
    const tokens = statusInputTokens(value);
    const limit = statusContextLimitTokens(value);
    const coverage = value.coverage_ordinal == null ? "none" : String(value.coverage_ordinal);
    const boundary = value.boundary_present === true ? "present" : "absent";
    const history_segments =
        typeof value.history_segment_count === "number" ? value.history_segment_count : 0;
    const refused = parseRefusedModels(value.refused_models);
    const notice = summarizerNotice(
        value.history_summarizer,
        "Pi",
        refused,
        unserved,
        isNamedDaemon,
    );
    return [
        "### Module Cache",
        `- Usage: ${tokens.toLocaleString()}${limit === undefined ? " tokens" : ` / ${limit.toLocaleString()} tokens`}`,
        `- Boundary: ${boundary}`,
        `- Coverage ordinal: ${coverage}`,
        `- HistorySegments: ${history_segments}`,
        `- AWS credentials: ${formatAwsCredentialsHealth(awsCredentialsHealth(value.aws_credentials))}`,
        ...(notice === undefined ? [] : [`- ⚠ HistorySummarizer: ${notice.text}`]),
        ...(refused ? refusedModelNotices(refused).map(({ text }) => `- ${text}`) : []),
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
