import { afterEach, beforeEach, describe, expect, mock, spyOn, test } from "bun:test";
import { mkdirSync, mkdtempSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import * as notificationSocket from "./data/notification-socket";
import * as sessionRpc from "./data/session-rpc";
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

type AlertProps = { title: string; message: string };

function fakeApi(options: {
    directory: string;
    pathGet?: () => Promise<{ data?: { directory?: string } }>;
}) {
    const alerts: AlertProps[] = [];
    const dialogReplace = mock((render: () => unknown) => {
        render();
    });
    const toast = mock((_input: unknown) => {});
    const slotRegister = mock((_slot: unknown) => {});
    const registerLayer = mock((_layer: unknown) => {});
    const pathGet = mock(options.pathGet ?? (async () => ({ data: {} })));
    const disposers: Array<() => void> = [];
    const accessed: string[] = [];
    const target = {
        state: { path: { directory: options.directory } },
        client: {
            path: { get: pathGet },
            config: {
                get: async () => ({ data: { compaction: { auto: true, prune: false } } }),
            },
        },
        ui: {
            toast,
            dialog: { replace: dialogReplace },
            DialogAlert: (props: AlertProps) => {
                alerts.push({ title: props.title, message: props.message });
                return null;
            },
        },
        slots: { register: slotRegister },
        keymap: { registerLayer },
        lifecycle: { onDispose: (dispose: () => void) => disposers.push(dispose) },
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
        dialogReplace,
        toast,
        slotRegister,
        registerLayer,
        pathGet,
        accessed,
        dispose: () => {
            for (const dispose of disposers.splice(0)) dispose();
        },
    };
}

describe("TUI entry with a config file that holds an unknown key", () => {
    let directory: string;
    let configHome: string;
    let socketStart: ReturnType<typeof spyOn>;
    let socketStop: ReturnType<typeof spyOn>;
    let liveEndpoint: ReturnType<typeof spyOn>;
    const savedEnv: Record<string, string | undefined> = {};

    beforeEach(() => {
        directory = mkdtempSync(join(tmpdir(), "eidnara-tui-refusal-project-"));
        configHome = mkdtempSync(join(tmpdir(), "eidnara-tui-refusal-config-"));
        for (const key of HOST_ENV) savedEnv[key] = process.env[key];
        for (const key of HOST_ENV) delete process.env[key];
        process.env.XDG_CONFIG_HOME = configHome;
        socketStart = spyOn(notificationSocket, "startNotificationSocket").mockImplementation(
            () => {},
        );
        socketStop = spyOn(notificationSocket, "stopNotificationSocket").mockImplementation(
            () => {},
        );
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
