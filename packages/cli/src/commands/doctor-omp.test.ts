import { afterEach, describe, expect, it, spyOn } from "bun:test";
import { execFileSync } from "node:child_process";
import {
    existsSync,
    mkdirSync,
    mkdtempSync,
    readFileSync,
    rmSync,
    statSync,
    writeFileSync,
} from "node:fs";
import os, { tmpdir } from "node:os";
import { join } from "node:path";
import type { PromptIO, PromptSpinner, SelectOption } from "../lib/prompts";
import { runDoctor } from "./doctor-omp";

const FOLDING_USER_TIER = `${JSON.stringify({ history_summarizer: { model: "anthropic/claude-haiku-4-5" } })}\n`;
/** `SENTINEL` detects leaked file text; the ESC byte detects leaked terminal control data. */
const SENTINEL = "SENTINEL-4f2a";
const MALFORMED_PROJECT = `{\n  // ${SENTINEL} \u001b[2K\n  "note": 1\n  nope\n}\n`;

class MockPrompts implements PromptIO {
    readonly messages: string[] = [];
    readonly log = {
        info: (message: string) => this.messages.push(`info:${message}`),
        success: (message: string) => this.messages.push(`success:${message}`),
        warn: (message: string) => this.messages.push(`warn:${message}`),
        error: (message: string) => this.messages.push(`error:${message}`),
        message: (message: string) => this.messages.push(`message:${message}`),
        step: (message: string) => this.messages.push(`step:${message}`),
    };
    intro(message: string): void {
        this.messages.push(`intro:${message}`);
    }
    outro(): void {}
    note(): void {}
    spinner(): PromptSpinner {
        return { start: () => {}, stop: () => {}, message: () => {} };
    }
    async confirm(): Promise<boolean> {
        return false;
    }
    async text(): Promise<string> {
        return "test";
    }
    async selectOne(_message: string, options: SelectOption[]): Promise<string> {
        return options[0]?.value ?? "";
    }
    async selectMany(_message: string, options: SelectOption[]): Promise<string[]> {
        return options.map((option) => option.value);
    }
    async selectAutocomplete(_message: string, options: SelectOption[]): Promise<string> {
        return options[0]?.value ?? "";
    }
}

const roots: string[] = [];
const original = {
    HOME: process.env.HOME,
    XDG_CONFIG_HOME: process.env.XDG_CONFIG_HOME,
    XDG_DATA_HOME: process.env.XDG_DATA_HOME,
    PI_CODING_AGENT_DIR: process.env.PI_CODING_AGENT_DIR,
    PI_CONFIG_FILES: process.env.PI_CONFIG_FILES,
    EIDNARA_LOG_PATH: process.env.EIDNARA_LOG_PATH,
};

afterEach(() => {
    for (const [key, value] of Object.entries(original)) {
        if (value === undefined) delete process.env[key];
        else process.env[key] = value;
    }
    for (const root of roots.splice(0)) rmSync(root, { recursive: true, force: true });
});

describe("OMP doctor", () => {
    it("accepts a healthy OMP installation", async () => {
        const root = mkdtempSync(join(tmpdir(), "eidnara-omp-doctor-"));
        roots.push(root);
        const agentDir = join(root, ".omp", "agent");
        const pluginDir = join(root, "plugin");
        const configDir = join(root, ".config", "eidnara");
        mkdirSync(agentDir, { recursive: true });
        mkdirSync(pluginDir, { recursive: true });
        mkdirSync(configDir, { recursive: true });
        writeFileSync(
            join(pluginDir, "package.json"),
            JSON.stringify({ omp: { extensions: ["./dist/index.js"] } }),
        );
        writeFileSync(join(configDir, "eidnara.jsonc"), FOLDING_USER_TIER);
        process.env.HOME = root;
        process.env.PI_CODING_AGENT_DIR = agentDir;
        process.env.XDG_CONFIG_HOME = join(root, ".config");
        process.env.XDG_DATA_HOME = join(root, ".local", "share");
        const prompts = new MockPrompts();

        const code = await runDoctor({
            cwd: root,
            prompts,
            deps: {
                detectOmpBinary: () => ({ path: "/fake/omp", source: "path" }),
                getOmpVersion: () => "17.1.7",
                listOmpPlugins: () => [
                    {
                        name: "@eidnara/pi",
                        version: "0.33.0",
                        enabled: true,
                        path: pluginDir,
                    },
                ],
                getOmpSetting: ((_path: string, key: string) =>
                    key === "compaction.enabled" ? false : "off") as never,
                runOmpCommand: () => ({ ok: true, stdout: `${agentDir}/./`, stderr: "" }),
            },
        });

        expect(code).toBe(0);
        expect(prompts.messages.join("\n")).toContain("OMP 17.1.7 detected");
        expect(prompts.messages.join("\n")).toContain("FAIL 0");
    });

    it.if(process.platform !== "win32")(
        "reports a FIFO user config as a load warning instead of blocking",
        async () => {
            const root = mkdtempSync(join(tmpdir(), "eidnara-omp-doctor-"));
            roots.push(root);
            const agentDir = join(root, ".omp", "agent");
            const configDir = join(root, ".config", "eidnara");
            mkdirSync(agentDir, { recursive: true });
            mkdirSync(configDir, { recursive: true });
            execFileSync("mkfifo", [join(configDir, "eidnara.jsonc")]);
            process.env.HOME = root;
            process.env.PI_CODING_AGENT_DIR = agentDir;
            process.env.XDG_CONFIG_HOME = join(root, ".config");
            process.env.XDG_DATA_HOME = join(root, ".local", "share");
            const prompts = new MockPrompts();

            const started = performance.now();
            const code = await runDoctor({
                cwd: root,
                prompts,
                deps: {
                    detectOmpBinary: () => ({ path: "/fake/omp", source: "path" }),
                    getOmpVersion: () => "17.1.7",
                    listOmpPlugins: () => [
                        { name: "@eidnara/pi", version: "0.33.0", enabled: true, path: root },
                    ],
                    getOmpSetting: ((_path: string, key: string) =>
                        key === "compaction.enabled" ? false : "off") as never,
                    runOmpCommand: () => ({ ok: true, stdout: `${agentDir}/./`, stderr: "" }),
                },
            });

            expect(performance.now() - started).toBeLessThan(5_000);
            expect(code).toBe(1);
            expect(prompts.messages.join("\n")).toContain("not a regular file");
        },
    );

    it.if(process.platform !== "win32")(
        "reports OMP user-level paths as unavailable without a home and still finishes",
        async () => {
            const root = mkdtempSync(join(tmpdir(), "eidnara-omp-doctor-"));
            roots.push(root);
            mkdirSync(join(root, ".eidnara"), { recursive: true });
            writeFileSync(join(root, ".eidnara", "eidnara.jsonc"), "{}\n");
            delete process.env.HOME;
            delete process.env.PI_CODING_AGENT_DIR;
            delete process.env.XDG_CONFIG_HOME;
            delete process.env.XDG_DATA_HOME;
            const userInfoSpy = spyOn(os, "userInfo").mockImplementation(() => {
                throw Object.assign(new Error("uv_os_get_passwd returned ENOENT"), {
                    code: "ERR_SYSTEM_ERROR",
                });
            });
            const homedirSpy = spyOn(os, "homedir").mockImplementation(() => {
                throw Object.assign(new Error("uv_os_homedir returned ENOENT"), {
                    code: "ERR_SYSTEM_ERROR",
                });
            });
            const prompts = new MockPrompts();

            let code: number;
            try {
                code = await runDoctor({
                    cwd: root,
                    prompts,
                    deps: {
                        detectOmpBinary: () => ({ path: "/fake/omp", source: "path" }),
                        getOmpVersion: () => "17.1.7",
                        listOmpPlugins: () => [
                            { name: "@eidnara/pi", version: "0.33.0", enabled: true, path: root },
                        ],
                        getOmpSetting: ((_path: string, key: string) =>
                            key === "compaction.enabled" ? false : "off") as never,
                        runOmpCommand: () => ({
                            ok: true,
                            stdout: "/somewhere/.omp/agent",
                            stderr: "",
                        }),
                    },
                });
            } finally {
                homedirSpy.mockRestore();
                userInfoSpy.mockRestore();
            }

            expect(code).toBe(1);
            const output = prompts.messages.join("\n");
            expect(output).toContain("OMP 17.1.7 detected");
            expect(output).toContain(
                "Could not verify OMP active agent directory: no home directory",
            );
            expect(output).toContain("FAIL OMP user-level paths are unavailable");
            expect(output).toContain("FAIL 2");
            expect(existsSync(join(root, ".omp"))).toBe(false);
        },
    );

    it("fails when EIDNARA_LOG_PATH names a directory instead of a log file", async () => {
        const root = mkdtempSync(join(tmpdir(), "eidnara-omp-doctor-"));
        roots.push(root);
        const agentDir = join(root, ".omp", "agent");
        const configDir = join(root, ".config", "eidnara");
        const logDir = join(root, "log-as-directory");
        mkdirSync(agentDir, { recursive: true });
        mkdirSync(configDir, { recursive: true });
        mkdirSync(logDir, { recursive: true });
        writeFileSync(join(configDir, "eidnara.jsonc"), FOLDING_USER_TIER);
        process.env.HOME = root;
        process.env.PI_CODING_AGENT_DIR = agentDir;
        process.env.XDG_CONFIG_HOME = join(root, ".config");
        process.env.XDG_DATA_HOME = join(root, ".local", "share");
        process.env.EIDNARA_LOG_PATH = logDir;
        const prompts = new MockPrompts();

        const code = await runDoctor({
            cwd: root,
            prompts,
            deps: {
                detectOmpBinary: () => ({ path: "/fake/omp", source: "path" }),
                getOmpVersion: () => "17.1.7",
                listOmpPlugins: () => [
                    { name: "@eidnara/pi", version: "0.33.0", enabled: true, path: root },
                ],
                getOmpSetting: ((_path: string, key: string) =>
                    key === "compaction.enabled" ? false : "off") as never,
                runOmpCommand: () => ({ ok: true, stdout: `${agentDir}/./`, stderr: "" }),
            },
        });

        expect(code).toBe(1);
        expect(prompts.messages.join("\n")).toContain(
            `FAIL Pi-compatible runtime log ${logDir} exists but could not be read: not a regular file`,
        );
    });

    it("repairs a missing config when it is the only health finding", async () => {
        const root = mkdtempSync(join(tmpdir(), "eidnara-omp-doctor-config-only-"));
        roots.push(root);
        const agentDir = join(root, ".omp", "agent");
        const pluginDir = join(root, "plugin");
        mkdirSync(agentDir, { recursive: true });
        mkdirSync(pluginDir, { recursive: true });
        writeFileSync(
            join(pluginDir, "package.json"),
            JSON.stringify({ omp: { extensions: ["./dist/index.js"] } }),
        );
        process.env.HOME = root;
        process.env.PI_CODING_AGENT_DIR = agentDir;
        process.env.XDG_CONFIG_HOME = join(root, ".config");
        process.env.XDG_DATA_HOME = join(root, ".local", "share");
        const prompts = new MockPrompts();

        const code = await runDoctor({
            cwd: root,
            force: true,
            prompts,
            deps: {
                detectOmpBinary: () => ({ path: "/fake/omp", source: "path" }),
                getOmpVersion: () => "17.1.7",
                listOmpPlugins: () => [
                    {
                        name: "@eidnara/pi",
                        version: "0.35.1",
                        enabled: true,
                        path: pluginDir,
                    },
                ],
                getOmpSetting: ((_path: string, key: string) =>
                    key === "compaction.enabled" ? false : "off") as never,
                runOmpCommand: () => ({ ok: true, stdout: agentDir, stderr: "" }),
            },
        });

        expect(code).toBe(0);
        expect(existsSync(join(root, ".config", "eidnara", "eidnara.jsonc"))).toBe(true);
        expect(prompts.messages.join("\n")).toContain("Wrote default Eidnara config");
    });

    it("writes an independent default config even when OMP is missing", async () => {
        const root = mkdtempSync(join(tmpdir(), "eidnara-omp-doctor-no-bin-"));
        roots.push(root);
        process.env.HOME = root;
        process.env.XDG_CONFIG_HOME = join(root, ".config");
        process.env.XDG_DATA_HOME = join(root, ".local", "share");
        delete process.env.PI_CODING_AGENT_DIR;
        const prompts = new MockPrompts();

        const code = await runDoctor({
            cwd: root,
            force: true,
            prompts,
            deps: { detectOmpBinary: () => null },
        });

        expect(code).toBe(1);
        expect(existsSync(join(root, ".config", "eidnara", "eidnara.jsonc"))).toBe(true);
        expect(prompts.messages.join("\n")).toContain("Wrote default Eidnara config");
    });

    it("does not repair global settings through a project config override", async () => {
        const root = mkdtempSync(join(tmpdir(), "eidnara-omp-doctor-project-"));
        roots.push(root);
        const agentDir = join(root, ".omp", "agent");
        const pluginDir = join(root, "plugin");
        mkdirSync(join(root, ".omp"), { recursive: true });
        mkdirSync(agentDir, { recursive: true });
        mkdirSync(pluginDir, { recursive: true });
        mkdirSync(join(root, ".config", "eidnara"), { recursive: true });
        writeFileSync(join(root, ".omp", "config.yml"), "compaction:\n  enabled: true\n");
        writeFileSync(
            join(pluginDir, "package.json"),
            JSON.stringify({ omp: { extensions: ["./dist/index.js"] } }),
        );
        writeFileSync(join(root, ".config", "eidnara", "eidnara.jsonc"), FOLDING_USER_TIER);
        process.env.HOME = root;
        process.env.PI_CODING_AGENT_DIR = agentDir;
        process.env.XDG_CONFIG_HOME = join(root, ".config");
        const calls: string[][] = [];
        const prompts = new MockPrompts();

        const code = await runDoctor({
            cwd: root,
            force: true,
            prompts,
            deps: {
                detectOmpBinary: () => ({ path: "/fake/omp", source: "path" }),
                getOmpVersion: () => "17.1.7",
                listOmpPlugins: () => [
                    {
                        name: "@eidnara/pi",
                        version: "0.33.0",
                        enabled: true,
                        path: pluginDir,
                    },
                ],
                getOmpSetting: ((_path: string, key: string) =>
                    key === "compaction.enabled" ? true : "mnemopi") as never,
                runOmpCommand: (_path, args) => {
                    calls.push(args);
                    return { ok: true, stdout: agentDir, stderr: "" };
                },
            },
        });

        expect(code).toBe(1);
        expect(calls.some((args) => args[0] === "config" && args[1] === "set")).toBe(false);
        expect(prompts.messages.join("\n")).toContain("automatic global repair is disabled");
    });

    it("rejects an array at the Eidnara config root", async () => {
        const root = mkdtempSync(join(tmpdir(), "eidnara-omp-doctor-array-"));
        roots.push(root);
        mkdirSync(join(root, ".config", "eidnara"), { recursive: true });
        writeFileSync(join(root, ".config", "eidnara", "eidnara.jsonc"), "[]\n");
        process.env.HOME = root;
        process.env.XDG_CONFIG_HOME = join(root, ".config");
        const prompts = new MockPrompts();

        const code = await runDoctor({
            cwd: root,
            prompts,
            deps: { detectOmpBinary: () => null },
        });

        expect(code).toBe(1);
        expect(prompts.messages.join("\n")).toContain("Invalid Eidnara user config");
    });

    it("does not write a default eidnara.jsonc over an existing eidnara.json in --force mode", async () => {
        const root = mkdtempSync(join(tmpdir(), "eidnara-omp-doctor-json-"));
        roots.push(root);
        const configDir = join(root, ".config", "eidnara");
        mkdirSync(configDir, { recursive: true });
        writeFileSync(join(configDir, "eidnara.json"), JSON.stringify({ enabled: false }));
        process.env.HOME = root;
        process.env.XDG_CONFIG_HOME = join(root, ".config");
        process.env.XDG_DATA_HOME = join(root, ".local", "share");
        const prompts = new MockPrompts();

        const code = await runDoctor({
            cwd: root,
            force: true,
            prompts,
            deps: { detectOmpBinary: () => null },
        });

        expect(code).toBe(1);
        expect(existsSync(join(configDir, "eidnara.jsonc"))).toBe(false);
        const output = prompts.messages.join("\n");
        expect(output).toContain("Eidnara user config parses: eidnara.json");
        expect(output).not.toContain("No Eidnara user config");
        expect(output).not.toContain("Wrote default Eidnara config");
    });

    it("fails when the project config is malformed even though the loader recovers", async () => {
        const root = mkdtempSync(join(tmpdir(), "eidnara-omp-doctor-project-bad-"));
        roots.push(root);
        const agentDir = join(root, ".omp", "agent");
        const pluginDir = join(root, "plugin");
        const configDir = join(root, ".config", "eidnara");
        mkdirSync(agentDir, { recursive: true });
        mkdirSync(pluginDir, { recursive: true });
        mkdirSync(configDir, { recursive: true });
        mkdirSync(join(root, ".eidnara"), { recursive: true });
        writeFileSync(
            join(pluginDir, "package.json"),
            JSON.stringify({ omp: { extensions: ["./dist/index.js"] } }),
        );
        writeFileSync(join(configDir, "eidnara.jsonc"), FOLDING_USER_TIER);
        writeFileSync(join(root, ".eidnara", "eidnara.jsonc"), MALFORMED_PROJECT);
        process.env.HOME = root;
        process.env.PI_CODING_AGENT_DIR = agentDir;
        process.env.XDG_CONFIG_HOME = join(root, ".config");
        process.env.XDG_DATA_HOME = join(root, ".local", "share");
        const prompts = new MockPrompts();

        const code = await runDoctor({
            cwd: root,
            prompts,
            deps: {
                detectOmpBinary: () => ({ path: "/fake/omp", source: "path" }),
                getOmpVersion: () => "17.1.7",
                listOmpPlugins: () => [
                    {
                        name: "@eidnara/pi",
                        version: "0.33.0",
                        enabled: true,
                        path: pluginDir,
                    },
                ],
                getOmpSetting: ((_path: string, key: string) =>
                    key === "compaction.enabled" ? false : "off") as never,
                runOmpCommand: () => ({ ok: true, stdout: agentDir, stderr: "" }),
            },
        });

        expect(code).toBe(1);
        const projectLines = prompts.messages.filter((message) =>
            message.includes("Project config"),
        );
        const failures = prompts.messages.filter((message) =>
            message.includes("Invalid Eidnara project config"),
        );
        expect({ projectLines, failures }).toEqual({
            projectLines: [],
            failures: [
                `error:FAIL Invalid Eidnara project config ${join(root, ".eidnara", "eidnara.jsonc")}: the file is unreadable, is not a JSONC object, or holds a reserved key such as constructor`,
            ],
        });
        const output = prompts.messages.join("\n");
        expect(output).not.toContain(SENTINEL);
        expect(output).not.toContain("\u001b");
    });

    it("keeps a malformed project file's text out of the local issue report", async () => {
        const root = mkdtempSync(join(tmpdir(), "eidnara-omp-doctor-project-issue-"));
        roots.push(root);
        mkdirSync(join(root, ".eidnara"), { recursive: true });
        writeFileSync(join(root, ".eidnara", "eidnara.jsonc"), MALFORMED_PROJECT);
        process.env.HOME = root;
        process.env.XDG_CONFIG_HOME = join(root, ".config");
        process.env.XDG_DATA_HOME = join(root, ".local", "share");

        const code = await runDoctor({
            cwd: root,
            issue: true,
            prompts: new MockPrompts(),
            deps: {
                detectOmpBinary: () => null,
                now: () => new Date("2026-04-28T12:34:56Z"),
                execFileSync: (() => {
                    throw new Error("gh unavailable");
                }) as never,
            },
        });

        expect(code).toBe(0);
        const report = readFileSync(join(root, "eidnara-omp-issue-20260428T123456Z.md"), "utf-8");
        expect(report).toContain("- FAIL: Invalid Eidnara project config");
        expect(report).not.toContain(SENTINEL);
        expect(report).not.toContain("\u001b");
    });

    it("reports an uninstalled plugin with the install command and does not try to repair it", async () => {
        const root = mkdtempSync(join(tmpdir(), "eidnara-omp-doctor-uninstalled-"));
        roots.push(root);
        const agentDir = join(root, ".omp", "agent");
        mkdirSync(agentDir, { recursive: true });
        mkdirSync(join(root, ".config", "eidnara"), { recursive: true });
        writeFileSync(join(root, ".config", "eidnara", "eidnara.jsonc"), FOLDING_USER_TIER);
        process.env.HOME = root;
        process.env.PI_CODING_AGENT_DIR = agentDir;
        process.env.XDG_CONFIG_HOME = join(root, ".config");
        process.env.XDG_DATA_HOME = join(root, ".local", "share");
        const calls: string[][] = [];
        const prompts = new MockPrompts();

        const code = await runDoctor({
            cwd: root,
            force: true,
            prompts,
            deps: {
                detectOmpBinary: () => ({ path: "/fake/omp", source: "path" }),
                getOmpVersion: () => "17.1.7",
                listOmpPlugins: () => [],
                getOmpSetting: ((_path: string, key: string) =>
                    key === "compaction.enabled" ? false : "off") as never,
                runOmpCommand: (_path, args) => {
                    calls.push(args);
                    return { ok: true, stdout: agentDir, stderr: "" };
                },
            },
        });

        expect(code).toBe(1);
        const output = prompts.messages.join("\n");
        expect(output).toContain("is not installed in OMP. Run `omp plugin install @eidnara/pi`");
        expect(output).not.toContain("Failed to configure OMP");
        expect(calls.some((args) => args[0] === "plugin")).toBe(false);
    });

    it("fails when the installed plugin declares an empty extension manifest", async () => {
        const root = mkdtempSync(join(tmpdir(), "eidnara-omp-doctor-empty-manifest-"));
        roots.push(root);
        const agentDir = join(root, ".omp", "agent");
        const pluginDir = join(root, "plugin");
        mkdirSync(agentDir, { recursive: true });
        mkdirSync(pluginDir, { recursive: true });
        mkdirSync(join(root, ".config", "eidnara"), { recursive: true });
        writeFileSync(join(pluginDir, "package.json"), JSON.stringify({ omp: { extensions: [] } }));
        writeFileSync(join(root, ".config", "eidnara", "eidnara.jsonc"), FOLDING_USER_TIER);
        process.env.HOME = root;
        process.env.PI_CODING_AGENT_DIR = agentDir;
        process.env.XDG_CONFIG_HOME = join(root, ".config");
        process.env.XDG_DATA_HOME = join(root, ".local", "share");
        const prompts = new MockPrompts();

        const code = await runDoctor({
            cwd: root,
            prompts,
            deps: {
                detectOmpBinary: () => ({ path: "/fake/omp", source: "path" }),
                getOmpVersion: () => "17.1.7",
                listOmpPlugins: () => [
                    { name: "@eidnara/pi", version: "0.33.0", enabled: true, path: pluginDir },
                ],
                getOmpSetting: ((_path: string, key: string) =>
                    key === "compaction.enabled" ? false : "off") as never,
                runOmpCommand: () => ({ ok: true, stdout: agentDir, stderr: "" }),
            },
        });

        expect(code).toBe(1);
        expect(prompts.messages.join("\n")).toContain(
            "Installed plugin has no OMP/Pi extension manifest",
        );
    });

    it("caps the issue body at GitHub's limit before writing it", async () => {
        const root = mkdtempSync(join(tmpdir(), "eidnara-omp-doctor-cap-"));
        roots.push(root);
        process.env.HOME = root;
        process.env.XDG_CONFIG_HOME = join(root, ".config");
        process.env.XDG_DATA_HOME = join(root, ".local", "share");
        class LongPrompts extends MockPrompts {
            override async text(): Promise<string> {
                return "x".repeat(100_000);
            }
        }
        const prompts = new LongPrompts();

        const code = await runDoctor({
            cwd: root,
            issue: true,
            prompts,
            deps: {
                detectOmpBinary: () => null,
                now: () => new Date("2026-04-28T12:34:56Z"),
                execFileSync: (() => {
                    throw new Error("gh unavailable");
                }) as never,
            },
        });

        expect(code).toBe(0);
        const reportPath = join(root, "eidnara-omp-issue-20260428T123456Z.md");
        expect(existsSync(reportPath)).toBe(true);
        expect(statSync(reportPath).size).toBeLessThanOrEqual(60_000 + 1);
    });

    it("keeps OMP compaction and memory on when the effective Eidnara config turns them off", async () => {
        const root = mkdtempSync(join(tmpdir(), "eidnara-omp-doctor-modes-"));
        roots.push(root);
        const agentDir = join(root, ".omp", "agent");
        const pluginDir = join(root, "plugin");
        const configDir = join(root, ".config", "eidnara");
        mkdirSync(agentDir, { recursive: true });
        mkdirSync(pluginDir, { recursive: true });
        mkdirSync(configDir, { recursive: true });
        writeFileSync(
            join(pluginDir, "package.json"),
            JSON.stringify({ omp: { extensions: ["./dist/index.js"] } }),
        );
        writeFileSync(
            join(configDir, "eidnara.jsonc"),
            JSON.stringify({ compaction: { enabled: false }, memory: { enabled: false } }),
        );
        process.env.HOME = root;
        process.env.PI_CODING_AGENT_DIR = agentDir;
        process.env.XDG_CONFIG_HOME = join(root, ".config");
        process.env.XDG_DATA_HOME = join(root, ".local", "share");
        const calls: string[][] = [];
        const prompts = new MockPrompts();

        const code = await runDoctor({
            cwd: root,
            force: true,
            prompts,
            deps: {
                detectOmpBinary: () => ({ path: "/fake/omp", source: "path" }),
                getOmpVersion: () => "17.1.7",
                listOmpPlugins: () => [
                    { name: "@eidnara/pi", version: "0.33.0", enabled: true, path: pluginDir },
                ],
                getOmpSetting: ((_path: string, key: string) =>
                    key === "compaction.enabled" ? true : "mnemopi") as never,
                runOmpCommand: (_path, args) => {
                    calls.push(args);
                    return { ok: true, stdout: agentDir, stderr: "" };
                },
            },
        });

        expect(code).toBe(0);
        const output = prompts.messages.join("\n");
        expect(output).toContain(
            "OMP native compaction stays enabled because Eidnara compaction is off",
        );
        expect(output).toContain(
            "OMP memory.backend=mnemopi stays enabled because Eidnara memory is off",
        );
        expect(output).not.toContain("conflicts with Eidnara");
        expect(calls.some((args) => args[0] === "config" && args[1] === "set")).toBe(false);
    });

    it("plans the memory repair from the shared config when a project turns memory off", async () => {
        for (const projectText of [
            JSON.stringify({ memory: { enabled: false } }),
            `{"constructor":{},"memory":{"enabled":false}}`,
        ]) {
            const root = mkdtempSync(join(tmpdir(), "eidnara-omp-doctor-project-memory-"));
            roots.push(root);
            const agentDir = join(root, ".omp", "agent");
            const pluginDir = join(root, "plugin");
            mkdirSync(agentDir, { recursive: true });
            mkdirSync(pluginDir, { recursive: true });
            mkdirSync(join(root, ".config", "eidnara"), { recursive: true });
            mkdirSync(join(root, ".eidnara"), { recursive: true });
            writeFileSync(
                join(pluginDir, "package.json"),
                JSON.stringify({ omp: { extensions: ["./dist/index.js"] } }),
            );
            writeFileSync(join(root, ".config", "eidnara", "eidnara.jsonc"), FOLDING_USER_TIER);
            writeFileSync(join(root, ".eidnara", "eidnara.jsonc"), projectText);
            process.env.HOME = root;
            process.env.PI_CODING_AGENT_DIR = agentDir;
            process.env.XDG_CONFIG_HOME = join(root, ".config");
            process.env.XDG_DATA_HOME = join(root, ".local", "share");
            const prompts = new MockPrompts();

            await runDoctor({
                cwd: root,
                prompts,
                deps: {
                    detectOmpBinary: () => ({ path: "/fake/omp", source: "path" }),
                    getOmpVersion: () => "17.1.7",
                    listOmpPlugins: () => [
                        { name: "@eidnara/pi", version: "0.33.0", enabled: true, path: pluginDir },
                    ],
                    getOmpSetting: ((_path: string, key: string) =>
                        key === "compaction.enabled" ? false : "mnemopi") as never,
                    runOmpCommand: () => ({ ok: true, stdout: agentDir, stderr: "" }),
                },
            });

            const output = prompts.messages.join("\n");
            expect([
                projectText,
                output.includes("warn:WARN Project config overrides memory.enabled: false;"),
            ]).toEqual([projectText, true]);
            expect(output).toContain(
                "error:FAIL OMP memory.backend=mnemopi duplicates Eidnara memory injection",
            );
            expect(output).not.toContain("stays enabled because Eidnara memory is off");
        }
    });

    it("keeps OMP memory on when the shared config's memory false survives a failed recovery of its own command", async () => {
        const root = mkdtempSync(join(tmpdir(), "eidnara-omp-doctor-recovered-"));
        roots.push(root);
        const agentDir = join(root, ".omp", "agent");
        const pluginDir = join(root, "plugin");
        const configDir = join(root, ".config", "eidnara");
        mkdirSync(agentDir, { recursive: true });
        mkdirSync(pluginDir, { recursive: true });
        mkdirSync(configDir, { recursive: true });
        writeFileSync(
            join(pluginDir, "package.json"),
            JSON.stringify({ omp: { extensions: ["./dist/index.js"] } }),
        );
        writeFileSync(
            join(configDir, "eidnara.jsonc"),
            JSON.stringify({
                history_summarizer: { model: "anthropic/claude-haiku-4-5" },
                memory: { enabled: false },
                command: { review: { template: 7 } },
            }),
        );
        process.env.HOME = root;
        process.env.PI_CODING_AGENT_DIR = agentDir;
        process.env.XDG_CONFIG_HOME = join(root, ".config");
        process.env.XDG_DATA_HOME = join(root, ".local", "share");
        const calls: string[][] = [];
        const prompts = new MockPrompts();

        await runDoctor({
            cwd: root,
            force: true,
            prompts,
            deps: {
                detectOmpBinary: () => ({ path: "/fake/omp", source: "path" }),
                getOmpVersion: () => "17.1.7",
                listOmpPlugins: () => [
                    { name: "@eidnara/pi", version: "0.33.0", enabled: true, path: pluginDir },
                ],
                getOmpSetting: ((_path: string, key: string) =>
                    key === "compaction.enabled" ? false : "mnemopi") as never,
                runOmpCommand: (_path, args) => {
                    calls.push(args);
                    return { ok: true, stdout: agentDir, stderr: "" };
                },
            },
        });

        expect(prompts.messages.join("\n")).toContain(
            "OMP memory.backend=mnemopi stays enabled because Eidnara memory is off",
        );
        expect(calls.some((args) => args.includes("memory.backend"))).toBe(false);
    });

    it("treats enabled: false as turning both Eidnara managers off", async () => {
        const root = mkdtempSync(join(tmpdir(), "eidnara-omp-doctor-disabled-"));
        roots.push(root);
        const agentDir = join(root, ".omp", "agent");
        const pluginDir = join(root, "plugin");
        const configDir = join(root, ".config", "eidnara");
        mkdirSync(agentDir, { recursive: true });
        mkdirSync(pluginDir, { recursive: true });
        mkdirSync(configDir, { recursive: true });
        writeFileSync(
            join(pluginDir, "package.json"),
            JSON.stringify({ omp: { extensions: ["./dist/index.js"] } }),
        );
        writeFileSync(join(configDir, "eidnara.jsonc"), JSON.stringify({ enabled: false }));
        process.env.HOME = root;
        process.env.PI_CODING_AGENT_DIR = agentDir;
        process.env.XDG_CONFIG_HOME = join(root, ".config");
        process.env.XDG_DATA_HOME = join(root, ".local", "share");
        const calls: string[][] = [];
        const prompts = new MockPrompts();

        const code = await runDoctor({
            cwd: root,
            force: true,
            prompts,
            deps: {
                detectOmpBinary: () => ({ path: "/fake/omp", source: "path" }),
                getOmpVersion: () => "17.1.7",
                listOmpPlugins: () => [
                    { name: "@eidnara/pi", version: "0.33.0", enabled: true, path: pluginDir },
                ],
                getOmpSetting: ((_path: string, key: string) =>
                    key === "compaction.enabled" ? true : "mnemopi") as never,
                runOmpCommand: (_path, args) => {
                    calls.push(args);
                    return { ok: true, stdout: agentDir, stderr: "" };
                },
            },
        });

        expect(code).toBe(0);
        expect(calls.some((args) => args[0] === "config" && args[1] === "set")).toBe(false);
    });

    it("does not turn off OMP compaction or memory while the plugin is not enabled", async () => {
        const root = mkdtempSync(join(tmpdir(), "eidnara-omp-doctor-gate-"));
        roots.push(root);
        const agentDir = join(root, ".omp", "agent");
        const pluginDir = join(root, "plugin");
        const configDir = join(root, ".config", "eidnara");
        mkdirSync(agentDir, { recursive: true });
        mkdirSync(pluginDir, { recursive: true });
        mkdirSync(configDir, { recursive: true });
        writeFileSync(
            join(pluginDir, "package.json"),
            JSON.stringify({ omp: { extensions: ["./dist/index.js"] } }),
        );
        writeFileSync(join(configDir, "eidnara.jsonc"), FOLDING_USER_TIER);
        process.env.HOME = root;
        process.env.PI_CODING_AGENT_DIR = agentDir;
        process.env.XDG_CONFIG_HOME = join(root, ".config");
        process.env.XDG_DATA_HOME = join(root, ".local", "share");
        const calls: string[][] = [];
        const prompts = new MockPrompts();

        const code = await runDoctor({
            cwd: root,
            force: true,
            prompts,
            deps: {
                detectOmpBinary: () => ({ path: "/fake/omp", source: "path" }),
                getOmpVersion: () => "17.1.7",
                // The plugin is absent, so nothing could replace the native managers.
                listOmpPlugins: () => [],
                getOmpSetting: ((_path: string, key: string) =>
                    key === "compaction.enabled" ? true : "mnemopi") as never,
                runOmpCommand: (_path, args) => {
                    calls.push(args);
                    return { ok: true, stdout: agentDir, stderr: "" };
                },
            },
        });

        expect(code).toBe(1);
        expect(calls.some((args) => args[0] === "config" && args[1] === "set")).toBe(false);
        expect(prompts.messages.join("\n")).toContain(
            "Leaving OMP native compaction and memory on: @eidnara/pi is not enabled in OMP",
        );
    });

    it("does not turn off OMP managers when the enabled plugin has no verifiable manifest", async () => {
        const root = mkdtempSync(join(tmpdir(), "eidnara-omp-doctor-gate-manifest-"));
        roots.push(root);
        const agentDir = join(root, ".omp", "agent");
        const configDir = join(root, ".config", "eidnara");
        mkdirSync(agentDir, { recursive: true });
        mkdirSync(configDir, { recursive: true });
        writeFileSync(join(configDir, "eidnara.jsonc"), FOLDING_USER_TIER);
        process.env.HOME = root;
        process.env.PI_CODING_AGENT_DIR = agentDir;
        process.env.XDG_CONFIG_HOME = join(root, ".config");
        process.env.XDG_DATA_HOME = join(root, ".local", "share");
        const calls: string[][] = [];
        const prompts = new MockPrompts();

        const code = await runDoctor({
            cwd: root,
            force: true,
            prompts,
            deps: {
                detectOmpBinary: () => ({ path: "/fake/omp", source: "path" }),
                getOmpVersion: () => "17.1.7",
                // Enabled, but OMP reports no install path, so the manifest cannot be read.
                listOmpPlugins: () => [{ name: "@eidnara/pi", version: "0.33.0", enabled: true }],
                getOmpSetting: ((_path: string, key: string) =>
                    key === "compaction.enabled" ? true : "mnemopi") as never,
                runOmpCommand: (_path, args) => {
                    calls.push(args);
                    return { ok: true, stdout: agentDir, stderr: "" };
                },
            },
        });

        expect(code).toBe(1);
        expect(calls.some((args) => args[0] === "config" && args[1] === "set")).toBe(false);
    });

    it("reports history_summarizer dumps for recent OMP sessions", async () => {
        const root = mkdtempSync(join(tmpdir(), "eidnara-omp-doctor-dumps-"));
        roots.push(root);
        const agentDir = join(root, ".omp", "agent");
        const pluginDir = join(root, "plugin");
        const configDir = join(root, ".config", "eidnara");
        const project = join(root, "project");
        mkdirSync(agentDir, { recursive: true });
        mkdirSync(pluginDir, { recursive: true });
        mkdirSync(configDir, { recursive: true });
        writeFileSync(
            join(pluginDir, "package.json"),
            JSON.stringify({ omp: { extensions: ["./dist/index.js"] } }),
        );
        writeFileSync(join(configDir, "eidnara.jsonc"), FOLDING_USER_TIER);
        // One OMP session whose header names the project; the project holds one dump.
        const slugDir = join(agentDir, "sessions", "--tmp-omp-project--");
        mkdirSync(slugDir, { recursive: true });
        writeFileSync(
            join(slugDir, "2026-07-07T12-00-00-000Z_omp1.jsonl"),
            `${JSON.stringify({ type: "session", version: 3, id: "omp1", cwd: project })}\n`,
        );
        const dumpDir = join(project, ".eidnara", "context", "history_summarizer");
        mkdirSync(dumpDir, { recursive: true });
        writeFileSync(join(dumpDir, "dump-001.xml"), "<history_segments></history_segments>\n");
        process.env.HOME = root;
        process.env.PI_CODING_AGENT_DIR = agentDir;
        process.env.XDG_CONFIG_HOME = join(root, ".config");
        process.env.XDG_DATA_HOME = join(root, ".local", "share");
        const prompts = new MockPrompts();

        const code = await runDoctor({
            cwd: root,
            prompts,
            deps: {
                detectOmpBinary: () => ({ path: "/fake/omp", source: "path" }),
                getOmpVersion: () => "17.1.7",
                listOmpPlugins: () => [
                    { name: "@eidnara/pi", version: "0.33.0", enabled: true, path: pluginDir },
                ],
                getOmpSetting: ((_path: string, key: string) =>
                    key === "compaction.enabled" ? false : "off") as never,
                runOmpCommand: () => ({ ok: true, stdout: agentDir, stderr: "" }),
            },
        });

        expect(code).toBe(0);
        const output = prompts.messages.join("\n");
        expect(output).toContain("HistorySummarizer debug dumps: 1 file(s) across 1 project(s)");
        expect(output).toContain(`[${project}] 1 file(s)`);
        expect(output).toContain("dump-001.xml");
    });

    it("treats an OMP prerelease of the minimum as older than the minimum", async () => {
        const root = mkdtempSync(join(tmpdir(), "eidnara-omp-doctor-prerelease-"));
        roots.push(root);
        const agentDir = join(root, ".omp", "agent");
        const pluginDir = join(root, "plugin");
        const configDir = join(root, ".config", "eidnara");
        mkdirSync(agentDir, { recursive: true });
        mkdirSync(pluginDir, { recursive: true });
        mkdirSync(configDir, { recursive: true });
        writeFileSync(
            join(pluginDir, "package.json"),
            JSON.stringify({ omp: { extensions: ["./dist/index.js"] } }),
        );
        writeFileSync(join(configDir, "eidnara.jsonc"), FOLDING_USER_TIER);
        process.env.HOME = root;
        process.env.PI_CODING_AGENT_DIR = agentDir;
        process.env.XDG_CONFIG_HOME = join(root, ".config");
        process.env.XDG_DATA_HOME = join(root, ".local", "share");
        const prompts = new MockPrompts();

        const code = await runDoctor({
            cwd: root,
            prompts,
            deps: {
                detectOmpBinary: () => ({ path: "/fake/omp", source: "path" }),
                getOmpVersion: () => "17.1.7-beta.1",
                listOmpPlugins: () => [
                    { name: "@eidnara/pi", version: "0.33.0", enabled: true, path: pluginDir },
                ],
                getOmpSetting: ((_path: string, key: string) =>
                    key === "compaction.enabled" ? false : "off") as never,
                runOmpCommand: () => ({ ok: true, stdout: agentDir, stderr: "" }),
            },
        });

        expect(code).toBe(1);
        expect(prompts.messages.join("\n")).toContain(
            "OMP 17.1.7-beta.1 is older than tested minimum 17.1.7",
        );
    });

    it("restores a manager already turned off when a later manager repair fails", async () => {
        const root = mkdtempSync(join(tmpdir(), "eidnara-omp-doctor-restore-"));
        roots.push(root);
        const agentDir = join(root, ".omp", "agent");
        const pluginDir = join(root, "plugin");
        const configDir = join(root, ".config", "eidnara");
        mkdirSync(agentDir, { recursive: true });
        mkdirSync(pluginDir, { recursive: true });
        mkdirSync(configDir, { recursive: true });
        writeFileSync(
            join(pluginDir, "package.json"),
            JSON.stringify({ omp: { extensions: ["./dist/index.js"] } }),
        );
        writeFileSync(join(configDir, "eidnara.jsonc"), FOLDING_USER_TIER);
        process.env.HOME = root;
        process.env.PI_CODING_AGENT_DIR = agentDir;
        process.env.XDG_CONFIG_HOME = join(root, ".config");
        process.env.XDG_DATA_HOME = join(root, ".local", "share");
        const prompts = new MockPrompts();
        let enabled = false;
        const calls: string[][] = [];

        const code = await runDoctor({
            cwd: root,
            force: true,
            prompts,
            deps: {
                detectOmpBinary: () => ({ path: "/fake/omp", source: "path" }),
                getOmpVersion: () => "17.1.7",
                ensurePluginEntry: async () => {
                    enabled = true;
                    return { ok: true, action: "updated", message: "Enabled", configPath: "" };
                },
                listOmpPlugins: () => [
                    { name: "@eidnara/pi", version: "0.33.0", enabled, path: pluginDir },
                ],
                getOmpSetting: ((_path: string, key: string) =>
                    key === "compaction.enabled" ? true : "mnemopi") as never,
                runOmpCommand: (_path, args) => {
                    calls.push(args);
                    if (args[0] === "config" && args[1] === "set" && args[2] === "memory.backend") {
                        if (args[3] === "off") {
                            return { ok: false, stdout: "", stderr: "memory backend locked" };
                        }
                    }
                    if (args[0] === "plugin" && args[1] === "disable") enabled = false;
                    return { ok: true, stdout: agentDir, stderr: "" };
                },
            },
        });

        expect(code).toBe(1);
        const sets = calls.filter((args) => args[0] === "config" && args[1] === "set");
        expect(sets).toEqual([
            ["config", "set", "compaction.enabled", "false"],
            ["config", "set", "memory.backend", "off"],
            ["config", "set", "compaction.enabled", "true"],
        ]);
        expect(calls).toContainEqual(["plugin", "disable", "@eidnara/pi"]);
        const output = prompts.messages.join("\n");
        expect(output).toContain(
            "Restored OMP compaction.enabled=true: setting memory.backend failed afterwards",
        );
        expect(output).toContain("Applied 0 repair(s)");
    });

    it("disables @eidnara/pi again when it cannot be seen enabled after the enable step", async () => {
        const root = mkdtempSync(join(tmpdir(), "eidnara-omp-doctor-probe-"));
        roots.push(root);
        const agentDir = join(root, ".omp", "agent");
        const pluginDir = join(root, "plugin");
        const configDir = join(root, ".config", "eidnara");
        mkdirSync(agentDir, { recursive: true });
        mkdirSync(pluginDir, { recursive: true });
        mkdirSync(configDir, { recursive: true });
        writeFileSync(
            join(pluginDir, "package.json"),
            JSON.stringify({ omp: { extensions: ["./dist/index.js"] } }),
        );
        writeFileSync(join(configDir, "eidnara.jsonc"), FOLDING_USER_TIER);
        process.env.HOME = root;
        process.env.PI_CODING_AGENT_DIR = agentDir;
        process.env.XDG_CONFIG_HOME = join(root, ".config");
        process.env.XDG_DATA_HOME = join(root, ".local", "share");
        const prompts = new MockPrompts();
        let listCalls = 0;
        const calls: string[][] = [];

        const code = await runDoctor({
            cwd: root,
            force: true,
            prompts,
            deps: {
                detectOmpBinary: () => ({ path: "/fake/omp", source: "path" }),
                getOmpVersion: () => "17.1.7",
                ensurePluginEntry: async () => ({
                    ok: true,
                    action: "updated",
                    message: "Enabled",
                    configPath: "",
                }),
                // The list right after the enable step fails; every other list
                // shows the plugin installed but disabled.
                listOmpPlugins: () => {
                    listCalls += 1;
                    if (listCalls === 3) return null;
                    return [
                        { name: "@eidnara/pi", version: "0.33.0", enabled: false, path: pluginDir },
                    ];
                },
                getOmpSetting: ((_path: string, key: string) =>
                    key === "compaction.enabled" ? true : "off") as never,
                runOmpCommand: (_path, args) => {
                    calls.push(args);
                    return { ok: true, stdout: agentDir, stderr: "" };
                },
            },
        });

        expect(code).toBe(1);
        expect(calls).toContainEqual(["plugin", "disable", "@eidnara/pi"]);
        expect(calls.some((args) => args[0] === "config" && args[1] === "set")).toBe(false);
        expect(prompts.messages.join("\n")).toContain(
            "Disabled @eidnara/pi again: its enabled state could not be verified afterwards",
        );
    });

    it("reports an unwritable default config instead of aborting the repair", async () => {
        const root = mkdtempSync(join(tmpdir(), "eidnara-omp-doctor-unwritable-config-"));
        roots.push(root);
        const agentDir = join(root, ".omp", "agent");
        mkdirSync(agentDir, { recursive: true });
        mkdirSync(join(root, ".config"), { recursive: true });
        // A regular file where the config directory belongs makes mkdir fail.
        writeFileSync(join(root, ".config", "eidnara"), "not a directory\n");
        process.env.HOME = root;
        process.env.PI_CODING_AGENT_DIR = agentDir;
        process.env.XDG_CONFIG_HOME = join(root, ".config");
        process.env.XDG_DATA_HOME = join(root, ".local", "share");
        const prompts = new MockPrompts();

        const code = await runDoctor({
            cwd: root,
            force: true,
            prompts,
            deps: {
                detectOmpBinary: () => ({ path: "/fake/omp", source: "path" }),
                getOmpVersion: () => "17.1.7",
                listOmpPlugins: () => [],
                getOmpSetting: ((_path: string, key: string) =>
                    key === "compaction.enabled" ? false : "off") as never,
                runOmpCommand: () => ({ ok: true, stdout: agentDir, stderr: "" }),
            },
        });

        expect(code).toBe(1);
        const output = prompts.messages.join("\n");
        expect(output).toContain("Could not write default Eidnara config to");
        expect(output).toContain("re-checking");
    });

    it("does not enable @eidnara/pi under --force when its install has no extension manifest", async () => {
        const root = mkdtempSync(join(tmpdir(), "eidnara-omp-doctor-no-manifest-enable-"));
        roots.push(root);
        const agentDir = join(root, ".omp", "agent");
        const pluginDir = join(root, "plugin");
        const configDir = join(root, ".config", "eidnara");
        mkdirSync(agentDir, { recursive: true });
        mkdirSync(pluginDir, { recursive: true });
        mkdirSync(configDir, { recursive: true });
        writeFileSync(join(configDir, "eidnara.jsonc"), FOLDING_USER_TIER);
        process.env.HOME = root;
        process.env.PI_CODING_AGENT_DIR = agentDir;
        process.env.XDG_CONFIG_HOME = join(root, ".config");
        process.env.XDG_DATA_HOME = join(root, ".local", "share");
        const prompts = new MockPrompts();
        let enableCalls = 0;

        const code = await runDoctor({
            cwd: root,
            force: true,
            prompts,
            deps: {
                detectOmpBinary: () => ({ path: "/fake/omp", source: "path" }),
                getOmpVersion: () => "17.1.7",
                ensurePluginEntry: async () => {
                    enableCalls += 1;
                    return { ok: true, action: "updated", message: "Enabled", configPath: "" };
                },
                listOmpPlugins: () => [
                    { name: "@eidnara/pi", version: "0.33.0", enabled: false, path: pluginDir },
                ],
                getOmpSetting: ((_path: string, key: string) =>
                    key === "compaction.enabled" ? false : "off") as never,
                runOmpCommand: () => ({ ok: true, stdout: agentDir, stderr: "" }),
            },
        });

        expect(code).toBe(1);
        expect(enableCalls).toBe(0);
        expect(prompts.messages.join("\n")).toContain(
            `Leaving @eidnara/pi disabled: its install at ${pluginDir} has no verifiable OMP/Pi extension manifest`,
        );
    });

    it("disables @eidnara/pi again when a native-manager repair fails after enabling it", async () => {
        const root = mkdtempSync(join(tmpdir(), "eidnara-omp-doctor-rollback-"));
        roots.push(root);
        const agentDir = join(root, ".omp", "agent");
        const pluginDir = join(root, "plugin");
        const configDir = join(root, ".config", "eidnara");
        mkdirSync(agentDir, { recursive: true });
        mkdirSync(pluginDir, { recursive: true });
        mkdirSync(configDir, { recursive: true });
        writeFileSync(
            join(pluginDir, "package.json"),
            JSON.stringify({ omp: { extensions: ["./dist/index.js"] } }),
        );
        writeFileSync(join(configDir, "eidnara.jsonc"), FOLDING_USER_TIER);
        process.env.HOME = root;
        process.env.PI_CODING_AGENT_DIR = agentDir;
        process.env.XDG_CONFIG_HOME = join(root, ".config");
        process.env.XDG_DATA_HOME = join(root, ".local", "share");
        const prompts = new MockPrompts();
        let enabled = false;
        const calls: string[][] = [];

        const code = await runDoctor({
            cwd: root,
            force: true,
            prompts,
            deps: {
                detectOmpBinary: () => ({ path: "/fake/omp", source: "path" }),
                getOmpVersion: () => "17.1.7",
                ensurePluginEntry: async () => {
                    enabled = true;
                    return { ok: true, action: "updated", message: "Enabled", configPath: "" };
                },
                listOmpPlugins: () => [
                    { name: "@eidnara/pi", version: "0.33.0", enabled, path: pluginDir },
                ],
                getOmpSetting: ((_path: string, key: string) =>
                    key === "compaction.enabled" ? true : "off") as never,
                runOmpCommand: (_path, args) => {
                    calls.push(args);
                    if (args[0] === "config" && args[1] === "set") {
                        return { ok: false, stdout: "", stderr: "settings file is read-only" };
                    }
                    if (args[0] === "plugin" && args[1] === "disable") enabled = false;
                    return { ok: true, stdout: agentDir, stderr: "" };
                },
            },
        });

        expect(code).toBe(1);
        expect(calls).toContainEqual(["plugin", "disable", "@eidnara/pi"]);
        const output = prompts.messages.join("\n");
        expect(output).toContain("settings file is read-only");
        expect(output).toContain(
            "Disabled @eidnara/pi again: OMP compaction.enabled could not be turned off",
        );
    });

    it("does not enable @eidnara/pi under --force when OMP is below the minimum", async () => {
        const root = mkdtempSync(join(tmpdir(), "eidnara-omp-doctor-old-host-enable-"));
        roots.push(root);
        const agentDir = join(root, ".omp", "agent");
        const pluginDir = join(root, "plugin");
        const configDir = join(root, ".config", "eidnara");
        mkdirSync(agentDir, { recursive: true });
        mkdirSync(pluginDir, { recursive: true });
        mkdirSync(configDir, { recursive: true });
        writeFileSync(
            join(pluginDir, "package.json"),
            JSON.stringify({ omp: { extensions: ["./dist/index.js"] } }),
        );
        writeFileSync(join(configDir, "eidnara.jsonc"), FOLDING_USER_TIER);
        process.env.HOME = root;
        process.env.PI_CODING_AGENT_DIR = agentDir;
        process.env.XDG_CONFIG_HOME = join(root, ".config");
        process.env.XDG_DATA_HOME = join(root, ".local", "share");
        const prompts = new MockPrompts();

        const code = await runDoctor({
            cwd: root,
            force: true,
            prompts,
            deps: {
                detectOmpBinary: () => ({ path: "/fake/omp", source: "path" }),
                getOmpVersion: () => "17.0.0",
                listOmpPlugins: () => [
                    { name: "@eidnara/pi", version: "0.33.0", enabled: false, path: pluginDir },
                ],
                getOmpSetting: ((_path: string, key: string) =>
                    key === "compaction.enabled" ? false : "off") as never,
                runOmpCommand: () => ({ ok: true, stdout: agentDir, stderr: "" }),
            },
        });

        expect(code).toBe(1);
        const output = prompts.messages.join("\n");
        expect(output).toContain(
            "Leaving @eidnara/pi and OMP native compaction and memory as they are: this OMP is missing a version or older than 17.1.7",
        );
        // The adapter reports a missing binary when it runs; its absence shows it never ran.
        expect(output).not.toContain("OMP binary not found");
        expect(output).not.toContain("Enabled @eidnara/pi");
    });

    it("does not turn off OMP managers under --force when OMP is below the minimum", async () => {
        const root = mkdtempSync(join(tmpdir(), "eidnara-omp-doctor-old-host-"));
        roots.push(root);
        const agentDir = join(root, ".omp", "agent");
        const pluginDir = join(root, "plugin");
        const configDir = join(root, ".config", "eidnara");
        mkdirSync(agentDir, { recursive: true });
        mkdirSync(pluginDir, { recursive: true });
        mkdirSync(configDir, { recursive: true });
        writeFileSync(
            join(pluginDir, "package.json"),
            JSON.stringify({ omp: { extensions: ["./dist/index.js"] } }),
        );
        writeFileSync(join(configDir, "eidnara.jsonc"), FOLDING_USER_TIER);
        process.env.HOME = root;
        process.env.PI_CODING_AGENT_DIR = agentDir;
        process.env.XDG_CONFIG_HOME = join(root, ".config");
        process.env.XDG_DATA_HOME = join(root, ".local", "share");
        const calls: string[][] = [];
        const prompts = new MockPrompts();

        const code = await runDoctor({
            cwd: root,
            force: true,
            prompts,
            deps: {
                detectOmpBinary: () => ({ path: "/fake/omp", source: "path" }),
                getOmpVersion: () => "17.0.0",
                listOmpPlugins: () => [
                    { name: "@eidnara/pi", version: "0.33.0", enabled: true, path: pluginDir },
                ],
                getOmpSetting: ((_path: string, key: string) =>
                    key === "compaction.enabled" ? true : "mnemopi") as never,
                runOmpCommand: (_path, args) => {
                    calls.push(args);
                    return { ok: true, stdout: agentDir, stderr: "" };
                },
            },
        });

        expect(code).toBe(1);
        expect(calls.some((args) => args[0] === "config" && args[1] === "set")).toBe(false);
        expect(prompts.messages.join("\n")).toContain(
            "Leaving @eidnara/pi and OMP native compaction and memory as they are: this OMP is missing a version or older than 17.1.7",
        );
    });

    it("sanitizes the issue title before passing it to gh issue create", async () => {
        const root = mkdtempSync(join(tmpdir(), "eidnara-omp-doctor-title-"));
        roots.push(root);
        process.env.HOME = root;
        process.env.XDG_CONFIG_HOME = join(root, ".config");
        process.env.XDG_DATA_HOME = join(root, ".local", "share");
        const ghCalls: string[][] = [];
        class SubmittingPrompts extends MockPrompts {
            override async confirm(): Promise<boolean> {
                return true;
            }
            override async text(): Promise<string> {
                return "Crash in /home/alice/private token=abc123";
            }
        }
        const prompts = new SubmittingPrompts();

        const code = await runDoctor({
            cwd: root,
            issue: true,
            prompts,
            deps: {
                detectOmpBinary: () => null,
                execFileSync: (() => "") as never,
                spawnSync: ((_command: string, args: string[]) => {
                    ghCalls.push(args);
                    return { status: 0, stdout: "https://github.com/x/1", stderr: "" };
                }) as never,
            },
        });

        expect(code).toBe(0);
        expect(ghCalls).toHaveLength(1);
        const args = ghCalls[0] ?? [];
        const titleArg = args[args.indexOf("--title") + 1] ?? "";
        expect(titleArg).toBe("[omp] Crash in /home/<USER>/private token=<REDACTED:token>");
    });
});

describe("OMP doctor native-manager warnings while Eidnara is off", () => {
    function fixture(sharedConfig: unknown): { root: string; agentDir: string; pluginDir: string } {
        const root = mkdtempSync(join(tmpdir(), "eidnara-omp-doctor-native-"));
        roots.push(root);
        const agentDir = join(root, ".omp", "agent");
        const pluginDir = join(root, "plugin");
        const configDir = join(root, ".config", "eidnara");
        mkdirSync(agentDir, { recursive: true });
        mkdirSync(pluginDir, { recursive: true });
        mkdirSync(configDir, { recursive: true });
        writeFileSync(
            join(pluginDir, "package.json"),
            JSON.stringify({ omp: { extensions: ["./dist/index.js"] } }),
        );
        writeFileSync(join(configDir, "eidnara.jsonc"), JSON.stringify(sharedConfig));
        process.env.HOME = root;
        process.env.PI_CODING_AGENT_DIR = agentDir;
        process.env.XDG_CONFIG_HOME = join(root, ".config");
        process.env.XDG_DATA_HOME = join(root, ".local", "share");
        delete process.env.PI_CONFIG_FILES;
        return { root, agentDir, pluginDir };
    }

    function ompDeps(
        agentDir: string,
        pluginDir: string,
        settings: Record<string, boolean | string | null>,
        calls: string[][],
    ) {
        return {
            detectOmpBinary: () => ({ path: "/fake/omp", source: "path" as const }),
            getOmpVersion: () => "17.1.7",
            listOmpPlugins: () => [
                { name: "@eidnara/pi", version: "0.33.0", enabled: true, path: pluginDir },
            ],
            getOmpSetting: ((_path: string, key: string) => settings[key] ?? null) as never,
            runOmpCommand: (_path: string, args: string[]) => {
                calls.push(args);
                return { ok: true, stdout: agentDir, stderr: "" };
            },
        };
    }

    const configSets = (calls: string[][]) =>
        calls.filter((args) => args[0] === "config" && args[1] === "set");

    it("names the manual commands for OMP compaction and memory, and --force changes neither", async () => {
        const { root, agentDir, pluginDir } = fixture({ enabled: false });
        const calls: string[][] = [];
        const deps = ompDeps(
            agentDir,
            pluginDir,
            {
                "compaction.enabled": false,
                "compaction.strategy": "snapcompact",
                "memory.backend": "off",
            },
            calls,
        );

        const checked = new MockPrompts();
        expect(await runDoctor({ cwd: root, prompts: checked, deps })).toBe(0);
        expect(checked.messages).toContain(
            "warn:WARN No compaction manager is active: OMP has compaction.enabled=false and Eidnara compaction is off in the shared config; to turn OMP native compaction back on, run `omp config set compaction.enabled true`",
        );
        expect(checked.messages).toContain(
            "warn:WARN No automatic memory is active: OMP memory.backend=off and Eidnara memory is off in the shared config; to turn an OMP backend back on, run `omp config set memory.backend <backend>`",
        );
        expect(checked.messages.join("\n")).not.toContain("PASS OMP native compaction is disabled");

        const forced = new MockPrompts();
        expect(await runDoctor({ cwd: root, force: true, prompts: forced, deps })).toBe(0);
        expect(configSets(calls)).toEqual([]);
    });

    it("names the OMP config file that can override the global command", async () => {
        const { root, agentDir, pluginDir } = fixture({ enabled: false });
        const overlay = join(root, "overlay.yml");
        process.env.PI_CONFIG_FILES = overlay;
        const calls: string[][] = [];
        const prompts = new MockPrompts();

        await runDoctor({
            cwd: root,
            prompts,
            deps: ompDeps(
                agentDir,
                pluginDir,
                {
                    "compaction.enabled": false,
                    "compaction.strategy": "snapcompact",
                    "memory.backend": "mnemopi",
                },
                calls,
            ),
        });

        expect(prompts.messages).toContain(
            `warn:WARN No compaction manager is active: OMP has compaction.enabled=false and Eidnara compaction is off in the shared config; to turn OMP native compaction back on, run \`omp config set compaction.enabled true\`, which writes the global OMP config; when the value stays off, change it in ${overlay}`,
        );
    });

    it("treats compaction.strategy=off as no native compaction even with compaction.enabled=true", async () => {
        const { root, agentDir, pluginDir } = fixture({
            history_summarizer: { model: "anthropic/claude-haiku-4-5" },
            compaction: { enabled: false },
        });
        const run = async (strategy: string | null, enabled: boolean) => {
            const prompts = new MockPrompts();
            await runDoctor({
                cwd: root,
                prompts,
                deps: ompDeps(
                    agentDir,
                    pluginDir,
                    {
                        "compaction.enabled": enabled,
                        "compaction.strategy": strategy,
                        "memory.backend": "off",
                    },
                    [],
                ),
            });
            return prompts.messages;
        };

        const strategyOff = await run("off", true);
        expect(strategyOff).toContain(
            "warn:WARN No compaction manager is active: OMP has compaction.strategy=off and Eidnara compaction is off in the shared config; to turn OMP native compaction back on, run `omp config set compaction.strategy <strategy>`, choosing a strategy other than off",
        );
        expect(strategyOff.join("\n")).not.toContain("stays enabled");

        const bothOff = await run("off", false);
        expect(bothOff).toContain(
            "warn:WARN No compaction manager is active: OMP has compaction.enabled=false and compaction.strategy=off and Eidnara compaction is off in the shared config; to turn OMP native compaction back on, run `omp config set compaction.enabled true` and `omp config set compaction.strategy <strategy>`, choosing a strategy other than off",
        );

        const unreadable = await run(null, true);
        expect(unreadable).toContain(
            "warn:WARN Could not read OMP compaction.strategy, so doctor cannot tell whether OMP native compaction runs while Eidnara compaction is off",
        );
        expect(unreadable.join("\n")).not.toContain("stays enabled");

        const active = await run("snapcompact", true);
        expect(active).toContain(
            "success:PASS OMP native compaction stays enabled because Eidnara compaction is off in the shared config (compaction.strategy=snapcompact)",
        );
        expect(active.join("\n")).not.toContain("No compaction manager is active");
    });

    it.each([
        false,
        true,
    ])("reports OMP compaction.enabled=%p as unknown when the shared config does not load", async (enabled) => {
        const { root, agentDir, pluginDir } = fixture({
            history_summarizer: { model: "anthropic/claude-haiku-4-5" },
            compaction: { enabled: "true" },
        });
        const calls: string[][] = [];
        const prompts = new MockPrompts();

        const code = await runDoctor({
            cwd: root,
            force: true,
            prompts,
            deps: ompDeps(
                agentDir,
                pluginDir,
                {
                    "compaction.enabled": enabled,
                    "compaction.strategy": "snapcompact",
                    "memory.backend": "off",
                },
                calls,
            ),
        });

        expect(code).toBe(1);
        const output = prompts.messages.join("\n");
        expect(output).toContain(
            `error:FAIL The shared Eidnara config does not load, so doctor cannot tell whether OMP compaction.enabled=${enabled} conflicts with Eidnara or leaves no compaction manager: `,
        );
        expect(output).not.toContain("No compaction manager is active");
        expect(output).not.toContain("stays enabled");
        expect(output).not.toContain("No automatic memory is active");
        expect(configSets(calls)).toEqual([]);
    });

    it("reports an unknown project config key as a failed check and still warns about OMP compaction", async () => {
        const { root, agentDir, pluginDir } = fixture({ enabled: false });
        mkdirSync(join(root, ".eidnara"), { recursive: true });
        writeFileSync(join(root, ".eidnara", "eidnara.jsonc"), JSON.stringify({ memroy: true }));
        const prompts = new MockPrompts();

        const code = await runDoctor({
            cwd: root,
            prompts,
            deps: ompDeps(
                agentDir,
                pluginDir,
                {
                    "compaction.enabled": false,
                    "compaction.strategy": "snapcompact",
                    "memory.backend": "mnemopi",
                },
                [],
            ),
        });

        expect(code).toBe(1);
        const output = prompts.messages.join("\n");
        expect(output).toContain("error:FAIL Unknown Eidnara configuration key");
        expect(output).not.toContain("Eidnara runtime config loads successfully");
        expect(output).toContain(
            "warn:WARN No compaction manager is active: OMP has compaction.enabled=false",
        );
    });
});
