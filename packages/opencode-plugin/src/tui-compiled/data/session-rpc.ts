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
 *   - Server returns any other error envelope, but for one that says that the daemon refuses the session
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
        const result = await rpcClient.call<SidebarSnapshot & { refused?: boolean }>(
            "sidebar-snapshot",
            { sessionId, directory },
        );
        if (isRpcError(result)) {
            if (result?.error === SESSION_OUTDATED)
                rememberSidebarSnapshot(SESSION_OUTDATED, stickyKey(sessionId, directory));
            // The daemon refuses the session, so the counts of an earlier answer can be another person's.
            if (result?.refused) stickySidebarCache.delete(stickyKey(sessionId, directory));
            return recallSidebarSnapshot(sessionId, directory);
        }
        // Every successful snapshot, including a zero-token one, becomes the newest cached value so a later failure replays current memory counts.
        if (result.sessionId) rememberSidebarSnapshot(result, stickyKey(sessionId, directory));
        return result;
    } catch {
        return recallSidebarSnapshot(sessionId, directory);
    }
}

const STATUS_UNREAD =
    "The status could not be read. To check Eidnara's setup, run:\neidnara doctor";

/**
 * Answers a text for the user where the details could not be read: no server, an error answer or no answer in time. Of
 * the errors those alone of a daemon of another install and of an update of this one have such a text. Behind it stands
 * what the plugin knows to hold without the daemon.
 */
export async function loadStatusDetail(
    sessionId: string,
    directory: string,
    modelKey?: string,
): Promise<StatusDetail | string> {
    if (!rpcClient) return STATUS_UNREAD;
    try {
        const result = await rpcClient.call<StatusDetail & { error?: string; stillHolds?: string }>(
            "status-detail",
            { sessionId, directory, modelKey },
        );
        if (!isRpcError(result)) return result;
        const known = [UNCONFIRMED_DAEMON, SESSION_OUTDATED].find((text) => text === result?.error);
        const why = known ?? STATUS_UNREAD;
        return result?.stillHolds ? `${why}\n\n${result.stillHolds}` : why;
    } catch {
        return STATUS_UNREAD;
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

/** Ends the wait of a `/eidnara-aug` at the server that showed it: another one of the directory does not know its `id`. */
export function cancelAugmentation(directory: string, id: string, instanceId?: string) {
    const client = new EidnaraRpcClient(getEidnaraStorageDir(), directory, {
        instanceId,
        retryDelayMs: 50,
    });
    return client.call("cancel-augmentation", { id });
}
