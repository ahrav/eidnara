import { afterEach, beforeEach, describe, expect, it, mock, spyOn } from "bun:test";
import { spawn } from "node:child_process";
import { mkdirSync, mkdtempSync, realpathSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { dirname, join } from "node:path";
import * as loggerModule from "@eidnara/opencode/shared/logger";
import { createCountingPi, fakeContext } from "./__tests__/test-utils";
import * as configModule from "./config";
import eidnaraPiExtension, { __test, showPendingStartNotices } from "./index";
import { EIDNARA_PI_SUBAGENT_ENV } from "./subagent-runner";

const originalEnv = {
    EIDNARA_PI_SUBAGENT: process.env.EIDNARA_PI_SUBAGENT,
    XDG_CONFIG_HOME: process.env.XDG_CONFIG_HOME,
    XDG_DATA_HOME: process.env.XDG_DATA_HOME,
};
const originalCwd = process.cwd();
const tempRoots: string[] = [];
const RELOAD = "Run /reload after fixing the file.";
const RESTART = "Restart Pi after fixing the file to retry loading it.";
const RERUN = "Run the command again after fixing the file to retry loading it.";
const RAW_DISPLAY_UNSAFE =
    /[\p{Cc}\p{Cf}\p{Cs}\p{Zl}\p{Zp}\p{Default_Ignorable_Code_Point}]|(?! )\p{Zs}/u;

function isolateXdgEnv(): string {
    const root = realpathSync.native(mkdtempSync(join(tmpdir(), "eidnara-pi-refusal-")));
    tempRoots.push(root);
    process.env.XDG_CONFIG_HOME = join(root, "config");
    process.env.XDG_DATA_HOME = join(root, "data");
    delete process.env[EIDNARA_PI_SUBAGENT_ENV];
    return root;
}

function writeConfig(path: string, value: unknown): string {
    mkdirSync(dirname(path), { recursive: true });
    writeFileSync(path, JSON.stringify(value));
    return path;
}

function userConfigPath(root: string): string {
    return join(root, "config", "eidnara", "eidnara.jsonc");
}

function refusalText(key: string, configPath: string): string {
    return (
        `Eidnara is off: Unknown Eidnara configuration key "${key}" in ${configPath}. ` +
        "Remove or rename the key, or update Eidnara to a version that recognizes it."
    );
}

function drainSharedStartNotices(): string[] {
    const drained: string[] = [];
    showPendingStartNotices({
        hasUI: true,
        ui: { notify: (text: string) => drained.push(text) },
    } as never);
    return drained;
}

function sessionStart(
    handlers: Map<string, (...args: never[]) => unknown>,
    ctx: { hasUI: boolean; mode?: string },
): Array<[string, string]> {
    const notify = mock((_text: string, _level: string) => undefined);
    const handler = handlers.get("session_start") as
        | ((event: unknown, ctx: unknown) => unknown)
        | undefined;
    if (!handler) throw new Error("session_start not registered");
    handler({}, { ...ctx, ui: { notify } });
    return notify.mock.calls.map(([text, level]) => [text, level]);
}

const UI = { hasUI: true, mode: "tui" };
const CHILD = { hasUI: false, mode: "print" };

async function refusedFactory() {
    const refused = createCountingPi();
    await eidnaraPiExtension(refused.pi);
    expect(refused.events).toEqual(["session_start"]);
    expect(refused.tools).toEqual([]);
    expect(refused.commands).toEqual([]);
    expect(__test.isPiEidnaraActiveInProcess()).toBe(false);
    return refused;
}

function spyOnStreams() {
    const consoleError = spyOn(console, "error").mockImplementation(() => {});
    const consoleLog = spyOn(console, "log").mockImplementation(() => {});
    const stdout = spyOn(process.stdout, "write").mockImplementation(() => true);
    return {
        consoleError,
        assertStdoutUntouched() {
            expect(stdout).not.toHaveBeenCalled();
            expect(consoleLog).not.toHaveBeenCalled();
        },
        restore() {
            consoleError.mockRestore();
            consoleLog.mockRestore();
            stdout.mockRestore();
        },
    };
}

beforeEach(() => {
    drainSharedStartNotices();
    __test.resetFirstFactoryRun();
});

afterEach(() => {
    drainSharedStartNotices();
    process.chdir(originalCwd);
    for (const [key, value] of Object.entries(originalEnv)) {
        if (value === undefined) delete process.env[key];
        else process.env[key] = value;
    }
    __test.clearPiEidnaraActive();
    __test.resetLoggedPiConfigDirs();
    __test.resetFirstFactoryRun();
    for (const root of tempRoots.splice(0)) rmSync(root, { recursive: true, force: true });
});

describe("Pi factory with a config file that holds an unknown key", () => {
    it("keeps its own notice while a healthy instance starts with a UI, and the factory activates after repair", async () => {
        const root = isolateXdgEnv();
        const configPath = writeConfig(userConfigPath(root), { first_typo: true });
        const logError = spyOn(loggerModule.log, "error").mockImplementation(() => {});
        let refused: Awaited<ReturnType<typeof refusedFactory>>;
        try {
            refused = await refusedFactory();
            expect(logError.mock.calls.map(([message]) => message)).toEqual([
                `[eidnara][pi] ${refusalText("first_typo", configPath)} ${RELOAD}`,
            ]);
        } finally {
            logError.mockRestore();
        }
        expect(refused.flags).toEqual([]);
        expect(refused.entryRenderers).toEqual([]);

        writeConfig(configPath, {});
        const enabled = createCountingPi();
        await eidnaraPiExtension(enabled.pi);
        expect(enabled.events).toContain("context");
        expect(enabled.tools.length).toBeGreaterThan(0);
        expect(__test.isPiEidnaraActiveInProcess()).toBe(true);

        const handlers = enabled.allHandlers.get("session_start") ?? [];
        expect(handlers.length).toBeGreaterThan(1);
        const healthyNotify = mock((_text: string, _level: string) => undefined);
        const ctx = {
            ...fakeContext("ses-healthy", root),
            mode: "tui",
            ui: { notify: healthyNotify, setStatus: () => undefined },
            modelRegistry: { find: () => undefined },
        };
        for (const handler of handlers) {
            await (handler as (event: unknown, ctx: unknown) => unknown)(
                { reason: "startup" },
                ctx,
            );
        }
        expect(
            healthyNotify.mock.calls.filter(([text]) => text.includes("Eidnara is off: Unknown")),
        ).toEqual([]);

        expect(sessionStart(refused.handlers, UI)).toEqual([
            [`${refusalText("first_typo", configPath)} ${RELOAD}`, "warning"],
        ]);
        expect(sessionStart(refused.handlers, UI)).toEqual([]);
    }, 15_000);

    // Rejects a refusal that leaves the line out, one that says it again in the next session, one that a run with no interface
    // counts as told, and a mark of the refusals' own, by which the line comes again once the other fault is gone.
    it("says beside the refusal that the list of transient tools cannot be read, once in a process", async () => {
        const configPath = writeConfig(userConfigPath(isolateXdgEnv()), {});
        writeFileSync(
            configPath,
            '{ "no_such_key": 1, "retention": { "transient_tools": ["bash"] }, "retention": {} }',
        );
        const line = `Eidnara config warning: ${configPath}: /retention stands more than once, so retention.transient_tools cannot be read and every tool's result is transient: Eidnara keeps, summarizes and captures none until you repair the file and start your harness again`;
        const off = `${refusalText("no_such_key", configPath)} ${RELOAD}`;
        __test.resetUnreadListNotice();
        try {
            const child = await refusedFactory();
            expect(sessionStart(child.handlers, CHILD)).toEqual([]);
            const refused = await refusedFactory();
            expect(sessionStart(refused.handlers, UI)).toEqual([
                [off, "warning"],
                [line, "warning"],
            ]);
            expect(sessionStart(refused.handlers, UI)).toEqual([]);
            const again = await refusedFactory();
            expect(sessionStart(again.handlers, UI)).toEqual([[off, "warning"]]);
            writeFileSync(configPath, '{ "retention": {}, "retention": {} }');
            const healthy = createCountingPi();
            await eidnaraPiExtension(healthy.pi as never);
            const notify = mock((_text: string, _level: string) => undefined);
            const ctx = { ...fakeContext("ses-once", process.cwd()), hasUI: true, mode: "tui" };
            const ui = { setStatus: () => undefined, setWidget: () => undefined, notify };
            for (const handler of healthy.allHandlers.get("session_start") ?? [])
                await (handler as (...args: unknown[]) => unknown)({}, { ...ctx, ui });
            expect(notify.mock.calls.filter(([text]) => text.includes("retention"))).toEqual([]);
        } finally {
            __test.resetUnreadListNotice();
        }
    });

    it("stays off and says so for a user file whose principal no route takes", async () => {
        const configPath = writeConfig(userConfigPath(isolateXdgEnv()), { principal: 7 });
        const refused = await refusedFactory();
        expect(sessionStart(refused.handlers, UI)).toEqual([
            [
                `Eidnara is off: The "principal" in ${configPath} cannot be read as a name of 1 to 256 bytes, or a {env:} or {file:} in it gave no value, or the file does not parse. ` +
                    "Without the name, your statements would be stored as the project's. " +
                    `Correct the file, or take the name out. ${RELOAD}`,
                "warning",
            ],
        ]);
    });

    // Rejects a notice that keeps the words of the other causes for a name file that is not UTF-8.
    it("names a name file that is not UTF-8 as the cause", async () => {
        const configPath = writeConfig(userConfigPath(isolateXdgEnv()), {
            principal: "{file:./name}",
        });
        writeFileSync(join(dirname(configPath), "name"), Buffer.from("Jos\u{e9}", "latin1"));
        const refused = await refusedFactory();
        expect(sessionStart(refused.handlers, UI)).toEqual([
            [
                `Eidnara is off: The "principal" in ${configPath} names a file that is not UTF-8, so its name cannot be read. ` +
                    "Without the name, your statements would be stored as the project's. " +
                    `Correct the file, or take the name out. ${RELOAD}`,
                "warning",
            ],
        ]);
    });

    it("reports each refused run's own notice when the later run starts its UI first", async () => {
        const root = isolateXdgEnv();
        const configPath = writeConfig(userConfigPath(root), { first_typo: true });
        const first = await refusedFactory();
        writeConfig(configPath, { second_typo: true });
        const second = await refusedFactory();

        expect(sessionStart(second.handlers, CHILD)).toEqual([]);
        expect(sessionStart(second.handlers, UI)).toEqual([
            [`${refusalText("second_typo", configPath)} ${RELOAD}`, "warning"],
        ]);
        expect(sessionStart(first.handlers, UI)).toEqual([
            [`${refusalText("first_typo", configPath)} ${RELOAD}`, "warning"],
        ]);
        expect(sessionStart(first.handlers, UI)).toEqual([]);
        expect(sessionStart(second.handlers, UI)).toEqual([]);
        expect(drainSharedStartNotices()).toEqual([]);
    });

    it("reports once per refused factory run when two runs load the same key", async () => {
        const root = isolateXdgEnv();
        writeConfig(userConfigPath(root), { future_feature_flag: true });

        const first = await refusedFactory();
        const second = await refusedFactory();

        expect(sessionStart(second.handlers, CHILD)).toEqual([]);
        const firstNotices = sessionStart(first.handlers, UI);
        expect(firstNotices).toHaveLength(1);
        expect(firstNotices[0]?.[0]).toContain('"future_feature_flag"');
        expect(sessionStart(first.handlers, UI)).toEqual([]);
        expect(sessionStart(second.handlers, UI)).toEqual(firstNotices);
        expect(drainSharedStartNotices()).toEqual([]);
    });

    it("shows daemon refusals queued before a refused UI start, and holds them through a start without a UI", async () => {
        const root = isolateXdgEnv();
        const configPath = writeConfig(userConfigPath(root), { future_feature_flag: true });
        const refused = await refusedFactory();
        const child = await refusedFactory();
        __test.raiseStartRefusal("eidnara_test_queued_refusal", null);

        expect(sessionStart(child.handlers, CHILD)).toEqual([]);
        const notices = sessionStart(refused.handlers, UI);
        expect(notices).toHaveLength(2);
        expect(notices[0]?.[0]).toContain("eidnara_test_queued_refusal");
        expect(notices[1]).toEqual([
            `${refusalText("future_feature_flag", configPath)} ${RELOAD}`,
            "warning",
        ]);
        expect(sessionStart(refused.handlers, UI)).toEqual([]);
        expect(sessionStart(child.handlers, UI)).toEqual([notices[1]]);
        expect(drainSharedStartNotices()).toEqual([]);
    });

    it("writes one stderr line for the first factory run in print and JSON modes", async () => {
        const root = isolateXdgEnv();
        const configPath = writeConfig(userConfigPath(root), { future_feature_flag: true });
        const line = `[eidnara] ${refusalText("future_feature_flag", configPath)} ${RERUN}`;
        for (const mode of ["print", "json"]) {
            const ctx = { hasUI: false, mode };
            __test.resetFirstFactoryRun();
            const run = await refusedFactory();
            const streams = spyOnStreams();
            try {
                expect(sessionStart(run.handlers, ctx)).toEqual([]);
                expect(sessionStart(run.handlers, ctx)).toEqual([]);
                expect([ctx, streams.consoleError.mock.calls]).toEqual([ctx, [[line]]]);
                streams.assertStdoutUntouched();
            } finally {
                streams.restore();
            }
        }
        expect(line).not.toContain("/reload");
    });

    it("keeps an in-process child session's refusal off stderr and shows it at the child's UI start", async () => {
        const root = isolateXdgEnv();
        const configPath = writeConfig(userConfigPath(root), { future_feature_flag: true });
        const parent = await refusedFactory();
        const child = await refusedFactory();
        const streams = spyOnStreams();
        try {
            expect(sessionStart(child.handlers, CHILD)).toEqual([]);
            expect(sessionStart(child.handlers, { hasUI: false })).toEqual([]);
            expect(streams.consoleError).not.toHaveBeenCalled();
            expect(sessionStart(parent.handlers, CHILD)).toEqual([]);
            expect(streams.consoleError).toHaveBeenCalledTimes(1);
            streams.assertStdoutUntouched();
        } finally {
            streams.restore();
        }
        expect(sessionStart(child.handlers, UI)).toEqual([
            [`${refusalText("future_feature_flag", configPath)} ${RELOAD}`, "warning"],
        ]);
    });

    it("tells a Pi RPC client to restart Pi to retry the load", async () => {
        const root = isolateXdgEnv();
        const configPath = writeConfig(userConfigPath(root), { future_feature_flag: true });
        const run = await refusedFactory();
        expect(sessionStart(run.handlers, { hasUI: true, mode: "rpc" })).toEqual([
            [`${refusalText("future_feature_flag", configPath)} ${RESTART}`, "warning"],
        ]);
    });

    it("keeps the refusal nonfatal when stderr is a closed pipe", async () => {
        const root = isolateXdgEnv();
        writeConfig(userConfigPath(root), { future_feature_flag: true });
        const projectDir = join(root, "project");
        mkdirSync(projectDir);
        const child = spawn(
            process.execPath,
            [join(import.meta.dir, "__tests__", "refusal-stderr-child.ts")],
            {
                cwd: join(import.meta.dir, ".."),
                env: { ...process.env, EIDNARA_TEST_CHILD_CWD: projectDir },
                stdio: ["pipe", "pipe", "pipe"],
            },
        );
        child.stderr.destroy();
        let stdout = "";
        const exited = new Promise<number | null>((resolve) => child.on("exit", resolve));
        await new Promise<void>((resolve) => {
            child.stdout.on("data", (chunk: Buffer) => {
                stdout += chunk.toString();
                if (stdout.includes("ready")) resolve();
            });
            child.on("exit", () => resolve());
        });
        child.stdin.end("go\n");
        const code = await exited;

        expect(stdout).toContain("ready registered\n");
        expect(stdout).toContain("handled EPIPE\n");
        expect(code).toBe(0);
    }, 30_000);

    it("names the project config file and nested key", async () => {
        const root = isolateXdgEnv();
        const checkout = join(root, "checkout");
        mkdirSync(join(checkout, ".git"), { recursive: true });
        const configPath = writeConfig(join(checkout, ".eidnara", "eidnara.jsonc"), {
            memory: { future_memory_option: 1 },
        });
        process.chdir(checkout);

        const refused = await refusedFactory();

        const notices = sessionStart(refused.handlers, UI);
        expect(notices).toHaveLength(1);
        expect(notices[0]?.[0]).toContain(`"memory.future_memory_option" in ${configPath}.`);
        expect(notices[0]?.[0]).toEndWith(RELOAD);
    });

    it("escapes control, separator, invisible, and astral format characters in a project key before the notice reaches the UI", async () => {
        const root = isolateXdgEnv();
        const checkout = join(root, "checkout");
        mkdirSync(join(checkout, ".git"), { recursive: true });
        writeConfig(join(checkout, ".eidnara", "eidnara.jsonc"), {
            "x\u001b[2J\n\u009b\u202e\u2029\u{e0041}\u00a0": 1,
        });
        process.chdir(checkout);

        const refused = await refusedFactory();

        const notices = sessionStart(refused.handlers, UI);
        expect(notices).toHaveLength(1);
        expect(notices[0]?.[0]).toContain('"x\\u001b[2J\\n\\u009b\\u202e\\u2029\\u{e0041}\\u00a0"');
        expect(notices[0]?.[0]).not.toMatch(RAW_DISPLAY_UNSAFE);
    });

    it("rejects with any other startup error and clears the latch", async () => {
        isolateXdgEnv();
        const loadSpy = spyOn(configModule, "loadPiConfig").mockImplementation(() => {
            throw new Error("config read exploded");
        });
        try {
            const registrations = createCountingPi();
            await expect(eidnaraPiExtension(registrations.pi)).rejects.toThrow(
                "config read exploded",
            );
            expect(registrations.events).toEqual([]);
            expect(__test.isPiEidnaraActiveInProcess()).toBe(false);
        } finally {
            loadSpy.mockRestore();
        }
    });
});

describe("Pi factory with a configuration that the daemon refuses", () => {
    it("tells its own session once what the refusal does, why, and how to load again, and no other instance", async () => {
        const root = isolateXdgEnv();
        // The project that each start loads and keeps, so the file's later state does not reach the first.
        process.chdir(root);
        const configPath = writeConfig(userConfigPath(root), {});
        const started = async (mode = "tui") => {
            __test.clearPiEidnaraActive();
            const { pi, allHandlers } = createCountingPi();
            await eidnaraPiExtension(pi);
            const notify = mock((_text: string, _level: string) => undefined);
            const ctx = {
                ...fakeContext("ses-refused", root),
                mode,
                ui: { notify, setStatus: () => undefined },
                modelRegistry: { find: () => undefined },
            };
            return async () => {
                for (const handler of allHandlers.get("session_start") ?? []) {
                    await (handler as (event: unknown, ctx: unknown) => unknown)(
                        { reason: "startup" },
                        ctx,
                    );
                }
                return notify.mock.calls.filter(([text]) => text.includes("unresolved"));
            };
        };
        const healthy = await started();
        writeFileSync(configPath, Buffer.from("{ /* r\u00e9glages */ }", "latin1"));
        const refused = await started();
        const refusedInRpc = await started("rpc");

        expect(await healthy()).toEqual([]);
        const notice = (retry: string) => [
            "Eidnara config warning: configuration unresolved. While it is refused, Eidnara folds no new session, " +
                "and a folded one may get no new summary; its daemon can go by older settings or the defaults. " +
                "If the file gives no JSON object, memory can be off for new sessions. " +
                `(${configPath}: not valid UTF-8, so Eidnara's daemon does not read it) ` +
                `Run \`eidnara doctor\` for details. ${retry}`,
            "warning",
        ];
        expect(await refused()).toEqual([notice(RELOAD)] as never);
        expect(await refused()).toEqual([notice(RELOAD)] as never);
        expect(await refusedInRpc()).toEqual([notice(RESTART)] as never);
    }, 30_000);
});
