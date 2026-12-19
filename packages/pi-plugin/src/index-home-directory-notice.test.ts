import { afterEach, beforeEach, describe, expect, it, mock, spyOn } from "bun:test";
import { mkdirSync, mkdtempSync, realpathSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { __setProjectIdentityTestHooks } from "@eidnara/opencode/features/context/project-identity";
import * as loggerModule from "@eidnara/opencode/shared/logger";
import { createCountingPi, fakeContext } from "./__tests__/test-utils";
import eidnaraPiExtension, { __test } from "./index";
import { resetPiKernelClientsForTest } from "./kernel-client-pi";
import { EIDNARA_PI_SUBAGENT_ENV } from "./subagent-runner";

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
    session: { hasUI?: boolean; mode?: string } = {},
): Promise<Array<[string, string]>> {
    const notify = mock((_text: string, _level: string) => undefined);
    const ctx = {
        ...fakeContext("ses-home-notice", cwd),
        hasUI: session.hasUI ?? true,
        mode: session.mode ?? "tui",
        ui: { notify, setStatus: () => undefined },
        modelRegistry: { find: () => undefined },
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
    resetPiKernelClientsForTest();
    for (const root of tempRoots.splice(0)) rmSync(root, { recursive: true, force: true });
});

describe("Pi home-directory notice", () => {
    it("warns once per process in a home-directory session with a UI and names the setting", async () => {
        const configPath = isolateUserConfig();
        const home = tempDir("eidnara-pi-home-");
        __setProjectIdentityTestHooks({ homeDirectory: () => home });
        const handlers = await sessionStartHandlers();

        expect(homeNotices(await startSession(handlers, home))).toEqual([
            [
                "Eidnara has no project for this session: it started in your home directory, or in a " +
                    "directory whose nearest Git repository is your home directory, and such a session has a " +
                    "project only when your user config allows it. Pi captures no memory from its turns and " +
                    "the eidnara_memory and eidnara_note tools refuse to run. To turn them on here, set " +
                    `"allow_home_project": true in ${configPath}, then run /reload.`,
                "warning",
            ],
        ]);
        expect(homeNotices(await startSession(handlers, home))).toEqual([]);
        expect(homeNotices(await startSession(await sessionStartHandlers(), home))).toEqual([]);
    });

    it("warns a session whose nearest Git repository is the home directory", async () => {
        isolateUserConfig();
        const home = tempDir("eidnara-pi-home-");
        mkdirSync(join(home, ".git"));
        const nested = join(home, "work", "inner");
        mkdirSync(nested, { recursive: true });
        __setProjectIdentityTestHooks({ homeDirectory: () => home });
        const handlers = await sessionStartHandlers();

        expect(homeNotices(await startSession(handlers, nested))).toHaveLength(1);
    });

    it("tells an RPC session to restart Pi", async () => {
        isolateUserConfig();
        const home = tempDir("eidnara-pi-home-");
        __setProjectIdentityTestHooks({ homeDirectory: () => home });

        const [notice] = homeNotices(
            await startSession(await sessionStartHandlers(), home, { mode: "rpc" }),
        );
        expect(notice?.[0]).toEndWith(", then restart Pi.");
    });

    it("shows nothing without a UI and keeps the warning for the next session with one", async () => {
        isolateUserConfig();
        const home = tempDir("eidnara-pi-home-");
        __setProjectIdentityTestHooks({ homeDirectory: () => home });
        const handlers = await sessionStartHandlers();

        expect(homeNotices(await startSession(handlers, home, { hasUI: false }))).toEqual([]);
        expect(homeNotices(await startSession(handlers, home))).toHaveLength(1);
    });

    it.each([
        ["outside the home directory", {}, false],
        ["with allow_home_project on", { allow_home_project: true }, true],
        ["with memory off", { memory: { enabled: false } }, true],
    ] as const)("shows nothing %s", async (_case, userConfig, inHome) => {
        isolateUserConfig(userConfig);
        const home = tempDir("eidnara-pi-home-");
        const elsewhere = tempDir("eidnara-pi-project-");
        __setProjectIdentityTestHooks({ homeDirectory: () => home });

        const notices = await startSession(await sessionStartHandlers(), inHome ? home : elsewhere);
        expect(homeNotices(notices)).toEqual([]);
    });

    it("shows nothing when the lookup throws, and session start continues", async () => {
        isolateUserConfig();
        const home = tempDir("eidnara-pi-home-");
        const handlers = await sessionStartHandlers();
        __setProjectIdentityTestHooks({
            homeDirectory: () => {
                throw new Error("home lookup failed");
            },
        });
        const logSpy = spyOn(loggerModule, "log").mockImplementation(() => undefined);
        try {
            expect(homeNotices(await startSession(handlers, home))).toEqual([]);
            expect(
                logSpy.mock.calls.some(([message]) =>
                    String(message).includes("home directory notice not shown"),
                ),
            ).toBe(true);
        } finally {
            logSpy.mockRestore();
        }

        __setProjectIdentityTestHooks({ homeDirectory: () => home });
        expect(homeNotices(await startSession(handlers, home))).toHaveLength(1);
    });
});
