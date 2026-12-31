import { afterEach, beforeEach, describe, expect, spyOn, test } from "bun:test";
import { mkdirSync, mkdtempSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { configurePrincipal } from "./hooks/context/module-transport";
import { HostClient } from "./shared/host-client";
import { closeProcessHostClients } from "./shared/host-client/owner";
import * as hostLifecycle from "./shared/host-lifecycle";
import { __blankScreenForTest, holdScreen } from "./shared/notice-turn";
import {
    __resetNotificationStateForTests,
    registerNotificationSink,
} from "./shared/rpc-notifications";
import { EidnaraRpcServer } from "./shared/rpc-server";
import { answerOf } from "./testing/command-answer";
import { daemonByName } from "./testing/daemon-by-name";
import { everyLogCall } from "./testing/every-log-call";
import { memoryReadsAs } from "./testing/named-person";
import {
    disposeInstance,
    freshPluginServer,
    HOST_CONFIG_ENV,
    isolateEnv,
} from "./testing/plugin-server";
import { waitFor } from "./testing/rpc-websocket";
import { movedTurnClock, noNoticeWaits } from "./testing/turn-clock";

type Hook = (input: unknown, output?: unknown) => Promise<void>;
type Detail = (body: {
    sessionId: string;
}) => Promise<{ personLine: string; captureStatus?: string }>;

describe("the user's file names another person while OpenCode runs", () => {
    let root: string;
    let restore: (() => void)[];
    let daemon: ReturnType<typeof daemonByName>;
    let details: Detail[];
    let toasts: string[];
    const forgetNotice = () =>
        Reflect.deleteProperty(globalThis, Symbol.for("eidnara.changed-name-notice-shown"));

    beforeEach(() => {
        forgetNotice();
        root = mkdtempSync(join(tmpdir(), "eidnara-changed-name-"));
        for (const name of ["config/eidnara", "project", "other"])
            mkdirSync(join(root, name), { recursive: true });
        // OpenCode's own compaction would be a conflict, and Eidnara would be off.
        const quiet = JSON.stringify({ compaction: { auto: false, prune: false } });
        for (const name of ["project", "other"])
            writeFileSync(join(root, name, "opencode.json"), quiet);
        const restoreEnv = isolateEnv([...HOST_CONFIG_ENV, "OPENCODE_CLIENT"]);
        process.env.XDG_CONFIG_HOME = join(root, "config");
        process.env.XDG_DATA_HOME = join(root, "data");
        daemon = daemonByName();
        details = [];
        toasts = [];
        const start = spyOn(EidnaraRpcServer.prototype, "start").mockResolvedValue(0 as never);
        const handle = spyOn(EidnaraRpcServer.prototype, "handle").mockImplementation(
            (method, handler) => {
                if (method === "status-detail") details.push(handler as unknown as Detail);
            },
        );
        const policy = spyOn(hostLifecycle, "createManagedLifecyclePolicy").mockReturnValue(
            daemon.policy as never,
        );
        const connect = spyOn(HostClient, "connect").mockResolvedValue(daemon.client as never);
        restore = [start, handle, policy, connect].map((spy) => () => spy.mockRestore());
        restore.push(restoreEnv);
        noNoticeWaits();
    });

    afterEach(() => {
        closeProcessHostClients();
        for (const undo of restore) undo();
        __blankScreenForTest();
        __resetNotificationStateForTests();
        configurePrincipal(undefined);
        forgetNotice();
        rmSync(root, { recursive: true, force: true });
    });

    const save = (config: object) =>
        writeFileSync(join(root, "config/eidnara/eidnara.jsonc"), JSON.stringify(config));
    /** The answer to a command goes there. A notice goes to OpenCode's own toasts. */
    const connectTerminal = () =>
        registerNotificationSink({ sessionId: "ses_terminal", protocol: 2, send: () => true });
    const open = async (name = "project") => {
        const directory = join(root, name);
        const client = {
            config: {
                providers: async () => ({
                    data: { providers: [{ id: "provider", options: {}, models: { model: {} } }] },
                }),
            },
            // OpenCode shows it in each of its terminals.
            tui: {
                showToast: async ({ body }: { body: { message: string } }) =>
                    void toasts.push(body.message),
            },
            session: {
                list: async () => [],
                messages: async () => ({ data: [] }),
                get: async ({ path }: { path: { id: string } }) => ({
                    data: {
                        id: path.id,
                        projectID: "project",
                        directory,
                        title: "A session",
                        version: "1.19.6",
                        time: { created: 1, updated: 1 },
                        ...(path.id === "ses_child" ? { parentID: "ses_open" } : {}),
                    },
                }),
            },
        };
        const hooks = (await (
            await freshPluginServer()
        )({ directory, client })) as Record<string, Hook>;
        const detail = details.at(-1) as Detail;
        const run = (hook: string, input: object, output: object) =>
            (hooks[hook] as Hook)(input, output);
        const prompt = (sessionID: string, text: string) => {
            const model = { providerID: "provider", modelID: "model" };
            const message = { id: `msg_${text}`, role: "user", sessionID };
            const parts = [{ type: "text", text }];
            return run("chat.message", { sessionID, model }, { message, parts });
        };
        return {
            prompt,
            /** The status as text, and what the dialog has of the name and of capture. */
            status: async (sessionID: string) => {
                const command = { command: "eidnara-status", sessionID, arguments: "" };
                const text = await answerOf(run("command.execute.before", command, { parts: [] }));
                const { personLine, captureStatus } = await detail({ sessionId: sessionID });
                return { text, dialog: personLine, capture: captureStatus };
            },
            /** Types `text` and ends the turn, once the daemon has it. */
            type: async (sessionID: string, text: string) => {
                await prompt(sessionID, text);
                await run(
                    "event",
                    { event: { type: "session.idle", properties: { sessionID } } },
                    {},
                );
                await waitFor(() => daemon.kept.some((kept) => kept.text === text), text);
            },
            end: () => disposeInstance(hooks, directory),
        };
    };

    const goesOn = (now: string, opened: string, kept?: string) =>
        `Your file now names ${now}. This session was opened ${opened} and goes on so${kept === undefined ? "" : `: what you state is kept ${kept}`}. Restart OpenCode and start a new session for the new name.`;
    const OFF = { memory: { auto_capture: false } };
    const ALICE = { principal: "alice" };
    const BOB = { principal: "bob" };

    // Rejects a status and a prompt that say nothing, a notice at each message, words that are untrue of the case, a name that
    // is shown with its line break, and a route that is opened or goes on under the name of now.
    test.each([
        ["a name for none", {}, ALICE, goesOn('"alice"', "under no name", "for the project")],
        ["another name", BOB, ALICE, goesOn('"alice"', 'as "bob"', 'under "bob"')],
        [
            "a name of two lines",
            BOB,
            { principal: "al\nice" },
            goesOn('"al\\u000aice"', 'as "bob"', 'under "bob"'),
        ],
        ["no name for one", BOB, {}, goesOn("nobody", 'as "bob"', 'under "bob"')],
    ])("%s is told by the status and by one notice, and changes no route", async (_case, before, after, says) => {
        const name = "principal" in before ? before.principal : undefined;
        const line = name === undefined ? /^Name: none$/ : /^Name: bob \(from .*, read at .*\)$/;
        const log = everyLogCall(spyOn);
        restore.push(() => log.restore());
        save(before);
        connectTerminal();
        const opened = await open();
        await opened.type("ses_open", "Always run the linter.");
        expect(toasts).toEqual([]);
        save(after);
        await opened.type("ses_open", "Always use tabs.");
        expect(toasts).toEqual([says]);
        await opened.type("ses_new", "Never push on a Friday.");
        for (const session of ["ses_open", "ses_new", "ses_without_a_route"]) {
            const { text, dialog, capture } = await opened.status(session);
            const [first, second, ...rest] = dialog.split("\n");
            expect([first, second, rest]).toEqual([expect.stringMatching(line), says, []]);
            expect(text).toContain(`\n\n${dialog}\n\n### Memory Project\n`);
            // Beside the word of a name in the file, none says that no name is set.
            const on = "Capture is on: Eidnara takes in what you say in this session for memory.";
            expect(capture).toBe(on);
            expect(text).toContain(`${on} Memory extraction waits`);
        }
        expect(log.calls).not.toEqual([]);
        expect(log.text()).not.toMatch(/Your file now names|alice|al\\*nice/);
        // A second change of the process is the status's alone.
        save({ principal: "caroline" });
        await opened.type("ses_open", "Keep the changelog short.");
        expect((await opened.status("ses_open")).dialog).toContain(
            'Your file now names "caroline".',
        );
        expect(toasts).toEqual([says]);
        expect(daemon.kept.map((kept) => kept.name)).toEqual(Array(4).fill(name));
        await opened.end();
    });

    // Rejects words on whom a statement is kept for where none is, and none where nobody says so. The notice has no answer of
    // the daemon at hand and goes by the plugin's own settings.
    test.each([
        ["the daemon takes nothing", {}, "off", false, true],
        ["the daemon refuses the session", {}, "refused", false, true],
        ["the settings that the plugin loaded say no", OFF, "on", false, false],
        ["the daemon does not say", {}, undefined, true, true],
        ["the daemon cannot tell", {}, "unanswered", true, true],
        ["OpenCode reads no file of a project", {}, "on", false, false, "1"],
    ] as const)("where %s, the words on whom a statement is kept for go by that", async (_case, own, capture, inStatus, inNotice, flag = undefined) => {
        if (flag !== undefined) process.env.OPENCODE_DISABLE_PROJECT_CONFIG = flag;
        save(own);
        Object.assign(daemon.status, { capture });
        connectTerminal();
        const opened = await open();
        save({ ...own, ...ALICE });
        await opened.prompt("ses_open", "Always use tabs.");
        const { text, dialog } = await opened.status("ses_open");
        const says = (isKept: boolean) =>
            goesOn('"alice"', "under no name", isKept ? "for the project" : undefined);
        expect(dialog).toBe(`Name: none\n${says(inStatus)}`);
        expect(text).toContain(`\n\n${dialog}\n\n### Memory Project\n`);
        expect(toasts).toEqual([says(inNotice)]);
        await opened.end();
    });

    // Rejects a comparison by the file's mark alone, and a file that tells no name taken for one that names nobody.
    test.each([
        ["a session with a name", BOB],
        ["a session without one", {}],
    ])("%s is told nothing new by an unchanged file, another key or a file that tells no name", async (_case, config) => {
        save(config);
        connectTerminal();
        const opened = await open();
        await opened.type("ses_open", "Always run the linter.");
        const before = await opened.status("ses_open");
        expect(before.dialog.split("\n")).toHaveLength(1);
        const says =
            "No name is set, so it is kept for the project, and any session of the project";
        expect([before.text.includes(says), before.capture?.includes(says)]).toEqual(
            Array(2).fill(!("principal" in config)),
        );
        const file = join(root, "config/eidnara/eidnara.jsonc");
        for (const change of [
            () => save(config),
            () => save({ ...config, toast_duration_ms: 4_000 }),
        ]) {
            change();
            await opened.type("ses_open", `Rule ${daemon.kept.length}.`);
            expect(await opened.status("ses_open")).toEqual(before);
        }
        // The status tells of these files behind its own words, and of the name nothing.
        for (const change of [
            () => save({ ...config, no_such_key: 1 }),
            () => writeFileSync(file, '{ "memory": {'),
            () => save({ principal: 7 }),
            () => rmSync(file),
        ]) {
            change();
            await opened.type("ses_open", `Rule ${daemon.kept.length}.`);
            const { text, dialog } = await opened.status("ses_open");
            expect([dialog, text.includes("Your file now names")]).toEqual([before.dialog, false]);
        }
        expect(toasts).toEqual([]);
        await opened.end();
    });

    // Rejects a comparison with the name that the process read last, and a notice for each instance.
    test("a session goes by its own route where another folder's start has read the new name", async () => {
        save({});
        connectTerminal();
        const first = await open();
        await first.type("ses_open", "Always run the linter.");
        save(ALICE);
        const later = await open("other");
        await later.type("ses_other", "Always use tabs.");
        expect(toasts).toEqual([]);
        const says = goesOn('"alice"', "under no name", "for the project");
        await first.type("ses_open", "Never push on a Friday.");
        expect(toasts).toEqual([says]);
        // The memory commands of the process go by the name that was read last.
        expect((await first.status("ses_open")).dialog).toBe(
            `Name: none\n${memoryReadsAs("alice")}\n${says}`,
        );
        expect((await later.status("ses_other")).dialog).toMatch(/^Name: alice [^\n]*$/);
        // The other folder's instance is one more of the same process.
        save(BOB);
        await later.type("ses_other", "Keep the changelog short.");
        expect(toasts).toEqual([says]);
        await later.end();
        await first.end();
    });

    // Rejects a name that is kept from ahead of a start's read, where the file that holds it is not the settings file.
    test("a name that a {file:} gives is told as it stood at the newest start", async () => {
        const name = join(root, "name.txt");
        writeFileSync(name, "bob");
        save({ principal: `{file:${name}}` });
        connectTerminal();
        const first = await open();
        await first.type("ses_open", "Always run the linter.");
        expect((await first.status("ses_open")).dialog).toMatch(/^Name: bob [^\n]*$/);
        writeFileSync(name, "alice");
        const later = await open("other");
        await first.type("ses_open", "Never push on a Friday.");
        expect(toasts).toEqual([goesOn('"alice"', 'as "bob"', 'under "bob"')]);
        expect((await later.status("ses_other")).dialog).toMatch(/^Name: alice [^\n]*$/);
        await later.end();
        await first.end();
    });

    // Rejects a notice that counts as shown where nobody saw it, one that a subagent's prompt brings, and one whose words are
    // of the file as it was when it began to wait.
    test("the notice waits for a terminal and for its turn, and says what holds then", async () => {
        save({});
        const opened = await open();
        await opened.type("ses_open", "Always run the linter.");
        save(ALICE);
        // The desktop's server: OpenCode takes a toast there that no terminal shows.
        process.env.OPENCODE_CLIENT = "desktop";
        await opened.type("ses_open", "Always use tabs.");
        expect(toasts).toEqual([]);
        connectTerminal();
        await opened.prompt("ses_child", "Look for the flag.");
        // The answer comes behind a call of the daemon, and so behind a notice that the prompt brought.
        const child = await opened.status("ses_child");
        // Nothing that is said there is taken.
        const says = goesOn('"alice"', "under no name");
        expect([child.text.includes(says), child.dialog]).toEqual([true, `Name: none\n${says}`]);
        expect(toasts).toEqual([]);
        const { move } = movedTurnClock();
        holdScreen(1_000);
        await opened.type("ses_open", "Keep the changelog short.");
        // A key that Eidnara does not know leaves the name beside it as it stands.
        save({ ...BOB, no_such_key: 1 });
        await move(1_000);
        expect(toasts).toEqual([]);
        // One that still holds comes at its turn.
        holdScreen(1_000);
        await opened.type("ses_open", "Never push on a Friday.");
        expect(toasts).toEqual([]);
        await move(1_000);
        expect(toasts).toEqual([goesOn('"bob"', "under no name", "for the project")]);
        await opened.end();
    });
});
