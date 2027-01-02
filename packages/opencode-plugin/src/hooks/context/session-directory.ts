import { setTimeout as delay } from "node:timers/promises";
import {
    inspectPluginConfig,
    projectFileWithMemoryOff,
    projectFileWithoutObject,
    sessionOwnFile,
} from "../../config";
import { goesByHome, resolveProjectRootDirectory } from "../../features/context/project-identity";
import type { PluginContext } from "../../plugin/types";
import { HostClientError, isHostCallError } from "../../shared/host-client/errors";
import { physical } from "../../shared/session-deletions";
import { HOST_SDK_READ_TIMEOUT_MS, withTimeout } from "../../shared/with-timeout";
import {
    type LiveSessionState,
    recordSession,
    type SessionMetadataReadState,
    type SessionRoot,
} from "./live-session-state";
import { answersLater } from "./module-transport";
import type { ModuleMethod } from "./module-wire";
import type { RustModeModuleClient } from "./transform-session-client";

const MAX_SESSION_METADATA_READ_ATTEMPTS = 2;
const SESSION_METADATA_RETRY_DELAY_MS = 1_000;
/** How long the two questions of {@link folderUse} are asked of a daemon whose store opens, and the time between two tries. */
const FOLDER_ASK_MS = 5_000;
const FOLDER_ASK_AGAIN_MS = 250;
/** Behind how long a failed question is asked again by any later request or tool call of the session, and for how long.
 * A request's transform step and its guidance call ask sooner where the question ran out of its time: see
 * {@link askRootOnceMore}. */
const FOLDER_STALE_MS = 3_000;
export const FOLDER_ASK_BRIEFLY_MS = 1_000;
const STORE_OPENS = ["store_starting", "store_busy"];
/** What the daemon answers for a session that it refuses on the folder's route: one that keeps its history under another
 * root alone, which so has no note here, and one that another person made, on this root too, which can have notes here. */
const ELSEWHERE = "session_unresolved";
/** The note tool's read of every note, a dismissed one or one whose condition waits too, and its answer where none stands. */
const NOTE_READ = { name: "eidnara_note", arguments: { action: "read", filter: "all" } };
const NO_NOTES = "## Notes\n\nNo session notes or conditional notes.";
/** The open question of each session, by the client that asks it: a session's hooks and a poll of its status share it.
 * Its end only moves later, never past five seconds from its first ask, and each caller waits no longer than its own wait. */
type Question = { from: number; until: number; failure: unknown; answer?: Promise<boolean> };
const questions = new WeakMap<object, Map<string, Question>>();
let sessionMetadataRetryDelayMs = SESSION_METADATA_RETRY_DELAY_MS;

export const __sessionDirectoryTest = {
    setRetryDelayMs(delayMs: number): void {
        sessionMetadataRetryDelayMs = delayMs;
    },
    reset(): void {
        sessionMetadataRetryDelayMs = SESSION_METADATA_RETRY_DELAY_MS;
    },
};

export interface SessionDirectoryDeps {
    client?: PluginContext["client"];
    /** The plugin launch directory; the session's directory when the host reports none for it. */
    directory?: string;
    /** Caches each session's first resolved directory, by which OpenCode is asked. */
    sessionDirectoryBySession?: Map<string, string>;
    /** Caches the root of that directory, which every daemon call of the session names; see `knownSessionRoot`. */
    projectRootBySession?: LiveSessionState["projectRootBySession"];
    /** Whether a home directory that is a checkout is a project. */
    withHome?: boolean;
    /** Whether `folder` is in use as a project of its own; see {@link folderUse}. */
    isFolderUsed?: (sessionId: string, folder: string, forMs?: number) => Promise<boolean>;
    /** How long this caller waits for that question at the most, whatever was asked for: a poll has its own second. */
    waitsFor?: number;
    /** The directory that a record of OpenCode's named; see `recordSession`. */
    namedDirectoryBySession?: Map<string, string>;
    /** The maximum attempt count denotes a completed read; failures carry the earliest retry time. */
    sessionMetadataReadStateBySession?: Map<string, SessionMetadataReadState>;
    /** Tracks sessions whose directory response has a non-empty string `parentID`. */
    subagentSessions?: Set<string>;
    /** Tracks child sessions whose directory response carries the internal `eidnara-` title prefix. */
    internalChildSessions?: Set<string>;
    /** What OpenCode's record says of each session; see `recordSession`. */
    sessionOrigins?: LiveSessionState["sessionOrigins"];
    /** A session whose deletion is remembered is read no more and gets nothing installed. */
    deletedSessions?: LiveSessionState["deletedSessions"];
}

/** `isRead` says that the caller stores nothing under the session, so that a session which is held gets its answer. */
export type SessionDirectoryResolver = (
    sessionId: string,
    fallbackDirectory?: string,
    isRead?: boolean,
) => Promise<string> | string;

export function knownSessionDirectory(deps: SessionDirectoryDeps, sessionId: string): string {
    const { sessionDirectoryBySession: pinned, namedDirectoryBySession: named } = deps;
    return pinned?.get(sessionId) ?? named?.get(sessionId) ?? deps.directory ?? process.cwd();
}

/**
 * The root under which the daemon keeps the session: that of the checkout which holds its directory, as Pi binds it, or the
 * directory itself where that is in use as a project of its own. The daemon keys session state by `(session, project_root)`,
 * so the first root of a pinned directory stays the session's, also where a `.git` comes to stand in the directory or a
 * worktree is removed under it. A session that is not pinned has the root that its directory gives now, unasked, and so has
 * one whose question had no answer: that is for words on the screen and for the tools of the checkout's memory alone.
 */
export function knownSessionRoot(
    deps: SessionDirectoryDeps,
    sessionId: string,
    directory = knownSessionDirectory(deps, sessionId),
): string {
    const root = deps.projectRootBySession?.get(sessionId);
    return typeof root === "string" ? root : rootOf(deps, directory);
}

/** {@link knownSessionRoot} for what is sent to the daemon: it throws where the question of the folder had no answer yet. */
export function answeredSessionRoot(...args: Parameters<typeof knownSessionRoot>): string {
    const root = args[0].projectRootBySession?.get(args[1]);
    if (typeof root === "object") throw root.cause;
    return knownSessionRoot(...args);
}

/** Has the next resolution of the session ask again a question that had no answer, for the longest time asked for. */
export function askRootAgain(
    deps: SessionDirectoryDeps,
    sessionId: string,
    forMs = FOLDER_ASK_MS,
): void {
    const root = deps.projectRootBySession?.get(sessionId);
    if (typeof root === "object") root.asksFor = Math.max(root.asksFor ?? 0, forMs);
}

/**
 * For a step of a request that waits for the daemon in its own time, `began` by `Date.now()`, by which the question counts
 * its own time. Where the question of the session's folder ran out of its time with no answer, as one that the typed
 * message's offer opened does ahead of the step's own {@link FOLDER_ASK_MS}, it is asked once more for what is left of
 * them, and for no longer where another caller's question is out. The step asks so for a failure that it finds as well,
 * of an earlier request or try: while a daemon's first start under its data root still copies its files, each request of a
 * turn can so end some five seconds later than one at a checkout's root. A question that ended otherwise is not asked once
 * more: one that a daemon answered at once that it is away, and one that ran out behind `lifecycle_busy` or behind the
 * transport's pause.
 */
export async function askRootOnceMore(
    deps: SessionDirectoryDeps,
    sessionId: string,
    began: number,
): Promise<void> {
    const held = deps.projectRootBySession?.get(sessionId);
    const waitsFor = began + FOLDER_ASK_MS - Date.now();
    const { code } = Object(typeof held === "object" ? held.cause : undefined);
    if ((code !== "ETIMEDOUT" && code !== "storage_starting") || waitsFor <= 0) return;
    askRootAgain(deps, sessionId, waitsFor);
    await resolveSessionDirectory({ ...deps, waitsFor }, sessionId);
}

/** The root of a directory, by which it goes itself in a home directory that is no project. */
export function rootOf({ withHome }: SessionDirectoryDeps, directory: string): string {
    if (goesByHome(directory) && !withHome) return physical(directory);
    return resolveProjectRootDirectory(directory);
}

/** The roots at which a deleted session is asked for, each once: the daemon can keep it under the directory that OpenCode
 * names for it or that it is pinned to, since an earlier release kept it there, under the root that its requests went by,
 * `served` where this process sent one, and under the root of the checkout around it. */
export function deletionRoots(deps: SessionDirectoryDeps, sessionId: string, served?: string) {
    const named = deps.namedDirectoryBySession?.get(sessionId);
    const at = knownSessionDirectory(deps, sessionId);
    const root = served ?? knownSessionRoot(deps, sessionId);
    return new Set([named ?? at, at, root, rootOf(deps, named ?? at)].map(physical));
}

/**
 * The root that a session is held to from its first resolution on. A folder below a checkout's root goes on by its own key
 * where it is in use, since no session at the root is given what is kept there. A subagent in its parent's directory has the
 * parent's root. Where the question has no answer the session has no root, and nothing of it goes to the daemon.
 */
async function firstRootOf(
    deps: SessionDirectoryDeps,
    sessionId: string,
    directory: string,
    parent: unknown,
): Promise<SessionRoot> {
    const { sessionDirectoryBySession: pinned, projectRootBySession: roots } = deps;
    const held = roots?.get(sessionId);
    if (typeof held === "string") return held;
    if (held && performance.now() - held.at > FOLDER_STALE_MS)
        held.asksFor ??= FOLDER_ASK_BRIEFLY_MS;
    if (held && !held.asksFor) return held;
    const from = parent ?? deps.sessionOrigins?.get(sessionId);
    const isChild = typeof from === "string" && (pinned?.get(from) ?? directory) === directory;
    const parents = isChild && roots?.get(from);
    if (typeof parents === "string") return parents;
    const root = rootOf(deps, directory);
    const folder = physical(directory);
    if (root === folder || !deps.isFolderUsed) return root;
    const asksFor = deps.waitsFor ?? held?.asksFor;
    try {
        // The parent's note is found by the parent's id alone.
        const asks = isChild ? from : sessionId;
        return (await deps.isFolderUsed(asks, folder, asksFor)) ? folder : root;
    } catch (cause) {
        // What another caller asked for stands: a poll's failure, or the end of its wait, ends no wait of a message beside it.
        const asksAgain = held?.asksFor === asksFor ? undefined : held?.asksFor;
        return { cause, at: performance.now(), asksFor: asksAgain };
    }
}

/**
 * The settings file at the root above a session's folder where it gives no object now. The root is that of the checkout
 * around the folder, or the one that the session is held to, where a `.git` came between the two since. OpenCode can name
 * another folder behind a read that failed, and both count. No earlier version of that file stands in for a session that
 * starts below it, and the daemon takes one on the root's route, since it does not know where the session starts.
 */
export function brokenFileAbove(
    deps: Pick<
        SessionDirectoryDeps,
        "sessionDirectoryBySession" | "namedDirectoryBySession" | "projectRootBySession"
    >,
    sessionId: string,
): ReturnType<typeof projectFileWithoutObject> {
    const held = deps.projectRootBySession?.get(sessionId);
    const roots = new Set<string>();
    for (const known of [deps.sessionDirectoryBySession, deps.namedDirectoryBySession]) {
        const directory = known?.get(sessionId);
        if (directory === undefined) continue;
        for (const root of [resolveProjectRootDirectory(directory), held])
            if (typeof root === "string" && root !== physical(directory)) roots.add(root);
    }
    for (const root of roots) {
        const file = projectFileWithoutObject(root);
        if (file) return file;
    }
    return undefined;
}

/**
 * The settings file that has memory off in a session whose route does not read it so: that of {@link brokenFileAbove}, or the
 * one of the checkout around the session's folder that turns memory off, where the session is held to another root. A
 * subagent has its parent's root, and a checkout can have come between the two since.
 */
export function fileAboveWithMemoryOff(
    ...[deps, sessionId]: Parameters<typeof brokenFileAbove>
): ReturnType<typeof projectFileWithoutObject> {
    const broken = brokenFileAbove(deps, sessionId);
    if (broken) return broken;
    const held = deps.projectRootBySession?.get(sessionId);
    for (const known of [deps.sessionDirectoryBySession, deps.namedDirectoryBySession]) {
        const directory = known?.get(sessionId);
        const root = directory && resolveProjectRootDirectory(directory);
        const file = root && root !== held ? projectFileWithMemoryOff(root) : undefined;
        if (file) return file;
    }
    return undefined;
}

/**
 * Whether the own settings file of a folder below a checkout's root turns memory or capture off, or cannot be read: a look
 * on the disk alone. The daemon reads that file on the folder's route alone, so such a folder counts as in use, unasked.
 */
function folderFileSaysNo(directory: string): boolean {
    const folder = physical(directory);
    try {
        if (!sessionOwnFile(folder, resolveProjectRootDirectory(folder))) return false;
        if (projectFileWithoutObject(folder)) return true;
        const { memoryOffSources = [], captureOffSources = [] } =
            inspectPluginConfig(folder).config;
        return [...memoryOffSources, ...captureOffSources].some((no) => no.tier === "project");
    } catch {
        return true;
    }
}

/**
 * Asks whether the daemon keeps a live memory or a message under the key of a folder, for whomever and shown or not, also
 * where memory is off there, or keeps a conditional note or a note of the session there. The daemon refuses that read of a session whose
 * history is elsewhere, which has no note there, and of one that another person made, whose notes can stand there: neither
 * refusal counts as use, since the first session keeps nothing there and the second is refused at every root. A daemon
 * that is not up, or whose store does not open in time, decides
 * nothing, and the promise rejects with what its call would: what was typed under a guess would keep the folder apart for
 * good. A refusal of another kind, as of an older daemon, counts as use, so a session loses nothing that it had. So does
 * the folder's own settings file where it turns memory or capture off, or cannot be read, since the daemon reads that file
 * on the folder's route alone. The route of an unused folder is closed: the daemon changes who folds a session only where
 * no other one stands. A caller that joins a question which is out moves its end to that of its own wait, and no later than
 * {@link FOLDER_ASK_MS} behind the question's first ask; a try that failed under the shorter time is made again. A caller
 * whose own wait ends first is told what the question would tell it then, and the question goes on for the others.
 */
export function folderUse(client: Pick<RustModeModuleClient, "call" | "forgetRoute">) {
    const asked = questions.get(client) ?? new Map<string, Question>();
    questions.set(client, asked);
    const ask = async (sessionId: string, folder: string, open: Question): Promise<boolean> => {
        const read = async (method: ModuleMethod, own?: object) => {
            const body = own ?? { method, session_id: sessionId, project_root: folder };
            const timeoutMs = Math.max(1, open.until - Date.now());
            const call = { sessionId, projectRoot: folder, method, body, timeoutMs };
            const answer = (await client.call(call)) as Record<string, unknown>;
            return (answer.result ?? answer) as Record<string, unknown>;
        };
        if (folderFileSaysNo(folder)) return true;
        do {
            const { until } = open;
            try {
                const [kept, notes] = await Promise.all([
                    read("kernel.project.show"),
                    read("eidnara_note", NOTE_READ).catch((error) => {
                        if (error?.code !== ELSEWHERE) throw error;
                        return { content: [{ text: NO_NOTES }] };
                    }),
                ]);
                const [note] = (notes.content ?? []) as { text?: string }[];
                const { reason } = Object(kept.state) as { reason?: string };
                if (!STORE_OPENS.includes(String(reason))) {
                    if (kept.memories !== 0 || kept.holds_messages || note?.text !== NO_NOTES)
                        return true;
                    // It is missing where the store of the queue gave no answer, which says nothing of the folder.
                    if (kept.holds_messages === false) {
                        await client.forgetRoute?.(sessionId, folder);
                        return false;
                    }
                }
            } catch (error) {
                const isAnswer = isHostCallError(error) && error.kind === "terminal";
                const isOpening = isAnswer && error.code === "store_unavailable";
                const later = isOpening ? "starting" : answersLater(error);
                if (isAnswer && later === undefined) return true;
                if (later !== "starting" && until === open.until) throw error;
                if (!isOpening) open.failure = error;
            }
            await delay(FOLDER_ASK_AGAIN_MS);
        } while (Date.now() < open.until);
        throw open.failure;
    };
    return (sessionId: string, folder: string, forMs = FOLDER_ASK_MS): Promise<boolean> => {
        const key = `${sessionId}\n${folder}`;
        const now = Date.now();
        const failure = new HostClientError("the store is opening", "storage_starting");
        const standing = asked.get(key);
        // A question whose end has come is joined no more: its callers may be back before its last try is.
        const isOut = standing && now < standing.until;
        const open: Question = isOut ? standing : { from: now, until: 0, failure };
        open.until = Math.min(Math.max(open.until, now + forMs), open.from + FOLDER_ASK_MS);
        const leave = () => asked.get(key) === open && asked.delete(key);
        open.answer ??= ask(sessionId, folder, open).finally(leave);
        asked.set(key, open);
        const ends = delay(forMs, undefined, { ref: false });
        return Promise.race([open.answer, ends.then(() => Promise.reject(open.failure))]);
    };
}

/**
 * The directory of the session. All calls for one session use one, and {@link knownSessionRoot} goes by it. A missing,
 * failed, or slow read pins the fallback directory so later successful reads cannot change the daemon route. The
 * record's word on the session, its parent for one, is independent
 * of routing and gets one retry after a first read that failed or, where the caller keeps
 * `sessionOrigins`, did not name the session. A record of another session is a failed read. A
 * deletion drops the read's state, and an answer that comes behind it installs nothing; while the
 * deletion is remembered, no read begins. `recordSession` drops it too for a session whose word is
 * forgotten behind a thousand others, and the next caller reads its record again.
 */
export async function resolveSessionDirectory(
    deps: SessionDirectoryDeps,
    sessionId: string,
    fallbackDirectory?: string,
): Promise<string> {
    const pinned = deps.sessionDirectoryBySession?.get(sessionId);
    const metadataStates = deps.sessionMetadataReadStateBySession;
    const metadataState = metadataStates?.get(sessionId);
    if (
        pinned &&
        metadataState?.inFlight === undefined &&
        (metadataStates === undefined ||
            (metadataState !== undefined &&
                (metadataState.attempts >= MAX_SESSION_METADATA_READ_ATTEMPTS ||
                    Date.now() < metadataState.retryAfterMs)))
    ) {
        const held = deps.projectRootBySession?.get(sessionId);
        if (typeof held !== "object") return pinned;
        const root = await firstRootOf(deps, sessionId, pinned, null);
        // A deletion has taken both away by now.
        if (deps.sessionDirectoryBySession?.get(sessionId) !== pinned) return pinned;
        return pin(deps, sessionId, pinned, root);
    }
    const fallback =
        pinned ??
        (fallbackDirectory && fallbackDirectory.length > 0
            ? fallbackDirectory
            : knownSessionDirectory(deps, sessionId));
    if (deps.deletedSessions?.has(sessionId)) return fallback;
    const sessionClient = deps.client?.session;
    if (!sessionClient?.get)
        return pin(deps, sessionId, fallback, await firstRootOf(deps, sessionId, fallback, null));
    const attempts = metadataState?.inFlight
        ? metadataState.attempts
        : (metadataState?.attempts ?? 0) + 1;
    const inFlight =
        metadataState?.inFlight ??
        withTimeout(
            Promise.resolve().then(() => sessionClient.get({ path: { id: sessionId } })),
            HOST_SDK_READ_TIMEOUT_MS,
            "session directory read timed out",
        ).then((response) => {
            const value = (response as { data?: unknown } | null)?.data;
            if (!value || typeof value !== "object") return null;
            const session = value as Record<string, unknown>;
            return session.id === undefined || session.id === sessionId ? session : null;
        });
    if (metadataState?.inFlight === undefined) {
        metadataStates?.set(sessionId, {
            attempts,
            retryAfterMs: Number.POSITIVE_INFINITY,
            inFlight,
        });
    }
    // Not so behind a deletion, nor once another caller of the same read has installed its answer.
    const isLive = (): boolean =>
        metadataStates === undefined || metadataStates.get(sessionId)?.inFlight === inFlight;
    const installed = (directory: string): string =>
        deps.sessionDirectoryBySession?.get(sessionId) ?? directory;
    // Behind such a caller this one brings its own answer alone, as where that one was a poll whose wait had ended.
    const behind = (directory: string, root: SessionRoot): string =>
        typeof root === "string" && deps.sessionDirectoryBySession?.get(sessionId) === directory
            ? pin(deps, sessionId, directory, root)
            : installed(directory);
    const settleWithoutWord = (): void => {
        if (metadataStates?.get(sessionId)?.isForgotten) metadataStates.delete(sessionId);
        else
            metadataStates?.set(sessionId, {
                attempts,
                retryAfterMs: Date.now() + sessionMetadataRetryDelayMs,
            });
    };
    try {
        const session = await inFlight;
        const directory = nonEmptyDirectory(session?.directory) ?? fallback;
        const root = await firstRootOf(deps, sessionId, directory, session?.parentID);
        if (!isLive()) return behind(directory, root);
        if (session) recordSession(deps, sessionId, session);
        const complete = session !== null && (deps.sessionOrigins?.has(sessionId) ?? true);
        if (complete)
            metadataStates?.set(sessionId, {
                attempts: MAX_SESSION_METADATA_READ_ATTEMPTS,
                retryAfterMs: Number.POSITIVE_INFINITY,
            });
        else settleWithoutWord();
        return pin(deps, sessionId, directory, root);
    } catch {
        const root = await firstRootOf(deps, sessionId, fallback, null);
        if (!isLive()) return behind(fallback, root);
        settleWithoutWord();
        // Routing falls back to the launch directory without failing the caller.
        return pin(deps, sessionId, fallback, root);
    }
}

function nonEmptyDirectory(value: unknown): string | undefined {
    return typeof value === "string" && value.length > 0 ? value : undefined;
}

/** The first resolution to reach `pin` wins; later resolutions return its cached directory. A later one brings the root
 * alone, where the question was asked again or where it brings an answer behind a caller whose wait had ended. */
function pin(deps: SessionDirectoryDeps, sessionId: string, directory: string, root: SessionRoot) {
    const { sessionDirectoryBySession: cache, projectRootBySession: roots } = deps;
    if (!cache) return directory;
    const installed = cache.get(sessionId);
    const held = roots?.get(sessionId);
    const isOpen = typeof held === "object" && (held.asksFor || typeof root === "string");
    if (installed === undefined) cache.set(sessionId, directory);
    if (installed === undefined || isOpen) roots?.set(sessionId, root);
    return installed ?? directory;
}
