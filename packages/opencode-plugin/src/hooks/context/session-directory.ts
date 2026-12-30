import { inspectPluginConfig, sessionConfigRoot, sessionOwnFile } from "../../config";
import { goesByHome, resolveProjectRootDirectory } from "../../features/context/project-identity";
import type { PluginContext } from "../../plugin/types";
import { isHostCallError } from "../../shared/host-client/errors";
import { projectCaptureOffText } from "../../shared/memory-capture";
import { physicalSpelling } from "../../shared/session-deletions";
import { HOST_SDK_READ_TIMEOUT_MS, withTimeout } from "../../shared/with-timeout";
import {
    type LiveSessionState,
    recordSession,
    type SessionMetadataReadState,
} from "./live-session-state";
import type { RustModeModuleClient } from "./transform-session-client";

const MAX_SESSION_METADATA_READ_ATTEMPTS = 2;
const SESSION_METADATA_RETRY_DELAY_MS = 1_000;
const FOLDER_ASK_MS = 5_000;
const FOLDER_ASK_AGAIN_MS = 250;
const STORE_OPENS = /:store_(starting|unavailable|busy)$/;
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
    projectRootBySession?: Map<string, string>;
    /** Whether a home directory that is a checkout is a project. */
    withHome?: boolean;
    isFolderUsed?: (sessionId: string, folder: string) => Promise<boolean>;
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

export type SessionDirectoryResolver = (
    sessionId: string,
    fallbackDirectory?: string,
) => Promise<string> | string;

export function knownSessionDirectory(deps: SessionDirectoryDeps, sessionId: string): string {
    const { sessionDirectoryBySession: pinned, namedDirectoryBySession: named } = deps;
    return pinned?.get(sessionId) ?? named?.get(sessionId) ?? deps.directory ?? process.cwd();
}

/**
 * The root under which the daemon keeps the session: that of the checkout which holds its directory, as Pi binds it. The
 * daemon keys session state by `(session, project_root)`, so the first root of a pinned directory stays the session's,
 * also where a `.git` comes to stand in the directory or a worktree is removed under it. A session that is not pinned has
 * the root that its directory gives now.
 */
export function knownSessionRoot(
    deps: SessionDirectoryDeps,
    sessionId: string,
    directory = knownSessionDirectory(deps, sessionId),
): string {
    return deps.projectRootBySession?.get(sessionId) ?? rootOf(deps, directory);
}

/** The root of a directory, by which it goes itself in a home directory that is no project. */
function rootOf({ withHome }: SessionDirectoryDeps, directory: string): string {
    if (goesByHome(directory) && !withHome) return physicalSpelling(directory);
    return resolveProjectRootDirectory(directory);
}

async function firstRootOf(
    deps: SessionDirectoryDeps,
    sessionId: string,
    directory: string,
    parent: unknown,
): Promise<string> {
    const { sessionDirectoryBySession: pinned, projectRootBySession: roots } = deps;
    const from = String(parent ?? deps.sessionOrigins?.get(sessionId));
    const settled = roots?.get(sessionId) ?? (pinned?.get(from) === directory && roots?.get(from));
    if (settled) return settled;
    const root = rootOf(deps, directory);
    const folder = physicalSpelling(directory);
    if (root === folder || !deps.isFolderUsed) return root;
    return (await deps.isFolderUsed(sessionId, folder)) ? folder : root;
}

export function folderUse(client: Pick<RustModeModuleClient, "call">) {
    const asked = new Map<string, Promise<boolean>>();
    const ask = async (sessionId: string, folder: string): Promise<boolean> => {
        const until = Date.now() + FOLDER_ASK_MS;
        const read = async (method: "kernel.project.show" | "memory.capture.status") => {
            const body = { method, session_id: sessionId, project_root: folder };
            const timeoutMs = Math.max(1, until - Date.now());
            const call = { sessionId, projectRoot: folder, method, body, timeoutMs };
            const answer = (await client.call(call)) as Record<string, unknown>;
            return (answer.result ?? answer) as Record<string, unknown>;
        };
        const isOff = () => projectCaptureOffText(inspectPluginConfig(folder).config) !== undefined;
        if (sessionOwnFile(folder, sessionConfigRoot(folder)) && isOff()) return true;
        do {
            try {
                const [memories, queue] = await Promise.all([
                    read("kernel.project.show"),
                    read("memory.capture.status"),
                ]);
                const counts = [memories.memories, queue.pending, queue.completed, queue.failed];
                if (!STORE_OPENS.test(String(memories.state)))
                    return counts.some((count) => count !== 0);
            } catch (error) {
                if (!isHostCallError(error) || error.code !== "store_unavailable") return true;
            }
            await Bun.sleep(FOLDER_ASK_AGAIN_MS);
        } while (Date.now() < until);
        return true;
    };
    return (sessionId: string, folder: string): Promise<boolean> => {
        const answer =
            asked.get(sessionId) ?? ask(sessionId, folder).finally(() => asked.delete(sessionId));
        asked.set(sessionId, answer);
        return answer;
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
    )
        return pinned;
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
        if (!isLive()) return installed(directory);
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
        if (!isLive()) return installed(fallback);
        settleWithoutWord();
        // Routing falls back to the launch directory without failing the caller.
        return pin(deps, sessionId, fallback, root);
    }
}

function nonEmptyDirectory(value: unknown): string | undefined {
    return typeof value === "string" && value.length > 0 ? value : undefined;
}

/** The first resolution to reach `pin` wins; later resolutions return its cached directory. */
function pin(
    deps: SessionDirectoryDeps,
    sessionId: string,
    directory: string,
    root: string,
): string {
    const cache = deps.sessionDirectoryBySession;
    if (!cache) return directory;
    const installed = cache.get(sessionId);
    if (installed !== undefined) return installed;
    cache.set(sessionId, directory);
    deps.projectRootBySession?.set(sessionId, root);
    return directory;
}
