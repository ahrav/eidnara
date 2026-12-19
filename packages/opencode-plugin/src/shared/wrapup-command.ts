export const WRAPUP_CANCEL_ARGUMENT = "cancel";

export const WRAPUP_CANCEL_COMMAND = `/eidnara-wrapup ${WRAPUP_CANCEL_ARGUMENT}`;

export const WRAPUP_USAGE = `Usage: \`/eidnara-wrapup [messages_to_keep]\` where messages_to_keep is a positive integer, or \`${WRAPUP_CANCEL_COMMAND}\` to request cancellation of the running wrapup in this session.`;

export type WrapupArgs =
    | { kind: "run"; messagesToKeep: number }
    | { kind: "cancel" }
    | { kind: "error"; message: string };

export function parseWrapupArgs(raw: string): WrapupArgs {
    const trimmed = raw.trim();
    if (trimmed === "") return { kind: "run", messagesToKeep: 20 };
    if (trimmed === WRAPUP_CANCEL_ARGUMENT) return { kind: "cancel" };
    if (!/^\d+$/.test(trimmed)) return { kind: "error", message: WRAPUP_USAGE };
    const messagesToKeep = Number.parseInt(trimmed, 10);
    if (!Number.isSafeInteger(messagesToKeep) || messagesToKeep <= 0) {
        return { kind: "error", message: "messages_to_keep must be a positive integer." };
    }
    return { kind: "run", messagesToKeep };
}

export const WRAPUP_STARTING = `## Eidnara Wrapup\n\nStarting wrapup… Run \`${WRAPUP_CANCEL_COMMAND}\` to request cancellation.`;

export const WRAPUP_CANCEL_REQUESTED =
    "## Eidnara Wrapup Cancel Requested\n\nEidnara asked the running wrapup in this session to stop. That wrapup posts its own result when it settles.";

export const WRAPUP_NOTHING_TO_CANCEL =
    "## Eidnara Wrapup Nothing To Cancel\n\nNo wrapup started by this process is running in this session.";

export const WRAPUP_WITHDRAWN =
    "## Eidnara Wrapup Not Run\n\nA cancel arrived before the wrapup started, so no request reached the daemon.";

export const WRAPUP_CANCELLED =
    "## Eidnara Wrapup Stopped Waiting\n\nEidnara stopped waiting for this wrapup and asked the daemon to cancel it. The daemon has not confirmed the outcome: it may still be running a round, or it may already be done. Folds it already saved stay in place.";

// Module copies in the same process share the registry through `globalThis` and `Symbol.for`.
const RUNNING_WRAPUPS = Symbol.for("eidnara.wrapup.running.v1");
const globals = globalThis as typeof globalThis & {
    [RUNNING_WRAPUPS]?: Map<string, Set<AbortController>>;
};
/** Keyed by session id. A session's entry exists only while it holds at least one controller. */
const runningWrapups = (globals[RUNNING_WRAPUPS] ??= new Map<string, Set<AbortController>>());

/** `cancelWrapups(sessionId)` can signal `run` until its promise settles. */
export async function trackWrapup<T>(
    sessionId: string,
    run: (cancelled: AbortSignal) => Promise<T>,
): Promise<T> {
    const controller = new AbortController();
    try {
        let running = runningWrapups.get(sessionId);
        if (running === undefined) {
            running = new Set();
            runningWrapups.set(sessionId, running);
        }
        running.add(controller);
        return await run(controller.signal);
    } finally {
        const running = runningWrapups.get(sessionId);
        if (running?.delete(controller) && running.size === 0) runningWrapups.delete(sessionId);
    }
}

export function cancelWrapups(sessionId: string): number {
    const running = runningWrapups.get(sessionId);
    if (running === undefined) return 0;
    for (const controller of running) controller.abort();
    return running.size;
}
