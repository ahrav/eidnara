import { afterEach, beforeEach, describe, expect, spyOn, test } from "bun:test";
import { mkdirSync, mkdtempSync, realpathSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { dirname, join } from "node:path";
import { DEFAULT_CONTEXT_LIMIT } from "./hooks/context/event-resolvers";
import * as moduleTransport from "./hooks/context/module-transport";
import { HostModuleTransport } from "./hooks/context/module-transport";
import { closeReadOnlySessionDb } from "./hooks/context/read-session-db";
import { askAddresses, movedAddresses } from "./shared/provider-address";
import * as rpcServer from "./shared/rpc-server";
import { Database } from "./shared/sqlite";
import { closeQuietly } from "./shared/sqlite-helpers";
import { answerOf } from "./testing/command-answer";
import {
    freshPluginServer,
    HOST_CONFIG_ENV,
    isolateEnv,
    type PluginServer,
} from "./testing/plugin-server";

type Hook = (input: unknown, output: unknown) => Promise<void>;

/** OpenCode runs one instance of the plugin for each directory, all of them in one process. */
describe("two directories of one process", () => {
    let root: string;
    let restoreEnv: () => void;
    let startSpy: ReturnType<typeof spyOn>;
    let callSpy: ReturnType<typeof spyOn>;
    /** By session: whether its instance registered the reduce tool, and what each request told the daemon of it. */
    let told: Record<string, Record<string, unknown>>;
    /**
     * By session: the context limit beside the tokens of its last request, and the window that the
     * request names, which is absent for a model without a known limit.
     */
    let counted: Record<string, { limit?: unknown; window?: unknown }>;
    /** By directory: how often its instance asked OpenCode for the models. */
    let asked: Record<string, number>;

    beforeEach(() => {
        root = mkdtempSync(join(tmpdir(), "eidnara-two-directories-"));
        const write = (path: string, text: string) => {
            mkdirSync(dirname(join(root, path)), { recursive: true });
            writeFileSync(join(root, path), text);
        };
        write(
            "config/eidnara/eidnara.jsonc",
            JSON.stringify({ history_summarizer: { model: "fixture/deterministic" } }),
        );
        // OpenCode's own compaction would be a conflict, and Eidnara would be off.
        const quiet = JSON.stringify({ compaction: { auto: false, prune: false } });
        for (const name of ["folds", "leaves", "first", "later"])
            write(`${name}/opencode.json`, quiet);
        // A project file that does not parse leaves its directory without Eidnara's compaction.
        write("leaves/.eidnara/eidnara.jsonc", '{ "memory": {');
        restoreEnv = isolateEnv(HOST_CONFIG_ENV);
        process.env.XDG_CONFIG_HOME = join(root, "config");
        process.env.XDG_DATA_HOME = join(root, "data");
        told = {};
        counted = {};
        asked = {};
        startSpy = spyOn(rpcServer.EidnaraRpcServer.prototype, "start").mockImplementation(
            async () => {},
        );
        callSpy = spyOn(HostModuleTransport.prototype, "call").mockImplementation(
            async ({ method, sessionId, body }) => {
                if (method === "transform.boundary") return { anchors: [] };
                if (method === "guidance.get" || method === "transform") {
                    const { tool_present } = body as { tool_present?: unknown };
                    told[sessionId] = { ...told[sessionId], [method]: tool_present };
                }
                if (method === "transform") {
                    const { usage, geometry } = body as {
                        usage?: { context_limit_tokens?: unknown };
                        geometry?: { usable_soft?: unknown };
                    };
                    counted[sessionId] = {
                        limit: usage?.context_limit_tokens,
                        window: geometry?.usable_soft,
                    };
                }
                if (method === "agent_drops.append")
                    told[sessionId] = { ...told[sessionId], asked: true };
                if (method === "guidance.get") return { bytes: "## Eidnara" };
                // The pass declines on this answer, and the test needs no more of it than its request.
                return { status: "session_busy" };
            },
        );
    });

    afterEach(() => {
        callSpy.mockRestore();
        startSpy.mockRestore();
        restoreEnv();
        rmSync(root, { recursive: true, force: true });
    });

    /** Starts the instance of a directory whose `opencode.json` names `providers`. */
    const start = async (
        server: PluginServer,
        name: string,
        providers: unknown[] | Promise<unknown[]>,
        rules?: { agents: () => Promise<unknown>; session: (id: string) => object },
    ) => {
        const directory = join(root, name);
        const client = {
            config: {
                providers: async () => {
                    asked[name] = (asked[name] ?? 0) + 1;
                    return { data: { providers: await providers } };
                },
            },
            ...(rules ? { app: { agents: rules.agents } } : {}),
            session: {
                list: async () => [],
                messages: async () => ({ data: [] }),
                get: async ({ path }: { path: { id: string } }) => ({
                    data: { directory, ...rules?.session(path.id) },
                }),
            },
        };
        const hooks = await server({ directory, client });
        // The start does not wait for the models.
        await Bun.sleep(0);
        return hooks;
    };
    const pass = async (hooks: Record<string, unknown>, name: string, chosen: object = {}) => {
        const info = { id: `${name}-1`, sessionID: name, role: "user", ...chosen };
        const parts = [{ id: `${name}-p1`, type: "text", text: "Run the tests." }];
        const transform = hooks["experimental.chat.messages.transform"] as Hook;
        await transform({}, { messages: [{ info, parts }] });
    };

    test.each([
        ["does not fold", ["folds", "leaves"]],
        ["folds", ["leaves", "folds"]],
    ])("each instance speaks of the reduce tool as it registered it, where the last to start is the one that %s", async (_last, order) => {
        const server = await freshPluginServer();
        const instances: [string, Record<string, unknown>][] = [];
        for (const name of order) {
            instances.push([name, await start(server, name, [])]);
        }
        try {
            for (const [name, hooks] of instances) {
                told[name] = { registered: "eidnara_reduce" in (hooks.tool as object) };
                const system = hooks["experimental.chat.system.transform"] as Hook;
                await system({ sessionID: name }, { system: ["You are a coding agent."] });
                await pass(hooks, name);
            }
            expect(told).toEqual({
                folds: { registered: true, "guidance.get": true, transform: true },
                leaves: { registered: false, "guidance.get": false, transform: false },
            });
        } finally {
            for (const [, hooks] of instances) await (hooks.dispose as () => Promise<void>)();
        }
    });

    test("each instance says where OpenCode sends the calls of its directory, until it ends", async () => {
        const moved = "https://gateway.example";
        const chain = { model: "anthropic/m", fallback_models: ["fixture/deterministic"] };
        writeFileSync(
            join(root, "config/eidnara/eidnara.jsonc"),
            JSON.stringify({ history_summarizer: chain }),
        );
        // OpenCode's list can have a model on another host that the user has not named for the daemon.
        const models = {
            m: { limit: { context: 1_000, output: 100 } },
            grown: { api: { url: "https://new.example" } },
        };
        const provider = (options: object) => [{ id: "anthropic", options, models }];
        const saved = process.env.ANTHROPIC_BASE_URL;
        delete process.env.ANTHROPIC_BASE_URL;
        const server = await freshPluginServer();
        const clientSpy = spyOn(moduleTransport, "createHostModuleClient");
        const folds = await start(server, "folds", provider({ baseURL: moved }));
        const leaves = await start(server, "leaves", provider({}));
        // Each instance's transport goes by that instance, whatever directory a session has.
        const clients = clientSpy.mock.calls.slice(-2);
        const own = clients.map(([, , addresses]) => addresses);
        clientSpy.mockRestore();
        const model_failures = [{ model: "anthropic/m", cause: "harness_unavailable" }];
        const statusOf = (
            hooks: Record<string, unknown>,
            sessionID: string,
            history_summarizer: object = { model_failures },
        ) => {
            callSpy.mockImplementation(async () => ({ history_summarizer }));
            const command = hooks["command.execute.before"] as Hook;
            return answerOf(
                command(
                    { command: "eidnara-status", sessionID, arguments: "" },
                    { parts: [] },
                ) as Promise<void>,
            );
        };
        try {
            for (const [name, addresses] of [
                ["folds", { anthropic: moved }],
                ["leaves", {}],
            ] as const) {
                const directory = realpathSync(join(root, name));
                await askAddresses(directory);
                expect(movedAddresses(directory)).toEqual(addresses);
            }
            expect(own.map((source) => source?.current())).toEqual([{ anthropic: moved }, {}]);
            // OpenCode's list lacks a provider that the user has switched off. The instance has that from its configuration.
            const configure = leaves.config as (configuration: object) => Promise<void>;
            await configure({ disabled_providers: ["openai"] });
            const isKnown = own.map((source) => source?.listed?.().includes("openai"));
            expect(isKnown).toEqual([false, true]);

            // The status of each goes by what the daemon answered to that instance.
            const daemon = Uint8Array.of(1);
            clients[0]?.[1]?.({ credentialDifferences: { anthropic: "differs" } }, daemon, {
                anthropic: moved,
            });
            clients[1]?.[1]?.({ credentialDifferences: {} }, daemon, {});
            const elsewhere = "sends the calls to anthropic to gateway.example";
            expect(await statusOf(folds, "ses_folds")).toContain(elsewhere);
            expect(await statusOf(leaves, "ses_leaves")).not.toContain(elsewhere);
            // Also what no try has shown yet, where Eidnara folds: the other directory has no summaries of Eidnara's.
            const keyless = "Eidnara's daemon has no ANTHROPIC_API_KEY, this session shows none";
            const answer = { credentialDifferences: {}, keyless: ["anthropic"] } as const;
            for (const [client, hooks, says] of [
                [clients[0], folds, true],
                [clients[1], leaves, false],
            ] as const) {
                client?.[1]?.({ credentialDifferences: {} }, daemon, {});
                expect(await statusOf(hooks, "ses_untried", {})).not.toContain(keyless);
                client?.[1]?.(answer, daemon, {});
                const untried = await statusOf(hooks, "ses_keyless", {});
                expect(untried.includes(keyless)).toBe(says);
            }
            // She puts another model first, as she was told. The daemon goes by that at once, and no route opens for it.
            writeFileSync(
                join(root, "config/eidnara/eidnara.jsonc"),
                JSON.stringify({ history_summarizer: { model: "openai/m" } }),
            );
            expect(await statusOf(folds, "ses_moved_first", {})).not.toContain(keyless);
        } finally {
            await (folds.dispose as () => Promise<void>)();
            await (leaves.dispose as () => Promise<void>)();
            if (saved !== undefined) process.env.ANTHROPIC_BASE_URL = saved;
        }
        expect(movedAddresses(join(root, "folds"))).toEqual({});
    });

    /** An instance ends once, however often it is asked to. */
    const end = (hooks: Record<string, unknown>) => (hooks.dispose as () => Promise<void>)();
    const model = { providerID: "local", modelID: "m" };

    test("each instance goes by the configuration that OpenCode builds its agents from, as it stands at the first request", async () => {
        type Config = Record<string, Record<string, unknown>>;
        const deny = { eidnara_reduce: "deny" };
        const allows = { permission: { eidnara_reduce: "allow" } };
        // What the `config` hook of each directory is handed, what the hook of a plugin behind Eidnara then makes of it,
        // and whether the session of that directory is told of the tool.
        const cases: [string, Config, (config: Config) => void, boolean][] = [
            ["says-nothing", {}, () => {}, true],
            ["denies", { permission: deny }, () => {}, false],
            ["denied-behind", {}, (config) => Object.assign(config, { permission: deny }), false],
            [
                "allowed-behind",
                { permission: deny },
                (config) => (config.agent.helper = allows),
                true,
            ],
            // Eidnara puts its own agent in the place of this entry. That one allows the tool in every directory
            // here, by the user file below, and counts in none.
            [
                "own-agent",
                { permission: deny, agent: { "context-researcher": allows } },
                () => {},
                false,
            ],
            // A plugin behind Eidnara puts an agent in sight under the name of Eidnara's own.
            [
                "own-name",
                { permission: deny },
                (config) => (config.agent["context-researcher"] = allows),
                true,
            ],
        ];
        const eidnara = {
            history_summarizer: { model: "fixture/deterministic" },
            context_researcher: allows,
        };
        writeFileSync(join(root, "config/eidnara/eidnara.jsonc"), JSON.stringify(eidnara));
        // The tools of a first prompt that OpenCode stored come ahead of the configuration, and these say nothing.
        mkdirSync(join(root, "data", "opencode"), { recursive: true });
        const db = new Database(join(root, "data", "opencode", "opencode.db"));
        db.exec("CREATE TABLE message (id TEXT, session_id TEXT, time_created INTEGER, data TEXT)");
        for (const name of [...cases.map(([name]) => name), "child"]) {
            db.prepare("INSERT INTO message VALUES (?, ?, 1, ?)").run(
                name,
                name,
                '{"role":"user"}',
            );
            mkdirSync(join(root, name));
            writeFileSync(join(root, name, "opencode.json"), '{"compaction":{"auto":false}}');
        }
        closeQuietly(db);
        const server = await freshPluginServer();
        const instances: Record<string, unknown>[] = [];
        try {
            const answers: Record<string, unknown> = {};
            const call = (hooks: Record<string, unknown>, sessionID: string) => {
                const tools = hooks.tool as Record<
                    string,
                    { execute: (...args: unknown[]) => unknown }
                >;
                return tools.eidnara_reduce?.execute(
                    { drop: "1" },
                    { sessionID, callID: `call-${sessionID}` },
                );
            };
            // Every hook runs ahead of the first request, so an answer of the process would be the last one's.
            for (const [name, config, behind] of cases) {
                const hooks = await start(server, name, []);
                instances.push(hooks);
                await (hooks.config as (config: Config) => Promise<void>)(config);
                behind(config);
            }
            for (const [index, [name]] of cases.entries()) {
                const hooks = instances[index] as Record<string, unknown>;
                const system = hooks["experimental.chat.system.transform"] as Hook;
                await system({ sessionID: name }, { system: ["You are a coding agent."] });
                await pass(hooks, name);
                // A call that OpenCode lets through all the same names a number that the agent was never shown.
                answers[name] = await call(hooks, name);
            }
            expect(told).toEqual(
                Object.fromEntries(
                    cases.map(([name, , , present]) => [
                        name,
                        {
                            "guidance.get": present,
                            transform: present,
                            ...(present && { asked: true }),
                        },
                    ]),
                ),
            );
            // Where the tool counts as absent the call ends in the plugin, with the daemon's words for an unknown number.
            const refused =
                "Error: Failed to queue eidnara_reduce operations. eidnara_reduce drop request has no valid tags: 1 not found";
            for (const [name, , , present] of cases) {
                expect([name, answers[name] === refused]).toEqual([name, !present]);
            }
            // A subagent goes by the rules of its agent, so its call is the daemon's to answer, also behind the switch.
            const child = { sessionID: "child", info: { id: "child", parentID: "denies" } };
            const created = { event: { type: "session.created", properties: child } };
            await (instances[1]?.event as Hook)(created, {});
            await call(instances[1] ?? {}, "child");
            expect(told.child).toEqual({ asked: true });
            // A pass whose answer is not final yet takes the tool as absent too, here where no first prompt is stored.
            expect(await call(instances[0] ?? {}, "not-stored")).toBe(refused);
            expect(told["not-stored"]).toBeUndefined();
            // A prompt that is stored between a pass and the call changes nothing: that pass showed no tag.
            await pass(instances[0] ?? {}, "stored-late");
            expect(told["stored-late"]?.transform).toBe(false);
            const late = new Database(join(root, "data", "opencode", "opencode.db"));
            const row = "INSERT INTO message VALUES ('stored-late', 'stored-late', 1, ?)";
            late.prepare(row).run('{"role":"user"}');
            closeQuietly(late);
            expect(await call(instances[0] ?? {}, "stored-late")).toBe(refused);
            expect(told["stored-late"]?.asked).toBeUndefined();
        } finally {
            for (const hooks of instances) await end(hooks);
            closeReadOnlySessionDb();
        }
    });

    test("a subagent hears of the reduce tool only where its agent and its session leave it, by one read", async () => {
        const rule = (permission: string, action: "allow" | "deny") => ({
            permission,
            pattern: "*",
            action,
        });
        const wide = [rule("*", "allow")];
        const narrow = [rule("*", "deny"), rule("read", "allow")];
        // The rules of todowrite are read beside these: at the first request, behind the update, and again after a failure.
        const sessions = {
            own: { agent: "narrow", session: [], present: true, reads: 2 },
            unregistered: { parentID: "own", agent: "wide", session: [], present: false, reads: 0 },
            wide: { parentID: "own", agent: "wide", session: [], present: true, reads: 3 },
            narrow: { parentID: "own", agent: "narrow", session: [], present: false, reads: 3 },
            denied: {
                parentID: "own",
                agent: "wide",
                session: [rule("eidnara_reduc?", "deny")],
                present: false,
                reads: 3,
            },
            allowed: {
                parentID: "own",
                agent: "narrow",
                session: [rule("*", "deny"), rule("eidnara_*", "allow")],
                present: true,
                reads: 3,
            },
            failed: { parentID: "own", agent: "wide", session: [], present: true, reads: 5 },
        };
        type Name = keyof typeof sessions;
        let reads = 0;
        let changed: string | undefined;
        let fails = false;
        const rules = {
            agents: async () => {
                reads += 1;
                if (fails) throw new Error("no answer");
                return {
                    data: Object.entries({ wide, narrow }).map(([name, permission]) => ({
                        name,
                        permission,
                    })),
                };
            },
            session: (id: string) => {
                const {
                    agent: _agent,
                    present,
                    reads: _reads,
                    session,
                    ...rest
                } = sessions[id as Name];
                const other = [rule("eidnara_reduce", present ? "deny" : "allow")];
                return { ...rest, permission: changed === id ? other : session };
            },
        };
        const server = await freshPluginServer();
        const folds = await start(server, "folds", [], rules);
        const leaves = await start(server, "leaves", [], rules);
        try {
            for (const [id, { agent, present, reads: expected }] of Object.entries(sessions)) {
                const hooks = id === "unregistered" ? leaves : folds;
                const system = hooks["experimental.chat.system.transform"] as Hook;
                // OpenCode asks the messages hook of a request first.
                const request = async () => {
                    await pass(hooks, id, { model, agent });
                    await system({ sessionID: id, model }, { system: ["You are a coding agent."] });
                };
                reads = 0;
                fails = id === "failed";
                await request();
                const first = present && !fails;
                expect([id, told[id]]).toEqual([id, { "guidance.get": first, transform: first }]);
                fails = false;
                await request();
                expect([id, told[id]]).toEqual([
                    id,
                    { "guidance.get": present, transform: present },
                ]);
                // The answer stands while the session lives, whatever its rules become.
                changed = id;
                await (hooks.event as Hook)(
                    { event: { type: "session.updated", properties: { sessionID: id } } },
                    {},
                );
                await request();
                expect([id, told[id]]).toEqual([
                    id,
                    { "guidance.get": present, transform: present },
                ]);
                expect([id, reads]).toEqual([id, expected]);
            }
        } finally {
            await end(folds);
            await end(leaves);
        }
    });

    test("a subagent that goes on under another agent hears of the reduce tool by the rules of that one", async () => {
        let fails = false;
        const whole = (permission: string, action: "allow" | "deny") => [
            { permission, pattern: "*", action },
        ];
        const rules = {
            agents: async () => {
                if (fails) throw new Error("no answer");
                return {
                    data: [
                        { name: "wide", permission: whole("*", "allow") },
                        { name: "narrow", permission: whole("eidnara_reduce", "deny") },
                    ],
                };
            },
            session: () => ({ parentID: "own" }),
        };
        const hooks = await start(await freshPluginServer(), "folds", [], rules);
        try {
            const system = hooks["experimental.chat.system.transform"] as Hook;
            for (const [id, first, second] of [
                ["narrowed", "wide", "narrow"],
                ["widened", "narrow", "wide"],
            ] as const) {
                const heard = async (agent?: string) => {
                    await pass(hooks, id, { model, agent });
                    await system({ sessionID: id, model }, { system: ["You are a coding agent."] });
                    return told[id];
                };
                const by = (agent: string | undefined) => ({
                    "guidance.get": agent === "wide",
                    transform: agent === "wide",
                });
                expect([id, await heard(first)]).toEqual([id, by(first)]);
                // The rules of the second one cannot be read. The answer for the first one is none for it.
                fails = true;
                expect([id, await heard(second)]).toEqual([id, by(undefined)]);
                fails = false;
                expect([id, await heard(second)]).toEqual([id, by(second)]);
                // A request that names no agent says nothing of a change.
                expect([id, await heard()]).toEqual([id, by(second)]);
                expect([id, await heard(first)]).toEqual([id, by(first)]);
            }
        } finally {
            await end(hooks);
        }
    });

    test("a session whose parent is named while its guidance is fetched goes out without that guidance", async () => {
        const hooks = await start(await freshPluginServer(), "folds", []);
        const asked = Promise.withResolvers<void>();
        const guidance = Promise.withResolvers<object>();
        const others = callSpy.getMockImplementation();
        callSpy.mockImplementation(async (call: { method: string }) => {
            if (call.method !== "guidance.get") return others?.(call);
            asked.resolve();
            return await guidance.promise;
        });
        try {
            const system = hooks["experimental.chat.system.transform"] as Hook;
            const output = { system: ["You are a coding agent."] };
            const pending = system({ sessionID: "late", model }, output);
            await asked.promise;
            const info = {
                id: "late",
                parentID: "own",
                directory: join(root, "folds"),
                title: "A task",
            };
            await (hooks.event as Hook)(
                { event: { type: "session.updated", properties: { sessionID: "late", info } } },
                {},
            );
            guidance.resolve({ bytes: "## Eidnara" });
            await pending;
            expect(output.system).toEqual(["You are a coding agent."]);

            const own = { system: ["You are a coding agent."] };
            await system({ sessionID: "own", model }, own);
            expect(own.system[0]).toContain("## Eidnara");
        } finally {
            await end(hooks);
        }
    });

    const answer = async (hooks: Record<string, unknown>, name: string) => {
        const info = { id: `${name}-2`, sessionID: name, role: "assistant", ...model };
        const event = {
            type: "message.updated",
            properties: { info: { ...info, tokens: { input: 1_000 } } },
        };
        await (hooks.event as (input: unknown) => Promise<void>)({ event });
    };
    const naming = (id: string, context: number) => [{ id, models: { m: { limit: { context } } } }];

    const small = naming("local", 32_000);
    const large = naming("local", 64_000);
    const without = naming("other", 200_000);
    const known = (limit: number) => ({ limit, window: limit });
    const unknown = { limit: DEFAULT_CONTEXT_LIMIT, window: undefined };

    test.each([
        [
            "gives the model a larger limit",
            small,
            large,
            { first: known(32_000), later: known(64_000) },
        ],
        [
            "gives the model a smaller limit",
            large,
            small,
            { first: known(64_000), later: known(32_000) },
        ],
        ["does not name the model", small, without, { first: known(32_000), later: unknown }],
        ["alone names the model", without, small, { first: unknown, later: known(32_000) }],
    ])("a session counts with the limit of its own directory, where the one that starts later %s", async (_later, ofFirst, ofLater, limits) => {
        const server = await freshPluginServer();
        const first = await start(server, "first", ofFirst);
        const running = [first];
        try {
            // An instance asks at its start and behind its first answer, and never again.
            await answer(first, "first");
            const later = await start(server, "later", ofLater);
            running.push(later);
            await answer(later, "later");
            await pass(first, "first", { model });
            await pass(later, "later", { model });
            expect(counted).toEqual(limits);
            expect(asked).toEqual({ first: 2, later: 2 });

            // The user closes the later directory again and goes on in the first.
            await end(later);
            counted = {};
            await pass(first, "first", { model });
            expect(counted).toEqual({ first: limits.first });
        } finally {
            for (const hooks of running) await end(hooks);
        }
    });

    test("an answer that comes behind the end of its instance leaves what the next one saved", async () => {
        const server = await freshPluginServer();
        const late = Promise.withResolvers<unknown[]>();
        await end(await start(server, "first", late.promise));
        await end(await start(server, "first", large));
        late.resolve(small);
        await Bun.sleep(0);
        // OpenCode does not answer this one, so it counts with what is saved.
        const third = await start(server, "first", new Promise<never>(() => {}));
        try {
            await pass(third, "first", { model });
            expect(counted.first?.window).toBe(64_000);
        } finally {
            await end(third);
        }
    });
});
