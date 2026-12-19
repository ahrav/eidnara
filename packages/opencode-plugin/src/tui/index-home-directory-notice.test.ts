import { afterEach, beforeEach, describe, expect, mock, spyOn, test } from "bun:test";
import { mkdirSync, mkdtempSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import {
    __resetProjectIdentityForTests,
    __setProjectIdentityTestHooks,
} from "../features/context/project-identity";
import { __resetHomeDirectoryNoticeForTests } from "../shared/home-directory-notice";
import * as notificationSocket from "./data/notification-socket";
import plugin from "./index.tsx";

const HOST_ENV = [
    "XDG_CONFIG_HOME",
    "OPENCODE_CONFIG",
    "OPENCODE_CONFIG_CONTENT",
    "OPENCODE_DISABLE_PROJECT_CONFIG",
    "OPENCODE_DISABLE_AUTOCOMPACT",
    "OPENCODE_DISABLE_PRUNE",
] as const;

function fakeApi(directory: string) {
    const toast = mock((_input: unknown) => {});
    const disposers: Array<() => void> = [];
    const api = {
        state: { path: { directory } },
        client: {
            path: { get: async () => ({ data: {} }) },
            config: {
                get: async () => ({ data: { compaction: { auto: true, prune: false } } }),
            },
        },
        ui: {
            toast,
            dialog: { replace: (render: () => unknown) => render() },
            DialogAlert: () => null,
            DialogConfirm: () => null,
        },
        slots: { register: () => {} },
        keymap: { registerLayer: () => {} },
        lifecycle: { onDispose: (dispose: () => void) => disposers.push(dispose) },
    };
    return {
        api,
        toast,
        dispose: () => {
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
    });

    afterEach(() => {
        socketStart.mockRestore();
        socketStop.mockRestore();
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

    async function startTui(directory: string) {
        const fake = fakeApi(directory);
        await plugin.tui(fake.api as never, undefined, undefined as never);
        fake.dispose();
        return fake.toast.mock.calls.map(([input]) => input);
    }

    function expectedNotice(): string {
        return (
            "Eidnara saves no project memory here: this session started in your home directory, or " +
            "in a directory whose nearest Git repository is your home directory. To save memory " +
            `here, set "allow_home_project": true in ${join(configHome, "eidnara", "eidnara.jsonc")} ` +
            "(project config cannot set it), then restart OpenCode."
        );
    }

    test("shows one warning toast per process that names allow_home_project and the user config", async () => {
        expect(await startTui(home)).toEqual([
            { message: expectedNotice(), variant: "warning", duration: 15_000 },
        ]);
        expect(await startTui(home)).toEqual([]);
    });

    test("shows the toast in a child directory whose nearest Git repository is the home directory", async () => {
        mkdirSync(join(home, ".git"));
        const child = join(home, "scratch");
        mkdirSync(child);

        expect(await startTui(child)).toEqual([
            { message: expectedNotice(), variant: "warning", duration: 15_000 },
        ]);
    });

    test.each([
        ["outside the home directory", {}, false],
        ["with allow_home_project set", { allow_home_project: true }, true],
        ["with memory turned off", { memory: { enabled: false } }, true],
    ])("shows no toast %s", async (_, userConfig, inHome) => {
        writeUserConfig(userConfig);

        expect(await startTui(inHome ? home : elsewhere)).toEqual([]);
        expect(socketStart).toHaveBeenCalledTimes(1);
    });
});
