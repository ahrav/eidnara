import { afterEach, beforeEach, expect, spyOn, test } from "bun:test";
import { mkdirSync, mkdtempSync, realpathSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { HostModuleTransport } from "./hooks/context/module-transport";
import type { KernelTransportCall } from "./shared/kernel-client";
import { FakeKernel } from "./shared/kernel-client-testing/fake-kernel";
import { MAX_NOTICE_WORDS, wordsIn } from "./shared/notice-limit";
import { __blankScreenForTest, inTurn } from "./shared/notice-turn";
import * as rpcServer from "./shared/rpc-server";
import { everyLogCall } from "./testing/every-log-call";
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

const SHELL_LINE_KEPT =
    "`retention.transient_tools` does not reach what a shell line between backquotes behind `!` in a command's text prints: it stands in your message, and Eidnara keeps it. To keep it out, take the line out of the command and have the agent run it with a tool that you list.";
const RESOURCE_KEPT =
    "`retention.transient_tools` does not reach what a resource of an MCP server holds that you name with `@`: it stands in your message, and Eidnara keeps it. To keep it out, have the agent fetch it with a tool that you list, where the server has one.";
/** What the shell line printed and what the resource holds, as OpenCode 1.19.6 hands them to the two hooks. */
const PRINTED = "a made up vermilion lantern by the quay";
const HELD = "a made up saffron anchor in the shed";
const READS = "Reading MCP resource: ledger (harbor://ledger)";

// Rejects a notice under no list, for a command without a shell line, for a file that the prompt names or for a typed line that
// begins as OpenCode's own; a shell line looked for in the template alone or in the typed words alone; a second notice of a kind in a
// session; a mark that holds for every session or for both kinds; a hook that fails where no terminal takes the notice or where
// the look at a part fails; and a notice or a log line with a word of what was given.
test.each([
    ["a tool is listed", ["vault"], 1],
    ["the list cannot be read", "vault", 1],
    ["none is listed", [], 0],
] as const)("OpenCode says once in a session what the list does not reach of a command's shell line and of a resource while %s", async (_when, transient_tools, told) => {
    const directory = join(root, "project");
    // With capture on, the instance's end waits for a daemon, and none runs here.
    const settings = {
        history_summarizer: { model: "fixture/made" },
        memory: { auto_capture: false },
        retention: { transient_tools },
    };
    writeFileSync(join(root, "config", "eidnara", "eidnara.jsonc"), JSON.stringify(settings));
    const toasts: { title: string; message: string }[] = [];
    let hasTerminal = true;
    const client = {
        config: { providers: async () => ({ data: { providers: [] } }) },
        session: {
            list: async () => [],
            messages: async () => ({ data: [] }),
            get: async () => ({ data: { directory } }),
        },
        tui: {
            showToast: async ({ body }: { body: { title: string; message: string } }) => {
                if (!hasTerminal) throw new Error("no terminal");
                toasts.push(body);
                return { data: true };
            },
        },
    };
    // Each notice has the screen for its time, and the next one waits for it.
    let now = 0;
    __blankScreenForTest({ now: () => now, wait: async (ms) => void (now += ms) });
    const server = await freshPluginServer();
    const hooks = (await server({ directory, client })) as Record<
        string,
        (input: object, output?: object) => Promise<void>
    >;
    const logs = everyLogCall(spyOn);
    try {
        const shell = "Sum up !`cat ledger` and $ARGUMENTS";
        await hooks.config?.({
            command: { pier: { template: shell }, plain: { template: "Say $ARGUMENTS" } },
        });
        const run = (sessionID: string, command: string, typed = "words") =>
            hooks["command.execute.before"]?.(
                { command, sessionID, arguments: typed },
                { parts: [{ type: "text", text: `Sum up ${PRINTED} and ${typed}` }] },
            );
        const say = (sessionID: string, ...read: string[]) =>
            hooks["chat.message"]?.(
                { sessionID },
                {
                    message: { id: "m1", sessionID, role: "user" },
                    parts: [
                        { type: "text", text: `${READS} is what I typed of @ledger` },
                        ...read.map((text) => ({ type: "text", synthetic: true, text })),
                    ],
                },
            );
        await run("ses-a", "plain");
        await say("ses-a");
        await say(
            "ses-a",
            'Called the Read tool with the following input: {"filePath":"/ledger"}',
            HELD,
        );
        for (const _again of [1, 2]) await run("ses-a", "pier");
        for (const _again of [1, 2]) await say("ses-a", READS, HELD);
        hasTerminal = false;
        await run("ses-b", "plain", "!`cat ledger`");
        await say("ses-b", READS, HELD);
        // A part that OpenCode's own schema does not allow: the look at it fails, and the message goes on.
        const lacksText = { message: {}, parts: [{ type: "text", synthetic: true }] };
        await hooks["chat.message"]?.({ sessionID: "ses-c" }, lacksText);
        // Its turn comes behind every notice that waits for the screen.
        await inTurn(client, { isAhead: false, holds: () => false }, () => false);
        const both = [SHELL_LINE_KEPT, RESOURCE_KEPT].slice(0, 2 * told);
        const title = "⚠️ Eidnara keeps this text";
        expect(toasts).toEqual(both.map((message) => expect.objectContaining({ title, message })));
        const failed = ["a notice was not shown: TypeError"].slice(0, told);
        expect(logs.warned).toEqual(
            [...both, ...both, ...failed].map((message) => [`[eidnara] ${message}`]),
        );
        for (const text of [logs.text(), JSON.stringify(toasts)])
            for (const given of [PRINTED, HELD, "cat ledger", "harbor://"])
                expect(text).not.toContain(given);
        for (const message of both) expect(wordsIn(message)).toBeLessThanOrEqual(MAX_NOTICE_WORDS);
    } finally {
        logs.restore();
        __blankScreenForTest();
        await (hooks.dispose as () => Promise<void>)();
    }
});
