import { afterEach, beforeEach, expect, spyOn, test } from "bun:test";
import { mkdirSync, mkdtempSync, realpathSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { HostModuleTransport, isModuleCallBodyValid } from "./hooks/context/module-transport";
import type { KernelTransportCall } from "./shared/kernel-client";
import { FakeKernel } from "./shared/kernel-client-testing/fake-kernel";
import * as rpcServer from "./shared/rpc-server";
import { freshPluginServer, HOST_CONFIG_ENV, isolateEnv } from "./testing/plugin-server";

const WITHHELD =
    "What Eidnara withheld by `retention.transient_tools` is in no memory and no summary, so no search finds it. A tool that only reads can be run again for a fresh result.";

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
                expect(text?.slice(text.indexOf("No results found"))).toBe(
                    `No results found for "${query}" in ${where}.${said}`,
                );
                replies.push(text?.replace(`"${query}"`, ""));
            }
            expect(replies[0]).toBe(replies[1]);
        }
    } finally {
        await (hooks.dispose as () => Promise<void>)();
    }
});

/** The transform's reply of a daemon that keeps the window as it came. */
function keptWindow(body: Record<string, unknown>) {
    const count = (body.native_messages as unknown[]).length;
    const kept = { op: "keep", source: "input", start: 0, count };
    const { base_revision } = body;
    return {
        status: "ok",
        action: "SOFT",
        boundary: null,
        base_revision,
        output_revision: `out-${base_revision}`,
        operations: [kept],
    };
}

// Rejects an entry that loses the list on the way to the hook, a hook that begins no request, a request that leaves ahead
// of the hook and keeps what the one before it named, a door that names nothing, and a plugin whose own check of the note's body refuses the member.
test.each([
    ["a tool is listed", ["vault"], true],
    ["the list cannot be read", "vault", true],
    ["none is listed", [], false],
])("a memory and a note of OpenCode's model name what the daemon was shown of the request while %s", async (_when, transient_tools, names) => {
    const directory = join(root, "project");
    const settings = {
        history_summarizer: { model: "fixture/made" },
        retention: { transient_tools },
    };
    writeFileSync(join(root, "config", "eidnara", "eidnara.jsonc"), JSON.stringify(settings));
    const kernel = new FakeKernel();
    let isAway = false;
    const written: unknown[] = [];
    spies.push(
        spyOn(HostModuleTransport.prototype, "call").mockImplementation(async (call) => {
            const body = call.body as Record<string, unknown>;
            if (call.method === "transform.boundary") return { anchors: [] };
            if (call.method === "transform") {
                if (isAway) throw new Error("no daemon");
                return keptWindow(body);
            }
            if (call.method === "kernel.commit" || call.method === "eidnara_note") {
                expect(isModuleCallBodyValid(call.method, body)).toBe(true);
                // As the wire has it, where a member without a value is none and `null` is one.
                const sent = JSON.parse(JSON.stringify(body));
                written.push("request_shown" in sent ? sent.request_shown : "nothing");
            }
            if (call.method === "eidnara_note")
                return { content: [{ type: "text", text: "Noted." }] };
            return kernel.reply(call as KernelTransportCall);
        }),
    );
    const time = { created: 1, completed: 2 };
    const asked = {
        info: { id: "msg_1", sessionID: "ses-names", role: "user", time },
        parts: [{ id: "p1", type: "text", text: "look" }],
    };
    const state = {
        status: "completed",
        input: {},
        output: "a lantern hums",
        time: { start: 1, end: 2 },
    };
    const answered = {
        info: { id: "msg_2", sessionID: "ses-names", role: "assistant", parentID: "msg_1", time },
        parts: [
            { id: "p2", type: "step-start" },
            { id: "p3", type: "tool", callID: "c1", tool: "vault", state },
        ],
    };
    const client = {
        config: { providers: async () => ({ data: { providers: [] } }) },
        session: {
            list: async () => [],
            messages: async () => ({ data: [] }),
            get: async () => ({ data: { directory } }),
        },
    };
    const server = await freshPluginServer();
    const hooks = await server({ directory, client });
    try {
        const send = hooks["experimental.chat.messages.transform"] as (
            input: object,
            output: { messages: unknown[] },
        ) => Promise<void>;
        const tools = hooks.tool as Record<
            string,
            { execute: (args: object, context: object) => Promise<string> }
        >;
        let calls = 0;
        const write = async () => {
            const callID = `call-${calls++}`;
            const context = { sessionID: "ses-names", directory, callID };
            // The same words again are no second memory, and then no commit.
            const content = `Keep lamp ${calls} lit.`;
            const memory = { action: "create", category: "CONSTRAINTS", content };
            await tools.eidnara_memory?.execute(memory, context);
            await tools.eidnara_note?.execute({ action: "write", content: "made" }, context);
            return written.splice(0);
        };
        await send({}, { messages: [asked] });
        const whole = names ? { end: "msg_1#1", results_behind: [] } : "nothing";
        expect(await write()).toEqual([whole, whole]);
        isAway = true;
        await send({}, { messages: [asked, answered] });
        const unshown = names ? { end: "msg_1#1", results_behind: ["vault"] } : "nothing";
        expect(await write()).toEqual([unshown, unshown]);
        isAway = false;
        // A request whose session cannot be told, and one whose array is none that the plugin reads.
        const unread = names ? { end: "msg_2#2", results_behind: [""] } : "nothing";
        const { sessionID: _, ...info } = asked.info;
        for (const messages of [[{ ...asked, info }], new Proxy([asked], {})]) {
            await send({}, { messages: [asked, answered] });
            const shown = names ? { end: "msg_2#2", results_behind: [] } : "nothing";
            expect(await write()).toEqual([shown, shown]);
            await send({}, { messages });
            expect(await write()).toEqual([unread, unread]);
        }
    } finally {
        await (hooks.dispose as () => Promise<void>)();
    }
});
