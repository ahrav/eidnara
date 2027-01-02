import { afterEach, beforeEach, expect, mock, spyOn, test } from "bun:test";
import { createHash } from "node:crypto";
import { mkdirSync, mkdtempSync, realpathSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { HostModuleTransport } from "./hooks/context/module-transport";
import type { KernelTransportCall } from "./shared/kernel-client";
import { FakeKernel } from "./shared/kernel-client-testing/fake-kernel";
import { MAX_NOTICE_WORDS, wordsIn } from "./shared/notice-limit";
import { __blankScreenForTest, inTurn } from "./shared/notice-turn";
import {
    __resetNotificationStateForTests,
    registerNotificationSink,
} from "./shared/rpc-notifications";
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
    "`retention.transient_tools` does not name `bash`, so it does not reach what a shell line between backquotes behind `!` in a command's text prints: it stands in your message, and Eidnara keeps it. To keep it out from now on, list `bash` and start OpenCode again.";
const RESOURCE_KEPT =
    "`retention.transient_tools` does not name `read`, so it does not reach what a resource of an MCP server holds that you name with `@`: it stands in your message, and Eidnara keeps it. To keep it out from now on, list `read` and start OpenCode again.";
const NOT_SHOWN = "a notice of what the list does not reach was not shown";
/** What the shell line printed and what the resource holds, as OpenCode 1.19.6 hands them to the two hooks. */
const PRINTED = "a made up vermilion lantern by the quay";
const HELD = "a made up saffron anchor in the shed";
const READS = "Reading MCP resource: ledger (harbor://ledger)";

// Rejects a notice under no list or with Eidnara off, for a command without a shell line, for a file that the prompt names,
// for a typed line that begins as OpenCode's own or for a line typed behind one of Eidnara's commands; a shell line looked
// for in the template alone or in the typed words alone; a second notice of a kind in a session; a mark that holds for every
// session or for both kinds, or that stays where no terminal took the notice; a notice in a terminal of another session; a
// hook that fails where no terminal takes the notice, where a template cannot be read or where a part has no text; and a
// notice or a log line with a word of what was given or of what was thrown.
test.each([
    ["a tool is listed", ["vault"], true, 1],
    ["none is listed", [], true, 0],
    ["a tool is listed and Eidnara is off", ["vault"], false, 0],
] as const)("OpenCode says once in a session what the list does not reach of a command's shell line and of a resource while %s", async (_when, transient_tools, enabled, told) => {
    const directory = join(root, "project");
    // With capture on, the instance's end waits for a daemon, and none runs here.
    const settings = {
        enabled,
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
    /** Settles behind every notice that waits for the screen. */
    const settled = () => inTurn(client, { isAhead: false, holds: () => false }, () => false);
    const server = await freshPluginServer();
    const hooks = (await server({ directory, client })) as Record<
        string,
        (input: object, output?: object) => Promise<void>
    >;
    const logs = everyLogCall(spyOn);
    /** The warnings of the log that speak of what the list does not reach. */
    const said = () => logs.warned.flat().filter((line) => String(line).includes("does not reach"));
    try {
        const shell = "Sum up !`cat ledger` and $ARGUMENTS";
        // A template that cannot be read, and an error whose own name cannot be read either.
        const unread = Object.defineProperty(new Error(PRINTED), "name", {
            get: () => {
                throw new Error(HELD);
            },
        });
        const trap = Object.defineProperty({}, "template", {
            get: () => {
                throw unread;
            },
        });
        const commands = { pier: { template: shell }, plain: { template: "Say $ARGUMENTS" }, trap };
        const filled = { formed: { template: "Sum up !$1" }, dropped: { template: "Say $2" } };
        const odd = { " odd": { template: shell } };
        await hooks.config?.({ command: { ...commands, ...filled, ...odd } });
        const run = async (sessionID: string, command: string, typed = "words") => {
            const output = { parts: [{ type: "text", text: `Sum up ${PRINTED} and ${typed}` }] };
            await hooks["command.execute.before"]?.(
                { command, sessionID, arguments: typed },
                output,
            );
            return output.parts;
        };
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
        expect(said()).toEqual([]);
        for (const _again of [1, 2]) await run("ses-a", "pier");
        for (const _again of [1, 2]) await say("ses-a", READS, HELD);
        // No terminal takes the first notice of the second session, and one takes the next.
        hasTerminal = false;
        await run("ses-b", "plain", "!`cat ledger`");
        await settled();
        hasTerminal = true;
        for (const _again of [1, 2]) await run("ses-b", "plain", "!`cat ledger`");
        // Neither a template that cannot be read nor a part without its text holds its message back: Eidnara's own hooks
        // mark what was typed behind the command, and the file that an editor gave with the message.
        const behindTrap = await run("ses-c", "trap");
        if (enabled)
            expect(behindTrap).toEqual([expect.objectContaining({ metadata: expect.anything() })]);
        const attached = { type: "text", text: "[/ledger]\nwords" };
        const lacksText = { message: {}, parts: [{ type: "text", synthetic: true }, attached] };
        const asItWas = isolateEnv(["OPENCODE_CLIENT"]);
        process.env.OPENCODE_CLIENT = "acp";
        const went = hooks["chat.message"]?.({ sessionID: "ses-c" }, lacksText);
        await Promise.resolve(went).finally(asItWas);
        expect("metadata" in attached).toBe(enabled);
        await settled();
        const title = "⚠️ Eidnara keeps this text";
        const shown = [SHELL_LINE_KEPT, RESOURCE_KEPT, SHELL_LINE_KEPT].slice(0, 3 * told);
        expect(toasts).toEqual(shown.map((message) => expect.objectContaining({ title, message })));
        expect(said()).toEqual(
            [...shown, NOT_SHOWN].slice(0, 4 * told).map((line) => `[eidnara] ${line}`),
        );
        // Two terminals with Eidnara's part: the one that shows the session takes its notice, and the other gets none.
        const seen: Record<string, unknown[]> = { "ses-d": [], "ses-e": [] };
        for (const sessionId of Object.keys(seen))
            registerNotificationSink({
                sessionId,
                protocol: 2,
                send: (sent) => seen[sessionId]?.push(sent.payload),
            });
        await say("ses-d", READS, HELD);
        // No terminal shows this session, so its notice waits for the next such message.
        for (const _again of [1, 2]) await say("ses-f", READS, HELD);
        // One of Eidnara's own commands takes the typed words as they stand: what a line in them printed is lost.
        await run("ses-g", "eidnara-status", "!`cat ledger`").catch(() => undefined);
        await settled();
        const inOwn = [RESOURCE_KEPT].slice(0, told);
        expect(seen).toEqual({
            "ses-d": inOwn.map((message) => expect.objectContaining({ title, message })),
            "ses-e": [],
        });
        expect(toasts).toHaveLength(shown.length);
        expect(said()).toHaveLength(6 * told);
        for (const text of [logs.text(), JSON.stringify([toasts, seen])])
            for (const given of [PRINTED, HELD, "cat ledger", "harbor://"])
                expect(text).not.toContain(given);
        for (const message of shown) expect(wordsIn(message)).toBeLessThanOrEqual(MAX_NOTICE_WORDS);
        // Beside its typed record, the part of a command whose text ran a shell line says that one ran, whatever the list
        // says: the daemon shows that text as not typed. The record is the SHA-256 of the part's text, so that it counts
        // beside that text alone. The text is filled as OpenCode fills it, so a placeholder can form a line and can drop one;
        // of a command that the plugin does not know, the typed words are looked at as they stand. Rejects the record on a
        // command that ran none, whose part stays as it was to the byte, or on none whose name is no typed line; a look at the
        // template and the typed words side by side, or at the words as a replacement; a record of anything but the text; and
        // a template that cannot be read whose command is marked or fails; a record that the message's hook loses; an older
        // record that stays on a command that ran none; and a record on a text in the form of an attachment.
        const typedLine = "!`cat ledger`";
        const digest = (text: string) => createHash("sha256").update(text).digest("hex");
        // As `sha256sum` gives it for the 56 bytes of the first command's text.
        const first = "be0d2aa106a666d05b21689459b0029c0e43c3bdb748a428a00cf04a067dc56e";
        expect(digest(`Sum up ${PRINTED} and words`)).toBe(first);
        for (const [command, typed, ran] of [
            ["pier", "words", true],
            [" odd", "words", true],
            ["plain", typedLine, true],
            ["formed", "`cat ledger`", true],
            ["unknown", "!`echo $`", true],
            ["plain", "words", false],
            ["dropped", `${typedLine} words`, false],
            ["trap", "words", false],
        ] as const) {
            const text = `Sum up ${PRINTED} and ${typed}`;
            const line = { "eidnara-typed": command === " odd" ? false : `/${command} ${typed}` };
            const record = enabled && {
                metadata: { ...line, ...(ran && { "eidnara-typed-ran": digest(text) }) },
            };
            const parts = await run("ses-h", command, typed);
            expect(parts).toEqual([{ type: "text", text, ...record }]);
            // The record stands behind the message's hook as it stood ahead of it.
            const message = { id: "m-h", sessionID: "ses-h", role: "user" };
            await hooks["chat.message"]?.({ sessionID: "ses-h" }, { message, parts });
            const [kept] = parts as { metadata?: Record<string, unknown> }[];
            expect(kept?.metadata?.["eidnara-typed-ran"]).toBe(
                enabled && ran ? digest(text) : undefined,
            );
        }
        // A command that ran no shell line takes an older record off its part, and a text in the form of an editor's
        // attachment, which a list can withhold, gets none. With Eidnara off nothing is written, so nothing is taken off.
        for (const [command, text] of [
            ["plain", `Sum up ${PRINTED}`],
            ["pier", `[/notes.md]\n${PRINTED}`],
        ] as const) {
            const older = { "eidnara-typed-ran": digest(text) };
            const output = { parts: [{ type: "text", text, metadata: { ...older } }] };
            await hooks["command.execute.before"]?.(
                { command, sessionID: "ses-h", arguments: "words" },
                output,
            );
            const typed = { "eidnara-typed": `/${command} words` };
            expect(output.parts).toEqual([
                { type: "text", text, metadata: enabled ? typed : older },
            ]);
        }
    } finally {
        logs.restore();
        __blankScreenForTest();
        __resetNotificationStateForTests();
        await (hooks.dispose as () => Promise<void>)();
    }
});

const PASSED =
    "Eidnara cannot tell where a file ends that your editor puts into a slash command, so it keeps nothing of what stands behind the file's name there. If words of yours stand there, send them again in a message of their own, and type them ahead of the file the next time.";

// Rejects a mark under a list that does not take the tool, or with Eidnara off; a look at the configuration's templates alone,
// which has none of a skill's; a template of an MCP prompt, which OpenCode's list shows as an object, or a list that fails,
// taken for one without a shell line; a text that is withheld whole with no record of the typed line; a command of
// Eidnara's own that is looked at; silence where an editor put a file into a command, behind the first time too; a word of it
// where no editor did; a notice that what is kept out is kept; and a log line that holds what was given.
test.each([
    ["it names both tools", ["rea*", "bash"], true, ["read", "bash"]],
    ["it cannot be read", "vault", true, ["read", "bash"]],
    ["it names `read` alone", ["read"], true, ["read"]],
    ["it names `bash` alone", ["bash"], true, ["bash"]],
    ["it names another", ["vault"], true, []],
    ["it names none", [], true, []],
    ["Eidnara is off", ["read", "bash"], false, []],
] as const)("OpenCode's plugin marks what is given with a message as her list has it: %s", async (_when, transient_tools, enabled, taken) => {
    const directory = join(root, "project");
    const settings = {
        enabled,
        history_summarizer: { model: "fixture/made" },
        memory: { auto_capture: false },
        retention: { transient_tools },
    };
    writeFileSync(join(root, "config", "eidnara", "eidnara.jsonc"), JSON.stringify(settings));
    const listed = [
        { name: "skill", template: "Sum up !`cat ledger`" },
        { name: "tidy", template: "Say so" },
        { name: "prompt", template: {} },
    ];
    let hasList = true;
    const list = mock(async () => {
        if (!hasList) throw new Error(PRINTED);
        return { data: listed };
    });
    const toasts: string[] = [];
    const showToast = async ({ body }: { body: { message: string } }) => toasts.push(body.message);
    const client = {
        config: { providers: async () => ({ data: { providers: [] } }) },
        session: {
            list: async () => [],
            messages: async () => ({ data: [] }),
            get: async () => ({ data: { directory } }),
        },
        command: { list },
        tui: { showToast },
    };
    let now = 0;
    __blankScreenForTest({ now: () => now, wait: async (ms) => void (now += ms) });
    const server = await freshPluginServer();
    const hooks = (await server({ directory, client })) as Record<
        string,
        (input: object, output?: object) => Promise<void>
    >;
    const logs = everyLogCall(spyOn);
    const takes = (tool: string) => (taken as readonly string[]).includes(tool);
    const marks = (part: { metadata?: Record<string, unknown> }) =>
        part.metadata?.["eidnara-given"];
    try {
        await hooks.config?.({
            command: { pier: { template: "Sum up !`cat ledger` and $ARGUMENTS" } },
        });
        const run = async (command: string, typed: string, text: string, type = "text") => {
            const part: { metadata?: Record<string, unknown> } & object =
                type === "text" ? { type, text } : { type, prompt: text };
            const input = { command, sessionID: "ses-a", arguments: typed };
            await hooks["command.execute.before"]?.(input, { parts: [part] }).catch(
                () => undefined,
            );
            return part;
        };
        const all = (text: string) => Buffer.byteLength(text);
        const whole = takes("bash") ? { tools: ["bash"] } : undefined;
        const filled = `Sum up ${PRINTED} and so`;
        const at = [7, 7 + PRINTED.length, filled.length];
        expect(marks(await run("pier", "so", filled))).toEqual(whole && { ...whole, at });
        const printed = `Sum up ${PRINTED}`;
        const ofSkill = { ...whole, at: [7, all(printed), all(printed)] };
        expect(marks(await run("skill", "", printed))).toEqual(whole && ofSkill);
        expect(marks(await run("tidy", "", "Say so"))).toBeUndefined();
        const ofPrompt = await run("prompt", "so", printed);
        expect(marks(ofPrompt)).toEqual(whole);
        expect(ofPrompt.metadata?.["eidnara-typed-ran"]).toBe(
            whole && createHash("sha256").update(printed).digest("hex"),
        );
        hasList = false;
        expect(marks(await run("tidy", "", "Say so"))).toEqual(whole);
        hasList = true;
        expect(marks(await run("eidnara-status", "", PRINTED))).toBeUndefined();
        // The command of a subagent goes on as the first message of its session.
        expect(marks(await run("pier", "so", filled, "subtask"))).toEqual(whole);
        const say = async (...parts: { metadata?: Record<string, unknown> }[]) => {
            const message = { id: "m1", sessionID: "ses-b", role: "user" };
            await hooks["chat.message"]?.({ sessionID: "ses-b" }, { message, parts });
            return parts.map(marks);
        };
        const text = (text: string, synthetic = false) => ({ type: "text", text, synthetic });
        expect(await say(text(filled))).toEqual([whole && { ...whole, at }]);
        const picture = { type: "file", mime: "image/png", url: "data:image/png;base64,AAAA" };
        const read = takes("read") ? { tools: ["read"] } : undefined;
        expect(await say(text("so"), text(READS, true), text(HELD, true), picture)).toEqual([
            undefined,
            undefined,
            read,
            read,
        ]);
        expect(list.mock.calls.length > 0).toBe(taken.length > 0);
        expect(toasts).not.toContain(PASSED);
        // What an editor put into a command stands behind its name there, and nobody can tell its end.
        const typed = `so [/w/ledger] ${HELD} or`;
        // No other client puts a file there, so she typed it.
        expect(marks(await run("tidy", typed, `Say so\n\n${typed}`))).toBeUndefined();
        const asItWas = isolateEnv(["OPENCODE_CLIENT"]);
        process.env.OPENCODE_CLIENT = "acp";
        try {
            for (const _again of [1, 2]) {
                const part = await run("tidy", typed, `Say so\n\n${typed}`);
                const place = [23, 23 + HELD.length + 3, 23 + HELD.length + 3];
                expect(marks(part)).toEqual(read && { ...read, at: place });
            }
        } finally {
            asItWas();
        }
        await inTurn(client, { isAhead: false, holds: () => false }, () => false);
        const isListed = enabled && transient_tools.length > 0;
        const told = [
            ...(isListed && !takes("bash") ? [SHELL_LINE_KEPT] : []),
            ...(isListed && !takes("read") ? [RESOURCE_KEPT] : []),
            ...(read ? [PASSED, PASSED] : []),
        ];
        const isOne = (line: unknown) => /does not reach|cannot tell/.test(String(line));
        expect(toasts.filter(isOne)).toEqual(told);
        const logged = logs.warned.flat().filter(isOne);
        expect(logged).toEqual(told.map((message) => `[eidnara] ${message}`));
        for (const word of [PRINTED, HELD, "cat ledger", "/w/ledger"])
            expect(logs.text()).not.toContain(word);
        expect(wordsIn(PASSED)).toBeLessThanOrEqual(MAX_NOTICE_WORDS);
    } finally {
        logs.restore();
        __blankScreenForTest();
        __resetNotificationStateForTests();
        await (hooks.dispose as () => Promise<void>)();
    }
});
