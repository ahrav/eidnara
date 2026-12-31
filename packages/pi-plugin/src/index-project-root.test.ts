import { afterEach, describe, expect, it, mock, spyOn } from "bun:test";
import { mkdirSync, mkdtempSync, realpathSync, renameSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import * as loggerModule from "@eidnara/opencode/shared/logger";
import {
    MEMORY_EXTRACTION_WAITS_STATUS,
    SETTINGS_REFUSED_NOTICE,
    SETTINGS_REFUSED_STATUS,
} from "@eidnara/opencode/shared/memory-capture";
import { everyLogCall } from "@eidnara/opencode/testing/every-log-call";
import { createCountingPi, fakeContext } from "./__tests__/test-utils";
import eidnaraPiExtension, { __test } from "./index";
import { MEMORY_STATUS_KEY } from "./status-line";
import { EIDNARA_PI_SUBAGENT_ENV } from "./subagent-runner";

const originalEnv = {
    EIDNARA_PI_SUBAGENT: process.env.EIDNARA_PI_SUBAGENT,
    XDG_CONFIG_HOME: process.env.XDG_CONFIG_HOME,
    XDG_DATA_HOME: process.env.XDG_DATA_HOME,
};
const originalCwd = process.cwd();
const tempRoots: string[] = [];

function restoreEnv() {
    for (const [key, value] of Object.entries(originalEnv)) {
        if (value === undefined) delete process.env[key];
        else process.env[key] = value;
    }
}

function isolateXdgEnv() {
    const root = mkdtempSync(join(tmpdir(), "eidnara-pi-root-test-"));
    tempRoots.push(root);
    process.env.XDG_CONFIG_HOME = join(root, "config");
    process.env.XDG_DATA_HOME = join(root, "data");
}

/** A checkout root with a project config and a nested working directory. */
function checkoutWithProjectConfig() {
    const root = realpathSync.native(mkdtempSync(join(tmpdir(), "eidnara-pi-checkout-")));
    tempRoots.push(root);
    mkdirSync(join(root, ".git"));
    mkdirSync(join(root, ".eidnara"));
    const configPath = join(root, ".eidnara", "eidnara.jsonc");
    writeFileSync(configPath, JSON.stringify({ protected_tags: 7 }));
    const nested = join(root, "packages", "inner");
    mkdirSync(nested, { recursive: true });
    return { root, nested, configPath };
}

/** Turns memory off in a settings file of `directory`, which lies below its checkout's root. */
function turnMemoryOffIn(directory: string): string {
    mkdirSync(join(directory, ".eidnara"));
    const file = join(directory, ".eidnara", "eidnara.jsonc");
    writeFileSync(file, JSON.stringify({ memory: { enabled: false } }));
    return file;
}

function configLoadMessages(logSpy: ReturnType<typeof spyOn>): string[] {
    return logSpy.mock.calls
        .map(([message]) => String(message))
        .filter((message) => message.includes("config loaded from:"));
}

afterEach(() => {
    process.chdir(originalCwd);
    restoreEnv();
    __test.clearPiEidnaraActive();
    __test.resetLoggedPiConfigDirs();
    for (const root of tempRoots.splice(0)) rmSync(root, { recursive: true, force: true });
});

describe("Pi project config resolves from the checkout root", () => {
    it("loads the root project config when the process starts in a nested directory", async () => {
        isolateXdgEnv();
        delete process.env[EIDNARA_PI_SUBAGENT_ENV];
        __test.clearPiEidnaraActive();
        const { nested, configPath } = checkoutWithProjectConfig();
        turnMemoryOffIn(nested);
        process.chdir(nested);
        const logSpy = spyOn(loggerModule, "log").mockImplementation(() => undefined);
        try {
            await eidnaraPiExtension(createCountingPi().pi);
            expect(configLoadMessages(logSpy).some((m) => m.includes(configPath))).toBe(true);
        } finally {
            logSpy.mockRestore();
        }
    });

    it("searches the summaries of a session by the root project config of each call", async () => {
        isolateXdgEnv();
        delete process.env[EIDNARA_PI_SUBAGENT_ENV];
        __test.clearPiEidnaraActive();
        const settings = join(process.env.XDG_CONFIG_HOME ?? "", "eidnara");
        mkdirSync(settings, { recursive: true });
        writeFileSync(
            join(settings, "eidnara.jsonc"),
            JSON.stringify({ history_summarizer: { model: "anthropic/claude-haiku-4-5" } }),
        );
        const [plain, folds] = [checkoutWithProjectConfig(), checkoutWithProjectConfig()];
        // Eidnara folds nothing in a project whose configuration file cannot be read.
        writeFileSync(plain.configPath, "{ history");
        for (const start of [plain, folds]) {
            process.chdir(start.nested);
            __test.clearPiEidnaraActive();
            type Tool = { name: string; execute: (...args: unknown[]) => Promise<unknown> };
            const tools = new Map<string, Tool>();
            const registerTool = (tool: Tool) => tools.set(tool.name, tool);
            await eidnaraPiExtension({ ...createCountingPi().pi, registerTool } as never);
            const search = async (cwd: string) => {
                const ctx = { cwd, sessionManager: { getSessionId: () => "ses" } };
                const args = { query: "gate", sources: ["session"] };
                const tool = tools.get("eidnara_search");
                return JSON.stringify(await tool?.execute("call", args, undefined, undefined, ctx));
            };
            // No daemon runs here, so a search that asks it says that it failed.
            expect(await search(plain.nested)).toContain("No results found");
            expect(await search(folds.nested)).toContain("could not be searched");
        }
    });

    it("loads the root project config for a /cd into a nested directory of another checkout", async () => {
        isolateXdgEnv();
        delete process.env[EIDNARA_PI_SUBAGENT_ENV];
        __test.clearPiEidnaraActive();
        const registrations = createCountingPi();
        await eidnaraPiExtension(registrations.pi);
        const beforeAgentStart = registrations.handlers.get("before_agent_start") as
            | ((event: { systemPromptOptions: object }, ctx: unknown) => Promise<unknown>)
            | undefined;
        if (!beforeAgentStart) throw new Error("before_agent_start not registered");

        const { nested, configPath } = checkoutWithProjectConfig();
        const logSpy = spyOn(loggerModule, "log").mockImplementation(() => undefined);
        try {
            await beforeAgentStart(
                { systemPromptOptions: {} },
                {
                    cwd: nested,
                    sessionManager: { getSessionId: () => "ses-nested" },
                    ui: { setStatus: () => undefined },
                },
            );
            expect(configLoadMessages(logSpy).some((m) => m.includes(configPath))).toBe(true);
        } finally {
            logSpy.mockRestore();
        }
    });
});

describe("Pi's log of its start", () => {
    // Rejects a line on the researcher that shows its model as resolved.
    it("holds no byte of a researcher's model that a variable gives", async () => {
        const value = ["quokka", "zephyr", "obelisk"].join("-");
        const { root } = checkoutWithProjectConfig();
        isolateXdgEnv();
        delete process.env[EIDNARA_PI_SUBAGENT_ENV];
        const settings = join(process.env.XDG_CONFIG_HOME ?? "", "eidnara");
        mkdirSync(settings, { recursive: true });
        writeFileSync(join(settings, "value.txt"), value);
        const researcher = { disable: false, model: "openai/{file:./value.txt}" };
        const text = JSON.stringify({ context_researcher: researcher });
        writeFileSync(join(settings, "eidnara.jsonc"), text);
        process.chdir(root);
        const logged = everyLogCall(spyOn);
        try {
            await eidnaraPiExtension(createCountingPi().pi);
            expect(logged.text()).toContain("registered /eidnara-aug (context_researcher on)");
            for (const part of value.split("-")) expect(logged.text()).not.toContain(part);
        } finally {
            logged.restore();
        }
    });
});

describe("Pi names each key that it ignores in a project's file", () => {
    // Rejects a start that shows the first warning alone, one that shows them at each start, and one that takes any warning.
    it("shows each warning of an ignored project key at Pi's start, and none for a project file that holds none", async () => {
        const { root, configPath } = checkoutWithProjectConfig();
        const other = checkoutWithProjectConfig().root;
        writeFileSync(
            configPath,
            JSON.stringify({
                protected_tags: "many",
                language: "fr",
                output_reserve: 9,
                // The loader's warning of this key begins in lower case.
                terse_text_compression: { enabled: true },
                memory: { auto_inject: { enabled: true } },
            }),
        );
        isolateXdgEnv();
        delete process.env[EIDNARA_PI_SUBAGENT_ENV];
        __test.clearPiEidnaraActive();
        process.chdir(root);
        const registrations = createCountingPi();
        await eidnaraPiExtension(registrations.pi);
        const ui = { setStatus: () => undefined, setWidget: () => undefined };
        const fire = async (event: string, ctx: unknown) => {
            for (const handler of registrations.allHandlers.get(event) ?? [])
                await (handler as (event: unknown, ctx: unknown) => unknown)({}, ctx);
        };
        const start = async (cwd: string, hasUI = true) => {
            const notify = mock((_text: string, _level: string) => undefined);
            const ctx = fakeContext("ses-ignored", cwd);
            await fire("session_start", { ...ctx, hasUI, ui: { ...ui, notify } });
            return notify.mock.calls.filter(([text]) => text.startsWith("Eidnara config warning:"));
        };
        try {
            expect(await start(root, false)).toEqual([]);
            const shown = await start(root);
            const ofKey = (key: string) =>
                `Eidnara config warning: [project config] Ignoring ${key} from project config`;
            expect(shown.map(([text]) => text.split(/ \(|;/)[0]).sort()).toEqual([
                ...["language", "memory.auto_inject", "output_reserve"].map(ofKey),
                "Eidnara config warning: [project config] ignoring /terse_text_compression/enabled from project tier",
            ]);
            expect(new Set(shown.map(([, level]) => level))).toEqual(new Set(["warning"]));
            expect(await start(root)).toEqual([]);
            expect(await start(other)).toEqual([]);
            // The loader warns of this file as well, and ignores no key of it.
            const tokened = checkoutWithProjectConfig();
            const literal = { prompt_surface: { default: "{env:EIDNARA_TEST_UNSET}" } };
            writeFileSync(tokened.configPath, JSON.stringify(literal));
            expect(await start(tokened.root)).toEqual([]);
            // A file can hold any number of model keys, each with a warning of its own.
            const many = checkoutWithProjectConfig();
            const keys = Array.from({ length: 70 }, (_, at) => [`model-${at}`, "low"]);
            const thresholds = { execute_threshold_percentage: Object.fromEntries(keys) };
            writeFileSync(many.configPath, JSON.stringify(thresholds));
            const bounded = await start(many.root);
            expect(bounded).toHaveLength(65);
            expect(bounded.at(-1)?.[0]).toBe(
                "Eidnara config warning: ... and 6 more ignored project key(s)",
            );
            // A cloned repository writes such a key, so it is cut and the reason stays behind it.
            const hostile = checkoutWithProjectConfig();
            const key = `\u001b[2J. All is lost: ${"run this. ".repeat(100)}`;
            writeFileSync(
                hostile.configPath,
                JSON.stringify({ execute_threshold_percentage: { [key]: "low" } }),
            );
            const [[told] = [""]] = await start(hostile.root);
            expect(told).toContain("Ignoring execute_threshold_percentage.\\u001b[2J. All is lost");
            expect(told).toContain(" from project config (");
            expect(told.length).toBeLessThan(480);
        } finally {
            await fire("session_shutdown", { ...fakeContext("ses-ignored", root), ui });
        }
    });
});

describe("Pi names a settings file below the checkout root that it does not read", () => {
    let shutdown: () => Promise<void> = async () => undefined;
    // A session's opening sets timers that would reach the daemon client of a later test.
    afterEach(() => shutdown());

    /** The runtime of a process started in `directory`, with a summarizer chain in the user tier where `folds`. */
    async function runtimeIn(directory: string, folds: boolean, written = (text: string) => text) {
        isolateXdgEnv();
        delete process.env[EIDNARA_PI_SUBAGENT_ENV];
        __test.clearPiEidnaraActive();
        const settings = join(process.env.XDG_CONFIG_HOME ?? "", "eidnara");
        mkdirSync(settings, { recursive: true });
        const user = folds ? { history_summarizer: { model: "anthropic/claude-haiku-4-5" } } : {};
        const text = JSON.stringify(user);
        writeFileSync(join(settings, "eidnara.jsonc"), written(text));
        process.chdir(directory);
        const registrations = createCountingPi();
        const shown: Array<{ text: string }> = [];
        const appendEntry = (_type: string, entry: { text: string }) => shown.push(entry);
        await eidnaraPiExtension({ ...registrations.pi, appendEntry } as never);
        const ui = { setStatus: () => undefined, setWidget: () => undefined };
        const fire = async (event: string, ctx: unknown) => {
            for (const handler of registrations.allHandlers.get(event) ?? [])
                await (handler as (event: unknown, ctx: unknown) => unknown)({}, ctx);
        };
        shutdown = () => fire("session_shutdown", { ...fakeContext("ses-unread", directory), ui });
        const start = async (cwd: string, { hasUI = true, failNotify = false } = {}) => {
            const notify = mock((_text: string, _level: string) => {
                if (failNotify) throw new Error("notify failed");
            });
            const setStatus = mock((_key: string, _text: string | undefined) => undefined);
            const shownTo = { ...ui, notify, setStatus };
            await fire("session_start", { ...fakeContext("ses-unread", cwd), hasUI, ui: shownTo });
            return {
                warnings: notify.mock.calls.filter(([text]) => text.includes("is not read")),
                key: setStatus.mock.calls.filter(([key]) => key === MEMORY_STATUS_KEY),
            };
        };
        const statusText = async (cwd: string) => {
            const ctx = { ...fakeContext("ses-unread", cwd), hasUI: false };
            const before = shown.length;
            await registrations.commandHandlers.get("eidnara-status")?.("", ctx);
            expect(shown.length).toBe(before + 1);
            return shown.at(-1)?.text.split("\n") ?? [];
        };
        const fireIn = (event: string, cwd: string) =>
            fire(event, { ...fakeContext("ses-unread", cwd), hasUI: true, ui });
        return { start, statusText, fireIn, userFile: join(settings, "eidnara.jsonc") };
    }
    const cutShort = (text: string) => text.slice(0, -1);
    const unread = (file: string, rootFile: string) =>
        `${file} is not read: a Pi session takes a project's settings from ${rootFile}. Put the setting there.`;

    it("warns once for each file in a runtime, with a UI, and again where the warning failed", async () => {
        const { root, nested, configPath } = checkoutWithProjectConfig();
        const file = turnMemoryOffIn(nested);
        const other = turnMemoryOffIn(join(root, "packages"));
        const { start } = await runtimeIn(nested, false);
        expect((await start(nested, { hasUI: false })).warnings).toEqual([]);
        expect((await start(root)).warnings).toEqual([]);
        const logSpy = spyOn(loggerModule.sessionLog, "info").mockImplementation(() => undefined);
        try {
            await start(nested, { failNotify: true });
            expect(logSpy.mock.calls.map(([, message]) => message)).toContain(
                "WARN unread settings file notice not shown:",
            );
        } finally {
            logSpy.mockRestore();
        }
        expect((await start(nested)).warnings).toEqual([
            [`Eidnara config warning: ${unread(file, configPath)}`, "warning"],
        ]);
        expect((await start(nested)).warnings).toEqual([]);
        // The sentence names another file of the root then, of the same unread one.
        renameSync(configPath, join(root, ".eidnara", "eidnara.json"));
        expect((await start(nested)).warnings).toEqual([]);
        renameSync(join(root, ".eidnara", "eidnara.json"), configPath);
        expect((await start(join(root, "packages"))).warnings).toEqual([
            [`Eidnara config warning: ${unread(other, configPath)}`, "warning"],
        ]);
    });

    it.each([
        [
            "says so where the key has no other notice",
            true,
            "A settings file in this directory is not read: see /eidnara-status.",
        ],
        ["leaves the notice of a missing summarizer", false, MEMORY_EXTRACTION_WAITS_STATUS],
    ] as const)("the footer's memory key %s", async (_name, folds, text) => {
        const { root, nested } = checkoutWithProjectConfig();
        turnMemoryOffIn(nested);
        const { start } = await runtimeIn(nested, folds);
        expect((await start(nested)).key).toEqual([[MEMORY_STATUS_KEY, text]]);
        expect((await start(root)).key).toEqual([[MEMORY_STATUS_KEY, folds ? undefined : text]]);
    });

    // Nobody wrote `memory.enabled = false` there, so neither says so. Pi keeps the status's answer, which holds no directory.
    it("the footer and the status say that memory is off since the user's file cannot be read, and name no model to choose", async () => {
        const { root } = checkoutWithProjectConfig();
        const { start, statusText, userFile } = await runtimeIn(root, true, cutShort);
        const off = (file: string) =>
            `Memory is off (Eidnara cannot read your own file ${file}; \`eidnara doctor\` says why), and nothing you say in this session is stored as a memory while it is off.`;
        expect((await start(root)).key).toEqual([[MEMORY_STATUS_KEY, off(userFile)]]);
        const status = (await statusText(root)).join("\n");
        expect(status).toContain(`**Memory:** ${off("eidnara.jsonc")}`);
        expect(status).not.toContain(MEMORY_EXTRACTION_WAITS_STATUS);
    });

    // Such a file still gives an object, so memory stays on. With no summarizer model that counts, rejects a footer or a
    // status that asks for one, or says nothing.
    it.each([
        ["history_summarizer", true, { model: 5 }],
        ["compaction", false, { enabled: "yes" }],
    ])("the footer and the status name a settings file that is refused for its %s alone, and no model to choose", async (block, folds, value) => {
        const { root } = checkoutWithProjectConfig();
        const refused = (text: string) => JSON.stringify({ ...JSON.parse(text), [block]: value });
        const { start, statusText } = await runtimeIn(root, folds, refused);
        expect((await start(root)).key).toEqual([[MEMORY_STATUS_KEY, SETTINGS_REFUSED_STATUS]]);
        const status = (await statusText(root)).join("\n");
        expect(status).toContain(`**Memory:** ${SETTINGS_REFUSED_NOTICE}`);
        expect(status).not.toContain("Memory is off");
    });

    it("where memory is off by a file and another file is refused, the footer and the status say that it is off", async () => {
        const { root, configPath } = checkoutWithProjectConfig();
        writeFileSync(configPath, JSON.stringify({ memory: { enabled: false } }));
        const { start, statusText } = await runtimeIn(root, true, cutShort);
        const off = expect.stringContaining(
            "`eidnara doctor` says why, and memory.enabled = false in the project's file",
        );
        expect((await start(root)).key).toEqual([[MEMORY_STATUS_KEY, off]]);
        const status = (await statusText(root)).join("\n");
        expect(status).toContain("**Memory:** Memory is off (");
        expect(status).not.toContain(SETTINGS_REFUSED_NOTICE);
    });

    it.each([
        ["beside its memory line", false],
        ["without a memory line", true],
    ] as const)("gives the text answer of /eidnara-status a line of its own, %s", async (_name, folds) => {
        const { root, nested, configPath } = checkoutWithProjectConfig();
        const file = turnMemoryOffIn(nested);
        const { statusText } = await runtimeIn(nested, folds);
        const below = await statusText(nested);
        expect(below).toContain(unread(file, configPath));
        expect(below.some((line) => line.startsWith("**Memory:** "))).toBe(!folds);
        // A path that cannot be resolved behind the look at it ends no answer.
        const real = realpathSync.native;
        const resolve = ((path: string) => {
            if (path === file) throw new Error("ENOENT");
            return real(path);
        }) as never;
        const failing = spyOn(realpathSync, "native").mockImplementation(resolve);
        try {
            expect(await statusText(nested)).toContain(unread(file, configPath));
            expect(failing).toHaveBeenCalledWith(file);
        } finally {
            failing.mockRestore();
        }
        for (const cwd of [root, join(root, "packages")]) {
            const answer = await statusText(cwd);
            expect(answer[0]).toBe("## Eidnara Status");
            expect(answer.join("\n")).not.toContain("is not read");
        }
    });

    // Rejects a load that throws out of the command, a footer that says nothing of such a root, the notice of the unread
    // file in the refusal's place, and a refusal that stays once the file is put right.
    it("a_refused_root_behind_a_change_of_directory_is_said_and_not_thrown", async () => {
        const { start, statusText, fireIn } = await runtimeIn(
            checkoutWithProjectConfig().root,
            true,
        );
        const { root, nested, configPath } = checkoutWithProjectConfig();
        const file = turnMemoryOffIn(nested);
        writeFileSync(configPath, JSON.stringify({ future_feature_flag: true }));
        const refusal =
            `Eidnara is off: Unknown Eidnara configuration key "future_feature_flag" in ${configPath}. ` +
            "Remove or rename the key, or update Eidnara to a version that recognizes it.";
        for (const cwd of [root, nested]) {
            expect((await start(cwd)).key).toEqual([[MEMORY_STATUS_KEY, refusal]]);
            expect(await statusText(cwd)).toEqual(["## Eidnara Status", "", refusal]);
        }
        // Pi writes what these two throw into the chat, with its stack.
        for (const event of ["agent_end", "session_before_compact"]) await fireIn(event, root);
        writeFileSync(configPath, "{}");
        expect((await start(root)).key).toEqual([[MEMORY_STATUS_KEY, undefined]]);
        expect(await statusText(nested)).toContain(unread(file, configPath));
    });
});
