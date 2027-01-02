import { MAX_SCAN_CHARS } from "../../features/context/overflow-detection";
import { BoundedSessionMap } from "../../shared/bounded-session-map";
import { readOwnDataProperty } from "./transform-capture";

/** Words by which a provider says that it is busy, or that the caller asked too often. */
const THROTTLED = new RegExp(
    [
        "throttl",
        "rate limit",
        "too many requests",
        "please wait before trying again",
        // A quota for a time.
        "token_quota_exceeded",
        "too many tokens per (?:minute|hour|day)",
        "tokens per (?:minute|hour|day) limit exceeded",
    ].join("|"),
    "i",
);

/**
 * Whether an error that OpenCode has named says that the request was too long. OpenCode keeps the
 * text and the body of the answer, and no status. It gives a throttle this name as well where the text
 * holds "too many tokens", as Bedrock's does, and that says nothing of the size. A single request that is
 * larger than a quota is too long, but an answer that names the quota in one of these words as well is
 * taken for a throttle.
 */
export function isLengthRefusal(error: unknown): boolean {
    if (readOwnDataProperty(error, "name") !== "ContextOverflowError") return false;
    const data = readOwnDataProperty(error, "data");
    return !["message", "responseBody"].some((key) => {
        const text = readOwnDataProperty(data, key);
        return typeof text === "string" && THROTTLED.test(text.slice(0, MAX_SCAN_CHARS));
    });
}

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
        /** That refusal came by an event that names no message, so its message has yet to tell of it. */
        isUnnamed?: boolean;
        /** A compaction is under way, and an error that names no message can be its own. */
        compacting?: boolean;
    }>(maxSessions);
    /** Records the outcome of `messageId`, or answers `false` where a message as new has had its own, or where its refusal has been told. */
    const settle = (sessionId: string, messageId: string, refused: boolean): boolean => {
        const known = sessions.get(sessionId);
        if (known?.newest !== undefined && messageId <= known.newest) return false;
        sessions.set(sessionId, { ...known, newest: messageId, refused, isUnnamed: false });
        return !(refused && known?.isUnnamed);
    };
    return {
        /**
         * `messageId` is left out where the event names none; `false` for a request that is not the latest, and for a refusal
         * told before. Where the event without a message comes first, as from OpenCode 1.19.6, the next refused message is
         * taken for its own.
         */
        refuse(sessionId: string, messageId?: string): boolean {
            if (messageId !== undefined) return settle(sessionId, messageId, true);
            const known = sessions.get(sessionId);
            if (known?.compacting) return false;
            sessions.set(sessionId, { ...known, refused: true, isUnnamed: true });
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
            if (known) known.refused = known.isUnnamed = false;
        },
        end(sessionId: string): void {
            sessions.delete(sessionId);
        },
        isRefused(sessionId: string): boolean {
            return sessions.peek(sessionId)?.refused === true;
        },
        /** Whether the refused message itself holds the error: OpenCode gives it none where it compacts and goes on. */
        isLeft(sessionId: string): boolean {
            const known = sessions.peek(sessionId);
            return known?.refused === true && !known.isUnnamed;
        },
    };
}

export type Refusals = ReturnType<typeof createRefusals>;
