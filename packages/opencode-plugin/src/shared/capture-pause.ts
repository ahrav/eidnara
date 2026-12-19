/**
 * The pause registry lives on `globalThis` under a `Symbol.for` key, so module instances that
 * share `globalThis` read the same per-session pause state.
 */

interface SessionPause {
    paused: boolean;
    /** Epoch milliseconds of the latest resume, set once the session first resumes. */
    resumedAtMs?: number;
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
    "Pause or resume memory capture for this session: /eidnara-capture pause | resume";

export type CapturePauseAction = "pause" | "resume" | "show";

export interface CapturePauseNotice {
    text: string;
    level: "info" | "warning";
}

const USAGE = `Usage: \`/${CAPTURE_PAUSE_COMMAND} pause\` or \`/${CAPTURE_PAUSE_COMMAND} resume\`.`;

export const CAPTURE_PAUSED_STATUS_LINE = `Memory capture is paused for this session; \`/${CAPTURE_PAUSE_COMMAND} resume\` turns it back on.`;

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
 * The earliest write time a checkpoint of `sessionId` offers: the later of `ageLimitMs` and one
 * millisecond past the session's latest resume, so a message written in the resume's millisecond
 * stays out.
 */
export function captureNotBefore(sessionId: string, ageLimitMs: number): number {
    const resumedAtMs = registry().get(sessionId)?.resumedAtMs;
    return resumedAtMs === undefined ? ageLimitMs : Math.max(ageLimitMs, resumedAtMs + 1);
}

/**
 * True while `sessionId` is paused, and after a resume while any of the window's `length`
 * messages was written at or before the resume. A message whose write time is unknown counts as
 * written before the resume.
 */
export function capturePausedForWindow(
    sessionId: string,
    length: number,
    writtenAtMs: (index: number) => number | undefined,
): boolean {
    const pause = registry().get(sessionId);
    if (!pause) return false;
    if (pause.paused || pause.resumedAtMs === undefined) return true;
    for (let index = 0; index < length; index += 1) {
        const at = writtenAtMs(index);
        if (at === undefined || at <= pause.resumedAtMs) return true;
    }
    return false;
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
        pauses.set(sessionId, { ...pause, paused: true });
        return {
            text: `Memory capture is paused for this session until \`/${CAPTURE_PAUSE_COMMAND} resume\` or the session ends. Messages written while it is paused stay out of memory. Messages the session offered before the pause stay queued and are extracted as before.`,
            level: "warning",
        };
    }
    if (action === "resume") {
        if (!pause?.paused) {
            return { text: "Memory capture is already on for this session.", level: "info" };
        }
        pauses.set(sessionId, { paused: false, resumedAtMs: now });
        return {
            text: "Memory capture is on again for this session. Messages written while it was paused stay out of memory.",
            level: "info",
        };
    }
    return pause?.paused
        ? { text: `${CAPTURE_PAUSED_STATUS_LINE} ${USAGE}`, level: "warning" }
        : { text: `Memory capture is on for this session. ${USAGE}`, level: "info" };
}

export const CAPTURE_PAUSE_USAGE_NOTICE: CapturePauseNotice = { text: USAGE, level: "warning" };

export function forgetCapturePause(sessionId: string): void {
    registry().delete(sessionId);
}

export function resetCapturePausesForTest(): void {
    registry().clear();
}
