import { afterEach, beforeEach, describe, expect, spyOn, test } from "bun:test";
import { chmodSync, mkdirSync, mkdtempSync, rmSync, utimesSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { basename, join } from "node:path";
import { newNameNoticed } from "./hooks/context/hook";
import { configurePrincipal } from "./hooks/context/module-transport";
import { HostClient } from "./shared/host-client";
import { closeProcessHostClients } from "./shared/host-client/owner";
import * as hostLifecycle from "./shared/host-lifecycle";
import { __blankScreenForTest, holdScreen } from "./shared/notice-turn";
import { escapeRegex } from "./shared/redaction";
import {
    __resetNotificationStateForTests,
    acknowledgeNotifications,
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
import { encodedPath } from "./testing/switched-off-table";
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
    /** What OpenCode waits for ahead of its answer on a session. */
    let held: Record<string, Promise<void>>;
    /** The sessions whose record OpenCode does not give, each for so many reads. */
    let unread: Record<string, number>;

    beforeEach(() => {
        newNameNoticed.clear();
        unread = {};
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
        held = {};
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
        newNameNoticed.clear();
        rmSync(root, { recursive: true, force: true });
    });

    let saves = 0;
    /** Saves the user's file at a time of its own: two saves of one size within one step of the file system's clock would
     * be one file to the mark. */
    const save = (config: object) => {
        const file = join(root, "config/eidnara/eidnara.jsonc");
        writeFileSync(file, JSON.stringify(config));
        saves += 1;
        utimesSync(file, saves, saves);
    };
    /** Connects a terminal that shows `sessionId`, says that it has shown each answer, and puts each toast into `seen`. */
    const connectTerminal = (sessionId = "ses_open", seen = toasts) => {
        const scope = { sessionId, protocol: 2 };
        return registerNotificationSink({
            ...scope,
            send: ({ id, type, payload }) => {
                if (type === "toast") seen.push(String(payload.message));
                queueMicrotask(() => acknowledgeNotifications([id], scope));
                return true;
            },
        });
    };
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
            command: { list: async () => ({ data: [{ name: "review" }] }) },
            session: {
                list: async () => [],
                messages: async () => ({ data: [] }),
                get: async ({ path }: { path: { id: string } }) => {
                    await held[path.id];
                    unread[path.id] = (unread[path.id] ?? 0) - 1;
                    if ((unread[path.id] ?? 0) >= 0) throw new Error("no answer");
                    const data = {
                        id: path.id,
                        projectID: "project",
                        directory: path.id === "ses_elsewhere" ? join(root, "other") : directory,
                        title: "A session",
                        version: "1.19.6",
                        time: { created: path.id === "ses_fork" ? Date.now() : 1, updated: 1 },
                        ...(path.id === "ses_child" ? { parentID: "ses_open" } : {}),
                    };
                    return { data };
                },
            },
        };
        const hooks = (await (
            await freshPluginServer()
        )({ directory, client })) as Record<string, Hook>;
        const detail = details.at(-1) as Detail;
        const run = (hook: string, input: object, output: object) =>
            (hooks[hook] as Hook)(input, output);
        const prompt = (sessionID: string, text: string, mark: object = {}) => {
            const model = { providerID: "provider", modelID: "model" };
            const message = { id: `msg_${text}`, role: "user", sessionID };
            const parts = [{ type: "text", text, ...mark }];
            return run("chat.message", { sessionID, model }, { message, parts });
        };
        return {
            prompt,
            /** Ends a question of the agent's with `answer`, as OpenCode does when the user gives it. */
            answer: (sessionID: string, answer: string, end = Date.now()) => {
                const state = {
                    status: "completed",
                    input: { questions: [{ question: "Which?", options: [{ label: "jest" }] }] },
                    metadata: { answers: [[answer]] },
                    output: `User has answered your questions: "Which?"="${answer}". You can now continue with the user's answers in mind.`,
                    time: { start: end, end },
                };
                const ids = { id: `prt_${answer}`, messageID: "msg_question", callID: "call" };
                const part = { ...ids, sessionID, type: "tool", tool: "question", state };
                const event = { type: "message.part.updated", properties: { part } };
                return run("event", { event }, {});
            },
            /** Gives `words` to a command that runs in a subagent. */
            review: (sessionID: string, words: string) => {
                const command = { command: "review", sessionID, arguments: words };
                const agent = { type: "subtask", agent: "general", description: "review" };
                const part = { ...agent, command: "review", prompt: `Review ${words}` };
                return run("command.execute.before", command, { parts: [part] });
            },
            /** The status as text, and what the dialog has of the name and of capture. */
            status: async (sessionID: string) => {
                const command = { command: "eidnara-status", sessionID, arguments: "" };
                const disconnect = connectTerminal(sessionID, []);
                const text = await answerOf(run("command.execute.before", command, { parts: [] }));
                disconnect();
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

    const goesOn = (now: string, opened: string, kept: string) =>
        `Your file now names ${now}. This session was opened ${opened} and goes on so: what Eidnara keeps by itself of what you type is kept ${kept}. Restart OpenCode and start a new session for the new name.`;
    const OFF = { memory: { auto_capture: false } };
    const ALICE = { principal: "alice" };
    const BOB = { principal: "bob" };

    // Rejects a status and a prompt that say nothing, a notice at each message, words that are untrue of the case, a name that
    // is shown with its line break or past the length that the name's line shows, a name that counts as the session's own
    // where its bytes are others, and a route that is opened or goes on under the name of now. Each row: what the file held
    // at the start and holds then, how the sentence shows the file's name, and how the name's line shows the session's.
    test.each([
        ["a name for none", {}, ALICE, '"alice"', undefined],
        ["another name", BOB, ALICE, '"alice"', "bob"],
        ["a name of two lines", BOB, { principal: "al\nice" }, '"al\\u000aice"', "bob"],
        ["no name for one", BOB, {}, "nobody", "bob"],
        ["the session's name in capitals", BOB, { principal: "BOB" }, '"BOB"', "bob"],
        ["the session's name with a space behind it", BOB, { principal: "bob " }, '"bob "', "bob"],
        // A line shows 60 places of a name, a line break as six of them, and then says that it goes on.
        [
            "a long name of two lines for another such one",
            { principal: `bo\nb${"y".repeat(60)}` },
            { principal: `al\nice${"x".repeat(60)}` },
            `"al\\u000aice${"x".repeat(49)}…"`,
            `bo\\u000ab${"y".repeat(51)}…`,
        ],
    ])("%s is told by the status and by one notice, and changes no route", async (_case, before, after, now, own) => {
        const name = "principal" in before ? before.principal : undefined;
        const says =
            own === undefined
                ? goesOn(now, "under no name", "for the project")
                : goesOn(now, `as "${own}"`, `under "${own}"`);
        const line =
            own === undefined
                ? /^Name: none$/
                : new RegExp(`^Name: ${escapeRegex(own)} \\(from .*, read at .*\\)$`);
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

    // Rejects words by which a statement is kept where capture takes none of the session, or nobody says whether it does.
    test.each([
        ["the daemon takes nothing", {}, "off"],
        ["the daemon refuses the session", {}, "refused"],
        ["the plugin's own settings say no", OFF, "on"],
        ["the daemon cannot tell", {}, "unanswered"],
    ] as const)("where %s, the status and the notice claim of no statement that it is kept", async (_case, own, capture) => {
        save(own);
        Object.assign(daemon.status, { capture });
        connectTerminal();
        const opened = await open();
        save({ ...own, ...ALICE });
        await opened.prompt("ses_open", "Always use tabs.");
        const { text, dialog } = await opened.status("ses_open");
        const says = goesOn('"alice"', "under no name", "for the project");
        expect(dialog).toBe(`Name: none\n${says}`);
        expect(text).toContain(`\n\n${dialog}\n\n### Memory Project\n`);
        expect(toasts).toEqual([says]);
        if (own === OFF) expect(daemon.kept).toEqual([]);
        await opened.end();
    });

    // Rejects a comparison by the file's mark alone, a file that tells no name taken for one that names nobody, and a status
    // that stops saying that no name is in force where the file tells none.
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
            "No name is in force, so it is kept for the project, and any session of the project";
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
            // A file that no harness starts with. Its name is not the one that a restart would take.
            () => save({ ...ALICE, no_such_key: 1 }),
            () => save({ no_such_key: 1 }),
            () => writeFileSync(file, '{ "memory": {'),
            () => save({ principal: 7 }),
            () => rmSync(file),
            // One that cannot be read, beside an older one that no harness starts with. Root reads each file.
            () => {
                if (process.getuid?.() === 0) return;
                writeFileSync(file.slice(0, -1), JSON.stringify({ ...ALICE, no_such_key: 1 }));
                writeFileSync(file, "{}");
                chmodSync(file, 0);
            },
        ]) {
            change();
            await opened.type("ses_open", `Rule ${daemon.kept.length}.`);
            const { text, dialog, capture } = await opened.status("ses_open");
            expect([dialog, text.includes("Your file now names")]).toEqual([before.dialog, false]);
            // No name is in force while the file tells none, and the status goes on saying so.
            expect([capture, text.includes(says)]).toEqual([
                before.capture,
                before.text.includes(says),
            ]);
        }
        expect(toasts).toEqual([]);
        await opened.end();
    });

    // Rejects a comparison with the name that the process read last, a notice for each instance, a route that a start over
    // an unchanged file opens anew, and a text that is kept for whom another route of the process names.
    test("a session goes by its own route where another folder's start has read the new name", async () => {
        save({});
        connectTerminal();
        connectTerminal("ses_other");
        const first = await open();
        await first.type("ses_open", "Always run the linter.");
        const routes = daemon.roots.length;
        const third = await open("third");
        await first.type("ses_open", "Sort the imports.");
        expect(daemon.roots).toHaveLength(routes);
        await third.end();
        save(ALICE);
        const later = await open("other");
        await later.type("ses_other", "Always use tabs.");
        expect(toasts).toEqual([]);
        const says = goesOn('"alice"', "under no name", "for the project");
        await first.type("ses_open", "Never push on a Friday.");
        // The agent's memory tool keeps by the name that was read last, and the notice says so as the status does.
        const notice = `${says}\n${memoryReadsAs("alice")}`;
        expect(toasts).toEqual([notice]);
        // The memory commands of the process go by the name that was read last.
        expect((await first.status("ses_open")).dialog).toBe(
            `Name: none\n${memoryReadsAs("alice")}\n${says}`,
        );
        expect((await later.status("ses_other")).dialog).toMatch(/^Name: alice [^\n]*$/);
        // The other folder's instance is one more of the same process.
        save(BOB);
        await later.type("ses_other", "Keep the changelog short.");
        expect(toasts).toEqual([notice]);
        // Each text went over the route of its own session, beside a route of the process that names another person.
        expect(daemon.kept.map((kept) => kept.name)).toEqual([
            undefined,
            undefined,
            "alice",
            undefined,
            "alice",
        ]);
        await later.end();
        await first.end();
    });

    // Rejects a name that stands while the file that gives it has another one, in both directions, and a file that gives an
    // object behind its tokens alone taken for one that tells no name.
    test("a name that a {file:} gives is told as it stands now, and a name that goes beside a token is told as gone", async () => {
        const name = join(root, "name.txt");
        writeFileSync(name, "bob");
        // The name as a comment has it is no name that the file gives.
        const file = join(root, "config/eidnara/eidnara.jsonc");
        writeFileSync(
            file,
            `{\n// "principal": "bob",\n"principal": /* "bob" */ "{file:${name}}" }`,
        );
        connectTerminal();
        const opened = await open();
        await opened.type("ses_open", "Always run the linter.");
        const { dialog } = await opened.status("ses_open");
        expect(dialog).toMatch(/^Name: bob [^\n]*$/);
        writeFileSync(name, "alice");
        const says = goesOn('"alice"', 'as "bob"', 'under "bob"');
        expect((await opened.status("ses_open")).dialog).toBe(`${dialog}\n${says}`);
        // Without the file that gave it nobody can tell the name, and the one of the look before is not told on.
        rmSync(name);
        expect((await opened.status("ses_open")).dialog).toBe(dialog);
        writeFileSync(name, "bob");
        expect((await opened.status("ses_open")).dialog).toBe(dialog);
        rmSync(name);
        await opened.type("ses_open", "Always use tabs.");
        expect((await opened.status("ses_open")).dialog).toBe(dialog);
        expect(toasts).toEqual([]);
        writeFileSync(name, "4 000");
        writeFileSync(file, `{ "toast_duration_ms": {file:${name}} }`);
        await opened.type("ses_open", "Keep the changelog short.");
        expect((await opened.status("ses_open")).dialog).toBe(dialog);
        expect(toasts).toEqual([]);
        // The file parses now, and stands as it was.
        writeFileSync(name, "4000");
        await opened.type("ses_open", "Never push on a Friday.");
        expect(toasts).toEqual([goesOn("nobody", 'as "bob"', 'under "bob"')]);
        await opened.end();
    });

    // Rejects a notice that counts as shown where nobody saw it or where a terminal of another session took it, and one whose
    // words are of the file as it was when it began to wait.
    test("the notice waits for a terminal of its session and for its turn, and says what holds then", async () => {
        save({});
        const opened = await open();
        await opened.type("ses_open", "Always run the linter.");
        save(ALICE);
        // The desktop's server: OpenCode takes a toast there that no terminal shows.
        process.env.OPENCODE_CLIENT = "desktop";
        await opened.type("ses_open", "Always use tabs.");
        const elsewhere: string[] = [];
        connectTerminal("ses_another", elsewhere);
        await opened.type("ses_open", "Keep the changelog short.");
        expect([toasts, elsewhere]).toEqual([[], []]);
        connectTerminal();
        const { move } = movedTurnClock();
        holdScreen(1_000);
        await opened.type("ses_open", "Name each test by its rule.");
        save(BOB);
        await move(1_000);
        expect(toasts).toEqual([]);
        // One that still holds comes at its turn.
        holdScreen(1_000);
        await opened.type("ses_open", "Never push on a Friday.");
        expect(toasts).toEqual([]);
        await move(1_000);
        const says = goesOn('"bob"', "under no name", "for the project");
        expect([toasts, elsewhere]).toEqual([[says], []]);
        await opened.end();
    });

    // Rejects a notice that is spent on what nobody typed: a prompt that OpenCode keeps from the model, a subagent's, also one
    // that OpenCode's record names as such at a second read alone, an option of the agent's, and an answer that a fork copied.
    test("what nobody typed brings no notice, and an answer to a question of the agent's brings it", async () => {
        save(OFF);
        connectTerminal();
        for (const session of ["ses_child", "ses_fork"]) connectTerminal(session);
        const opened = await open();
        await opened.prompt("ses_open", "Always run the linter.");
        save({ ...OFF, ...ALICE });
        unread = { ses_child: 1 };
        await opened.prompt("ses_open", "Eidnara's own word.", { ignored: true });
        await opened.prompt("ses_open", "A reminder.", { synthetic: true });
        for (let turn = 0; turn < 2; turn += 1)
            await opened.prompt("ses_child", "Look for the flag.");
        await opened.answer("ses_open", "jest");
        await opened.answer("ses_fork", "vitest, always", Date.now() - 60_000);
        // The answer comes behind a call of the daemon, and so behind a notice that one of these brought.
        for (const session of ["ses_child", "ses_fork", "ses_open"]) await opened.status(session);
        expect(toasts).toEqual([]);
        await opened.answer("ses_open", "bun, always");
        await opened.status("ses_open");
        const says = goesOn('"alice"', "under no name", "for the project");
        expect(toasts).toEqual([says]);
        await opened.end();
    });

    // Rejects a notice for each session whose record OpenCode was still asked for as another one was told.
    test("two sessions that wait for OpenCode's word at once bring one notice", async () => {
        save(OFF);
        for (const session of ["ses_open", "ses_slow"]) connectTerminal(session);
        const opened = await open();
        save({ ...OFF, ...ALICE });
        const { move } = movedTurnClock();
        const word = Promise.withResolvers<void>();
        held = { ses_slow: word.promise };
        const slow = opened.prompt("ses_slow", "Always use tabs.");
        await opened.prompt("ses_open", "Never push on a Friday.");
        await opened.status("ses_open");
        const says = goesOn('"alice"', "under no name", "for the project");
        expect(toasts).toEqual([says]);
        word.resolve();
        await slow;
        await opened.status("ses_slow");
        await move(20_000);
        expect(toasts).toEqual([says]);
        await opened.end();
    });

    // Rejects a notice that passes over the words behind a command, which OpenCode hands to a subagent.
    test("the notice comes with words typed behind a command that runs in a subagent", async () => {
        save({});
        connectTerminal();
        const opened = await open();
        await opened.type("ses_open", "Always run the linter.");
        save(ALICE);
        await opened.review("ses_open", "main, and always use tabs");
        await waitFor(() => daemon.kept.length === 2, "the line");
        expect(daemon.kept.at(-1)).toEqual({ text: "main, and always use tabs", name: undefined });
        expect(toasts).toEqual([goesOn('"alice"', "under no name", "for the project")]);
        await opened.end();
    });

    // Rejects a look for the notice that pins the folder of the launch to a session whose record it could not read, one for
    // the session's route in that folder, and a notice that needs a terminal with Eidnara's part.
    test("the notice leaves the folder of a session's route to the calls that go there", async () => {
        save(OFF);
        const opened = await open();
        save({ ...OFF, ...ALICE });
        unread = { ses_elsewhere: 1 };
        await opened.prompt("ses_elsewhere", "Always use tabs.");
        await opened.status("ses_elsewhere");
        expect(new Set(daemon.roots.map((folder) => basename(folder)))).toEqual(new Set(["other"]));
        const later = await open("third");
        expect(toasts).toEqual([]);
        await opened.prompt("ses_elsewhere", "Never push on a Friday.");
        await opened.status("ses_elsewhere");
        expect(toasts).toEqual([goesOn('"alice"', "under no name", "for the project")]);
        await later.end();
        await opened.end();
    });

    // Rejects a start that does not hand on how the user's file stood, by which a status would go on telling what the daemon
    // decides by a file that it has read anew.
    test("a status is silent on what can be read later once the user's file is another one than at the start", async () => {
        const later = "can still be read into memory later";
        save({});
        mkdirSync(join(root, "project/.eidnara"));
        writeFileSync(join(root, "project/.eidnara/eidnara.jsonc"), JSON.stringify(OFF));
        const file = join(root, "config/eidnara/eidnara.jsonc");
        const summary = `fold authority eidnara; user config ${encodedPath(file)}; session ses`;
        Object.assign(daemon.status, { capture: "off", summary });
        const opened = await open();
        expect((await opened.status("ses_open")).text).toContain(later);
        save({ toast_duration_ms: 4_000 });
        const { text } = await opened.status("ses_open");
        expect(text).not.toContain(later);
        expect(text).toContain("Automatic capture is off");
        await opened.end();
    });
});
