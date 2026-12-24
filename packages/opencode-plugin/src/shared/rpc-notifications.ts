/**
 * The server keeps notifications in memory for TUI push.
 *
 * The server plugin cannot use `process.env.OPENCODE_CLIENT` to detect TUI
 * The server runs in a separate process from the TUI client.
 */

import type { RpcNotificationMessage } from "./rpc-types";

export type RpcNotification = RpcNotificationMessage;

let queue: RpcNotification[] = [];
let nextNotificationId = 1;

/** `GLOBAL_SCOPE` identifies session-less clients when recording global acknowledgements. */
const GLOBAL_SCOPE = "\0global";

/**
 * Global notifications belong to every scope, so one client's acknowledgement cannot remove them.
 * Acknowledging a global notification does not remove it from `queue`.
 */
const globalAcknowledgements = new Map<number, Set<string>>();

function scopeKey(sessionId: string | undefined): string {
    return sessionId ?? GLOBAL_SCOPE;
}

function isGlobal(notification: RpcNotification): boolean {
    return notification.sessionId === undefined;
}

function acknowledgedBy(notification: RpcNotification, sessionId: string | undefined): boolean {
    return globalAcknowledgements.get(notification.id)?.has(scopeKey(sessionId)) ?? false;
}

function acknowledgeGlobal(notification: RpcNotification, sessionId: string | undefined): void {
    let scopes = globalAcknowledgements.get(notification.id);
    if (scopes === undefined) {
        scopes = new Set<string>();
        globalAcknowledgements.set(notification.id, scopes);
    }
    scopes.add(scopeKey(sessionId));
}

/** Removes matching notifications and their acknowledgement records together. */
function removeFromQueue(shouldRemove: (notification: RpcNotification) => boolean): void {
    queue = queue.filter((notification) => {
        if (!shouldRemove(notification)) return true;
        globalAcknowledgements.delete(notification.id);
        return false;
    });
}

function applyCursors(
    sessionId: string | undefined,
    sessionCursor: number,
    globalCursor: number,
): void {
    for (const notification of queue) {
        if (isGlobal(notification) && notification.id <= globalCursor) {
            acknowledgeGlobal(notification, sessionId);
        }
    }
    removeFromQueue(
        (notification) =>
            !isGlobal(notification) &&
            notification.id <= sessionCursor &&
            (sessionId === undefined || notification.sessionId === sessionId),
    );
}

/**
 * Each authenticated TUI WebSocket registers one `NotificationSink`.
 * The server registers a sink when a TUI socket authenticates and removes the sink when the socket closes.
 * The server owns the WebSocket, so `send` is sink-agnostic.
 * `send` accepts no WebSocket type, so this module has no Bun/WS dependency.
 */
export interface NotificationSink {
    /** `sessionId` records the TUI's active session when the TUI connects. */
    sessionId?: string;
    /** Protocol 2 and later clients use strict session scoping; absent or below 2 means legacy behavior. */
    protocol?: number;
    /** `false` says that the frame was dropped. */
    send: (notification: RpcNotification) => unknown;
}

// Protocol 2 sinks with `sessionId` receive scoped notifications only for that `sessionId`.
const sinks = new Set<NotificationSink>();

/** The visibility scope of one socket: which sessions' notifications it can receive. */
export type NotificationScope = Pick<NotificationSink, "sessionId" | "protocol">;

/** Call the returned function when the socket closes. */
export function registerNotificationSink(sink: NotificationSink): () => void {
    sinks.add(sink);
    return () => {
        sinks.delete(sink);
    };
}

/** Strict scoping is the default for any protocol from 2 on, so an unknown newer protocol cannot receive other sessions' notifications. */
export function isLegacySink(sink: NotificationScope): boolean {
    return sink.protocol === undefined || sink.protocol < 2;
}

/** A session-bound scope sees only its session; a session-less scope sees every session only when it is legacy. */
export function scopeSeesSession(scope: NotificationScope, sessionId: string): boolean {
    if (scope.sessionId !== undefined) return scope.sessionId === sessionId;
    return isLegacySink(scope);
}

function notificationMatchesSink(notification: RpcNotification, sink: NotificationScope): boolean {
    if (notification.sessionId === undefined) return true;
    return scopeSeesSession(sink, notification.sessionId);
}

/** `fanOut` catches each `send` exception and continues to the remaining matching sinks. */
function fanOut(notification: RpcNotification): void {
    for (const sink of sinks) {
        if (!notificationMatchesSink(notification, sink)) continue;
        try {
            sink.send(notification);
        } catch {
            // A queued notification stays queued for backlog delivery after a failed send.
        }
    }
}

/** Live and queued notifications share the `nextNotificationId` counter. */
export function liveNotification(type: string, payload: Record<string, unknown>): RpcNotification {
    return { id: nextNotificationId++, type, payload };
}

/**
 * `broadcastLiveNotification` attempts live-only delivery of one session-less notification to
 * every registered sink. A true result means at least one sink was registered, even if every
 * `send` threw.
 */
export function broadcastLiveNotification(type: string, payload: Record<string, unknown>): boolean {
    if (sinks.size === 0) return false;
    fanOut(liveNotification(type, payload));
    return true;
}

/** An answer that no TUI has taken yet, and the timer that gives it up. */
interface WaitingAnswer {
    notification: RpcNotification;
    timer: ReturnType<typeof setTimeout>;
}

let waitingAnswers: WaitingAnswer[] = [];

/** A TUI looks once a second which session it shows; the rest is for its hello to arrive. */
const ANSWER_WAIT_MS = 1_500;
let answerWaitMs = ANSWER_WAIT_MS;

/** Takes the answers that wait and match out of the list, so none of their timers fires. */
function takeWaitingAnswers(matches: (answer: WaitingAnswer) => boolean): void {
    for (const answer of waitingAnswers) if (matches(answer)) clearTimeout(answer.timer);
    waitingAnswers = waitingAnswers.filter((answer) => !matches(answer));
}

/**
 * Sends the text that answers a command of `sessionId` to every TUI that names the session, for its
 * dialog. An answer can quote stored memory, so a legacy TUI that names no session does not get it. It
 * is not queued, since the request that ran the command carries it too. True when a socket took it.
 *
 * The first command of a new session comes ahead of the hello that names the session. So where a TUI is
 * connected, the answer waits a moment for one, and `onUnshown` runs once that has passed; where none is,
 * it runs at once. The deletion of the session ends the wait, and neither follows.
 */
export function showAnswerDialog(
    answer: { title: string; message: string },
    sessionId: string,
    onUnshown: () => void = () => undefined,
): boolean {
    const payload = { action: "show-result-dialog", ...answer };
    const notification = { ...liveNotification("action", payload), sessionId };
    let taken = false;
    for (const sink of sinks) {
        if (sink.sessionId !== sessionId) continue;
        try {
            if (sink.send(notification) !== false) taken = true;
        } catch {
            // Another TUI on the session can still show it.
        }
    }
    if (taken) return true;
    if (![...sinks].some((sink) => !isLegacySink(sink))) {
        onUnshown();
        return false;
    }
    const timer = setTimeout(() => {
        waitingAnswers = waitingAnswers.filter((waiting) => waiting.timer !== timer);
        onUnshown();
    }, answerWaitMs);
    waitingAnswers.push({ notification, timer });
    return false;
}

/** Gives a TUI that has just named `sessionId` what waits for it, until `send` says that a frame was dropped. */
export function offerWaitingAnswers(
    sessionId: string,
    send: (notification: RpcNotification) => boolean,
): void {
    for (const answer of waitingAnswers) {
        if (answer.notification.sessionId !== sessionId) continue;
        if (!send(answer.notification)) return;
        takeWaitingAnswers((waiting) => waiting === answer);
    }
}

export function dropWaitingAnswers(sessionId: string): void {
    takeWaitingAnswers(({ notification }) => notification.sessionId === sessionId);
}

/** Shortens the wait of an answer until the next reset of this module's state. */
export function __setAnswerWaitForTests(ms: number): void {
    answerWaitMs = ms;
}

/** A pushed notification stays queued after a failed live send. */
export function pushNotification(
    type: string,
    payload: Record<string, unknown>,
    sessionId?: string,
): void {
    const notification: RpcNotification = { id: nextNotificationId++, type, payload, sessionId };
    queue.push(notification);
    fanOut(notification);
    // `queue` reserves one notification for each of up to 25 recent scopes during capacity eviction.
    if (queue.length > 100) {
        const reservedIds = new Set<number>();
        const reservedScopes = new Set<string>();
        for (let i = queue.length - 1; i >= 0 && reservedScopes.size < 25; i -= 1) {
            const candidate = queue[i];
            const scope = candidate.sessionId ?? "\0global";
            if (reservedScopes.has(scope)) continue;
            reservedScopes.add(scope);
            reservedIds.add(candidate.id);
        }
        const evictionIndex = queue.findIndex((candidate) => !reservedIds.has(candidate.id));
        const [evicted] = queue.splice(evictionIndex >= 0 ? evictionIndex : 0, 1);
        if (evicted !== undefined) globalAcknowledgements.delete(evicted.id);
    }
}

/**
 * Global notifications remain queued for scopes that have not acknowledged them.
 * Without `scope`, every listed session notification is removed.
 */
export function acknowledgeNotifications(ids: readonly number[], scope?: NotificationScope): void {
    // `ids` arrives from an RPC payload, so a non-array is a malformed request rather than a crash.
    if (!Array.isArray(ids)) return;
    const acknowledged = new Set(ids.filter((id) => Number.isSafeInteger(id) && id > 0));
    if (acknowledged.size === 0) return;
    for (const notification of queue) {
        if (isGlobal(notification) && acknowledged.has(notification.id)) {
            acknowledgeGlobal(notification, scope?.sessionId);
        }
    }
    // Acknowledging specific IDs prevents an out-of-order handler from removing an earlier notification.
    removeFromQueue(
        (notification) =>
            !isGlobal(notification) &&
            acknowledged.has(notification.id) &&
            (scope === undefined || notificationMatchesSink(notification, scope)),
    );
}

/** `__resetNotificationStateForTests` simulates a fresh server module by clearing process-local notification state. */
export function __resetNotificationStateForTests(): void {
    takeWaitingAnswers(() => true);
    answerWaitMs = ANSWER_WAIT_MS;
    queue = [];
    nextNotificationId = 1;
    sinks.clear();
    globalAcknowledgements.clear();
}

export interface DrainNotificationsOptions {
    /**
     * `globalLastReceivedId` tracks global notifications independently from the session cursor.
     */
    globalLastReceivedId?: number;
    /* */
    sessionOnly?: boolean;
    /* */
    globalOnly?: boolean;
}

function cursor(value: number | undefined): number {
    return typeof value === "number" && Number.isFinite(value) && value > 0 ? value : 0;
}

/** `drainNotifications` prunes only the scopes acknowledged by the client's cursors.
 *
 * When `globalLastReceivedId` is set with a `sessionId`, session-scoped and global notifications use separate cursors.
 * A session cursor removes that session's notifications; a global cursor records acknowledgement per client, preserving global notifications for other sessions.
 *
 * Returned notifications remain queued until acknowledgement, so reconnecting clients can receive them again.
 * */
export function drainNotifications(
    lastReceivedId = 0,
    sessionId?: string,
    options: DrainNotificationsOptions = {},
): RpcNotification[] {
    const sessionCursor = cursor(lastReceivedId);
    const visibleGlobal = (notification: RpcNotification, globalCursor: number): boolean =>
        isGlobal(notification) &&
        notification.id > globalCursor &&
        !acknowledgedBy(notification, sessionId);
    const visibleOwn = (notification: RpcNotification): boolean =>
        !isGlobal(notification) &&
        notification.id > sessionCursor &&
        (sessionId === undefined || notification.sessionId === sessionId);

    if (options.globalOnly) {
        // A client that tracks global items separately sends `globalLastReceivedId`; a single-cursor client sends `lastReceivedId`.
        const globalCursor = cursor(options.globalLastReceivedId ?? lastReceivedId);
        applyCursors(sessionId, 0, globalCursor);
        return queue.filter((notification) => visibleGlobal(notification, globalCursor));
    }

    if (options.sessionOnly) {
        if (sessionId === undefined) return [];
        applyCursors(sessionId, sessionCursor, 0);
        return queue.filter(visibleOwn);
    }

    if (sessionId !== undefined && options.globalLastReceivedId !== undefined) {
        const globalCursor = cursor(options.globalLastReceivedId);
        applyCursors(sessionId, sessionCursor, globalCursor);
        return queue.filter(
            (notification) => visibleGlobal(notification, globalCursor) || visibleOwn(notification),
        );
    }

    applyCursors(sessionId, sessionCursor, sessionCursor);
    return queue.filter(
        (notification) => visibleGlobal(notification, sessionCursor) || visibleOwn(notification),
    );
}

/** A TUI is connected only when a live notification sink is registered.
 * A TUI connection requires a registered notification sink; draining notifications does not establish one.
 *
 * `sessionId` scopes the connection check to that session.
 * A session-less legacy sink counts as connected for every session.
 * */
export function isTuiConnected(sessionId?: string): boolean {
    if (sinks.size === 0) return false;
    if (sessionId === undefined) return true;
    for (const sink of sinks) {
        if (sink.sessionId === sessionId) return true;
        if (sink.sessionId === undefined && isLegacySink(sink)) return true;
    }
    return false;
}
