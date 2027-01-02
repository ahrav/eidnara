import { afterEach, beforeEach, describe, expect, mock, spyOn, test } from "bun:test";
import {
    chmodSync,
    mkdirSync,
    mkdtempSync,
    readFileSync,
    realpathSync,
    rmSync,
    writeFileSync,
} from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { testRender } from "@opentui/solid";
import * as atomicFile from "../shared/atomic-file";
import { detectConflicts } from "../shared/conflict-detector";
import { openCodeConfigDirs } from "../shared/opencode-config-dir";
import * as notificationSocket from "./data/notification-socket";
import * as sessionRpc from "./data/session-rpc";
import plugin from "./index.tsx";

const RAW_DISPLAY_UNSAFE =
    /[\p{Cc}\p{Cf}\p{Cs}\p{Zl}\p{Zp}\p{Default_Ignorable_Code_Point}]|(?! )\p{Zs}/u;

const PLUGIN_ROOT = join(import.meta.dir, "..", "..");

const HOST_ENV = [
    "XDG_CONFIG_HOME",
    "OPENCODE_CONFIG_DIR",
    "OPENCODE_CONFIG",
    "OPENCODE_CONFIG_CONTENT",
    "OPENCODE_DISABLE_PROJECT_CONFIG",
    "OPENCODE_DISABLE_AUTOCOMPACT",
    "OPENCODE_DISABLE_PRUNE",
] as const;

type AlertProps = { title: string; message: string; onConfirm?: () => void };
type PromptProps = {
    title: string;
    description?: () => unknown;
    onConfirm?: (answer: string) => void;
    onCancel?: () => void;
};
type ToastInput = { message: string; variant: string; duration: number };
type SlotPlugin = { slots: Record<string, (...args: unknown[]) => unknown> };

function fakeApi(options: {
    directory: string;
    pathGet?: () => Promise<{ data?: { directory?: string } }>;
    nativeAuto?: boolean;
    nativePrune?: boolean;
}) {
    const alerts: AlertProps[] = [];
    const questions: PromptProps[] = [];
    const dialogClear = mock(() => {});
    const dialogReplace = mock((render: () => unknown) => {
        render();
    });
    const toast = mock((_input: ToastInput) => {});
    const slotRegister = mock((_slot: SlotPlugin) => {});
    const registerLayer = mock((_layer: unknown) => {});
    const pathGet = mock(options.pathGet ?? (async () => ({ data: {} })));
    const disposers: Array<() => void> = [];
    const lifetime = new AbortController();
    const accessed: string[] = [];
    const sessionCalls: string[] = [];
    const session = new Proxy(
        {},
        {
            get(_target, property) {
                sessionCalls.push(String(property));
                return async () => ({ data: [] });
            },
        },
    );
    const target = {
        state: { path: { directory: options.directory } },
        client: {
            path: { get: pathGet },
            session,
            config: {
                get: async () => ({
                    data: {
                        compaction: {
                            auto: options.nativeAuto ?? true,
                            prune: options.nativePrune ?? false,
                        },
                    },
                }),
            },
        },
        ui: {
            toast,
            dialog: { replace: dialogReplace, clear: dialogClear },
            DialogAlert: (props: AlertProps) => {
                alerts.push({ title: props.title, message: props.message });
                return null;
            },
            DialogPrompt: (props: PromptProps) => {
                questions.push(props);
                return null;
            },
        },
        theme: { current: { textMuted: "#888888" } },
        slots: { register: slotRegister },
        keymap: { registerLayer },
        lifecycle: {
            signal: lifetime.signal,
            onDispose: (dispose: () => void) => disposers.push(dispose),
        },
    };
    const api = new Proxy(target, {
        get(object, property, receiver) {
            accessed.push(String(property));
            return Reflect.get(object, property, receiver);
        },
    });
    return {
        api,
        alerts,
        questions,
        confirms: () => questions.map(({ title }) => title),
        dialogReplace,
        dialogClear,
        toast,
        slotRegister,
        registerLayer,
        pathGet,
        accessed,
        sessionCalls,
        async mountApp() {
            for (const [plugin] of slotRegister.mock.calls) plugin.slots.app?.({}, {});
            await Promise.resolve();
        },
        dispose: () => {
            lifetime.abort();
            for (const dispose of disposers.splice(0)) dispose();
        },
    };
}

let directory: string;
let configHome: string;
let socketStart: ReturnType<typeof spyOn>;
let socketStop: ReturnType<typeof spyOn>;
let liveEndpoint: ReturnType<typeof spyOn>;
const savedEnv: Record<string, string | undefined> = {};

beforeEach(() => {
    directory = realpathSync(mkdtempSync(join(tmpdir(), "eidnara-tui-config-project-")));
    configHome = mkdtempSync(join(tmpdir(), "eidnara-tui-config-home-"));
    for (const key of HOST_ENV) savedEnv[key] = process.env[key];
    for (const key of HOST_ENV) delete process.env[key];
    process.env.XDG_CONFIG_HOME = configHome;
    process.env.OPENCODE_CONFIG_CONTENT = JSON.stringify({ plugin: [PLUGIN_ROOT] });
    // On Windows the variable does not lead to it, and no test may repair the developer's own files.
    expect(openCodeConfigDirs()).toEqual({ own: join(configHome, "opencode") });
    socketStart = spyOn(notificationSocket, "startNotificationSocket").mockImplementation(() => {});
    socketStop = spyOn(notificationSocket, "stopNotificationSocket").mockImplementation(() => {});
    liveEndpoint = spyOn(sessionRpc, "hasLiveEndpoint").mockImplementation(async () => false);
});

afterEach(() => {
    socketStart.mockRestore();
    socketStop.mockRestore();
    liveEndpoint.mockRestore();
    for (const [key, value] of Object.entries(savedEnv)) {
        if (value === undefined) delete process.env[key];
        else process.env[key] = value;
    }
    for (const dir of [directory, configHome]) rmSync(dir, { recursive: true, force: true });
});

function writeProjectConfig(dir: string, value: unknown): string {
    const configPath = join(dir, ".eidnara", "eidnara.jsonc");
    mkdirSync(join(dir, ".eidnara"), { recursive: true });
    writeFileSync(configPath, JSON.stringify(value));
    return configPath;
}

describe("TUI entry with a config file that holds an unknown key", () => {
    function fileNotice(key: string, configPath: string): string {
        return (
            `Unknown Eidnara configuration key "${key}" in ${configPath}. Remove or rename the key, ` +
            "or update Eidnara to a version that recognizes it. The next OpenCode start leaves " +
            "Eidnara off while the file holds it; restart OpenCode after fixing the file."
        );
    }

    test("shows one escaped dialog about the file and stops before RPC, the socket, slots, and commands", async () => {
        const key = "x\u001b\n\u009b\u202e\u2029\u{e0041}\u00a0\ufe0f";
        const configPath = writeProjectConfig(directory, { [key]: 1 });
        const fake = fakeApi({ directory });
        const generation = sessionRpc.getRpcGeneration();

        await plugin.tui(fake.api as never, undefined, undefined as never);

        expect(fake.alerts).toEqual([
            {
                title: "Eidnara configuration",
                message: fileNotice(
                    "x\\u001b\\n\\u009b\\u202e\\u2029\\u{e0041}\\u00a0\\ufe0f",
                    configPath,
                ),
            },
        ]);
        expect(fake.alerts[0]?.message).not.toMatch(RAW_DISPLAY_UNSAFE);
        expect(fake.dialogReplace).toHaveBeenCalledTimes(1);
        expect(fake.toast).not.toHaveBeenCalled();
        expect(liveEndpoint.mock.calls).toEqual([[directory]]);
        expect(sessionRpc.getRpcGeneration()).toBe(generation);
        expect(socketStart).not.toHaveBeenCalled();
        expect(fake.slotRegister).not.toHaveBeenCalled();
        expect(fake.registerLayer).not.toHaveBeenCalled();
        expect(fake.pathGet).not.toHaveBeenCalled();
        expect(fake.accessed).toEqual(["state", "ui", "ui"]);
    });

    test("shows the dialog for a user file whose principal no route takes, and starts nothing", async () => {
        const configPath = join(configHome, "eidnara", "eidnara.jsonc");
        mkdirSync(join(configHome, "eidnara"), { recursive: true });
        writeFileSync(configPath, '{"principal": 7}');
        const fake = fakeApi({ directory });

        await plugin.tui(fake.api as never, undefined, undefined as never);

        expect(fake.alerts).toHaveLength(1);
        expect(fake.alerts[0]?.message).toStartWith(
            `The "principal" in ${configPath} cannot be read as a name of 1 to 256 bytes`,
        );
        expect(socketStart).not.toHaveBeenCalled();
        expect(fake.slotRegister).not.toHaveBeenCalled();
    });

    test("a TUI in a subdirectory reads the file at the checkout's root, as the server does", async () => {
        const configPath = writeProjectConfig(directory, { future_feature_flag: true });
        const sub = join(directory, "sub");
        mkdirSync(join(directory, ".git"));
        writeProjectConfig(sub, {});
        const fake = fakeApi({ directory: sub });

        await plugin.tui(fake.api as never, undefined, undefined as never);

        expect(fake.alerts.map(({ message }) => message)).toEqual([
            fileNotice("future_feature_flag", configPath),
        ]);
        expect(liveEndpoint.mock.calls).toEqual([[sub]]);
    });

    test("an admitted server that answers for the directory keeps the sidebar and commands", async () => {
        const configPath = writeProjectConfig(directory, { future_feature_flag: true });
        liveEndpoint.mockImplementation(async () => true);
        const fake = fakeApi({ directory });
        const generation = sessionRpc.getRpcGeneration();

        await plugin.tui(fake.api as never, undefined, undefined as never);
        try {
            expect(fake.alerts).toEqual([
                {
                    title: "Eidnara configuration",
                    message: fileNotice("future_feature_flag", configPath),
                },
            ]);
            expect(sessionRpc.getRpcGeneration()).toBe(generation + 1);
            expect(socketStart).toHaveBeenCalledTimes(1);
            expect(fake.slotRegister).toHaveBeenCalledTimes(1);
            expect(fake.registerLayer).toHaveBeenCalledTimes(1);
        } finally {
            fake.dispose();
        }
    });

    test("an admitted config starts RPC, the socket, slots, and commands", async () => {
        const fake = fakeApi({ directory });
        const generation = sessionRpc.getRpcGeneration();

        await plugin.tui(fake.api as never, undefined, undefined as never);
        try {
            expect(fake.alerts).toEqual([]);
            expect(liveEndpoint).not.toHaveBeenCalled();
            expect(sessionRpc.getRpcGeneration()).toBe(generation + 1);
            expect(socketStart).toHaveBeenCalledTimes(1);
            expect(fake.slotRegister).toHaveBeenCalledTimes(1);
            expect(fake.registerLayer).toHaveBeenCalledTimes(1);
        } finally {
            fake.dispose();
        }
    });

    test("an empty host directory reads the config of the directory the host reports", async () => {
        const configPath = writeProjectConfig(directory, { future_feature_flag: true });
        const attachCwd = mkdtempSync(join(tmpdir(), "eidnara-tui-refusal-cwd-"));
        writeProjectConfig(attachCwd, {});
        const cwd = process.cwd();
        process.chdir(attachCwd);
        try {
            const fake = fakeApi({
                directory: "",
                pathGet: async () => {
                    await Bun.sleep(20);
                    return { data: { directory } };
                },
            });
            await plugin.tui(fake.api as never, undefined, undefined as never);

            expect(fake.pathGet).toHaveBeenCalledTimes(1);
            expect(fake.alerts).toEqual([
                {
                    title: "Eidnara configuration",
                    message: fileNotice("future_feature_flag", configPath),
                },
            ]);
            expect(liveEndpoint.mock.calls).toEqual([[directory]]);
        } finally {
            process.chdir(cwd);
            rmSync(attachCwd, { recursive: true, force: true });
        }
    });

    test("an empty host directory that stays unresolved stops before the config read and RPC", async () => {
        const attachCwd = mkdtempSync(join(tmpdir(), "eidnara-tui-refusal-cwd-"));
        writeProjectConfig(attachCwd, { future_feature_flag: true });
        const cwd = process.cwd();
        process.chdir(attachCwd);
        try {
            for (const pathGet of [
                async () => ({ data: { directory: "" } }),
                async () => {
                    throw new Error("host path unavailable");
                },
            ]) {
                const fake = fakeApi({ directory: "", pathGet });
                const generation = sessionRpc.getRpcGeneration();
                await plugin.tui(fake.api as never, undefined, undefined as never);

                expect(fake.pathGet).toHaveBeenCalledTimes(1);
                expect(fake.alerts).toEqual([]);
                expect(liveEndpoint).not.toHaveBeenCalled();
                expect(sessionRpc.getRpcGeneration()).toBe(generation);
                expect(socketStart).not.toHaveBeenCalled();
                expect(fake.slotRegister).not.toHaveBeenCalled();
            }
        } finally {
            process.chdir(cwd);
            rmSync(attachCwd, { recursive: true, force: true });
        }
    });
});

const REMEDY =
    "Run `eidnara doctor --harness opencode` from this project to find its config files and the plugin log, then fix the settings and restart OpenCode.";

function writeUserConfig(text: string): string {
    mkdirSync(join(configHome, "eidnara"), { recursive: true });
    const configPath = join(configHome, "eidnara", "eidnara.jsonc");
    writeFileSync(configPath, text);
    return configPath;
}

function unsetEnv(names: readonly string[]): void {
    for (const name of names) {
        if (!(name in savedEnv)) savedEnv[name] = process.env[name];
        delete process.env[name];
    }
}

async function startEntry(options: { nativeAuto?: boolean; nativePrune?: boolean } = {}) {
    const fake = fakeApi({ directory, ...options, nativeAuto: options.nativeAuto ?? false });
    await plugin.tui(fake.api as never, undefined, undefined as never);
    return fake;
}

function toastLines(fake: ReturnType<typeof fakeApi>): string[][] {
    return fake.toast.mock.calls.map(([input]) => input.message.split("\n"));
}

describe("TUI entry config warnings", () => {
    test("an invalid known value shows one warning toast once the app slot mounts and writes no session", async () => {
        writeProjectConfig(directory, { toast_duration_ms: "slow" });
        const fake = await startEntry();
        try {
            await Bun.sleep(20);
            expect(fake.toast).not.toHaveBeenCalled();

            await fake.mountApp();
            await fake.mountApp();

            expect(fake.toast.mock.calls).toEqual([
                [
                    {
                        message: [
                            "Eidnara config warning:",
                            REMEDY,
                            '- [project config] "toast_duration_ms": invalid value (string, 4 chars), using default 5000.',
                        ].join("\n"),
                        variant: "warning",
                        duration: 5000,
                    },
                ],
            ]);
            expect(fake.sessionCalls).toEqual([]);
            expect(socketStart).toHaveBeenCalledTimes(1);
        } finally {
            fake.dispose();
        }
    });

    test("a file left in a subdirectory of the checkout is named first, and a session with none there shows no toast", async () => {
        writeProjectConfig(directory, { toast_duration_ms: 4000 });
        mkdirSync(join(directory, ".git"));
        for (const [name, shown] of [
            ["with", 1],
            ["without", 0],
        ] as const) {
            const sub = join(directory, name);
            mkdirSync(sub);
            const left = shown ? writeProjectConfig(sub, { memory: { enabled: false } }) : "";
            const fake = fakeApi({ directory: sub });
            await plugin.tui(fake.api as never, undefined, undefined as never);
            try {
                await fake.mountApp();

                expect(fake.toast).toHaveBeenCalledTimes(shown);
                const message = fake.toast.mock.calls[0]?.[0].message ?? "";
                expect(message).toContain(
                    shown ? `- [config] ${left} is not the project's file` : "",
                );
            } finally {
                fake.dispose();
            }
        }
    });

    // The repair turns OpenCode's compaction on, which would be a conflict once the file is mended.
    test("a refused config offers no repair of OpenCode's compaction, and one without a summarizer does", async () => {
        const chain = '"history_summarizer": { "model": "openai/gpt-5.6" }';
        for (const [text, toasts, confirms] of [
            [`{ ${chain} "language": "fr" }`, 1, []],
            ['{ "language": "fr" }', 0, ["⚠️ Eidnara Warning"]],
        ] as const) {
            writeUserConfig(text);
            const fake = await startEntry();
            try {
                await fake.mountApp();
                expect(fake.confirms()).toEqual([...confirms]);
                expect(fake.toast).toHaveBeenCalledTimes(toasts);
            } finally {
                fake.dispose();
            }
        }
        writeUserConfig(`{ ${chain}, "langauge": "fr" }`);
        liveEndpoint.mockImplementation(async () => true);
        const fake = await startEntry();
        try {
            expect(fake.alerts).toHaveLength(1);
            expect(fake.confirms()).toEqual([]);
        } finally {
            fake.dispose();
        }
    });

    test("a clean config registers only the sidebar slot and shows no toast", async () => {
        writeProjectConfig(directory, { toast_duration_ms: 4000 });
        const fake = await startEntry();
        try {
            await fake.mountApp();

            expect(fake.toast).not.toHaveBeenCalled();
            expect(
                fake.slotRegister.mock.calls.map(([plugin]) => Object.keys(plugin.slots)),
            ).toEqual([["sidebar_content"]]);
            expect(fake.sessionCalls).toEqual([]);
            expect(socketStart).toHaveBeenCalledTimes(1);
        } finally {
            fake.dispose();
        }
    });

    test("a warning label without a file still gets the doctor remedy when both tiers load", async () => {
        writeUserConfig(JSON.stringify({ cache_ttl: "5m" }));
        writeProjectConfig(directory, { toast_duration_ms: "slow" });
        const fake = await startEntry();
        try {
            await fake.mountApp();

            expect(toastLines(fake)).toEqual([
                [
                    "Eidnara config warning:",
                    REMEDY,
                    '- [config] "toast_duration_ms": invalid value (string, 4 chars), using default 5000.',
                ],
            ]);
        } finally {
            fake.dispose();
        }
    });

    test("control, line, bidi, ignorable, space, and astral code points in a warning show escaped on its own line", async () => {
        const name = "EIDNARA_UNSET_\u001b\n\u009b\u202e\u2028\u2029\u{e0041}\u00a0\ufe0f_Z";
        unsetEnv([name]);
        // This key takes any text, the empty one of an unset name too, so no warning of its value comes beside.
        const configPath = writeUserConfig(`{"$schema":"{env:${name}}"}`);
        const fake = await startEntry();
        try {
            await fake.mountApp();

            const escapedName = String.raw`EIDNARA_UNSET_\u001b\u000a\u009b\u202e\u2028\u2029\u{e0041}\u00a0\ufe0f_Z`;
            expect(toastLines(fake)).toEqual([
                [
                    "Eidnara config warning:",
                    REMEDY,
                    expect.stringContaining("retention.transient_tools cannot be read"),
                    expect.stringContaining("not valid JSONC before variable substitution"),
                    `- [config] ${configPath} gives no JSON object and may turn memory off, so memory is off.`,
                    `- [user config] ${configPath}: Environment variable ${escapedName} is not set (referenced via {env:${escapedName}}); using empty string`,
                ],
            ]);
        } finally {
            fake.dispose();
        }
    });

    test("a plugin that the user file turns off shows no config warning and starts no socket", async () => {
        writeUserConfig(JSON.stringify({ enabled: false, toast_duration_ms: "slow" }));
        writeProjectConfig(directory, { allow_home_project: true });
        const fake = await startEntry();
        try {
            await fake.mountApp();

            expect(fake.toast).not.toHaveBeenCalled();
            expect(fake.slotRegister).not.toHaveBeenCalled();
            expect(socketStart).not.toHaveBeenCalled();
        } finally {
            fake.dispose();
        }
    });

    test("a project file that sets enabled to false leaves the plugin on and is told", async () => {
        writeProjectConfig(directory, { enabled: false });
        const fake = await startEntry();
        try {
            await fake.mountApp();

            expect(fake.toast).toHaveBeenCalledTimes(1);
            expect(toastLines(fake)[0]?.at(-1)).toStartWith(
                "- [project config] Ignoring enabled from project config",
            );
            expect(socketStart).toHaveBeenCalledTimes(1);
        } finally {
            fake.dispose();
        }
    });

    test("six warnings are listed as five clipped, escaped ones under the remedy and count", async () => {
        const names = ["A".repeat(600), "B\u{e0041}", "C", "D", "E", "F"].map(
            (suffix) => `EIDNARA_TUI_WARNING_UNSET_${suffix}`,
        );
        unsetEnv(names);
        writeUserConfig(
            JSON.stringify({
                cache_ttl: `5m${names.map((name) => `{env:${name}}`).join("")}`,
            }),
        );
        const fake = await startEntry();
        try {
            await fake.mountApp();

            expect(fake.toast).toHaveBeenCalledTimes(1);
            const [lines = []] = toastLines(fake);
            expect(lines.slice(0, 3)).toEqual([
                "Eidnara config warning:",
                REMEDY,
                "Showing 5 of 6 warnings.",
            ]);
            const listed = lines.slice(3);
            expect(listed).toHaveLength(5);
            expect(listed.every((line) => line.startsWith("- [user config] "))).toBe(true);
            expect(listed[0]).toEndWith("…");
            expect(listed[0]?.length).toBeLessThanOrEqual(2 + 512 + 1);
            expect(listed[0]?.length).toBeGreaterThan(2 + 500);
            expect(listed[1]).toContain(String.raw`EIDNARA_TUI_WARNING_UNSET_B\u{e0041}`);
            expect(listed.join("\n")).not.toContain(names[5]);
            expect(socketStart).toHaveBeenCalledTimes(1);
        } finally {
            fake.dispose();
        }
    });

    test("exactly five warnings show no count line", async () => {
        const names = ["A", "B", "C", "D", "E"].map(
            (suffix) => `EIDNARA_TUI_WARNING_FIVE_${suffix}`,
        );
        unsetEnv(names);
        writeUserConfig(
            JSON.stringify({ cache_ttl: `5m${names.map((name) => `{env:${name}}`).join("")}` }),
        );
        const fake = await startEntry();
        try {
            await fake.mountApp();

            const [lines = []] = toastLines(fake);
            expect(lines.slice(0, 2)).toEqual(["Eidnara config warning:", REMEDY]);
            expect(lines.slice(2)).toHaveLength(5);
            expect(lines.slice(2).every((line) => line.startsWith("- [user config] "))).toBe(true);
        } finally {
            fake.dispose();
        }
    });

    test("the warning toast lasts the loaded toast_duration_ms, or 5000 ms when it is 0", async () => {
        for (const [configured, expected] of [
            [15_000, 15_000],
            [0, 5000],
        ] as const) {
            writeUserConfig(
                JSON.stringify({ toast_duration_ms: configured, history_summarizer_timeout_ms: 5 }),
            );
            const fake = await startEntry();
            try {
                await fake.mountApp();

                expect(fake.toast.mock.calls.map(([input]) => input.duration)).toEqual([expected]);
                expect(fake.toast.mock.calls[0]?.[0].message).toContain(
                    "history_summarizer_timeout_ms",
                );
            } finally {
                fake.dispose();
            }
        }
    });

    test("a notice of the server that names its own duration stays that long, also with toast_duration_ms 0", async () => {
        let loaded = 0;
        const loadDuration = spyOn(sessionRpc, "loadToastDurationMs").mockImplementation(
            async () => loaded,
        );
        const fake = await startEntry();
        const { onNotification, onConnected } = socketStart.mock.calls[0]?.[0] as {
            onNotification: (notice: object) => Promise<boolean>;
            onConnected: () => Promise<void>;
        };
        try {
            await onConnected();
            const toast = { message: "Eidnara is off.", variant: "warning" };
            await onNotification({ id: 1, type: "toast", payload: toast });
            expect(fake.toast).not.toHaveBeenCalled();
            const payload = { ...toast, duration: 20_000 };
            expect(await onNotification({ id: 2, type: "toast", payload })).toBe(true);
            expect(fake.toast.mock.calls).toEqual([[payload]]);
        } finally {
            // The loaded duration outlives the entry.
            loaded = 5_000;
            await onConnected();
            loadDuration.mockRestore();
            fake.dispose();
        }
    });

    test("an activation after a connection loaded toast_duration_ms 0 still shows its warning with its own duration", async () => {
        const loadDuration = spyOn(sessionRpc, "loadToastDurationMs").mockImplementation(
            async () => 0,
        );
        try {
            const first = await startEntry();
            const [socketOptions] = socketStart.mock.calls[0] ?? [];
            await (socketOptions as { onConnected: () => Promise<void> }).onConnected();
            expect(loadDuration).toHaveBeenCalledTimes(1);
            first.dispose();

            writeUserConfig(
                JSON.stringify({ toast_duration_ms: 12_000, history_summarizer_timeout_ms: 5 }),
            );
            const second = await startEntry();
            try {
                await second.mountApp();
                expect(second.toast.mock.calls.map(([input]) => input.duration)).toEqual([12_000]);
            } finally {
                second.dispose();
            }
        } finally {
            loadDuration.mockRestore();
        }
    });

    test("an activation disposed before the app slot mounts shows no warning, and the next one shows it once", async () => {
        writeProjectConfig(directory, { toast_duration_ms: "slow" });
        const disposed = await startEntry();
        disposed.dispose();
        await disposed.mountApp();
        expect(disposed.toast).not.toHaveBeenCalled();

        const next = await startEntry();
        try {
            await next.mountApp();
            await next.mountApp();
            expect(next.toast).toHaveBeenCalledTimes(1);
        } finally {
            next.dispose();
        }
    });
});

describe("TUI entry's repair of a conflict", () => {
    const CHAIN = JSON.stringify({ history_summarizer: { model: "openai/gpt-5.6" } });
    const REFUSED = "Eidnara's configuration is refused, and OpenCode's compaction is as it was";
    const NOTHING_LEFT = {
        title: "Eidnara configuration",
        message: "Nothing left to repair. Restart OpenCode.",
    };
    const AUTO_ON = "OpenCode auto-compaction is enabled (compaction.auto=true)";

    /** Runs `answer` as if `ms` had gone by since the dialog's coming, a moment ago. */
    function answerBehind(ms: number, answer: () => void): void {
        const now = performance.now();
        const clock = spyOn(performance, "now").mockReturnValue(now + ms);
        try {
            answer();
        } finally {
            clock.mockRestore();
        }
    }

    /** Opens the conflict dialog on `compaction`, makes `change` while it is open, and confirms the repair. */
    async function confirmBehind(
        compaction: unknown,
        change: (file: string) => void,
        {
            user = CHAIN,
            plugin,
            nativeAuto = true,
            nativePrune = false,
        }: {
            user?: string;
            plugin?: string[];
            nativeAuto?: boolean;
            nativePrune?: boolean;
        } = {},
    ) {
        writeUserConfig(user);
        const file = join(directory, "opencode.json");
        writeFileSync(file, JSON.stringify({ compaction, plugin }));
        const fake = await startEntry({ nativeAuto, nativePrune });
        try {
            expect(fake.confirms()).toEqual([
                nativeAuto || plugin ? "⚠️ Eidnara Disabled" : "⚠️ Eidnara Warning",
            ]);
            change(file);
            const before = fake.alerts.length;
            const target = realpathSync(file);
            const publish = spyOn(atomicFile, "writeFileAtomicSync");
            try {
                answerBehind(2_000, () => fake.questions[0]?.onConfirm?.("yes"));
                await Bun.sleep(80);
                expect(fake.alerts).toHaveLength(before + 1);
                const { title, message } = fake.alerts.at(-1) as AlertProps;
                // What was written to the file, one text a write.
                const writes = publish.mock.calls.flatMap(([to, text]) =>
                    to === target ? [text] : [],
                );
                return { alert: { title, message }, text: readFileSync(file, "utf8"), writes };
            } finally {
                publish.mockRestore();
            }
        } finally {
            fake.dispose();
        }
    }

    test("the_repair_goes_into_the_projects_file_where_that_alone_names_the_plugin", async () => {
        writeUserConfig(CHAIN);
        const own = join(configHome, "opencode");
        mkdirSync(own, { recursive: true });
        const users = JSON.stringify({ compaction: { auto: true } });
        writeFileSync(join(own, "opencode.json"), users);
        const file = join(directory, "opencode.json");
        const plugin = [PLUGIN_ROOT];
        const fake = await startEntry({ nativeAuto: true });
        delete process.env.OPENCODE_CONFIG_CONTENT;
        writeFileSync(file, JSON.stringify({ plugin }));
        try {
            answerBehind(2_000, () => fake.questions[0]?.onConfirm?.("yes"));
            expect(readFileSync(join(own, "opencode.json"), "utf8")).toBe(users);
            expect(JSON.parse(readFileSync(file, "utf8"))).toEqual({
                plugin,
                compaction: { auto: false },
            });
        } finally {
            fake.dispose();
        }
    });

    test("no_dialog_turns_compaction_off_where_no_file_names_the_plugin", async () => {
        writeUserConfig(CHAIN);
        const file = join(directory, "opencode.json");
        const on = JSON.stringify({ compaction: { auto: true } });
        writeFileSync(file, on);
        const named = process.env.OPENCODE_CONFIG_CONTENT;
        delete process.env.OPENCODE_CONFIG_CONTENT;
        const without = await startEntry({ nativeAuto: true });
        expect(without.confirms()).toEqual([]);
        without.dispose();

        process.env.OPENCODE_CONFIG_CONTENT = named;
        const fake = await startEntry({ nativeAuto: true });
        delete process.env.OPENCODE_CONFIG_CONTENT;
        answerBehind(2_000, () => fake.questions[0]?.onConfirm?.("yes"));
        await Bun.sleep(80);
        expect(fake.alerts.at(-1)?.message).toContain("nothing changed");
        fake.dispose();
        expect(readFileSync(file, "utf8")).toBe(on);

        writeUserConfig("{}");
        writeFileSync(file, JSON.stringify({ compaction: { auto: false } }));
        const warned = await startEntry({ nativeAuto: false });
        expect(warned.confirms()).toEqual(["⚠️ Eidnara Warning"]);
        answerBehind(2_000, () => warned.questions[0]?.onConfirm?.("yes"));
        warned.dispose();
        expect(JSON.parse(readFileSync(file, "utf8")).compaction).toEqual({ auto: true });
    });

    // Rejects a dialog that takes Enter for a yes: it opens by itself, and the user can be typing a prompt.
    test("nothing but a typed yes edits a file, and another plugin's least of all", async () => {
        writeUserConfig(CHAIN);
        const own = join(configHome, "opencode");
        mkdirSync(own, { recursive: true });
        const hooks = join(own, "oh-my-opencode.json");
        const file = join(directory, "opencode.json");
        const plugin = ["oh-my-opencode", "@tarquinen/opencode-dcp"];
        const texts = [
            JSON.stringify({ compaction: { auto: true }, plugin }),
            JSON.stringify({ disabled_hooks: ["mine"] }),
        ] as const;
        const read = () => [file, hooks].map((path) => readFileSync(path, "utf8"));
        // The module keeps the time of its toasts, and an earlier test can have muted them.
        const loads = spyOn(sessionRpc, "loadToastDurationMs").mockImplementation(
            async () => 5_000,
        );
        (await startEntry({ nativeAuto: false })).dispose();
        const [socketOptions] = socketStart.mock.calls[0] ?? [];
        await (socketOptions as { onConnected: () => Promise<void> }).onConnected();
        loads.mockRestore();
        for (const [answer, ms, isYes] of [
            // A user who has the dialog before their eyes.
            ["", 5_000, false],
            ["y", 5_000, false],
            ["yes please", 5_000, false],
            [undefined, 5_000, false],
            ["yes", 5_000, true],
            [" Yes\n", 5_000, true],
            // One who types on: what was begun ahead of the dialog ends in it, and what is meant for the agent comes whole.
            ["the build", 300, false],
            ["yes", 1_900, false],
        ] as const) {
            writeFileSync(file, texts[0]);
            writeFileSync(hooks, texts[1]);
            const fake = await startEntry({ nativeAuto: true });
            try {
                const [question] = fake.questions;
                if (answer === undefined) question?.onCancel?.();
                else answerBehind(ms, () => question?.onConfirm?.(answer));
                await Bun.sleep(80);
                expect([answer, read()]).toEqual([
                    answer,
                    isYes ? [expect.not.stringContaining("dcp"), expect.any(String)] : [...texts],
                ]);
                expect(readFileSync(hooks, "utf8").includes("preemptive-compaction")).toBe(isYes);
                expect(fake.alerts).toHaveLength(isYes ? 1 : 0);
                expect(fake.toast.mock.calls.map(([{ message }]) => message)).toEqual(
                    isYes ? [] : ["Eidnara remains disabled. Run: eidnara doctor"],
                );
                // OpenCode leaves the dialog of a prompt open behind an answer.
                expect(fake.dialogClear).toHaveBeenCalledTimes(answer === undefined ? 0 : 1);
            } finally {
                fake.dispose();
            }
        }
    });

    test("the dialog says ahead of its findings what a yes edits and that Enter alone changes nothing", async () => {
        writeUserConfig(CHAIN);
        writeFileSync(
            join(directory, "opencode.json"),
            JSON.stringify({ compaction: { auto: true }, plugin: ["@tarquinen/opencode-dcp"] }),
        );
        const fake = await startEntry({ nativeAuto: true });
        const { renderer, renderOnce, captureCharFrame } = await testRender(
            () => fake.questions[0]?.description?.() as never,
            { width: 56, height: 14 },
        );
        try {
            await renderOnce();
            const shown = captureCharFrame().replace(/\s+/g, " ").trim();
            expect(shown).toStartWith(
                "Type yes to fix these, and any other conflict found then. That edits OpenCode's settings and those of the plugins named below. Enter alone changes nothing. ",
            );
            expect(shown).toContain("OpenCode auto-compaction is enabled");
            expect(shown).toContain("opencode-dcp plugin is installed");
        } finally {
            renderer.destroy();
            fake.dispose();
        }
    });

    // Rejects a write by the result of the dialog's opening, and a dialog behind it that tells of that result.
    test("a_repair_reads_the_files_again_at_the_confirm", async () => {
        // The changed file has one conflict more, which the opening did not see.
        const more = await confirmBehind({ auto: true }, (file) =>
            writeFileSync(file, '{ "compaction": { "auto": true, "prune": true } }'),
        );
        expect(more.text).toBe('{ "compaction": { "auto": false, "prune": false } }');
        expect(more.writes).toEqual([more.text]);
        expect(more.alert.title).toBe("✅ Configuration Fixed");

        // Eidnara's own file is read again too: with no summarizer OpenCode folds, and its setting has to stay.
        const native = await confirmBehind({ auto: true }, () => writeUserConfig("{}"));
        expect(native.text).toBe('{"compaction":{"auto":true}}');
        expect(native.writes).toEqual([]);
        expect(native.alert).toEqual(NOTHING_LEFT);

        // Whoever turned Eidnara off while the dialog was open has every setting left as it is.
        // Without that its setting would be a conflict, since Eidnara does not fold and OpenCode does not either.
        const off = await confirmBehind({ auto: true }, (file) => {
            writeUserConfig('{"enabled":false}');
            writeFileSync(file, '{"compaction":{"auto":false}}');
        });
        expect(off.text).toBe('{"compaction":{"auto":false}}');
        expect(off.writes).toEqual([]);
        expect(off.alert).toEqual(NOTHING_LEFT);

        // A file mended by hand is not written, and the dialog does not call it a failure.
        const mended = await confirmBehind({ auto: true }, (file) =>
            writeFileSync(file, '{ "compaction": { "auto": false } } // by hand'),
        );
        expect(mended.text).toBe('{ "compaction": { "auto": false } } // by hand');
        expect(mended.writes).toEqual([]);
        expect(mended.alert).toEqual(NOTHING_LEFT);
    });

    // Rejects a dialog that forgets a source which the files do not show, and one that calls a part the whole.
    test("a source that only the host sees stays unresolved behind the repair", async () => {
        const source = "is set by a host configuration layer outside the config files";
        const kept = await confirmBehind({ auto: false }, () => {});
        expect(kept.text).toBe('{"compaction":{"auto":false}}');
        expect(kept.alert.title).toBe("⚠️ Eidnara Still Disabled");
        expect(kept.alert.message).toContain(source);

        const part = await confirmBehind({ auto: false }, (file) =>
            writeFileSync(file, '{"compaction":{"auto":false,"prune":true}}'),
        );
        expect(part.text).toBe('{"compaction":{"auto":false,"prune":false}}');
        expect(part.alert.title).toBe("⚠️ Configuration Partly Fixed");
        expect(part.alert.message).toContain(source);

        const pruned = await confirmBehind({ auto: false }, () => {}, {
            plugin: ["@tarquinen/opencode-dcp"],
            nativeAuto: false,
            nativePrune: true,
        });
        expect(JSON.parse(pruned.text)).toEqual({ compaction: { auto: false }, plugin: [] });
        expect(pruned.alert.title).toBe("⚠️ Configuration Partly Fixed");
        expect(pruned.alert.message).toContain("OpenCode prune is enabled (compaction.prune=true)");

        // With no summarizer by now OpenCode folds, and what holds its setting on is no conflict any more. The server
        // plugin goes by the files alone, so the file gets the setting too.
        const native = await confirmBehind({ auto: false }, () => writeUserConfig("{}"));
        expect(native.text).toBe('{"compaction":{"auto":true}}');
        expect(native.alert.title).toBe("✅ Configuration Fixed");
        // A source that had it right holds it wrong once the other side folds, and the files alone do not show it.
        const blocked = await confirmBehind(undefined, () => writeUserConfig("{}"), {
            plugin: ["@tarquinen/opencode-dcp"],
            nativeAuto: false,
        });
        expect(JSON.parse(blocked.text)).toEqual({ plugin: [] });
        expect(blocked.alert.title).toBe("⚠️ Configuration Partly Fixed");
        expect(blocked.alert.message).toContain(source);
        // A file that comes to hold what the outside source holds is mended, and that source is told as before.
        const joined = await confirmBehind({ auto: false }, (file) =>
            writeFileSync(file, '{"compaction":{"auto":true}}'),
        );
        expect(joined.text).toBe('{"compaction":{"auto":false}}');
        expect(joined.alert.title).toBe("⚠️ Configuration Partly Fixed");
        expect(joined.alert.message).toContain(source);
        // The file's own change counts over the host's word of the start.
        const both = await confirmBehind({ auto: true }, (file) => {
            writeUserConfig("{}");
            writeFileSync(file, '{"compaction":{"auto":false}}');
        });
        expect(both.text).toBe('{"compaction":{"auto":true}}');
        expect(both.alert.title).toBe("✅ Configuration Fixed");

        // The other direction: Eidnara folds nothing, and a source outside the files holds OpenCode's setting off.
        const warned = await confirmBehind({ auto: true }, () => {}, {
            user: "{}",
            nativeAuto: false,
        });
        expect(warned.text).toBe('{"compaction":{"auto":true}}');
        expect(warned.alert.title).toBe("⚠️ Eidnara Still Warning");
        expect(warned.alert.message).toContain(source);
    });

    // Rejects a repair of OpenCode's compaction by a configuration that Eidnara refuses, whose look would turn it on.
    test("a file of Eidnara's that is refused at the confirm leaves OpenCode's compaction as it is", async () => {
        for (const refused of ['{"langauge":1}', "{ broken"]) {
            const { text, alert } = await confirmBehind({ auto: true }, (file) => {
                writeUserConfig(refused);
                writeFileSync(file, '{"compaction":{"auto":false}}');
            });
            expect(text).toBe('{"compaction":{"auto":false}}');
            expect(alert.title).toBe("⚠️ Eidnara Still Disabled");
            expect(alert.message).toContain(`so nothing changed.\n\n${REFUSED}\n`);
        }
    });

    // Rejects a confirm that gives up where the start did not: a TUI beside a live server goes on without the file.
    test("a file that was refused at the start leaves the repair of another plugin possible", async () => {
        liveEndpoint.mockImplementation(async () => true);
        const fake = await confirmBehind({ auto: true }, () => {}, {
            user: '{"langauge":1}',
            plugin: ["@tarquinen/opencode-dcp"],
        });
        expect(JSON.parse(fake.text)).toEqual({ compaction: { auto: true }, plugin: [] });
        // The compaction setting is as it was, so the dialog does not call the whole fixed.
        expect(fake.alert.title).toBe("⚠️ Configuration Partly Fixed");
        expect(fake.alert.message).toContain(`Still unresolved:\n• ${REFUSED}\n`);
    });

    test("an unchanged file is repaired as the dialog said, and one that cannot be edited keeps its findings", async () => {
        const fixed = await confirmBehind({ auto: true }, () => {});
        expect(fixed.text).toBe('{"compaction":{"auto":false}}');
        expect(fixed.alert.title).toBe("✅ Configuration Fixed");
        const both = await confirmBehind({ auto: true, prune: true }, () => {}, {
            nativePrune: true,
        });
        expect(both.text).toBe('{"compaction":{"auto":false,"prune":false}}');
        expect(both.alert.title).toBe("✅ Configuration Fixed");

        const gone = await confirmBehind({ auto: true }, (file) => writeFileSync(file, "{ broken"));
        expect(gone.text).toBe("{ broken");
        expect(gone.alert.title).toBe("⚠️ Eidnara Still Disabled");
        expect(gone.alert.message).toContain(AUTO_ON);
        // The mark of the host's word stands where that differs from the files alone.
        expect(gone.alert.message).not.toContain("(resolved config)");
        expect(gone.writes).toEqual([]);
    });

    // Rejects a repair that calls the whole fixed by the host's word alone: the server plugin starts by the files, and
    // files that say nothing of auto-compaction would turn it off.
    test("a setting that only a source outside the files has right is written for the server plugin", async () => {
        const plugin = ["@tarquinen/opencode-dcp"];
        for (const [user, change] of [
            [CHAIN, () => {}],
            ["{}", () => writeUserConfig(CHAIN)],
        ] as const) {
            const { text, alert } = await confirmBehind(undefined, change, {
                user,
                plugin,
                nativeAuto: false,
            });
            expect(JSON.parse(text)).toEqual({ plugin: [], compaction: { auto: false } });
            expect(alert.title).toBe("✅ Configuration Fixed");
            expect(detectConflicts(directory).disposition).toBe("none");
        }
    });

    // Rejects a dialog that sends the user to what is mended already, or to what the opening saw alone.
    test.skipIf(process.getuid?.() === 0)(
        "a write that fails behind another one tells the failure and what still stands",
        async () => {
            const locked = join(directory, ".opencode");
            mkdirSync(locked);
            const { text, alert } = await confirmBehind({ auto: true }, () => {
                writeFileSync(join(locked, "opencode.json"), '{"compaction":{"prune":true}}');
                chmodSync(locked, 0o500);
            }).finally(() => chmodSync(locked, 0o700));
            expect(text).toBe('{"compaction":{"auto":false}}');
            expect(alert.title).toBe("⚠️ Eidnara Still Disabled");
            expect(alert.message).toContain("Editing the configuration failed: EACCES");
            expect(alert.message).toContain("OpenCode prune is enabled (compaction.prune=true)");
            expect(alert.message).not.toContain(AUTO_ON);
        },
    );
});
