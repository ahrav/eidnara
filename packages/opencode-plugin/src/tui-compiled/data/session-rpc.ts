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

function isRpcError(value: unknown): boolean {
    return value !== null && typeof value === "object" && "error" in value;
}

/**
 * The client caches usable snapshots by session when RPC cannot return one.
 * - RPC call fails before a usable snapshot is received (timeout, abort, parse error)
 *   - Server returns an error envelope
 *
 * The 5-minute staleness ceiling prevents old data after long disconnects.
 */
interface CachedSnapshot {
    snapshot: SidebarSnapshot;
    cachedAt: number;
}
const STICKY_TTL_MS = 5 * 60 * 1000;
const STICKY_MAX_ENTRIES = 100;
const stickySidebarCache = new Map<string, CachedSnapshot>();

/** The producer resolves a snapshot from both the session and the requested project root, so the cache key carries both. */
function stickyKey(sessionId: string, directory: string): string {
    return `${sessionId}\u001f${directory}`;
}

function rememberSidebarSnapshot(snapshot: SidebarSnapshot, directory: string): void {
    if (!snapshot.sessionId) return;
    const key = stickyKey(snapshot.sessionId, directory);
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
function recallSidebarSnapshot(sessionId: string, directory: string): SidebarSnapshot | undefined {
    const key = stickyKey(sessionId, directory);
    const cached = stickySidebarCache.get(key);
    if (!cached) return undefined;
    if (Date.now() - cached.cachedAt > STICKY_TTL_MS) {
        stickySidebarCache.delete(key);
        return undefined;
    }
    return { ...cached.snapshot, history_summarizerRunning: undefined };
}

/**
 * Answers `undefined` where no server answers and no answer of the last five minutes is held. Where Eidnara was updated
 * while the session was open it answers the advice on that, ahead of a held answer.
 */
export async function loadSidebarSnapshot(
    sessionId: string,
    directory: string,
): Promise<SidebarSnapshot | string | undefined> {
    if (!rpcClient) return recallSidebarSnapshot(sessionId, directory);
    try {
        const result = await rpcClient.call<SidebarSnapshot & { error?: string }>(
            "sidebar-snapshot",
            { sessionId, directory },
        );
        if (isRpcError(result)) {
            if (result.error === SESSION_OUTDATED) {
                // It can be another process of the project that says so, and the next look finds this one's own server first.
                rpcClient?.reset();
                return SESSION_OUTDATED;
            }
            return recallSidebarSnapshot(sessionId, directory);
        }
        // Every successful snapshot, including a zero-token one, becomes the newest cached value so a later failure replays current memory counts.
        rememberSidebarSnapshot(result, directory);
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
            return [UNCONFIRMED_DAEMON, SESSION_OUTDATED].find((text) => text === result.error);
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
