import { afterAll, afterEach, beforeEach, describe, expect, it, jest, mock } from "bun:test";
import { checkoutTree } from "../../testing/checkout-tree";
import { createLiveSessionState, type SessionMetadataReadState } from "./live-session-state";
import {
    __sessionDirectoryTest,
    answeredSessionRoot,
    askRootAgain,
    FOLDER_ASK_BRIEFLY_MS,
    folderUse,
    knownSessionDirectory,
    resolveSessionDirectory,
    type SessionDirectoryDeps,
} from "./session-directory";

afterEach(() => __sessionDirectoryTest.reset());

describe("resolveSessionDirectory", () => {
    it("returns the cached host directory without an SDK read", async () => {
        const get = mock(async () => ({ data: { directory: "/from/sdk" } }));
        const deps = {
            client: { session: { get } } as never,
            directory: "/launch",
            sessionDirectoryBySession: new Map([["ses-cached", "/cached"]]),
        };
        expect(await resolveSessionDirectory(deps, "ses-cached")).toBe("/cached");
        expect(get).not.toHaveBeenCalled();
    });

    it("reads the host directory once and caches it", async () => {
        const get = mock(async () => ({ data: { directory: "/from/sdk" } }));
        const deps = {
            client: { session: { get } } as never,
            directory: "/launch",
            sessionDirectoryBySession: new Map<string, string>(),
        };
        expect(await resolveSessionDirectory(deps, "ses-sdk")).toBe("/from/sdk");
        expect(await resolveSessionDirectory(deps, "ses-sdk")).toBe("/from/sdk");
        expect(get).toHaveBeenCalledTimes(1);
        expect(knownSessionDirectory(deps, "ses-sdk")).toBe("/from/sdk");
    });

    it("falls back to the launch directory when the read fails, is empty, or never settles", async () => {
        const failing = {
            client: {
                session: { get: mock(async () => Promise.reject(new Error("boom"))) },
            } as never,
            directory: "/launch",
        };
        expect(await resolveSessionDirectory(failing, "ses-fail")).toBe("/launch");

        const empty = {
            client: { session: { get: mock(async () => ({ data: {} })) } } as never,
            directory: "/launch",
        };
        expect(await resolveSessionDirectory(empty, "ses-empty")).toBe("/launch");

        const hung = {
            client: { session: { get: mock(() => new Promise<never>(() => {})) } } as never,
            directory: "/launch",
        };
        const startedAt = performance.now();
        expect(await resolveSessionDirectory(hung, "ses-hung")).toBe("/launch");
        expect(performance.now() - startedAt).toBeGreaterThanOrEqual(1_500);
    });

    it("pins the fallback so a later successful read cannot move the session's route", async () => {
        let fail = true;
        const get = mock(async () => {
            if (fail) throw new Error("boom");
            return { data: { directory: "/from/sdk" } };
        });
        const deps = {
            client: { session: { get } } as never,
            directory: "/launch",
            sessionDirectoryBySession: new Map<string, string>(),
        };
        expect(await resolveSessionDirectory(deps, "ses-pinned")).toBe("/launch");
        fail = false;
        expect(await resolveSessionDirectory(deps, "ses-pinned")).toBe("/launch");
        expect(get).toHaveBeenCalledTimes(1);
        expect(deps.sessionDirectoryBySession.get("ses-pinned")).toBe("/launch");
    });

    it("pins the caller directory when metadata is unavailable", async () => {
        const deps = {
            client: {
                session: { get: mock(async () => Promise.reject(new Error("boom"))) },
            } as never,
            directory: "/launch",
            sessionDirectoryBySession: new Map<string, string>(),
        };

        expect(await resolveSessionDirectory(deps, "ses-tool", "/session/from-tool")).toBe(
            "/session/from-tool",
        );
        expect(deps.sessionDirectoryBySession.get("ses-tool")).toBe("/session/from-tool");
    });

    it("retries child classification after a failed read without moving the fallback route", async () => {
        __sessionDirectoryTest.setRetryDelayMs(0);
        let fail = true;
        const get = mock(async () => {
            if (fail) throw new Error("boom");
            return {
                data: {
                    directory: "/from/sdk",
                    parentID: "ses-parent",
                    title: "eidnara-context_researcher",
                },
            };
        });
        const subagentSessions = new Set<string>();
        const internalChildSessions = new Set<string>();
        const sessionMetadataReadStateBySession = new Map<string, SessionMetadataReadState>();
        const deps = {
            client: { session: { get } } as never,
            directory: "/launch",
            sessionDirectoryBySession: new Map<string, string>(),
            sessionMetadataReadStateBySession,
            subagentSessions,
            internalChildSessions,
        };

        expect(await resolveSessionDirectory(deps, "ses-restored-child")).toBe("/launch");
        fail = false;
        expect(await resolveSessionDirectory(deps, "ses-restored-child")).toBe("/launch");
        expect(await resolveSessionDirectory(deps, "ses-restored-child")).toBe("/launch");

        expect(get).toHaveBeenCalledTimes(2);
        expect(sessionMetadataReadStateBySession.get("ses-restored-child")?.attempts).toBe(2);
        expect(subagentSessions.has("ses-restored-child")).toBe(true);
        expect(internalChildSessions.has("ses-restored-child")).toBe(true);
    });

    it("catches a synchronous SDK throw and preserves the bounded metadata retry", async () => {
        __sessionDirectoryTest.setRetryDelayMs(0);
        let calls = 0;
        const get = mock(() => {
            calls++;
            if (calls === 1) throw new Error("synchronous SDK failure");
            return Promise.resolve({
                data: { directory: "/from/sdk", parentID: "ses-parent" },
            });
        });
        const subagentSessions = new Set<string>();
        const deps = {
            client: { session: { get } } as never,
            directory: "/launch",
            sessionDirectoryBySession: new Map<string, string>(),
            sessionMetadataReadStateBySession: new Map<string, SessionMetadataReadState>(),
            subagentSessions,
        };

        expect(await resolveSessionDirectory(deps, "ses-sync-throw")).toBe("/launch");
        expect(await resolveSessionDirectory(deps, "ses-sync-throw")).toBe("/launch");

        expect(get).toHaveBeenCalledTimes(2);
        expect(subagentSessions.has("ses-sync-throw")).toBe(true);
    });

    it("stops retrying metadata after the bounded second failure", async () => {
        __sessionDirectoryTest.setRetryDelayMs(0);
        const get = mock(async () => Promise.reject(new Error("still unavailable")));
        const deps = {
            client: { session: { get } } as never,
            directory: "/launch",
            sessionDirectoryBySession: new Map<string, string>(),
            sessionMetadataReadStateBySession: new Map(),
        };

        expect(await resolveSessionDirectory(deps, "ses-unavailable")).toBe("/launch");
        expect(await resolveSessionDirectory(deps, "ses-unavailable")).toBe("/launch");
        expect(await resolveSessionDirectory(deps, "ses-unavailable")).toBe("/launch");

        expect(get).toHaveBeenCalledTimes(2);
    });

    it("does not spend the retry on a duplicate read in the same failure window", async () => {
        __sessionDirectoryTest.setRetryDelayMs(20);
        let fail = true;
        const get = mock(async () => {
            if (fail) throw new Error("temporarily unavailable");
            return { data: { directory: "/from/sdk", parentID: "ses-parent" } };
        });
        const subagentSessions = new Set<string>();
        const deps = {
            client: { session: { get } } as never,
            directory: "/launch",
            sessionDirectoryBySession: new Map<string, string>(),
            sessionMetadataReadStateBySession: new Map(),
            subagentSessions,
        };

        expect(await resolveSessionDirectory(deps, "ses-retry-next-turn")).toBe("/launch");
        expect(await resolveSessionDirectory(deps, "ses-retry-next-turn")).toBe("/launch");
        fail = false;
        await Bun.sleep(25);
        expect(await resolveSessionDirectory(deps, "ses-retry-next-turn")).toBe("/launch");

        expect(get).toHaveBeenCalledTimes(2);
        expect(subagentSessions.has("ses-retry-next-turn")).toBe(true);
    });

    it("shares a concurrent first metadata read and preserves the later retry", async () => {
        __sessionDirectoryTest.setRetryDelayMs(20);
        let fail = true;
        const get = mock(async () => {
            if (fail) throw new Error("temporarily unavailable");
            return { data: { directory: "/from/sdk", parentID: "ses-parent" } };
        });
        const subagentSessions = new Set<string>();
        const deps = {
            client: { session: { get } } as never,
            directory: "/launch",
            sessionDirectoryBySession: new Map<string, string>(),
            sessionMetadataReadStateBySession: new Map<string, SessionMetadataReadState>(),
            subagentSessions,
        };

        expect(
            await Promise.all([
                resolveSessionDirectory(deps, "ses-concurrent-retry"),
                resolveSessionDirectory(deps, "ses-concurrent-retry"),
            ]),
        ).toEqual(["/launch", "/launch"]);
        expect(get).toHaveBeenCalledTimes(1);

        fail = false;
        await Bun.sleep(25);
        expect(await resolveSessionDirectory(deps, "ses-concurrent-retry")).toBe("/launch");
        expect(get).toHaveBeenCalledTimes(2);
        expect(subagentSessions.has("ses-concurrent-retry")).toBe(true);
    });

    it("records a session with a parentID as a subagent from the same read", async () => {
        const get = mock(async ({ path }: { path: { id: string } }) => ({
            data: {
                directory: "/from/sdk",
                parentID: path.id === "ses-child" ? "ses-parent" : undefined,
            },
        }));
        const subagentSessions = new Set<string>();
        const deps = {
            client: { session: { get } } as never,
            directory: "/launch",
            sessionDirectoryBySession: new Map<string, string>(),
            subagentSessions,
        };
        await resolveSessionDirectory(deps, "ses-child");
        await resolveSessionDirectory(deps, "ses-parent");
        expect([...subagentSessions]).toEqual(["ses-child"]);
    });

    it.each<[string, (answer: PromiseWithResolvers<unknown>) => void, string]>([
        [
            "answers",
            (answer) => answer.resolve({ data: { directory: "/from/sdk", parentID: "parent" } }),
            "/from/sdk",
        ],
        ["fails", (answer) => answer.reject(new Error("gone")), "/launch"],
    ])("installs nothing from a read that %s behind its session's deletion", async (_, settle, root) => {
        const answer = Promise.withResolvers<unknown>();
        const deps = {
            client: { session: { get: () => answer.promise } } as never,
            directory: "/launch",
            sessionDirectoryBySession: new Map<string, string>(),
            sessionMetadataReadStateBySession: new Map<string, SessionMetadataReadState>(),
            subagentSessions: new Set<string>(),
        };
        const callers = [
            resolveSessionDirectory(deps, "ses-deleted"),
            resolveSessionDirectory(deps, "ses-deleted"),
        ];
        // The hook drops the state of a deleted session.
        deps.sessionMetadataReadStateBySession.delete("ses-deleted");
        settle(answer);
        expect(await Promise.all(callers)).toEqual([root, root]);
        expect(deps.sessionDirectoryBySession.size).toBe(0);
        expect(deps.sessionMetadataReadStateBySession.size).toBe(0);
        expect(deps.subagentSessions.size).toBe(0);
    });

    it.each<[string, Record<string, unknown>, string]>([
        [
            "another session's record, which counts as a failed read",
            { id: "ses-other", directory: "/other", parentID: "ses-parent" },
            "/launch",
        ],
        ["a record that names no session", { directory: "/from/sdk" }, "/from/sdk"],
    ])("reads once more behind %s, and keeps the first directory", async (_, first, root) => {
        __sessionDirectoryTest.setRetryDelayMs(0);
        const own = {
            id: "ses-own",
            projectID: "project",
            directory: "/own",
            title: "A session",
            time: { created: 5, updated: 6 },
        };
        const answers = [first, own];
        const get = mock(async () => ({ data: answers.shift() }));
        const live = createLiveSessionState();
        const deps = { ...live, client: { session: { get } } as never, directory: "/launch" };

        expect(await resolveSessionDirectory(deps, "ses-own")).toBe(root);
        expect(live.subagentSessions.size).toBe(0);
        expect(live.sessionOrigins.has("ses-own")).toBe(false);
        expect(await resolveSessionDirectory(deps, "ses-own")).toBe(root);
        expect(live.sessionOrigins.peek("ses-own")).toBe(5);
        expect(await resolveSessionDirectory(deps, "ses-own")).toBe(root);
        expect(get).toHaveBeenCalledTimes(2);
    });

    it("reads twice at the most where no answer names the session", async () => {
        __sessionDirectoryTest.setRetryDelayMs(0);
        const get = mock(async () => ({ data: { directory: "/from/sdk" } }));
        const live = createLiveSessionState();
        const deps = { ...live, client: { session: { get } } as never, directory: "/launch" };

        for (let call = 0; call < 4; call++)
            expect(await resolveSessionDirectory(deps, "ses-nameless")).toBe("/from/sdk");
        expect(get).toHaveBeenCalledTimes(2);
        expect(live.sessionOrigins.has("ses-nameless")).toBe(false);
    });

    it.each<[string, (read: PromiseWithResolvers<unknown>) => void]>([
        ["answers", (read) => read.resolve({ data: { directory: "/old", parentID: "parent" } })],
        ["fails", (read) => read.reject(new Error("gone"))],
    ])("gives the caller of an overtaken read that %s the directory of a newer one", async (_, settle) => {
        const first = Promise.withResolvers<unknown>();
        const reads = [first.promise, Promise.resolve({ data: { directory: "/new" } })];
        const live = createLiveSessionState();
        const deps = {
            ...live,
            client: { session: { get: () => reads.shift() } } as never,
            directory: "/launch",
        };
        const overtaken = resolveSessionDirectory(deps, "ses-again");
        // The hook drops the state of a deleted session, and by the next read the deletion is forgotten.
        live.sessionMetadataReadStateBySession.delete("ses-again");
        expect(await resolveSessionDirectory(deps, "ses-again")).toBe("/new");
        const state = live.sessionMetadataReadStateBySession.get("ses-again");

        settle(first);
        expect(await overtaken).toBe("/new");
        expect(live.sessionDirectoryBySession.get("ses-again")).toBe("/new");
        expect(live.sessionMetadataReadStateBySession.get("ses-again")).toBe(state);
        expect(live.subagentSessions.size).toBe(0);
    });

    it("reads and installs nothing for a session whose deletion is remembered", async () => {
        const get = mock(async () => ({
            data: { directory: "/from/sdk", parentID: "ses-parent" },
        }));
        const live = createLiveSessionState();
        live.deletedSessions.add("ses-deleted");
        const deps = { ...live, client: { session: { get } } as never, directory: "/launch" };

        expect(await resolveSessionDirectory(deps, "ses-deleted")).toBe("/launch");
        expect(get).not.toHaveBeenCalled();
        expect(live.sessionDirectoryBySession.size).toBe(0);
        expect(live.sessionMetadataReadStateBySession.size).toBe(0);
    });

    it("keeps the first pin when concurrent first-time callers finish in the other order", async () => {
        let settleSlow: ((value: { data: { directory: string } }) => void) | undefined;
        let calls = 0;
        const get = mock(() => {
            calls += 1;
            if (calls === 1) {
                return new Promise<{ data: { directory: string } }>((resolve) => {
                    settleSlow = resolve;
                });
            }
            return Promise.resolve({ data: { directory: "/from/sdk" } });
        });
        const deps = {
            client: { session: { get } } as never,
            directory: "/launch",
            sessionDirectoryBySession: new Map<string, string>(),
        };
        const slow = resolveSessionDirectory(deps, "ses-race");
        const fast = await resolveSessionDirectory(deps, "ses-race");
        expect(fast).toBe("/from/sdk");
        settleSlow?.({ data: { directory: "/other/root" } });
        expect(await slow).toBe("/from/sdk");
        expect(deps.sessionDirectoryBySession.get("ses-race")).toBe("/from/sdk");
    });

    it("asks again for a caller that asked while a briefer one's question was out, where that one failed", async () => {
        const tree = checkoutTree();
        const asked: unknown[] = [];
        let answer = Promise.withResolvers<boolean>();
        const deps = {
            directory: tree.below,
            sessionDirectoryBySession: new Map<string, string>(),
            projectRootBySession: createLiveSessionState().projectRootBySession,
            isFolderUsed: (_session: string, _folder: string, forMs?: number) => {
                asked.push(forMs);
                return answer.promise;
            },
        };
        const absent = new Error("absent");
        try {
            answer.reject(absent);
            await resolveSessionDirectory(deps, "ses-asked");
            expect(() => answeredSessionRoot(deps, "ses-asked")).toThrow(absent);
            // A poll asks briefly, and a message asks for itself before the poll's question fails.
            answer = Promise.withResolvers<boolean>();
            askRootAgain(deps, "ses-asked", FOLDER_ASK_BRIEFLY_MS);
            const polled = resolveSessionDirectory(deps, "ses-asked");
            askRootAgain(deps, "ses-asked");
            answer.reject(absent);
            await polled;
            answer = Promise.withResolvers<boolean>();
            answer.resolve(true);
            await resolveSessionDirectory(deps, "ses-asked");
            expect(asked).toEqual([undefined, 1_000, 5_000]);
            expect(answeredSessionRoot(deps, "ses-asked")).toBe(tree.below);
        } finally {
            tree.remove();
        }
    });

    it("uses the launch directory when no client is available", async () => {
        expect(await resolveSessionDirectory({ directory: "/launch" }, "ses-none")).toBe("/launch");
        expect(knownSessionDirectory({}, "ses-none")).toBe(process.cwd());
    });
});

describe("the question of its folder that a session's message and a poll of its status share", () => {
    const ID = "ses-shared";
    const coded = (code: string) => Object.assign(new Error(code), { code });
    const tree = checkoutTree();
    beforeEach(() => jest.useFakeTimers());
    afterEach(() => jest.useRealTimers());
    afterAll(() => tree.remove());
    /** A session in a folder below a checkout's root, and a daemon that is absent or whose store opens `opensAt` ms from now
     * and holds a memory of the folder. `ended` names each wait that is over, `deadlines` the end of each call of the daemon.
     * `read` is what a session's first resolution reads OpenCode's record with. */
    function shared(opensAt?: number, read: SessionDirectoryDeps = {}) {
        const began = Date.now();
        const daemon = { opensAt, deadlines: [] as number[] };
        const call = async ({ timeoutMs = 0 }) => {
            daemon.deadlines.push(Date.now() - began + timeoutMs);
            if (daemon.opensAt === undefined) throw coded("ECONNREFUSED");
            if (Date.now() - began < daemon.opensAt) throw coded("storage_starting");
            return { memories: 1 };
        };
        const deps: SessionDirectoryDeps = {
            directory: tree.below,
            sessionDirectoryBySession: new Map<string, string>(),
            projectRootBySession: createLiveSessionState().projectRootBySession,
            isFolderUsed: folderUse({ call } as never),
            ...read,
        };
        const ended: string[] = [];
        const resolves = (who: string, own = deps) =>
            void resolveSessionDirectory(own, ID).then(() => ended.push(who));
        const poll = () => {
            askRootAgain(deps, ID, FOLDER_ASK_BRIEFLY_MS);
            resolves("poll", { ...deps, waitsFor: FOLDER_ASK_BRIEFLY_MS });
        };
        /** Steps the timers through `ms`, with the turns between that a try of the question takes. */
        const pass = async (ms: number) => {
            for (let step = 0; step < ms; step += 50) {
                jest.advanceTimersByTime(50);
                for (let turn = 0; turn < 100; turn++) await Promise.resolve();
            }
        };
        return { daemon, deps, ended, resolves, poll, pass };
    }

    it("asks for the five seconds that a message asked for where a poll asks again behind it", async () => {
        const { daemon, deps, ended, resolves, poll, pass } = shared();
        await resolveSessionDirectory(deps, ID);
        daemon.opensAt = 3_000;
        askRootAgain(deps, ID);
        poll();
        await pass(200);
        resolves("message");
        await pass(1_100);
        expect(ended).toEqual(["poll"]);
        await pass(2_000);
        expect(ended).toEqual(["poll", "message"]);
        expect(answeredSessionRoot(deps, ID)).toBe(tree.below);
    });

    it("ends a message's wait at its five seconds while polls keep joining, and asks the daemon no longer", async () => {
        const { daemon, ended, resolves, poll, pass } = shared(Number.POSITIVE_INFINITY);
        resolves("message");
        for (let at = 900; at < 5_000; at += 900) {
            await pass(900);
            poll();
        }
        await pass(450);
        expect(ended).not.toContain("message");
        await pass(100);
        expect(ended).toContain("message");
        expect(Math.max(...daemon.deadlines)).toBe(5_000);
    });

    it("ends a poll's wait at its one second while the question goes on for a message, which its answer serves", async () => {
        const { deps, ended, resolves, poll, pass } = shared(3_000);
        resolves("message");
        await pass(200);
        poll();
        await pass(950);
        expect(ended).toEqual([]);
        await pass(100);
        expect(ended).toEqual(["poll"]);
        await pass(2_000);
        expect(ended).toEqual(["poll", "message"]);
        expect(answeredSessionRoot(deps, ID)).toBe(tree.below);
    });

    it("serves a message by its answer where a poll's second ended in the first read of the session's record, which both share", async () => {
        const get = async () => ({ data: { directory: tree.below } });
        const states = new Map<string, SessionMetadataReadState>();
        const read = {
            client: { session: { get } } as never,
            sessionMetadataReadStateBySession: states,
        };
        const { deps, ended, resolves, poll, pass } = shared(3_000, read);
        resolves("message");
        await pass(200);
        poll();
        await pass(3_000);
        expect(ended).toEqual(["poll", "message"]);
        expect(answeredSessionRoot(deps, ID)).toBe(tree.below);
    });
});
