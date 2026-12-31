import { afterEach, beforeEach, describe, expect, it, spyOn } from "bun:test";
import { mkdirSync, mkdtempSync, realpathSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { __setProjectIdentityTestHooks } from "@eidnara/opencode/features/context/project-identity";
import { configurePrincipal } from "@eidnara/opencode/hooks/context/module-transport";
import { HostClient } from "@eidnara/opencode/shared/host-client";
import * as hostLifecycle from "@eidnara/opencode/shared/host-lifecycle";
import { daemonByName } from "@eidnara/opencode/testing/daemon-by-name";
import { everyLogCall } from "@eidnara/opencode/testing/every-log-call";
import { createCountingPi, eventually } from "./__tests__/test-utils";
import eidnaraPiExtension, { __test } from "./index";
import { EIDNARA_PI_SUBAGENT_ENV } from "./subagent-runner";

const ENV = ["XDG_CONFIG_HOME", "XDG_DATA_HOME", EIDNARA_PI_SUBAGENT_ENV];

describe("the user's file names another person while Pi runs", () => {
    let root: string;
    let restore: (() => void)[];
    let daemon: ReturnType<typeof daemonByName>;
    const forgetNotice = () =>
        Reflect.deleteProperty(globalThis, Symbol.for("eidnara.changed-name-notice-shown"));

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
        await eidnaraPiExtension(pi);
        const branch: { id: string }[] = [];
        const notified: string[] = [];
        const ctx = {
            cwd: join(root, "project"),
            hasUI: true,
            mode: "rpc",
            model: { provider: "openai", id: "test" },
            ui: {
                notify: (text: string) => notified.push(text),
                setStatus: () => undefined,
                setWidget: () => undefined,
            },
            sessionManager: {
                getSessionId: () => sessionId,
                getLeafId: () => branch.at(-1)?.id ?? null,
                getEntries: () => branch,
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
            status: async () => {
                notified.length = 0;
                await commandHandlers.get("eidnara-status")?.("", ctx);
                return notified.splice(0).join("\n");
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

    const goesOn = (now: string, opened: string, kept?: string) =>
        `Your file now names ${now}. This session was opened ${opened} and goes on so${kept === undefined ? "" : `: what you state is kept ${kept}`}. Run /reload and start a new session for the new name.`;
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
        expect(text).not.toContain("No name is set");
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

    // Rejects words on whom a statement is kept for where none is, and none where nobody says so. The notice has no answer of
    // the daemon at hand and goes by the plugin's own settings.
    it.each([
        ["the daemon takes nothing", {}, "off", false, true],
        ["the daemon refuses the session", {}, "refused", false, true],
        ["the settings that the plugin loaded say no", OFF, "on", false, false],
        ["the daemon does not say", {}, undefined, true, true],
        ["the daemon cannot tell", {}, "unanswered", true, true],
        ["the folder is no project", {}, "on", false, false, true],
    ] as const)("where %s, the words on whom a statement is kept for go by that", async (_case, own, capture, inStatus, inNotice, isHome = false) => {
        if (isHome) __setProjectIdentityTestHooks({ homeDirectory: () => join(root, "project") });
        save(own);
        Object.assign(daemon.status, { capture });
        const session = await open("ses-open");
        save({ ...own, ...ALICE });
        const says = (isKept: boolean) =>
            goesOn('"alice"', "under no name", isKept ? "for the project" : undefined);
        expect(await session.prompt("Always use tabs.")).toEqual([says(inNotice)]);
        expect(await session.status()).toContain(`\n\nName: none\n${says(inStatus)}\n\n`);
        await session.end();
    });

    // Rejects a comparison with the name that the process read last.
    it("a session goes by its own route where a later start has read the new name", async () => {
        save({});
        const session = await open("ses-open");
        await session.type("Always run the linter.");
        save(ALICE);
        configurePrincipal({ name: "alice", file: join(root, "config"), readAtMs: Date.now() });
        const says = goesOn('"alice"', "under no name", "for the project");
        expect(await session.type("Always use tabs.")).toEqual([says]);
        expect(await session.status()).toContain(`\n\nName: none\n${says}\n\n`);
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
        expect(before.includes("No name is set")).toBe(!("principal" in config));
        for (const next of [config, { ...config, toast_duration_ms: 4_000 }]) {
            save(next);
            expect(await session.type(`Rule ${daemon.kept.length}.`)).toEqual([]);
            expect(await session.status()).toBe(before);
        }
        await session.end();
    });
});
