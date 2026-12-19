import { afterEach, beforeEach, describe, expect, it, mock, spyOn } from "bun:test";
import { execFileSync } from "node:child_process";
import { mkdirSync, mkdtempSync, realpathSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { __setProjectIdentityTestHooks } from "@eidnara/opencode/features/context/project-identity";
import { HostModuleTransport } from "@eidnara/opencode/hooks/context/module-transport";
import { __resetHomeDirectoryNoticeForTests } from "@eidnara/opencode/shared/home-directory-notice";
import * as loggerModule from "@eidnara/opencode/shared/logger";
import { createCountingPi } from "./__tests__/test-utils";
import eidnaraPiExtension, { __test, showPendingStartNotices } from "./index";
import { resetPiKernelClientsForTest } from "./kernel-client-pi";
import { EIDNARA_PI_SUBAGENT_ENV } from "./subagent-runner";

const originalEnv = {
    EIDNARA_PI_SUBAGENT: process.env.EIDNARA_PI_SUBAGENT,
    XDG_CONFIG_HOME: process.env.XDG_CONFIG_HOME,
    XDG_DATA_HOME: process.env.XDG_DATA_HOME,
};
const tempRoots: string[] = [];

type Handler = (event: unknown, ctx: unknown) => unknown;

function tempDir(prefix: string): string {
    const dir = realpathSync.native(mkdtempSync(join(tmpdir(), prefix)));
    tempRoots.push(dir);
    return dir;
}

function userConfigDir(): string {
    return join(process.env.XDG_CONFIG_HOME ?? "", "eidnara");
}

function userConfigPath(): string {
    return join(userConfigDir(), "eidnara.jsonc");
}

function isolateXdgEnv(): void {
    const root = tempDir("eidnara-pi-home-notice-");
    process.env.XDG_CONFIG_HOME = join(root, "config");
    process.env.XDG_DATA_HOME = join(root, "data");
    delete process.env[EIDNARA_PI_SUBAGENT_ENV];
    mkdirSync(userConfigDir(), { recursive: true });
}

/** `registeredHandlers` expects the caller to write the user config before the factory runs. */
async function registeredHandlers(): Promise<Map<string, Handler[]>> {
    __test.clearPiEidnaraActive();
    const registrations = createCountingPi();
    await eidnaraPiExtension(registrations.pi);
    if (!registrations.allHandlers.get("session_start")?.length) {
        throw new Error("session_start not registered");
    }
    return registrations.allHandlers as unknown as Map<string, Handler[]>;
}

async function sessionStartHandlers(userConfig: unknown = {}): Promise<Map<string, Handler[]>> {
    isolateXdgEnv();
    writeFileSync(userConfigPath(), JSON.stringify(userConfig));
    return registeredHandlers();
}

function branchReader(sessionId: string, branch: Array<{ id: string }>) {
    return {
        getSessionId: () => sessionId,
        getLeafId: () => branch.at(-1)?.id ?? null,
        getEntry: (id: string) => {
            const index = branch.findIndex((entry) => entry.id === id);
            if (index < 0) return undefined;
            return { ...branch[index], parentId: index > 0 ? branch[index - 1]?.id : null };
        },
    };
}

async function startSession(
    handlers: Map<string, Handler[]>,
    ctx: { cwd: string; hasUI: boolean; mode?: string },
): Promise<Array<[string, string]>> {
    const notify = mock((_text: string, _level: string) => undefined);
    const full = {
        ...ctx,
        ui: { notify, setStatus: () => undefined },
        sessionManager: { getSessionId: () => undefined, getLeafId: () => undefined },
    };
    for (const handler of handlers.get("session_start") ?? []) {
        await handler({ reason: "startup" }, full);
    }
    return notify.mock.calls.map(([text, level]) => [text, level]);
}

/** `captureCalls` records the route root of each `memory.capture` call that one user statement triggers at `agent_end`. */
async function captureCalls(handlers: Map<string, Handler[]>, cwd: string, sessionId: string) {
    const calls: Array<[string, string]> = [];
    const call = spyOn(HostModuleTransport.prototype, "call").mockImplementation(async (input) => {
        calls.push([input.method, input.projectRoot]);
        return { state: input.method === "memory.capture" ? "accepted" : "ready" };
    });
    try {
        const ctx = {
            cwd,
            model: { provider: "openai", id: "test" },
            hasUI: true,
            ui: { setStatus: () => undefined, notify: () => undefined },
            sessionManager: branchReader(sessionId, [
                {
                    type: "message",
                    id: `${sessionId}-1`,
                    timestamp: new Date().toISOString(),
                    message: { role: "user", content: "Production uses port 4567." },
                } as { id: string },
            ]),
        };
        for (const handler of handlers.get("agent_end") ?? []) await handler({}, ctx);
        await __test.settleMemoryCapture();
    } finally {
        call.mockRestore();
    }
    return calls.filter(([method]) => method === "memory.capture");
}

const REASON =
    "this session started in your home directory, or in a directory whose nearest Git repository is your home " +
    "directory.";

function expectedNotice(reread: string, path = userConfigPath()): string {
    return (
        `Eidnara saves no project memory here: ${REASON} To save project memory here, set ` +
        `"allow_home_project": true in ${path} (project config cannot set it), then ${reread}.`
    );
}

const RELOAD = "run /reload";

function gitInit(directory: string): void {
    execFileSync("git", ["init", "-q", directory], { stdio: "ignore" });
}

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
    resetPiKernelClientsForTest();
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

    it("tells a UI without a mode, as OMP has, to restart the coding agent", async () => {
        mkdirSync(join(home, ".git"));
        const child = join(home, "scratch");
        mkdirSync(child);
        const handlers = await sessionStartHandlers();

        expect(await startSession(handlers, { cwd: child, hasUI: true })).toEqual([
            [expectedNotice("restart your coding agent"), "warning"],
        ]);
    });

    it("names a restart in RPC mode", async () => {
        const handlers = await sessionStartHandlers();

        expect(await startSession(handlers, { cwd: home, hasUI: true, mode: "rpc" })).toEqual([
            [expectedNotice("restart Pi"), "warning"],
        ]);
    });

    it("says that compaction passes can still store and deliver memory when Eidnara folds", async () => {
        const handlers = await sessionStartHandlers({
            history_summarizer: { model: "anthropic/claude-haiku-4-5" },
        });

        expect(await startSession(handlers, { cwd: home, hasUI: true, mode: "tui" })).toEqual([
            [
                `Eidnara's memory capture and memory tools are off here: ${REASON} Eidnara still manages ` +
                    "this session's compaction, and the daemon applies its own memory settings to those " +
                    "compaction passes, so they can still store and deliver project memory. To save project " +
                    `memory here, set "allow_home_project": true in ${userConfigPath()} (project config ` +
                    `cannot set it), then ${RELOAD}.`,
                "warning",
            ],
        ]);
    });

    it("reads eidnara.jsonc before eidnara.json and names the file it read", async () => {
        isolateXdgEnv();
        writeFileSync(join(userConfigDir(), "eidnara.jsonc"), "{}");
        writeFileSync(
            join(userConfigDir(), "eidnara.json"),
            JSON.stringify({ allow_home_project: true }),
        );
        const handlers = await registeredHandlers();

        expect(await startSession(handlers, { cwd: home, hasUI: true, mode: "tui" })).toEqual([
            [expectedNotice(RELOAD), "warning"],
        ]);
    });

    it("names eidnara.json when it is the only user config file", async () => {
        isolateXdgEnv();
        const jsonPath = join(userConfigDir(), "eidnara.json");
        writeFileSync(jsonPath, "{}");
        const handlers = await registeredHandlers();

        expect(await startSession(handlers, { cwd: home, hasUI: true, mode: "tui" })).toEqual([
            [expectedNotice(RELOAD, jsonPath), "warning"],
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

    it("keeps the notice for a later home start when the first UI start is outside the home directory", async () => {
        const handlers = await sessionStartHandlers();
        const elsewhere = tempDir("eidnara-pi-elsewhere-");

        expect(await startSession(handlers, { cwd: elsewhere, hasUI: true, mode: "tui" })).toEqual(
            [],
        );
        expect(await startSession(handlers, { cwd: home, hasUI: true, mode: "tui" })).toEqual([
            [expectedNotice(RELOAD), "warning"],
        ]);
    });

    it("keeps the notice after a start whose project config fails to load", async () => {
        const handlers = await sessionStartHandlers();
        const broken = tempDir("eidnara-pi-broken-");
        mkdirSync(join(broken, ".eidnara"));
        writeFileSync(join(broken, ".eidnara", "eidnara.jsonc"), JSON.stringify({ not_a_key: 1 }));
        const logSpy = spyOn(loggerModule, "log").mockImplementation(() => undefined);
        try {
            expect(await startSession(handlers, { cwd: broken, hasUI: true, mode: "tui" })).toEqual(
                [],
            );
            expect(
                logSpy.mock.calls.some(([message]) =>
                    String(message).includes("home directory notice not shown"),
                ),
            ).toBe(true);
        } finally {
            logSpy.mockRestore();
        }
        expect(await startSession(handlers, { cwd: home, hasUI: true, mode: "tui" })).toEqual([
            [expectedNotice(RELOAD), "warning"],
        ]);
    });

    it.each([
        ["with allow_home_project set", { allow_home_project: true }],
        ["with memory turned off", { memory: { enabled: false } }],
    ])("shows no notice %s and keeps it for a later factory without it", async (_, userConfig) => {
        const handlers = await sessionStartHandlers(userConfig);
        expect(await startSession(handlers, { cwd: home, hasUI: true, mode: "tui" })).toEqual([]);

        const later = await sessionStartHandlers();
        expect(await startSession(later, { cwd: home, hasUI: true, mode: "tui" })).toEqual([
            [expectedNotice(RELOAD), "warning"],
        ]);
    });
});

describe("Pi memory capture for a directory that resolves to the home directory", () => {
    it("a home directory inside an enclosing checkout warns and captures nothing; a sibling captures under the checkout", async () => {
        const outer = tempDir("eidnara-pi-outer-");
        gitInit(outer);
        const nestedHome = join(outer, "home");
        const sibling = join(outer, "sibling");
        mkdirSync(nestedHome);
        mkdirSync(sibling);
        __setProjectIdentityTestHooks({ homeDirectory: () => nestedHome });
        const handlers = await sessionStartHandlers();

        expect(await captureCalls(handlers, sibling, "ses-sibling")).toEqual([
            ["memory.capture", outer],
        ]);
        expect(await startSession(handlers, { cwd: nestedHome, hasUI: true, mode: "tui" })).toEqual(
            [[expectedNotice(RELOAD), "warning"]],
        );
        expect(await captureCalls(handlers, nestedHome, "ses-home")).toEqual([]);
    });

    it("an empty .git directory below a home checkout warns and captures nothing; a nested checkout captures", async () => {
        gitInit(home);
        const child = join(home, "scratch");
        mkdirSync(join(child, ".git"), { recursive: true });
        const nested = join(home, "nested");
        mkdirSync(nested);
        gitInit(nested);
        const handlers = await sessionStartHandlers();

        expect(await startSession(handlers, { cwd: nested, hasUI: true, mode: "tui" })).toEqual([]);
        expect(await captureCalls(handlers, nested, "ses-nested")).toEqual([
            ["memory.capture", nested],
        ]);
        expect(await startSession(handlers, { cwd: child, hasUI: true, mode: "tui" })).toEqual([
            [expectedNotice(RELOAD), "warning"],
        ]);
        expect(await captureCalls(handlers, child, "ses-child")).toEqual([]);
    });
});
