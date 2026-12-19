import { afterEach, beforeEach, describe, expect, mock, spyOn, test } from "bun:test";
import { mkdirSync, mkdtempSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import * as notificationSocket from "./data/notification-socket";
import plugin from "./index.tsx";

const RAW_DISPLAY_UNSAFE =
    /[\p{Cc}\p{Cf}\p{Cs}\p{Zl}\p{Zp}\p{Default_Ignorable_Code_Point}]|(?! )\p{Zs}/u;

const HOST_ENV = [
    "XDG_CONFIG_HOME",
    "OPENCODE_CONFIG",
    "OPENCODE_CONFIG_CONTENT",
    "OPENCODE_DISABLE_PROJECT_CONFIG",
    "OPENCODE_DISABLE_AUTOCOMPACT",
    "OPENCODE_DISABLE_PRUNE",
] as const;

type ToastInput = { message: string; variant: string; duration: number };

function fakeApi(directory: string) {
    const toast = mock((_input: ToastInput) => {});
    const dialogReplace = mock((_render: () => unknown) => {});
    const sessionCalls: string[] = [];
    const disposers: Array<() => void> = [];
    const session = new Proxy(
        {},
        {
            get(_target, property) {
                sessionCalls.push(String(property));
                return async () => ({ data: [] });
            },
        },
    );
    const api = {
        state: { path: { directory } },
        client: {
            session,
            config: {
                get: async () => ({ data: { compaction: { auto: false, prune: false } } }),
            },
        },
        ui: { toast, dialog: { replace: dialogReplace } },
        slots: { register: mock((_slot: unknown) => {}) },
        keymap: { registerLayer: mock((_layer: unknown) => {}) },
        lifecycle: { onDispose: (dispose: () => void) => disposers.push(dispose) },
    };
    return {
        api,
        toast,
        dialogReplace,
        sessionCalls,
        dispose: () => {
            for (const dispose of disposers.splice(0)) dispose();
        },
    };
}

describe("TUI entry config warnings", () => {
    let directory: string;
    let configHome: string;
    let socketStart: ReturnType<typeof spyOn>;
    let socketStop: ReturnType<typeof spyOn>;
    const savedEnv: Record<string, string | undefined> = {};

    beforeEach(() => {
        directory = mkdtempSync(join(tmpdir(), "eidnara-tui-warning-project-"));
        configHome = mkdtempSync(join(tmpdir(), "eidnara-tui-warning-config-"));
        for (const key of HOST_ENV) savedEnv[key] = process.env[key];
        for (const key of HOST_ENV) delete process.env[key];
        process.env.XDG_CONFIG_HOME = configHome;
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
        for (const [key, value] of Object.entries(savedEnv)) {
            if (value === undefined) delete process.env[key];
            else process.env[key] = value;
        }
        for (const dir of [directory, configHome]) rmSync(dir, { recursive: true, force: true });
    });

    function writeConfig(dir: string, text: string): string {
        mkdirSync(dir, { recursive: true });
        const configPath = join(dir, "eidnara.jsonc");
        writeFileSync(configPath, text);
        return configPath;
    }

    async function startEntry() {
        const fake = fakeApi(directory);
        await plugin.tui(fake.api as never, undefined, undefined as never);
        fake.dispose();
        return fake;
    }

    test("an invalid known value shows one warning toast with the warning and writes no session", async () => {
        writeConfig(join(directory, ".eidnara"), JSON.stringify({ toast_duration_ms: "slow" }));

        const fake = await startEntry();

        expect(fake.toast.mock.calls).toEqual([
            [
                {
                    message: [
                        "Eidnara config warning:",
                        '- [project config] "toast_duration_ms": invalid value (string, 4 chars), using default 5000.',
                        "Fix the config file each warning names, then restart OpenCode.",
                    ].join("\n"),
                    variant: "warning",
                    duration: 5000,
                },
            ],
        ]);
        expect(fake.sessionCalls).toEqual([]);
        expect(socketStart).toHaveBeenCalledTimes(1);
    });

    test("a clean config shows no toast", async () => {
        writeConfig(join(directory, ".eidnara"), JSON.stringify({ toast_duration_ms: 4000 }));

        const fake = await startEntry();

        expect(fake.toast).not.toHaveBeenCalled();
        expect(fake.sessionCalls).toEqual([]);
        expect(socketStart).toHaveBeenCalledTimes(1);
    });

    test("a warning that carries control and bidi code points shows them escaped", async () => {
        const name = "EIDNARA_TUI_WARNING_UNSET_\u001b[2J\u202e";
        const configPath = writeConfig(
            join(configHome, "eidnara"),
            `{"cache_ttl": "{env:${name}}"}`,
        );

        const fake = await startEntry();

        const escapedName = "EIDNARA_TUI_WARNING_UNSET_\\u001b[2J\\u202e";
        expect(fake.toast).toHaveBeenCalledTimes(1);
        const message = fake.toast.mock.calls[0]?.[0].message ?? "";
        expect(message.split("\n")).toContain(
            `- [user config] ${configPath}: Environment variable ${escapedName} is not set (referenced via {env:${escapedName}}); using empty string`,
        );
        expect(message.replaceAll("\n", "")).not.toMatch(RAW_DISPLAY_UNSAFE);
    });
});
