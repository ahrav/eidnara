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
    /** The holders without a start check, as over a connection file that the user names. They take any daemon that the client reaches. */
    unchecked: number;
    /** `closing` ends with the close of the client, and `closingSince` says when that close began. */
    closing?: Promise<void>;
    closingSince?: number;
    /** The client is closed because its daemon was none that a start check has named. */
    disowned?: true;
}

/** How long a new dial waits for the close of a client that nobody disowned. */
const CLOSE_WAIT_MS = 250;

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

/** Shared clients retain the first caller's configuration, so the cache key distinguishes construction-time behavior options: timeouts, route identity, and whether credential fingerprints are presented at all. No holder gives `provider_addresses` here: a transport states them for each route. */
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
    /**
     * The holder is done with the client. The last holder's release closes it, and so does the release of the last holder
     * without a start check where the client has a daemon that no start check named: nobody that is left may use it.
     */
    release(): Promise<void>;
    /**
     * The daemon behind the client is not the one that this holder asked for. The client stays for the others where a
     * start check has named its daemon, or where one of them has no start check and takes any daemon. Otherwise nobody
     * may use it, so it closes for every holder: it would keep a place in a daemon that can lack one for the next start
     * check.
     */
    disown(): Promise<void>;
    /** Notes that a start check of this process named `daemonId` too, so a client that connects to that daemon stays for the other holders. */
    alsoChecked(daemonId: Uint8Array): void;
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
    if (checkedDaemonId) noteChecked(entry, checkedDaemonId);
    const unchecked = checkedDaemonId ? 0 : 1;
    entry.holders += 1;
    entry.unchecked += unchecked;
    let held = true;
    const release = (): Promise<void> => {
        const lastUnchecked = held && unchecked === 1 && entry.unchecked === 1;
        if (held) {
            entry.holders -= 1;
            entry.unchecked -= unchecked;
        }
        held = false;
        if (entry.holders === 0) return close(entry);
        if (!lastUnchecked) return entry.closing ?? Promise.resolve();
        // Where the dial settles in this turn, those that wait for it note the check that names its daemon ahead of this look.
        return Promise.resolve().then(() =>
            isForNobody(entry) ? closeDisowned(entry) : entry.closing,
        );
    };
    return {
        client: entry.promise,
        dialed,
        release,
        disown: () => {
            const released = release();
            const daemonId = entry.client?.authenticated?.daemonId;
            if (entry.unchecked > 0 || isChecked(entry, daemonId)) return released;
            return closeDisowned(entry);
        },
        alsoChecked: (daemonId) => noteChecked(entry, daemonId),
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
        unchecked: 0,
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

/** A client that connects again names no daemon, and can come back with the one that a check named. */
function isForNobody(entry: ProcessClientEntry): boolean {
    const daemonId = entry.client?.authenticated?.daemonId;
    if (entry.closing || entry.unchecked > 0 || !daemonId) return false;
    return !isChecked(entry, daemonId);
}

function noteChecked(entry: ProcessClientEntry, daemonId: Uint8Array): void {
    if (!isChecked(entry, daemonId)) entry.checked.push(Uint8Array.from(daemonId));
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
        entry.closingSince = performance.now();
        entry.closing = closed.then(settled, settled);
    }
    return entry.closing;
}

function closeDisowned(entry: ProcessClientEntry): Promise<void> {
    entry.disowned = true;
    return close(entry);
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
 * Settles when the clients over `connectionFile` that close now have closed; `undefined` where a start check or a dial has
 * no close to wait for. A client counts as one of the daemon's few connections until its close has ended. The close of a
 * disowned client is always waited for. The close of another client is waited for only where the process holds no client of
 * these options that the caller could join, and for `CLOSE_WAIT_MS` at most: such a close can take seconds while a route
 * opens, and a daemon with a free connection needs no wait. The daemon counts the connection as free a moment after the
 * close has ended here.
 */
export function closingProcessClients(
    connectionFile: string,
    options: () => HostClientOptions,
): Promise<unknown> | undefined {
    const closing = [...unclosed].filter(
        (entry) => entry.closing && entry.connectionFile === connectionFile,
    );
    if (closing.length === 0) return undefined;
    const joinable = clients.has(ownerKey(options()));
    const waits: Promise<unknown>[] = [];
    for (const { closing: end, closingSince = 0, disowned } of closing) {
        const leftMs = closingSince + CLOSE_WAIT_MS - performance.now();
        if (disowned) waits.push(end as Promise<void>);
        else if (!joinable && leftMs > 0) {
            waits.push(Promise.race([end, new Promise((resolve) => setTimeout(resolve, leftMs))]));
        }
    }
    return waits.length > 0 ? Promise.all(waits) : undefined;
}

/**
 * Closes every client of the process, one still dialing included, whoever holds it. The closes begin at once; the
 * promise settles when each has ended, within the client's own bounds, and never rejects.
 */
export async function closeProcessHostClients(): Promise<void> {
    await Promise.all([...unclosed].map(close));
}
