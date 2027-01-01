import { afterEach, describe, expect, it, spyOn } from "bun:test";
import { mkdirSync, mkdtempSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { createCountingPi } from "./__tests__/test-utils";
import eidnaraPiExtension, { __test } from "./index";
import { EIDNARA_PI_SUBAGENT_ENV } from "./subagent-runner";

const tempRoots: string[] = [];
let cwd: ReturnType<typeof spyOn> | undefined;
const originalEnv = {
    EIDNARA_PI_SUBAGENT: process.env.EIDNARA_PI_SUBAGENT,
    XDG_CONFIG_HOME: process.env.XDG_CONFIG_HOME,
    XDG_DATA_HOME: process.env.XDG_DATA_HOME,
};

function restoreEnv() {
    for (const [key, value] of Object.entries(originalEnv)) {
        if (value === undefined) delete process.env[key];
        else process.env[key] = value;
    }
}

function isolateXdgEnv() {
    const root = mkdtempSync(join(tmpdir(), "eidnara-pi-index-test-"));
    tempRoots.push(root);
    process.env.XDG_CONFIG_HOME = join(root, "config");
    process.env.XDG_DATA_HOME = join(root, "data");
    // The plugin reads the project's settings where Pi starts, which is not to be this checkout.
    mkdirSync(join(root, ".git"));
    cwd = spyOn(process, "cwd").mockReturnValue(root);
}

afterEach(() => {
    restoreEnv();
    cwd?.mockRestore();
    // The test helper resets the global initialization latch between tests.
    __test.clearPiEidnaraActive();
    for (const root of tempRoots.splice(0)) rmSync(root, { recursive: true, force: true });
});

describe("Pi full extension subagent env guard", () => {
    it("no-ops before registering anything inside Eidnara Pi subagents", async () => {
        isolateXdgEnv();
        process.env[EIDNARA_PI_SUBAGENT_ENV] = "1";
        const registrations = createCountingPi();

        await eidnaraPiExtension(registrations.pi);

        expect(registrations.events).toEqual([]);
        expect(registrations.tools).toEqual([]);
        expect(registrations.flags).toEqual([]);
        expect(registrations.commands).toEqual([]);
        expect(registrations.entryRenderers).toEqual([]);
        // The environment guard returns before setting the latch, so a later in-process initialization still registers fully.
        expect(__test.isPiEidnaraActiveInProcess()).toBe(false);
    });

    it("registers the full runtime when the subagent guard is absent", async () => {
        isolateXdgEnv();
        delete process.env[EIDNARA_PI_SUBAGENT_ENV];
        const settings = join(process.env.XDG_CONFIG_HOME ?? "", "eidnara");
        mkdirSync(settings, { recursive: true });
        writeFileSync(join(settings, "eidnara.jsonc"), '{"todowrite": {"enabled": true}}');
        const registrations = createCountingPi();

        await eidnaraPiExtension(registrations.pi);

        expect(registrations.events.length).toBeGreaterThan(0);
        expect(registrations.tools.length).toBeGreaterThan(0);
        expect(registrations.entryRenderers).toEqual(["eidnara-status"]);
        expect(registrations.events).toContain("before_agent_start");
        // The transform submits a pass in every compaction mode, so the entry registers its
        // `context` handler with no summarizer chain configured.
        expect(registrations.events).toContain("context");
        expect(registrations.tools).toContain("eidnara_search");
        // None shows, corrects or retires a note of the agent. `eidnara-forget` takes those of a whole deleted session.
        expect(registrations.commands.toSorted()).toEqual([
            "eidnara-aug",
            "eidnara-flush",
            "eidnara-forget",
            "eidnara-memory-mark",
            "eidnara-recomp",
            "eidnara-status",
            "eidnara-wrapup",
            "todos",
        ]);
    }, 15_000);
});
