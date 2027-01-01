/// <reference types="bun-types" />

import { afterEach, beforeEach, describe, expect, it, jest, mock, spyOn } from "bun:test";
import { mkdirSync, mkdtempSync, rmSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { Database } from "../../shared/sqlite";
import { closeQuietly } from "../../shared/sqlite-helpers";
import {
    clearEidnaraReduceAvailability,
    clearTodowriteAvailability,
    clearToolPermissionDenied,
    invalidateToolPermissionDenied,
    peekToolPermissionDeniedForTest,
    permissionDisabled,
    readSubagentReduceAvailability,
    reduceTakenAwayBy,
    resolveEidnaraReduceAvailability,
    resolveTodowriteAvailability,
    resolveToolPermissionDenied,
    subagentReduceAvailability,
} from "./eidnara-reduce-availability";
import { closeReadOnlySessionDb } from "./read-session-db";

describe("eidnara_reduce availability (OpenCode DB)", () => {
    const originalXdgDataHome = process.env.XDG_DATA_HOME;
    let dataHome: string | undefined;

    afterEach(() => {
        closeReadOnlySessionDb();
        if (originalXdgDataHome === undefined) delete process.env.XDG_DATA_HOME;
        else process.env.XDG_DATA_HOME = originalXdgDataHome;
        if (dataHome) rmSync(dataHome, { recursive: true, force: true });
        dataHome = undefined;
    });

    function writeOpenCodeDb(
        rows: ReadonlyArray<{ id: string; sessionId: string; timeCreated: number; tools: unknown }>,
    ): void {
        if (!dataHome) throw new Error("dataHome is unset");
        const dir = join(dataHome, "opencode");
        mkdirSync(dir, { recursive: true });
        const db = new Database(join(dir, "opencode.db"));
        try {
            db.exec(
                "CREATE TABLE message (id TEXT PRIMARY KEY, session_id TEXT, time_created INTEGER, time_updated INTEGER, data TEXT)",
            );
            const insert = db.prepare(
                "INSERT INTO message (id, session_id, time_created, time_updated, data) VALUES (?, ?, ?, ?, ?)",
            );
            for (const row of rows) {
                insert.run(
                    row.id,
                    row.sessionId,
                    row.timeCreated,
                    row.timeCreated,
                    JSON.stringify({ role: "user", tools: row.tools }),
                );
            }
        } finally {
            closeQuietly(db);
        }
    }

    function writeOpenCodeDbWithFirstUserTools(sessionId: string, tools: unknown): void {
        writeOpenCodeDb([{ id: "msg-1", sessionId, timeCreated: 1, tools }]);
    }

    it("keeps the frozen fail-open verdict when the database appears after the first read", () => {
        dataHome = mkdtempSync(join(tmpdir(), "eidnara-eidnara-reduce-db-"));
        process.env.XDG_DATA_HOME = dataHome;
        const sessionId = "ses-db-missing-then-present";
        clearEidnaraReduceAvailability(sessionId);

        // Without a database the first prompt's tools cannot be read, so the tool stays also behind OpenCode's switch.
        const beforeDb = resolveEidnaraReduceAvailability(sessionId, true, true);
        expect(beforeDb).toEqual({ callable: true, frozen: true });

        writeOpenCodeDbWithFirstUserTools(sessionId, { eidnara_reduce: false });

        // The frozen verdict survives even though the first user message now denies the tool.
        expect(resolveEidnaraReduceAvailability(sessionId, true, true)).toEqual({
            callable: true,
            frozen: true,
        });

        // Control: a fresh session reads the deny from the database.
        clearEidnaraReduceAvailability(sessionId);
        expect(resolveEidnaraReduceAvailability(sessionId, true)).toEqual({
            callable: false,
            frozen: true,
        });
    });

    it("keeps separate eidnara_reduce and todowrite verdicts for one session", () => {
        dataHome = mkdtempSync(join(tmpdir(), "eidnara-eidnara-reduce-db-"));
        process.env.XDG_DATA_HOME = dataHome;
        const sessionId = "ses-db-two-tools";
        clearEidnaraReduceAvailability(sessionId);
        clearTodowriteAvailability(sessionId);
        writeOpenCodeDb([
            {
                id: "msg-1",
                sessionId,
                timeCreated: 1,
                tools: { eidnara_reduce: true, todowrite: false },
            },
            {
                id: "msg-2",
                sessionId: "ses-todo-family",
                timeCreated: 1,
                tools: { "todo*": false },
            },
            {
                id: "msg-3",
                sessionId: "ses-todo-named",
                timeCreated: 1,
                tools: { todowrite: true, "*": false },
            },
        ]);

        // The allow resolves first, so a verdict cache shared across tools would allow todowrite too.
        expect(resolveEidnaraReduceAvailability(sessionId, true)).toEqual({
            callable: true,
            frozen: true,
        });
        expect(resolveTodowriteAvailability(sessionId)).toEqual({ callable: false, frozen: true });

        // A wildcard in the first prompt's tools is read for eidnara_reduce behind OpenCode's switch alone: todowrite
        // keeps its reading, in which its live permission decides what a family of names takes.
        for (const id of ["ses-todo-family", "ses-todo-named"]) {
            clearTodowriteAvailability(id);
            expect(resolveTodowriteAvailability(id)).toEqual({ callable: true, frozen: true });
        }
    });

    it("breaks a time_created tie by id so the canonical first user message decides", () => {
        dataHome = mkdtempSync(join(tmpdir(), "eidnara-eidnara-reduce-db-"));
        process.env.XDG_DATA_HOME = dataHome;
        const sessionId = "ses-db-tie";
        clearEidnaraReduceAvailability(sessionId);

        // Insertion order is reversed so a rowid-ordered scan would pick the later id.
        writeOpenCodeDb([
            { id: "msg-b", sessionId, timeCreated: 7, tools: { eidnara_reduce: true } },
            { id: "msg-a", sessionId, timeCreated: 7, tools: { eidnara_reduce: false } },
        ]);

        expect(resolveEidnaraReduceAvailability(sessionId, true)).toEqual({
            callable: false,
            frozen: true,
        });
    });

    it("treats a message row with malformed JSON as a non-match instead of failing open unfrozen", () => {
        dataHome = mkdtempSync(join(tmpdir(), "eidnara-eidnara-reduce-db-"));
        process.env.XDG_DATA_HOME = dataHome;
        const sessionId = "ses-db-malformed";
        clearEidnaraReduceAvailability(sessionId);

        writeOpenCodeDb([
            { id: "msg-2", sessionId, timeCreated: 2, tools: { eidnara_reduce: false } },
        ]);
        const db = new Database(join(dataHome, "opencode", "opencode.db"));
        try {
            db.prepare(
                "INSERT INTO message (id, session_id, time_created, time_updated, data) VALUES ('msg-1', ?, 1, 1, '{not json')",
            ).run(sessionId);
        } finally {
            closeQuietly(db);
        }

        expect(resolveEidnaraReduceAvailability(sessionId, true)).toEqual({
            callable: false,
            frozen: true,
        });
    });

    it("is absent from the first prompt on where the configuration takes it away, unless that prompt's tools allow it", () => {
        dataHome = mkdtempSync(join(tmpdir(), "eidnara-eidnara-reduce-db-"));
        process.env.XDG_DATA_HOME = dataHome;
        // By the tools of the first prompt: whether OpenCode 1.19.6 offered the tool under such a configuration from
        // that prompt on, and what a session whose configuration says nothing is told, which is as it was.
        const prompts: [string, unknown, boolean, boolean][] = [
            ["ses-unsaid", undefined, false, true],
            ["ses-named", { eidnara_reduce: true }, true, true],
            ["ses-every", { "*": true }, true, true],
            ["ses-family", { "eidnara_*": true }, true, true],
            ["ses-every-then-not", { "*": true, "eidnara_*": false }, false, true],
            ["ses-none-then-family", { "*": false, "eidnara_*": true }, true, false],
            ["ses-named-then-none", { eidnara_reduce: true, "*": false }, false, true],
            // OpenCode leaves the tool out of the prompt that carries the exact false and offers it behind that one.
            // The verdict stays with the first prompt: a ruled limit.
            ["ses-not-then-every", { eidnara_reduce: false, "*": true }, false, false],
            // A run of stars reads as one star. Without that, the first key below is not read within the case's time.
            ["ses-stars", { [`${"*".repeat(40)}x`]: true }, false, true],
            ["ses-two-stars", { "eidnara_**": true }, true, true],
        ];
        writeOpenCodeDb(
            prompts.map(([sessionId, tools]) => ({
                id: `msg-${sessionId}`,
                sessionId,
                timeCreated: 1,
                tools,
            })),
        );
        for (const [sessionId, , switched, plain] of prompts) {
            clearEidnaraReduceAvailability(sessionId);
            // The two are kept apart, so another instance of the process gets its own for the same session.
            const asked = [false, true, false].map((takenAway) =>
                resolveEidnaraReduceAvailability(sessionId, true, takenAway),
            );
            const callables = [plain, switched, plain];
            expect([sessionId, ...asked]).toEqual([
                sessionId,
                ...callables.map((callable) => ({ callable, frozen: true })),
            ]);
        }
    });
});

// Each configuration but the last as OpenCode 1.19.6 hands it to the `config` hook: a `tools` entry stands in
// `permission` as well, for the configuration and for an agent. The last row is one that cannot be read.
describe("eidnara_reduce under the configuration that OpenCode hands the plugin", () => {
    const off = { tools: { eidnara_reduce: false }, permission: { eidnara_reduce: "deny" } };
    const again = { tools: { eidnara_reduce: true }, permission: { eidnara_reduce: "allow" } };
    it.each([
        ["no entry", {}, false],
        ["the entry true", again, false],
        ["the entry false", off, true],
        ["the permission alone", { permission: off.permission }, true],
        ["a permission that denies every tool", { permission: { "*": "deny" } }, true],
        [
            "a permission behind the entry that allows every tool",
            { ...off, permission: { ...off.permission, "*": "allow" } },
            false,
        ],
        [
            "a permission behind the entry that asks for every tool",
            { ...off, permission: { ...off.permission, "*": "ask" } },
            false,
        ],
        [
            "a permission named rules beside the deny, in the configuration and in an agent",
            {
                permission: { rules: "allow", ...off.permission },
                agent: { plan: { permission: { rules: { "*": "ask" } } } },
            },
            true,
        ],
        ["an agent that allows it again", { ...off, agent: { build: {}, plan: again } }, false],
        [
            "an agent that allows it again and is disabled",
            { ...off, agent: { plan: { ...again, disable: true } } },
            true,
        ],
        [
            "Eidnara's own agent that allows it",
            { ...off, agent: { own: { ...again, hidden: true } } },
            true,
        ],
        [
            "an agent in sight under that name that allows it",
            { ...off, agent: { own: again } },
            false,
        ],
        [
            "a hidden agent under another name that allows it",
            { ...off, agent: { other: { ...again, hidden: true } } },
            false,
        ],
        [
            "agents that say nothing of it",
            { ...off, agent: { build: {}, plan: { permission: { bash: "ask" } } } },
            true,
        ],
        ["a permission that cannot be read", { permission: "deny" }, false],
    ])("is taken from every agent or not: %s", (_name, config, takenAway) => {
        expect(reduceTakenAwayBy(config, ["own"])).toBe(takenAway);
    });
});

describe("eidnara_reduce for a subagent", () => {
    const none = { callable: false, frozen: false };
    let permission: unknown;
    const agents = mock(async (): Promise<unknown> => ({ data: [{ name: "build", permission }] }));
    const client = {
        app: { agents },
        session: { get: async () => ({ data: { id: "ses" } }) },
    } as never;
    const read = (sessionId: string, agent: string | null = "build") =>
        readSubagentReduceAvailability(sessionId, true, client, agent, () => {});

    beforeEach(() => {
        permission = [];
        agents.mockClear();
    });

    it("reads the rules as OpenCode matches them", async () => {
        for (const [name, callable] of [
            ["eidnara_reduce", false],
            ["eidnara_reduc?", false],
            ["eidnara_*", false],
            ["eidnara_reduce *", false],
            ["eidnara_reduce?", true],
            ["eidnara.reduce", true],
            ["reduce", true],
        ] as const) {
            permission = [{ permission: name, pattern: "*", action: "deny" }];
            const sessionId = `ses-rule-${name}`;
            expect([name, await read(sessionId)]).toEqual([name, { callable, frozen: true }]);
            clearToolPermissionDenied(sessionId);
        }
    });

    it("has no word of the tool until one read succeeds, and forgets a deleted session", async () => {
        const sessionId = "ses-reads-again";
        expect(subagentReduceAvailability(sessionId, true)).toEqual(none);
        agents.mockRejectedValueOnce(new Error("no answer"));
        expect(await read(sessionId)).toEqual(none);
        agents.mockResolvedValueOnce({ data: [{ name: "another" }] });
        expect(await read(sessionId)).toEqual(none);
        expect(await read(sessionId, null)).toEqual(none);
        expect(
            await readSubagentReduceAvailability(sessionId, true, undefined, "build", () => {}),
        ).toEqual(none);
        expect(agents).toHaveBeenCalledTimes(2);

        const settled = { callable: true, frozen: true };
        expect(await read(sessionId)).toEqual(settled);
        permission = "deny";
        expect(await read(sessionId)).toEqual(settled);
        expect(subagentReduceAvailability(sessionId, true)).toEqual(settled);
        expect(subagentReduceAvailability(sessionId, false)).toEqual({
            callable: false,
            frozen: true,
        });
        expect(agents).toHaveBeenCalledTimes(3);
        clearToolPermissionDenied(sessionId);
        expect(subagentReduceAvailability(sessionId, true)).toEqual(none);
    });
});

it("a subagent's rules that are read behind the end of their pass are not kept", async () => {
    const sessionId = "ses-ended-during-the-read";
    const answer = Promise.withResolvers<unknown>();
    const client = {
        app: { agents: () => answer.promise },
        session: { get: async () => ({ data: { id: sessionId } }) },
    } as never;
    let isOver = false;
    const read = readSubagentReduceAvailability(sessionId, true, client, "build", () => {
        if (isOver) throw new Error("cleared");
    });
    clearToolPermissionDenied(sessionId);
    isOver = true;
    answer.resolve({ data: [{ name: "build" }] });
    await expect(read).rejects.toThrow("cleared");
    expect(subagentReduceAvailability(sessionId, true).frozen).toBe(false);
});

describe("OpenCode todowrite permission evaluator", () => {
    it("uses findLast semantics so the last matching rule decides in either direction", () => {
        expect(
            permissionDisabled("todowrite", [
                { permission: "todowrite", pattern: "*", action: "deny" },
                { permission: "todowrite", pattern: "*", action: "allow" },
            ]),
        ).toBe(false);
        // A session overlay appended after the merged agent rules wins the same way.
        expect(
            permissionDisabled("todowrite", [
                { permission: "todowrite", pattern: "*", action: "allow" },
                { permission: "todowrite", pattern: "*", action: "deny" },
            ]),
        ).toBe(true);
    });

    it("fails open when no rule matches", () => {
        expect(permissionDisabled("todowrite", [])).toBe(false);
        expect(
            permissionDisabled("todowrite", [
                { permission: "todowrite", pattern: "src/**", action: "deny" },
            ]),
        ).toBe(false);
    });

    it("treats regex punctuation literally while preserving wildcard segments", () => {
        const deny = (permission: string, toolName: string): boolean =>
            permissionDisabled(toolName, [{ permission, pattern: "*", action: "deny" }]);

        expect(() => deny("to(do*", "to(doThing")).not.toThrow();
        expect(deny("to(do*", "to(doThing")).toBe(true);
        expect(deny("to(do*", "todoThing")).toBe(false);
        expect(deny("todo.rite*", "todo.riteLater")).toBe(true);
        expect(deny("todo.rite*", "todowriteLater")).toBe(false);
        expect(deny("to*write", "todowrite")).toBe(true);
        expect(deny("to*write", "to-something-write")).toBe(true);
        expect(deny("*", "todowrite")).toBe(true);
        expect(deny("todowrite", "todowrite")).toBe(true);
    });

    it("reads the active agent and session overlay through the SDK", async () => {
        const client = {
            app: {
                agents: async () => ({
                    data: [
                        {
                            name: "build",
                            permission: [
                                { permission: "todowrite", pattern: "*", action: "allow" },
                            ],
                        },
                    ],
                }),
            },
            session: {
                get: async () => ({
                    data: {
                        permission: {
                            todowrite: "deny",
                        },
                    },
                }),
            },
        } as never;
        await expect(
            resolveToolPermissionDenied(client, "ses-permission-overlay", "todowrite", "build"),
        ).resolves.toBe(true);
    });

    it("applies the supplied agent's whole-tool deny and skips agent rules when the agent is undefined", async () => {
        const client = {
            app: {
                agents: async () => ({
                    data: [
                        {
                            name: "plan",
                            permission: { todowrite: "deny" },
                        },
                    ],
                }),
            },
            session: {
                get: async () => ({ data: { id: "ses-agent-deny", agent: "plan" } }),
            },
        } as never;
        await expect(
            resolveToolPermissionDenied(client, "ses-agent-deny", "todowrite", "plan"),
        ).resolves.toBe(true);
        // A stray `agent` field on the session payload does not substitute for the caller's agent.
        await expect(
            resolveToolPermissionDenied(client, "ses-agent-deny", "todowrite", undefined),
        ).resolves.toBe(false);
    });
});

describe("permission cache lifetime", () => {
    const sessionId = "ses-permission-cache";
    const agents = mock<() => Promise<unknown>>(async () => ({ data: [] }));
    const get = mock<() => Promise<unknown>>(async () => ({ data: {} }));
    const client = { app: { agents }, session: { get } } as never;
    const read = (agent: string | undefined = "build", session = sessionId) =>
        resolveToolPermissionDenied(client, session, "todowrite", agent);

    beforeEach(() => {
        clearToolPermissionDenied(sessionId);
        clearToolPermissionDenied(`${sessionId}-other`);
        agents.mockReset().mockResolvedValue({ data: [{ name: "build" }] });
        get.mockReset().mockResolvedValue({ data: {} });
        jest.useFakeTimers();
    });
    afterEach(() => {
        jest.useRealTimers();
        clearToolPermissionDenied(sessionId);
        clearToolPermissionDenied(`${sessionId}-other`);
    });

    it("coalesces overlapping same-key successful reads without inventing a deny", async () => {
        const response = Promise.withResolvers<unknown>();
        get.mockReturnValue(response.promise);
        const first = read();
        const second = read();
        response.resolve({ data: {} });
        expect(await Promise.all([first, second])).toEqual([false, false]);
        expect(agents).toHaveBeenCalledTimes(1);
        expect(get).toHaveBeenCalledTimes(1);
    });

    it("shares the first fill's timeout rather than restarting it for a follower", async () => {
        const response = Promise.withResolvers<unknown>();
        get.mockReturnValueOnce(response.promise);
        const first = read();
        jest.advanceTimersByTime(1_000);
        const follower = read();
        jest.advanceTimersByTime(1_000);
        expect(await Promise.all([first, follower])).toEqual([true, true]);
        expect(get).toHaveBeenCalledTimes(1);
        await expect(read()).resolves.toBe(false);
        expect(get).toHaveBeenCalledTimes(2);
        response.resolve({ data: {} });
    });

    it("keeps session and agent identities independent, including unknown and separator strings", async () => {
        agents.mockResolvedValue({
            data: [
                { name: "build", permission: { todowrite: "allow" } },
                { name: "plan", permission: { todowrite: "deny" } },
                { name: "undefined", permission: { todowrite: "deny" } },
                { name: "", permission: { todowrite: "deny" } },
                { name: "\u0000", permission: { todowrite: "deny" } },
            ],
        });
        for (const [agent, denied] of [
            ["build", false],
            ["plan", true],
            [undefined, false],
            ["undefined", true],
            ["", true],
            ["\u0000", true],
        ] as const) {
            await expect(
                resolveToolPermissionDenied(client, sessionId, "todowrite", agent),
            ).resolves.toBe(denied);
        }
        get.mockResolvedValue({ data: { permission: { todowrite: "deny" } } });
        await expect(read("build", `${sessionId}-other`)).resolves.toBe(true);
        await expect(read("build")).resolves.toBe(false);
        await expect(read("plan")).resolves.toBe(true);
        expect(agents).toHaveBeenCalledTimes(6);
        expect(get).toHaveBeenCalledTimes(7);
    });

    it("expires exactly 30 seconds after read start, not after completion or a fresh hit", async () => {
        const response = Promise.withResolvers<unknown>();
        agents.mockReturnValueOnce(response.promise);
        const pending = read();
        jest.advanceTimersByTime(1_000);
        response.resolve({ data: [{ name: "build" }] });
        await expect(pending).resolves.toBe(false);
        jest.advanceTimersByTime(28_999);
        await expect(read()).resolves.toBe(false);
        expect(agents).toHaveBeenCalledTimes(1);
        get.mockResolvedValue({ data: { permission: { todowrite: "deny" } } });
        jest.advanceTimersByTime(1);
        await expect(read()).resolves.toBe(true);
        expect(agents).toHaveBeenCalledTimes(2);
    });

    for (const prior of [undefined, false, true]) {
        for (const failure of ["rejection", "timeout"] as const) {
            it(`fails closed with prior ${prior} after ${failure}, without caching the failure`, async () => {
                if (prior !== undefined) {
                    get.mockResolvedValue({
                        data: { permission: { todowrite: prior ? "deny" : "allow" } },
                    });
                    await expect(read()).resolves.toBe(prior);
                    invalidateToolPermissionDenied(sessionId);
                }
                const response = Promise.withResolvers<unknown>();
                agents.mockReturnValueOnce(response.promise);
                const pending = read();
                if (failure === "rejection") response.reject(new Error("injected read failure"));
                else jest.advanceTimersByTime(2_000);
                await expect(pending).resolves.toBe(true);
                expect(peekToolPermissionDeniedForTest(sessionId, "todowrite", "build")).toBe(
                    prior,
                );
                const reads = agents.mock.calls.length;
                get.mockResolvedValue({ data: {} });
                await expect(read()).resolves.toBe(false);
                expect(agents).toHaveBeenCalledTimes(reads + 1);
                response.resolve({ data: [] });
            });
        }
    }

    it("denies missing APIs and unsuccessful SDK responses even after an allow", async () => {
        await expect(read()).resolves.toBe(false);
        for (const missing of [undefined, {}, { app: {} }, { session: {} }]) {
            await expect(
                resolveToolPermissionDenied(missing as never, sessionId, "todowrite", "build"),
            ).resolves.toBe(true);
        }
        for (const response of [undefined, { error: "unavailable" }, { data: undefined }]) {
            invalidateToolPermissionDenied(sessionId);
            get.mockResolvedValueOnce(response);
            await expect(read()).resolves.toBe(true);
        }
    });

    it("preserves supported permission shapes and rule order", async () => {
        for (const [permission, denied] of [
            [undefined, false],
            [{}, false],
            [[], false],
            [{ todowrite: "deny" }, true],
            [{ todowrite: { "*": "ask" } }, false],
            [[{ permission: "todowrite", pattern: "*", action: "deny" }], true],
            [[{ tool: "todowrite", value: "deny" }], true],
            [[{ name: "todowrite", pattern: ["src/**", "*"], action: "deny" }], true],
            [
                {
                    rules: [{ permission: "todowrite", pattern: "*", action: "deny" }],
                    todowrite: "allow",
                },
                false,
            ],
        ] as const) {
            invalidateToolPermissionDenied(sessionId);
            get.mockResolvedValueOnce({ data: { permission } });
            await expect(read()).resolves.toBe(denied);
            expect(peekToolPermissionDeniedForTest(sessionId, "todowrite", "build")).toBe(denied);
        }
    });

    for (const source of ["agent", "permission", "permissions"] as const) {
        it(`rejects malformed nested ${source} payloads without caching an allow`, async () => {
            for (const permission of [
                42,
                null,
                { todowrite: 42 },
                { todowrite: "invalid" },
                { todowrite: { "*": "invalid" } },
                { rules: 42 },
                [42],
                [{ permission: "todowrite", action: "invalid" }],
                [{ permission: 42, action: "deny" }],
                [{ permission: "todowrite", pattern: 42, action: "deny" }],
                [{ permission: "todowrite", pattern: ["*", 42], action: "deny" }],
            ]) {
                clearToolPermissionDenied(sessionId);
                get.mockResolvedValueOnce({ data: { permission: { todowrite: "deny" } } });
                await expect(read()).resolves.toBe(true);
                invalidateToolPermissionDenied(sessionId);
                if (source === "agent") {
                    agents.mockResolvedValueOnce({ data: [{ name: "build", permission }] });
                } else {
                    get.mockResolvedValueOnce({ data: { [source]: permission } });
                }
                await expect(read()).resolves.toBe(true);
                expect(peekToolPermissionDeniedForTest(sessionId, "todowrite", "build")).toBe(true);
                const reads = get.mock.calls.length;
                await expect(read()).resolves.toBe(false);
                expect(get).toHaveBeenCalledTimes(reads + 1);
            }
        });
    }

    for (const failure of ["missing", "rejected", "malformed", "hung"] as const) {
        it(`uses session rules alone with no active agent and a ${failure} agent-list API`, async () => {
            const response = Promise.withResolvers<unknown>();
            if (failure === "rejected") agents.mockRejectedValue(new Error("unavailable"));
            if (failure === "malformed") agents.mockResolvedValue({ data: 42 });
            if (failure === "hung") agents.mockReturnValue(response.promise);
            const sessionOnlyClient =
                failure === "missing" ? ({ session: { get } } as never) : client;
            try {
                const pending = resolveToolPermissionDenied(
                    sessionOnlyClient,
                    sessionId,
                    "todowrite",
                    undefined,
                );
                expect(agents).not.toHaveBeenCalled();
                await expect(pending).resolves.toBe(false);
                get.mockResolvedValue({ data: { permission: { todowrite: "deny" } } });
                invalidateToolPermissionDenied(sessionId);
                await expect(
                    resolveToolPermissionDenied(
                        sessionOnlyClient,
                        sessionId,
                        "todowrite",
                        undefined,
                    ),
                ).resolves.toBe(true);
                expect(agents).not.toHaveBeenCalled();
                expect(get).toHaveBeenCalledTimes(2);
            } finally {
                response.resolve({ data: [] });
            }
        });
    }

    for (const boundary of ["invalidation", "deletion", "timeout"] as const) {
        it(`a late allow cannot publish after ${boundary} or clear a newer deny`, async () => {
            const oldResponse = Promise.withResolvers<unknown>();
            get.mockReturnValueOnce(oldResponse.promise);
            const old = read();
            const follower = read();
            if (boundary === "invalidation") invalidateToolPermissionDenied(sessionId);
            if (boundary === "deletion") clearToolPermissionDenied(sessionId);
            if (boundary === "timeout") {
                jest.advanceTimersByTime(2_000);
                await expect(old).resolves.toBe(true);
            }
            get.mockResolvedValue({ data: { permission: { todowrite: "deny" } } });
            await expect(read()).resolves.toBe(true);
            oldResponse.resolve({ data: { permission: { todowrite: "allow" } } });
            await expect(old).resolves.toBe(true);
            await expect(follower).resolves.toBe(true);
            expect(peekToolPermissionDeniedForTest(sessionId, "todowrite", "build")).toBe(true);
            const reads = get.mock.calls.length;
            await expect(read()).resolves.toBe(true);
            expect(get).toHaveBeenCalledTimes(reads);
        });
    }

    for (const boundary of ["invalidation", "deletion"] as const) {
        it(`a late completion cannot repopulate an entry after ${boundary} without a newer read`, async () => {
            get.mockResolvedValueOnce({ data: { permission: { todowrite: "deny" } } });
            await read();
            invalidateToolPermissionDenied(sessionId);
            const response = Promise.withResolvers<unknown>();
            get.mockReturnValueOnce(response.promise);
            const pending = read();
            if (boundary === "deletion") clearToolPermissionDenied(sessionId);
            else invalidateToolPermissionDenied(sessionId);
            response.resolve({ data: {} });
            await expect(pending).resolves.toBe(true);
            expect(peekToolPermissionDeniedForTest(sessionId, "todowrite", "build")).toBe(
                boundary === "deletion" ? undefined : true,
            );
        });
    }

    it("bounds retained verdict count even for oversized identifiers", async () => {
        const longAgent = "x".repeat(100_000);
        agents.mockResolvedValue({ data: [{ name: longAgent }] });
        await read(longAgent);
        for (let index = 0; index < 2_000; index += 1) {
            agents.mockResolvedValue({ data: [{ name: `agent-${index}` }] });
            await read(`agent-${index}`);
        }
        expect(peekToolPermissionDeniedForTest(sessionId, "todowrite", longAgent)).toBeUndefined();
        expect(peekToolPermissionDeniedForTest(sessionId, "todowrite", "agent-1999")).toBe(false);
        const reads = get.mock.calls.length;
        agents.mockResolvedValue({ data: [{ name: longAgent }] });
        await read(longAgent);
        expect(get).toHaveBeenCalledTimes(reads + 1);
    });

    it("discards a successful fill whose TTL expires before settlement without running timers", async () => {
        const clock = spyOn(performance, "now").mockReturnValue(100);
        try {
            const response = Promise.withResolvers<unknown>();
            get.mockReturnValueOnce(response.promise);
            const pending = read();
            clock.mockReturnValue(30_100);
            response.resolve({ data: {} });
            await expect(pending).resolves.toBe(true);
            expect(
                peekToolPermissionDeniedForTest(sessionId, "todowrite", "build"),
            ).toBeUndefined();
            await expect(read()).resolves.toBe(false);
            expect(get).toHaveBeenCalledTimes(2);
        } finally {
            clock.mockRestore();
        }
    });

    it("does not return or publish an allow when a pending shared fill is evicted", async () => {
        const response = Promise.withResolvers<unknown>();
        get.mockReturnValueOnce(response.promise);
        const first = read();
        const follower = read();
        for (let index = 0; index < 2_000; index += 1) {
            agents.mockResolvedValue({ data: [{ name: `agent-${index}` }] });
            await read(`agent-${index}`);
        }
        expect(peekToolPermissionDeniedForTest(sessionId, "todowrite", "build")).toBeUndefined();
        response.resolve({ data: {} });
        expect(await Promise.all([first, follower])).toEqual([true, true]);
        expect(peekToolPermissionDeniedForTest(sessionId, "todowrite", "build")).toBeUndefined();
        agents.mockResolvedValue({ data: [{ name: "build" }] });
        await expect(read()).resolves.toBe(false);
        expect(get).toHaveBeenCalledTimes(2_002);
    });

    it("fails closed for a missing named agent, but unknown agent uses session rules alone", async () => {
        agents.mockResolvedValue({ data: [{ name: "other" }] });
        await expect(read()).resolves.toBe(true);
        expect(peekToolPermissionDeniedForTest(sessionId, "todowrite", "build")).toBeUndefined();
        await expect(
            resolveToolPermissionDenied(client, sessionId, "todowrite", undefined),
        ).resolves.toBe(false);
    });

    it("rejects malformed and error agents payloads without caching a successful verdict", async () => {
        for (const response of [
            undefined,
            null,
            { data: {} },
            { data: [null, { name: 42 }] },
            { error: "unavailable" },
            { data: [{ name: "build" }], error: "unavailable" },
        ]) {
            agents.mockResolvedValueOnce(response);
            await expect(read()).resolves.toBe(true);
            expect(
                peekToolPermissionDeniedForTest(sessionId, "todowrite", "build"),
            ).toBeUndefined();
        }
        agents.mockResolvedValueOnce({ data: [{ name: "build" }], error: null });
        get.mockResolvedValueOnce({ data: {}, error: null });
        await expect(read()).resolves.toBe(false);
    });
});

it("an instance that has not registered eidnara_reduce gets a final no, and one that has is not touched by it", () => {
    const sessionId = "ses-registered-by-one";
    clearEidnaraReduceAvailability(sessionId);
    const asked = [false, true, false].map((registered) =>
        resolveEidnaraReduceAvailability(sessionId, registered),
    );
    expect(asked.map(({ callable }) => callable)).toEqual([false, true, false]);
    expect(asked.map(({ frozen }) => frozen)).toEqual([true, true, true]);
    expect(resolveTodowriteAvailability(sessionId).callable).toBe(true);
});
