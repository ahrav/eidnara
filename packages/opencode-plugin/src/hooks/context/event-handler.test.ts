/// <reference types="bun-types" />

import { afterEach, beforeEach, describe, expect, it, spyOn } from "bun:test";
import { existsSync, mkdirSync, mkdtempSync, rmSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";

import {
    generateMessageId,
    injectCompactionMarker,
} from "../../features/context/compaction-marker";
import {
    applyStickySnapshotCache,
    resetSidebarSnapshotCache,
} from "../../plugin/sidebar-snapshot-cache";
import { BoundedSessionMap } from "../../shared/bounded-session-map";
import { _resetHarnessForTesting, setHarness } from "../../shared/harness";
import * as logger from "../../shared/logger";
import { createModelLimits, type ModelLimits } from "../../shared/models-dev-cache";
import type { SidebarSnapshot } from "../../shared/rpc-types";
import { Database } from "../../shared/sqlite";
import { closeQuietly } from "../../shared/sqlite-helpers";
import { closeCompactionMarkerConnection, MARKER_SUMMARY_TEXT } from "./compaction-marker-manager";
import {
    type ContextUsageEntry,
    createEventHandler,
    type EventHandlerDeps,
    isOlderThanNewestResponse,
} from "./event-handler";
import { DEFAULT_CONTEXT_LIMIT, resolveContextLimit } from "./event-resolvers";
import { createLiveSessionState, MAX_TRACKED_SESSIONS, recordSession } from "./live-session-state";
import { closeReadOnlySessionDb } from "./read-session-db";
import type { RawMessage } from "./read-session-raw";
import { buildTrueRawTokenIndex } from "./read-session-true-raw-tokens";

const SESSION = "ses-1";
const RETAINED_ID = generateMessageId(1_002, 0n, "retained");

const ZERO_SNAPSHOT: SidebarSnapshot = {
    sessionId: SESSION,
    usagePercentage: 0,
    inputTokens: 0,
    contextLimit: 0,
    systemPromptTokens: 0,
    history_segmentCount: 0,
    memoryCount: 0,
    pendingOpsCount: 0,
    history_summarizerRunning: false,
    history_segmentInProgress: false,
    cacheTtl: "5m",
    lastTransformError: null,
    projectIdentity: null,
    history_segmentTokens: 0,
    factTokens: 0,
    memoryTokens: 0,
    docsTokens: 0,
    profileTokens: 0,
    conversationTokens: 0,
    toolCallTokens: 0,
    toolDefinitionTokens: 0,
    executeThreshold: 65,
    executeThresholdClamped: false,
    newWorkTokens: 0,
    totalInputTokens: 0,
    memoryState: null,
    compaction_enabled: true,
};

const originalXdgDataHome = process.env.XDG_DATA_HOME;
let dataHome: string;

function openCodeDb(): Database {
    return new Database(join(dataHome, "opencode", "opencode.db"));
}

function insertMessage(db: Database, id: string, role: string, timeCreated: number): void {
    db.prepare(
        "INSERT INTO message (id, session_id, time_created, time_updated, data) VALUES (?, ?, ?, ?, ?)",
    ).run(id, SESSION, timeCreated, timeCreated, JSON.stringify({ role }));
}

function rowCounts(): { messages: number; parts: number } {
    const db = openCodeDb();
    try {
        const messages = db.prepare("SELECT COUNT(*) AS n FROM message").get() as { n: number };
        const parts = db.prepare("SELECT COUNT(*) AS n FROM part").get() as { n: number };
        return { messages: messages.n, parts: parts.n };
    } finally {
        closeQuietly(db);
    }
}

function injectPluginMarker(): void {
    const injected = injectCompactionMarker({
        sessionId: SESSION,
        endOrdinal: 2,
        endMessageId: RETAINED_ID,
        summaryText: MARKER_SUMMARY_TEXT,
        directory: dataHome,
    });
    expect(injected).not.toBeNull();
    expect(rowCounts()).toEqual({ messages: 3, parts: 2 });
}

interface Harness {
    deps: EventHandlerDeps & { modelLimits: ModelLimits };
    calls: {
        cache: string[];
        deleted: Array<{ sessionId: string; directory?: string }>;
    };
    handle: (type: string, properties?: unknown) => Promise<void>;
}

function buildHarness(): Harness {
    const calls: Harness["calls"] = { cache: [], deleted: [] };
    const deps = {
        contextUsageMap: new BoundedSessionMap<ContextUsageEntry>(8),
        modelLimits: createModelLimits(),
        internalChildSessions: new Set<string>(),
        subagentSessions: new Set<string>(),
        sessionOrigins: new BoundedSessionMap<string | number>(8),
        deletedSessions: new Set<string>(),
        onSessionCacheInvalidated: (id) => calls.cache.push(id),
        onSessionDeleted: (sessionId, directory) => calls.deleted.push({ sessionId, directory }),
    } satisfies EventHandlerDeps as Harness["deps"];
    const handler = createEventHandler(deps);
    return {
        deps,
        calls,
        handle: (type, properties) => handler({ event: { type, properties } }),
    };
}

function sessionCreated(id: string, parentID: string, title?: string): unknown {
    return { info: { id, parentID, title } };
}

function assistantUpdated(tokens: { input?: number; cache?: { read?: number; write?: number } }) {
    return {
        info: {
            role: "assistant",
            id: "msg-1",
            sessionID: SESSION,
            providerID: "no-such-provider",
            modelID: "no-such-model",
            finish: "stop",
            tokens,
        },
    };
}

beforeEach(() => {
    dataHome = mkdtempSync(join(tmpdir(), "event-handler-"));
    process.env.XDG_DATA_HOME = dataHome;
    mkdirSync(join(dataHome, "opencode"), { recursive: true });
    const db = openCodeDb();
    db.exec("PRAGMA journal_mode=WAL");
    db.exec(
        "CREATE TABLE message (id TEXT PRIMARY KEY, session_id TEXT, time_created INTEGER, time_updated INTEGER, data TEXT)",
    );
    db.exec(
        "CREATE TABLE part (id TEXT PRIMARY KEY, message_id TEXT, session_id TEXT, time_created INTEGER, time_updated INTEGER, data TEXT)",
    );
    insertMessage(db, generateMessageId(1_000, 0n, "boundary"), "user", 1_000);
    insertMessage(db, RETAINED_ID, "assistant", 1_002);
    closeQuietly(db);
    setHarness("opencode");
});

afterEach(() => {
    closeCompactionMarkerConnection();
    closeReadOnlySessionDb();
    _resetHarnessForTesting();
    resetSidebarSnapshotCache();
    process.env.XDG_DATA_HOME = originalXdgDataHome;
    rmSync(dataHome, { recursive: true, force: true, maxRetries: 10, retryDelay: 100 });
});

describe("createEventHandler — session.created", () => {
    it("tracks an eidnara- titled child in both sets, a plain child as a subagent only, and a root session in neither", async () => {
        const { deps, handle } = buildHarness();
        await handle(
            "session.created",
            sessionCreated("child-1", "parent-1", "eidnara-context_researcher"),
        );
        await handle("session.created", sessionCreated("child-2", "parent-1", "Research task"));
        await handle("session.created", sessionCreated("root-1", "", "eidnara-root"));

        expect(deps.internalChildSessions?.has("child-1")).toBe(true);
        expect(deps.subagentSessions?.has("child-1")).toBe(true);
        expect(deps.subagentSessions?.has("child-2")).toBe(true);
        expect(deps.internalChildSessions?.has("child-2")).toBe(false);
        expect(deps.subagentSessions?.size).toBe(2);
        expect(deps.internalChildSessions?.size).toBe(1);
    });

    // Rejects a line that names the title: an agent writes that of a subagent that it starts, and the log would keep it.
    it("names no title in the log of an internal child", async () => {
        const debug = spyOn(logger.sessionLog, "debug").mockImplementation(() => {});
        try {
            const { handle } = buildHarness();
            const created = sessionCreated("child-1", "parent-1", "eidnara-made up words");
            await handle("session.created", created);
            const ofChild = debug.mock.calls.filter(([session]) => session === "child-1");
            expect(ofChild.length).toBeGreaterThan(0);
            expect(JSON.stringify(debug.mock.calls)).not.toContain("made up words");
        } finally {
            debug.mockRestore();
        }
    });

    it("keeps only the newest 1000 children in each set", async () => {
        const { deps, handle } = buildHarness();
        await handle("session.created", sessionCreated("child-0", "parent-1", "eidnara-0"));
        for (let i = 1; i <= 1000; i++) {
            await handle(
                "session.created",
                sessionCreated(`child-${i}`, "parent-1", `eidnara-${i}`),
            );
        }

        expect(deps.subagentSessions?.size).toBe(1000);
        expect(deps.internalChildSessions?.size).toBe(1000);
        expect(deps.subagentSessions?.has("child-0")).toBe(false);
        expect(deps.internalChildSessions?.has("child-0")).toBe(false);
        expect(deps.subagentSessions?.has("child-1")).toBe(true);
        expect(deps.subagentSessions?.has("child-1000")).toBe(true);
    });
});

describe("createEventHandler: a session's record", () => {
    it.each([
        "session.created",
        "session.updated",
    ])("%s tells every reader of a parent, but not of another session's nor of a deleted one's", async (type) => {
        const { deps, handle } = buildHarness();
        const info = { id: "child-1", parentID: "parent-1", title: "eidnara-x" };
        const recorded = () => [
            deps.sessionOrigins?.peek(info.id),
            deps.subagentSessions?.has(info.id),
            deps.internalChildSessions?.has(info.id),
        ];

        await handle(type, { sessionID: "other", info });
        deps.deletedSessions?.add(info.id);
        await handle(type, { sessionID: info.id, info });
        expect(recorded()).toEqual([undefined, false, false]);

        deps.deletedSessions?.delete(info.id);
        await handle(type, { sessionID: info.id, info });
        expect(recorded()).toEqual(["parent-1", true, true]);
    });

    it.each([
        ["Review the change", "eidnara-review", false],
        ["eidnara-review", "Review the change", true],
    ])("lets the first title, %s, say what the child is, and not %s behind it", async (first, later, internal) => {
        const { deps, handle } = buildHarness();
        const titled = (title: string) => ({
            sessionID: "child-1",
            info: { id: "child-1", parentID: "parent-1", title },
        });
        await handle("session.created", titled(first));
        // The map of the harness holds eight, so the child's own record is gone from it.
        for (let index = 0; index < 8; index++) {
            const id = `root-${index}`;
            const time = { created: 1, updated: 1 };
            const root = { id, projectID: "project", directory: "/project", title: "Root", time };
            await handle("session.created", { sessionID: id, info: root });
        }
        expect(deps.sessionOrigins?.peek("child-1")).toBeUndefined();
        await handle("session.updated", titled(later));
        expect(deps.internalChildSessions?.has("child-1")).toBe(internal);
        expect(deps.subagentSessions?.has("child-1")).toBe(true);
    });

    it("forgets the child that was seen longest ago, in every store", async () => {
        const live = createLiveSessionState();
        const see = (id: string) =>
            recordSession(live, id, { id, parentID: "parent-1", title: "eidnara-review" });
        const known = (id: string) => [
            live.sessionOrigins.peek(id),
            live.subagentSessions.has(id),
            live.internalChildSessions.has(id),
        ];
        for (let index = 0; index < MAX_TRACKED_SESSIONS; index++) see(`child-${index}`);
        see("child-0");
        see("one-more");
        expect(known("child-0")).toEqual(["parent-1", true, true]);
        expect(known("child-1")).toEqual([undefined, false, false]);
    });
});

describe("createEventHandler — message.updated", () => {
    it("drops a user message's cached token estimate so a same-length edit is re-counted", async () => {
        const { handle } = buildHarness();
        const before = "hello hello hello hello hello hello hello hello";
        const after = "h3ll0 w0rld xyzq !!@@ ##$$ %%^^ &&** (())[]{}<>";
        expect(after.length).toBe(before.length);
        const options = {
            providerShapeVersion: "opencode-v1" as const,
            cacheNamespace: `${SESSION}:event-handler-test`,
        };
        const message = (text: string): RawMessage => ({
            id: "msg-user-1",
            role: "user",
            // A versioned part fingerprints by type, version, and byte length, so an edit that keeps all three reuses the cached estimate.
            parts: [{ type: "text", text, version: 1 }],
            ordinal: 1,
        });

        const first = buildTrueRawTokenIndex(SESSION, [message(before)], options).tokenForOrdinal(
            1,
        );
        const recounted = buildTrueRawTokenIndex(SESSION, [message(after)], options);
        expect(recounted.tokenForOrdinal(1)).toBe(first);

        await handle("message.updated", {
            info: { role: "user", id: "msg-user-1", sessionID: SESSION },
        });

        const fresh = buildTrueRawTokenIndex(SESSION, [message(after)], options).tokenForOrdinal(1);
        expect(fresh).not.toBe(first);
    });

    it("records inputTokens and a percentage against the resolved context limit", async () => {
        const { deps, handle } = buildHarness();
        await handle(
            "message.updated",
            assistantUpdated({ input: 1_000, cache: { read: 30_000, write: 1_000 } }),
        );

        const entry = deps.contextUsageMap.get(SESSION);
        expect(entry).toBeDefined();
        expect(entry?.usage.inputTokens).toBe(32_000);
        expect(entry?.hasUsageTokens).toBe(true);
        const limit = resolveContextLimit("no-such-provider", "no-such-model", undefined);
        expect(limit).toBe(DEFAULT_CONTEXT_LIMIT);
        expect(entry?.usage.percentage).toBeCloseTo((32_000 / limit) * 100, 6);
    });

    it("records the percentage against the limit that OpenCode gives the model in this directory", async () => {
        const { deps, handle } = buildHarness();
        deps.modelLimits.table = new Map([
            ["no-such-provider/no-such-model", { contextLimit: 64_000 }],
        ]);
        await handle("message.updated", assistantUpdated({ input: 32_000 }));
        expect(deps.contextUsageMap.get(SESSION)?.usage.percentage).toBe(50);
    });

    describe("while the first answer's refresh of the limits is under way", () => {
        const answered = (id: string, input: number) => {
            const { info } = assistantUpdated({ input });
            return { info: { ...info, id } };
        };
        /** The first answer has come, and OpenCode has not named the limits yet. */
        async function waiting() {
            const { deps, handle } = buildHarness();
            const metadata = Promise.withResolvers<unknown>();
            deps.client = { config: { providers: () => metadata.promise } };
            const first = handle("message.updated", answered("msg-1", 32_000));
            // The handler is through before the limits are there.
            expect(await Promise.race([first.then(() => "done"), Bun.sleep(50)])).toBe("done");
            const usage = deps.contextUsageMap.get(SESSION)?.usage;
            expect(usage).toEqual({ percentage: 25, inputTokens: 32_000 });
            return {
                deps,
                handle,
                usage,
                release: async () => {
                    const models = { "no-such-model": { limit: { context: 64_000 } } };
                    const providers = [{ id: "no-such-provider", models }];
                    metadata.resolve({ data: { providers } });
                    await Bun.sleep(0);
                },
            };
        }

        it("counts the share anew once they are there, in an object of its own", async () => {
            const { deps, usage, release } = await waiting();
            await release();
            const now = deps.contextUsageMap.get(SESSION)?.usage;
            expect(now).toEqual({ percentage: 50, inputTokens: 32_000 });
            // A pass that holds the earlier object keeps what it has read.
            expect(usage?.percentage).toBe(25);
        });

        it("counts every other session anew as well, the one that a poll recovered among them", async () => {
            const { deps, handle, release } = await waiting();
            const { info } = answered("msg-2", 16_000);
            await handle("message.updated", { info: { ...info, sessionID: "ses-beside" } });
            const model = { providerID: "no-such-provider", modelID: "no-such-model" };
            const recovered = {
                usage: { percentage: 6.25, inputTokens: 8_000 },
                updatedAt: 1,
                model,
            };
            deps.contextUsageMap.set("ses-recovered", recovered);
            const noModel = { usage: { percentage: 1, inputTokens: 8_000 }, updatedAt: 1 };
            deps.contextUsageMap.set("ses-without-model", noModel);
            await release();
            const shares = ["ses-beside", "ses-recovered", "ses-without-model"].map(
                (session) => deps.contextUsageMap.peek(session)?.usage.percentage,
            );
            expect(shares).toEqual([25, 12.5, 1]);
        });

        it("counts nothing anew where OpenCode names no limits", async () => {
            const { deps, handle } = buildHarness();
            deps.client = { config: { providers: async () => ({ data: { providers: [] } }) } };
            await handle("message.updated", answered("msg-1", 32_000));
            const usage = deps.contextUsageMap.get(SESSION)?.usage;
            await Bun.sleep(0);
            expect(deps.contextUsageMap.get(SESSION)?.usage).toBe(usage as never);
        });

        it("leaves a newer answer", async () => {
            const { deps, handle, release } = await waiting();
            await handle("message.updated", answered("msg-2", 48_000));
            await release();
            const entry = deps.contextUsageMap.get(SESSION);
            expect([entry?.messageID, entry?.usage.inputTokens]).toEqual(["msg-2", 48_000]);
        });

        it.each([
            ["session.compacted", { sessionID: SESSION }],
            ["message.removed", { sessionID: SESSION, messageID: "msg-1" }],
            ["session.deleted", { info: { id: SESSION } }],
        ])("brings nothing back behind %s", async (type, properties) => {
            const { deps, handle, release } = await waiting();
            await handle(type, properties);
            await release();
            expect(deps.contextUsageMap.get(SESSION)).toBeUndefined();
        });
    });

    it("retains the reported cache counts beside the summed input, including genuine zeros", async () => {
        const { deps, handle } = buildHarness();
        await handle(
            "message.updated",
            assistantUpdated({ input: 1_000, cache: { read: 30_000, write: 1_000 } }),
        );
        expect(deps.contextUsageMap.get(SESSION)?.usage.cache).toEqual({
            readTokens: 30_000,
            writeTokens: 1_000,
        });

        await handle(
            "message.updated",
            assistantUpdated({ input: 2_000, cache: { read: 0, write: 0 } }),
        );
        expect(deps.contextUsageMap.get(SESSION)?.usage.cache).toEqual({
            readTokens: 0,
            writeTokens: 0,
        });

        await handle("message.updated", assistantUpdated({ input: 3_000 }));
        expect(deps.contextUsageMap.get(SESSION)?.usage.cache).toBeUndefined();
    });

    it("keeps the newest response's cache counts when an older response is updated", async () => {
        const { deps, handle } = buildHarness();
        const newest = assistantUpdated({ input: 1_000, cache: { read: 30_000, write: 500 } });
        newest.info.id = "msg-9";
        await handle("message.updated", newest);

        const older = assistantUpdated({ input: 1_000, cache: { read: 7, write: 7 } });
        older.info.id = "msg-3";
        await handle("message.updated", older);
        expect(deps.contextUsageMap.get(SESSION)?.usage).toMatchObject({
            inputTokens: 31_500,
            cache: { readTokens: 30_000, writeTokens: 500 },
        });
    });

    it("records nothing when the update carries no usage tokens", async () => {
        const { deps, handle } = buildHarness();
        await handle("message.updated", assistantUpdated({ input: 0 }));

        expect(deps.contextUsageMap.has(SESSION)).toBe(false);
    });

    it("keeps the newest response's usage when an older response is updated", async () => {
        const { deps, handle } = buildHarness();
        const updated = assistantUpdated({ input: 40_000 });
        updated.info.id = "msg-9";
        await handle("message.updated", updated);

        const older = assistantUpdated({ input: 5_000 });
        older.info.id = "msg-3";
        await handle("message.updated", older);
        expect(deps.contextUsageMap.get(SESSION)?.usage.inputTokens).toBe(40_000);
        expect(deps.contextUsageMap.get(SESSION)?.messageID).toBe("msg-9");

        const newer = assistantUpdated({ input: 41_000 });
        newer.info.id = "msg-9";
        await handle("message.updated", newer);
        expect(deps.contextUsageMap.get(SESSION)?.usage.inputTokens).toBe(41_000);
    });

    it("uses the newest persisted response as the reference when the usage map is empty", async () => {
        const db = openCodeDb();
        try {
            db.prepare(
                "INSERT INTO message (id, session_id, time_created, time_updated, data) VALUES (?, ?, ?, ?, ?)",
            ).run(
                "msg-9",
                SESSION,
                9_000,
                9_000,
                JSON.stringify({
                    role: "assistant",
                    providerID: "no-such-provider",
                    modelID: "no-such-model",
                    tokens: { input: 40_000, output: 10, cache: { read: 0, write: 0 } },
                }),
            );
        } finally {
            closeQuietly(db);
        }
        const { deps, handle } = buildHarness();

        const older = assistantUpdated({ input: 5_000 });
        older.info.id = "msg-3";
        await handle("message.updated", older);
        expect(deps.contextUsageMap.has(SESSION)).toBe(false);

        const newest = assistantUpdated({ input: 40_500 });
        newest.info.id = "msg-9";
        await handle("message.updated", newest);
        expect(deps.contextUsageMap.get(SESSION)?.usage.inputTokens).toBe(40_500);
    });

    it("keeps a usage entry across later events; residency is bounded by session count, not age", async () => {
        const { deps, handle } = buildHarness();
        const twoHoursAgo = Date.now() - 2 * 60 * 60 * 1000;
        deps.contextUsageMap.set("old", {
            usage: { percentage: 1, inputTokens: 1 },
            updatedAt: twoHoursAgo,
            messageID: "msg-old",
        });

        await handle("session.error", { sessionID: "other", error: { message: "nope" } });

        expect(deps.contextUsageMap.get("old")?.messageID).toBe("msg-old");
    });
});

describe("createEventHandler — message.removed", () => {
    it("invalidates session caches and removes the plugin marker", async () => {
        injectPluginMarker();
        const { calls, handle } = buildHarness();

        await handle("message.removed", { sessionID: SESSION, messageID: RETAINED_ID });

        expect(calls.cache).toEqual([SESSION]);
        expect(rowCounts()).toEqual({ messages: 2, parts: 0 });
    });

    it("drops the live usage and sticky snapshot only when the response they came from is removed", async () => {
        const { deps, handle } = buildHarness();
        await handle("message.updated", assistantUpdated({ input: 1_000 }));
        expect(deps.contextUsageMap.get(SESSION)?.messageID).toBe("msg-1");
        const scope = { sessionId: SESSION, directory: "/repo", modelKey: "p/m" };
        applyStickySnapshotCache(scope, { ...ZERO_SNAPSHOT, inputTokens: 1_000 });

        // Removing some other message, such as a plugin notification row, leaves both intact.
        await handle("message.removed", { sessionID: SESSION, messageID: "msg-other" });
        expect(deps.contextUsageMap.get(SESSION)?.usage.inputTokens).toBe(1_000);
        expect(
            applyStickySnapshotCache(scope, { ...ZERO_SNAPSHOT, history_segmentInProgress: true })
                .inputTokens,
        ).toBe(1_000);

        await handle("message.removed", { sessionID: SESSION, messageID: "msg-1" });
        expect(deps.contextUsageMap.has(SESSION)).toBe(false);
        expect(
            applyStickySnapshotCache(scope, { ...ZERO_SNAPSHOT, history_segmentInProgress: true })
                .inputTokens,
        ).toBe(0);
    });

    it("reports the preceding persisted response's model when the newest response is removed", async () => {
        const db = openCodeDb();
        try {
            db.prepare(
                "INSERT INTO message (id, session_id, time_created, time_updated, data) VALUES (?, ?, ?, ?, ?)",
            ).run(
                "msg-0",
                SESSION,
                500,
                500,
                JSON.stringify({
                    role: "assistant",
                    providerID: "earlier-provider",
                    modelID: "earlier-model",
                    tokens: { input: 8_000, output: 10, cache: { read: 0, write: 0 } },
                }),
            );
        } finally {
            closeQuietly(db);
        }
        const removed: Array<[string, { providerID: string; modelID: string } | undefined]> = [];
        const { deps, handle } = buildHarness();
        deps.onNewestResponseRemoved = (sessionId, model) => removed.push([sessionId, model]);

        await handle("message.updated", assistantUpdated({ input: 40_000 }));
        // A three-hour-old entry survives unrelated events; removing an older message preserves newest-response tracking.
        const entry = deps.contextUsageMap.get(SESSION);
        if (entry) entry.updatedAt = Date.now() - 3 * 60 * 60 * 1000;
        await handle("session.error", { sessionID: "other", error: { message: "nope" } });
        await handle("message.removed", { sessionID: SESSION, messageID: "msg-00" });
        expect(removed).toEqual([]);

        await handle("message.removed", { sessionID: SESSION, messageID: "msg-1" });
        expect(removed).toEqual([
            [SESSION, { providerID: "earlier-provider", modelID: "earlier-model" }],
        ]);
    });

    function insertAssistantRow(
        id: string,
        timeCreated: number,
        model: { providerID: string; modelID: string },
        inputTokens: number,
    ): void {
        const db = openCodeDb();
        try {
            db.prepare(
                "INSERT INTO message (id, session_id, time_created, time_updated, data) VALUES (?, ?, ?, ?, ?)",
            ).run(
                id,
                SESSION,
                timeCreated,
                timeCreated,
                JSON.stringify({
                    role: "assistant",
                    ...model,
                    tokens: { input: inputTokens, output: 0, cache: { read: 0, write: 0 } },
                }),
            );
        } finally {
            closeQuietly(db);
        }
    }

    function deleteRow(id: string): void {
        const db = openCodeDb();
        try {
            db.prepare("DELETE FROM message WHERE id = ?").run(id);
        } finally {
            closeQuietly(db);
        }
    }

    const FIRST_MODEL = { providerID: "no-such-provider", modelID: "no-such-model" };
    const NEXT_MODEL = { providerID: "next-provider", modelID: "next-model" };

    it("reverts the live model when a newer zero-usage response is removed, keeping the usage entry", async () => {
        const removed: Array<[string, { providerID: string; modelID: string } | undefined]> = [];
        const { deps, handle } = buildHarness();
        deps.onNewestResponseRemoved = (sessionId, model) => removed.push([sessionId, model]);

        insertAssistantRow("msg-1", 500, FIRST_MODEL, 40_000);
        await handle("message.updated", assistantUpdated({ input: 40_000 }));
        insertAssistantRow("msg-2", 600, NEXT_MODEL, 0);
        await handle("message.updated", {
            info: {
                role: "assistant",
                id: "msg-2",
                sessionID: SESSION,
                ...NEXT_MODEL,
                tokens: { input: 0 },
            },
        });
        expect(deps.contextUsageMap.get(SESSION)?.messageID).toBe("msg-1");
        expect(deps.contextUsageMap.get(SESSION)?.newestResponseID).toBe("msg-2");

        deleteRow("msg-2");
        await handle("message.removed", { sessionID: SESSION, messageID: "msg-2" });

        expect(removed).toEqual([[SESSION, FIRST_MODEL]]);
        expect(deps.contextUsageMap.get(SESSION)?.messageID).toBe("msg-1");
        expect(deps.contextUsageMap.get(SESSION)?.newestResponseID).toBeUndefined();
    });

    it("keeps the newest response through the updates and the removal of a compaction's summary", async () => {
        const removed: unknown[] = [];
        const { deps, handle } = buildHarness();
        deps.onNewestResponseRemoved = (sessionId, model) => removed.push([sessionId, model]);
        insertAssistantRow("msg-1", 500, FIRST_MODEL, 40_000);
        await handle("message.updated", assistantUpdated({ input: 40_000 }));
        const entry = structuredClone(deps.contextUsageMap.get(SESSION));
        expect(entry?.messageID).toBe("msg-1");

        for (const input of [0, 900])
            await handle("message.updated", {
                info: {
                    role: "assistant",
                    id: "msg-2",
                    sessionID: SESSION,
                    summary: true,
                    ...NEXT_MODEL,
                    tokens: { input },
                },
            });
        expect(deps.contextUsageMap.get(SESSION)).toEqual(entry);
        await handle("message.removed", { sessionID: SESSION, messageID: "msg-2" });
        expect(deps.contextUsageMap.get(SESSION)?.usage).toEqual(entry?.usage);
        expect(removed).toEqual([[SESSION, FIRST_MODEL]]);
        expect(isOlderThanNewestResponse(deps.contextUsageMap, SESSION, "msg-1")).toBe(false);
    });

    it("treats an edit to the usage response as older while a newer zero-usage response exists", async () => {
        const { deps, handle } = buildHarness();

        insertAssistantRow("msg-1", 500, FIRST_MODEL, 40_000);
        await handle("message.updated", assistantUpdated({ input: 40_000 }));
        insertAssistantRow("msg-2", 600, NEXT_MODEL, 0);
        await handle("message.updated", {
            info: {
                role: "assistant",
                id: "msg-2",
                sessionID: SESSION,
                ...NEXT_MODEL,
                tokens: { input: 0 },
            },
        });

        // In memory: the tracked newest response is msg-2, so msg-1 is older.
        expect(isOlderThanNewestResponse(deps.contextUsageMap, SESSION, "msg-1")).toBe(true);
        expect(isOlderThanNewestResponse(deps.contextUsageMap, SESSION, "msg-2")).toBe(false);
        // After a restart the map is empty and the database answers the same way.
        deps.contextUsageMap.delete(SESSION);
        expect(isOlderThanNewestResponse(deps.contextUsageMap, SESSION, "msg-1")).toBe(true);

        // A late edit to msg-1 cannot re-establish it as the usage source.
        await handle("message.updated", assistantUpdated({ input: 41_000 }));
        expect(deps.contextUsageMap.has(SESSION)).toBe(false);
    });
});

describe("createEventHandler — session.compacted", () => {
    it("removes the plugin marker and invalidates the session cache", async () => {
        injectPluginMarker();
        const { calls, handle } = buildHarness();

        await handle("session.compacted", { sessionID: SESSION });

        expect(calls.cache).toEqual([SESSION]);
        expect(rowCounts()).toEqual({ messages: 2, parts: 0 });
    });

    it("drops the pre-compaction live usage and sticky snapshot", async () => {
        const { deps, handle } = buildHarness();
        await handle("message.updated", assistantUpdated({ input: 90_000 }));
        const scope = { sessionId: SESSION, directory: "/repo", modelKey: "p/m" };
        applyStickySnapshotCache(scope, { ...ZERO_SNAPSHOT, inputTokens: 90_000 });

        await handle("session.compacted", { sessionID: SESSION });

        expect(deps.contextUsageMap.has(SESSION)).toBe(false);
        expect(
            applyStickySnapshotCache(scope, { ...ZERO_SNAPSHOT, history_segmentInProgress: true })
                .inputTokens,
        ).toBe(0);
    });
});

describe("createEventHandler: a request that was too long", () => {
    it("writes a fact for it, and none for another error", async () => {
        const facts = spyOn(logger, "logFact");
        try {
            const { handle } = buildHarness();
            await handle("session.error", { sessionID: SESSION, error: { message: "boom" } });
            expect(facts).not.toHaveBeenCalled();
            const message = "prompt is too long: 210000 tokens > 200000 maximum";
            await handle("session.error", { sessionID: SESSION, error: { message } });
            expect(facts.mock.calls).toEqual([["overflow", { reported_limit: 200_000 }, SESSION]]);
        } finally {
            facts.mockRestore();
        }
    });
});

describe("createEventHandler: the end of a turn", () => {
    it("reports an idle session and a stop by the user, and no other error", async () => {
        const { deps, handle } = buildHarness();
        const over: string[] = [];
        deps.onTurnOver = (sessionId) => over.push(sessionId);
        const error = (name: string) => ({ sessionID: SESSION, error: { name, data: {} } });
        await handle("session.error", error("APIError"));
        await handle("session.compacted", { sessionID: SESSION });
        expect(over).toEqual([]);
        await handle("session.error", error("MessageAbortedError"));
        await handle("session.idle", { sessionID: SESSION });
        expect(over).toEqual([SESSION, SESSION]);
    });

    it("reports a message of the user ahead of the end of its turn, though nobody waits for either", async () => {
        const { deps, handle } = buildHarness();
        const told: string[] = [];
        deps.onPromptShown = (_, messageId) => told.push(messageId);
        deps.onTurnOver = () => told.push("over");
        const updated = (id: string, role: string) =>
            handle("message.updated", { info: { id, role, sessionID: SESSION } });
        await Promise.all([
            updated("m-prompt", "user"),
            updated("m-answer", "assistant"),
            handle("session.idle", { sessionID: SESSION }),
        ]);
        expect(told).toEqual(["m-prompt", "over"]);
    });
});

describe("createEventHandler — session.deleted", () => {
    it("removes the marker, fires the callbacks, and drops in-memory session state", async () => {
        injectPluginMarker();
        const { deps, calls, handle } = buildHarness();
        deps.contextUsageMap.set(SESSION, {
            usage: { percentage: 10, inputTokens: 100 },
            updatedAt: Date.now(),
        });
        deps.subagentSessions?.add(SESSION);
        deps.internalChildSessions?.add(SESSION);

        await handle("session.deleted", { info: { id: SESSION, directory: "/actual/project" } });

        expect(calls.deleted).toEqual([{ sessionId: SESSION, directory: "/actual/project" }]);
        expect(calls.cache).toEqual([SESSION]);
        expect(deps.contextUsageMap.has(SESSION)).toBe(false);
        expect(deps.subagentSessions?.has(SESSION)).toBe(false);
        expect(deps.internalChildSessions?.has(SESSION)).toBe(false);
        expect(rowCounts()).toEqual({ messages: 2, parts: 0 });
    });
});

describe("createEventHandler — persistence footprint", () => {
    it("writes no context.db under the data home across every event", async () => {
        const { handle } = buildHarness();
        await handle("session.created", sessionCreated("child-1", "parent-1", "eidnara-x"));
        await handle("session.error", { sessionID: SESSION, error: { message: "boom" } });
        await handle("message.updated", assistantUpdated({ input: 10 }));
        await handle("message.removed", { sessionID: SESSION, messageID: RETAINED_ID });
        await handle("session.compacted", { sessionID: SESSION });
        await handle("session.deleted", { info: { id: SESSION } });

        expect(existsSync(join(dataHome, "eidnara", "context.db"))).toBe(false);
        expect(existsSync(join(dataHome, "opencode", "context.db"))).toBe(false);
    });
});
