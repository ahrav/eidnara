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
import { OMP_UNSUPPORTED } from "../lib/omp-helpers";
import type { PromptIO, PromptSpinner, SelectOption } from "../lib/prompts";
import { EXPLICIT_CONNECTION_STORAGE, observeDaemonStorage } from "./daemon";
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
    it("prints a running daemon's storage check", async () => {
        const root = mkdtempSync(join(tmpdir(), "eidnara-omp-doctor-"));
        roots.push(root);
        const agentDir = join(root, ".omp", "agent");
        mkdirSync(agentDir, { recursive: true });
        mkdirSync(join(root, ".config", "eidnara"), { recursive: true });
        const userConfig = join(root, ".config", "eidnara", "eidnara.jsonc");
        writeFileSync(userConfig, FOLDING_USER_TIER);
        process.env.HOME = root;
        process.env.PI_CODING_AGENT_DIR = agentDir;
        process.env.XDG_CONFIG_HOME = join(root, ".config");
        process.env.XDG_DATA_HOME = join(root, ".local", "share");
        const run = async (daemon: unknown) => {
            const prompts = new MockPrompts();
            let reads = 0;
            const code = await runDoctor({
                cwd: root,
                prompts,
                deps: {
                    detectOmpBinary: () => ({ path: "/fake/omp", source: "path" }),
                    getOmpVersion: () => "17.1.7",
                    getOmpSetting: ((_path: string, key: string) =>
                        key === "compaction.enabled" ? false : "off") as never,
                },
                daemonStorage: observeDaemonStorage(async () => {
                    reads += 1;
                    return daemon as never;
                }),
            });
            const output = prompts.messages.join("\n");
            return {
                code,
                output,
                reads,
                summary: output.match(/Summary: PASS \d+ \/ WARN \d+ \/ FAIL \d+/)?.[0],
            };
        };
        const storage = (status: string, reason: string, remediation: string | null) => ({
            state: "running",
            checks: [{ id: "readiness.storage", status, reason, remediation }],
        });
        const failingLine =
            "error:FAIL Daemon check readiness.storage: fail (storage_unavailable) remediation=inspect_storage";

        const stopped = await run({ state: "stopped", checks: [] });
        const healthy = await run(storage("pass", "healthy", null));
        const failing = await run(storage("fail", "storage_unavailable", "inspect_storage"));

        expect(stopped.code).toBe(1);
        expect(stopped.output).not.toContain("Daemon check");
        expect(healthy.code).toBe(1);
        expect(healthy.output).toContain(
            "success:PASS Daemon check readiness.storage: pass (healthy)",
        );
        const passes = (summary: string | undefined) => Number(summary?.match(/PASS (\d+)/)?.[1]);
        expect(passes(healthy.summary)).toBe(passes(stopped.summary) + 1);
        expect(failing.code).toBe(1);
        expect(failing.output).toContain(failingLine);
        expect(failing.summary).toEndWith("FAIL 2");

        writeFileSync(
            userConfig,
            JSON.stringify({
                ...JSON.parse(FOLDING_USER_TIER),
                host: { connection_file: "/srv/x/connection.json" },
            }),
        );
        const explicit = await run(storage("fail", "storage_unavailable", "inspect_storage"));
        expect(explicit.reads).toBe(0);
        expect(explicit.output).toContain(`info:INFO ${EXPLICIT_CONNECTION_STORAGE.message}`);
        expect(explicit.code).toBe(1);
    });

    it("says that OMP is not supported and names the way back for settings that are off", async () => {
        const root = mkdtempSync(join(tmpdir(), "eidnara-omp-doctor-"));
        roots.push(root);
        const configDir = join(root, ".config", "eidnara");
        mkdirSync(configDir, { recursive: true });
        writeFileSync(join(configDir, "eidnara.jsonc"), FOLDING_USER_TIER);
        process.env.HOME = root;
        process.env.PI_CODING_AGENT_DIR = join(root, ".omp", "agent");
        process.env.XDG_CONFIG_HOME = join(root, ".config");
        process.env.XDG_DATA_HOME = join(root, ".local", "share");
        const run = async (compaction: boolean, memory: string) => {
            const prompts = new MockPrompts();
            const code = await runDoctor({
                cwd: root,
                prompts,
                deps: {
                    detectOmpBinary: () => ({ path: "/fake/omp", source: "path" }),
                    getOmpVersion: () => "17.1.7",
                    getOmpSetting: ((_path: string, key: string) =>
                        key === "compaction.enabled" ? compaction : memory) as never,
                },
            });
            return { code, output: prompts.messages.join("\n") };
        };

        const off = await run(false, "off");
        expect(off.code).toBe(1);
        expect(off.output).toContain("OMP 17.1.7 detected");
        expect(off.output).toContain(`error:FAIL ${OMP_UNSUPPORTED}`);
        expect(off.output).toContain("omp config set compaction.enabled true");
        expect(off.output).toContain("omp config set memory.backend");
        expect(off.output).toContain("FAIL 1");

        const on = await run(true, "mnemopi");
        expect(on.code).toBe(1);
        expect(on.output).toContain(`error:FAIL ${OMP_UNSUPPORTED}`);
        expect(on.output).not.toContain("omp config set");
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
                    getOmpSetting: ((_path: string, key: string) =>
                        key === "compaction.enabled" ? false : "off") as never,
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
                        getOmpSetting: ((_path: string, key: string) =>
                            key === "compaction.enabled" ? false : "off") as never,
                    },
                });
            } finally {
                homedirSpy.mockRestore();
                userInfoSpy.mockRestore();
            }

            expect(code).toBe(1);
            const output = prompts.messages.join("\n");
            expect(output).toContain("OMP 17.1.7 detected");
            expect(output).toContain("FAIL OMP user-level paths are unavailable");
            expect(output).toContain("FAIL 3");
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
                getOmpSetting: ((_path: string, key: string) =>
                    key === "compaction.enabled" ? false : "off") as never,
            },
        });

        expect(code).toBe(1);
        expect(prompts.messages.join("\n")).toContain(
            `FAIL Pi-compatible runtime log ${logDir} exists but could not be read: not a regular file`,
        );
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

    it("fails when the project config is malformed even though the loader recovers", async () => {
        const root = mkdtempSync(join(tmpdir(), "eidnara-omp-doctor-project-bad-"));
        roots.push(root);
        const agentDir = join(root, ".omp", "agent");
        const configDir = join(root, ".config", "eidnara");
        mkdirSync(agentDir, { recursive: true });
        mkdirSync(configDir, { recursive: true });
        mkdirSync(join(root, ".eidnara"), { recursive: true });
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
                getOmpSetting: ((_path: string, key: string) =>
                    key === "compaction.enabled" ? false : "off") as never,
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

    it("reports history_summarizer dumps for recent OMP sessions", async () => {
        const root = mkdtempSync(join(tmpdir(), "eidnara-omp-doctor-dumps-"));
        roots.push(root);
        const agentDir = join(root, ".omp", "agent");
        const configDir = join(root, ".config", "eidnara");
        const project = join(root, "project");
        mkdirSync(agentDir, { recursive: true });
        mkdirSync(configDir, { recursive: true });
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
                getOmpSetting: ((_path: string, key: string) =>
                    key === "compaction.enabled" ? false : "off") as never,
            },
        });

        expect(code).toBe(1);
        const output = prompts.messages.join("\n");
        expect(output).toContain("HistorySummarizer debug dumps: 1 file(s) across 1 project(s)");
        expect(output).toContain(`[${project}] 1 file(s)`);
        expect(output).toContain("dump-001.xml");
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
