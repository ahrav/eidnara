import { afterEach, beforeEach, describe, expect, it, mock, spyOn } from "bun:test";
import { mkdirSync, mkdtempSync, realpathSync, rmSync, symlinkSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import {
    __setProjectIdentityTestHooks,
    resolveProjectRootDirectory,
} from "@eidnara/opencode/features/context/project-identity";
import * as loggerModule from "@eidnara/opencode/shared/logger";
import { MAX_NOTICE_WORDS, wordsIn } from "@eidnara/opencode/shared/notice-limit";
import { createCountingPi, fakeContext } from "./__tests__/test-utils";
import eidnaraPiExtension, { __test } from "./index";
import { EIDNARA_PI_SUBAGENT_ENV } from "./subagent-runner";
import { missingTurnsNotice } from "./transform/pi-transform";

const originalEnv = {
    EIDNARA_PI_SUBAGENT: process.env.EIDNARA_PI_SUBAGENT,
    XDG_CONFIG_HOME: process.env.XDG_CONFIG_HOME,
    XDG_DATA_HOME: process.env.XDG_DATA_HOME,
};
const tempRoots: string[] = [];

function tempDir(prefix: string): string {
    const dir = realpathSync.native(mkdtempSync(join(tmpdir(), prefix)));
    tempRoots.push(dir);
    return dir;
}

/** Pi compares the session's project root with home, so the fixture home must be its own root. */
function fakeHome(): string {
    const home = tempDir("eidnara-pi-home-");
    expect(resolveProjectRootDirectory(home)).toBe(home);
    return home;
}

function isolateUserConfig(userConfig: unknown = {}): string {
    const root = tempDir("eidnara-pi-home-notice-");
    process.env.XDG_CONFIG_HOME = join(root, "config");
    process.env.XDG_DATA_HOME = join(root, "data");
    delete process.env[EIDNARA_PI_SUBAGENT_ENV];
    const configPath = join(root, "config", "eidnara", "eidnara.jsonc");
    mkdirSync(join(root, "config", "eidnara"), { recursive: true });
    writeFileSync(configPath, JSON.stringify(userConfig));
    return configPath;
}

type Handler = (event: unknown, ctx: unknown) => unknown;

async function sessionStartHandlers(): Promise<Handler[]> {
    __test.clearPiEidnaraActive();
    const registrations = createCountingPi();
    await eidnaraPiExtension(registrations.pi);
    const handlers = (registrations.allHandlers.get("session_start") ?? []) as Handler[];
    expect(handlers.length).toBeGreaterThan(1);
    return handlers;
}

async function startSession(
    handlers: Handler[],
    cwd: string,
    session: { hasUI?: boolean; mode?: string; failNotify?: boolean } = {},
): Promise<Array<[string, string]>> {
    const notify = mock((_text: string, _level: string) => {
        if (session.failNotify) throw new Error("notify failed");
    });
    const ctx = {
        ...fakeContext("ses-home-notice", cwd),
        hasUI: session.hasUI ?? true,
        mode: "mode" in session ? session.mode : "tui",
        ui: { notify, setStatus: () => undefined },
    };
    for (const handler of handlers) await handler({ reason: "startup" }, ctx);
    return notify.mock.calls.map(([text, level]) => [text, level]);
}

function homeNotices(notices: Array<[string, string]>): Array<[string, string]> {
    return notices.filter(([text]) => text.includes("allow_home_project"));
}

beforeEach(() => {
    __test.resetHomeDirectoryNotice();
});

afterEach(() => {
    for (const [key, value] of Object.entries(originalEnv)) {
        if (value === undefined) delete process.env[key];
        else process.env[key] = value;
    }
    __setProjectIdentityTestHooks({});
    __test.clearPiEidnaraActive();
    __test.resetHomeDirectoryNotice();
    for (const root of tempRoots.splice(0)) rmSync(root, { recursive: true, force: true });
});

describe("Pi's notice of a release below the floor", () => {
    // Rejects an extension that says nothing of the release, as where setup was cancelled for it, and one that says it at
    // each start or on a release that reaches the floor.
    it("names the release that Eidnara needs and the update, once, in a session with a UI", async () => {
        isolateUserConfig();
        const cwd = tempDir("eidnara-pi-older-");
        const pi = tempDir("eidnara-pi-release-");
        mkdirSync(join(pi, "dist/bundle"), { recursive: true });
        writeFileSync(join(pi, "dist/bundle/cli.js"), "");
        symlinkSync(join(pi, "dist/bundle/cli.js"), join(cwd, "pi"));
        const script = process.argv[1] as string;
        const older = (notices: Array<[string, string]>) =>
            notices.filter(([text]) => text.includes(" is older than "));
        process.argv[1] = join(cwd, "pi");
        try {
            for (const version of ["1.8.0", "1.7.0"]) {
                const manifest = { name: "@earendil-works/pi-coding-agent", version };
                writeFileSync(join(pi, "package.json"), JSON.stringify(manifest));
                // As in a process of its own.
                delete (globalThis as Record<symbol, unknown>)[
                    Symbol.for("eidnara.pi.factory-seen")
                ];
                const handlers = await sessionStartHandlers();
                const print = { hasUI: false, mode: "print" };
                expect(older(await startSession(handlers, cwd, print))).toEqual([]);
                expect(older(await startSession(handlers, cwd, { failNotify: true }))).toHaveLength(
                    version === "1.7.0" ? 1 : 0,
                );
                const told = older(await startSession(handlers, cwd));
                const text =
                    /^Eidnara needs a later Pi\. Pi 1\.7\.0 is older than required 1\.8\.0, .* Run `pi update` /;
                expect(told).toEqual(
                    version === "1.7.0" ? [[expect.stringMatching(text), "warning"]] : [],
                );
                expect(older(await startSession(await sessionStartHandlers(), cwd))).toEqual([]);
            }
        } finally {
            process.argv[1] = script;
        }
    });
});

describe("Pi's notice of a summarizer that is turned off", () => {
    it("is shown once for a user, in a session with a UI, also behind a reload", async () => {
        isolateUserConfig({ history_summarizer: { model: "openai/gpt-6", disable: true } });
        const cwd = tempDir("eidnara-pi-summarizer-off-");
        const off = (notices: Array<[string, string]>) =>
            notices.filter(([text]) => text.startsWith("To have the summarizer back, "));
        const warned = spyOn(loggerModule.log, "warn");
        const handlers = await sessionStartHandlers();
        const logged = warned.mock.calls.map(([line]) => String(line));
        warned.mockRestore();
        expect(logged).toEqual([
            expect.stringMatching(
                / To have the summarizer back, .*; a message can be dropped once it has waited more than seven days and /,
            ),
        ]);

        expect(off(await startSession(handlers, cwd, { hasUI: false, mode: "print" }))).toEqual([]);
        expect(off(await startSession(handlers, cwd, { failNotify: true }))).toHaveLength(1);
        expect(off(await startSession(handlers, cwd))).toEqual([
            [
                expect.stringMatching(
                    /and restart Pi\. Earlier releases ignored it\..*; it can be dropped after seven days, or 30 where nobody works\./,
                ),
                "warning",
            ],
        ]);
        expect(off(await startSession(handlers, cwd))).toEqual([]);
        expect(off(await startSession(await sessionStartHandlers(), cwd))).toEqual([]);
    });
});

describe("Pi home-directory notice", () => {
    it("warns once per process in a home-directory session with a UI and names the setting", async () => {
        const configPath = isolateUserConfig();
        const home = fakeHome();
        __setProjectIdentityTestHooks({ homeDirectory: () => home });
        const handlers = await sessionStartHandlers();

        expect(homeNotices(await startSession(handlers, home))).toEqual([
            [
                "Eidnara has no project for this session, since its project root is your home directory. To give it one, set " +
                    `"allow_home_project": true in ${configPath}, then run /reload. To end this notice, set it to false. ` +
                    "Until then Pi skips its own turn checkpoint and memory extraction here, and the eidnara_search, " +
                    "eidnara_memory and eidnara_note tools refuse to run. When Eidnara compaction is on, its passes still " +
                    "reach the daemon.",
                "warning",
            ],
        ]);
        expect(homeNotices(await startSession(handlers, home))).toEqual([]);
        expect(homeNotices(await startSession(await sessionStartHandlers(), home))).toEqual([]);
        __test.resetHomeDirectoryNotice();
        const texts = (await startSession(await sessionStartHandlers(), home)).map(
            ([text]) => text,
        );
        expect(texts).not.toEqual([]);
        for (const text of [
            ...texts,
            missingTurnsNotice({ prompt: "a prompt of mine ".repeat(40) } as never),
        ])
            expect(wordsIn(text)).toBeLessThanOrEqual(MAX_NOTICE_WORDS);
    });

    it("reads the user's no once for a runtime, and anew behind a reload", async () => {
        const configPath = isolateUserConfig({ allow_home_project: false });
        const home = fakeHome();
        __setProjectIdentityTestHooks({ homeDirectory: () => home });
        const handlers = await sessionStartHandlers();
        expect(homeNotices(await startSession(handlers, home))).toEqual([]);
        writeFileSync(configPath, "{}");
        expect(homeNotices(await startSession(handlers, home))).toEqual([]);
        expect(homeNotices(await startSession(await sessionStartHandlers(), home))).toHaveLength(1);
    });

    it("warns a session whose nearest Git repository is the home directory", async () => {
        isolateUserConfig();
        const home = fakeHome();
        mkdirSync(join(home, ".git"));
        const nested = join(home, "work", "inner");
        mkdirSync(nested, { recursive: true });
        __setProjectIdentityTestHooks({ homeDirectory: () => home });
        const handlers = await sessionStartHandlers();

        expect(homeNotices(await startSession(handlers, nested))).toHaveLength(1);
    });

    it.each([
        ["an RPC session", "rpc"],
        ["a session without a mode", undefined],
    ] as const)("tells %s to restart Pi", async (_case, mode) => {
        isolateUserConfig();
        const home = fakeHome();
        __setProjectIdentityTestHooks({ homeDirectory: () => home });

        const [notice] = homeNotices(
            await startSession(await sessionStartHandlers(), home, { mode }),
        );
        expect(notice?.[0]).toContain(", then restart Pi. ");
    });

    it("keeps the warning for the next session when the notification throws", async () => {
        isolateUserConfig();
        const home = fakeHome();
        __setProjectIdentityTestHooks({ homeDirectory: () => home });
        const handlers = await sessionStartHandlers();

        await startSession(handlers, home, { failNotify: true });
        expect(homeNotices(await startSession(handlers, home))).toHaveLength(1);
    });

    it("shows nothing without a UI and keeps the warning for the next session with one", async () => {
        isolateUserConfig();
        const home = fakeHome();
        __setProjectIdentityTestHooks({ homeDirectory: () => home });
        const handlers = await sessionStartHandlers();

        expect(homeNotices(await startSession(handlers, home, { hasUI: false }))).toEqual([]);
        expect(homeNotices(await startSession(handlers, home))).toHaveLength(1);
    });

    it.each([
        ["outside the home directory", {}, false],
        ["with allow_home_project on", { allow_home_project: true }, true],
        ["with allow_home_project set to false", { allow_home_project: false }, true],
        ["with memory off", { memory: { enabled: false } }, true],
    ] as const)("shows nothing %s", async (_case, userConfig, inHome) => {
        isolateUserConfig(userConfig);
        const home = fakeHome();
        const elsewhere = tempDir("eidnara-pi-project-");
        __setProjectIdentityTestHooks({ homeDirectory: () => home });

        const notices = await startSession(await sessionStartHandlers(), inHome ? home : elsewhere);
        expect(homeNotices(notices)).toEqual([]);
    });

    it("shows nothing when the lookup throws, and session start continues", async () => {
        isolateUserConfig();
        const home = fakeHome();
        const handlers = await sessionStartHandlers();
        __setProjectIdentityTestHooks({
            homeDirectory: () => {
                throw new Error("home lookup failed");
            },
        });
        // The line names the session: a public report on another one leaves the failure out.
        const logSpy = spyOn(loggerModule.sessionLog, "info").mockImplementation(() => undefined);
        try {
            expect(homeNotices(await startSession(handlers, home))).toEqual([]);
            expect(
                logSpy.mock.calls.some(
                    ([sessionId, message]) =>
                        sessionId === "ses-home-notice" &&
                        message.includes("home directory notice not shown"),
                ),
            ).toBe(true);
        } finally {
            logSpy.mockRestore();
        }

        __setProjectIdentityTestHooks({ homeDirectory: () => home });
        expect(homeNotices(await startSession(handlers, home))).toHaveLength(1);
    });
});
