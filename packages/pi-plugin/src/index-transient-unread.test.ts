import { afterEach, beforeEach, describe, expect, it, mock, spyOn } from "bun:test";
import { mkdirSync, mkdtempSync, realpathSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { dirname, join } from "node:path";
import * as moduleTransport from "@eidnara/opencode/hooks/context/module-transport";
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
// Resolved ahead of any change of directory, since a relative one would lead elsewhere behind it.
const tempRoot = realpathSync.native(tmpdir());
const tempRoots: string[] = [];
let shutdown: (reason?: string) => Promise<void> = async () => undefined;

beforeEach(() => {
    __test.resetUnreadListNotice();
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
    __test.resetUnreadListNotice();
    for (const root of tempRoots.splice(0)) rmSync(root, { recursive: true, force: true });
});

const NO_ARRAY = "/retention/transient_tools is not an array";
const UNREAD = "retention.transient_tools cannot be read";
const unreadList = (file: string, cause: string) =>
    `${file}: ${cause}, so ${UNREAD} and every tool's result is transient: Eidnara keeps, summarizes and captures none until you repair the file and start your harness again`;

function newCheckout(): string {
    const checkout = mkdtempSync(join(tempRoot, "eidnara-pi-checkout-"));
    tempRoots.push(checkout);
    mkdirSync(join(checkout, ".git"));
    return checkout;
}

/** A process in a checkout of its own, under a user file that holds `settings` beside a summarizer's model. */
function processUnder(settings: Record<string, unknown>) {
    const home = mkdtempSync(join(tempRoot, "eidnara-pi-home-"));
    tempRoots.push(home);
    process.env.XDG_CONFIG_HOME = join(home, "config");
    process.env.XDG_DATA_HOME = join(home, "data");
    delete process.env[EIDNARA_PI_SUBAGENT_ENV];
    const userFile = join(home, "config", "eidnara", "eidnara.jsonc");
    mkdirSync(dirname(userFile), { recursive: true });
    const model = { history_summarizer: { model: "anthropic/claude-haiku-4-5" } };
    const write = (written: Record<string, unknown>) =>
        writeFileSync(userFile, JSON.stringify({ ...model, ...written }));
    write(settings);
    const checkout = newCheckout();
    process.chdir(checkout);
    return { checkout, userFile, write };
}

/** The runtime of one run of the factory, as Pi makes one behind `/new` too, once the one before has shut down. */
async function runtimeIn(checkout: string, factory = eidnaraPiExtension, reason = "new") {
    await shutdown(reason);
    const registrations = createCountingPi();
    const entries: Array<{ text: string }> = [];
    const appendEntry = (_type: string, entry: { text: string }) => entries.push(entry);
    const registered = spyOn(statusCommand, "registerCtxStatusCommand");
    await factory({ ...registrations.pi, appendEntry } as never);
    const statusDeps = registered.mock.calls[0]?.[1];
    registered.mockRestore();
    const ui = { setStatus: () => undefined, setWidget: () => undefined };
    const fire = async (event: string, ctx: unknown, reason?: string) => {
        for (const handler of registrations.allHandlers.get(event) ?? [])
            await (handler as (event: unknown, ctx: unknown) => unknown)({ reason }, ctx);
    };
    shutdown = (reason) =>
        fire("session_shutdown", { ...fakeContext("ses-transient", checkout), ui }, reason);
    /** What the start of a session of its own told the person. */
    const start = async ({
        cwd = checkout,
        hasUI = true,
        mode = "tui",
        failNotify = false,
    } = {}) => {
        const notify = mock((_text: string, _level: string) => {
            if (failNotify) throw new Error("notify failed");
        });
        const ctx = fakeContext(`ses-transient-${++starts}`, cwd);
        await fire("session_start", { ...ctx, hasUI, mode, ui: { ...ui, notify } });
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
    return { start, status, entries };
}

let starts = 0;
const onList = (calls: string[][]) => calls.filter(([text]) => text?.includes(UNREAD));

describe("a Pi session whose list of transient tools cannot be read", () => {
    // Rejects a session that loses the line where its project's file is refused behind a good start, and a loader that gives
    // it beside a refusal of the user's own file alone.
    it("says so in a session of a checkout whose own file is refused", async () => {
        const { checkout, userFile } = processUnder({ retention: { transient_tools: "read" } });
        const { start } = await runtimeIn(checkout);
        const refused = newCheckout();
        mkdirSync(join(refused, ".eidnara"));
        writeFileSync(join(refused, ".eidnara", "eidnara.jsonc"), '{ "no_such_key": 1 }');
        const notice = [`Eidnara config warning: ${unreadList(userFile, NO_ARRAY)}`, "warning"];
        expect(onList(await start({ cwd: refused }))).toEqual([notice]);
        expect(onList(await start())).toEqual([]);
    });

    // Rejects a notice at each session's start, one without an interface, also on a stream, a mark set ahead of the call,
    // and a mark of one session, of one runtime or of one evaluation of the module.
    it("says so once in a process, in the first session with an interface that can show it", async () => {
        const { checkout, userFile } = processUnder({ retention: { transient_tools: "read" } });
        const { start } = await runtimeIn(checkout);
        const outputs = [
            spyOn(console, "error"),
            spyOn(console, "log"),
            spyOn(process.stdout, "write"),
            spyOn(process.stderr, "write"),
        ];
        try {
            for (const mode of ["print", "json"])
                expect(await start({ hasUI: false, mode })).toEqual([]);
            const printed = outputs.flatMap(({ mock }) => mock.calls.map((args) => args.join(" ")));
            expect(printed.filter((text) => text.includes(UNREAD))).toEqual([]);
        } finally {
            for (const output of outputs) output.mockRestore();
        }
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
        // The second runtime has the handler: it is the process's mark that keeps it quiet. RPC has an interface too.
        __test.resetUnreadListNotice();
        expect(onList(await second.start({ mode: "rpc" }))).toEqual([notice]);
    });

    // Rejects a notice or a line made from every warning of the loader, a notice of no list, and one that goes by what the
    // process read at its start in a checkout that it enters later.
    it("says nothing of the list where it can be read, beside another warning on the file", async () => {
        const { checkout, userFile, write } = processUnder({
            retention: { transient_tools: ["read", "github_*"] },
            protected_tags: "many",
        });
        const logSpy = spyOn(loggerModule, "log").mockImplementation(() => undefined);
        const { start, status } = await runtimeIn(checkout);
        const logged = logSpy.mock.calls.map(([line]) => String(line));
        logSpy.mockRestore();
        expect(logged.filter((line) => line.includes('"protected_tags"'))).not.toEqual([]);
        // The directory of the test's files can hold either word.
        const bare = (text: string) => text.replaceAll(tempRoot, "");
        const told = (await start()).map(([text]) => bare(text));
        const named = /^Eidnara config warning:|transient|protected_tags/;
        expect(told.filter((text) => named.test(text))).toEqual([]);
        const { member, lines } = await status(checkout);
        expect(member).toBeFalsy();
        expect(bare(lines.join("\n"))).not.toMatch(/transient_tools|protected_tags/);
        write({ retention: { transient_tools: "read" } });
        const later = newCheckout();
        const held = spyOn(moduleTransport, "configureUnreadList");
        expect(onList(await start())).toEqual([]);
        expect(held).not.toHaveBeenCalled();
        const line = unreadList(userFile, NO_ARRAY);
        expect(onList(await start({ cwd: later }))).toEqual([
            [`Eidnara config warning: ${line}`, "warning"],
        ]);
        // What the person is told there the transport holds to, also where that checkout's own file is refused.
        const given = () => [
            ...new Set(held.mock.calls.splice(0).flatMap(([told]) => (told ? [told] : []))),
        ];
        expect(given()).toEqual([line]);
        const refused = newCheckout();
        mkdirSync(join(refused, ".eidnara"));
        writeFileSync(join(refused, ".eidnara", "eidnara.jsonc"), '{ "no_such_key": 1 }');
        __test.resetUnreadListNotice();
        expect(onList(await start({ cwd: refused }))).toHaveLength(1);
        expect(given()).toEqual([line]);
        held.mockRestore();
        moduleTransport._resetUnreadListForTesting();
        expect((await status(later)).member).toBe(unreadList("eidnara.jsonc", NO_ARRAY));
        expect((await status(checkout)).member).toBeFalsy();
    });

    // Rejects a line in the text or in the dialog alone, one that holds the file's directory, which Pi's session would
    // keep, one that goes once the notice was shown, one of the process's start in a checkout that it enters behind a
    // repair, and one that names the file of the two that was read.
    it("gives /eidnara-status one line on it, behind that of a project file that is not read", async () => {
        const unread = { retention: { transient_tools: "read" } };
        const { checkout, userFile, write } = processUnder(unread);
        const nested = join(checkout, "inner");
        mkdirSync(join(nested, ".eidnara"), { recursive: true });
        const file = join(nested, ".eidnara", "eidnara.jsonc");
        writeFileSync(file, "{}");
        const projectLine = `${file} is not read: a Pi session takes a project's settings from ${join(checkout, ".eidnara", "eidnara.jsonc")}. Put the setting there.`;
        const { start, status } = await runtimeIn(checkout);
        expect(onList(await start())).toHaveLength(1);
        const line = unreadList("eidnara.jsonc", NO_ARRAY);
        for (const [cwd, member] of [
            [checkout, line],
            [nested, `${projectLine}\n${line}`],
        ] as const) {
            const answer = await status(cwd);
            expect(answer.member).toBe(member);
            expect(answer.lines.filter((text) => text.includes(UNREAD))).toEqual([line]);
            expect(answer.lines.join("\n")).toEndWith(`\n\n${member}`);
        }
        write({});
        const repaired = newCheckout();
        __test.resetUnreadListNotice();
        expect(onList(await start({ cwd: repaired }))).toEqual([]);
        expect((await status(repaired)).member).toBeFalsy();
        const beside = join(dirname(userFile), "eidnara.json");
        rmSync(userFile);
        mkdirSync(userFile);
        writeFileSync(beside, "{}");
        const unopened = unreadList("eidnara.jsonc", "the file does not read as a JSON object");
        expect((await (await runtimeIn(checkout)).status(checkout)).member).toBe(unopened);
        rmSync(userFile, { recursive: true });
        // Of a directory that is not UTF-8 no file is looked for.
        const settings = process.env.XDG_CONFIG_HOME;
        process.env.XDG_CONFIG_HOME = `${settings}\uFFFD`;
        expect((await (await runtimeIn(checkout)).status(checkout)).member).toBe(unopened);
        process.env.XDG_CONFIG_HOME = settings;
        writeFileSync(beside, JSON.stringify(unread));
        expect((await (await runtimeIn(checkout)).status(checkout)).member).toBe(
            unreadList("eidnara.json", NO_ARRAY),
        );
    });
});

// Rejects a notice where a name is in force, one at each session's start or in each runtime, one without an interface, a mark
// that is set ahead of a call that fails or that stays behind `/reload`, a failed call that leaves no line, a warning that is
// passed over behind one already said, one that Pi's session keeps, a later load's line in the log on a name that the routes
// do not have, and one that shows the name in the project's file.
it("a_name_not_in_force_is_told_once_in_a_process_and_again_behind_a_reload", async () => {
    const { checkout, userFile, write } = processUnder({});
    const projectFile = join(checkout, ".eidnara", "eidnara.jsonc");
    mkdirSync(dirname(projectFile));
    writeFileSync(projectFile, '{ "principal": "tovik" }');
    const notice = [
        `Eidnara config warning: ${projectFile} writes a "principal", and Eidnara does not read a name there. No name is in force: what Eidnara keeps of what you state is kept for the project, and any of its sessions can be given it. Write the name into ${userFile}, then start Pi or OpenCode again.`,
        "warning",
    ];
    const onName = (calls: string[][]) =>
        calls.filter(([text]) => /principal|tovik/.test(text ?? ""));
    const { start, entries } = await runtimeIn(checkout);
    expect(onName(await start({ hasUI: false, mode: "print" }))).toEqual([]);
    const failed = spyOn(loggerModule.sessionLog, "info").mockImplementation(() => undefined);
    try {
        expect(onName(await start({ failNotify: true }))).toEqual([notice]);
        expect(failed.mock.calls.map(([, line]) => line)).toContain("WARN name notice not shown:");
    } finally {
        failed.mockRestore();
    }
    expect(onName(await start())).toEqual([notice]);
    expect(onName(await start())).toEqual([]);
    expect(entries).toEqual([]);
    const { default: evaluatedAgain, __test: again } = await import("./index?name" as string);
    for (const reason of ["new", "resume"]) {
        const second = await runtimeIn(checkout, evaluatedAgain, reason);
        expect(onName(await second.start())).toEqual([]);
    }
    // The second file's warning stands behind the one that was said, and is said alone.
    const second = userFile.slice(0, -1);
    writeFileSync(second, '{ "principal": "tovik" }');
    const beside = [expect.stringContaining(`${second} writes a "principal"`), "warning"];
    const fourth = await runtimeIn(checkout, evaluatedAgain);
    expect(onName(await fourth.start())).toEqual([beside]);
    // Behind `/reload` both are unsaid, and the one start says both.
    const third = await runtimeIn(checkout, evaluatedAgain, "reload");
    expect(onName(await third.start({ mode: "rpc" }))).toEqual([notice, beside]);
    const later = join(newCheckout(), "long".repeat(60));
    mkdirSync(join(later, ".git"), { recursive: true });
    mkdirSync(join(later, ".eidnara"));
    writeFileSync(join(later, ".eidnara", "eidnara.jsonc"), '{ "principal": "tovik" }');
    expect(onName(await third.start({ cwd: later }))).toEqual([
        [expect.stringMatching(/^Eidnara config warning: .{512}…$/), "warning"],
    ]);
    write({ principal: "mirel" });
    const named = await runtimeIn(checkout, evaluatedAgain, "reload");
    expect(onName(await named.start())).toEqual([]);
    // The line on the user's list stands ahead of the one that is taken out, and stays. Each load is of a checkout of its own.
    for (const [settings, unread] of [
        [{}, 0],
        [{ retention: { transient_tools: "read" } }, 1],
    ] as const) {
        const other = newCheckout();
        mkdirSync(join(other, ".eidnara"));
        writeFileSync(join(other, ".eidnara", "eidnara.jsonc"), '{ "principal": "tovik" }');
        write(settings);
        again.resetLoggedPiConfigDirs();
        const logged = spyOn(loggerModule, "log").mockImplementation(() => undefined);
        try {
            expect(onName(await named.start({ cwd: other }))).toEqual([]);
            const lines = logged.mock.calls.map(([line]) => String(line));
            expect(lines.filter((line) => /principal|config loaded from/.test(line))).toEqual([
                expect.stringContaining(`config loaded from: ${other}`),
            ]);
            expect(lines.filter((line) => line.includes(UNREAD))).toHaveLength(unread);
        } finally {
            logged.mockRestore();
        }
    }
    write({ principal: "$USER" });
    const literal = await runtimeIn(checkout, evaluatedAgain, "reload");
    const inForce = [expect.stringContaining('The name in force is "$USER", as it'), "warning"];
    expect(await literal.start()).toContainEqual(inForce);
});
