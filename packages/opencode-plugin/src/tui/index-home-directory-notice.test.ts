import { afterEach, beforeEach, describe, expect, jest, mock, spyOn, test } from "bun:test";
import { mkdirSync, mkdtempSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import {
    __resetProjectIdentityForTests,
    __setProjectIdentityTestHooks,
} from "../features/context/project-identity";
import { __resetHomeDirectoryNoticeForTests } from "../shared/home-directory-notice";
import * as notificationSocket from "./data/notification-socket";
import * as sessionRpc from "./data/session-rpc";
import plugin from "./index.tsx";

const HOST_ENV = [
    "XDG_CONFIG_HOME",
    "OPENCODE_CONFIG",
    "OPENCODE_CONFIG_CONTENT",
    "OPENCODE_DISABLE_PROJECT_CONFIG",
    "OPENCODE_DISABLE_AUTOCOMPACT",
    "OPENCODE_DISABLE_PRUNE",
] as const;

type SlotPlugin = { slots: Record<string, (...args: unknown[]) => unknown> };
type Layer = { commands: Array<{ name: string }> };
type Route = { name: string; params?: Record<string, unknown> };
type FakeOptions = {
    route?: Route;
    sessions?: Map<string, { directory: string }>;
    nativeAuto?: boolean;
};

/** `fakeApi` models the host API for both admitted and refused TUI entry paths. */
function fakeApi(directory: string, options: FakeOptions) {
    const toast = mock((_input: unknown) => {});
    const slotRegister = mock((_slot: SlotPlugin) => {});
    const registerLayer = mock((_layer: Layer) => {});
    const disposers: Array<() => void> = [];
    const lifetime = new AbortController();
    const sessions = options.sessions ?? new Map<string, { directory: string }>();
    const api = {
        state: { path: { directory }, session: { get: (id: string) => sessions.get(id) } },
        route: { current: options.route ?? { name: "home" } },
        client: {
            config: {
                get: async () => ({
                    data: { compaction: { auto: options.nativeAuto ?? true, prune: false } },
                }),
            },
        },
        ui: { toast },
        slots: { register: slotRegister },
        keymap: { registerLayer },
        lifecycle: {
            signal: lifetime.signal,
            onDispose: (dispose: () => void) => disposers.push(dispose),
        },
    };
    return {
        api,
        sessions,
        slotNames: () => slotRegister.mock.calls.map(([slot]) => Object.keys(slot.slots)),
        paletteNames: () =>
            registerLayer.mock.calls.map(([layer]) =>
                layer.commands.map((command) => command.name),
            ),
        toasts: () => toast.mock.calls.map(([input]) => input),
        async mountApp() {
            for (const [slot] of slotRegister.mock.calls) slot.slots.app?.({}, {});
            await Promise.resolve();
            await Promise.resolve();
        },
        dispose: () => {
            lifetime.abort();
            for (const dispose of disposers.splice(0)) dispose();
        },
    };
}

describe("TUI entry in a directory that resolves to the home directory", () => {
    let home: string;
    let elsewhere: string;
    let configHome: string;
    let socketStart: ReturnType<typeof spyOn>;
    let socketStop: ReturnType<typeof spyOn>;
    let liveEndpoint: ReturnType<typeof spyOn>;
    const started: Array<ReturnType<typeof fakeApi>> = [];
    const savedEnv: Record<string, string | undefined> = {};

    beforeEach(() => {
        home = mkdtempSync(join(tmpdir(), "eidnara-tui-home-"));
        elsewhere = mkdtempSync(join(tmpdir(), "eidnara-tui-elsewhere-"));
        configHome = mkdtempSync(join(tmpdir(), "eidnara-tui-home-config-"));
        for (const key of HOST_ENV) savedEnv[key] = process.env[key];
        for (const key of HOST_ENV) delete process.env[key];
        process.env.XDG_CONFIG_HOME = configHome;
        __setProjectIdentityTestHooks({ homeDirectory: () => home });
        __resetHomeDirectoryNoticeForTests();
        socketStart = spyOn(notificationSocket, "startNotificationSocket").mockImplementation(
            () => {},
        );
        socketStop = spyOn(notificationSocket, "stopNotificationSocket").mockImplementation(
            () => {},
        );
        liveEndpoint = spyOn(sessionRpc, "hasLiveEndpoint").mockImplementation(async () => false);
    });

    afterEach(() => {
        for (const fake of started.splice(0)) fake.dispose();
        jest.useRealTimers();
        socketStart.mockRestore();
        socketStop.mockRestore();
        liveEndpoint.mockRestore();
        __resetProjectIdentityForTests();
        __resetHomeDirectoryNoticeForTests();
        for (const [key, value] of Object.entries(savedEnv)) {
            if (value === undefined) delete process.env[key];
            else process.env[key] = value;
        }
        for (const dir of [home, elsewhere, configHome]) {
            rmSync(dir, { recursive: true, force: true });
        }
    });

    function writeUserConfig(value: unknown): void {
        mkdirSync(join(configHome, "eidnara"), { recursive: true });
        writeFileSync(join(configHome, "eidnara", "eidnara.jsonc"), JSON.stringify(value));
    }

    function writeHomeCheckout(): void {
        mkdirSync(join(home, ".git"));
        writeFileSync(join(home, ".git", "HEAD"), "ref: refs/heads/main\n");
    }

    /** Entry activation precedes the host's `app` slot mount. */
    async function activate(directory: string, options: FakeOptions = {}) {
        const fake = fakeApi(directory, options);
        started.push(fake);
        await plugin.tui(fake.api as never, undefined, undefined as never);
        return fake;
    }

    async function startTui(directory: string, options: FakeOptions = {}) {
        const fake = await activate(directory, options);
        await fake.mountApp();
        return fake.toasts();
    }

    function notice() {
        return {
            message:
                "While allow_home_project is off in the user config this TUI reads, an OpenCode server " +
                "reading the same config turns Eidnara off here, with no context management and no " +
                "project memory: this session started in your home directory, or in a directory whose " +
                "nearest Git repository is your home directory. To turn Eidnara on here, set " +
                `"allow_home_project": true in ${join(configHome, "eidnara", "eidnara.jsonc")} ` +
                "(project config cannot set it), then restart OpenCode so its server reads that file.",
            variant: "warning",
            duration: 15_000,
        };
    }

    test("shows one warning toast per process that names allow_home_project and the user config", async () => {
        expect(await startTui(home)).toEqual([notice()]);
        expect(await startTui(home)).toEqual([]);
    });

    test("shows the toast in a child directory whose nearest Git repository is the home directory", async () => {
        mkdirSync(join(home, ".git"));
        const child = join(home, "scratch");
        mkdirSync(child);

        expect(await startTui(child)).toEqual([notice()]);
    });

    test("an empty .git directory in a child of a home checkout keeps the child in the home directory", async () => {
        writeHomeCheckout();
        const child = join(home, "scratch");
        mkdirSync(join(child, ".git"), { recursive: true });

        expect(await startTui(child)).toEqual([notice()]);
        expect(socketStart).not.toHaveBeenCalled();
    });

    test.each([
        [
            "a .git directory with HEAD",
            (marker: string) => {
                mkdirSync(marker);
                writeFileSync(join(marker, "HEAD"), "ref: refs/heads/main\n");
            },
        ],
        [
            "a .git file that names its gitdir",
            (marker: string) => writeFileSync(marker, "gitdir: ../.git/worktrees/nested\n"),
        ],
    ])("a child of a home checkout with %s is its own project", async (_, writeMarker) => {
        writeHomeCheckout();
        const child = join(home, "nested");
        mkdirSync(child);
        writeMarker(join(child, ".git"));

        expect(await startTui(child)).toEqual([]);
        expect(socketStart).toHaveBeenCalledTimes(1);
    });

    test("names context management when memory is off and Eidnara owns compaction", async () => {
        writeUserConfig({
            memory: { enabled: false },
            history_summarizer: { model: "anthropic/claude-haiku-4-5" },
        });

        expect(await startTui(home, { nativeAuto: false })).toEqual([notice()]);
    });

    test.each([
        ["outside the home directory", {}, false],
        ["with allow_home_project set", { allow_home_project: true }, true],
    ])("shows no toast %s and starts the socket", async (_, userConfig, inHome) => {
        writeUserConfig(userConfig);

        expect(await startTui(inHome ? home : elsewhere)).toEqual([]);
        expect(socketStart).toHaveBeenCalledTimes(1);
    });

    test.each([
        ["memory on", {}],
        ["memory off", { memory: { enabled: false } }],
    ])("a refused home directory with %s starts no RPC client, sidebar, status entry, or socket", async (_, userConfig) => {
        writeUserConfig(userConfig);
        const generation = sessionRpc.getRpcGeneration();

        const fake = await activate(home);
        await fake.mountApp();

        expect(liveEndpoint.mock.calls).toEqual([[home]]);
        expect(sessionRpc.getRpcGeneration()).toBe(generation);
        expect(socketStart).not.toHaveBeenCalled();
        expect(fake.slotNames()).toEqual([["app"]]);
        expect(fake.paletteNames()).toEqual([["ctx-tui-probe"]]);
        expect(fake.toasts()).toEqual([notice()]);
    });

    test("a home directory whose server endpoint answers keeps RPC and shows no home toast", async () => {
        liveEndpoint.mockImplementation(async () => true);
        const generation = sessionRpc.getRpcGeneration();

        const fake = await activate(home);
        await fake.mountApp();

        expect(sessionRpc.getRpcGeneration()).toBe(generation + 1);
        expect(socketStart).toHaveBeenCalledTimes(1);
        expect(fake.slotNames()).toEqual([["app"], ["sidebar_content"]]);
        expect(fake.paletteNames()).toEqual([["eidnara.status", "ctx-tui-probe"]]);
        expect(fake.toasts()).toEqual([]);
    });

    test("a session resumed from the home directory gets the toast in a TUI launched elsewhere", async () => {
        const sessions = new Map([["ses-home", { directory: home }]]);
        const route = { name: "session", params: { sessionID: "ses-home" } };

        expect(await startTui(elsewhere, { route, sessions })).toEqual([notice()]);
    });

    test("a session resumed from another directory gets no toast in a TUI launched at home", async () => {
        const sessions = new Map([["ses-elsewhere", { directory: elsewhere }]]);
        const route = { name: "session", params: { sessionID: "ses-elsewhere" } };

        expect(await startTui(home, { route, sessions })).toEqual([]);
    });

    test("waits for the session record, then checks its directory", async () => {
        jest.useFakeTimers();
        const route = { name: "session", params: { sessionID: "ses-late" } };
        const fake = await activate(elsewhere, { route });
        await fake.mountApp();
        expect(fake.toasts()).toEqual([]);

        fake.sessions.set("ses-late", { directory: home });
        jest.advanceTimersByTime(1_000);

        expect(fake.toasts()).toEqual([notice()]);
    });

    test("claims nothing before the app slot mounts, and a remount shows no second toast", async () => {
        jest.useFakeTimers();
        const fake = await activate(home);
        jest.advanceTimersByTime(20_000);
        expect(fake.toasts()).toEqual([]);

        await fake.mountApp();
        await fake.mountApp();
        jest.advanceTimersByTime(5_000);

        expect(fake.toasts()).toEqual([notice()]);
    });

    test("a start outside the home directory leaves the toast for a later home start", async () => {
        expect(await startTui(elsewhere)).toEqual([]);
        expect(await startTui(home)).toEqual([notice()]);
    });

    test("a start with allow_home_project set leaves the toast for a later start without it", async () => {
        writeUserConfig({ allow_home_project: true });
        expect(await startTui(home)).toEqual([]);

        writeUserConfig({});
        expect(await startTui(home)).toEqual([notice()]);
    });
});
