interface Said {
    sessionID?: string;
    status?: { type?: string };
    info?: { role?: string; sessionID?: string; finish?: string };
    part?: { tool?: string; sessionID?: string; state?: { status?: string } };
}

/**
 * The sessions of one instance in which a turn runs. OpenCode asks for `compaction.auto` and names no session: ahead of a
 * request, behind the event that says the session is busy, and behind the event of the answer. Between the two it asks
 * only where the model refuses the request for its length. It hands a plugin each event ahead of what comes next, but not
 * in releases below 1.16.0, where the event of an answer comes a moment behind the question.
 */
export function createRunningTurns() {
    /** Each with whether OpenCode can ask for it now, its request is out, or it waits for a subagent. */
    const turns = new Map<string, "asks" | "out" | "waits">();
    const set = (sessionId: string | undefined, now: "asks" | "out" | "waits"): void => {
        if (sessionId !== undefined && turns.has(sessionId)) turns.set(sessionId, now);
    };
    return {
        observe({ type, properties }: { type: string; properties?: unknown }): void {
            const { sessionID, status, info, part } = (properties ?? {}) as Said;
            if (type === "session.status" && sessionID !== undefined) {
                if (status?.type === "idle") turns.delete(sessionID);
                // It says so once more when the answer to a request begins.
                else if (turns.get(sessionID) !== "out") turns.set(sessionID, "asks");
            } else if (type === "message.updated" && info?.role === "assistant" && info.finish) {
                set(info.sessionID, "asks");
            } else if (type === "message.part.updated" && part?.tool === "task") {
                // A subagent's turn runs within this one, and a command can begin one without a request.
                if (part.state?.status === "running") set(part.sessionID, "waits");
            }
        },
        /** A request of the session goes out. */
        sends: (sessionId: string | undefined): void => set(sessionId, "out"),
        /** Whether one of them that can ask is one that `holds` is true of; where none can by the events, one whose request is out. */
        some(holds: (sessionId: string) => boolean): boolean {
            const at = (now: string) => [...turns].filter(([, is]) => is === now);
            const asking = at("asks");
            return (asking.length > 0 ? asking : at("out")).some(([id]) => holds(id));
        },
    };
}
