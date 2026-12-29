import { afterEach, beforeEach, describe, expect, it, mock, spyOn } from "bun:test";
import { mkdirSync, mkdtempSync, realpathSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { dirname, join } from "node:path";
import * as loggerModule from "@eidnara/opencode/shared/logger";
import { createCountingPi, fakeContext } from "./__tests__/test-utils";
import * as statusCommand from "./commands/eidnara-status";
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

beforeEach(() => __test.resetUnreadListNotice());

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
    __test.resetUnreadListNotice();
    for (const root of tempRoots.splice(0)) rmSync(root, { recursive: true, force: true });
});

const NO_ARRAY = "/retention/transient_tools is not an array";
const unreadList = (file: string, cause: string) =>
    `${file}: ${cause}, so retention.transient_tools cannot be read and every tool's result is transient: Eidnara keeps, summarizes and captures none until you repair the file and start your harness again`;

/** A process in a checkout of its own, under a user file that holds `settings` beside a summarizer's model. */
function processUnder(settings: Record<string, unknown>) {
    const home = mkdtempSync(join(tmpdir(), "eidnara-pi-transient-"));
    tempRoots.push(home);
    process.env.XDG_CONFIG_HOME = join(home, "config");
    process.env.XDG_DATA_HOME = join(home, "data");
    delete process.env[EIDNARA_PI_SUBAGENT_ENV];
    const userFile = join(home, "config", "eidnara", "eidnara.jsonc");
    mkdirSync(dirname(userFile), { recursive: true });
    const model = { history_summarizer: { model: "anthropic/claude-haiku-4-5" } };
    writeFileSync(userFile, JSON.stringify({ ...model, ...settings }));
    const checkout = realpathSync.native(mkdtempSync(join(tmpdir(), "eidnara-pi-checkout-")));
    tempRoots.push(checkout);
    mkdirSync(join(checkout, ".git"));
    process.chdir(checkout);
    return { checkout, userFile };
}

/** The runtime of one run of the factory, as Pi makes one behind `/new` too, once the one before has shut down. */
async function runtimeIn(checkout: string, factory = eidnaraPiExtension) {
    await shutdown();
    const registrations = createCountingPi();
    const entries: Array<{ text: string }> = [];
    const appendEntry = (_type: string, entry: { text: string }) => entries.push(entry);
    const registered = spyOn(statusCommand, "registerCtxStatusCommand");
    await factory({ ...registrations.pi, appendEntry } as never);
    const statusDeps = registered.mock.calls[0]?.[1];
    registered.mockRestore();
    const ui = { setStatus: () => undefined, setWidget: () => undefined };
    const fire = async (event: string, ctx: unknown) => {
        for (const handler of registrations.allHandlers.get(event) ?? [])
            await (handler as (event: unknown, ctx: unknown) => unknown)({}, ctx);
    };
    shutdown = () => fire("session_shutdown", { ...fakeContext("ses-transient", checkout), ui });
    /** What a session's start told the person. */
    const start = async ({ hasUI = true, failNotify = false } = {}) => {
        const notify = mock((_text: string, _level: string) => {
            if (failNotify) throw new Error("notify failed");
        });
        const ctx = fakeContext("ses-transient", checkout);
        await fire("session_start", { ...ctx, hasUI, ui: { ...ui, notify } });
        return notify.mock.calls;
    };
    /** The member that the command's text and the dialog both print, and that text by its lines. */
    const status = async (cwd: string) => {
        const settings = statusDeps?.resolveProjectSettings({ cwd });
        if (typeof settings !== "object") throw new Error("the status command got no settings");
        const ctx = { ...fakeContext("ses-transient", cwd), hasUI: false };
        await registrations.commandHandlers.get("eidnara-status")?.("", ctx);
        const text = entries.at(-1)?.text ?? "";
        expect(text).toStartWith("## Eidnara Status\n");
        return { member: settings.unreadFileNotice, lines: text.split("\n") };
    };
    return { start, status };
}

const onList = (calls: string[][]) => calls.filter(([text]) => text?.includes("transient"));

describe("a Pi session whose list of transient tools cannot be read", () => {
    // Rejects a notice at each session's start, one without an interface, a mark set ahead of the call, and a mark of
    // one runtime or of one evaluation of the module.
    it("says so once in a process, in the first session with an interface that can show it", async () => {
        const { checkout, userFile } = processUnder({ retention: { transient_tools: "read" } });
        const { start } = await runtimeIn(checkout);
        expect(await start({ hasUI: false })).toEqual([]);
        const logSpy = spyOn(loggerModule.sessionLog, "info").mockImplementation(() => undefined);
        try {
            expect(onList(await start({ failNotify: true }))).toHaveLength(1);
            expect(logSpy.mock.calls.map(([, message]) => message)).toContain(
                "WARN transient tools notice not shown:",
            );
        } finally {
            logSpy.mockRestore();
        }
        const notice = [`Eidnara config warning: ${unreadList(userFile, NO_ARRAY)}`, "warning"];
        expect(onList(await start())).toEqual([notice]);
        expect(onList(await start())).toEqual([]);
        // Pi evaluates the module again behind `/reload`.
        const reloaded = await import("./index?reload" as string);
        const second = await runtimeIn(checkout, reloaded.default);
        expect(onList(await second.start())).toEqual([]);
        // The second runtime has the handler: it is the process's mark that keeps it quiet.
        __test.resetUnreadListNotice();
        expect(onList(await second.start())).toEqual([notice]);
    });

    // Rejects a notice or a line made from every warning of the loader.
    it("says nothing of the list where it can be read, beside another warning on the file", async () => {
        const { checkout } = processUnder({
            retention: { transient_tools: ["read", "github_*"] },
            protected_tags: "many",
        });
        const logSpy = spyOn(loggerModule, "log").mockImplementation(() => undefined);
        const { start, status } = await runtimeIn(checkout);
        const logged = logSpy.mock.calls.map(([line]) => String(line));
        logSpy.mockRestore();
        expect(logged.filter((line) => line.includes("protected_tags"))).not.toEqual([]);
        const told = (await start()).map(([text]) => text);
        expect(told.filter((text) => /transient|protected_tags/.test(text))).toEqual([]);
        const { member, lines } = await status(checkout);
        expect(member).toBeFalsy();
        expect(lines.join("\n")).not.toMatch(/transient_tools|protected_tags/);
    });

    // Rejects a line in the text or in the dialog alone, one that holds the file's directory, which Pi's session would
    // keep, and one that names the `eidnara.json` beside a file that cannot be read.
    it("gives /eidnara-status one line on it, behind that of a project file that is not read", async () => {
        const { checkout, userFile } = processUnder({ retention: { transient_tools: "read" } });
        const nested = join(checkout, "inner");
        mkdirSync(join(nested, ".eidnara"), { recursive: true });
        const file = join(nested, ".eidnara", "eidnara.jsonc");
        writeFileSync(file, "{}");
        const projectLine = `${file} is not read: a Pi session takes a project's settings from ${join(checkout, ".eidnara", "eidnara.jsonc")}. Put the setting there.`;
        const { status } = await runtimeIn(checkout);
        const line = unreadList("eidnara.jsonc", NO_ARRAY);
        for (const [cwd, member] of [
            [checkout, line],
            [nested, `${projectLine}\n${line}`],
        ] as const) {
            const answer = await status(cwd);
            expect(answer.member).toBe(member);
            expect(answer.lines.filter((text) => text.includes("transient"))).toEqual([line]);
            expect(answer.lines.join("\n")).toEndWith(`\n\n${member}`);
        }
        rmSync(userFile);
        mkdirSync(userFile);
        writeFileSync(join(dirname(userFile), "eidnara.json"), "{}");
        const unopened = unreadList("eidnara.jsonc", "the file does not read as a JSON object");
        expect((await (await runtimeIn(checkout)).status(checkout)).member).toBe(unopened);
    });
});
