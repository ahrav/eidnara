import { afterEach, describe, expect, it } from "bun:test";
import { mkdirSync, mkdtempSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join, relative } from "node:path";
import { bedrockSettings } from "@eidnara/opencode/shared/bedrock";
import { networkSettings } from "@eidnara/opencode/shared/host-lifecycle/network-settings";
import { configLocationEnv } from "@eidnara/opencode/shared/host-lifecycle/policy";
import {
    piProviderAddresses,
    STARTED_SETTINGS,
    STARTED_SETTINGS_ENV,
    settingsForSubagent,
    subagentNetworkEnvironment,
    withPiProxy,
} from "./network-environment";

const homes: string[] = [];
afterEach(() => {
    for (const home of homes.splice(0)) rmSync(home, { recursive: true, force: true });
});

function homeWith(settings: string, agentDir = join(".pi", "agent")): string {
    const home = mkdtempSync(join(tmpdir(), "eidnara-pi-network-"));
    homes.push(home);
    mkdirSync(join(home, agentDir), { recursive: true });
    writeFileSync(join(home, agentDir, "settings.json"), settings);
    return home;
}

const MODULE = JSON.stringify(join(import.meta.dir, "network-environment.ts"));

/** What a process that was started with `env` prints of `script`, which has the module's exports in `network`. */
function startedWith(env: Record<string, string>, ahead: string, script: string): unknown {
    const child = Bun.spawnSync({
        cmd: [
            process.execPath,
            "-e",
            `${ahead}; const network = await import(${MODULE}); ${script}`,
        ],
        env: { PATH: "/usr/bin", ...env },
        timeout: 20_000,
    });
    expect(child.stderr.toString()).toBe("");
    return JSON.parse(child.stdout.toString());
}

describe("the addresses of Pi's providers", () => {
    it("takes the address of each provider that models.json moves, and nothing else of its entry", () => {
        const HOME = homeWith("{}");
        const models = {
            providers: {
                anthropic: {
                    baseUrl: " https://gw.corp/anthropic ",
                    apiKey: "!print-the-key",
                    headers: { "x-gateway": "token" },
                    modelOverrides: { "claude-test": { contextWindow: 1 } },
                },
                openai: { apiKey: "$GATEWAY_KEY" },
                local: { baseUrl: " " },
            },
        };
        writeFileSync(join(HOME, ".pi", "agent", "models.json"), JSON.stringify(models));
        // A carrier of the whole entry would hand the daemon a command to run and a header of the gateway.
        expect(piProviderAddresses({ HOME }, undefined)).toEqual({
            anthropic: "https://gw.corp/anthropic",
        });
    });

    it("has none where no provider is moved or the file cannot be read", () => {
        const HOME = homeWith("{}");
        expect(piProviderAddresses({ HOME }, undefined)).toBeUndefined();
        for (const models of [
            "not json",
            "null",
            '{"providers":[]}',
            '{"providers":{"openai":{}}}',
        ]) {
            writeFileSync(join(HOME, ".pi", "agent", "models.json"), models);
            expect(piProviderAddresses({ HOME }, undefined)).toBeUndefined();
        }
    });
});

describe("Pi's network environment", () => {
    it("takes the proxy of Pi's settings where the environment has none", () => {
        const HOME = homeWith(JSON.stringify({ httpProxy: " http://proxy.corp:3128 " }));
        const gateway = { NO_PROXY: "a", AWS_ENDPOINT_URL: "https://gw.corp" };
        expect(withPiProxy({ HOME, ...gateway }, undefined)).toEqual({
            HOME,
            ...gateway,
            HTTP_PROXY: "http://proxy.corp:3128",
            HTTPS_PROXY: "http://proxy.corp:3128",
        });
        // Pi leaves a name alone that is set, also one that is set to nothing.
        expect(withPiProxy({ HOME, HTTPS_PROXY: "" }, undefined)).toEqual({
            HOME,
            HTTPS_PROXY: "",
            HTTP_PROXY: "http://proxy.corp:3128",
        });
    });

    it("reads the agent directory that Pi goes by, also behind a byte order mark, and no other", () => {
        const HOME = homeWith(JSON.stringify({ httpProxy: "http://default" }));
        const elsewhere = join(HOME, "elsewhere");
        mkdirSync(elsewhere);
        const settings = JSON.stringify({ httpProxy: "http://explicit" });
        writeFileSync(join(elsewhere, "settings.json"), `\ufeff${settings}`);
        for (const dir of [elsewhere, "~/elsewhere"])
            expect(withPiProxy({ HOME }, dir).HTTPS_PROXY).toBe("http://explicit");
        expect(withPiProxy({ HOME }, undefined).HTTPS_PROXY).toBe("http://default");
        // It names the same directory from here, and nothing says that Pi was started here.
        expect(withPiProxy({ HOME }, relative(process.cwd(), elsewhere))).toEqual({ HOME });
    });

    it("settles once, by the directory and the settings that stand as Pi loads it", () => {
        const HOME = homeWith(JSON.stringify({ httpProxy: "http://default" }));
        const [flag, later] = ["flag", "later"].map((name) => {
            const dir = join(HOME, name);
            mkdirSync(dir);
            writeFileSync(
                join(dir, "settings.json"),
                JSON.stringify({ httpProxy: `http://${name}` }),
            );
            return dir;
        }) as [string, string];
        // Pi puts `--agent-dir` into the variable ahead of its extensions.
        const seen = startedWith(
            { HOME, PI_CODING_AGENT_DIR: later },
            `process.env.PI_CODING_AGENT_DIR = ${JSON.stringify(flag)}`,
            `process.env.PI_CODING_AGENT_DIR = ${JSON.stringify(later)};
            process.env.HOME = "/nowhere";
            require("node:fs").writeFileSync(${JSON.stringify(join(flag, "settings.json"))}, '{"httpProxy":"http://edited"}');
            const again = await import(${MODULE} + "?reload");
            console.log(JSON.stringify([network, again].map((loaded) => loaded.piNetworkEnvironment().HTTPS_PROXY)));`,
        );
        expect(seen).toEqual(["http://flag", "http://flag"]);
    });

    it("keeps the environment as it is where the settings name no proxy", () => {
        for (const settings of ["{}", "null", "not json", '{"httpProxy":" "}', '{"httpProxy":1}']) {
            const env = { HOME: homeWith(settings), NO_PROXY: "a" };
            expect(withPiProxy(env, undefined)).toEqual(env);
        }
    });

    it("waits for no pipe in the place of the settings, and takes no file past its bound", () => {
        const HOME = homeWith("{}");
        const file = join(HOME, ".pi", "agent", "settings.json");
        const large = JSON.stringify({ httpProxy: "http://large", rest: "x".repeat(1 << 20) });
        writeFileSync(file, large);
        expect(withPiProxy({ HOME }, undefined)).toEqual({ HOME });
        rmSync(file);
        expect(Bun.spawnSync(["mkfifo", file]).exitCode).toBe(0);
        // In a process of its own, since an open that waits for a writer holds this one for good.
        expect(
            startedWith(
                { HOME },
                "",
                "console.log(network.piNetworkEnvironment().HTTP_PROXY ?? null);",
            ),
        ).toBeNull();
    });

    it("asks no file where both names are set, also to nothing", () => {
        const HOME = homeWith(JSON.stringify({ httpProxy: "http://settings" }));
        const both = { HOME, HTTP_PROXY: "", HTTPS_PROXY: "http://own" };
        expect(withPiProxy(both, undefined)).toBe(both);
    });
});

describe("the network environment of a subagent", () => {
    it("is what its parent was started with, and nothing that came to its parent later", () => {
        const parent = { HTTPS_PROXY: "http://parent", NO_PROXY: "", HOME: "/home/parent" };
        const env: Record<string, string | undefined> = {
            [STARTED_SETTINGS_ENV]: settingsForSubagent(parent),
            HTTPS_PROXY: "http://later",
        };
        const started = {
            HOME: "/home/subagent",
            HTTPS_PROXY: "http://later",
            AWS_ENDPOINT_URL: "https://later",
        };
        expect(subagentNetworkEnvironment(env, started)).toEqual({
            HOME: "/home/subagent",
            HTTPS_PROXY: "http://parent",
            NO_PROXY: "",
        });
        // Its own calls go as before, and no tool of it inherits the variable.
        expect(env).toEqual({ HTTPS_PROXY: "http://later" });
    });

    it("is that of its own start where no parent hands the variable on", () => {
        const started = {
            HOME: "/home/u",
            HTTPS_PROXY: "http://own",
            AWS_ENDPOINT_URL: "https://gw",
        };
        expect(subagentNetworkEnvironment({ HTTPS_PROXY: "http://later" }, started)).toEqual(
            started,
        );
        // With the proxy of Pi's own settings, as for a Pi that is no subagent.
        const HOME = homeWith(JSON.stringify({ httpProxy: "http://settings" }));
        const script = "console.log(JSON.stringify(network.subagentNetworkEnvironment()));";
        expect(startedWith({ HOME, AWS_ENDPOINT_URL: "https://gw" }, "", script)).toMatchObject({
            HTTPS_PROXY: "http://settings",
            AWS_ENDPOINT_URL: "https://gw",
        });
    });

    it("holds none of the settings where the variable cannot be read", () => {
        const started = {
            HOME: "/home/subagent",
            HTTPS_PROXY: "http://own",
            AWS_ENDPOINT_URL: "a",
        };
        for (const value of ["", "null", "[]", "not json", '"http://proxy"'])
            expect(subagentNetworkEnvironment({ [STARTED_SETTINGS_ENV]: value }, started)).toEqual({
                HOME: "/home/subagent",
            });
        // A parent that was started with none says so.
        const none = { [STARTED_SETTINGS_ENV]: settingsForSubagent({ HOME: "/home/parent" }) };
        expect(subagentNetworkEnvironment(none, started)).toEqual({ HOME: "/home/subagent" });
    });

    it("has each variable that a start of the daemon reads", () => {
        const asked = new Set<string>();
        const env = new Proxy({} as Record<string, string | undefined>, {
            get: (_, name) => {
                asked.add(String(name));
                return undefined;
            },
        });
        networkSettings(env);
        bedrockSettings(env);
        configLocationEnv({}, env);
        expect([...asked].filter((name) => !STARTED_SETTINGS.includes(name as never))).toEqual([]);
    });
});
