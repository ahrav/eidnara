import { existsSync } from "node:fs";
import { BoundedSessionMap } from "../../shared/bounded-session-map";
import { caughtField } from "../../shared/guarded-read";
import { resolvedSdkError } from "../../shared/model-suggestion-retry";
import { normalizeSDKResponse } from "../../shared/normalize-sdk-response";
import { HOST_SDK_READ_TIMEOUT_MS, TimeoutError, withTimeout } from "../../shared/with-timeout";

/** How long a caller waits for the create or the delete of a child session. OpenCode can start an instance in the session's directory for either, and the call can still end behind this. */
const CHILD_SESSION_LIFECYCLE_TIMEOUT_MS = 10_000;
let childSessionLifecycleTimeoutMs = CHILD_SESSION_LIFECYCLE_TIMEOUT_MS;

/** By its id, the whole system text of each child. The hook of the system prompt takes out what OpenCode adds. */
export const childSystemTexts = new BoundedSessionMap<string>(1000);
export const __childSessionSpawnTest = {
    setLifecycleTimeoutMs(timeoutMs: number): void {
        childSessionLifecycleTimeoutMs = timeoutMs;
    },
    reset(): void {
        childSessionLifecycleTimeoutMs = CHILD_SESSION_LIFECYCLE_TIMEOUT_MS;
    },
};

interface ChildSessionDeleteClient {
    session: { delete(input: never): unknown | Promise<unknown> };
}

interface ChildSessionClient extends ChildSessionDeleteClient {
    session: ChildSessionDeleteClient["session"] & {
        create(input: never): unknown | Promise<unknown>;
    };
}

interface ChildSessionSpawnArgs {
    client: ChildSessionClient;
    parentSessionId?: string;
    title: string;
    directory?: string;
    signal?: AbortSignal;
    denyTools?: boolean;
}

export async function createChildSession(args: ChildSessionSpawnArgs): Promise<unknown> {
    const creating = Promise.resolve(
        args.client.session.create({
            body: {
                ...(args.parentSessionId ? { parentID: args.parentSessionId } : {}),
                title: args.title,
                ...(args.denyTools
                    ? { permission: [{ permission: "*", pattern: "*", action: "deny" }] }
                    : {}),
            },
            query: { directory: args.directory },
            ...(args.signal ? { signal: args.signal } : {}),
        } as never),
    );
    try {
        return await withTimeout(
            creating,
            childSessionLifecycleTimeoutMs,
            "child session create timed out",
        );
    } catch (error) {
        // The caller never learns a child id after a timeout, so a create that settles later would leave an orphan; its cleanup is attached here.
        if (error instanceof TimeoutError) {
            void creating
                .then((response) => {
                    // A delete under a directory that has since been removed would make OpenCode
                    // bootstrap an instance there; the row in the disposed instance is inert.
                    if (args.directory !== undefined && !existsSync(args.directory))
                        return undefined;
                    const created = normalizeSDKResponse(response, null as { id?: string } | null, {
                        preferResponseOnMissingData: true,
                    });
                    if (typeof created?.id === "string" && created.id.length > 0) {
                        return deleteChildSession(
                            args.client,
                            created.id,
                            undefined,
                            args.directory,
                        );
                    }
                    return undefined;
                })
                .catch(() => undefined);
        }
        throw error;
    }
}

/** Deletion is best-effort cleanup: the caller has already finished with the child, so a failed, refused or slow delete throws, for the caller to log, and never blocks it past the deadline. */
export async function deleteChildSession(
    client: ChildSessionDeleteClient,
    sessionId: string,
    signal?: AbortSignal,
    directory?: string,
): Promise<void> {
    const answer = await withTimeout(
        Promise.resolve(
            client.session.delete({
                path: { id: sessionId },
                ...(directory ? { query: { directory } } : {}),
                ...(signal ? { signal } : {}),
            } as never),
        ),
        childSessionLifecycleTimeoutMs,
        "child session delete timed out",
    );
    if (resolvedSdkError(answer) !== undefined) throw new Error("OpenCode refused it");
    // One that stays can still run, so it keeps its text, and OpenCode gets no summary of it.
    childSystemTexts.delete(sessionId);
}

interface ChildSessionMessagesClient {
    session: { messages(input: never): unknown | Promise<unknown> };
}

/**
 * Whether `error`, as OpenCode recorded it on a message of a child session, has the name of an aborted run: one that a
 * client of the server, we or the end of the instance stopped. OpenCode records nothing for an abort ahead of its
 * answer's message or between two tries at a provider. By its source, a provider's request limit has the name as well
 * on the OpenAI WebSocket transport, which a release has only behind `OPENCODE_EXPERIMENTAL_WEBSOCKETS`.
 */
export function isRecordedAbort(error: unknown): boolean {
    return caughtField(error, "name") === "MessageAbortedError";
}

/**
 * Builds the `fetchOutput` closure a child-session prompt run hands to
 * `promptSyncWithValidatedOutputRetry`: read the child session's transcript and
 * normalize the SDK envelope, preferring response data over a bare wrapper.
 * The session id is bound at construction; callers create the child session first.
 */
export function childSessionMessagesFetcher(
    client: ChildSessionMessagesClient,
    sessionId: string,
    directory: string | undefined,
    limit: number,
    signal?: AbortSignal,
): () => Promise<unknown[]> {
    return async () => {
        const messagesResponse = await withTimeout(
            Promise.resolve(
                client.session.messages({
                    path: { id: sessionId },
                    query: { directory, limit },
                    ...(signal ? { signal } : {}),
                } as never),
            ),
            HOST_SDK_READ_TIMEOUT_MS,
            "child session transcript read timed out",
        );
        return normalizeSDKResponse(messagesResponse, [] as unknown[], {
            preferResponseOnMissingData: true,
        });
    };
}
