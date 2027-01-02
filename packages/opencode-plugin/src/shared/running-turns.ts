interface Said {
    sessionID?: string;
    status?: { type?: string };
    part?: { tool?: string; sessionID: string; callID?: string; state?: { status?: string } };
}

/**
 * The sessions of one instance in which a turn runs. OpenCode asks for `compaction.auto` within a turn and names no session,
 * and it hands a plugin each event ahead of what comes next. A session that waits for the subagent of a `task` call asks
 * nothing meanwhile.
 */
export function createRunningTurns() {
    const turns = new Map<string, Set<string | undefined>>();
    return {
        observe({ type, properties }: { type: string; properties?: unknown }): void {
            const { sessionID, status, part } = (properties ?? {}) as Said;
            if (type === "session.status" && sessionID !== undefined) {
                if (status?.type === "idle") turns.delete(sessionID);
                else if (!turns.has(sessionID)) turns.set(sessionID, new Set());
            } else if (type === "message.part.updated" && part?.tool === "task") {
                const waits = turns.get(part.sessionID);
                if (part.state?.status === "running") waits?.add(part.callID);
                else waits?.delete(part.callID);
            }
        },
        /** Whether one of them that can ask is one that `holds` is true of. */
        some: (holds: (sessionId: string) => boolean): boolean =>
            [...turns].some(([sessionId, waits]) => waits.size === 0 && holds(sessionId)),
    };
}
