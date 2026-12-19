import { afterEach, beforeEach, describe, expect, spyOn, test } from "bun:test";
import { mkdirSync, mkdtempSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { COMPACTION_OFF_CAPABILITY, HostModuleTransport } from "./hooks/context/module-transport";
import * as rpcServer from "./shared/rpc-server";

let importCounter = 0;

async function freshPluginServer() {
    const module = (await import(`./index.ts?conflict-boot=${importCounter++}`)) as {
        default: { server: (ctx: unknown) => Promise<Record<string, unknown>> };
    };
    return module.default.server;
}

/** With Eidnara folding enabled, `compaction.auto: true` triggers the boot conflict. */
function fakeClient(auto: boolean) {
    return {
        config: {
            get: async () => ({ data: { compaction: { auto, prune: false } } }),
            providers: async () => ({ data: { providers: [] } }),
        },
        session: {
            list: async () => [],
            messages: async () => ({ data: [] }),
        },
    };
}

describe("a configuration conflict at boot", () => {
    let rpcStartSpy: ReturnType<typeof spyOn>;
    let disconnectSpy: ReturnType<typeof spyOn>;
    let disconnected: HostModuleTransport[];
    let directory: string;
    let configHome: string;
    let dataHome: string;
    const savedEnv: Record<string, string | undefined> = {};

    beforeEach(() => {
        directory = mkdtempSync(join(tmpdir(), "eidnara-conflict-project-"));
        configHome = mkdtempSync(join(tmpdir(), "eidnara-conflict-config-"));
        dataHome = mkdtempSync(join(tmpdir(), "eidnara-conflict-data-"));
        mkdirSync(join(configHome, "eidnara"));
        writeFileSync(
            join(configHome, "eidnara", "eidnara.jsonc"),
            JSON.stringify({ history_summarizer: { model: "anthropic/claude-haiku-4-5" } }),
        );
        for (const key of ["XDG_CONFIG_HOME", "XDG_DATA_HOME", "EIDNARA_MODEL_EXECUTION_CHILD"]) {
            savedEnv[key] = process.env[key];
        }
        process.env.XDG_CONFIG_HOME = configHome;
        process.env.XDG_DATA_HOME = dataHome;
        delete process.env.EIDNARA_MODEL_EXECUTION_CHILD;
        rpcStartSpy = spyOn(rpcServer.EidnaraRpcServer.prototype, "start").mockImplementation(
            async () => {},
        );
        disconnected = [];
        disconnectSpy = spyOn(HostModuleTransport.prototype, "disconnect").mockImplementation(
            function (this: HostModuleTransport) {
                disconnected.push(this);
            },
        );
    });

    afterEach(() => {
        disconnectSpy.mockRestore();
        rpcStartSpy.mockRestore();
        for (const [key, value] of Object.entries(savedEnv)) {
            if (value === undefined) delete process.env[key];
            else process.env[key] = value;
        }
        for (const dir of [directory, configHome, dataHome]) {
            rmSync(dir, { recursive: true, force: true });
        }
    });

    /** Disposal disconnects the instance's module transport, whose fields record its capabilities. */
    async function boot(auto: boolean): Promise<{ tools: string[]; capabilities: unknown }> {
        const server = await freshPluginServer();
        const hooks = await server({ directory, client: fakeClient(auto) });
        const tools = Object.keys(hooks.tool as Record<string, unknown>).sort();
        const event = hooks.event as (input: { event: unknown }) => Promise<void>;
        await event({
            event: { type: "server.instance.disposed", properties: { directory } },
        });
        expect(disconnected).toHaveLength(1);
        const transport = disconnected[0] as unknown as { consumerCapabilities: unknown };
        return { tools, capabilities: transport.consumerCapabilities };
    }

    test("turns off context management alone and keeps memory, search, tools, and the RPC server", async () => {
        const { tools, capabilities } = await boot(true);

        expect(tools).toEqual(["eidnara_memory", "eidnara_note", "eidnara_search"]);
        expect(rpcStartSpy).toHaveBeenCalledTimes(1);
        expect(capabilities).toEqual([COMPACTION_OFF_CAPABILITY]);
    });

    test("a boot without a conflict keeps context management and sends no capability", async () => {
        const { tools, capabilities } = await boot(false);

        expect(tools).toEqual([
            "eidnara_memory",
            "eidnara_note",
            "eidnara_reduce",
            "eidnara_search",
        ]);
        expect(rpcStartSpy).toHaveBeenCalledTimes(1);
        expect(capabilities).toEqual([]);
    });
});
