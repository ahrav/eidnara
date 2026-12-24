import { HostClient, type HostClientOptions } from "./client";
import { sameDaemonId } from "./types";

interface ProcessClientEntry {
    promise: Promise<HostClient>;
    client?: HostClient;
    connectionFile: string;
    /** The daemon that a passed start check named, for this client or for the dial that is to bring it. */
    checkedDaemonId?: Uint8Array;
}

const clients = new Map<string, ProcessClientEntry>();

/** The cache keys `credentialSource` by identity, so callers sharing a client must pass the same object. */
const referenceIds = new WeakMap<object, number>();
let nextReferenceId = 0;

function referenceKey(value: unknown): string {
    if (value === undefined) return "-";
    if (value === null) return "null";
    if (typeof value !== "object" && typeof value !== "function") return String(value);
    const existing = referenceIds.get(value as object);
    if (existing !== undefined) return `#${existing}`;
    nextReferenceId += 1;
    referenceIds.set(value as object, nextReferenceId);
    return `#${nextReferenceId}`;
}

/** Shared clients retain the first caller's configuration, so the cache key distinguishes construction-time behavior options: timeouts, route identity, and whether credential fingerprints are presented at all. */
function ownerKey(options: HostClientOptions): string {
    const identity = options.identity;
    return JSON.stringify([
        options.connectionFile,
        options.handshakeTimeoutMs ?? null,
        options.requestTimeoutMs ?? null,
        options.routeOpenDeadlineMs ?? null,
        options.shutdownDeadlineMs ?? null,
        options.targetKind ?? null,
        options.maxDiagnosticEventsPerSecond ?? null,
        identity === undefined
            ? null
            : [
                  identity.project_root,
                  identity.harness,
                  identity.session,
                  identity.credential_fingerprints === undefined
                      ? null
                      : Object.entries(identity.credential_fingerprints).sort(),
              ],
        referenceKey(options.credentialSource),
        referenceKey(options.awsSource),
        referenceKey(options.clock),
        referenceKey(options.sleep),
        referenceKey(options.diagnostics),
        referenceKey(options.connectionFileAfterOpen),
    ]);
}

/** `checkedDaemonId` is the daemon that a start check named ahead of this call; `checkedProcessDaemon` answers with it. */
export function processHostClient(
    options: HostClientOptions,
    checkedDaemonId?: Uint8Array,
): Promise<HostClient> {
    const key = ownerKey(options);
    const existing = clients.get(key);
    // Do not return a closed client; closing is irreversible.
    if (existing && !existing.client?.isClosed) {
        if (checkedDaemonId) existing.checkedDaemonId = checkedDaemonId.slice();
        return existing.promise;
    }
    if (existing) clients.delete(key);
    const created = HostClient.connect(options);
    const entry: ProcessClientEntry = {
        promise: created,
        connectionFile: options.connectionFile,
        ...(checkedDaemonId ? { checkedDaemonId: checkedDaemonId.slice() } : {}),
    };
    clients.set(key, entry);
    void created.then(
        (client) => {
            if (clients.get(key) === entry) entry.client = client;
        },
        () => {
            if (clients.get(key) === entry) clients.delete(key);
        },
    );
    return created;
}

/**
 * The daemon that a start check of this process named, as long as the process holds its connection to that daemon or is
 * dialing it. A connection that was lost, or that has another daemon behind it now, answers `undefined`.
 */
export function checkedProcessDaemon(connectionFile: string): Uint8Array | undefined {
    for (const { connectionFile: file, client, checkedDaemonId } of clients.values()) {
        if (file !== connectionFile || checkedDaemonId === undefined) continue;
        const held =
            client === undefined ||
            (!client.isClosed && sameDaemonId(client.authenticated?.daemonId, checkedDaemonId));
        if (held) return checkedDaemonId.slice();
    }
    return undefined;
}

/** The cache retains resolved promises, so a caller that closes a shared client must first drop the entry or later callers receive the closed instance. Eviction is identity-scoped: a concurrently created replacement under the same key survives. A recorded client is deleted synchronously; only a still-pending entry is awaited. */
export async function evictProcessHostClient(
    options: HostClientOptions,
    client: HostClient,
): Promise<void> {
    const key = ownerKey(options);
    const entry = clients.get(key);
    if (entry === undefined) return;
    if (entry.client !== undefined) {
        if (entry.client === client) clients.delete(key);
        return;
    }
    const resolved = await entry.promise.then(
        (value) => value,
        () => undefined,
    );
    if (resolved === client && clients.get(key) === entry) clients.delete(key);
}

/** Closes every client of the process, one still dialing included, whichever holder dialed it. */
export function closeProcessHostClients(): void {
    for (const { promise } of clients.values()) {
        void promise.then((value) => value.closeAsync()).catch(() => undefined);
    }
    clients.clear();
}
