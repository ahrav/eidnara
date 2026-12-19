/**
 * The pause registry lives on `globalThis` under a `Symbol.for` key, so module instances that
 * share `globalThis` read the same per-session pause state.
 *
 * A session's first pause creates its entry in the process-local registry. While the entry
 * exists, every transform pass of the session carries `capture_paused: true`: the window, its
 * folded history, and native summaries can hold text written during the pause. A resumed
 * session's checkpoint offers only user messages written after the latest resume.
 */

interface SessionPause {
    paused: boolean;
    /** Epoch milliseconds of the latest resume, set once the session first resumes. */
    resumedAtMs?: number;
    /** Every pause and resume increments `generation`, so a checkpoint detects a pause followed by a resume. */
    generation: number;
    /** OpenCode user message ids that `chat.message` delivered after the latest resume. */
    submittedUserIds: Set<string>;
}

const REGISTRY_KEY = Symbol.for("eidnara.capture-pause");

function registry(): Map<string, SessionPause> {
    const globals = globalThis as Record<symbol, unknown>;
    const existing = globals[REGISTRY_KEY];
    if (existing instanceof Map) return existing as Map<string, SessionPause>;
    const created = new Map<string, SessionPause>();
    globals[REGISTRY_KEY] = created;
    return created;
}

export const CAPTURE_PAUSE_COMMAND = "eidnara-capture";

export const CAPTURE_PAUSE_DESCRIPTION =
    "Pause or resume automatic memory capture for this session: /eidnara-capture pause | resume";

export type CapturePauseAction = "pause" | "resume" | "show";

export interface CapturePauseNotice {
    text: string;
    level: "info" | "warning";
}

const USAGE = `Usage: \`/${CAPTURE_PAUSE_COMMAND} pause\` or \`/${CAPTURE_PAUSE_COMMAND} resume\`.`;

/** At most 74 visible characters, the inner width of the Pi status dialog. */
export const CAPTURE_PAUSED_STATUS_LINE = `Memory capture is paused; \`/${CAPTURE_PAUSE_COMMAND} resume\` turns it back on.`;

/** At most 74 visible characters, the inner width of the Pi status dialog. */
export const CAPTURE_RESUMED_STATUS_LINE =
    "Capture resumed for new user messages only, until the harness exits.";

const LIFETIME =
    "The pause holds in this harness process only: a fork of the session, or the session reopened by a new process, captures again and can capture what was said during the pause.";

const RESUMED_SCOPE =
    "Automatic capture takes only the user messages written from now on, until the harness process ends. The agent's answers, file records, failed-command facts, source capture, and facts from history summaries stay out, since they can repeat what was said during the pause.";

const AGENT_WRITES = "Memories the agent writes with `eidnara_memory` are stored as usual.";

export function parseCapturePauseArgs(raw: string): CapturePauseAction | undefined {
    const word = raw.trim().toLowerCase();
    if (word === "") return "show";
    if (word === "pause" || word === "resume") return word;
    return undefined;
}

export function isCapturePaused(sessionId: string): boolean {
    return registry().get(sessionId)?.paused === true;
}

/**
 * The `capture_paused` value of a transform pass of `sessionId`: true while the session has a
 * registry entry, paused or resumed.
 */
export function transformCapturePaused(sessionId: string): boolean {
    return registry().has(sessionId);
}

export function captureStatusLine(sessionId: string): string | undefined {
    const pause = registry().get(sessionId);
    if (!pause) return undefined;
    return pause.paused ? CAPTURE_PAUSED_STATUS_LINE : CAPTURE_RESUMED_STATUS_LINE;
}

/**
 * The session's `generation`, 0 without a registry entry. A checkpoint records `generation` at
 * admission and stops before its next batch if the session's `generation` differs from the
 * recorded value.
 */
export function captureGeneration(sessionId: string): number {
    return registry().get(sessionId)?.generation ?? 0;
}

export interface CaptureResumeBound {
    /** A message qualifies only if its write time is readable and strictly later than `resumedAtMs`. */
    resumedAtMs: number;
    /** An OpenCode user message qualifies only if `chat.message` delivered its id after the resume. */
    submittedUserIds: ReadonlySet<string>;
}

const EXCLUDES_EVERY_MESSAGE: CaptureResumeBound = {
    resumedAtMs: Number.POSITIVE_INFINITY,
    submittedUserIds: new Set<string>(),
};

/**
 * `undefined` for a session without a registry entry. While the session is paused, the bound
 * excludes every message.
 */
export function captureResumeBound(sessionId: string): CaptureResumeBound | undefined {
    const pause = registry().get(sessionId);
    if (!pause) return undefined;
    if (pause.paused || pause.resumedAtMs === undefined) return EXCLUDES_EVERY_MESSAGE;
    return { resumedAtMs: pause.resumedAtMs, submittedUserIds: pause.submittedUserIds };
}

/**
 * The earliest write time a checkpoint of `sessionId` reads: the later of `ageLimitMs` and one
 * millisecond past the session's latest resume.
 */
export function captureNotBefore(sessionId: string, ageLimitMs: number): number {
    const resumedAtMs = registry().get(sessionId)?.resumedAtMs;
    return resumedAtMs === undefined ? ageLimitMs : Math.max(ageLimitMs, resumedAtMs + 1);
}

/**
 * Records that OpenCode delivered user message `messageId` through `chat.message`. Only a
 * delivery after the latest resume counts. A harness copy of an earlier prompt, such as the
 * overflow replay, carries an id that `chat.message` never delivered.
 */
export function noteSubmittedUserMessage(sessionId: string, messageId: string): void {
    const pause = registry().get(sessionId);
    if (!pause || pause.paused || pause.resumedAtMs === undefined) return;
    pause.submittedUserIds.add(messageId);
}

export function applyCapturePause(
    sessionId: string,
    action: CapturePauseAction,
    now = Date.now(),
): CapturePauseNotice {
    const pauses = registry();
    const pause = pauses.get(sessionId);
    if (action === "pause") {
        if (pause?.paused) {
            return { text: "Memory capture is already paused for this session.", level: "info" };
        }
        pauses.set(sessionId, {
            paused: true,
            resumedAtMs: pause?.resumedAtMs,
            generation: (pause?.generation ?? 0) + 1,
            submittedUserIds: new Set(),
        });
        return {
            text: `Automatic memory capture is paused for this session until \`/${CAPTURE_PAUSE_COMMAND} resume\` or the end of this harness process. Messages written while it is paused stay out of automatic capture. Sources the session queued before the pause stay queued. ${AGENT_WRITES} ${LIFETIME}`,
            level: "warning",
        };
    }
    if (action === "resume") {
        if (!pause?.paused) {
            return pause
                ? { text: `${CAPTURE_RESUMED_STATUS_LINE} ${USAGE}`, level: "info" }
                : { text: "Memory capture is already on for this session.", level: "info" };
        }
        pauses.set(sessionId, {
            paused: false,
            resumedAtMs: now,
            generation: pause.generation + 1,
            submittedUserIds: new Set(),
        });
        return {
            text: `Capture pause lifted for this session. Messages written while it was paused stay out of automatic capture. ${RESUMED_SCOPE} ${LIFETIME}`,
            level: "info",
        };
    }
    if (!pause) return { text: `Memory capture is on for this session. ${USAGE}`, level: "info" };
    return pause.paused
        ? { text: `${CAPTURE_PAUSED_STATUS_LINE} ${USAGE}`, level: "warning" }
        : { text: `${CAPTURE_RESUMED_STATUS_LINE} ${USAGE}`, level: "info" };
}

export const CAPTURE_PAUSE_USAGE_NOTICE: CapturePauseNotice = { text: USAGE, level: "warning" };

export function forgetCapturePause(sessionId: string): void {
    registry().delete(sessionId);
}

export function resetCapturePausesForTest(): void {
    registry().clear();
}
