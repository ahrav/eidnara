import { afterEach, describe, expect, it, spyOn } from "bun:test";
import { mkdirSync, mkdtempSync, realpathSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import * as loggerModule from "@eidnara/opencode/shared/logger";
import { createCountingPi } from "./__tests__/test-utils";
import eidnaraPiExtension, { __test } from "./index";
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
