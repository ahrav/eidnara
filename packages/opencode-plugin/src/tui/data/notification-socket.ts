/**
 * The TUI receives server notifications over a persistent WebSocket.
 *
 * The TUI plugin and the server plugin run in separate Bun runners in the same process.
 * The server pushes queued notifications without polling.
 *
 * The `hello` message carries the active session so the server delivers only that session's and global notifications.
 * The watcher reads only `api.route.current` to track session changes without IPC.
 * The watcher re-scopes the socket only when the active session changes.
 * The watcher performs no network work while the session is unchanged.
 */

import { getRpcClient, getRpcGeneration } from "./session-rpc";

export interface SocketNotification {
    id: number;
    type: string;
    payload: Record<string, unknown>;
    sessionId?: string;
    /** The server that this came from. */
    instanceId?: string;
}

interface NotificationSocketOptions {
    /** The socket re-reads the active session ID to follow session switches. */
    getSessionId: () => string | null;
    /** The callback returns `true` only after the notification is fully consumed and can be acknowledged.
     * The status dialog loads what it shows, so `onNotification` may return a Promise. */
    onNotification: (notification: SocketNotification) => boolean | Promise<boolean>;
    /** True while a dialog is open. An answer is not shown then, since it would take the place of what the user is at. */
    isDialogOpen?: () => boolean;
    /** The wait whose dialog is open. Each hello names it, since its end can have come while no socket was open. */
    getShownWait?: () => string | undefined;
    /** Runs on every socket open, so RPC-backed preferences can be (re)loaded once the server is reachable.
     * Notifications from that connection, the hello backlog included, are handled only after the returned promise settles. */
    onConnected?: () => void | Promise<void>;
}

const RECONNECT_BASE_MS = 500;
const RECONNECT_MAX_MS = 10_000;
/**
 * The watcher performs no IPC when the active session is unchanged. */
const SESSION_WATCH_MS = 1_000;

/** Bun's constructor accepts connection headers; the DOM declaration that `tsconfig.tui.json` loads for Solid's JSX types does not. */
const HeaderedWebSocket = WebSocket as unknown as new (
    url: string,
    options: { headers: Record<string, string> },
) => WebSocket;

let socket: WebSocket | null = null;
let reconnectTimer: ReturnType<typeof setTimeout> | undefined;
let sessionWatchTimer: ReturnType<typeof setInterval> | undefined;
let reconnectAttempt = 0;
let closed = false;
let helloedSession: string | null = null;
/** A frame of this terminal's session was not shown, for its route or an open dialog. A hello brings an answer again. */
let declined = false;
/** Counts the stops, so that what a handler showed before one is not remembered behind it. */
let stops = 0;
let opts: NotificationSocketOptions | null = null;
let activeToken: string | null = null;
/* */
let connectGeneration = 0;
/** `nextAttemptId` lets stop/restart invalidate a late endpoint lookup before it publishes a socket.
 * */
let nextAttemptId = 0;
let inFlightAttemptId: number | null = null;

const GLOBAL_CURSOR_KEY = "global";
const SESSION_CURSOR_PREFIX = "session:";
const MAX_DEDUPED_NOTIFICATION_IDS = 500;
const LEGACY_INSTANCE_ID = "legacy";
type NotificationProtocolMode = "legacy" | "v2";

/**
 * A legacy server announces no instance ID and restarts notification IDs at 1, so its port-file identity supplies the epoch: a restart changes `started_at`, a reconnect does not.
 */
function legacyInstanceId(endpoint: { port: number; startedAt: number }): string {
    return `${LEGACY_INSTANCE_ID}:${endpoint.port}:${endpoint.startedAt}`;
}

/**
 * Notification IDs restart with each server instance, so cursor and deduplication keys include the instance epoch.
 */
let activeInstanceId: string | null = null;
/** The epoch a legacy `hello-ack` on the current socket resolves to. */
let socketLegacyInstanceId: string = LEGACY_INSTANCE_ID;
let notificationProtocolMode: NotificationProtocolMode | null = null;
const bufferedNotifications: SocketNotification[] = [];
const lastHandledIdByCursor = new Map<string, number>();
const handledNotificationIds = new Set<string>();
const handledNotificationIdOrder: string[] = [];
const legacyUnconsumedIdsByCursor = new Map<string, Set<number>>();
const legacyConsumedIdsByCursor = new Map<string, Set<number>>();
/** Dialog actions share UI state, so notification handlers must never overlap. */
let notificationHandlingChain: Promise<void> = Promise.resolve();

/** The socket reconnects after a drop. */
export function startNotificationSocket(options: NotificationSocketOptions): void {
    opts = options;
    closed = false;
    if (!socket && inFlightAttemptId === null) void connect();
    if (!sessionWatchTimer) {
        sessionWatchTimer = setInterval(watchSession, SESSION_WATCH_MS);
    }
}

/* */
export function stopNotificationSocket(): void {
    closed = true;
    stops += 1;
    declined = false;
    nextAttemptId += 1;
    inFlightAttemptId = null;
    if (reconnectTimer) {
        clearTimeout(reconnectTimer);
        reconnectTimer = undefined;
    }
    if (sessionWatchTimer) {
        clearInterval(sessionWatchTimer);
        sessionWatchTimer = undefined;
    }
    try {
        socket?.close();
    } catch {
        // best-effort
    }
    socket = null;
    opts = null;
    activeToken = null;
    helloedSession = null;
    reconnectAttempt = 0;
    activeInstanceId = null;
    notificationProtocolMode = null;
    bufferedNotifications.length = 0;
    lastHandledIdByCursor.clear();
    handledNotificationIds.clear();
    handledNotificationIdOrder.length = 0;
    legacyUnconsumedIdsByCursor.clear();
    legacyConsumedIdsByCursor.clear();
    // The chain is kept: a handler still at work must finish before a replacement socket's handler opens a dialog. Its later generation checks stop only the acknowledgement.
}

function scheduleReconnect(): void {
    if (closed) return;
    if (reconnectTimer) return;
    const delay = Math.min(RECONNECT_BASE_MS * 2 ** reconnectAttempt, RECONNECT_MAX_MS);
    reconnectAttempt += 1;
    reconnectTimer = setTimeout(() => {
        reconnectTimer = undefined;
        connect();
    }, delay);
}

async function connect(): Promise<void> {
    if (closed || socket || inFlightAttemptId !== null) return;

    const client = getRpcClient();
    if (!client) {
        scheduleReconnect();
        return;
    }

    const attemptId = ++nextAttemptId;
    const rpcGeneration = getRpcGeneration();
    inFlightAttemptId = attemptId;
    const endpoint = await client.resolveEndpoint();
    // A stop, or a restart that launched a newer attempt, already owns `inFlightAttemptId`.
    if (closed || inFlightAttemptId !== attemptId) {
        return;
    }
    inFlightAttemptId = null;
    if (getRpcGeneration() !== rpcGeneration) {
        // The endpoint belongs to a replaced client; the retry resolves it against the current one.
        scheduleReconnect();
        return;
    }
    if (!endpoint) {
        scheduleReconnect();
        return;
    }

    let ws: WebSocket;
    try {
        ws = new HeaderedWebSocket(`ws://127.0.0.1:${endpoint.port}/ws`, {
            headers: endpoint.token ? { Authorization: `Bearer ${endpoint.token}` } : {},
        });
    } catch {
        client.reset();
        scheduleReconnect();
        return;
    }

    if (closed || getRpcGeneration() !== rpcGeneration || socket) {
        ws.close();
        return;
    }
    connectGeneration = rpcGeneration;
    activeToken = endpoint.token;
    notificationProtocolMode = null;
    bufferedNotifications.length = 0;
    socketLegacyInstanceId = legacyInstanceId(endpoint);
    switchNotificationEpoch(endpoint.instanceId ?? socketLegacyInstanceId);
    socket = ws;

    ws.addEventListener("open", () => {
        if (socket !== ws || getRpcGeneration() !== connectGeneration) {
            ws.close();
            return;
        }
        reconnectAttempt = 0;
        // Queued ahead of the hello so the backlog the server answers with is handled after the refresh settles.
        const connected = opts?.onConnected;
        if (connected) {
            notificationHandlingChain = notificationHandlingChain
                .then(() => connected())
                .catch(() => {});
        }
        sendHello(ws, endpoint.token);
    });

    ws.addEventListener("message", (event) => {
        if (socket !== ws) return;
        handleSocketMessage(ws, String((event as MessageEvent).data), endpoint.token);
    });

    const onDown = () => {
        if (socket !== ws) return;
        client.reset();
        socket = null;
        activeToken = null;
        helloedSession = null;
        notificationProtocolMode = null;
        bufferedNotifications.length = 0;
        scheduleReconnect();
    };
    ws.addEventListener("close", onDown);
    ws.addEventListener("error", onDown);
}

function sendHello(ws: WebSocket, token: string | null): void {
    const sessionId = opts?.getSessionId() ?? undefined;
    helloedSession = sessionId ?? null;
    declined = false;
    ws.send(
        JSON.stringify({
            type: "hello",
            protocol: 2,
            instanceId: activeInstanceId,
            token: token ?? "",
            sessionId,
            shownWait: opts?.getShownWait?.(),
            // Older servers read scoped cursors; protocol 2 servers rely only on exact acknowledgements.
            // Protocol 2 servers do not prune notifications from scoped cursors.
            lastReceivedId: cursorForKey(cursorKeyForSession(sessionId)),
            globalLastReceivedId: cursorForKey(cursorKeyForSession(undefined)),
        }),
    );
}

function handleSocketMessage(ws: WebSocket, raw: string, token: string | null): void {
    let msg: {
        type?: string;
        notification?: SocketNotification;
        error?: string;
        instanceId?: string;
    };
    try {
        msg = JSON.parse(raw);
    } catch {
        return;
    }

    if (msg.type === "hello-ack") {
        if (typeof msg.instanceId === "string") {
            notificationProtocolMode = "v2";
            if (msg.instanceId !== activeInstanceId) {
                switchNotificationEpoch(msg.instanceId);
                sendHello(ws, token);
            }
        } else {
            // A hello-ack without an instance ID identifies the frozen v0.32 protocol.
            // server ignores exact-id acks, so cursors must remain gap-safe.
            notificationProtocolMode = "legacy";
            switchNotificationEpoch(socketLegacyInstanceId);
        }
        flushBufferedNotifications(ws);
        return;
    }

    if (msg.type === "notification" && msg.notification) {
        if (notificationProtocolMode === null) {
            bufferedNotifications.push(msg.notification);
        } else {
            queueNotification(ws, msg.notification);
        }
        return;
    }

    if (msg.type === "error") {
        // The client closes the socket and retries after rediscovering the port and token when the server rejects it.
        try {
            ws.close();
        } catch {
            // best-effort
        }
    }
}

function flushBufferedNotifications(ws: WebSocket): void {
    const pending = bufferedNotifications.splice(0);
    for (const notification of pending) queueNotification(ws, notification);
}

function queueNotification(ws: WebSocket, notification: SocketNotification): void {
    const deliveryInstanceId = activeInstanceId ?? LEGACY_INSTANCE_ID;
    const deliveryMode = notificationProtocolMode;
    if (deliveryMode === null) return;
    // A single promise chain lets each handler see whether the one before it opened a dialog.
    notificationHandlingChain = notificationHandlingChain
        .then(() => handleNotification(ws, notification, deliveryInstanceId, deliveryMode))
        .catch(() => {});
}

/** Whether the terminal shows another session than the frame's, or a dialog that an answer would replace. */
function cannotShow({ sessionId, payload }: SocketNotification): boolean {
    if (sessionId === undefined) return false;
    if (sessionId !== (opts?.getSessionId() ?? null)) return true;
    return payload?.answer === true && opts?.isDialogOpen?.() === true;
}

async function handleNotification(
    ws: WebSocket,
    notification: SocketNotification,
    deliveryInstanceId: string,
    deliveryMode: NotificationProtocolMode,
): Promise<void> {
    if (
        socket !== ws ||
        getRpcGeneration() !== connectGeneration ||
        activeInstanceId !== deliveryInstanceId ||
        notificationProtocolMode !== deliveryMode
    ) {
        return;
    }
    // Client-side session filtering uses the session active at delivery time.
    // Global notifications bypass session filtering.
    const active = opts?.getSessionId() ?? null;
    if (notification.sessionId !== undefined && notification.sessionId !== active) {
        declined = true;
        return;
    }

    if (deliveryMode === "legacy") markLegacyUnconsumed(notification);
    if (handledNotificationIds.has(notificationDedupKey(notification.id, deliveryInstanceId))) {
        if (deliveryMode === "legacy") markLegacyConsumed(notification);
        sendAck(ws, notification, deliveryMode);
        return;
    }

    if (cannotShow(notification)) {
        declined = true;
        return;
    }

    const startedAt = stops;
    let consumed = false;
    try {
        notification.instanceId = deliveryInstanceId;
        consumed = await Promise.resolve(opts?.onNotification(notification) ?? false);
    } catch {
        consumed = false;
    }
    // What was shown stays shown when the socket went down meanwhile: its replacement gets the frame
    // again and acknowledges it without a second look.
    if (consumed && stops === startedAt && activeInstanceId === deliveryInstanceId) {
        rememberHandledId(notification.id, deliveryInstanceId);
    }
    // A dispose, reconnect, or epoch correction while a handler awaits invalidates the notification delivery.
    if (
        socket !== ws ||
        getRpcGeneration() !== connectGeneration ||
        activeInstanceId !== deliveryInstanceId ||
        notificationProtocolMode !== deliveryMode
    ) {
        return;
    }
    if (!consumed && cannotShow(notification)) declined = true;
    if (consumed) {
        if (deliveryMode === "legacy") {
            markLegacyConsumed(notification);
        } else {
            advanceCursor(notificationCursorKey(notification), notification.id);
        }
        sendAck(ws, notification, deliveryMode);
    }
}

function cursorKeyForSession(sessionId: string | null | undefined): string {
    const scope = sessionId ? `${SESSION_CURSOR_PREFIX}${sessionId}` : GLOBAL_CURSOR_KEY;
    return `${activeInstanceId ?? LEGACY_INSTANCE_ID}:${scope}`;
}

function notificationCursorKey(notification: SocketNotification): string {
    return cursorKeyForSession(notification.sessionId);
}

function cursorForKey(key: string): number {
    return lastHandledIdByCursor.get(key) ?? 0;
}

function advanceCursor(key: string, id: number): void {
    if (id > cursorForKey(key)) lastHandledIdByCursor.set(key, id);
}

function idsForCursor(map: Map<string, Set<number>>, key: string): Set<number> {
    let ids = map.get(key);
    if (!ids) {
        ids = new Set<number>();
        map.set(key, ids);
    }
    return ids;
}

function markLegacyUnconsumed(notification: SocketNotification): void {
    const key = notificationCursorKey(notification);
    if (idsForCursor(legacyConsumedIdsByCursor, key).has(notification.id)) return;
    idsForCursor(legacyUnconsumedIdsByCursor, key).add(notification.id);
}

function markLegacyConsumed(notification: SocketNotification): void {
    const key = notificationCursorKey(notification);
    idsForCursor(legacyUnconsumedIdsByCursor, key).delete(notification.id);
    const consumedIds = idsForCursor(legacyConsumedIdsByCursor, key);
    consumedIds.add(notification.id);

    let safeCursor = Math.max(cursorForKey(key), ...consumedIds);
    const unconsumedIds = legacyUnconsumedIdsByCursor.get(key);
    if (unconsumedIds && unconsumedIds.size > 0) {
        safeCursor = Math.min(safeCursor, Math.min(...unconsumedIds) - 1);
    }
    advanceCursor(key, safeCursor);
    for (const id of consumedIds) {
        if (id <= cursorForKey(key)) consumedIds.delete(id);
    }
}

function notificationDedupKey(
    id: number,
    instanceId = activeInstanceId ?? LEGACY_INSTANCE_ID,
): string {
    return `${instanceId}:${id}`;
}

function rememberHandledId(id: number, instanceId: string): void {
    const key = notificationDedupKey(id, instanceId);
    if (handledNotificationIds.has(key)) return;
    handledNotificationIds.add(key);
    handledNotificationIdOrder.push(key);
    while (handledNotificationIdOrder.length > MAX_DEDUPED_NOTIFICATION_IDS) {
        const evicted = handledNotificationIdOrder.shift();
        if (evicted !== undefined) handledNotificationIds.delete(evicted);
    }
}

function switchNotificationEpoch(instanceId: string): void {
    if (activeInstanceId === instanceId) return;
    activeInstanceId = instanceId;
    lastHandledIdByCursor.clear();
    handledNotificationIds.clear();
    handledNotificationIdOrder.length = 0;
    legacyUnconsumedIdsByCursor.clear();
    legacyConsumedIdsByCursor.clear();
}

function sendAck(
    ws: WebSocket,
    notification: SocketNotification,
    mode: NotificationProtocolMode,
): void {
    try {
        if (mode === "legacy") {
            const cursor = cursorForKey(notificationCursorKey(notification));
            ws.send(
                JSON.stringify({
                    type: "ack",
                    cursor,
                    ...(notification.sessionId
                        ? { sessionId: notification.sessionId }
                        : { ackScope: "global" }),
                }),
            );
            return;
        }
        // Exact IDs preserve an earlier notification when its handler fails after a later notification is acknowledged.
        ws.send(JSON.stringify({ type: "ack", ids: [notification.id] }));
    } catch {
        // After reconnection, the client deduplicates and acknowledges each redelivered unacknowledged row.
    }
}

export function _resetNotificationSocketStateForTesting(): void {
    stopNotificationSocket();
    notificationHandlingChain = Promise.resolve();
}

/**
 * When `getRpcGeneration()` changes, closing the stale socket runs its down handler, which reconnects using the current RPC client.
 */
function watchSession(): void {
    if (closed || !socket) return;
    if (getRpcGeneration() !== connectGeneration) {
        try {
            socket.close();
        } catch {
            // best-effort
        }
        return;
    }
    if (socket.readyState !== WebSocket.OPEN) return;
    const current = opts?.getSessionId() ?? null;
    const again = declined && opts?.isDialogOpen?.() !== true;
    if (current === helloedSession && !again) return;
    sendHello(socket, activeToken);
}
