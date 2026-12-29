// The README, under Configuration, on a list of transient tools that cannot be read: "it treats every tool's
// result as transient until you repair the file: no tool result of the session is kept, summarized or captured, and
// the session and `eidnara doctor` say so once, with the file and the cause."
//
// Seat h235 (outside, explore) ran that sentence on a build of the default branch at ede865e16 with Pi 1.12.0: the
// doctor says so, OpenCode's terminal says so, and a Pi session says nothing, in its terminal and in its RPC mode.
// This test lays the same road in the plugin's own runtime. The wrong implementation that every test of the tree
// passes is the one that stands: the loader puts the sentence first among its warnings, and the runtime writes
// warnings to the plugin's log alone.
import { afterEach, describe, expect, it, mock } from "bun:test";
import { mkdirSync, mkdtempSync, realpathSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { createCountingPi, fakeContext } from "./__tests__/test-utils";
import eidnaraPiExtension, { __test } from "./index";
import { EIDNARA_PI_SUBAGENT_ENV } from "./subagent-runner";

const originalEnv = {
    EIDNARA_PI_SUBAGENT: process.env.EIDNARA_PI_SUBAGENT,
    XDG_CONFIG_HOME: process.env.XDG_CONFIG_HOME,
    XDG_DATA_HOME: process.env.XDG_DATA_HOME,
};
const originalCwd = process.cwd();
const tempRoots: string[] = [];
let shutdown: () => Promise<void> = async () => undefined;

afterEach(async () => {
    await shutdown();
    shutdown = async () => undefined;
    process.chdir(originalCwd);
    for (const [key, value] of Object.entries(originalEnv)) {
        if (value === undefined) delete process.env[key];
        else process.env[key] = value;
    }
    __test.clearPiEidnaraActive();
    __test.resetLoggedPiConfigDirs();
    for (const root of tempRoots.splice(0)) rmSync(root, { recursive: true, force: true });
});

/** A Pi runtime in a checkout of its own, under a user file that holds `retention`; answers what each session start told the person. */
async function runtimeUnder(retention: unknown) {
    const home = mkdtempSync(join(tmpdir(), "eidnara-pi-transient-"));
    tempRoots.push(home);
    process.env.XDG_CONFIG_HOME = join(home, "config");
    process.env.XDG_DATA_HOME = join(home, "data");
    delete process.env[EIDNARA_PI_SUBAGENT_ENV];
    __test.clearPiEidnaraActive();
    const settings = join(home, "config", "eidnara");
    mkdirSync(settings, { recursive: true });
    const userFile = join(settings, "eidnara.jsonc");
    writeFileSync(
        userFile,
        JSON.stringify({ history_summarizer: { model: "anthropic/claude-haiku-4-5" }, retention }),
    );
    const checkout = realpathSync.native(mkdtempSync(join(tmpdir(), "eidnara-pi-checkout-")));
    tempRoots.push(checkout);
    mkdirSync(join(checkout, ".git"));
    process.chdir(checkout);
    const registrations = createCountingPi();
    await eidnaraPiExtension({ ...registrations.pi, appendEntry: () => undefined } as never);
    const ui = { setStatus: () => undefined, setWidget: () => undefined };
    const fire = async (event: string, ctx: unknown) => {
        for (const handler of registrations.allHandlers.get(event) ?? [])
            await (handler as (event: unknown, ctx: unknown) => unknown)({}, ctx);
    };
    shutdown = () => fire("session_shutdown", { ...fakeContext("ses-transient", checkout), ui });
    const start = async (): Promise<string[]> => {
        const notify = mock((_text: string, _level: string) => undefined);
        await fire("session_start", {
            ...fakeContext("ses-transient", checkout),
            hasUI: true,
            ui: { ...ui, notify },
        });
        return notify.mock.calls.map(([text]) => text);
    };
    return { start, userFile };
}

describe("a Pi session whose list of transient tools cannot be read", () => {
    it("says once, with the file and the cause, that every tool's result is transient", async () => {
        // The list is a string where the schema asks for an array: the daemon then keeps no tool result of the session.
        const { start, userFile } = await runtimeUnder({ transient_tools: "read" });
        const said = (await start()).filter((text) => text.includes("transient"));
        expect(said).toHaveLength(1);
        expect(said[0]).toContain(userFile);
        expect(said[0]).toContain("/retention/transient_tools is not an array");
        expect(said[0]).toContain("every tool's result is transient");
        // Once: the next session of the same runtime is not told again.
        expect((await start()).filter((text) => text.includes("transient"))).toEqual([]);
    });

    it("says nothing of the list where it can be read", async () => {
        const { start } = await runtimeUnder({ transient_tools: ["read", "github_*"] });
        expect((await start()).filter((text) => text.includes("transient"))).toEqual([]);
    });
});
