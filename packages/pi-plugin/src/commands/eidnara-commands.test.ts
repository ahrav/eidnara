import { describe, expect, it, spyOn } from "bun:test";
import { mkdirSync, mkdtempSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import type { ExtensionAPI } from "@earendil-works/pi-coding-agent";
import { resolveProjectRootDirectory } from "@eidnara/opencode/features/context/project-identity";
import { configurePrincipal } from "@eidnara/opencode/hooks/context/module-transport";
import { NOT_UP_STATUS } from "@eidnara/opencode/hooks/context/not-up";
import type { RustModeModuleClient } from "@eidnara/opencode/hooks/context/transform-session-client";
import * as askedModels from "@eidnara/opencode/shared/asked-models";
import { setHarness } from "@eidnara/opencode/shared/harness";
import { WaiterDetachedError } from "@eidnara/opencode/shared/host-lifecycle/policy";
import * as loggerModule from "@eidnara/opencode/shared/logger";
import {
    CAPTURE_QUEUE,
    ONE_RESTS,
    severalRest,
} from "@eidnara/opencode/testing/capture-queue-block";
import {
    checkoutTree,
    OWN_PROJECT_SENTENCE,
    sharedFolderSentence,
} from "@eidnara/opencode/testing/checkout-tree";
import { ALICE, ALICE_LINE, evenBlanks } from "@eidnara/opencode/testing/named-person";
import { plain } from "@eidnara/opencode/testing/plain";
import { createFakePi, fakeContext, fakeKernelResolver } from "../__tests__/test-utils";
import { registerCtxFlushCommand } from "./eidnara-flush";
import { registerCtxRecompCommand } from "./eidnara-recomp";
import { registerCtxStatusCommand } from "./eidnara-status";
import { type CtxStatusEntryData, shownEntryText } from "./pi-command-utils";

// As the extension does when Pi loads it.
setHarness("pi");

/** The harness cwd is not a git checkout, so the route root is its canonical spelling. */
const CWD = "/tmp/pi";
const CWD_ROOT = resolveProjectRootDirectory(CWD);

interface RecordedCall {
    method: string;
    body: Record<string, unknown>;
    timeoutMs?: number;
    projectRoot: string;
}

function fakeModuleClient(respond: (call: RecordedCall) => unknown) {
    const calls: RecordedCall[] = [];
    const client: RustModeModuleClient = {
        call: async (args) => {
            const call: RecordedCall = {
                method: args.method,
                body: args.body as Record<string, unknown>,
                timeoutMs: (args as { timeoutMs?: number }).timeoutMs,
                projectRoot: args.projectRoot,
            };
            calls.push(call);
            return respond(call);
        },
    };
    return { calls, client };
}

function harness() {
    const fake = createFakePi();
    const entries: CtxStatusEntryData[] = [];
    const footer: Array<string | undefined> = [];
    const pi = {
        ...fake.pi,
        appendEntry: (_type: string, data: CtxStatusEntryData) => {
            entries.push(data);
        },
    } as unknown as ExtensionAPI;
    const run = async (name: string, args = "", ctx: Record<string, unknown> = {}) => {
        const command = fake.commands.get(name) as {
            handler: (args: string, ctx: unknown) => Promise<void>;
        };
        const base = fakeContext("ses-1", CWD);
        await command.handler(args, {
            ...base,
            hasUI: false,
            ui: {
                ...base.ui,
                setStatus: (_key: string, text: string | undefined) => {
                    footer.push(text);
                },
            },
            ...ctx,
        });
        return entries;
    };
    return { pi, run, footer };
}

describe("Pi /eidnara-flush", () => {
    it("reads what waits ahead of session.flush and names it", async () => {
        const { pi, run } = harness();
        const module = fakeModuleClient(({ method }) => ({
            result: method === "session.flush" ? { armed: true } : { pending_drop_count: 1 },
        }));
        registerCtxFlushCommand(pi, { moduleClient: module.client });
        const [entry] = await run("eidnara-flush");
        expect(module.calls).toEqual(
            ["session.status", "session.flush"].map((method) => ({
                method,
                body: { method, session_id: "ses-1" },
                timeoutMs: method === "session.status" ? 2_000 : undefined,
                projectRoot: CWD_ROOT,
            })),
        );
        expect(entry?.text).toContain(
            "Flushed: 1 dropped part waited. Your next message takes in what it can of that.",
        );
        expect(entry?.level).toBe("success");
    });

    it("reports nothing pending when the daemon is not armed", async () => {
        const { pi, run } = harness();
        const module = fakeModuleClient(() => ({ armed: false }));
        registerCtxFlushCommand(pi, { moduleClient: module.client });
        const [entry] = await run("eidnara-flush");
        expect(entry?.text).toContain("No pending operations to flush.");
    });

    it("renders a module failure as an error entry", async () => {
        const { pi, run } = harness();
        const module = fakeModuleClient(() => {
            throw new Error("daemon down");
        });
        registerCtxFlushCommand(pi, { moduleClient: module.client });
        const [entry] = await run("eidnara-flush");
        expect(entry?.text).toContain("Error: Failed to flush context operations. daemon down");
        expect(entry?.level).toBe("error");
    });

    it("refuses in compaction-off mode without calling the daemon", async () => {
        const { pi, run } = harness();
        const module = fakeModuleClient(() => ({}));
        registerCtxFlushCommand(pi, {
            moduleClient: module.client,
            compactionOff: "a cause",
        });
        const [entry] = await run("eidnara-flush");
        expect(entry?.text).toBe("Unavailable: Eidnara compaction is disabled (a cause).");
        expect(module.calls).toHaveLength(0);
    });
});

describe("Pi /eidnara-status", () => {
    const statusDeps = (moduleClient: RustModeModuleClient, compactionOff?: string) => ({
        moduleClient,
        compactionOff,
        kernelClient: fakeKernelResolver().kernelClient,
        resolveProjectSettings: () => ({ projectIdentity: "proj", beginsWithMemories: true }),
    });
    const DAEMON_STATUS = {
        usage: { current_total_input_tokens: 42_000, context_limit_tokens: 100_000 },
        boundary_present: true,
        coverage_ordinal: 12,
        history_segment_count: 4,
        tail_hygiene: { u: 6_510, t: 10_000, severity: 0.651, evaluable: true },
    };
    interface OpenDialog {
        dispose?: () => void;
        refresh: () => Promise<void>;
        render: (width: number) => string[];
    }
    /** As Pi, which shows no dialog that is done ahead of its return. */
    function dialogUi(
        use: (dialog: OpenDialog) => Promise<void> = async () => undefined,
        terminal = { columns: 160, rows: 200 },
    ) {
        let opened = 0;
        const ui = {
            notify: () => undefined,
            async custom(factory: unknown) {
                let answered: boolean | undefined;
                const component = (
                    factory as (
                        tui: unknown,
                        theme: unknown,
                        keybindings: unknown,
                        done: (isShown: boolean) => void,
                    ) => OpenDialog
                )(
                    { requestRender: () => undefined, terminal },
                    { fg: (_name: string, text: string) => text, bold: (text: string) => text },
                    undefined,
                    (isShown) => (answered = isShown),
                );
                if (answered !== undefined) return answered;
                opened += 1;
                await use(component);
                // Disposing clears the dialog's refresh interval so the test process exits cleanly.
                component.dispose?.();
                return true;
            },
        };
        return { ui, opened: () => opened };
    }

    it("answers with the text where the terminal has too few rows for the dialog", async () => {
        const model_usage = {
            since_ms: 1,
            session: [
                { kind: "summary", calls: 1, input: 5, output: 7, cache_read: 0, cache_write: 0 },
            ],
        };
        const module = fakeModuleClient(() => ({ result: { ...DAEMON_STATUS, model_usage } }));
        const timers = spyOn(globalThis, "clearInterval");
        try {
            const openAt = async (rows: number, columns = 160) => {
                let height = 0;
                const { pi, run } = harness();
                registerCtxStatusCommand(pi, statusDeps(module.client));
                const { ui, opened } = dialogUi(
                    async (dialog) => {
                        height = dialog.render(Math.min(78, columns)).length;
                    },
                    { columns, rows },
                );
                const entries = await run("eidnara-status", "", { hasUI: true, ui });
                return { height, opened: opened(), text: entries.at(-1)?.text };
            };
            const { height } = await openAt(200);
            // The rows of a session under no name, counted by hand: its name takes none that was not there.
            expect(height).toBe(31);
            // A narrow terminal wraps the lines, so the same dialog has more of them there.
            const narrow = await openAt(200, 40);
            expect(narrow.height).toBeGreaterThan(height);
            for (const [rows, columns] of [
                [height, 160],
                [narrow.height, 40],
            ] as const) {
                expect(await openAt(rows, columns)).toMatchObject({ opened: 1, text: undefined });
                const before = timers.mock.calls.length;
                const low = await openAt(rows - 1, columns);
                expect(low.opened).toBe(0);
                expect(low.text).toStartWith("## Eidnara Status\n");
                expect(low.text).toContain("### Model calls of Eidnara since its daemon started, ");
                // The dialog that nobody saw asks the daemon no more.
                expect(timers.mock.calls.length).toBeGreaterThan(before);
            }
        } finally {
            timers.mockRestore();
        }
    });

    // Rejects a line that names a tool Pi's registry leaves out, or that stands where none of the four is off.
    it("says in the text which of Eidnara's four tools are off, and how to have one on again", async () => {
        const NOTE_OFF = "Tools of Eidnara's that are off in this session: eidnara_note.";
        const on = ["read", "eidnara_search", "eidnara_memory"];
        const listed = ["read", "eidnara_note", "eidnara_memory", "eidnara_search", "todowrite"];
        const FILE = "/s/--work--/a.jsonl";
        for (const [all, active, file, said] of [
            [listed, [...on, "eidnara_note"], FILE, undefined],
            // Of the tools that are not Eidnara's four, and of one that Pi's registry leaves out, it says nothing.
            [
                listed,
                on,
                FILE,
                `${NOTE_OFF} To have one on again, open the session once with \`pi --session ${FILE} --tools +eidnara_note\`.`,
            ],
            [
                listed,
                ["read", "eidnara_memory"],
                FILE,
                `Tools of Eidnara's that are off in this session: eidnara_search, eidnara_note. To have one on again, open the session once with \`pi --session ${FILE} --tools +eidnara_search\`.`,
            ],
            [listed, on, undefined, NOTE_OFF],
            // The shell takes the path as it stands, or in its quotes; a path that would draw on the terminal gets no command.
            [
                listed,
                on,
                "/s/--my project--/a.jsonl",
                `${NOTE_OFF} To have one on again, open the session once with \`pi --session '/s/--my project--/a.jsonl' --tools +eidnara_note\`.`,
            ],
            [
                listed,
                on,
                "/s/--a$(b)'c--/a.jsonl",
                `${NOTE_OFF} To have one on again, open the session once with \`pi --session '/s/--a$(b)'\\''c--/a.jsonl' --tools +eidnara_note\`.`,
            ],
            [listed, on, "/s/--a\u001b[2Jb--/a.jsonl", NOTE_OFF],
            [[], [], FILE, undefined],
        ] as const) {
            const { pi, run } = harness();
            const withTools = Object.assign(pi, {
                getAllTools: () => all.map((name) => ({ name })),
                getActiveTools: () => [...active],
            });
            const module = fakeModuleClient(() => ({ result: DAEMON_STATUS }));
            registerCtxStatusCommand(withTools, statusDeps(module.client));
            const { sessionManager } = fakeContext("ses-1", CWD);
            const [entry] = await run("eidnara-status", "", {
                mode: "tui",
                sessionManager: { ...sessionManager, getSessionFile: () => file },
            });
            const lines = entry ? shownEntryText(entry).split("\n") : [];
            expect(lines[0]).toBe("## Eidnara Status");
            expect(lines.filter((line) => line.startsWith("Tools of "))).toEqual(
                said === undefined ? [] : [said],
            );
        }
    });

    // Rejects a stored entry or a log line that holds the path of the session's file, and a line that nobody is shown.
    it.each([
        ["tui", true],
        ["rpc", true],
        ["json", false],
        ["print", false],
    ])("keeps the session's file out of the session and of the log: %s", async (mode, isShown) => {
        const { pi, run } = harness();
        const withTools = Object.assign(pi, {
            getAllTools: () => [{ name: "eidnara_note" }],
            getActiveTools: () => [],
        });
        const module = fakeModuleClient(() => ({ result: DAEMON_STATUS }));
        registerCtxStatusCommand(withTools, statusDeps(module.client));
        const { sessionManager } = fakeContext("ses-1", CWD);
        const notified: string[] = [];
        const log = spyOn(loggerModule, "sessionLog").mockImplementation(() => {});
        try {
            // A terminal with too few rows, or none, takes the text.
            const entries = await run("eidnara-status", "", {
                mode,
                hasUI: mode === "rpc",
                ui: { notify: (text: string) => notified.push(text) },
                sessionManager: { ...sessionManager, getSessionFile: () => "/s/canary.jsonl" },
            });
            const shown = [...notified, ...entries.map(shownEntryText)];
            expect(shown).toHaveLength(1);
            expect(shown[0]?.includes("`pi --session /s/canary.jsonl --tools")).toBe(isShown);
            const kept = [JSON.stringify(entries), JSON.stringify(log.mock.calls)];
            expect(entries).toHaveLength(mode === "rpc" ? 0 : 1);
            const named = "Tools of Eidnara's that are off in this session: eidnara_note.";
            for (const text of mode === "rpc" ? kept.slice(1) : kept) expect(text).toContain(named);
            expect(kept.join()).not.toContain("canary");
        } finally {
            log.mockRestore();
        }
    });

    // Rejects a line that asks for the daemon's answer or for compaction, and one beside the answer of a daemon not up.
    it("names a tool that is off without the daemon's answer and with compaction off, and not while no daemon is up", async () => {
        const line = "Tools of Eidnara's that are off in this session: eidnara_note.";
        const failsWith = (error: Error) => () => {
            throw error;
        };
        for (const [respond, compactionOff, isNamed] of [
            [() => ({ result: DAEMON_STATUS }), "a cause", true],
            [failsWith(new Error("socket closed")), undefined, true],
            [failsWith(new WaiterDetachedError("deadline")), undefined, false],
        ] as const) {
            const { pi, run } = harness();
            const withTools = Object.assign(pi, {
                getAllTools: () => [{ name: "eidnara_note" }],
                getActiveTools: () => [],
            });
            const client = { ...fakeModuleClient(respond).client, hasSessionRoute: () => isNamed };
            registerCtxStatusCommand(withTools, statusDeps(client, compactionOff));
            const looks = spyOn(askedModels, "userFileMark");
            const { sessionManager } = fakeContext("ses-1", CWD);
            const [entry] = await run("eidnara-status", "", {
                sessionManager: { ...sessionManager, getSessionFile: () => undefined },
            });
            if (isNamed) expect(entry?.text.split("\n")).toContain(line);
            else expect(entry?.text).toBe(NOT_UP_STATUS);
            // A disk that does not answer holds no answer on a daemon that is not up.
            expect(looks.mock.calls.length > 0).toBe(isNamed);
            looks.mockRestore();
        }
    });

    it("says in the text why there are no summaries", async () => {
        const { pi, run } = harness();
        const model_failures = [{ model: "openai/gpt-6", cause: "refused" }];
        const module = fakeModuleClient(() => ({
            result: { ...DAEMON_STATUS, history_summarizer: { model_failures } },
        }));
        registerCtxStatusCommand(pi, statusDeps(module.client));
        const [entry] = await run("eidnara-status");
        expect(entry?.text).toContain(
            "- ⚠ HistorySummarizer: The last try to summarize this session failed. The call to `openai/gpt-6` was refused",
        );
        const { pi: other, run: runOther } = harness();
        const unservedAddresses = () => ({ openai: "https://gateway.example" });
        registerCtxStatusCommand(other, { ...statusDeps(module.client), unservedAddresses });
        expect((await runOther("eidnara-status")).at(-1)?.text).toContain(
            "Your configuration sends the calls to openai to gateway.example",
        );
        // A daemon that the user has named is started again with the variable.
        const { pi: third, run: runThird } = harness();
        const bedrock = fakeModuleClient(() => ({
            result: {
                ...DAEMON_STATUS,
                history_summarizer: {
                    model_failures: [{ model: "amazon-bedrock/m", cause: "harness_unavailable" }],
                },
            },
        }));
        registerCtxStatusCommand(third, {
            ...statusDeps(bedrock.client),
            unservedAddresses: () => ({ "amazon-bedrock": "https://gateway.example" }),
            isNamedDaemon: true,
        });
        const named = (await runThird("eidnara-status")).at(-1)?.text;
        expect(named).toContain("your host.connection_file names again, with the same variable");
        expect(named).not.toContain("daemon stop");
    });

    it("says in the text whose memory the session has, and nothing for a session without a project", async () => {
        const tree = checkoutTree();
        const module = fakeModuleClient(() => ({ result: DAEMON_STATUS }));
        const textAt = async (cwd: string, projectIdentity = "proj", more = {}) => {
            const { pi, run } = harness();
            const resolveProjectSettings = () => ({
                projectIdentity,
                beginsWithMemories: true,
                ...more,
            });
            registerCtxStatusCommand(pi, { ...statusDeps(module.client), resolveProjectSettings });
            const [entry] = await run("eidnara-status", "", { cwd });
            return entry?.text ?? "";
        };
        try {
            // Of the two directories Pi reads the checkout's root alone, and in the other one it says so.
            expect(await textAt(tree.first)).toEndWith(
                `\n\n### Memory Project\n- ${tree.first}\n- Memories: 0`,
            );
            expect(await textAt(tree.below)).toEndWith(
                `\n\n### Memory Project\n- ${tree.first}\n- Memories: 0\n${sharedFolderSentence(tree.first)}`,
            );
            expect(await textAt(tree.belowLinked)).toEndWith(
                `\n\n### Memory Project\n- ${tree.linked}\n- Memories: 0\n${sharedFolderSentence(tree.linked)}\n${OWN_PROJECT_SENTENCE}`,
            );
            const section = `\n\n### Memory Project\n- ${tree.linked}\n- Memories: 0\n${OWN_PROJECT_SENTENCE}`;
            const withProject = await textAt(tree.linked);
            expect(withProject).toEndWith(section);
            const without = await textAt(tree.linked, "");
            expect(without).toStartWith("## Eidnara Status\n");
            expect(without).toBe(withProject.slice(0, -section.length));
            const noticed = await textAt(tree.linked, "proj", { memoryNotice: "A notice." });
            expect(noticed).toEndWith(`${section}\n\n**Memory:** A notice.`);
            // The name is of the root that the status is asked for, and not of the directory that Pi stands in.
            const personOf = (root: string) => (_session: string, asked: string) => ({
                ...ALICE,
                name: asked === root ? "the root's" : "another directory's",
            });
            const below = harness();
            const still = fakeModuleClient(() => ({ result: DAEMON_STATUS }));
            const named = { ...still.client, personOf: personOf(tree.first) };
            registerCtxStatusCommand(below.pi, statusDeps(named));
            const drawn: string[] = [];
            const { ui } = dialogUi(async (dialog) => {
                drawn.push(...dialog.render(120));
            });
            await below.run("eidnara-status", "", { cwd: tree.below, hasUI: true, ui });
            expect(drawn.join("\n")).toContain("Name: the root's (from ");
            for (const [cwd, checkout, root] of [
                [tree.below, tree.below, tree.first],
                [tree.plain, tree.base, tree.plain],
            ] as const) {
                const moving = fakeModuleClient(() => {
                    mkdirSync(join(checkout, ".git"));
                    return { result: DAEMON_STATUS };
                });
                const { pi, run } = harness();
                const asked = { ...moving.client, personOf: personOf(root) };
                registerCtxStatusCommand(pi, statusDeps(asked));
                const [during] = await run("eidnara-status", "", { cwd });
                expect(during?.text).toContain("\nName: the root's (from ");
                expect(moving.calls.map((call) => call.projectRoot)).toEqual([root]);
                const shared = root === cwd ? "" : `\n${sharedFolderSentence(root)}`;
                expect(during?.text).toEndWith(
                    `\n\n### Memory Project\n- ${root}\n- Memories: 0${shared}`,
                );
            }
        } finally {
            tree.remove();
        }
    });

    it("answers over RPC by a notification, where Pi draws neither a dialog nor an entry", async () => {
        const answers = [{ result: DAEMON_STATUS }, new Error("the daemon is gone")];
        const module = fakeModuleClient(() => {
            const next = answers.shift();
            if (next instanceof Error) throw next;
            return next;
        });
        const { pi, run } = harness();
        registerCtxStatusCommand(pi, statusDeps(module.client));
        const notified: string[] = [];
        const { ui, opened } = dialogUi();
        const rpc = {
            hasUI: true,
            mode: "rpc",
            ui: {
                ...ui,
                notify: (text: string, level: string) => notified.push(`${level}: ${text}`),
            },
        };
        await run("eidnara-status", "", rpc);
        const entries = await run("eidnara-status", "", rpc);
        expect(notified[0]).toStartWith("info: ## Eidnara Status\n");
        expect(notified[0]).toContain("\n- Memories: 0");
        expect(notified[1]).toContain("Session status is unavailable: the daemon is gone");
        const refused = harness();
        registerCtxStatusCommand(refused.pi, {
            ...statusDeps(module.client),
            resolveProjectSettings: () => "Eidnara is off: a file is refused.",
        });
        await refused.run("eidnara-status", "", rpc);
        expect(notified[2]).toBe("error: ## Eidnara Status\n\nEidnara is off: a file is refused.");
        expect(notified).toHaveLength(3);
        expect([entries.length, opened()]).toEqual([0, 0]);
    });

    // Rejects a dialog without the sentence, and an entry or a log that keeps the name that the user's file holds now.
    it("says in the dialog and in the entry as it is shown that the user's file names another person, and keeps it nowhere", async () => {
        const root = mkdtempSync(join(tmpdir(), "eidnara-pi-status-name-"));
        const configHome = process.env.XDG_CONFIG_HOME;
        process.env.XDG_CONFIG_HOME = root;
        const log = spyOn(loggerModule, "sessionLog").mockImplementation(() => {});
        try {
            mkdirSync(join(root, "eidnara"));
            const settingsFile = join(root, "eidnara", "eidnara.jsonc");
            writeFileSync(settingsFile, '{ "principal": "caroline" }');
            const says =
                'Your file now names "caroline". This session was opened as "alice" and goes on so: what Eidnara keeps by itself of what you type is kept under "alice". Run /reload and start a new session for the new name.';
            const { pi, run } = harness();
            const module = fakeModuleClient(() => ({ result: DAEMON_STATUS }));
            const settings = (offersCapture: boolean) => () => ({
                projectIdentity: "proj",
                beginsWithMemories: true,
                offersCapture,
            });
            const deps = statusDeps({ ...module.client, personOf: () => ALICE });
            registerCtxStatusCommand(pi, { ...deps, resolveProjectSettings: settings(true) });
            const drawn: string[] = [];
            const { ui } = dialogUi(async (dialog) => void drawn.push(...dialog.render(400)));
            await run("eidnara-status", "", { hasUI: true, ui });
            const at = drawn.findIndex((line) => evenBlanks(line).includes(ALICE_LINE));
            expect(drawn[at + 1]).toContain(says);
            // Each change of the name, in the row behind that of the name. None says that no name is set beside it, nor in a
            // session with a name.
            const goesOn = (now: string, opened: string, kept: string) =>
                `Your file now names ${now}. This session was opened ${opened} and goes on so: what Eidnara keeps by itself of what you type is kept ${kept}. Run /reload and start a new session for the new name.`;
            for (const [person, inFile, sentence] of [
                [undefined, undefined, undefined],
                [ALICE, "alice", undefined],
                [undefined, "caroline", goesOn('"caroline"', "under no name", "for the project")],
                [ALICE, undefined, goesOn("nobody", 'as "alice"', 'under "alice"')],
                [ALICE, "caroline", says],
            ] as const) {
                writeFileSync(settingsFile, JSON.stringify({ principal: inFile }));
                const on = harness();
                const result = { ...DAEMON_STATUS, capture: "on" };
                const { client } = fakeModuleClient(() => ({ result }));
                registerCtxStatusCommand(on.pi, {
                    ...statusDeps({ ...client, personOf: () => person }),
                    resolveProjectSettings: settings(true),
                });
                drawn.length = 0;
                await on.run("eidnara-status", "", { hasUI: true, ui });
                const text = drawn.join("\n");
                const named = drawn.findIndex((line) => line.includes("Name: "));
                if (sentence === undefined) expect(text).not.toContain("Your file now names");
                else expect(drawn[named + 1]).toContain(sentence);
                expect(text).toContain("Capture is on: ");
                expect(text.includes("No name is in force")).toBe(!person && !sentence);
            }
            const [entry] = await run("eidnara-status", "", { mode: "tui" });
            expect(evenBlanks(shownEntryText(entry as CtxStatusEntryData))).toContain(
                `\n\n${ALICE_LINE}\n${says}\n\n### Memory Project\n`,
            );
            expect(evenBlanks(entry?.text ?? "")).toContain(
                `\n\n${ALICE_LINE}\n\n### Memory Project\n`,
            );
            expect(JSON.stringify([entry, log.mock.calls])).not.toContain("caroline");
        } finally {
            log.mockRestore();
            if (configHome === undefined) delete process.env.XDG_CONFIG_HOME;
            else process.env.XDG_CONFIG_HOME = configHome;
            rmSync(root, { recursive: true, force: true });
        }
    });

    // Rejects a status that names whom the user file names now, and a log that keeps the text as it is shown.
    it("says the name that the session's route was opened with, in the entry, over RPC and in the dialog, and logs none", async () => {
        configurePrincipal({ ...ALICE, name: "mallory" });
        const log = spyOn(loggerModule, "sessionLog").mockImplementation(() => {});
        try {
            const logs: unknown[] = [];
            for (const [person, line] of [
                [ALICE, ALICE_LINE],
                [undefined, "Name: none"],
            ] as const) {
                const { pi, run } = harness();
                const module = fakeModuleClient(() => ({ result: DAEMON_STATUS }));
                const personOf = (...session: [string, string]) => {
                    expect(session).toEqual(["ses-1", CWD_ROOT]);
                    return person;
                };
                registerCtxStatusCommand(pi, statusDeps({ ...module.client, personOf }));
                const shown: string[] = [];
                const narrow: string[] = [];
                const { ui } = dialogUi(async (dialog) => {
                    shown.push(dialog.render(120).join("\n"));
                    await dialog.refresh();
                    shown.push(dialog.render(120).join("\n"));
                    narrow.push(...dialog.render(60));
                });
                await run("eidnara-status", "", { hasUI: true, ui });
                // A dialog that is narrower than the line wraps it and cuts nothing of it.
                const wrapped = evenBlanks(narrow.join("")).replace(/[│\s]/g, "");
                expect(wrapped).toContain(line.replace(/\s/g, ""));
                expect(JSON.stringify(log.mock.calls)).not.toMatch(/alice|Name: /);
                const notify = (text: string) => shown.push(text);
                log.mockClear();
                await run("eidnara-status", "", {
                    hasUI: true,
                    mode: "rpc",
                    ui: { ...ui, notify },
                });
                const [entry] = await run("eidnara-status");
                shown.push(entry?.text ?? "");
                expect(shown).toHaveLength(4);
                for (const text of shown.slice(2))
                    expect(evenBlanks(text)).toContain(
                        `\n- Reasoning is excluded from both terms.\n\n${line}\n\n### Memory Project\n`,
                    );
                for (const text of shown) expect(evenBlanks(text)).toContain(line);

                // One line for the answer over RPC and one for the entry, each the text without the name's line.
                const lines = log.mock.calls.map(([, message]) => message);
                const kept = shown.slice(2).map((text) => {
                    const blanks = evenBlanks(text);
                    expect(blanks.split(`\n\n${line}`)).toHaveLength(2);
                    return `/eidnara-status: ${blanks.replace(`\n\n${line}`, "")}`;
                });
                expect(lines).toEqual(kept);
                expect(JSON.stringify(log.mock.calls)).not.toMatch(/alice|Name: /);
                logs.push(lines);
            }
            expect(logs[0]).toEqual(logs[1]);
        } finally {
            log.mockRestore();
            configurePrincipal(undefined);
        }
    });

    // Rejects a terminal session that keeps the log's text, which has no name, and a log that keeps the name or the file.
    it("shows the name and the session's file, keeps the name in the session without the file, and logs neither", async () => {
        const { pi, run } = harness();
        const withTools = Object.assign(pi, {
            getAllTools: () => [{ name: "eidnara_note" }],
            getActiveTools: () => [],
        });
        const module = fakeModuleClient(() => ({ result: DAEMON_STATUS }));
        registerCtxStatusCommand(
            withTools,
            statusDeps({ ...module.client, personOf: () => ALICE }),
        );
        const { sessionManager } = fakeContext("ses-1", CWD);
        const log = spyOn(loggerModule, "sessionLog").mockImplementation(() => {});
        try {
            const entries = await run("eidnara-status", "", {
                mode: "tui",
                sessionManager: { ...sessionManager, getSessionFile: () => "/s/canary.jsonl" },
            });
            expect(entries).toHaveLength(1);
            const off = "Tools of Eidnara's that are off in this session: eidnara_note.";
            const shown = evenBlanks(entries.map(shownEntryText).join());
            const kept = evenBlanks(JSON.stringify(entries));
            const logged = evenBlanks(JSON.stringify(log.mock.calls));
            for (const text of [shown, kept, logged]) expect(text).toContain(off);
            expect(shown).toContain(ALICE_LINE);
            expect(shown).toContain("`pi --session /s/canary.jsonl --tools");
            expect(kept).toContain(ALICE_LINE);
            expect(kept).not.toContain("canary");
            expect(logged).not.toMatch(/alice|Name: |canary/);
        } finally {
            log.mockRestore();
        }
    });

    it("counts the stored memories for who has not chosen a model, as the dialog does", async () => {
        const fake = fakeKernelResolver();
        for (const n of [1, 2, 3, 4])
            fake.kernel.seedDecision({
                object_id: `mem_${String(n).repeat(32)}`,
                decision_kind: "NAMING",
                summary: `Memory ${n}.`,
                projectRoot: CWD_ROOT,
                labeled: n === 3,
                disposition: n === 4 ? "stale" : "active",
            });
        const answers = [{ result: DAEMON_STATUS }, { result: DAEMON_STATUS }];
        const module = fakeModuleClient(() => {
            const next = answers.shift();
            if (next === undefined) throw new Error("the daemon is gone");
            return next;
        });
        const textOf = async (projectIdentity: string) => {
            const { pi, run } = harness();
            registerCtxStatusCommand(pi, {
                ...statusDeps(module.client, "no summarizer model is configured"),
                kernelClient: fake.kernelClient,
                resolveProjectSettings: () => ({ projectIdentity, beginsWithMemories: true }),
            });
            const [entry] = await run("eidnara-status", "", { hasUI: true });
            return entry?.text ?? "";
        };
        expect(await textOf("proj")).toContain(
            `\n\n### Memory Project\n- ${CWD_ROOT}\n- Memories: 4, 1+ by search alone (1 marked stale)`,
        );
        // Without a project nothing is counted, and without the daemon nobody can.
        expect(await textOf("")).not.toContain("Memories:");
        expect(await textOf("proj")).not.toContain("Memories:");
        expect(fake.transport.methods()).toEqual(["kernel.read", "kernel.chain"]);
    });

    it("says in the text how many messages wait for a model", async () => {
        const { pi, run } = harness();
        const waiting_messages = { count: 2, oldest_at_ms: Date.now() - 60_000 };
        const module = fakeModuleClient(() => ({ result: { ...DAEMON_STATUS, waiting_messages } }));
        registerCtxStatusCommand(pi, statusDeps(module.client));
        const [entry] = await run("eidnara-status");
        expect(entry?.text).toContain(
            "**Memory:** 2 messages wait to be read for memory, the oldest",
        );
        expect(entry?.text).toContain(
            " One that has waited more than seven days can be dropped once you have worked in this project with this harness for an hour.",
        );
    });

    it("tells a session with a name in the text what waits under none", async () => {
        const { pi, run } = harness();
        const waiting_under_no_name = { count: 1, oldest_at_ms: Date.now() - 60_000 };
        const module = fakeModuleClient(() => ({
            result: { ...DAEMON_STATUS, waiting_under_no_name },
        }));
        registerCtxStatusCommand(pi, statusDeps(module.client));
        const [entry] = await run("eidnara-status");
        expect(entry?.text).toContain(
            "**Memory:** 1 message from a session here with no name set (",
        );
    });

    it("says in the text what Eidnara's own calls took, where the daemon counts them", async () => {
        const tokens = { input: 5_000, output: 900, cache_read: 0, cache_write: 0 };
        const row = { kind: "summary", calls: 2, ...tokens };
        for (const model_usage of [undefined, { since_ms: 1, session: [row] }]) {
            const { pi, run } = harness();
            const module = fakeModuleClient(() => ({ result: { ...DAEMON_STATUS, model_usage } }));
            registerCtxStatusCommand(pi, statusDeps(module.client));
            const [entry] = await run("eidnara-status");
            const says =
                "\n- Summaries of this session: 2 calls, 5,000 tokens read, 900 output tokens, with the model's reasoning.\n";
            expect(entry?.text?.includes(says)).toBe(model_usage !== undefined);
            const heading = "### Model calls of Eidnara";
            if (model_usage === undefined) expect(entry?.text).not.toContain(heading);
            else expect(entry?.text).toContain(`${heading} since its daemon started, `);
        }
    });

    /** The text of the command, and what its dialog draws as it opens and behind each of `refreshes` refreshes. */
    const toldWith = async (
        respond: () => unknown,
        client: Partial<RustModeModuleClient>,
        refreshes = 3,
        offersCapture = true,
    ) => {
        const { pi, run } = harness();
        const module = fakeModuleClient(() => ({ result: respond() }));
        const settings = { projectIdentity: "proj", beginsWithMemories: true, offersCapture };
        registerCtxStatusCommand(pi, {
            ...statusDeps({ ...module.client, ...client }),
            resolveProjectSettings: () => settings,
        });
        const drawn: string[] = [];
        const { ui } = dialogUi(async (dialog) => {
            for (let n = 0; n <= refreshes; n++) {
                if (n > 0) await dialog.refresh();
                drawn.push(
                    dialog
                        .render(100)
                        .join(" ")
                        .replace(/[│\s]+/g, " "),
                );
            }
        });
        await run("eidnara-status", "", { hasUI: true, ui });
        return { pi, run, drawn };
    };
    const oneLine = (text: string) => ` ${text.replace(/\s+/g, " ")}`;

    it("says how many messages of all projects rest behind failed tries, in the text and in the dialog", async () => {
        const waiting_messages = { count: 1, oldest_at_ms: Date.now() - 60_000 };
        const status = { ...DAEMON_STATUS, waiting_messages };
        const textWith = async (respond: () => unknown, client: Partial<RustModeModuleClient>) => {
            const { run } = await toldWith(respond, client, 0);
            return (await run("eidnara-status"))[0]?.text;
        };
        const rests = { captureQueue: async () => ({ ...CAPTURE_QUEUE, paused: 1 }) };
        for (const [answer, lead] of [
            [status, " "],
            [DAEMON_STATUS, "\n\n**Memory:** "],
        ] as const) {
            const today = await textWith(() => answer, {});
            expect(await textWith(() => answer, rests)).toBe(`${today}${lead}${ONE_RESTS}`);
            const late = { captureQueue: async () => undefined };
            expect(await textWith(() => answer, late)).toBe(today);
        }

        const counts = [1, 2, 0, undefined];
        const { drawn } = await toldWith(() => status, {
            captureQueue: async () => {
                const paused = counts.shift();
                return paused === undefined ? undefined : { ...CAPTURE_QUEUE, paused };
            },
        });
        const plain = (await toldWith(() => status, {})).drawn;
        const said = [oneLine(ONE_RESTS), oneLine(severalRest(2)), "", ""];
        expect(drawn.map((text, n) => text.includes(said[n] as string))).toEqual(
            Array(4).fill(true),
        );
        expect(drawn.map((text, n) => text.replace(said[n] as string, ""))).toEqual(plain);
    });

    // Pi keeps its load of the settings while it is open, and the daemon looks at the file as it stands.
    it("says nothing of what rests where this Pi hands nothing in, though the daemon reads capture as on", async () => {
        const waiting_messages = { count: 1, oldest_at_ms: Date.now() - 60_000 };
        const status = { ...DAEMON_STATUS, capture: "on", waiting_messages };
        const rests = { captureQueue: async () => ({ ...CAPTURE_QUEUE, paused: 2 }) };
        for (const offers of [true, false]) {
            const told = async (client: Partial<RustModeModuleClient>) => {
                const { run, drawn } = await toldWith(() => status, client, 1, offers);
                return { text: (await run("eidnara-status"))[0]?.text, drawn };
            };
            const today = await told({});
            const resting = await told(rests);
            const said = oneLine(severalRest(2));
            expect(resting.text).toBe(offers ? `${today.text} ${severalRest(2)}` : today.text);
            expect(resting.drawn.map((text) => text.includes(said))).toEqual([offers, offers]);
            expect(resting.drawn.map((text) => text.replace(said, ""))).toEqual(today.drawn);
        }
    });

    it("asks for no queue where the session's status could not be read", async () => {
        const { pi, run } = harness();
        const { client } = fakeModuleClient(() => {
            throw new Error("the daemon is gone");
        });
        let asked = 0;
        const captureQueue = async () => {
            asked += 1;
            return { ...CAPTURE_QUEUE, paused: 1 };
        };
        registerCtxStatusCommand(pi, statusDeps({ ...client, captureQueue }));
        const [entry] = await run("eidnara-status");
        expect(entry?.text).toContain("Session status is unavailable: the daemon is gone");
        expect(entry?.text).not.toContain("after failed tries");
        expect(asked).toBe(0);
    });

    it("draws no pause behind a refresh that could not read the session's status, and keeps the counts", async () => {
        const waiting_messages = { count: 1, oldest_at_ms: Date.now() - 60_000 };
        let answers = 0;
        const respond = () => {
            answers += 1;
            if (answers === 2) throw new Error("the daemon is gone");
            return { ...DAEMON_STATUS, waiting_messages };
        };
        const captureQueue = async () => ({ ...CAPTURE_QUEUE, paused: 1 });
        const { drawn } = await toldWith(respond, { captureQueue }, 2);
        const says = (text: string) => drawn.map((one) => one.includes(text));
        expect(says(oneLine(ONE_RESTS))).toEqual([true, false, true]);
        expect(says("1 message waits to be read for memory")).toEqual([true, true, true]);
    });

    it("keeps no word on capture of a daemon that went while the queue was asked for", async () => {
        let generation = 1;
        const answers = [{ capture: "on" }];
        const { drawn } = await toldWith(
            () => ({ ...DAEMON_STATUS, ...answers.shift() }),
            {
                generation: () => generation,
                captureQueue: async () => {
                    generation = 2;
                    return undefined;
                },
            },
            1,
        );
        expect(drawn.map((text) => text.includes("Capture is on"))).toEqual([true, false]);
    });

    it("says in the text that capture is on, ahead of what waits", async () => {
        const { pi, run } = harness();
        const waiting_messages = { count: 2, oldest_at_ms: Date.now() - 60_000 };
        const module = fakeModuleClient(() => ({
            result: { ...DAEMON_STATUS, waiting_messages, capture: "on" },
        }));
        registerCtxStatusCommand(pi, {
            ...statusDeps(module.client),
            resolveProjectSettings: () => ({
                projectIdentity: "proj",
                beginsWithMemories: true,
                offersCapture: true,
            }),
        });
        const [entry] = await run("eidnara-status");
        expect(entry?.text).toContain(
            "**Memory:** Capture is on: Eidnara takes in what you say in this session for memory. No name is in force, so it is kept for the project, and any session of the project can be given it. 2 messages wait",
        );
    });

    // Rejects the sentence where no summary can come, and its loss where a model is asked.
    it("says that a session is still summarized while capture is off and a summary can come, in its dialog and in the text", async () => {
        const off =
            "Automatic capture is off: it takes nothing from what you say in this session now.";
        const still =
            "A long session is still summarized by the summarizer model where summaries are on, and what you type is still kept with its history.";
        const summary = "fold authority eidnara; user config none; session ses: idle";
        const status = { ...DAEMON_STATUS, capture: "off", summary };
        const module = fakeModuleClient(() => ({ result: status }));
        for (const [isUnfolded, compactionOff, isSummarized] of [
            [undefined, undefined, true],
            [false, undefined, true],
            [true, undefined, false],
            // Pi shows no dialog then, and the text answers in its place.
            [false, "the configuration is refused", false],
        ] as const) {
            const { pi, run } = harness();
            const foldsNothing = isUnfolded === undefined ? undefined : () => isUnfolded;
            registerCtxStatusCommand(pi, {
                ...statusDeps(module.client, compactionOff),
                ...(foldsNothing && { foldsNothing }),
            });
            let drawn = "";
            const { ui } = dialogUi(async (dialog) => {
                drawn = dialog
                    .render(200)
                    .join(" ")
                    .replace(/[│\s]+/g, " ");
            });
            await run("eidnara-status", "", { hasUI: true, ui });
            const [entry] = await run("eidnara-status", "", { hasUI: false, mode: "print" });
            expect(drawn === "").toBe(compactionOff !== undefined);
            for (const text of [...(drawn === "" ? [] : [drawn]), entry?.text ?? ""]) {
                expect(text).toContain(isSummarized ? `${off} ${still}` : off);
                expect(text.includes(still)).toBe(isSummarized);
            }
        }
    });

    // Rejects a status that takes the word on summaries for the one on what this process hands in.
    it("says nothing of capture that is off where the daemon says that it is on, whether a summary can come or not", async () => {
        const module = fakeModuleClient(() => ({ result: { ...DAEMON_STATUS, capture: "on" } }));
        for (const isUnfolded of [true, false]) {
            const { pi, run } = harness();
            const foldsNothing = () => isUnfolded;
            registerCtxStatusCommand(pi, { ...statusDeps(module.client), foldsNothing });
            let drawn = "";
            const { ui } = dialogUi(async (dialog) => {
                drawn = dialog.render(200).join(" ");
            });
            await run("eidnara-status", "", { hasUI: true, ui });
            const [entry] = await run("eidnara-status", "", { hasUI: false, mode: "print" });
            for (const text of [drawn, entry?.text ?? ""]) {
                expect(text).toContain("42");
                expect(text).not.toContain("Automatic capture is off");
            }
        }
    });

    it("says what the daemon answers of capture in the text, and nothing where this process hands nothing in", async () => {
        for (const [capture, says] of [
            ["on", "Capture is on: "],
            ["unanswered", "Eidnara cannot tell now whether capture is on"],
            [
                "refused",
                "Capture is refused for this session: Eidnara took what was said in it earlier for another folder, or under another name than the one it has now, or under none. So its messages are not queued for new memory. To save memory here, fork this session.",
            ],
        ] as const)
            for (const offersCapture of [true, false]) {
                const { pi, run } = harness();
                const module = fakeModuleClient(() => ({ result: { ...DAEMON_STATUS, capture } }));
                registerCtxStatusCommand(pi, {
                    ...statusDeps(module.client),
                    resolveProjectSettings: () => ({
                        projectIdentity: "proj",
                        beginsWithMemories: true,
                        offersCapture,
                    }),
                });
                const [entry] = await run("eidnara-status");
                // A status that failed says nothing of capture either.
                expect(entry?.text).toContain("42,000");
                expect(entry?.text?.includes(says)).toBe(offersCapture);
                expect(entry?.text).not.toContain("Automatic capture is off");
            }
    });

    it("names what capture gave up on, in its dialog also behind a refresh, over RPC and in the text", async () => {
        const module = fakeModuleClient(() => ({ result: { ...DAEMON_STATUS, given_up: 2 } }));
        const loss = "Eidnara gave up on 2 messages";
        const shown: boolean[] = [];
        const { ui } = dialogUi(async (dialog) => {
            const says = () => dialog.render(200).join("\n").includes(loss);
            shown.push(says());
            await dialog.refresh();
            shown.push(says());
        });
        const inText = (text = "") => shown.push(text.includes(`**Memory:** ${loss}`));
        const { pi, run } = harness();
        registerCtxStatusCommand(pi, statusDeps(module.client));
        await run("eidnara-status", "", { hasUI: true, ui });
        await run("eidnara-status", "", {
            hasUI: true,
            mode: "rpc",
            ui: { ...ui, notify: inText },
        });
        const [entry] = await run("eidnara-status", "", { hasUI: false, mode: "print" });
        inText(entry?.text);
        expect(shown).toEqual([true, true, true, true]);
    });

    it("asks for the project's settings again at each refresh of the dialog", async () => {
        const off = "Memory is off, by a file.";
        let memoryOff: string | undefined = off;
        const { pi, run } = harness();
        registerCtxStatusCommand(pi, {
            ...statusDeps(fakeModuleClient(() => ({ result: DAEMON_STATUS })).client),
            resolveProjectSettings: () => ({
                projectIdentity: "proj",
                beginsWithMemories: true,
                memoryOff,
            }),
        });
        const said: boolean[] = [];
        const { ui } = dialogUi(async (dialog) => {
            said.push(dialog.render(100).join("\n").includes(off));
            memoryOff = undefined;
            await dialog.refresh();
            said.push(dialog.render(100).join("\n").includes(off));
        });
        await run("eidnara-status", "", { hasUI: true, ui });
        expect(said).toEqual([true, false]);
    });

    it("has the daemon look at the user's file as the dialog opens, and at no refresh of it", async () => {
        const on = "Capture is on";
        const off = "Automatic capture is off";
        const refused = "Capture is refused for this session";
        const unanswered = "cannot tell now whether capture is on";
        // What the look of the opening finds, what the answer to each refresh says, and what the dialog says behind each.
        for (const [first, later, shown] of [
            ["on", [undefined, undefined], [on, on, on]],
            ["on", ["off", undefined], [on, off, undefined]],
            ["off", ["off", undefined], [off, off, undefined]],
            ["refused", [undefined], [refused, undefined]],
            ["unanswered", [undefined], [unanswered, unanswered]],
            ["on", ["refused", undefined], [on, refused, undefined]],
            ["on", ["another connection", undefined], [on, undefined, undefined]],
            ["on", ["no answer"], [on, undefined]],
        ] as const) {
            const { pi, run } = harness();
            let generation = 1;
            const answers = [...later];
            const module = fakeModuleClient(({ body }) => {
                const said = body.looks === true ? first : answers.shift();
                if (said === "no answer") throw new Error("the daemon is gone");
                if (said === "another connection") generation += 1;
                const isWord = said !== undefined && said !== "another connection";
                const capture = isWord ? { capture: said } : {};
                return { result: { ...DAEMON_STATUS, ...capture } };
            });
            registerCtxStatusCommand(pi, {
                ...statusDeps({ ...module.client, generation: () => generation }),
                resolveProjectSettings: () => ({
                    projectIdentity: "proj",
                    beginsWithMemories: true,
                    offersCapture: true,
                }),
            });
            const said: string[][] = [];
            const { ui } = dialogUi(async (dialog) => {
                const says = () => {
                    const text = dialog.render(100).join("\n");
                    return [on, off, refused, unanswered].filter((word) => text.includes(word));
                };
                said.push(says());
                for (const _answer of later) {
                    await dialog.refresh();
                    said.push(says());
                }
            });
            await run("eidnara-status", "", { hasUI: true, ui });
            // Asked here, since the command answers a throw inside of the dialog with a text of its own.
            expect([first, later, said]).toEqual([
                first,
                later,
                shown.map((word) => (word === undefined ? [] : [word])),
            ]);
            const looks = module.calls.map(({ body }) => body.looks);
            expect(looks).toEqual([true, ...later.map(() => undefined)]);
        }
    });

    // Rejects a dialog that takes an edit of this harness's file for one of the file that the daemon looked at.
    it("keeps the word of the daemon's look where the daemon reads another user's file than the one that was edited", async () => {
        const root = mkdtempSync(join(tmpdir(), "eidnara-status-other-"));
        const configHome = process.env.XDG_CONFIG_HOME;
        process.env.XDG_CONFIG_HOME = root;
        try {
            const unanswered = "cannot tell now whether capture is on";
            const { pi, run } = harness();
            const summary =
                "fold authority eidnara; user config /srv/eidnara/eidnara.jsonc; session ses";
            const { client } = fakeModuleClient(({ body }) => ({
                result: {
                    ...DAEMON_STATUS,
                    summary,
                    ...(body.looks ? { capture: "unanswered" } : {}),
                },
            }));
            registerCtxStatusCommand(pi, {
                ...statusDeps(client),
                resolveProjectSettings: () => ({
                    projectIdentity: "proj",
                    beginsWithMemories: true,
                    offersCapture: true,
                }),
            });
            let drawn = "";
            const { ui } = dialogUi(async (dialog) => {
                mkdirSync(join(root, "eidnara"));
                writeFileSync(
                    join(root, "eidnara", "eidnara.jsonc"),
                    '{ "toast_duration_ms": 4000 }',
                );
                await dialog.refresh();
                drawn = dialog.render(400).join(" ");
            });
            await run("eidnara-status", "", { hasUI: true, ui });
            expect(drawn).toContain(unanswered);
        } finally {
            if (configHome === undefined) delete process.env.XDG_CONFIG_HOME;
            else process.env.XDG_CONFIG_HOME = configHome;
            rmSync(root, { recursive: true, force: true });
        }
    });

    // Rejects a dialog that keeps the daemon's "on" of its opening behind an edit of the user's file, also behind one that
    // names no switch, and one that falls between the daemon's look and the opening.
    it.each([
        ["a switch", '{ "memory": { "auto_capture": false } }', false],
        ["a switch, ahead of the opening", '{ "memory": { "auto_capture": false } }', true],
        ["a file that is no JSON", "{", false],
        ["an unknown key", '{ "nope": 1 }', false],
    ])("no longer says that capture is on once the user's file was edited: %s", async (name, text, isAhead) => {
        const root = mkdtempSync(join(tmpdir(), "eidnara-status-edited-"));
        const configHome = process.env.XDG_CONFIG_HOME;
        process.env.XDG_CONFIG_HOME = root;
        try {
            const file = join(root, "eidnara", "eidnara.jsonc");
            mkdirSync(join(root, "eidnara"));
            writeFileSync(file, '{ "memory": { "auto_capture": true } }');
            const { pi, run } = harness();
            const { client } = fakeModuleClient(({ body }) => {
                if (body.looks && isAhead) writeFileSync(file, text);
                return { result: { ...DAEMON_STATUS, ...(body.looks ? { capture: "on" } : {}) } };
            });
            registerCtxStatusCommand(pi, {
                ...statusDeps(client),
                resolveProjectSettings: () => ({
                    projectIdentity: "proj",
                    beginsWithMemories: true,
                    offersCapture: true,
                }),
            });
            const said: boolean[][] = [];
            const { ui } = dialogUi(async (dialog) => {
                const look = async (refreshes = true) => {
                    if (refreshes) await dialog.refresh();
                    const text = Bun.stripANSI(dialog.render(150).join(" ")).replace(
                        /[│\s]+/g,
                        " ",
                    );
                    said.push([
                        text.includes("Capture is on"),
                        text.includes("`memory.auto_capture: false`"),
                    ]);
                };
                await look(false);
                await look();
                writeFileSync(file, text);
                await look();
                await look();
            });
            await run("eidnara-status", "", { hasUI: true, ui });
            const behind = [false, name.startsWith("a switch")];
            const ahead = isAhead ? behind : [true, false];
            expect(said).toEqual([ahead, ahead, behind, behind]);
            // The text of a status goes by the same.
            if (!isAhead) return;
            writeFileSync(file, '{ "memory": { "auto_capture": true } }');
            const [entry] = await run("eidnara-status");
            expect(entry?.text).toContain("Switched off in your own file eidnara.jsonc");
            expect(entry?.text).not.toContain("Capture is on");
        } finally {
            if (configHome === undefined) delete process.env.XDG_CONFIG_HOME;
            else process.env.XDG_CONFIG_HOME = configHome;
            rmSync(root, { recursive: true, force: true });
        }
    });

    it("renders the daemon status fields as text when no TUI is available", async () => {
        const { pi, run } = harness();
        const module = fakeModuleClient(() => ({ result: DAEMON_STATUS }));
        registerCtxStatusCommand(pi, statusDeps(module.client));
        const [entry] = await run("eidnara-status");
        expect(module.calls[0]?.method).toBe("session.status");
        expect(module.calls[0]?.projectRoot).toBe(CWD_ROOT);
        expect(module.calls[0]?.body).toEqual({
            method: "session.status",
            session_id: "ses-1",
            looks: true,
        });
        expect(entry?.text).toContain("### Module Cache");
        expect(entry?.text).toContain(
            `- Usage: ${(42_000).toLocaleString()} / ${(100_000).toLocaleString()} tokens`,
        );
        expect(entry?.text).toContain("- Boundary: present");
        expect(entry?.text).toContain("- Coverage ordinal: 12");
        expect(entry?.text).toContain("- HistorySegments: 4");
        expect(entry?.text).toContain("- AWS credentials: unknown");
        expect(entry?.text).toContain("### Tail Hygiene");
        expect(entry?.text).toContain("65.1%");
    });

    it("renders the daemon's cached AWS credential observation", async () => {
        const { pi, run } = harness();
        const module = fakeModuleClient(() => ({
            result: {
                ...DAEMON_STATUS,
                aws_credentials: { kind: "environment", state: "ready", consecutive_failures: 0 },
            },
        }));
        registerCtxStatusCommand(pi, statusDeps(module.client));
        const [entry] = await run("eidnara-status");
        expect(entry?.text).toContain("- AWS credentials: environment ready");
    });

    it("names each configured model that Pi does not have", async () => {
        const { pi, run } = harness();
        const module = fakeModuleClient(() => ({
            result: {
                ...DAEMON_STATUS,
                // The run that ended on the name is a failed summary too, and says no more of it.
                history_summarizer: {
                    model_failures: [{ model: "openai/gpt-6", cause: "refused" }],
                },
                refused_models: {
                    models: [{ named: "openai/gpt-6", taken: "openai/gpt-6.3-astra" }],
                    summarizer_stopped: false,
                },
            },
        }));
        registerCtxStatusCommand(pi, statusDeps(module.client));
        const [entry] = await run("eidnara-status");
        expect(entry?.text).toContain(
            "- Pi has no model `openai/gpt-6`. It would use `openai/gpt-6.3-astra` instead,",
        );
        expect(entry?.text).not.toContain("no new summaries");
        expect(entry?.text).not.toContain("HistorySummarizer:");
    });

    it("renders the window derivation only when the daemon limit is absent or equals the usable window", async () => {
        const reservedModel = {
            model: {
                provider: "anthropic",
                id: "claude",
                contextWindow: 100_000,
                maxTokens: 20_000,
            },
            getContextUsage: () => ({ tokens: 42_000, percent: 42, contextWindow: 100_000 }),
        };
        const statuses = [
            { ...DAEMON_STATUS.usage },
            { current_total_input_tokens: 42_000, context_limit_tokens: 80_000 },
            { current_total_input_tokens: 42_000 },
        ];
        const { pi, run } = harness();
        const module = fakeModuleClient(() => ({
            result: { ...DAEMON_STATUS, usage: statuses.shift() },
        }));
        registerCtxStatusCommand(pi, statusDeps(module.client));

        const [differing] = await run("eidnara-status", "", reservedModel);
        expect(differing?.text).toContain("- Usage: 42,000 / 100,000 tokens");
        expect(differing?.text).not.toContain("usable (");

        const [, agreeing] = await run("eidnara-status", "", reservedModel);
        expect(agreeing?.text).toContain("- Usage: 42,000 / 80,000 tokens");
        expect(agreeing?.text).toContain("42k / 80k usable (52.5%)");

        const [, , noLimit] = await run("eidnara-status", "", reservedModel);
        expect(noLimit?.text).toContain("- Usage: 42,000 tokens");
        expect(noLimit?.text).toContain("42k / 80k usable (52.5%)");
    });

    it("says that the model has no window here only where it states one under 16,000 tokens", async () => {
        const { pi, run } = harness();
        const module = fakeModuleClient(() => ({ result: DAEMON_STATUS }));
        registerCtxStatusCommand(pi, statusDeps(module.client));
        // Pi's count of the usage names a window of its own, as behind a virtual model: that of the last answer.
        const counted =
            "- Context: 42k / 100k usable (42.0%) — window 100k − 0 reserve [shared_upfront]";
        for (const [contextWindow, line] of [
            [
                12_000,
                "- Context: no window for this model (12,000 tokens stated; Eidnara reads one from 16,000 on)",
            ],
            [16_000, counted],
            [0, counted],
        ] as const) {
            const model = { provider: "local", id: "small", contextWindow };
            const entry = (await run("eidnara-status", "", { model })).at(-1);
            const said = entry?.text.split("\n").filter((line) => line.startsWith("- Context:"));
            expect([contextWindow, said]).toEqual([contextWindow, [line]]);
        }
    });

    it("resolves project settings and the daemon route from the same invoking cwd", async () => {
        const { pi, run } = harness();
        const module = fakeModuleClient(() => ({ result: {} }));
        const resolvedFor: string[] = [];
        registerCtxStatusCommand(pi, {
            ...statusDeps(module.client),
            resolveProjectSettings: ({ cwd }) => {
                resolvedFor.push(cwd);
                return { projectIdentity: `proj:${cwd}`, beginsWithMemories: true };
            },
        });
        await run("eidnara-status", "", { cwd: "/tmp/project-a" });
        await run("eidnara-status", "", { cwd: "/tmp/project-b" });
        expect(resolvedFor).toEqual(["/tmp/project-a", "/tmp/project-b"]);
        expect(module.calls.map((call) => call.projectRoot)).toEqual([
            resolveProjectRootDirectory("/tmp/project-a"),
            resolveProjectRootDirectory("/tmp/project-b"),
        ]);
    });

    it("reports the unavailable line when session.status fails and notes compaction-off", async () => {
        const { pi, run } = harness();
        const module = fakeModuleClient(() => {
            throw new Error("socket closed");
        });
        registerCtxStatusCommand(pi, statusDeps(module.client, "a cause"));
        const [entry] = await run("eidnara-status");
        expect(entry?.text).toContain("Session status is unavailable: socket closed");
        expect(entry?.text).toContain(
            "**Compaction:** disabled (a cause). Pi's own compaction, if it is on, owns the context window.",
        );
        expect(entry?.text).not.toContain("### Module Cache");
    });

    it.each([
        "lookup",
        "rendering",
    ])("redacts a failed %s in what it shows and in what it logs", async (failing) => {
        const { pi, run } = harness();
        const lookup = failing === "lookup";
        const fail = (): never => {
            throw Object.assign(new TypeError(plain('password¦="hunter2" token¦="hunter3"')), {
                code: lookup ? "EPIPE" : plain("token¦: hunter3"),
            });
        };
        const module = fakeModuleClient(() => (lookup ? fail() : { result: DAEMON_STATUS }));
        registerCtxStatusCommand(pi, statusDeps(module.client));
        const log = spyOn(loggerModule, "sessionLog").mockImplementation(() => {});
        const fact = spyOn(loggerModule, "logFact").mockImplementation(() => {});
        try {
            const [entry] = await run(
                "eidnara-status",
                "",
                lookup ? {} : { getContextUsage: fail },
            );
            const shown = plain('password¦="<REDACTED:password>" token¦="<REDACTED:token>"');
            expect(entry?.text).toContain(shown);
            const lines = log.mock.calls.map(([, message]) => message);
            expect(lines.filter((line) => line.includes(shown))).toHaveLength(lookup ? 2 : 1);
            // An error among the arguments has its text in members that JSON leaves out.
            expect(Bun.inspect([entry, log.mock.calls])).not.toMatch(/hunter[23]/);
            expect(fact.mock.calls).toEqual(
                lookup ? [["error", { class: "TypeError", code: "EPIPE" }, "ses-1"]] : [],
            );
        } finally {
            log.mockRestore();
            fact.mockRestore();
        }
    });

    it.each([
        ["lookup", 500],
        ["rendering", 200],
    ] as const)("shows and logs no word of a secret that the cut of a failed %s goes through", async (failing, max) => {
        const { pi, run } = harness();
        const words = "y ".repeat(max / 2 - 10);
        const fail = (): never => {
            throw new Error(plain(`${words}password¦="ALPHA ${"b ".repeat(20)}"`));
        };
        const lookup = failing === "lookup";
        const module = fakeModuleClient(() => (lookup ? fail() : { result: DAEMON_STATUS }));
        registerCtxStatusCommand(pi, statusDeps(module.client));
        const log = spyOn(loggerModule, "sessionLog").mockImplementation(() => {});
        try {
            const usage = lookup ? {} : { getContextUsage: fail };
            const [entry] = await run("eidnara-status", "", usage);
            expect(entry?.text).toContain(`${words}…`);
            expect(Bun.inspect(log.mock.calls)).toContain(`${words}…`);
            expect(Bun.inspect([entry, log.mock.calls])).not.toContain("ALPHA");
        } finally {
            log.mockRestore();
        }
    });

    it("opens the dialog with a daemon answer and routes the read through the cwd root", async () => {
        const { pi, run } = harness();
        const module = fakeModuleClient(() => ({ result: DAEMON_STATUS }));
        registerCtxStatusCommand(pi, statusDeps(module.client));
        const { ui, opened } = dialogUi();
        const entries = await run("eidnara-status", "", { hasUI: true, ui });
        expect(opened()).toBe(1);
        expect(entries).toHaveLength(0);
        expect(module.calls.map((call) => call.method)).toEqual(["session.status"]);
        expect(module.calls[0]?.projectRoot).toBe(CWD_ROOT);
    });

    it("reports a status failure as text instead of opening a dialog of zero counts", async () => {
        const { pi, run } = harness();
        const module = fakeModuleClient(() => {
            throw new Error("socket closed");
        });
        // The plugin knows from its own load that memory is off, so the text says it with no word of the daemon.
        const storedMemoryOff = "Memory is off, by a file.";
        const memoryOff = "Memory is off, by /home/u/a-file.";
        registerCtxStatusCommand(pi, {
            ...statusDeps(module.client),
            resolveProjectSettings: () => ({
                projectIdentity: "proj",
                beginsWithMemories: true,
                memoryOff,
                storedMemoryOff,
            }),
        });
        const { ui, opened } = dialogUi();
        const [entry] = await run("eidnara-status", "", { hasUI: true, ui });
        expect(opened()).toBe(0);
        expect(entry?.text).toContain("Session status is unavailable: socket closed");
        expect(entry?.text).toEndWith(`\n\n**Memory:** ${storedMemoryOff}`);
    });

    it("reports compaction-off as text instead of a dialog that cannot show the mode", async () => {
        const { pi, run } = harness();
        const module = fakeModuleClient(() => ({ result: DAEMON_STATUS }));
        registerCtxStatusCommand(pi, statusDeps(module.client, "a cause"));
        const { ui, opened } = dialogUi();
        const [entry] = await run("eidnara-status", "", { hasUI: true, ui });
        expect(opened()).toBe(0);
        expect(entry?.text).toContain(
            "**Compaction:** disabled (a cause). Pi's own compaction, if it is on, owns",
        );
        expect(entry?.text).toContain("### Module Cache");
    });
});

describe("Pi /eidnara-recomp", () => {
    it("says that it is off, whatever is typed behind it, and touches no footer", async () => {
        const { pi, run, footer } = harness();
        registerCtxRecompCommand(pi);
        for (const args of ["", "1-40", "bogus"]) {
            const entry = (await run("eidnara-recomp", args)).at(-1);
            expect(entry?.text).toBe(
                "## Eidnara Recomp: Off\n\n/eidnara-recomp is off for now. It could take the early part of a long session away from the model. Your summaries are as they were.",
            );
            expect(entry?.level).toBe("warning");
        }
        expect(footer).toEqual([]);
    });
});
