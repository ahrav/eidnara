import { afterEach, beforeEach, describe, expect, it, mock } from "bun:test";
import { mkdirSync, mkdtempSync, realpathSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { dirname, join } from "node:path";
import { createCountingPi, fakeContext } from "./__tests__/test-utils";
import eidnaraPiExtension, { __test } from "./index";
import { EIDNARA_PI_SUBAGENT_ENV } from "./subagent-runner";

const originalEnv = {
    EIDNARA_PI_SUBAGENT: process.env.EIDNARA_PI_SUBAGENT,
    HOME: process.env.HOME,
    XDG_CONFIG_HOME: process.env.XDG_CONFIG_HOME,
    XDG_DATA_HOME: process.env.XDG_DATA_HOME,
};
const originalCwd = process.cwd();
const tempRoot = realpathSync.native(tmpdir());
const tempRoots: string[] = [];
let shutdown: () => Promise<void> = async () => undefined;

beforeEach(() => {
    __test.resetFirstFactoryRun();
});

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

const NAMED = { principal: "mirel" };

/** A process in a checkout of its own, with a home whose files, each by its path below the home, hold `files`. */
function processUnder(files: Record<string, Record<string, unknown>>, project?: object) {
    const home = mkdtempSync(join(tempRoot, "eidnara-pi-name-"));
    tempRoots.push(home);
    process.env.HOME = home;
    process.env.XDG_CONFIG_HOME = join(home, "config");
    process.env.XDG_DATA_HOME = join(home, "data");
    delete process.env[EIDNARA_PI_SUBAGENT_ENV];
    const model = { history_summarizer: { model: "anthropic/claude-haiku-4-5" } };
    for (const [path, settings] of Object.entries({
        "config/eidnara/eidnara.jsonc": {},
        ...files,
    })) {
        mkdirSync(dirname(join(home, path)), { recursive: true });
        writeFileSync(join(home, path), JSON.stringify({ ...model, ...settings }));
    }
    const checkout = join(home, "checkout");
    mkdirSync(join(checkout, ".git"), { recursive: true });
    if (project) {
        mkdirSync(join(checkout, ".eidnara"));
        writeFileSync(join(checkout, ".eidnara", "eidnara.jsonc"), JSON.stringify(project));
    }
    process.chdir(checkout);
    return { home, checkout };
}

let starts = 0;
/** What the start of each new session of one runtime tells the person about a name. */
async function runtimeIn(checkout: string) {
    await shutdown();
    const registrations = createCountingPi();
    await eidnaraPiExtension({ ...registrations.pi, appendEntry: () => undefined } as never);
    const ui = { setStatus: () => undefined, setWidget: () => undefined };
    const fire = async (event: string, ctx: unknown) => {
        for (const handler of registrations.allHandlers.get(event) ?? [])
            await (handler as (event: unknown, ctx: unknown) => unknown)({}, ctx);
    };
    shutdown = () => fire("session_shutdown", { ...fakeContext("ses-name", checkout), ui });
    return async ({ hasUI = true, mode = "tui" } = {}) => {
        const notify = mock((_text: string, _level: string) => undefined);
        const ctx = fakeContext(`ses-name-${++starts}`, checkout);
        await fire("session_start", { ...ctx, hasUI, mode, ui: { ...ui, notify } });
        return notify.mock.calls.filter(([text]) => /principal/.test(text));
    };
}

describe("a Pi session in which a name was written and none is in force", () => {
    // Rejects a warning that stays in the log, one at every session's start, and one shown where nothing can show it.
    it("names the file that is not read once, in the first session with an interface", async () => {
        const { home, checkout } = processUnder({ "config/eidnara/eidnara.json": NAMED });
        const start = await runtimeIn(checkout);
        expect(await start({ hasUI: false, mode: "print" })).toEqual([]);
        const unread = join(home, "config/eidnara/eidnara.json");
        const read = join(home, "config/eidnara/eidnara.jsonc");
        expect(await start()).toEqual([
            [
                `Eidnara config warning: [user config] ${unread} writes a "principal", and that file is not read: ` +
                    `Eidnara goes by ${read}. No name is in force, so what you state is stored as the project's. ` +
                    "Write the key into the file that is read.",
                "warning",
            ],
        ]);
        expect(await start()).toEqual([]);
    });

    it("says of a project's file that names a person that no name is in force", async () => {
        const { checkout } = processUnder({}, NAMED);
        const told = await (await runtimeIn(checkout))();
        expect(told).toHaveLength(1);
        expect(told[0]?.[0]).toStartWith(
            "Eidnara config warning: [project config] Ignoring principal from project config",
        );
        expect(told[0]?.[0]).toEndWith(
            "No name is in force, so what you state is stored as the project's.",
        );
    });

    // Rejects a notice made of every warning that holds the key's word, whether or not a name stands.
    it("says nothing where the user's own file names the person", async () => {
        const { checkout } = processUnder(
            { "config/eidnara/eidnara.jsonc": NAMED, ".config/eidnara/eidnara.jsonc": NAMED },
            { principal: "team" },
        );
        expect(await (await runtimeIn(checkout))()).toEqual([]);
    });
});
