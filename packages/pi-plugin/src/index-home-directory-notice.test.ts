import { afterEach, beforeEach, describe, expect, it, mock } from "bun:test";
import { mkdirSync, mkdtempSync, realpathSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { __setProjectIdentityTestHooks } from "@eidnara/opencode/features/context/project-identity";
import { __resetHomeDirectoryNoticeForTests } from "@eidnara/opencode/shared/home-directory-notice";
import { createCountingPi } from "./__tests__/test-utils";
import eidnaraPiExtension, { __test, showPendingStartNotices } from "./index";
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

function userConfigPath(): string {
    return join(process.env.XDG_CONFIG_HOME ?? "", "eidnara", "eidnara.jsonc");
}

async function sessionStartHandlers(userConfig: unknown = {}) {
    const root = tempDir("eidnara-pi-home-notice-");
    process.env.XDG_CONFIG_HOME = join(root, "config");
    process.env.XDG_DATA_HOME = join(root, "data");
    delete process.env[EIDNARA_PI_SUBAGENT_ENV];
    mkdirSync(join(root, "config", "eidnara"), { recursive: true });
    writeFileSync(userConfigPath(), JSON.stringify(userConfig));
    __test.clearPiEidnaraActive();
    const registrations = createCountingPi();
    await eidnaraPiExtension(registrations.pi);
    const handlers = registrations.allHandlers.get("session_start") ?? [];
    if (handlers.length === 0) throw new Error("session_start not registered");
    return handlers as Array<(event: unknown, ctx: unknown) => unknown>;
}

async function startSession(
    handlers: Array<(event: unknown, ctx: unknown) => unknown>,
    ctx: { cwd: string; hasUI: boolean; mode?: string },
): Promise<Array<[string, string]>> {
    const notify = mock((_text: string, _level: string) => undefined);
    const full = {
        ...ctx,
        ui: { notify, setStatus: () => undefined },
        sessionManager: { getSessionId: () => undefined, getLeafId: () => undefined },
    };
    for (const handler of handlers) await handler({ reason: "startup" }, full);
    return notify.mock.calls.map(([text, level]) => [text, level]);
}

function expectedNotice(nextStep: string): string {
    return (
        "Eidnara saves no project memory here: this session started in your home directory, or in " +
        "a directory whose nearest Git repository is your home directory. To save memory here, set " +
        `"allow_home_project": true in ${userConfigPath()} (project config cannot set it), then ${nextStep}.`
    );
}

const RELOAD = "run /reload (/reload-plugins in OMP)";

let home: string;

beforeEach(() => {
    home = tempDir("eidnara-pi-home-");
    __setProjectIdentityTestHooks({ homeDirectory: () => home });
    __resetHomeDirectoryNoticeForTests();
    showPendingStartNotices({ hasUI: true, ui: { notify: () => undefined } } as never);
});

afterEach(() => {
    for (const [key, value] of Object.entries(originalEnv)) {
        if (value === undefined) delete process.env[key];
        else process.env[key] = value;
    }
    __setProjectIdentityTestHooks({});
    __resetHomeDirectoryNoticeForTests();
    __test.clearPiEidnaraActive();
    __test.resetLoggedPiConfigDirs();
    for (const root of tempRoots.splice(0)) rmSync(root, { recursive: true, force: true });
});

describe("Pi session start in a directory that resolves to the home directory", () => {
    it("notifies once per process with the setting and the user config path", async () => {
        const handlers = await sessionStartHandlers();

        expect(await startSession(handlers, { cwd: home, hasUI: true, mode: "tui" })).toEqual([
            [expectedNotice(RELOAD), "warning"],
        ]);
        expect(await startSession(handlers, { cwd: home, hasUI: true, mode: "tui" })).toEqual([]);
        expect(
            await startSession(await sessionStartHandlers(), { cwd: home, hasUI: true }),
        ).toEqual([]);
    });

    it("notifies in a child directory whose nearest Git repository is the home directory", async () => {
        mkdirSync(join(home, ".git"));
        const child = join(home, "scratch");
        mkdirSync(child);
        const handlers = await sessionStartHandlers();

        expect(await startSession(handlers, { cwd: child, hasUI: true, mode: "tui" })).toEqual([
            [expectedNotice(RELOAD), "warning"],
        ]);
    });

    it("names a restart in RPC mode", async () => {
        const handlers = await sessionStartHandlers();

        expect(await startSession(handlers, { cwd: home, hasUI: true, mode: "rpc" })).toEqual([
            [expectedNotice("restart Pi"), "warning"],
        ]);
    });

    it("keeps the notice for a later start with a UI when the first start has none", async () => {
        const handlers = await sessionStartHandlers();

        expect(await startSession(handlers, { cwd: home, hasUI: false, mode: "print" })).toEqual(
            [],
        );
        expect(await startSession(handlers, { cwd: home, hasUI: true, mode: "tui" })).toEqual([
            [expectedNotice(RELOAD), "warning"],
        ]);
    });

    it.each([
        ["outside the home directory", {}, false],
        ["with allow_home_project set", { allow_home_project: true }, true],
        ["with memory turned off", { memory: { enabled: false } }, true],
    ])("shows no notice %s", async (_, userConfig, inHome) => {
        const handlers = await sessionStartHandlers(userConfig);
        const cwd = inHome ? home : tempDir("eidnara-pi-elsewhere-");

        expect(await startSession(handlers, { cwd, hasUI: true, mode: "tui" })).toEqual([]);
    });
});
