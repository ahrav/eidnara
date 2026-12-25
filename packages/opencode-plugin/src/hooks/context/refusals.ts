import { BoundedSessionMap } from "../../shared/bounded-session-map";

/**
 * Whether a session's latest request stands refused for its length, as far as OpenCode's events
 * tell, in memory alone. The events of two requests can come in any order, and a message can be
 * updated at any time. Its message ids are in the order of time, so the newest message decides,
 * and of one message the first outcome. `session.error` names no message and is taken as it comes,
 * but for one while a compaction is under way.
 */
export function createRefusals(maxSessions: number) {
    const sessions = new BoundedSessionMap<{
        newest?: string;
        refused: boolean;
        /** A compaction is under way, and an error that names no message can be its own. */
        compacting?: boolean;
    }>(maxSessions);
    /** Records the outcome of `messageId`, or answers `false` where a message as new has had its own. */
    const settle = (sessionId: string, messageId: string, refused: boolean): boolean => {
        const known = sessions.get(sessionId);
        if (known?.newest !== undefined && messageId <= known.newest) return false;
        sessions.set(sessionId, { ...known, newest: messageId, refused });
        return true;
    };
    return {
        /** `messageId` is left out where the event names none; `false` for a request that is not the latest. */
        refuse(sessionId: string, messageId?: string): boolean {
            if (messageId !== undefined) return settle(sessionId, messageId, true);
            const known = sessions.get(sessionId);
            if (known?.compacting) return false;
            sessions.set(sessionId, { ...known, refused: true });
            return true;
        },
        answer(sessionId: string, messageId: string): void {
            settle(sessionId, messageId, false);
        },
        compacting(sessionId: string): void {
            const known = sessions.get(sessionId) ?? { refused: false };
            sessions.set(sessionId, { ...known, compacting: true });
        },
        compactionOver(sessionId: string): void {
            const known = sessions.get(sessionId);
            if (known) known.compacting = false;
        },
        compacted(sessionId: string): void {
            const known = sessions.get(sessionId);
            if (known) known.refused = false;
        },
        end(sessionId: string): void {
            sessions.delete(sessionId);
        },
        isRefused(sessionId: string): boolean {
            return sessions.peek(sessionId)?.refused === true;
        },
    };
}

export type Refusals = ReturnType<typeof createRefusals>;
