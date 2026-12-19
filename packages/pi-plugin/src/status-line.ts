import type { ExtensionAPI, ExtensionContext } from "@earendil-works/pi-coding-agent";
import { resolvePiWindowGeometry } from "./pi-context-limit";

const STATUS_KEY = "eidnara";
export const MEMORY_STATUS_KEY = "eidnara-memory";
const recompSessions = new Set<string>();

export interface StatusLineDeps {
    projectIdentity: string;
    /** Returning `undefined` clears `MEMORY_STATUS_KEY` at session start. */
    memoryNotice?: (ctx: ExtensionContext) => string | undefined;
}

const lastRenderedBySession = new Map<string, string>();
/**
 * Context tokens the latest assistant response reported, by session. Pi's `getContextUsage`
 * reads the whole branch, so the footer reads it only for a session with no response observed
 * since it started, compacted, or navigated. The reported count omits Pi's estimate for the
 * messages after that response, such as the tool results of the running turn.
 */
const reportedTokensBySession = new Map<string, number>();

/** Pi's `calculateContextTokens`, for a response whose usage reports a count. */
function reportedTokens(message: unknown): number | undefined {
    const record = message as
        | { role?: unknown; stopReason?: unknown; usage?: Record<string, unknown> }
        | undefined;
    const usage = record?.usage;
    if (record?.role !== "assistant" || !usage) return undefined;
    if (record.stopReason === "error" || record.stopReason === "aborted") return undefined;
    const count = (value: unknown) =>
        typeof value === "number" && Number.isFinite(value) && value > 0 ? value : 0;
    const tokens =
        count(usage.totalTokens) ||
        count(usage.input) + count(usage.output) + count(usage.cacheRead) + count(usage.cacheWrite);
    return tokens > 0 ? tokens : undefined;
}

/**
 * The daemon applies the whole recomp inside the `session.recomp` call and exposes no progress
 * afterwards, so the active window is exactly the in-flight call. Pi fires no event at either edge
 * of that window, which is why the repaint is forced here rather than left to the event hooks.
 */
export function setEidnaraRecompActive(
    ctx: ExtensionContext,
    sessionId: string,
    active: boolean,
): void {
    if (active) recompSessions.add(sessionId);
    else recompSessions.delete(sessionId);
    paintStatusLine(ctx, sessionId, true);
}

/** Repainting the status line requires `ctx`. */
export function clearEidnaraRecompActive(sessionId: string): void {
    recompSessions.delete(sessionId);
}

export function registerStatusLine(pi: ExtensionAPI, deps: StatusLineDeps): void {
    void deps.projectIdentity;

    pi.on("session_start", async (_event, ctx) => {
        updateStatusLine(ctx, deps, true);
        if (!deps.memoryNotice) return;
        let notice: string | undefined;
        try {
            notice = deps.memoryNotice(ctx);
        } catch {
            // If project configuration loading throws, the handler clears MEMORY_STATUS_KEY.
        }
        ctx.ui.setStatus(MEMORY_STATUS_KEY, notice);
    });
    pi.on("agent_end", async (_event, ctx) => updateStatusLine(ctx, deps));
    // Compaction and tree navigation change the context the last response measured.
    const remeasure = async (_event: unknown, ctx: ExtensionContext) => {
        const sessionId = resolveSessionId(ctx);
        if (sessionId) reportedTokensBySession.delete(sessionId);
        updateStatusLine(ctx, deps, true);
    };
    pi.on("session_compact", remeasure);
    pi.on("session_tree", remeasure);
    pi.on("tool_execution_end", async (_event, ctx) => updateStatusLine(ctx, deps));
    pi.on("message_end", async (event, ctx) => {
        const role = (event.message as { role?: unknown } | undefined)?.role;
        if (role !== "assistant") return;
        const sessionId = resolveSessionId(ctx);
        const tokens = reportedTokens(event.message);
        if (sessionId && tokens !== undefined) reportedTokensBySession.set(sessionId, tokens);
        updateStatusLine(ctx, deps);
    });
    pi.on("session_shutdown", async (_event, ctx) => {
        const sessionId = resolveSessionId(ctx);
        if (sessionId) {
            lastRenderedBySession.delete(sessionId);
            reportedTokensBySession.delete(sessionId);
        }
        ctx.ui.setStatus(STATUS_KEY, undefined);
        ctx.ui.setStatus(MEMORY_STATUS_KEY, undefined);
    });
}

export function updateStatusLine(ctx: ExtensionContext, deps: StatusLineDeps, force = false): void {
    void deps.projectIdentity;
    const sessionId = resolveSessionId(ctx);
    if (!sessionId) return;
    paintStatusLine(ctx, sessionId, force);
}

function paintStatusLine(ctx: ExtensionContext, sessionId: string, force: boolean): void {
    const text = renderStatusText(ctx, sessionId);
    if (!force && lastRenderedBySession.get(sessionId) === text) return;
    lastRenderedBySession.set(sessionId, text);
    ctx.ui.setStatus(STATUS_KEY, text);
}

export function renderStatusText(ctx: ExtensionContext, sessionId: string): string {
    const reported = reportedTokensBySession.get(sessionId);
    const usage = reported === undefined ? ctx.getContextUsage?.() : undefined;
    const inputTokens =
        reported ??
        (typeof usage?.tokens === "number" && Number.isFinite(usage.tokens)
            ? usage.tokens
            : undefined);
    const windowGeometry = resolvePiWindowGeometry({
        rawContextWindow: usage?.contextWindow ?? ctx.model?.contextWindow,
        model: ctx.model,
    });
    const usableSoft = windowGeometry?.usableSoft;
    const pct =
        inputTokens !== undefined && usableSoft !== undefined && usableSoft > 0
            ? (inputTokens / usableSoft) * 100
            : undefined;
    const state = recompSessions.has(sessionId) ? "recomp" : "idle";
    return `eidnara: ${inputTokens === undefined ? "--" : fmt(inputTokens)} (${pct === undefined ? "--" : `${Math.round(pct)}%`}) · ${state}`;
}

function resolveSessionId(ctx: ExtensionContext): string | undefined {
    const getSessionId = (ctx.sessionManager as { getSessionId?: () => string | undefined })
        .getSessionId;
    if (typeof getSessionId !== "function") return undefined;
    try {
        const id = getSessionId.call(ctx.sessionManager);
        return typeof id === "string" && id.length > 0 ? id : undefined;
    } catch {
        return undefined;
    }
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
