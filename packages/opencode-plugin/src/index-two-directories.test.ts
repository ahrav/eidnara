import { afterEach, beforeEach, describe, expect, spyOn, test } from "bun:test";
import { mkdirSync, mkdtempSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { dirname, join } from "node:path";
import { HostModuleTransport } from "./hooks/context/module-transport";
import * as rpcServer from "./shared/rpc-server";
import { freshPluginServer, HOST_CONFIG_ENV, isolateEnv } from "./testing/plugin-server";

type Hook = (input: unknown, output: unknown) => Promise<void>;

/** OpenCode runs one instance of the plugin for each directory, all of them in one process. */
describe("two directories of one process, with Eidnara folding in one of them", () => {
    let root: string;
    let restoreEnv: () => void;
    let startSpy: ReturnType<typeof spyOn>;
    let callSpy: ReturnType<typeof spyOn>;
    /** By session: whether its instance registered the reduce tool, and what each request told the daemon of it. */
    let told: Record<string, Record<string, unknown>>;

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
        write("folds/opencode.json", quiet);
        write("leaves/opencode.json", quiet);
        // A project file that does not parse leaves its directory without Eidnara's compaction.
        write("leaves/.eidnara/eidnara.jsonc", '{ "memory": {');
        restoreEnv = isolateEnv(HOST_CONFIG_ENV);
        process.env.XDG_CONFIG_HOME = join(root, "config");
        process.env.XDG_DATA_HOME = join(root, "data");
        told = {};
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

    test.each([
        ["does not fold", ["folds", "leaves"]],
        ["folds", ["leaves", "folds"]],
    ])("each instance speaks of the reduce tool as it registered it, where the last to start is the one that %s", async (_last, order) => {
        const server = await freshPluginServer();
        const instances: [string, Record<string, unknown>][] = [];
        for (const name of order) {
            const directory = join(root, name);
            const client = {
                config: { providers: async () => ({ data: { providers: [] } }) },
                session: {
                    list: async () => [],
                    messages: async () => ({ data: [] }),
                    get: async () => ({ data: { directory } }),
                },
            };
            instances.push([name, await server({ directory, client })]);
        }
        try {
            for (const [name, hooks] of instances) {
                told[name] = { registered: "eidnara_reduce" in (hooks.tool as object) };
                const system = hooks["experimental.chat.system.transform"] as Hook;
                await system({ sessionID: name }, { system: ["You are a coding agent."] });
                const info = { id: `${name}-1`, sessionID: name, role: "user" };
                const parts = [{ id: `${name}-p1`, type: "text", text: "Run the tests." }];
                const pass = hooks["experimental.chat.messages.transform"] as Hook;
                await pass({}, { messages: [{ info, parts }] });
            }
            expect(told).toEqual({
                folds: { registered: true, "guidance.get": true, transform: true },
                leaves: { registered: false, "guidance.get": false, transform: false },
            });
        } finally {
            for (const [, hooks] of instances) await (hooks.dispose as () => Promise<void>)();
        }
    });
});
