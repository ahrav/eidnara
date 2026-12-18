import { afterEach, describe, expect, it, mock, spyOn } from "bun:test";
import { mkdirSync, mkdtempSync, realpathSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { dirname, join } from "node:path";
import { createCountingPi } from "./__tests__/test-utils";
import * as configModule from "./config";
import eidnaraPiExtension, { __test } from "./index";
import { EIDNARA_PI_SUBAGENT_ENV } from "./subagent-runner";

const originalEnv = {
    EIDNARA_PI_SUBAGENT: process.env.EIDNARA_PI_SUBAGENT,
    XDG_CONFIG_HOME: process.env.XDG_CONFIG_HOME,
    XDG_DATA_HOME: process.env.XDG_DATA_HOME,
};
const originalCwd = process.cwd();
const tempRoots: string[] = [];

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

function sessionStartNotices(
    handlers: Map<string, (...args: never[]) => unknown>,
): Array<[string, string]> {
    const notify = mock((_text: string, _level: string) => undefined);
    const sessionStart = handlers.get("session_start") as
        | ((event: unknown, ctx: unknown) => unknown)
        | undefined;
    if (!sessionStart) throw new Error("session_start not registered");
    sessionStart({}, { hasUI: true, ui: { notify } });
    return notify.mock.calls.map(([text, level]) => [text, level]);
}

afterEach(() => {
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
    it("resolves with Eidnara off and names the user config file and key at session start", async () => {
        const root = isolateXdgEnv();
        const configPath = writeConfig(join(root, "config", "eidnara", "eidnara.jsonc"), {
            future_feature_flag: true,
        });

        const refused = createCountingPi();
        await eidnaraPiExtension(refused.pi);

        expect(refused.events).toEqual(["session_start"]);
        expect(refused.tools).toEqual([]);
        expect(refused.flags).toEqual([]);
        expect(refused.commands).toEqual([]);
        expect(refused.entryRenderers).toEqual([]);
        expect(__test.isPiEidnaraActiveInProcess()).toBe(false);
        expect(sessionStartNotices(refused.handlers)).toEqual([
            [
                `Eidnara is off: Unknown Eidnara configuration key "future_feature_flag" in ${configPath}. ` +
                    "Remove or rename the key, or update Eidnara to a version that recognizes it.",
                "warning",
            ],
        ]);

        // After the unknown key is removed, the next factory call activates Eidnara in the same process.
        writeConfig(configPath, {});
        const enabled = createCountingPi();
        await eidnaraPiExtension(enabled.pi);
        expect(enabled.events).toContain("context");
        expect(enabled.tools.length).toBeGreaterThan(0);
        expect(__test.isPiEidnaraActiveInProcess()).toBe(true);
    }, 15_000);

    it("resolves with Eidnara off and names the project config file and nested key", async () => {
        const root = isolateXdgEnv();
        const checkout = join(root, "checkout");
        mkdirSync(join(checkout, ".git"), { recursive: true });
        const configPath = writeConfig(join(checkout, ".eidnara", "eidnara.jsonc"), {
            memory: { future_memory_option: 1 },
        });
        process.chdir(checkout);

        const refused = createCountingPi();
        await eidnaraPiExtension(refused.pi);

        expect(refused.events).toEqual(["session_start"]);
        expect(refused.tools).toEqual([]);
        expect(refused.commands).toEqual([]);
        expect(__test.isPiEidnaraActiveInProcess()).toBe(false);
        const [notice] = sessionStartNotices(refused.handlers);
        expect(notice?.[0]).toContain(`"memory.future_memory_option" in ${configPath}.`);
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
