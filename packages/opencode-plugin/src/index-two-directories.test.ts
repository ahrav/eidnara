import { afterEach, beforeEach, describe, expect, spyOn, test } from "bun:test";
import { mkdirSync, mkdtempSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { dirname, join } from "node:path";
import { DEFAULT_CONTEXT_LIMIT } from "./hooks/context/event-resolvers";
import { HostModuleTransport } from "./hooks/context/module-transport";
import * as rpcServer from "./shared/rpc-server";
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
    ) => {
        const directory = join(root, name);
        const client = {
            config: {
                providers: async () => {
                    asked[name] = (asked[name] ?? 0) + 1;
                    return { data: { providers: await providers } };
                },
            },
            session: {
                list: async () => [],
                messages: async () => ({ data: [] }),
                get: async () => ({ data: { directory } }),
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

    /** An instance ends once, however often it is asked to. */
    const end = (hooks: Record<string, unknown>) => (hooks.dispose as () => Promise<void>)();
    const model = { providerID: "local", modelID: "m" };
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
