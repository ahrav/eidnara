import { BoundedSessionMap } from "../../shared/bounded-session-map";

/**
 * Whether a session's latest request stands refused for its length, as far as OpenCode's events
 * tell, in memory alone. The events of two requests can come in any order, and a message can be
 * updated at any time. Its message ids are in the order of time, so the newest message decides,
 * and of one message the first outcome. `session.error` names no message and is taken as it comes.
 */
export function createRefusals(maxSessions: number) {
    const sessions = new BoundedSessionMap<{ newest: string | undefined; refused: boolean }>(
        maxSessions,
    );
    /** Records the outcome of `messageId`, or answers `false` where a message as new has had its own. */
    const settle = (sessionId: string, messageId: string, refused: boolean): boolean => {
        const newest = sessions.get(sessionId)?.newest;
        if (newest !== undefined && messageId <= newest) return false;
        sessions.set(sessionId, { newest: messageId, refused });
        return true;
    };
    return {
        /** `messageId` is left out where the event names none; `false` for a request that is not the latest. */
        refuse(sessionId: string, messageId?: string): boolean {
            if (messageId !== undefined) return settle(sessionId, messageId, true);
            sessions.set(sessionId, { newest: sessions.get(sessionId)?.newest, refused: true });
            return true;
        },
        answer(sessionId: string, messageId: string): void {
            settle(sessionId, messageId, false);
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
