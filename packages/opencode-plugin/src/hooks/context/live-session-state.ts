import { BoundedSessionMap } from "../../shared/bounded-session-map";
import { createModelLimits, type ModelLimits } from "../../shared/models-dev-cache";
import type { UnservedAddresses } from "../../shared/moved-address";
import type { ContextUsageEntry } from "./event-handler";
import type { AgentBySession, LiveModelBySession, VariantBySession } from "./hook-handlers";

/** Sessions whose live usage stays resident. Each entry is the session's newest-response record; `session.deleted` clears it, and an evicted session is re-read from OpenCode's database on the next poll. Matches the sticky sidebar cache's session cap. */
export const MAX_LIVE_USAGE_SESSIONS = 100;

export interface SessionMetadataReadState {
    attempts: number;
    retryAfterMs: number;
    inFlight?: Promise<Record<string, unknown> | null>;
    /** The session's word was let go of while this read was under way; where it brings none, it does not count. */
    isForgotten?: boolean;
}

/** Stands for a session's root while the daemon has not answered whether its folder is in use. */
interface UnansweredRoot {
    /** What the question failed with, which each call of the session fails with as well. */
    cause: unknown;
    /** When it failed, by `performance.now()`. */
    at: number;
    /** The next resolution asks again, for so many milliseconds. */
    asksFor?: number;
}
export type SessionRoot = string | UnansweredRoot;

export interface LiveSessionState {
    liveModelBySession: LiveModelBySession;
    variantBySession: VariantBySession;
    agentBySession: AgentBySession;
    /** `contextUsageBySession` holds each session's input-token usage from its latest assistant response; the sidebar reads it when the daemon supplies no usage. */
    contextUsageBySession: BoundedSessionMap<ContextUsageEntry>;
    historyRefreshSessions: Set<string>;
    deferredHistoryRefreshSessions: Set<string>;
    systemPromptRefreshSessions: Set<string>;
    pendingMaterializationSessions: Set<string>;
    deferredMaterializationSessions: Set<string>;
    /** `sessionDirectoryBySession` caches `session.directory` values to avoid later SDK calls. */
    sessionDirectoryBySession: Map<string, string>;
    /** The root that each daemon call of the session names; see `knownSessionRoot`. */
    projectRootBySession: Map<string, SessionRoot>;
    /**
     * The directory that a record of OpenCode's named for the session, from a read or an event. `sessionDirectoryBySession`
     * can hold a fallback that a failed read pinned, and names no instance then.
     */
    namedDirectoryBySession: Map<string, string>;
    /** `retryAfterMs` prevents one hook turn from spending both bounded metadata reads. */
    sessionMetadataReadStateBySession: Map<string, SessionMetadataReadState>;
    /**
     * `internalChildSessions` holds the ids of hidden `eidnara-` child sessions;
     * the transform and system-prompt hooks exempt them from the Eidnara pipeline.
     */
    internalChildSessions: Set<string>;
    /**
     * `subagentSessions` holds the ids of sessions that a record of OpenCode's, from a read or an
     * event, named with a non-empty `parentID`, so hooks can skip main-session-only work without a
     * persisted session record.
     */
    subagentSessions: Set<string>;
    /**
     * `sessionOrigins` holds what OpenCode has said of a session: the id of its parent for a subagent's
     * session, and for the user's own, which has none, its creation time in epoch milliseconds. A
     * session that is absent is not named yet: memory capture offers none of its stored messages, and
     * `resolveSessionDirectory` takes its read for incomplete, which allows one more.
     */
    sessionOrigins: BoundedSessionMap<string | number>;
    /** The last 1,000 sessions deleted in this process, and those that came back while an earlier deletion is not confirmed;
     * what comes in behind a deletion must not bring back what is kept of its session. */
    deletedSessions: Set<string>;
    /** The limits of the models as OpenCode names them for this instance's directory. */
    modelLimits: ModelLimits;
    /** Why the last reading for memory brought nothing, where OpenCode does not list its model. The next one that is
     * answered, by whichever model, takes it away. */
    unlistedReader: string | undefined;
    /** What the daemon does not call for this instance's sessions, by its answer to their latest route. */
    unservedAddresses?: () => UnservedAddresses;
    /** Whether `host.connection_file` names the daemon, which `eidnara daemon stop` does not end then. */
    isNamedDaemon?: boolean;
    /**
     * Whether OpenCode's configuration takes `eidnara_reduce` from every agent of this instance. The `config` hook sets
     * it, and it judges the configuration at its first call, when every plugin's hook has run.
     */
    isReduceTakenAway?: () => boolean;
    /**
     * Whether no summary can come for this instance's sessions: by the daemon's answer to their latest route, or since the
     * process got no daemon behind it.
     */
    foldsNothing?: () => boolean;
    /** As that one by the route's answer alone, but not while OpenCode has yet to say where it calls its providers. */
    isUnserved?: () => boolean;
    /** Whether nobody set OpenCode's `compaction.auto`: it then compacts each session that Eidnara makes no summary of. */
    isAutoUnset?: boolean;
    /** Whether a terminal has taken the notice that this process gets no daemon, and none has served since. */
    isRefusalShown?: () => boolean;
    /** What a notice said of a session whose requests go out as OpenCode made them, until one goes out with what
     * Eidnara made. OpenCode takes a notice off the screen, and each comes once. */
    standingNotices: BoundedSessionMap<string>;
    /** The messages of each session that memory capture passed over since no listing names their command: that command's
     * name by the message's id. */
    unreadCommandLines: BoundedSessionMap<Map<string, string>>;
}

/** Hidden Eidnara child sessions carry this title prefix at creation. */
export const INTERNAL_CHILD_TITLE_PREFIX = "eidnara-";

/** When OpenCode created the session, where `session` holds what every whole record of its does. */
function wholeSessionCreatedAt(session: Record<string, unknown>): number | undefined {
    const time = session.time as { created?: unknown; updated?: unknown } | null | undefined;
    return typeof session.projectID === "string" &&
        session.projectID !== "" &&
        typeof session.directory === "string" &&
        session.directory !== "" &&
        typeof session.title === "string" &&
        typeof time?.created === "number" &&
        Number.isFinite(time.created) &&
        typeof time.updated === "number"
        ? time.created
        : undefined;
}

/**
 * Records what OpenCode's record of a session, from a read or an event, says of it. One with a parent
 * is a subagent's and stays one. The record that first names the parent also says, by the prefix of
 * its title, whether this is a hidden Eidnara child; a title that is changed later makes none and ends
 * none. A missing `parentID` names the user's own session only in a whole record of this very session.
 * Any other record names nothing, and one of a session in `deletedSessions` says nothing at all.
 * `sessionOrigins` and `subagentSessions` each let go of their oldest session for a new one. The reads of
 * that one go with it, whoever named it and also where they failed, so that its next request asks OpenCode
 * again. One that is under way can still bring the answer, and goes where it fails.
 */
export function recordSession(
    state: Partial<
        Pick<
            LiveSessionState,
            | "subagentSessions"
            | "internalChildSessions"
            | "sessionOrigins"
            | "deletedSessions"
            | "namedDirectoryBySession"
            | "sessionMetadataReadStateBySession"
        >
    >,
    sessionId: string,
    session: Record<string, unknown>,
): { internalChild: boolean } {
    const { subagentSessions, internalChildSessions, sessionOrigins, deletedSessions } = state;
    if (deletedSessions?.has(sessionId)) return { internalChild: false };
    const forgetReads = (forgotten: string | undefined): void => {
        if (forgotten === undefined) return;
        const reads = state.sessionMetadataReadStateBySession;
        const read = reads?.get(forgotten);
        if (read?.inFlight) read.isForgotten = true;
        else reads?.delete(forgotten);
    };
    const { parentID, title } = session;
    const named = session.id === sessionId;
    if (named && typeof session.directory === "string" && session.directory !== "")
        state.namedDirectoryBySession?.set(sessionId, session.directory);
    if (typeof parentID !== "string" || parentID === "") {
        const createdAt = parentID === undefined ? wholeSessionCreatedAt(session) : undefined;
        if (named && createdAt !== undefined && typeof sessionOrigins?.peek(sessionId) !== "string")
            forgetReads(sessionOrigins?.set(sessionId, createdAt));
        return { internalChild: false };
    }
    const known = subagentSessions?.has(sessionId) === true;
    if (named) forgetReads(sessionOrigins?.set(sessionId, parentID));
    // The user's own sessions count in `sessionOrigins` alone, so this one can know a child for longer.
    if (subagentSessions) forgetReads(addBoundedSession(subagentSessions, sessionId));
    const internalChild = known
        ? internalChildSessions?.has(sessionId) === true
        : typeof title === "string" && title.startsWith(INTERNAL_CHILD_TITLE_PREFIX);
    if (internalChild && internalChildSessions) addBoundedSession(internalChildSessions, sessionId);
    return { internalChild };
}

/** Bounds retained session IDs when deletion events are absent; matches the plugin's other per-session caps. */
export const MAX_TRACKED_SESSIONS = 1000;

/** Adds `sessionId`, or moves it to the end, and drops the first entry once the set is full, which it
 * returns. `Set` iterates in insertion order, so this one forgets as `BoundedSessionMap` does. */
export function addBoundedSession(sessions: Set<string>, sessionId: string): string | undefined {
    let evicted: string | undefined;
    if (!sessions.delete(sessionId) && sessions.size >= MAX_TRACKED_SESSIONS) {
        evicted = sessions.values().next().value;
        if (evicted !== undefined) sessions.delete(evicted);
    }
    sessions.add(sessionId);
    return evicted;
}

export function createLiveSessionState(directory?: string): LiveSessionState {
    return {
        liveModelBySession: new Map<string, { providerID: string; modelID: string }>(),
        variantBySession: new Map<string, string | undefined>(),
        agentBySession: new Map<string, string>(),
        contextUsageBySession: new BoundedSessionMap<ContextUsageEntry>(MAX_LIVE_USAGE_SESSIONS),
        historyRefreshSessions: new Set<string>(),
        deferredHistoryRefreshSessions: new Set<string>(),
        systemPromptRefreshSessions: new Set<string>(),
        pendingMaterializationSessions: new Set<string>(),
        deferredMaterializationSessions: new Set<string>(),
        sessionDirectoryBySession: new Map<string, string>(),
        projectRootBySession: new Map(),
        namedDirectoryBySession: new Map<string, string>(),
        sessionMetadataReadStateBySession: new Map(),
        internalChildSessions: new Set<string>(),
        subagentSessions: new Set<string>(),
        sessionOrigins: new BoundedSessionMap<string | number>(MAX_TRACKED_SESSIONS),
        deletedSessions: new Set<string>(),
        modelLimits: createModelLimits(directory),
        unlistedReader: undefined,
        standingNotices: new BoundedSessionMap<string>(MAX_TRACKED_SESSIONS),
        unreadCommandLines: new BoundedSessionMap<Map<string, string>>(MAX_TRACKED_SESSIONS),
    };
}
