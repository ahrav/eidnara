import { afterEach, beforeEach, describe, expect, it, spyOn } from "bun:test";
import { mkdirSync, mkdtempSync, realpathSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { __setProjectIdentityTestHooks } from "@eidnara/opencode/features/context/project-identity";
import { configurePrincipal } from "@eidnara/opencode/hooks/context/module-transport";
import { HostClient } from "@eidnara/opencode/shared/host-client";
import * as hostLifecycle from "@eidnara/opencode/shared/host-lifecycle";
import * as regularFile from "@eidnara/opencode/shared/regular-file";
import { daemonByName } from "@eidnara/opencode/testing/daemon-by-name";
import { everyLogCall } from "@eidnara/opencode/testing/every-log-call";
import { createCountingPi, eventually } from "./__tests__/test-utils";
import { type CtxStatusEntryData, shownEntryText } from "./commands/pi-command-utils";
import eidnaraPiExtension, { __test } from "./index";
import * as subagentModule from "./subagent-runner";
import { EIDNARA_PI_SUBAGENT_ENV } from "./subagent-runner";

const ENV = ["XDG_CONFIG_HOME", "XDG_DATA_HOME", EIDNARA_PI_SUBAGENT_ENV];

describe("the user's file names another person while Pi runs", () => {
    let root: string;
    let restore: (() => void)[];
    let daemon: ReturnType<typeof daemonByName>;
    const forgetNotice = () =>
        Reflect.deleteProperty(globalThis, Symbol.for("eidnara.pi.new-name-notice-shown"));

    beforeEach(() => {
        forgetNotice();
        root = realpathSync.native(mkdtempSync(join(tmpdir(), "eidnara-pi-changed-name-")));
        for (const name of ["config/eidnara", "project/.git"])
            mkdirSync(join(root, name), { recursive: true });
        const saved = ENV.map((key) => [key, process.env[key]] as const);
        process.env.XDG_CONFIG_HOME = join(root, "config");
        process.env.XDG_DATA_HOME = join(root, "data");
        delete process.env[EIDNARA_PI_SUBAGENT_ENV];
        daemon = daemonByName();
        const policy = spyOn(hostLifecycle, "createManagedLifecyclePolicy").mockReturnValue(
            daemon.policy as never,
        );
        const connect = spyOn(HostClient, "connect").mockResolvedValue(daemon.client as never);
        restore = [policy, connect].map((spy) => () => spy.mockRestore());
        restore.push(() => {
            for (const [key, value] of saved) {
                if (value === undefined) delete process.env[key];
                else process.env[key] = value;
            }
        });
        __test.clearPiEidnaraActive();
    });

    afterEach(() => {
        for (const undo of restore) undo();
        __setProjectIdentityTestHooks({});
        __test.clearPiEidnaraActive();
        configurePrincipal(undefined);
        forgetNotice();
        rmSync(root, { recursive: true, force: true });
    });

    const save = (config: object) =>
        writeFileSync(join(root, "config/eidnara/eidnara.jsonc"), JSON.stringify(config));

    /** Starts the extension for one session, as Pi does at its start and at `/reload`. */
    const open = async (sessionId: string) => {
        const { pi, allHandlers, commandHandlers } = createCountingPi();
        // Pi hands what an extension sends to the input handlers, and shows an entry by its live text.
        const sent: Promise<void>[] = [];
        const entries: CtxStatusEntryData[] = [];
        Object.assign(pi, {
            sendUserMessage: (text: string) =>
                sent.push(run("input", { text, source: "extension" })),
            appendEntry: (_type: string, data: CtxStatusEntryData) => entries.push(data),
        });
        await eidnaraPiExtension(pi);
        const branch: { id: string }[] = [];
        const notified: string[] = [];
        /** One entry for each notice that fails from here on. */
        const fails: true[] = [];
        const ctx = {
            cwd: join(root, "project"),
            hasUI: true,
            mode: "rpc",
            model: { provider: "openai", id: "test" },
            ui: {
                notify: (text: string) => {
                    if (fails.splice(0, 1).length > 0) throw new Error(`not shown: ${text}`);
                    notified.push(text);
                },
                setStatus: () => undefined,
                setWidget: () => undefined,
            },
            sessionManager: {
                getSessionId: () => sessionId,
                getLeafId: () => branch.at(-1)?.id ?? null,
                getEntries: () => branch,
                getBranch: () => branch,
                getEntry: (id: string) => {
                    const at = branch.findIndex((entry) => entry.id === id);
                    return at < 0
                        ? undefined
                        : { ...branch[at], parentId: branch[at - 1]?.id ?? null };
                },
                buildSessionProjection: () => ({ messages: [] }),
            },
        };
        const run = async (event: string, payload: object) => {
            for (const handler of allHandlers.get(event) ?? [])
                await (handler as (...args: unknown[]) => unknown)(payload, ctx);
        };
        await run("session_start", { reason: "startup" });
        return {
            ctx,
            fails,
            status: async () => {
                notified.length = 0;
                entries.length = 0;
                await commandHandlers.get("eidnara-status")?.("", ctx);
                return [...notified.splice(0), ...entries.map(shownEntryText)].join("\n");
            },
            /** Opens the status as Pi's terminal does, in a dialog, and gives its rows. */
            dialog: async () => {
                const rows: string[] = [];
                type Dialog = { render(width: number): string[]; dispose(): void };
                const custom = async (factory: (...parts: unknown[]) => Dialog) => {
                    const theme = { fg: (_name: string, row: string) => row, bold: String };
                    const tui = {
                        requestRender: () => undefined,
                        terminal: { columns: 400, rows: 400 },
                    };
                    const dialog = factory(tui, theme, undefined, () => undefined);
                    // At this width a sentence is one row.
                    rows.push(...dialog.render(400));
                    dialog.dispose();
                    return true;
                };
                Object.assign(ctx.ui, { custom });
                await commandHandlers.get("eidnara-status")?.("", ctx);
                Reflect.deleteProperty(ctx.ui, "custom");
                return rows.join("\n");
            },
            /** Gives `/eidnara-aug` a prompt, which goes out as the plugin's own message, and gives the count of those and what the
             * session was told of its name. */
            augments: async (text: string) => {
                notified.length = 0;
                await commandHandlers.get("eidnara-aug")?.(text, ctx);
                await Promise.all(sent);
                const told = notified.splice(0).filter((each) => each.startsWith("Your file"));
                return [sent.length, ...told];
            },
            /** Sends a prompt alone, and gives what the session was told. */
            prompt: async (text: string, source = "interactive", hasUI = true) => {
                notified.length = 0;
                ctx.hasUI = hasUI;
                await run("input", { text, source });
                ctx.hasUI = true;
                return notified.splice(0);
            },
            /** Types a prompt and ends the turn, once the daemon has what was typed, and gives what the session was told. */
            type: async (text: string) => {
                notified.length = 0;
                await run("input", { text, source: "interactive" });
                const content = [{ type: "text", text }];
                branch.push({
                    type: "message",
                    id: `entry-${branch.length}`,
                    timestamp: new Date().toISOString(),
                    message: { role: "user", content, timestamp: Date.now() },
                } as never);
                await run("agent_end", {});
                await eventually(() => daemon.kept.some((kept) => kept.text === text));
                return notified.splice(0);
            },
            end: () => run("session_shutdown", { reason: "quit" }),
        };
    };

    /** The sentences for a client of RPC, which has no `/reload`. */
    const goesOn = (now: string, opened: string, kept: string, step = "Start Pi again") =>
        `Your file now names ${now}. This session was opened ${opened} and goes on so: what Eidnara keeps by itself of what you type is kept ${kept}. ${step} and start a new session for the new name.`;
    const SAYS = goesOn('"alice"', "under no name", "for the project");
    const OFF = { memory: { auto_capture: false } };
    const ALICE = { principal: "alice" };
    const BOB = { principal: "bob" };

    // Rejects a status and a prompt that say nothing, a notice at each prompt or behind each `/reload`, words that are untrue
    // of the case, and a route that goes on under the name of now.
    it.each([
        ["a name for none", {}, ALICE, goesOn('"alice"', "under no name", "for the project")],
        ["another name", BOB, ALICE, goesOn('"alice"', 'as "bob"', 'under "bob"')],
        ["no name for one", BOB, {}, goesOn("nobody", 'as "bob"', 'under "bob"')],
    ])("%s is told by the status and by one notice, and changes no route", async (_case, before, after, says) => {
        const name = "principal" in before ? before.principal : undefined;
        const line = name === undefined ? "Name: none" : "Name: bob \\(from .*, read at .*\\)";
        save(before);
        const session = await open("ses-open");
        expect(await session.type("Always run the linter.")).toEqual([]);
        save(after);
        // What an extension sends is typed by nobody, and a run without an interface shows nothing.
        expect(await session.prompt("Go on.", "extension")).toEqual([]);
        expect(await session.prompt("Go on.", "interactive", false)).toEqual([]);
        const log = everyLogCall(spyOn);
        restore.push(() => log.restore());
        expect(await session.prompt("Always use tabs.", "rpc")).toEqual([says]);
        log.restore();
        expect(log.text()).not.toMatch(/Your file now names|alice/);
        expect(await session.type("Always use tabs.")).toEqual([]);
        expect(await session.type("Never push on a Friday.")).toEqual([]);
        const text = await session.status();
        expect(text).toMatch(
            new RegExp(`\n\n${line}\nYour file now names .*\n\n### Memory Project\n`),
        );
        expect(text).toContain(`\n${says}\n`);
        expect(text).not.toContain("No name is in force");
        expect(daemon.kept.map((kept) => kept.name)).toEqual(Array(3).fill(name));
        await session.end();
        // A second change of the process is the status's alone, also behind `/reload`.
        __test.clearPiEidnaraActive();
        const later = await open("ses-later");
        save({ principal: "caroline" });
        expect(await later.type("Keep the changelog short.")).toEqual([]);
        expect(await later.status()).toContain('\nYour file now names "caroline". ');
        await later.end();
    });

    // Rejects words by which a statement is kept where capture takes none of the session, or nobody says whether it does.
    it.each([
        ["the daemon takes nothing", {}, "off"],
        ["the daemon refuses the session", {}, "refused"],
        ["the plugin's own settings say no", OFF, "on"],
        ["the daemon cannot tell", {}, "unanswered"],
    ] as const)("where %s, the status and the notice claim of no statement that it is kept", async (_case, own, capture) => {
        save(own);
        Object.assign(daemon.status, { capture });
        const session = await open("ses-open");
        save({ ...own, ...ALICE });
        expect(await session.prompt("Always use tabs.")).toEqual([SAYS]);
        expect(await session.status()).toContain(`\n\nName: none\n${SAYS}\n\n`);
        await session.end();
    });

    // Rejects a command that the client does not have.
    it("names /reload in Pi's terminal alone", async () => {
        save({});
        const session = await open("ses-open");
        session.ctx.mode = "tui";
        save(ALICE);
        const says = goesOn('"alice"', "under no name", "for the project", "Run /reload");
        expect(await session.prompt("Always use tabs.")).toEqual([says]);
        expect(await session.status()).toContain(`\n\nName: none\n${says}\n\n`);
        session.ctx.mode = "rpc";
        expect(await session.status()).toContain(`\n\nName: none\n${SAYS}\n\n`);
        await session.end();
    });

    // Rejects a dialog that stops saying that no name is in force where the file tells none, and a status that spends the
    // notice, as a text and as the dialog.
    it("the dialog of Pi's terminal goes on saying that no name is in force, and no status spends the notice", async () => {
        // The dialog is for a session that Eidnara folds, which needs a model for its summaries.
        const config = { history_summarizer: { model: "openai/test" } };
        save(config);
        const session = await open("ses-open");
        session.ctx.mode = "tui";
        const unnamed = "No name is in force, so it is kept for the project";
        expect(await session.dialog()).toContain(unnamed);
        // No harness starts with this file, so it tells no name.
        save({ ...config, ...ALICE, no_such_key: 1 });
        expect(await session.dialog()).toContain(unnamed);
        session.ctx.mode = "rpc";
        save({ ...config, ...ALICE });
        expect(await session.status()).toContain(`\n\nName: none\n${SAYS}\n\n`);
        session.ctx.mode = "tui";
        const says = goesOn('"alice"', "under no name", "for the project", "Run /reload");
        expect(await session.dialog()).toContain(says);
        expect(await session.prompt("Always use tabs.")).toEqual([says]);
        await session.end();
    });

    // Rejects a notice that passes over what the user typed behind `/eidnara-aug`, and one at each such prompt.
    it("comes with a prompt that goes out by /eidnara-aug", async () => {
        const result = { ok: false, reason: "error", error: "no model answered", durationMs: 1 };
        const runner = spyOn(subagentModule, "PiSubagentRunner").mockImplementation(
            () => ({ harness: "pi", run: async () => result }) as never,
        );
        restore.push(() => runner.mockRestore());
        const config = { context_researcher: { model: "test/model" } };
        save(config);
        const session = await open("ses-open");
        await session.type("Always run the linter.");
        save({ ...config, ...ALICE });
        expect(await session.augments("Always use tabs.")).toEqual([1, SAYS]);
        expect(await session.augments("Never push on a Friday.")).toEqual([2]);
        await session.end();
    });

    // Rejects a notice that counts as shown where it failed or where the file told no name, one whose failure writes the
    // names to the log, and one in a project whose settings keep Eidnara off.
    it("is tried again behind a failure of which nothing is logged, and waits for a project that Eidnara serves", async () => {
        save({});
        const session = await open("ses-open");
        await session.type("Always run the linter.");
        // No harness starts with this file, so it tells no name.
        save({ ...ALICE, no_such_key: 1 });
        expect(await session.prompt("Name each file by its rule.")).toEqual([]);
        save(ALICE);
        const log = everyLogCall(spyOn);
        restore.push(() => log.restore());
        session.fails.push(true);
        expect(await session.prompt("Always use tabs.")).toEqual([]);
        expect(log.text()).not.toMatch(/Your file now names|alice/);
        const refused = join(root, "refused");
        mkdirSync(join(refused, ".git"), { recursive: true });
        mkdirSync(join(refused, ".eidnara"));
        writeFileSync(join(refused, ".eidnara/eidnara.jsonc"), '{ "no_such_key": 1 }');
        const { cwd } = session.ctx;
        session.ctx.cwd = refused;
        expect(await session.prompt("Keep the changelog short.")).toEqual([]);
        // Nor does it cost a read of that project's settings where the names agree.
        save({});
        await session.prompt("Keep each file short.");
        const reads = spyOn(regularFile, "readRegularFileBytesSync");
        restore.push(() => reads.mockRestore());
        await session.prompt("Sort the imports.");
        // The notes of where a message was typed are no settings.
        const settings = reads.mock.calls.filter(([file]) => !file.includes("typed-roots"));
        expect(settings).toEqual([]);
        save(ALICE);
        session.ctx.cwd = cwd;
        expect(await session.prompt("Never push on a Friday.")).toEqual([SAYS]);
        expect(await session.prompt("Name each test by its rule.")).toEqual([]);
        await session.end();
    });

    // Rejects a comparison with the name that the process read last, also where the route is looked for under the folder
    // that Pi runs in and not under its project's.
    it("a session goes by its own route where a later start has read the new name", async () => {
        save({});
        const session = await open("ses-open");
        await session.type("Always run the linter.");
        save(ALICE);
        configurePrincipal({ name: "alice", file: join(root, "config"), readAtMs: Date.now() });
        session.ctx.cwd = join(root, "project/src");
        mkdirSync(session.ctx.cwd);
        expect(await session.type("Always use tabs.")).toEqual([SAYS]);
        expect(await session.status()).toContain(`\n\nName: none\n${SAYS}\n\n`);
        await session.end();
    });

    // Rejects a comparison by the file's mark alone.
    it.each([
        ["a session with a name", BOB],
        ["a session without one", {}],
    ])("%s is told nothing new by an unchanged file or by another key", async (_case, config) => {
        save(config);
        const session = await open("ses-open");
        await session.type("Always run the linter.");
        const before = await session.status();
        expect(before).not.toContain("Your file now names");
        expect(before.includes("No name is in force")).toBe(!("principal" in config));
        for (const next of [config, { ...config, toast_duration_ms: 4_000 }]) {
            save(next);
            expect(await session.type(`Rule ${daemon.kept.length}.`)).toEqual([]);
            expect(await session.status()).toBe(before);
        }
        await session.end();
    });
});
