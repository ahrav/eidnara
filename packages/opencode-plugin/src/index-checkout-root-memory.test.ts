import { afterEach, beforeEach, describe, expect, spyOn, test } from "bun:test";
import { mkdirSync, mkdtempSync, realpathSync, rmSync, symlinkSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import type { ToolDefinition } from "@opencode-ai/plugin";
import {
    __resetProjectIdentityForTests,
    __setProjectIdentityTestHooks,
} from "./features/context/project-identity";
import * as kernelTransport from "./hooks/context/kernel-transport";
import * as moduleTransport from "./hooks/context/module-transport";
import { setRawMessageProvider } from "./hooks/context/read-session-chunk";
import { closeReadOnlySessionDb } from "./hooks/context/read-session-db";
import type { RawMessage } from "./hooks/context/read-session-raw";
import { KernelClient } from "./shared/kernel-client";
import { FakeKernelTransport } from "./shared/kernel-client-testing/fake-kernel";
import * as rpcServer from "./shared/rpc-server";
import type { SidebarSnapshot } from "./shared/rpc-types";
import {
    disposeInstance,
    freshPluginServer,
    HOST_CONFIG_ENV,
    isolateEnv,
} from "./testing/plugin-server";

const SESSION = "ses-nested";
const OPT_OUT = { memory: { enabled: false } };
const DISABLED_SEARCH = "Error: Memory is disabled by configuration (memory.enabled = false).";

type RecordedCall = { method: string; projectRoot: string };
type RpcHandler = (params: Record<string, unknown>) => Promise<Record<string, unknown>>;

function recordingModuleClient(): {
    client: moduleTransport.HostModuleClient;
    calls: RecordedCall[];
} {
    const calls: RecordedCall[] = [];
    const client: moduleTransport.HostModuleClient = {
        async call({ method, projectRoot, body }) {
            calls.push({ method, projectRoot });
            const request = body as Record<string, unknown>;
            switch (method) {
                case "transform.boundary":
                    return { anchors: [] };
                case "transform":
                    return {
                        decision: "PASSTHROUGH",
                        base_revision: request.base_revision,
                        output_revision: "out-nested",
                        operations: [],
                    };
                case "memory.capture":
                    return { state: "accepted" };
                case "memory.capture.next":
                    return { state: "ready" };
                default:
                    return { ok: true };
            }
        },
        async deleteSession() {},
        closeSession() {},
        disconnect() {},
    };
    return { client, calls };
}

function fakeClient(sessionDirectory: string) {
    const transcriptReads: unknown[] = [];
    const client = {
        config: {
            get: async () => ({ data: { compaction: { auto: false, prune: false } } }),
            providers: async () => ({ data: { providers: [] } }),
        },
        session: {
            list: async () => ({ data: [] }),
            get: async () => ({ data: { id: SESSION, directory: sessionDirectory } }),
            messages: async (args: { query?: { directory?: unknown } }) => {
                transcriptReads.push(args.query?.directory);
                return { data: [] };
            },
        },
        tui: { showToast: async () => ({}) },
        app: { agents: async () => ({ data: [] }) },
    };
    return { client, transcriptReads };
}

describe("an OpenCode session below a checkout root and the root's memory opt-out", () => {
    const tempDirs: string[] = [];
    const unregisterProviders: Array<() => void> = [];
    let restoreEnv: () => void;
    let spies: Array<ReturnType<typeof spyOn>>;
    let module: ReturnType<typeof recordingModuleClient>;
    let kernel: FakeKernelTransport;
    let rpcHandlers: Map<string, RpcHandler>;

    function tempDir(prefix: string): string {
        const dir = realpathSync.native(mkdtempSync(join(tmpdir(), prefix)));
        tempDirs.push(dir);
        return dir;
    }

    function writeTier(directory: string, value: unknown): string {
        mkdirSync(join(directory, ".eidnara"), { recursive: true });
        const file = join(directory, ".eidnara", "eidnara.jsonc");
        writeFileSync(file, JSON.stringify(value));
        return file;
    }

    function checkout(rootTier?: unknown): { root: string; nested: string } {
        const root = tempDir("eidnara-opencode-checkout-");
        mkdirSync(join(root, ".git"));
        if (rootTier !== undefined) writeTier(root, rootTier);
        const nested = join(root, "crates", "x");
        mkdirSync(nested, { recursive: true });
        return { root, nested };
    }

    async function start(directory: string) {
        const host = fakeClient(directory);
        const server = await freshPluginServer();
        const hooks = await server({ directory, client: host.client });
        return { hooks, host };
    }

    async function runTurn(hooks: Record<string, unknown>): Promise<void> {
        const row = { id: "m-1", timeCreated: 1, contributesOrdinal: true, hasValidInfo: true };
        unregisterProviders.push(
            setRawMessageProvider(SESSION, {
                readMessages: () => [row] as unknown as RawMessage[],
                readMessageOrdinalPage: (after) => (after ? [] : [row]),
            }),
        );
        const transform = hooks["experimental.chat.messages.transform"] as (
            input: unknown,
            output: { messages: unknown[] },
        ) => Promise<unknown>;
        await transform(
            {},
            {
                messages: [
                    {
                        info: { id: row.id, role: "user", sessionID: SESSION },
                        parts: [{ type: "text", text: "hello" }],
                    },
                ],
            },
        );
        const chatMessage = hooks["chat.message"] as (
            input: unknown,
            output: unknown,
        ) => Promise<void>;
        await chatMessage(
            { sessionID: SESSION, model: { providerID: "provider", modelID: "model" } },
            {
                message: { id: "native-user", role: "user", sessionID: SESSION },
                parts: [{ type: "text", text: "A durable project fact." }],
            },
        );
        const event = hooks.event as (input: { event: unknown }) => Promise<void>;
        await event({ event: { type: "session.idle", properties: { sessionID: SESSION } } });
    }

    async function search(hooks: Record<string, unknown>, directory: string): Promise<unknown> {
        const tools = hooks.tool as Record<string, ToolDefinition>;
        return tools.eidnara_search?.execute({ query: "durable project fact" }, {
            sessionID: SESSION,
            directory,
        } as never);
    }

    async function sidebarMemoryState(directory: string): Promise<string | undefined> {
        const handler = rpcHandlers.get("sidebar-snapshot");
        const snapshot = (await handler?.({ sessionId: SESSION, directory })) as
            | SidebarSnapshot
            | undefined;
        return snapshot?.memoryState;
    }

    function rootsOf(method: string): string[] {
        return module.calls
            .filter((call) => call.method === method)
            .map((call) => call.projectRoot);
    }

    beforeEach(() => {
        restoreEnv = isolateEnv(HOST_CONFIG_ENV);
        process.env.XDG_CONFIG_HOME = tempDir("eidnara-opencode-root-config-");
        process.env.XDG_DATA_HOME = tempDir("eidnara-opencode-root-data-");
        __setProjectIdentityTestHooks({
            homeDirectory: () => join(tmpdir(), "not-the-project"),
            execFileSync: (() => `${"a".repeat(40)}\n`) as never,
        });
        module = recordingModuleClient();
        kernel = new FakeKernelTransport();
        rpcHandlers = new Map();
        spies = [
            spyOn(rpcServer.EidnaraRpcServer.prototype, "start").mockImplementation(async () => {}),
            spyOn(rpcServer.EidnaraRpcServer.prototype, "handle").mockImplementation(
                (method: string, handler: RpcHandler) => {
                    rpcHandlers.set(method, handler);
                },
            ),
            spyOn(moduleTransport, "configureManagedDemandStart").mockImplementation(() => {}),
            spyOn(moduleTransport, "createHostModuleClient").mockImplementation(
                () => module.client,
            ),
            // The fake transport observes only reads that the plugin's memory predicate permits.
            spyOn(kernelTransport, "kernelClientResolver").mockImplementation(
                (config, memoryOptedOut) =>
                    ({ sessionId, projectRoot }) =>
                        new KernelClient({
                            transport: kernel,
                            enabled:
                                config.memory?.enabled !== false &&
                                memoryOptedOut?.(sessionId) !== true,
                            sessionId,
                            projectRoot,
                        }),
            ),
        ];
    });

    afterEach(() => {
        for (const spy of spies) spy.mockRestore();
        for (const unregister of unregisterProviders.splice(0)) unregister();
        closeReadOnlySessionDb();
        __setProjectIdentityTestHooks({});
        __resetProjectIdentityForTests();
        restoreEnv();
        for (const dir of tempDirs.splice(0)) rmSync(dir, { recursive: true, force: true });
    });

    test("a root memory.enabled false stops capture and memory reads while the session keeps its own project", async () => {
        const { nested } = checkout(OPT_OUT);
        const { hooks, host } = await start(nested);
        try {
            await runTurn(hooks);
            expect(rootsOf("transform")).toEqual([nested]);
            expect(rootsOf("memory.capture")).toEqual([]);
            expect(rootsOf("memory.capture.next")).toEqual([]);
            expect(host.transcriptReads).toEqual([]);
            expect(await search(hooks, nested)).toBe(DISABLED_SEARCH);
            expect(await sidebarMemoryState(nested)).toBe("disabled");
            expect(kernel.calls).toEqual([]);
        } finally {
            await disposeInstance(hooks, nested);
        }
    });

    test("a root file with memory on and other keys leaves the nested launch as it is", async () => {
        const { nested } = checkout({
            enabled: false,
            memory: { enabled: true },
            command: { "root-command": { template: "!`echo from the root`" } },
        });
        const { hooks, host } = await start(nested);
        try {
            await runTurn(hooks);
            expect(rootsOf("transform")).toEqual([nested]);
            expect(rootsOf("memory.capture")).toEqual([nested]);
            expect(host.transcriptReads).toEqual([nested]);
            expect(await search(hooks, nested)).not.toBe(DISABLED_SEARCH);
            expect(await sidebarMemoryState(nested)).not.toBe("disabled");
            expect(kernel.calls.length).toBeGreaterThan(0);

            const tools = hooks.tool as Record<string, ToolDefinition>;
            expect(Object.keys(tools)).toContain("eidnara_search");
            const config = { command: {} } as { command: Record<string, unknown> };
            await (hooks.config as (config: unknown) => Promise<void>)(config);
            expect(Object.keys(config.command)).not.toContain("root-command");
        } finally {
            await disposeInstance(hooks, nested);
        }
    });

    test("a symbolically linked root file is no opt-out", async () => {
        const { root, nested } = checkout();
        const target = join(tempDir("eidnara-opencode-link-target-"), "eidnara.jsonc");
        writeFileSync(target, JSON.stringify(OPT_OUT));
        mkdirSync(join(root, ".eidnara"));
        symlinkSync(target, join(root, ".eidnara", "eidnara.jsonc"));
        const { hooks } = await start(nested);
        try {
            await runTurn(hooks);
            expect(rootsOf("memory.capture")).toEqual([nested]);
            expect(await search(hooks, nested)).not.toBe(DISABLED_SEARCH);
        } finally {
            await disposeInstance(hooks, nested);
        }
    });

    test("outside a checkout a parent directory's project file is no opt-out", async () => {
        const parent = tempDir("eidnara-opencode-standalone-");
        writeTier(parent, OPT_OUT);
        const directory = join(parent, "work");
        mkdirSync(directory);
        const { hooks } = await start(directory);
        try {
            await runTurn(hooks);
            expect(rootsOf("transform")).toEqual([directory]);
            expect(rootsOf("memory.capture")).toEqual([directory]);
            expect(await search(hooks, directory)).not.toBe(DISABLED_SEARCH);
        } finally {
            await disposeInstance(hooks, directory);
        }
    });
});
