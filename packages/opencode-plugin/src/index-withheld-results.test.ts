import { afterEach, beforeEach, expect, spyOn, test } from "bun:test";
import { mkdirSync, mkdtempSync, realpathSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { HostModuleTransport } from "./hooks/context/module-transport";
import type { KernelTransportCall } from "./shared/kernel-client";
import { FakeKernel } from "./shared/kernel-client-testing/fake-kernel";
import * as rpcServer from "./shared/rpc-server";
import { freshPluginServer, HOST_CONFIG_ENV, isolateEnv } from "./testing/plugin-server";

const WITHHELD =
    "What Eidnara withheld by `retention.transient_tools` is in no memory and no summary, so no search finds it. A tool that only reads can be run again for a fresh result.";
const NOT_ON =
    "What tools printed in this project's sessions was not searched: `source_capture.enabled` is not on in the user's file. A tool that only reads can be run again.";

let root: string;
let restoreEnv: () => void;
const spies: { mockRestore: () => void }[] = [];

beforeEach(() => {
    root = realpathSync(mkdtempSync(join(tmpdir(), "eidnara-withheld-results-")));
    restoreEnv = isolateEnv(HOST_CONFIG_ENV);
    process.env.XDG_CONFIG_HOME = join(root, "config");
    process.env.XDG_DATA_HOME = join(root, "data");
    mkdirSync(join(root, "config", "eidnara"), { recursive: true });
    // OpenCode's own compaction would be a conflict, and Eidnara would be off.
    mkdirSync(join(root, "project", ".git"), { recursive: true });
    const quiet = { compaction: { auto: false, prune: false } };
    writeFileSync(join(root, "project", "opencode.json"), JSON.stringify(quiet));
    const kernel = new FakeKernel();
    spies.push(
        spyOn(rpcServer.EidnaraRpcServer.prototype, "start").mockImplementation(async () => {}),
        // A daemon that holds no memory and no summary.
        spyOn(HostModuleTransport.prototype, "call").mockImplementation(async (call) =>
            call.method === "eidnara_search"
                ? { content: [{ type: "text", text: "[]" }] }
                : kernel.reply(call as KernelTransportCall),
        ),
    );
});

afterEach(() => {
    for (const spy of spies.splice(0)) spy.mockRestore();
    restoreEnv();
    rmSync(root, { recursive: true, force: true });
});

// Rejects a member that the loader, the entry or the registry loses, one that goes by the parsed list alone, and an answer
// that differs by more than the query where one of the two words stands in a result of the listed tool.
test.each([
    ["a tool is listed", ["vault"], `\n${WITHHELD}`],
    ["the list cannot be read", "vault", `\n${WITHHELD}`],
    ["none is listed", [], ""],
])("a miss of OpenCode's eidnara_search says where withheld results are while %s", async (_when, transient_tools, said) => {
    const directory = join(root, "project");
    const file = join(root, "config", "eidnara", "eidnara.jsonc");
    const settings = {
        history_summarizer: { model: "fixture/made" },
        retention: { transient_tools },
    };
    writeFileSync(file, JSON.stringify(settings));
    const time = { created: 1, completed: 2 };
    const result = {
        status: "completed",
        input: {},
        output: "a lantern hums",
        time: { start: 1, end: 2 },
    };
    const message = {
        info: { id: "m1", sessionID: "ses", role: "assistant", time },
        parts: [{ id: "p1", type: "tool", callID: "c1", tool: "vault", state: result }],
    };
    const client = {
        config: { providers: async () => ({ data: { providers: [] } }) },
        session: {
            list: async () => [],
            messages: async () => ({ data: [message] }),
            get: async () => ({ data: { directory } }),
        },
    };
    const server = await freshPluginServer();
    const hooks = await server({ directory, client });
    try {
        const { eidnara_search } = hooks.tool as Record<
            string,
            { execute: (args: object, context: object) => Promise<string> }
        >;
        for (const [sources, where] of [
            [undefined, `the memories of ${directory}`],
            [["memory"], `the memories of ${directory}`],
            [["session"], "the summaries of this session"],
        ] as const) {
            const replies: (string | undefined)[] = [];
            for (const query of ["lantern", "umbrella"]) {
                const context = { sessionID: "ses", directory };
                const text = await eidnara_search?.execute({ query, sources }, context);
                // The user's file has no `source_capture`, which a search of every source says too.
                const notOn = sources === undefined ? `\n${NOT_ON}` : "";
                expect(text?.slice(text.indexOf("No results found"))).toBe(
                    `No results found for "${query}" in ${where}.${said}${notOn}`,
                );
                replies.push(text?.replace(`"${query}"`, ""));
            }
            expect(replies[0]).toBe(replies[1]);
        }
    } finally {
        await (hooks.dispose as () => Promise<void>)();
    }
});
