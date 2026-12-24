import { HostClient, type HostClientOptions } from "./client";
import { sameDaemonId } from "./types";

interface ProcessClientEntry {
    key: string;
    promise: Promise<HostClient>;
    client?: HostClient;
    connectionFile: string;
    /**
     * The daemons that start checks of this process named for this client, or for the dial that is to bring it. An id
     * names one run of a daemon, so what one check found stands beside what another finds later.
     */
    readonly checked: Uint8Array[];
    holders: number;
    closing?: Promise<void>;
    /** The client is closed because its daemon was none that a start check has named. */
    disowned?: true;
}

/** The clients and dials that a caller is given, by their options. */
const clients = new Map<string, ProcessClientEntry>();
/** Every client and dial that is not closed, one that is given to nobody any more included. */
const unclosed = new Set<ProcessClientEntry>();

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

/** One holder's part in a shared client. Each way to let go ends the lease, and a second one changes nothing. */
export interface ProcessClientLease {
    /** The shared client, or the dial that is to bring it. */
    readonly client: Promise<HostClient>;
    /** This lease began the dial. Otherwise the client was there, or on its way. */
    readonly dialed: boolean;
    /** The holder is done with the client. The last holder's release closes it. */
    release(): Promise<void>;
    /**
     * The daemon behind the client is not the one that this holder asked for. The client stays for the others where a
     * start check has named its daemon. Otherwise nobody may use it, so it closes for every holder: it would keep a
     * place in a daemon that can lack one for the next start check.
     */
    disown(): Promise<void>;
    /** The connection is lost: closes the client for every holder. */
    retire(): Promise<void>;
}

/**
 * Takes a lease on the process's client of these options, and dials where there is none. A caller holds its lease from
 * before it waits for the dial, so that a holder that lets go meanwhile closes nothing under it. `checkedDaemonId` is the
 * daemon that a start check named ahead of this call; `checkedProcessDaemon` answers with it while it is the client's.
 */
export function leaseProcessHostClient(
    options: HostClientOptions,
    checkedDaemonId?: Uint8Array,
): ProcessClientLease {
    const key = ownerKey(options);
    const existing = clients.get(key);
    // Closing is irreversible, so nobody is given a closed client.
    const dialed = existing === undefined || existing.client?.isClosed === true;
    const entry = dialed ? dial(key, options) : existing;
    if (checkedDaemonId && !isChecked(entry, checkedDaemonId)) {
        entry.checked.push(Uint8Array.from(checkedDaemonId));
    }
    entry.holders += 1;
    let held = true;
    const release = (): Promise<void> => {
        if (held) entry.holders -= 1;
        held = false;
        return entry.holders === 0 ? close(entry) : (entry.closing ?? Promise.resolve());
    };
    return {
        client: entry.promise,
        dialed,
        release,
        disown: () => {
            const released = release();
            const daemonId = entry.client?.authenticated?.daemonId;
            if (isChecked(entry, daemonId)) return released;
            entry.disowned = true;
            return close(entry);
        },
        retire: () => {
            void release();
            return close(entry);
        },
    };
}

function dial(key: string, options: HostClientOptions): ProcessClientEntry {
    const entry: ProcessClientEntry = {
        key,
        promise: HostClient.connect(options),
        connectionFile: options.connectionFile,
        checked: [],
        holders: 0,
    };
    clients.set(key, entry);
    unclosed.add(entry);
    void entry.promise.then(
        (client) => {
            entry.client = client;
        },
        () => {
            forget(entry);
            unclosed.delete(entry);
        },
    );
    return entry;
}

function isChecked({ checked }: ProcessClientEntry, daemonId: Uint8Array | undefined): boolean {
    return checked.some((id) => sameDaemonId(id, daemonId));
}

/** A replacement under the same key stays. */
function forget(entry: ProcessClientEntry): void {
    if (clients.get(entry.key) === entry) clients.delete(entry.key);
}

/** Ahead of the close the entry is forgotten, or the next caller would be given the closed client. */
function close(entry: ProcessClientEntry): Promise<void> {
    forget(entry);
    if (entry.closing === undefined) {
        const settled = (): void => {
            unclosed.delete(entry);
        };
        const closed = entry.client
            ? entry.client.closeAsync()
            : entry.promise.then((client) => client.closeAsync());
        entry.closing = closed.then(settled, settled);
    }
    return entry.closing;
}

/**
 * The daemon that a start check of this process named, as long as the process holds a client of these options with a
 * connection to that daemon, or is dialing it. A connection that was lost, or that has another daemon behind it now,
 * answers `undefined`. `options` is asked for only where the process holds a client over the file.
 */
export function checkedProcessDaemon(
    connectionFile: string,
    options: () => HostClientOptions,
): Uint8Array | undefined {
    for (const entry of clients.values()) {
        if (entry.connectionFile !== connectionFile || entry.checked.length === 0) continue;
        if (entry.key !== ownerKey(options())) continue;
        const { client } = entry;
        const daemonId = client ? client.authenticated?.daemonId : entry.checked.at(-1);
        if (daemonId && !client?.isClosed && isChecked(entry, daemonId)) {
            return Uint8Array.from(daemonId);
        }
    }
    return undefined;
}

/**
 * The end of each client over `connectionFile` that is closing because its daemon was none that a start check has named;
 * `undefined` where there is none. Until then such a client keeps a place in that daemon.
 */
export function disownedProcessClients(connectionFile: string): Promise<unknown> | undefined {
    const closing = [...unclosed].filter(
        (entry) => entry.disowned && entry.connectionFile === connectionFile,
    );
    return closing.length > 0 ? Promise.all(closing.map((entry) => entry.closing)) : undefined;
}

/**
 * Closes every client of the process, one still dialing included, whoever holds it. The closes begin at once; the
 * promise settles when each has ended, within the client's own bounds, and never rejects.
 */
export async function closeProcessHostClients(): Promise<void> {
    await Promise.all([...unclosed].map(close));
}
