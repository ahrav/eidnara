import type { ExtensionAPI, ExtensionContext } from "@earendil-works/pi-coding-agent";
import { resolvePiWindowGeometry } from "./pi-context-limit";

const STATUS_KEY = "eidnara";
export const MEMORY_STATUS_KEY = "eidnara-memory";
/** The calls for a wrapup that this process has under way in each session. The daemon refuses a second one at
 * once, and the first goes on. */
const wrapupsBySession = new Map<string, number>();
/** Whether the latest pass of each session took what the daemon prepared, once a request has had one. */
const preparedBySession = new Map<string, boolean>();

export interface StatusLineDeps {
    /** Unread. The start no longer names the project, which costs a walk of the Git history. */
    projectIdentity?: string;
    /** Returning `undefined` clears `MEMORY_STATUS_KEY`. */
    memoryNotice?: (ctx: ExtensionContext) => string | undefined;
}

const lastRenderedBySession = new Map<string, string>();
/** The tokens and the percent of each session's footer as they were last painted. */
const usageTextBySession = new Map<string, string>();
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
 * Says in the footer from here on whether the session's request leaves this plugin as the daemon prepared it. Another
 * extension can change it behind that. Of a request that the user has stopped nobody knows how it would have gone out, so the
 * word stays. The numbers stay as they were painted: a request waits for this, and Pi would read the whole branch for them.
 */
export function showPass(ctx: ExtensionContext, sessionId: string, isPrepared: boolean): void {
    try {
        if (ctx.signal?.aborted) return;
        preparedBySession.set(sessionId, isPrepared);
        const usageText = usageTextBySession.get(sessionId);
        if (usageText !== undefined) paintStatusLine(ctx, sessionId, false, usageText);
    } catch {
        // The footer informs and stops no request, and Pi throws on a context it has replaced.
    }
}

/**
 * Names the wrapup in the footer while `call` runs. It calls a model round by round and can take an hour.
 * Pi fires no event at either edge, so both edges repaint the footer.
 */
export async function showWrapup<T>(
    ctx: ExtensionContext,
    sessionId: string,
    call: () => Promise<T>,
): Promise<T> {
    const count = (by: number): void => {
        const running = (wrapupsBySession.get(sessionId) ?? 0) + by;
        if (running > 0) wrapupsBySession.set(sessionId, running);
        else wrapupsBySession.delete(sessionId);
        try {
            paintStatusLine(ctx, sessionId, true);
        } catch {
            // The footer informs and stops no command, and Pi throws on a context it has replaced.
        }
    };
    count(1);
    try {
        return await call();
    } finally {
        count(-1);
    }
}

/**
 * Returns what sets the memory key for the project of now, which the caller runs ahead of each prompt: a project's root
 * can change within a session, as where a directory gets a `.git` of its own, and capture follows it.
 */
export function registerStatusLine(pi: ExtensionAPI, deps: StatusLineDeps) {
    void deps.projectIdentity;

    const paintMemoryNotice = (ctx: ExtensionContext) => {
        if (!deps.memoryNotice) return;
        let notice: string | undefined;
        try {
            notice = deps.memoryNotice(ctx);
        } catch {
            // If project configuration loading throws, the handler clears MEMORY_STATUS_KEY.
        }
        ctx.ui.setStatus(MEMORY_STATUS_KEY, notice);
    };
    pi.on("session_start", async (_event, ctx) => {
        updateStatusLine(ctx, deps, true);
        paintMemoryNotice(ctx);
    });
    pi.on("agent_end", async (_event, ctx) => {
        updateStatusLine(ctx, deps);
        paintMemoryNotice(ctx);
    });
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
            usageTextBySession.delete(sessionId);
            reportedTokensBySession.delete(sessionId);
            preparedBySession.delete(sessionId);
        }
        ctx.ui.setStatus(STATUS_KEY, undefined);
        ctx.ui.setStatus(MEMORY_STATUS_KEY, undefined);
    });
    return paintMemoryNotice;
}

export function updateStatusLine(ctx: ExtensionContext, deps: StatusLineDeps, force = false): void {
    void deps.projectIdentity;
    const sessionId = resolveSessionId(ctx);
    if (!sessionId) return;
    paintStatusLine(ctx, sessionId, force);
}

function paintStatusLine(
    ctx: ExtensionContext,
    sessionId: string,
    force: boolean,
    usageText = renderUsageText(ctx, sessionId),
): void {
    usageTextBySession.set(sessionId, usageText);
    const text = renderStatusText(ctx, sessionId, usageText);
    if (!force && lastRenderedBySession.get(sessionId) === text) return;
    lastRenderedBySession.set(sessionId, text);
    ctx.ui.setStatus(STATUS_KEY, text);
}

export function renderStatusText(
    ctx: ExtensionContext,
    sessionId: string,
    usageText = renderUsageText(ctx, sessionId),
): string {
    const state = stateWord(sessionId);
    return state === undefined ? usageText : `${usageText} · ${state}`;
}

function renderUsageText(ctx: ExtensionContext, sessionId: string): string {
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
    return `eidnara: ${inputTokens === undefined ? "--" : fmt(inputTokens)} (${pct === undefined ? "--" : `${Math.round(pct)}%`})`;
}

/** Tokens and percent come from Pi. This word alone comes from the daemon, and a session without a request has none yet. */
function stateWord(sessionId: string): string | undefined {
    if (wrapupsBySession.has(sessionId)) return "wrapup";
    const isPrepared = preparedBySession.get(sessionId);
    if (isPrepared === undefined) return undefined;
    return isPrepared ? "on" : "off";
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
