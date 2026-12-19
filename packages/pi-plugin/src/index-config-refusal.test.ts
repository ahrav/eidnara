import { afterEach, beforeEach, describe, expect, it, mock, spyOn } from "bun:test";
import { mkdirSync, mkdtempSync, realpathSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { dirname, join } from "node:path";
import { createCountingPi } from "./__tests__/test-utils";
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
const RETRY = "Run /reload after fixing the file (/reload-plugins in OMP).";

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
    ctx: { hasUI: boolean; mode: string },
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

async function refusedFactory() {
    const refused = createCountingPi();
    await eidnaraPiExtension(refused.pi);
    expect(refused.events).toEqual(["session_start"]);
    expect(refused.tools).toEqual([]);
    expect(refused.commands).toEqual([]);
    expect(__test.isPiEidnaraActiveInProcess()).toBe(false);
    return refused;
}

beforeEach(() => {
    drainSharedStartNotices();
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
    for (const root of tempRoots.splice(0)) rmSync(root, { recursive: true, force: true });
});

describe("Pi factory with a config file that holds an unknown key", () => {
    it("keeps the refusal for its own first UI start, and the factory activates after repair", async () => {
        const root = isolateXdgEnv();
        const configPath = writeConfig(join(root, "config", "eidnara", "eidnara.jsonc"), {
            future_feature_flag: true,
        });

        const refused = await refusedFactory();
        expect(refused.flags).toEqual([]);
        expect(refused.entryRenderers).toEqual([]);
        expect(sessionStart(refused.handlers, { hasUI: false, mode: "tui" })).toEqual([]);
        // A healthy instance shows start notices through this same shared queue.
        expect(drainSharedStartNotices()).toEqual([]);
        expect(sessionStart(refused.handlers, UI)).toEqual([
            [
                "Eidnara is off: " +
                    `Unknown Eidnara configuration key "future_feature_flag" in ${configPath}. ` +
                    `Remove or rename the key, or update Eidnara to a version that recognizes it. ${RETRY}`,
                "warning",
            ],
        ]);
        expect(sessionStart(refused.handlers, UI)).toEqual([]);

        writeConfig(configPath, {});
        const enabled = createCountingPi();
        await eidnaraPiExtension(enabled.pi);
        expect(enabled.events).toContain("context");
        expect(enabled.tools.length).toBeGreaterThan(0);
        expect(__test.isPiEidnaraActiveInProcess()).toBe(true);
    }, 15_000);

    it("reports once per refused factory run when the factory runs twice before any UI start", async () => {
        const root = isolateXdgEnv();
        writeConfig(join(root, "config", "eidnara", "eidnara.jsonc"), {
            future_feature_flag: true,
        });

        const first = await refusedFactory();
        const second = await refusedFactory();

        expect(sessionStart(second.handlers, { hasUI: false, mode: "tui" })).toEqual([]);
        const firstNotices = sessionStart(first.handlers, UI);
        expect(firstNotices).toHaveLength(1);
        expect(firstNotices[0]?.[0]).toContain('"future_feature_flag"');
        expect(sessionStart(first.handlers, UI)).toEqual([]);
        expect(sessionStart(second.handlers, UI)).toEqual(firstNotices);
        expect(drainSharedStartNotices()).toEqual([]);
    });

    it("writes one stderr line in print and JSON modes and leaves stdout alone", async () => {
        const root = isolateXdgEnv();
        const configPath = writeConfig(join(root, "config", "eidnara", "eidnara.jsonc"), {
            future_feature_flag: true,
        });
        const printRun = await refusedFactory();
        const jsonRun = await refusedFactory();
        const childRun = await refusedFactory();
        const stderr = spyOn(process.stderr, "write").mockImplementation(() => true);
        const stdout = spyOn(process.stdout, "write").mockImplementation(() => true);
        try {
            expect(sessionStart(childRun.handlers, { hasUI: false, mode: "tui" })).toEqual([]);
            expect(stderr).not.toHaveBeenCalled();
            expect(sessionStart(printRun.handlers, { hasUI: false, mode: "print" })).toEqual([]);
            expect(sessionStart(printRun.handlers, { hasUI: false, mode: "print" })).toEqual([]);
            expect(sessionStart(jsonRun.handlers, { hasUI: false, mode: "json" })).toEqual([]);
            const line =
                "[eidnara] Eidnara is off: " +
                `Unknown Eidnara configuration key "future_feature_flag" in ${configPath}. ` +
                `Remove or rename the key, or update Eidnara to a version that recognizes it. ${RETRY}\n`;
            expect(stderr.mock.calls).toEqual([[line], [line]]);
            expect(stdout).not.toHaveBeenCalled();
        } finally {
            stderr.mockRestore();
            stdout.mockRestore();
        }
    });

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
        expect(notices[0]?.[0]).toEndWith(RETRY);
    });

    it("escapes control characters in a project key before the notice reaches the UI", async () => {
        const root = isolateXdgEnv();
        const checkout = join(root, "checkout");
        mkdirSync(join(checkout, ".git"), { recursive: true });
        writeConfig(join(checkout, ".eidnara", "eidnara.jsonc"), { "x\u001b[2J\n\u009b\u202e": 1 });
        process.chdir(checkout);

        const refused = await refusedFactory();

        const notices = sessionStart(refused.handlers, UI);
        expect(notices).toHaveLength(1);
        expect(notices[0]?.[0]).toContain('"x\\u001b[2J\\n\\u009b\\u202e"');
        expect(notices[0]?.[0]).not.toMatch(/[\p{Cc}\p{Cf}\p{Zl}\p{Zp}]/u);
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
