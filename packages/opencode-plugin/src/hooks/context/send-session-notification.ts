import type { PluginContext } from "../../plugin/types";
import { getErrorMessage } from "../../shared/error-message";
import { KERNEL_NOTICES, type KernelStoreRefusal } from "../../shared/host-lifecycle/start-notice";
import { log, sessionLog } from "../../shared/logger";
import { resolvedSdkError } from "../../shared/model-suggestion-retry";
import { holdScreen, inTurn, type Turn } from "../../shared/notice-turn";
import {
    broadcastLiveNotification,
    isTuiConnected,
    pushNotification,
} from "../../shared/rpc-notifications";
import type { SafeTargetOptions } from "../../shared/safe-notification-target";
import { HOST_SDK_READ_TIMEOUT_MS, TimeoutError, withTimeout } from "../../shared/with-timeout";
import { isMidTurn } from "./read-session-db";

export interface NotificationParams {
    agent?: string;
    variant?: string;
    providerId?: string;
    modelId?: string;
}

export type NotificationDeliveryDisposition = "sent" | "queued" | "skipped" | "failed" | "unknown";

/** A `noReply` prompt only persists a row, so a delivery still pending after this long is aborted and reported with an unknown outcome. */
const NOTIFICATION_SEND_TIMEOUT_MS = 10_000;
let notificationSendTimeoutMs = NOTIFICATION_SEND_TIMEOUT_MS;
let safeTargetOptions: SafeTargetOptions | undefined;

/**
 * Because notifications are status lines rather than user input, the queue keeps only the newest entries.
 * The per-session limit prevents an active turn from accumulating more than 16 queued notifications.
 * The limit caps an idle-boundary backlog at 16 user rows.
 */
export const MAX_QUEUED_IGNORED_NOTIFICATIONS = 16;

/** A queued notification is dropped after this many idle flushes that could not deliver it. */
export const MAX_QUEUED_NOTIFICATION_DELIVERY_ATTEMPTS = 3;

interface IgnoredNotification {
    client: unknown;
    sessionId: string;
    text: string;
    params: NotificationParams;
    forcePersist: boolean;
    /** Idle flushes that ended in a bounded delivery failure for this entry. */
    attempts: number;
    countQueuedAttempt: boolean;
    /** `dropped` lets `dropQueuedIgnoredMessages` cancel an entry an idle flush already holds. */
    dropped?: boolean;
}

const queuedIgnoredNotifications = new Map<string, IgnoredNotification[]>();
const flushingIgnoredNotifications = new Map<string, IgnoredNotification[]>();
let midTurnDetector = (sessionId: string): boolean => isMidTurn(undefined, sessionId);

function storeQueuedNotifications(sessionId: string, queued: IgnoredNotification[]): void {
    if (queued.length > MAX_QUEUED_IGNORED_NOTIFICATIONS) {
        queued.splice(0, queued.length - MAX_QUEUED_IGNORED_NOTIFICATIONS);
        sessionLog(
            sessionId,
            `ignored notification queue full; dropped oldest entries (kept newest ${MAX_QUEUED_IGNORED_NOTIFICATIONS})`,
        );
    }
    queuedIgnoredNotifications.set(sessionId, queued);
}

function queueIgnoredNotification(notification: IgnoredNotification): void {
    const queued = queuedIgnoredNotifications.get(notification.sessionId) ?? [];
    queued.push(notification);
    storeQueuedNotifications(notification.sessionId, queued);
}

/** Restore the interrupted flush batch ahead of later arrivals to preserve chronological delivery order. */
function requeueFlushBatch(sessionId: string, batch: IgnoredNotification[]): void {
    const arrived = queuedIgnoredNotifications.get(sessionId) ?? [];
    storeQueuedNotifications(sessionId, [...batch, ...arrived]);
}

export const TUI_TOAST_MAX_CHARS = 200;
/** A toast does not scroll, and the server does not know how tall a terminal is. */
const TUI_TOAST_MAX_LINES = 5;

export interface TuiToast {
    title: string;
    message: string;
    variant: "info" | "warning" | "error" | "success";
    /** Milliseconds. Left out, Eidnara's TUI applies the configured `toast_duration_ms`, and `showHostToast` gets OpenCode's own default. */
    duration?: number;
}

/**
 * Shows `toast` through OpenCode's own API, which also reaches the TUI of a directory that has no
 * Eidnara RPC server. Answers `false` when the host refused it, and never rejects. A call that
 * takes too long can still show its toast, so it counts as taken. With a `turn` it comes once and waits for it, and one
 * that is a function is made then.
 */
export async function showHostToast(
    client: PluginContext["client"],
    toast: TuiToast | (() => TuiToast),
    turn?: Turn,
): Promise<boolean> {
    if (turn !== undefined) return inTurn(client, turn, () => showHostToast(client, toast));
    const body = typeof toast === "function" ? toast() : toast;
    try {
        // `.then` turns a synchronous throw from a disposed client into a rejection.
        const answer = await withTimeout(
            Promise.resolve().then(() => client.tui.showToast({ body })),
            HOST_SDK_READ_TIMEOUT_MS,
            "host toast timed out",
        );
        return resolvedSdkError(answer) === undefined && holdScreen(body.duration);
    } catch (error) {
        return error instanceof TimeoutError && holdScreen(body.duration);
    }
}

/** Tells the user that this session has no project memory, where that `holds` at its turn. The text is long, so it stays
 * four times OpenCode's default. */
export function showKernelRefusal(
    client: PluginContext["client"],
    refusal: KernelStoreRefusal,
    holds: () => boolean,
): Promise<boolean> {
    const message = KERNEL_NOTICES[refusal];
    log.error(`[eidnara] ${message}`);
    const toast: TuiToast = {
        title: "Eidnara memory",
        message,
        variant: "warning",
        duration: 20_000,
    };
    return showHostToast(client, toast, { isAhead: true, holds });
}

/** With no `sessionId` the toast reaches only the TUIs connected at the call, through `broadcastLiveNotification`. */
export function showTuiToast(toast: TuiToast, sessionId?: string): boolean {
    if (!isTuiConnected(sessionId)) return false;
    const payload = { ...toast };
    if (sessionId === undefined) return broadcastLiveNotification("toast", payload);
    pushNotification("toast", payload, sessionId);
    return true;
}

/** `text` as a toast, or `undefined` for one with more characters or lines than go into a toast. */
export function wholeToast(text: string): TuiToast | undefined {
    if (text.length > TUI_TOAST_MAX_CHARS) return undefined;
    if (text.split("\n").length > TUI_TOAST_MAX_LINES) return undefined;
    return { title: extractToastTitle(text), message: text, variant: inferToastVariant(text) };
}

async function trySendTuiToast(
    sessionId: string,
    text: string,
    forcePersist: boolean,
): Promise<boolean> {
    if (forcePersist) return false;
    try {
        return showTuiToast(
            {
                title: extractToastTitle(text),
                message:
                    text.length > TUI_TOAST_MAX_CHARS
                        ? `${text.slice(0, TUI_TOAST_MAX_CHARS)}…`
                        : text,
                variant: inferToastVariant(text),
            },
            sessionId,
        );
    } catch {
        // An RPC enqueue failure falls through to the persisted ignored-message path.
        sessionLog(sessionId, "TUI RPC toast enqueue failed, falling back to ignored message");
        return false;
    }
}

/** Production reads the OpenCode DB signal; tests replace it through __ignoredNotificationTest. */
export const __ignoredNotificationTest = {
    pendingTexts(sessionId: string): string[] {
        return (queuedIgnoredNotifications.get(sessionId) ?? []).map((item) => item.text);
    },
    reset(): void {
        queuedIgnoredNotifications.clear();
        flushingIgnoredNotifications.clear();
        midTurnDetector = (sessionId: string): boolean => isMidTurn(undefined, sessionId);
        notificationSendTimeoutMs = NOTIFICATION_SEND_TIMEOUT_MS;
        safeTargetOptions = undefined;
    },
    setMidTurnDetector(detector: (sessionId: string) => boolean): void {
        midTurnDetector = detector;
    },
    setSendTimeoutMs(timeoutMs: number): void {
        notificationSendTimeoutMs = timeoutMs;
    },
    setSafeTargetOptions(options: SafeTargetOptions): void {
        safeTargetOptions = options;
    },
};

interface NotificationClient {
    session?: {
        prompt?: (opts: unknown) => unknown | Promise<unknown>;
        promptAsync?: (opts: unknown) => Promise<unknown>;
    };
}

function hasNotificationSessionClient(client: unknown): client is NotificationClient {
    if (client === null || typeof client !== "object") return false;
    const candidate = client as Record<string, unknown>;
    if (candidate.session === undefined) return true;
    if (candidate.session === null || typeof candidate.session !== "object") return false;
    const session = candidate.session as Record<string, unknown>;
    return (
        (session.prompt === undefined || typeof session.prompt === "function") &&
        (session.promptAsync === undefined || typeof session.promptAsync === "function")
    );
}

/**
 */
function inferToastVariant(text: string): "success" | "error" | "warning" | "info" {
    const lower = text.toLowerCase();
    if (lower.includes("error") || lower.includes("failed") || lower.includes("alert"))
        return "error";
    if (lower.includes("warning") || lower.includes("⚠")) return "warning";
    if (
        lower.includes("complete") ||
        lower.includes("success") ||
        lower.includes("✓") ||
        lower.includes("finished")
    )
        return "success";
    return "info";
}

/**
 */
function extractToastTitle(text: string): string {
    const headingMatch = text.match(/^#+\s+(.+)/m);
    if (headingMatch) return headingMatch[1].trim();
    const firstLine = text.split("\n")[0].trim();
    if (firstLine.length <= 80) return firstLine;
    return "Eidnara";
}

/** A `"queued"` result leaves the queue untouched; the caller chooses the entry's position. */
async function deliverIgnoredMessage(
    notification: IgnoredNotification,
): Promise<NotificationDeliveryDisposition> {
    const { client, sessionId, text, params, forcePersist } = notification;
    notification.countQueuedAttempt = false;

    // TUI notifications are already out-of-band and do not create a user row.
    if (await trySendTuiToast(sessionId, text, forcePersist)) return "sent";

    // `MessageV2.latest` treats an ignored-only user row as the latest user turn.
    // Do not create an ignored-only user row while a run is active.
    if (midTurnDetector(sessionId)) return "queued";

    // Persistence requires a real session title.
    // Ignored messages are hidden from the LLM but are not `synthetic`, so OpenCode counts them as real user messages for title generation.
    // A notification persisted before title generation permanently suppresses that session's title generation.
    const { waitForSafeNotificationTarget } = await import("../../shared/safe-notification-target");
    const target = await waitForSafeNotificationTarget(
        client,
        sessionId,
        forcePersist
            ? { attempts: 1, delayMs: 0, readTimeoutMs: safeTargetOptions?.readTimeoutMs }
            : safeTargetOptions,
    );
    if (target === "skip") {
        if (forcePersist) return "queued";
        sessionLog(sessionId, "notification skipped (session not titled yet)");
        return "skipped";
    }

    // The second active-run check prevents runs that begin during title or prompt-context lookup from receiving a user row.
    // The second check runs after title and prompt-context lookup to close their race window.
    // The second check prevents a newly active run from receiving a user row.
    if (midTurnDetector(sessionId)) return "queued";

    if (!hasNotificationSessionClient(client)) {
        sessionLog(sessionId, "session prompt API unavailable for notification");
        return "failed";
    }
    const c = client;

    // Pin the prompt context (agent + model + variant) to the session's most
    // recent real turn. WHY: even though this is `noReply: true` (no assistant
    // turn fires now), OpenCode's createUserMessage RECORDS prompt context on
    // the appended user message, and THAT becomes the session's active
    // model/agent for the NEXT real turn. Passing nothing makes OpenCode record
    // the DEFAULT agent/model — which then switches the model on the user's
    // next turn and busts the provider prefix cache the prior turn warmed.
    // Mirrors AFT's notifications.ts.
    //
    // Caller-supplied params win; otherwise resolve them from the last assistant message.
    // The code pins only values resolved from real messages; it never pins synthesized defaults.
    // A successful empty result preserves fresh sessions' defaults. A failed read defers delivery
    // because appending without context can change an existing session's active model.
    let agent = params.agent || undefined;
    let variant = params.variant || undefined;
    let model =
        params.providerId && params.modelId
            ? { providerID: params.providerId, modelID: params.modelId }
            : undefined;
    if (!agent || !model || !variant) {
        try {
            const { resolvePromptContext } = await import("../../shared/prompt-context");
            const resolved = await resolvePromptContext(client, sessionId);
            if (resolved) {
                agent = agent ?? resolved.agent;
                // A variant belongs to one model, so it carries over only when the model does too.
                const sameModel =
                    model === undefined ||
                    (resolved.model !== undefined &&
                        model.providerID === resolved.model.providerID &&
                        model.modelID === resolved.model.modelID);
                model = model ?? resolved.model;
                if (sameModel) variant = variant ?? resolved.variant;
            }
        } catch (error: unknown) {
            notification.countQueuedAttempt = true;
            sessionLog(
                sessionId,
                "prompt context unavailable; queued notification:",
                getErrorMessage(error),
            );
            return "queued";
        }
    }

    // Check for an active run immediately before the SDK call to prevent a concurrent run from receiving a user row.
    if (midTurnDetector(sessionId)) return "queued";
    if (notification.dropped) return "skipped";

    const controller = new AbortController();
    const input = {
        path: { id: sessionId },
        signal: controller.signal,
        body: {
            // noReply prevents this status line from starting a new model loop.
            // noReply does not make appending during an active loop safe; the caller must prevent it.
            // The caller defers while mid-turn; that check is the separate safety gate.
            noReply: true,
            agent,
            model,
            variant,
            parts: [
                {
                    type: "text",
                    text,
                    ignored: true,
                },
            ],
        },
    };

    try {
        if (typeof c.session?.prompt === "function") {
            await withTimeout(
                Promise.resolve(c.session.prompt(input)),
                notificationSendTimeoutMs,
                "notification delivery timed out",
            );
            return "sent";
        }
        if (typeof c.session?.promptAsync === "function") {
            await withTimeout(
                c.session.promptAsync(input),
                notificationSendTimeoutMs,
                "notification delivery timed out",
            );
            return "sent";
        }
        sessionLog(sessionId, "session prompt API unavailable for notification");
        return "failed";
    } catch (error: unknown) {
        if (error instanceof TimeoutError) {
            controller.abort(error);
            sessionLog(sessionId, "notification delivery timed out; outcome unknown");
            return "unknown";
        }
        const msg = getErrorMessage(error);
        sessionLog(sessionId, "failed to send notification:", msg);
        return "failed";
    }
}

export async function sendIgnoredMessage(
    client: unknown,
    sessionId: string,
    text: string,
    params: NotificationParams,
    // forcePersist always persists the notification as an ignored message instead of using the TUI.
    // forcePersist preserves the message in scrollback.
    forcePersist = false,
): Promise<NotificationDeliveryDisposition> {
    const notification: IgnoredNotification = {
        client,
        sessionId,
        text,
        params,
        forcePersist,
        attempts: 0,
        countQueuedAttempt: false,
    };
    const disposition = await deliverIgnoredMessage(notification);
    if (disposition === "queued") queueIgnoredNotification(notification);
    return disposition;
}

/**
 * Flush queued status lines only when the session is idle.
 * midTurnDetector prevents sends while the session is non-idle.
 */
export async function flushIgnoredMessages(sessionId: string): Promise<void> {
    if (flushingIgnoredNotifications.has(sessionId) || midTurnDetector(sessionId)) return;
    const queued = queuedIgnoredNotifications.get(sessionId);
    if (!queued || queued.length === 0) return;

    queuedIgnoredNotifications.delete(sessionId);
    flushingIgnoredNotifications.set(sessionId, queued);
    try {
        let retained: IgnoredNotification[] = [];
        for (const [index, notification] of queued.entries()) {
            const disposition = await deliverIgnoredMessage(notification);
            if (notification.dropped) continue;
            if (disposition === "queued") {
                if (notification.countQueuedAttempt) {
                    notification.attempts += 1;
                    if (notification.attempts >= MAX_QUEUED_NOTIFICATION_DELIVERY_ATTEMPTS) {
                        sessionLog(
                            sessionId,
                            `dropped queued notification after ${notification.attempts} unavailable context reads`,
                        );
                        continue;
                    }
                }
                retained = queued.slice(index);
                break;
            }
            if (disposition === "unknown") {
                sessionLog(sessionId, "dropped queued notification with unknown delivery outcome");
                continue;
            }
            if (disposition === "failed" || disposition === "skipped") {
                notification.attempts += 1;
                if (notification.attempts < MAX_QUEUED_NOTIFICATION_DELIVERY_ATTEMPTS) {
                    retained = queued.slice(index);
                    break;
                }
                sessionLog(
                    sessionId,
                    `dropped queued notification after ${notification.attempts} undelivered flushes (last: ${disposition})`,
                );
            }
        }
        if (retained.length > 0) requeueFlushBatch(sessionId, retained);
    } finally {
        flushingIgnoredNotifications.delete(sessionId);
    }
}

export function clearIgnoredMessages(sessionId: string): void {
    queuedIgnoredNotifications.delete(sessionId);
    flushingIgnoredNotifications.delete(sessionId);
}

export function dropQueuedIgnoredMessages(
    sessionId: string,
    prefixes: readonly string[],
    spared: readonly string[] = [],
): void {
    const isOf = (item: IgnoredNotification, heads: readonly string[]) =>
        heads.some((head) => item.text.startsWith(head));
    const matches = (item: IgnoredNotification) => isOf(item, prefixes) && !isOf(item, spared);
    for (const item of flushingIgnoredNotifications.get(sessionId) ?? []) {
        if (matches(item)) item.dropped = true;
    }
    const queued = queuedIgnoredNotifications.get(sessionId);
    if (!queued) return;
    const kept = queued.filter((item) => !matches(item));
    if (kept.length === 0) queuedIgnoredNotifications.delete(sessionId);
    else queuedIgnoredNotifications.set(sessionId, kept);
}

/**
 * The prompt is in no session: no call was made, or `promptAsync` was answered with a client error, which
 * OpenCode 1.19.6 gives ahead of taking the prompt. Any other failure leaves open whether it was taken.
 */
export class PromptRefusedError extends Error {}

/** Whether the SDK's answer has a status of 400 to 499. Without `throwOnError` it hands the response over. */
function isClientError(result: unknown): boolean {
    const status = (result as { response?: { status?: unknown } } | undefined)?.response?.status;
    return typeof status === "number" && status >= 400 && status < 500;
}

/**
 * Propagates session prompt failures, an HTTP error answer among them, so callers replacing user
 * input can report the loss. An `augmentation` goes in a second text part marked `synthetic`:
 * OpenCode 1.19.6 sends it to the model and hides it in the TUI transcript and in the input undo
 * restores; the plugin's `sourceTextPart` (`shared/memory-capture.ts`) and the daemon's `own_text`
 * (`harness_sources.rs`) leave it out of the user's text. The first part takes `metadata`, by
 * which a reader of the stored message knows what the user typed of it, and when.
 */
export async function sendUserPrompt(
    client: unknown,
    sessionId: string,
    text: string,
    promptContext: NotificationParams = {},
    augmentation?: string,
    metadata?: Record<string, unknown>,
): Promise<void> {
    if (!hasNotificationSessionClient(client)) {
        throw new PromptRefusedError("session prompt API unavailable for user prompt");
    }
    const c = client as NotificationClient;

    const model =
        promptContext.providerId && promptContext.modelId
            ? { providerID: promptContext.providerId, modelID: promptContext.modelId }
            : undefined;
    const input = {
        path: { id: sessionId },
        body: {
            ...(promptContext.agent ? { agent: promptContext.agent } : {}),
            ...(model ? { model } : {}),
            ...(promptContext.variant ? { variant: promptContext.variant } : {}),
            parts: [
                { type: "text", text, ...(metadata ? { metadata } : {}) },
                ...(augmentation ? [{ type: "text", text: augmentation, synthetic: true }] : []),
            ],
        },
    };

    let result: unknown;
    let refused = false;
    if (typeof c.session?.promptAsync === "function") {
        // `promptAsync` only enqueues the turn, so a call still pending after the deadline is a stuck endpoint, not a long turn.
        const controller = new AbortController();
        try {
            result = await withTimeout(
                c.session.promptAsync({ ...input, signal: controller.signal }),
                notificationSendTimeoutMs,
                "user prompt delivery timed out",
            );
        } catch (error: unknown) {
            if (error instanceof TimeoutError) controller.abort(error);
            throw error;
        }
        refused = isClientError(result);
    } else if (typeof c.session?.prompt === "function") {
        // `prompt` returns after the model turn completes; a deadline here would report a slow turn as an undelivered prompt.
        // It stores the message ahead of the turn, so an error answer can come behind a prompt that was taken.
        result = await Promise.resolve(c.session.prompt(input));
    } else {
        throw new PromptRefusedError("session prompt API unavailable for user prompt");
    }
    // Without `throwOnError` the SDK resolves an HTTP error as `{ error }`; a turn's own error sits under `data`.
    const rejected = resolvedSdkError(result);
    if (rejected) {
        const message = `session prompt rejected: ${JSON.stringify(rejected)}`;
        throw refused ? new PromptRefusedError(message) : new Error(message);
    }
}
