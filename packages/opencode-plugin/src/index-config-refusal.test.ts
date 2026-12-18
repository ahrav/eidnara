import { afterEach, beforeEach, describe, expect, mock, spyOn, test } from "bun:test";
import { mkdirSync, mkdtempSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { dirname, join } from "node:path";
import * as config from "./config";
import { __ignoredNotificationTest } from "./hooks/context/send-session-notification";
import * as rpcServer from "./shared/rpc-server";

let importCounter = 0;

async function freshPluginServer() {
    const module = (await import(`./index.ts?config-refusal=${importCounter++}`)) as {
        default: { server: (ctx: unknown) => Promise<Record<string, unknown>> };
    };
    return module.default.server;
}

function fakeClient() {
    const prompt = mock(async (_input: unknown) => ({}));
    return {
        prompt,
        client: {
            config: {
                get: async () => ({ data: { compaction: { auto: false, prune: false } } }),
                providers: async () => ({ data: { providers: [] } }),
            },
            session: {
                list: async () => [],
                get: async () => ({ title: "Investigating the flaky cache" }),
                messages: async () => [],
                prompt,
            },
        },
    };
}

function writeConfig(path: string, value: unknown): string {
    mkdirSync(dirname(path), { recursive: true });
    writeFileSync(path, JSON.stringify(value));
    return path;
}

function promptedTexts(prompt: ReturnType<typeof fakeClient>["prompt"]): string[] {
    return prompt.mock.calls.map(
        ([input]) =>
            (input as { body: { parts: Array<{ text: string }> } }).body.parts[0]?.text ?? "",
    );
}

async function waitForPrompt(prompt: ReturnType<typeof fakeClient>["prompt"]): Promise<void> {
    for (let attempt = 0; attempt < 200 && prompt.mock.calls.length === 0; attempt++) {
        await Bun.sleep(5);
    }
}

describe("plugin factory with a config file that holds an unknown key", () => {
    let rpcStartSpy: ReturnType<typeof spyOn>;
    let directory: string;
    let configHome: string;
    let dataHome: string;
    const savedEnv: Record<string, string | undefined> = {};

    beforeEach(() => {
        directory = mkdtempSync(join(tmpdir(), "eidnara-refusal-project-"));
        configHome = mkdtempSync(join(tmpdir(), "eidnara-refusal-config-"));
        dataHome = mkdtempSync(join(tmpdir(), "eidnara-refusal-data-"));
        for (const key of ["XDG_CONFIG_HOME", "XDG_DATA_HOME", "EIDNARA_MODEL_EXECUTION_CHILD"]) {
            savedEnv[key] = process.env[key];
        }
        process.env.XDG_CONFIG_HOME = configHome;
        process.env.XDG_DATA_HOME = dataHome;
        delete process.env.EIDNARA_MODEL_EXECUTION_CHILD;
        rpcStartSpy = spyOn(rpcServer.EidnaraRpcServer.prototype, "start").mockImplementation(
            async () => {},
        );
        __ignoredNotificationTest.setMidTurnDetector(() => false);
    });

    afterEach(() => {
        rpcStartSpy.mockRestore();
        __ignoredNotificationTest.reset();
        for (const [key, value] of Object.entries(savedEnv)) {
            if (value === undefined) delete process.env[key];
            else process.env[key] = value;
        }
        for (const dir of [directory, configHome, dataHome]) {
            rmSync(dir, { recursive: true, force: true });
        }
    });

    test("a user config key resolves to notice-only hooks that name the file and key once", async () => {
        const configPath = writeConfig(join(configHome, "eidnara", "eidnara.jsonc"), {
            future_feature_flag: true,
        });
        const fake = fakeClient();

        const hooks = await (await freshPluginServer())({ directory, client: fake.client });

        expect(Object.keys(hooks).sort()).toEqual(["chat.message", "event"]);
        expect(rpcStartSpy).not.toHaveBeenCalled();
        const chatMessage = hooks["chat.message"] as (input: {
            sessionID: string;
        }) => Promise<void>;
        await chatMessage({ sessionID: "ses_refused" });
        await waitForPrompt(fake.prompt);
        await chatMessage({ sessionID: "ses_refused" });
        await chatMessage({ sessionID: "ses_other" });
        await Bun.sleep(20);
        expect(promptedTexts(fake.prompt)).toEqual([
            "## ⚠️ Eidnara is off\n\n" +
                `Unknown Eidnara configuration key "future_feature_flag" in ${configPath}. ` +
                "Remove or rename the key, or update Eidnara to a version that recognizes it.",
        ]);

        // After the unknown key is removed, the next factory call activates Eidnara in the same process.
        writeConfig(configPath, {});
        const enabled = await (await freshPluginServer())({
            directory,
            client: fakeClient().client,
        });
        expect(Object.keys(enabled)).toContain("experimental.chat.messages.transform");
        expect(Object.keys(enabled)).toContain("tool");
    });

    test("a project config key names the project file and nested key", async () => {
        const configPath = writeConfig(join(directory, ".eidnara", "eidnara.jsonc"), {
            memory: { future_memory_option: 1 },
        });
        const fake = fakeClient();

        const hooks = await (await freshPluginServer())({ directory, client: fake.client });

        expect(Object.keys(hooks).sort()).toEqual(["chat.message", "event"]);
        const chatMessage = hooks["chat.message"] as (input: {
            sessionID: string;
        }) => Promise<void>;
        await chatMessage({ sessionID: "ses_project" });
        await waitForPrompt(fake.prompt);
        expect(promptedTexts(fake.prompt)).toHaveLength(1);
        expect(promptedTexts(fake.prompt)[0]).toContain(
            `"memory.future_memory_option" in ${configPath}.`,
        );
    });

    test("any other config load error still rejects the factory", async () => {
        const loadSpy = spyOn(config, "loadPluginConfigDetailed").mockImplementation(() => {
            throw new Error("config read exploded");
        });
        try {
            const server = await freshPluginServer();
            await expect(server({ directory, client: fakeClient().client })).rejects.toThrow(
                "config read exploded",
            );
            expect(rpcStartSpy).not.toHaveBeenCalled();
        } finally {
            loadSpy.mockRestore();
        }
    });
});
