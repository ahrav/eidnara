/**
 * TUI data layer — pure RPC client, no direct SQLite access.
 */
import { getEidnaraStorageDir } from "../../shared/data-path";
import {
    SESSION_OUTDATED,
    UNCONFIRMED_DAEMON,
} from "../../shared/host-lifecycle/unconfirmed-daemon";
import { EidnaraRpcClient } from "../../shared/rpc-client";
import type { SidebarSnapshot, StatusDetail } from "../../shared/rpc-types";

export type { SidebarSnapshot, StatusDetail };

let rpcClient: EidnaraRpcClient | null = null;
let rpcGeneration = 0;

/** Initialize the RPC client. Call once on TUI startup. */
export function initRpcClient(directory: string): void {
    const storageDir = getEidnaraStorageDir();
    // Bump the generation before replacing the client so late notification
    // responses from a disposed client are ignored (the WS socket observes the
    // new generation and abandons its in-flight connect).
    rpcGeneration += 1;
    rpcClient = new EidnaraRpcClient(storageDir, directory);
}

export function getRpcGeneration(): number {
    return rpcGeneration;
}

export async function hasLiveEndpoint(directory: string): Promise<boolean> {
    const client = new EidnaraRpcClient(getEidnaraStorageDir(), directory);
    return (await client.resolveEndpoint()) !== null;
}

/**
 * */
export function getRpcClient(): EidnaraRpcClient | null {
    return rpcClient;
}

/* */
export function closeRpc(): void {
    rpcGeneration += 1;
    rpcClient?.reset();
    rpcClient = null;
}

/** Whether `value` is an error envelope, or no object at all, as a peer of another build can answer. */
function isRpcError(value: unknown): value is { error: unknown } {
    return value === null || typeof value !== "object" || "error" in value;
}

/**
 * The client caches the newest answer by session for a call that brings none.
 * - RPC call fails before an answer is received (timeout, abort, parse error)
 *   - Server returns any other error envelope
 *
 * The 5-minute staleness ceiling prevents old data after long disconnects.
 */
interface CachedSnapshot {
    snapshot: SidebarSnapshot | typeof SESSION_OUTDATED;
    cachedAt: number;
}
const STICKY_TTL_MS = 5 * 60 * 1000;
const STICKY_MAX_ENTRIES = 100;
const stickySidebarCache = new Map<string, CachedSnapshot>();

/** The producer resolves a snapshot from both the session and the requested project root, so the cache key carries both. */
function stickyKey(sessionId: string, directory: string): string {
    return `${sessionId}\u001f${directory}`;
}

function rememberSidebarSnapshot(snapshot: CachedSnapshot["snapshot"], key: string): void {
    // The entry cap prevents unbounded growth across session switches.
    if (stickySidebarCache.size >= STICKY_MAX_ENTRIES && !stickySidebarCache.has(key)) {
        const firstKey = stickySidebarCache.keys().next().value;
        if (firstKey) stickySidebarCache.delete(firstKey);
    }
    stickySidebarCache.set(key, {
        snapshot,
        cachedAt: Date.now(),
    });
}

/** The counts of a remembered answer hold for a while. Whether a summary runs is known from an answer of now alone. */
function recallSidebarSnapshot(
    sessionId: string,
    directory: string,
): SidebarSnapshot | string | undefined {
    const key = stickyKey(sessionId, directory);
    const cached = stickySidebarCache.get(key);
    if (!cached) return undefined;
    if (Date.now() - cached.cachedAt > STICKY_TTL_MS) {
        stickySidebarCache.delete(key);
        return undefined;
    }
    if (cached.snapshot === SESSION_OUTDATED) return SESSION_OUTDATED;
    return { ...cached.snapshot, history_summarizerRunning: undefined };
}

/**
 * Answers `undefined` where no server answers and no answer of the last five minutes is held. Where Eidnara was updated
 * while the session was open it answers the advice on that, and holds it as it holds the counts, until a snapshot comes.
 */
export async function loadSidebarSnapshot(
    sessionId: string,
    directory: string,
): Promise<SidebarSnapshot | string | undefined> {
    if (!rpcClient) return recallSidebarSnapshot(sessionId, directory);
    try {
        const result = await rpcClient.call<SidebarSnapshot>("sidebar-snapshot", {
            sessionId,
            directory,
        });
        if (isRpcError(result)) {
            if (result?.error === SESSION_OUTDATED)
                rememberSidebarSnapshot(SESSION_OUTDATED, stickyKey(sessionId, directory));
            return recallSidebarSnapshot(sessionId, directory);
        }
        // Every successful snapshot, including a zero-token one, becomes the newest cached value so a later failure replays current memory counts.
        if (result.sessionId) rememberSidebarSnapshot(result, stickyKey(sessionId, directory));
        return result;
    } catch {
        return recallSidebarSnapshot(sessionId, directory);
    }
}

/**
 * Answers `undefined` where the details could not be read: no server, an error answer or no answer in time. Behind a
 * daemon of another install, or an update of this one, it answers the advice on that, the errors with a text for the user.
 */
export async function loadStatusDetail(
    sessionId: string,
    directory: string,
    modelKey?: string,
): Promise<StatusDetail | string | undefined> {
    if (!rpcClient) return undefined;
    try {
        const result = await rpcClient.call<StatusDetail & { error?: string }>("status-detail", {
            sessionId,
            directory,
            modelKey,
        });
        if (isRpcError(result)) {
            return [UNCONFIRMED_DAEMON, SESSION_OUTDATED].find((text) => text === result?.error);
        }
        return result;
    } catch {
        return undefined;
    }
}

export async function loadToastDurationMs(): Promise<number> {
    if (!rpcClient) return 5000;
    try {
        const result = await rpcClient.call<{ toastDurationMs?: number }>("toast-duration", {});
        return typeof result.toastDurationMs === "number" ? result.toastDurationMs : 5000;
    } catch {
        return 5000;
    }
}

/**
 */
