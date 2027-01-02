import { afterEach, describe, expect, it, mock, setDefaultTimeout, spyOn } from "bun:test";
import { execFileSync } from "node:child_process";
import {
    chmodSync,
    existsSync,
    mkdirSync,
    mkdtempSync,
    readdirSync,
    readFileSync,
    readlinkSync,
    realpathSync,
    rmSync,
    symlinkSync,
    writeFileSync,
} from "node:fs";
import os, { tmpdir } from "node:os";
import { join } from "node:path";
import { pathToFileURL } from "node:url";
import { loadPluginConfigDetailed } from "@eidnara/opencode/config";
import { EidnaraConfigSchema } from "@eidnara/opencode/config/schema/eidnara";
import { shownSettings } from "@eidnara/opencode/config/schema/shown-settings";
import {
    __resetProjectIdentityForTests,
    __setProjectIdentityTestHooks,
} from "@eidnara/opencode/features/context/project-identity";
import { anyRelease } from "@eidnara/opencode/shared/harness-closure-fit";
import * as hostLifecycle from "@eidnara/opencode/shared/host-lifecycle";
import { managedSubtreePath } from "@eidnara/opencode/shared/host-lifecycle/paths";
import { MEMORY_EXTRACTION_WAITS_NOTICE } from "@eidnara/opencode/shared/memory-capture";
import { pinnedReleases } from "@eidnara/opencode/shared/runner-notice";
import { lockedHarnessClosures } from "@eidnara/opencode/shared/runner-offer";
import { CAPTURE_QUEUE } from "@eidnara/opencode/testing/capture-queue-block";
import { checkoutTree, OWN_PROJECT_SENTENCE } from "@eidnara/opencode/testing/checkout-tree";
import { plain } from "@eidnara/opencode/testing/plain";
import {
    asSupportedMachine,
    asUnsupportedMachine,
} from "@eidnara/opencode/testing/unsupported-machine";
import { loadPiConfig } from "@eidnara/pi/config";
import { parse as parseJsonc } from "comment-json";
import productionInputs from "../../../../release/production-inputs.lock.json";
import { expectStoreFromBefore } from "../lib/__tests__/store-from-before";
import { NO_SETTINGS } from "../lib/configuration-tier";
import type { PiDiagnosticReport } from "../lib/diagnostics-pi";
import * as piHelpers from "../lib/pi-helpers";
import { installedPiPackage, PI_MINIMUM_VERSION } from "../lib/pi-helpers";
import { isRunnersPlatform } from "../lib/pi-runner";
import type { PromptIO, PromptSpinner, SelectOption } from "../lib/prompts";
import { EXPLICIT_CONNECTION_STORAGE, observeDaemonStorage } from "./daemon";
import { type RunDoctorOptions, runDoctor as runDoctorHere } from "./doctor-pi";

/** Reads no daemon, so no test depends on the install of this machine. A test of the daemon's line passes its own `daemonStorage`. */
const runDoctor: typeof runDoctorHere = (options) =>
    runDoctorHere({ daemonStorage: async () => undefined, ...options });

setDefaultTimeout(30_000);

const tempRoots: string[] = [];
const originalHome = process.env.HOME;
const originalPiDir = process.env.PI_CODING_AGENT_DIR;
const originalDataHome = process.env.XDG_DATA_HOME;
const originalConfigHome = process.env.XDG_CONFIG_HOME;
const originalLogPath = process.env.EIDNARA_LOG_PATH;

function makeTempRoot(prefix = "eidnara-pi-doctor-"): string {
    const path = mkdtempSync(join(tmpdir(), prefix));
    tempRoots.push(path);
    return path;
}

class MockPrompts implements PromptIO {
    readonly messages: string[] = [];
    readonly asked: Array<{ message: string; defaultYes: boolean | undefined }> = [];
    private readonly texts: string[];
    private readonly confirms: boolean[];

    constructor(options: { texts?: string[]; confirms?: boolean[] } = {}) {
        this.texts = [...(options.texts ?? [])];
        this.confirms = [...(options.confirms ?? [])];
    }

    readonly log = {
        info: (message: string) => this.messages.push(`info:${message}`),
        success: (message: string) => this.messages.push(`success:${message}`),
        warn: (message: string) => this.messages.push(`warn:${message}`),
        message: (message: string) => this.messages.push(`message:${message}`),
    };

    intro(message: string): void {
        this.messages.push(`intro:${message}`);
    }

    outro(message: string): void {
        this.messages.push(`outro:${message}`);
    }

    note(message: string, title?: string): void {
        this.messages.push(`note:${title ?? ""}:${message}`);
    }

    spinner(): PromptSpinner {
        return {
            start: (message: string) => this.messages.push(`spinner-start:${message}`),
            stop: (message: string) => this.messages.push(`spinner-stop:${message}`),
        };
    }

    async confirm(message: string, defaultYes?: boolean): Promise<boolean> {
        this.asked.push({ message, defaultYes });
        return this.confirms.shift() ?? false;
    }

    async text(_message: string, options = {}): Promise<string> {
        return this.texts.shift() ?? options.initialValue ?? "mock text";
    }

    async selectOne(_message: string, options: SelectOption[]): Promise<string> {
        return options.find((option) => option.recommended)?.value ?? options[0].value;
    }
}

function setEnv(root: string, cwd: string): string {
    process.env.HOME = root;
    process.env.PI_CODING_AGENT_DIR = join(root, ".pi", "agent");
    process.env.XDG_DATA_HOME = join(root, ".local", "share");
    process.env.XDG_CONFIG_HOME = join(root, ".config");
    // The default is one place for every process of this user, so a doctor would read the log of the machine.
    process.env.EIDNARA_LOG_PATH = join(root, "eidnara.log");
    mkdirSync(process.env.PI_CODING_AGENT_DIR, { recursive: true });
    mkdirSync(join(process.env.XDG_CONFIG_HOME, "eidnara"), { recursive: true });
    mkdirSync(join(cwd, ".eidnara"), { recursive: true });
    return process.env.PI_CODING_AGENT_DIR;
}

/** Where `pi install` finds the package a user installed, relative to the settings file as it writes it. */
const INSTALLED_ENTRY = "../../eidnara-install/node_modules/@eidnara/pi";

function installPiPackage(agentDir: string): void {
    const dir = join(agentDir, INSTALLED_ENTRY);
    mkdirSync(dir, { recursive: true });
    writeFileSync(join(dir, "package.json"), JSON.stringify({ name: "@eidnara/pi" }));
}

function writeHealthyFiles(agentDir: string, cwd: string): void {
    installPiPackage(agentDir);
    writeFileSync(
        join(agentDir, "settings.json"),
        JSON.stringify({
            packages: [INSTALLED_ENTRY, "npm:other-pi-extension"],
        }),
    );
    const configHome = process.env.XDG_CONFIG_HOME ?? join(process.env.HOME ?? "", ".config");
    writeFileSync(join(configHome, "eidnara", "eidnara.jsonc"), JSON.stringify({ enabled: true }));
    writeFileSync(join(cwd, ".eidnara", "eidnara.jsonc"), JSON.stringify({ enabled: true }));
}

function baseOptions(root: string, cwd: string, prompts: MockPrompts): RunDoctorOptions {
    return {
        cwd,
        prompts,
        deps: {
            detectPiBinary: () => ({
                path: join(root, ".pi", "bin", "pi"),
                source: "home",
            }),
            getPiVersion: () => "1.10.0",
            // The package that `writeHealthyFiles` lays under `root`, or where it laid none the one that `--force` registers.
            installedPiPackage: () => {
                const laid = join(root, "eidnara-install", "node_modules", "@eidnara", "pi");
                return existsSync(laid) ? laid : installedPiPackage();
            },
            runner: {
                whyNotPinned: () => undefined,
                root: () => ({ root: process.env.XDG_DATA_HOME ?? root }),
                fetchedPi: () => undefined,
            },
            now: () => new Date("2026-04-28T12:34:56Z"),
            reportDirectory: () => cwd,
            execFileSync: () => {
                throw new Error("gh unavailable");
            },
            spawnSync: () => ({ status: 1, stdout: "", stderr: "not expected" }) as never,
        },
    };
}

afterEach(() => {
    if (originalHome === undefined) delete process.env.HOME;
    else process.env.HOME = originalHome;
    if (originalPiDir === undefined) delete process.env.PI_CODING_AGENT_DIR;
    else process.env.PI_CODING_AGENT_DIR = originalPiDir;
    if (originalDataHome === undefined) delete process.env.XDG_DATA_HOME;
    else process.env.XDG_DATA_HOME = originalDataHome;
    if (originalConfigHome === undefined) delete process.env.XDG_CONFIG_HOME;
    else process.env.XDG_CONFIG_HOME = originalConfigHome;
    if (originalLogPath === undefined) delete process.env.EIDNARA_LOG_PATH;
    else process.env.EIDNARA_LOG_PATH = originalLogPath;

    for (const path of tempRoots.splice(0)) {
        rmSync(path, { recursive: true, force: true });
    }
});

describe("Pi doctor", () => {
    const storageResult = (status: string, reason: string, remediation: string | null) =>
        ({
            state: "running",
            checks: [{ id: "readiness.storage", status, reason, remediation }],
        }) as never;
    const FAILING_STORAGE_LINE =
        "FAIL Daemon check readiness.storage: fail (storage_unavailable) remediation=inspect_storage";

    async function runCapturing(options: RunDoctorOptions & { prompts: MockPrompts }) {
        const stderr: string[] = [];
        const originalConsoleError = console.error;
        console.error = (...args: unknown[]) => {
            stderr.push(args.map(String).join(" "));
        };
        try {
            const code = await runDoctor(options);
            const output = [...options.prompts.messages, ...stderr].join("\n");
            const summaries = output.match(/Summary: PASS \d+ \/ WARN \d+ \/ FAIL \d+/g) ?? [];
            return { code, output, summary: summaries.at(-1) };
        } finally {
            console.error = originalConsoleError;
        }
    }

    it("prints a running daemon's storage check and exits 1 when it fails", async () => {
        const root = makeTempRoot();
        const cwd = makeTempRoot("eidnara-pi-doctor-cwd-");
        const agentDir = setEnv(root, cwd);
        writeHealthyFiles(agentDir, cwd);
        const run = (daemon: unknown) => {
            const prompts = new MockPrompts();
            return runCapturing({
                ...baseOptions(root, cwd, prompts),
                prompts,
                daemonStorage: observeDaemonStorage(async () => daemon as never),
            });
        };

        const stopped = await run({
            state: "stopped",
            reason: "not_running",
            remediation: "run_daemon_start",
            checks: [],
        });
        const refused = await run({
            state: "unavailable",
            reason: "data_dir_insecure",
            remediation: "secure_data_directory",
            obstacle: "What its step knew.",
            checks: [],
        });
        const healthy = await run(storageResult("pass", "healthy", null));
        // The package beside this command is the plugin's too, unless the plugin finds another that is whole.
        const refusal = spyOn(hostLifecycle, "payloadRefusal");
        const damaged = async (ofPlugin: "native_payload_missing" | undefined) => {
            refusal.mockReturnValue(ofPlugin);
            return await run({
                state: "stopped",
                reason: "native_payload_invalid",
                remediation: "reinstall_eidnara",
                checks: [],
            });
        };
        try {
            const shared = await damaged("native_payload_missing");
            expect(shared.code).toBe(1);
            expect(shared.output).toContain(
                "FAIL The daemon package that the plugin needs is missing or damaged",
            );
            const own = await damaged(undefined);
            expect(own.code).toBe(0);
            expect(own.output).toContain("WARN The package beside this command cannot be used");
            const plugin = join(agentDir, INSTALLED_ENTRY);
            // Pi can leave the extension of an entry with a filter off, so that entry is not asked.
            writeFileSync(
                join(agentDir, "settings.json"),
                JSON.stringify({ packages: [{ source: INSTALLED_ENTRY, extensions: [] }] }),
            );
            const filtered = await damaged("native_payload_missing");
            expect(filtered.code).toBe(0);
            expect(filtered.output).toContain(
                "WARN The package beside this command cannot be used",
            );
            expect(refusal.mock.calls).toEqual([[plugin], [plugin]]);
        } finally {
            refusal.mockRestore();
            writeHealthyFiles(agentDir, cwd);
        }
        const failing = await run(storageResult("fail", "storage_unavailable", "inspect_storage"));

        expect(stopped.code).toBe(0);
        expect(stopped.output).toContain("INFO Daemon stopped (not_running).");
        expect(refused.code).toBe(1);
        expect(refused.output).toContain(
            "FAIL No daemon can start (data_dir_insecure). What its step knew. Remediation: secure_data_directory.",
        );
        expect(healthy.code).toBe(0);
        expect(healthy.output).toContain("PASS Daemon check readiness.storage: pass (healthy)");
        const passes = (summary: string | undefined) => Number(summary?.match(/PASS (\d+)/)?.[1]);
        expect(passes(healthy.summary)).toBe(passes(stopped.summary) + 1);
        expect(failing.code).toBe(1);
        expect(failing.output).toContain(FAILING_STORAGE_LINE);
        expect(failing.summary).toEndWith("FAIL 1");
    });

    it("warns that the last summary failed and names the model where the configured chain is the failed one", async () => {
        const root = makeTempRoot();
        const cwd = makeTempRoot("eidnara-pi-doctor-cwd-");
        writeHealthyFiles(setEnv(root, cwd), cwd);
        const summarizer_failures = {
            pi: {
                // SHA-256 of ["openai/gpt-6"].
                model_chain_digest:
                    "e4708b8fe36353b965837d65e33d47fea0197e1adaa7e4cb13399c806f8c7a9f",
                models: [{ position: 1, cause: "credential_missing" }],
            },
        };
        const run = (
            model: string,
            config = JSON.stringify({ enabled: true, history_summarizer: { model } }),
        ) => {
            const configHome = process.env.XDG_CONFIG_HOME ?? join(root, ".config");
            writeFileSync(join(configHome, "eidnara", "eidnara.jsonc"), config);
            const prompts = new MockPrompts();
            return runCapturing({
                ...baseOptions(root, cwd, prompts),
                prompts,
                daemonStorage: observeDaemonStorage(async () => ({
                    ...(storageResult(
                        "pass",
                        "healthy",
                        null,
                    ) as object as hostLifecycle.DaemonResultV1),
                    summarizer_failures,
                })),
            });
        };
        const failed = await run("openai/gpt-6");
        expect(failed.output).toContain(
            "WARN The last try to summarize a session of Pi failed. The daemon could not call `openai/gpt-6`: it has no credential for the provider, or another one than this session, or this session did not call the provider at its own address.",
        );
        expect(failed.code).toBe(0);
        const { output } = await run("anthropic/claude-haiku-4-5");
        expect(output).toContain(
            "The daemon could not call the first model of your summarizer's chain: it has no credential for the provider, or another one than this session, or this session did not call the provider at its own address.",
        );
        expect(output).not.toContain("call `anthropic");
        const broken = await run("", '{ "history_summarizer": { "model": ');
        expect(broken.output).toContain(
            "Your configuration cannot be read, so its models are not named here. The daemon could not call the first model",
        );
    });

    it("ends by sending to the warnings where one stands", async () => {
        const root = makeTempRoot();
        const cwd = makeTempRoot("eidnara-pi-doctor-cwd-");
        writeHealthyFiles(setEnv(root, cwd), cwd);
        writeFileSync(join(cwd, ".eidnara", "eidnara.jsonc"), "{}\n");
        const user = join(process.env.XDG_CONFIG_HOME ?? "", "eidnara", "eidnara.jsonc");
        writeFileSync(user, '{ "history_summarizer": { "model": "openai/gpt-6" } }\n');
        const healthy = storageResult("pass", "healthy", null) as object;
        const run = async (more: object, force = false) => {
            const prompts = new MockPrompts();
            const daemonStorage = observeDaemonStorage(
                async () => ({ ...healthy, ...more }) as never,
            );
            const { summary } = await runCapturing({
                ...baseOptions(root, cwd, prompts),
                prompts,
                daemonStorage,
                force,
            });
            return [summary?.split(" / ").slice(1).join(" "), prompts.messages.at(-1)];
        };
        expect(await run({})).toEqual(["WARN 0 FAIL 0", "outro:Doctor complete"]);
        const models = [{ position: 1, cause: "credential_refused" }];
        const more = {
            open_files: { limit: 700, needed: 864 },
            summarizer_failures: { pi: { model_chain_digest: "0", models } },
        };
        expect(await run(more)).toEqual([
            "WARN 2 FAIL 0",
            "outro:Nothing failed, but 2 warnings stand above. Look for WARN.",
        ]);
        expect(await run(more, true)).toEqual(await run(more));
        expect((await run({}, true))[1]).toBe("outro:Doctor repair complete");
    });

    it("the_doctor_warns_where_messages_wait_behind_failed_tries", async () => {
        const root = makeTempRoot();
        const cwd = makeTempRoot("eidnara-pi-doctor-cwd-");
        writeHealthyFiles(setEnv(root, cwd), cwd);
        writeFileSync(join(cwd, ".eidnara", "eidnara.jsonc"), "{}\n");
        const user = join(process.env.XDG_CONFIG_HOME ?? "", "eidnara", "eidnara.jsonc");
        const history_summarizer = { model: "openai/gpt-6" };
        writeFileSync(user, JSON.stringify({ history_summarizer }));
        const healthy = storageResult("pass", "healthy", null) as object;
        const run = async (more: object) => {
            const prompts = new MockPrompts();
            await runCapturing({
                ...baseOptions(root, cwd, prompts),
                prompts,
                daemonStorage: observeDaemonStorage(async () => ({ ...healthy, ...more }) as never),
            });
            return [
                ...prompts.messages.filter(
                    (line) => line.includes("WARN ") && !/Summary/.test(line),
                ),
                prompts.messages.at(-1),
            ];
        };
        const failing = { memory_capture: { ...CAPTURE_QUEUE, retrying: 2, paused: 1 } };
        expect(await run(failing)).toEqual([
            expect.stringMatching(
                /WARN 3 messages on this data root were tried and still wait to be read for memory;/,
            ),
            "outro:Nothing failed, but 1 warning stands above. Look for WARN.",
        ]);
        const praise = ["outro:Doctor complete"];
        expect(await run({})).toEqual(praise);
        expect(await run({ memory_capture: { ...CAPTURE_QUEUE, waiting: 4 } })).toEqual(praise);
        const host = { connection_file: "/srv/x/connection.json" };
        writeFileSync(user, JSON.stringify({ history_summarizer, host }));
        expect(await run(failing)).toEqual(praise);
    });

    it("a_store_from_before_is_named_with_its_place_and_day", async () => {
        const root = makeTempRoot();
        const cwd = makeTempRoot("eidnara-pi-doctor-cwd-");
        writeHealthyFiles(setEnv(root, cwd), cwd);
        let output = "";
        const run = async (more: Partial<RunDoctorOptions> = {}) => {
            const prompts = new MockPrompts();
            const options = { ...baseOptions(root, cwd, prompts), prompts, ...more };
            ({ output } = await runCapturing(options));
            return output
                .split("\n")
                .flatMap((line) => line.split(/INFO (?=A store from)/)[1] ?? []);
        };
        await expectStoreFromBefore(process.env.XDG_DATA_HOME ?? "", run);
        const told = (status: string) => ({
            daemonStorage: observeDaemonStorage(async () =>
                storageResult(status, "storage_unavailable", "inspect_storage"),
            ),
        });
        expect(await run(told("warn"))).toHaveLength(1);
        expect(await run(told("fail"))).toEqual([]);
        expect(output).toContain(FAILING_STORAGE_LINE);
        const user = join(process.env.XDG_CONFIG_HOME ?? "", "eidnara", "eidnara.jsonc");
        writeFileSync(
            user,
            JSON.stringify({ host: { connection_file: "/srv/x/connection.json" } }),
        );
        expect(await run()).toEqual([]);
        writeFileSync(user, JSON.stringify({ no_such_key: 1 }));
        expect(await run()).toEqual([]);
        expect(output).toContain('Unknown Eidnara configuration key "no_such_key"');
    });

    it("warns that the daemon may open too few files", async () => {
        const root = makeTempRoot();
        const cwd = makeTempRoot("eidnara-pi-doctor-cwd-");
        writeHealthyFiles(setEnv(root, cwd), cwd);
        const run = (open_files?: hostLifecycle.DaemonResultV1["open_files"]) => {
            const prompts = new MockPrompts();
            return runCapturing({
                ...baseOptions(root, cwd, prompts),
                prompts,
                daemonStorage: observeDaemonStorage(async () => ({
                    ...(storageResult(
                        "pass",
                        "healthy",
                        null,
                    ) as object as hostLifecycle.DaemonResultV1),
                    ...(open_files === undefined ? {} : { open_files }),
                })),
            });
        };
        const short = await run({ limit: 700, needed: 864 });
        expect(short.output).toContain(
            "WARN The daemon may open 700 files at once and needs 864 to serve every session",
        );
        expect(short.code).toBe(0);
        expect((await run()).output).not.toContain("files at once");
    });

    it("keeps one storage observation through a --force repair and its recheck", async () => {
        const root = makeTempRoot();
        const cwd = makeTempRoot("eidnara-pi-doctor-cwd-");
        const agentDir = setEnv(root, cwd);
        writeFileSync(join(agentDir, "settings.json"), JSON.stringify({ packages: [] }));
        writeFileSync(join(cwd, ".eidnara", "eidnara.jsonc"), JSON.stringify({ enabled: true }));
        let reads = 0;
        const prompts = new MockPrompts();

        const run = await runCapturing({
            ...baseOptions(root, cwd, prompts),
            prompts,
            force: true,
            daemonStorage: observeDaemonStorage(async () => {
                reads += 1;
                if (reads > 1) throw new Error("a second observation answers nothing");
                return storageResult("fail", "storage_unavailable", "inspect_storage");
            }),
        });

        expect(reads).toBe(1);
        expect(run.output).toContain(`Added ${installedPiPackage()} to`);
        expect(run.output.split(FAILING_STORAGE_LINE)).toHaveLength(3);
        expect(run.summary).toEndWith("FAIL 1");
        expect(run.code).toBe(1);
    });

    // Rejects a repair that registers the package and writes settings where setup writes none.
    it("repairs nothing on a machine that is not supported, and sends nobody to a repair", async () => {
        const root = makeTempRoot();
        const cwd = makeTempRoot("eidnara-pi-doctor-cwd-");
        const agentDir = setEnv(root, cwd);
        const settings = join(agentDir, "settings.json");
        const text = JSON.stringify({ packages: [join(root, "gone", "@eidnara", "pi")] });
        writeFileSync(settings, text);
        const files = () => readdirSync(root, { recursive: true }).sort();
        const before = files();
        const run = (force: boolean) => {
            const prompts = new MockPrompts();
            return runCapturing({ ...baseOptions(root, cwd, prompts), prompts, force });
        };
        const supported = await run(false).finally(asSupportedMachine());
        expect(supported.output).toContain("doctor --harness pi --force");

        const { code, output } = await run(true).finally(asUnsupportedMachine());
        expect(code).toBe(1);
        expect(output).toContain(
            "Nothing was repaired: no repair makes Eidnara run on this machine.",
        );
        expect(output).not.toContain("--force");
        expect(readFileSync(settings, "utf-8")).toBe(text);
        expect(files()).toEqual(before);

        // Another install of Eidnara, and then a model that the daemon cannot call.
        const older = join(root, "older-install");
        mkdirSync(older);
        writeFileSync(join(older, "package.json"), JSON.stringify({ name: "@eidnara/pi" }));
        writeFileSync(settings, JSON.stringify({ packages: [older] }));
        const own = join(root, ".config", "eidnara", "eidnara.jsonc");
        for (const [summarizer, advice] of [
            [{}, "Run `eidnara setup` and answer"],
            [{ model: "nobody/model" }, "The daemon cannot call nobody/model"],
        ] as const) {
            writeFileSync(own, JSON.stringify({ history_summarizer: summarizer }));
            const control = await run(false).finally(asSupportedMachine());
            expect(control.output).toContain(advice);
            const told = await run(false).finally(asUnsupportedMachine());
            expect(told.output).toContain(`Take it out with \`pi remove ${older}\``);
            expect(told.output).not.toContain("eidnara setup");
        }
    });

    it("asks the plugin that --force registered for its daemon package", async () => {
        const root = makeTempRoot();
        const cwd = makeTempRoot("eidnara-pi-doctor-cwd-");
        const agentDir = setEnv(root, cwd);
        writeFileSync(join(agentDir, "settings.json"), JSON.stringify({ packages: [] }));
        writeFileSync(join(cwd, ".eidnara", "eidnara.jsonc"), JSON.stringify({ enabled: true }));
        const refusal = spyOn(hostLifecycle, "payloadRefusal").mockReturnValue(
            "native_payload_invalid",
        );
        let reads = 0;
        const prompts = new MockPrompts();
        try {
            const run = await runCapturing({
                ...baseOptions(root, cwd, prompts),
                prompts,
                force: true,
                daemonStorage: observeDaemonStorage(async () => {
                    reads += 1;
                    return {
                        state: "stopped",
                        reason: "native_payload_invalid",
                        remediation: "reinstall_eidnara",
                        checks: [],
                    } as never;
                }),
            });

            expect(reads).toBe(1);
            // Ahead of the repair no plugin is registered, so nobody can say which package it finds.
            expect(refusal.mock.calls).toEqual([[installedPiPackage()]]);
            expect(run.output).toContain("WARN The package beside this command cannot be used");
            expect(run.output).toContain(
                "FAIL The daemon package that the plugin needs is missing or damaged (native_payload_invalid)",
            );
            expect(run.summary).toEndWith("FAIL 1");
            expect(run.code).toBe(1);
        } finally {
            refusal.mockRestore();
        }
    });

    it("plans the --force repair from a Pi version read after the daemon observation", async () => {
        const root = makeTempRoot();
        const cwd = makeTempRoot("eidnara-pi-doctor-cwd-");
        const agentDir = setEnv(root, cwd);
        writeFileSync(join(agentDir, "settings.json"), JSON.stringify({ packages: [] }));
        writeFileSync(join(cwd, ".eidnara", "eidnara.jsonc"), JSON.stringify({ enabled: true }));
        let version = "1.10.0";
        const prompts = new MockPrompts();
        const options = baseOptions(root, cwd, prompts);

        const run = await runCapturing({
            ...options,
            prompts,
            force: true,
            deps: { ...options.deps, getPiVersion: () => version },
            daemonStorage: observeDaemonStorage(async () => {
                version = "0.79.0";
                return storageResult("pass", "healthy", null);
            }),
        });

        const settings = parseJsonc(readFileSync(join(agentDir, "settings.json"), "utf-8")) as {
            packages?: string[];
        };
        expect(settings.packages).toEqual([]);
        expect(run.output).toContain("FAIL Leaving Pi packages[] untouched");
        expect(run.code).toBe(1);
    });

    it("skips the managed storage check for an explicit host.connection_file", async () => {
        const root = makeTempRoot();
        const cwd = makeTempRoot("eidnara-pi-doctor-cwd-");
        writeHealthyFiles(setEnv(root, cwd), cwd);
        writeFileSync(
            join(root, ".config", "eidnara", "eidnara.jsonc"),
            JSON.stringify({ enabled: true, host: { connection_file: "/srv/x/connection.json" } }),
        );
        let reads = 0;
        const prompts = new MockPrompts();

        const run = await runCapturing({
            ...baseOptions(root, cwd, prompts),
            prompts,
            daemonStorage: observeDaemonStorage(async () => {
                reads += 1;
                return storageResult("fail", "storage_unavailable", "inspect_storage");
            }),
        });

        expect(reads).toBe(0);
        expect(run.output).toContain(`INFO ${EXPLICIT_CONNECTION_STORAGE.message}`);
        expect(run.output).not.toContain(FAILING_STORAGE_LINE);
        expect(run.code).toBe(0);
    });

    it("says whether pasted blocks can be kept, by the user's file, the project's root and Pi's entry", async () => {
        const root = makeTempRoot();
        const repository = makeTempRoot("eidnara-pi-doctor-cwd-");
        const agentDir = setEnv(root, repository);
        writeHealthyFiles(agentDir, repository);
        mkdirSync(join(repository, ".git"));
        // Pi reads the root's file alone, so nothing of this one counts here; doctor names it as not read.
        const below = join(repository, "src");
        mkdirSync(join(below, ".eidnara"), { recursive: true });
        writeFileSync(join(below, ".eidnara", "eidnara.jsonc"), JSON.stringify({ enabled: false }));
        const off = { history_summarizer: { model: "anthropic/claude-haiku-4-5" } };
        const memory = { pasted_text: { enabled: true } };
        const said = async (user: unknown, project: unknown, cwd: string) => {
            const configHome = join(root, ".config", "eidnara");
            writeFileSync(join(configHome, "eidnara.jsonc"), JSON.stringify(user));
            writeFileSync(join(repository, ".eidnara", "eidnara.jsonc"), JSON.stringify(project));
            const prompts = new MockPrompts();
            await runDoctor(baseOptions(root, cwd, prompts));
            return prompts.messages.filter((message) => message.includes("Pasted blocks"));
        };
        const kept =
            "INFO Pasted blocks, by the files that doctor reads: memory.pasted_text.enabled is true, so fenced blocks of new messages can be kept for search.";
        const none =
            "INFO Pasted blocks, by the files that doctor reads: memory.pasted_text.enabled is true, but new messages give none: ";

        for (const cwd of [repository, below]) {
            expect((await said(off, { memory }, cwd)).join("\n")).toContain(
                "INFO Pasted blocks, by the files that doctor reads: no new one is kept.",
            );
            expect((await said({ ...off, memory }, {}, cwd)).join("\n")).toContain(kept);
            const optedOut = await said({ ...off, memory }, { memory: { enabled: false } }, cwd);
            expect(optedOut.join("\n")).toContain(
                `${none}memory.enabled, memory.auto_promote or memory.auto_capture is false.`,
            );
        }

        const others = { packages: ["npm:other-pi-extension"] };
        writeFileSync(join(agentDir, "settings.json"), JSON.stringify(others));
        expect((await said({ ...off, memory }, {}, repository)).join("\n")).toContain(
            `${none}doctor found no entry in Pi's user settings that loads Eidnara.`,
        );
    });

    it("names the project of a session at the root of the checkout, and none for one that has none", async () => {
        const root = makeTempRoot();
        const tree = checkoutTree();
        tempRoots.push(tree.base);
        setEnv(root, tree.first);
        const named = async (cwd: string) => {
            const prompts = new MockPrompts();
            await runDoctor(baseOptions(root, cwd, prompts));
            expect(plain(prompts.messages.join("\n"))).toContain(
                "Pi Eidnara config loads successfully",
            );
            const lines = prompts.messages.map((message) => message.replace(/^\w+:INFO /, ""));
            const at = lines.findIndex((line) => line.startsWith("Project: "));
            return at < 0 ? [] : lines.slice(at, at + 2);
        };
        const line = (project: string) =>
            `Project: ${project}. Memory is kept under this path; another worktree or clone has its own.`;
        const git = mock((): never => {
            throw new Error("the doctor asked git for a project's identity");
        });
        const hooks = { execFileSync: git as unknown as typeof execFileSync };
        __setProjectIdentityTestHooks(hooks);
        try {
            for (const cwd of [tree.first, tree.below]) {
                const [project, next] = await named(cwd);
                expect(project).toBe(line(tree.first));
                expect(next).not.toMatch(/of its own|A session's memory/);
            }
            expect(await named(tree.belowLinked)).toEqual([
                line(tree.linked),
                OWN_PROJECT_SENTENCE,
            ]);
            // A session in the home directory has no project until the user's file allows one.
            __setProjectIdentityTestHooks({ ...hooks, homeDirectory: () => root });
            expect(await named(root)).toEqual([]);
            const file = join(root, ".config", "eidnara", "eidnara.jsonc");
            writeFileSync(file, JSON.stringify({ allow_home_project: true }));
            expect((await named(root))[0]).toBe(line(realpathSync(root)));
            expect(git).not.toHaveBeenCalled();
        } finally {
            __resetProjectIdentityForTests();
        }
    });

    // Rejects a doctor that warns in every folder, and one that says nothing of a folder without a project.
    it("warns that a session has no project where the project root is the home directory, until the user's file allows one", async () => {
        const root = realpathSync(makeTempRoot());
        const [below, project] = [join(root, "notes"), join(root, "work")];
        for (const made of [join(root, ".git"), below, join(project, ".git")])
            mkdirSync(made, { recursive: true });
        writeHealthyFiles(setEnv(root, root), root);
        // Each directory here goes by the user's file alone, so the counts differ by the warning alone.
        rmSync(join(root, ".eidnara"), { recursive: true });
        const file = join(root, ".config", "eidnara", "eidnara.jsonc");
        const run = async (cwd: string, settings: object | string) => {
            writeFileSync(file, typeof settings === "string" ? settings : JSON.stringify(settings));
            const { output } = await runCapturing(baseOptions(root, cwd, new MockPrompts()));
            const lines = output.split("\n");
            return {
                noProject: lines.filter((line) => line.includes("has no project for a session")),
                project: lines.filter((line) => line.includes("INFO Project: ")).length,
                warned: Number(output.match(/Summary: PASS \d+ \/ WARN (\d+)/)?.[1]),
            };
        };
        __setProjectIdentityTestHooks({ homeDirectory: () => root });
        try {
            const allowed = await run(below, { allow_home_project: true });
            expect(allowed).toMatchObject({ noProject: [], project: 1 });
            for (const cwd of [below, root])
                for (const settings of [{}, { allow_home_project: false }])
                    expect(await run(cwd, settings)).toEqual({
                        noProject: [
                            'warn:WARN Eidnara has no project for a session in this directory: its project root is your home directory, which is a project only where your own file sets "allow_home_project": true.',
                        ],
                        project: 0,
                        warned: allowed.warned + 1,
                    });
            expect(await run(project, {})).toEqual(allowed);
            // The file sets the key and is refused for another one, so the home directory is not the reason.
            const refused = { allow_home_project: true, no_such_key: 1 };
            expect(await run(below, refused)).toMatchObject({ noProject: [], project: 0 });
            // So it is with one that does not parse, which the load takes for a file without a key.
            const cut = '{ "allow_home_project": true "memory": {} }';
            expect(await run(below, cut)).toMatchObject({ noProject: [], project: 0 });
            // The user's file is read whole here, whatever is wrong with a block of it or with the project's file.
            const { noProject } = await run(below, {});
            for (const block of [{ compaction: { enabled: "no" } }, { memory: { enabled: false } }])
                expect(await run(below, block)).toMatchObject({ noProject });
            mkdirSync(join(root, ".eidnara"));
            writeFileSync(join(root, ".eidnara", "eidnara.jsonc"), cut);
            expect(await run(below, {})).toMatchObject({ noProject });
            expect(noProject).toHaveLength(1);
        } finally {
            __resetProjectIdentityForTests();
        }
    });

    it("warns in each pass of a settings file below the root that Pi does not read", async () => {
        const root = makeTempRoot();
        const repository = realpathSync(makeTempRoot("eidnara-pi-doctor-cwd-"));
        writeHealthyFiles(setEnv(root, repository), repository);
        mkdirSync(join(repository, ".git"));
        const below = join(repository, "src");
        mkdirSync(join(below, ".eidnara"), { recursive: true });
        const file = join(below, ".eidnara", "eidnara.jsonc");
        writeFileSync(file, JSON.stringify({ enabled: false }));
        const unread = `warn:WARN ${file} is not read: a Pi session takes a project's settings from ${join(repository, ".eidnara", "eidnara.jsonc")}. Put the setting there.`;
        const run = async (cwd: string) => {
            const prompts = new MockPrompts();
            const code = await runDoctor({ ...baseOptions(root, cwd, prompts), force: true });
            const said = prompts.messages;
            const warned = said.flatMap(
                (line) => line.match(/^message:Summary: .*WARN (\d+)/)?.[1] ?? [],
            );
            return {
                code,
                named: said.filter((line) => line === unread),
                warned: warned.map(Number),
            };
        };
        const atRoot = await run(repository);
        const ranBelow = await run(below);
        expect(atRoot.named).toEqual([]);
        expect(ranBelow.named).toEqual([unread, unread]);
        expect(atRoot.warned).toHaveLength(2);
        expect(ranBelow.warned).toEqual(atRoot.warned.map((count) => count + 1));
        expect(ranBelow.code).toBe(atRoot.code);
        // A path that cannot be resolved behind the look at it ends no run.
        const real = realpathSync.native;
        const resolve = ((path: string) => {
            if (path === file) throw new Error("ENOENT");
            return real(path);
        }) as never;
        const failing = spyOn(realpathSync, "native").mockImplementation(resolve);
        try {
            expect(await run(below)).toEqual(ranBelow);
            expect(failing).toHaveBeenCalledWith(file);
        } finally {
            failing.mockRestore();
        }
    });

    it("warns that messages wait for a summarizer and when they can be dropped, until a model is named", async () => {
        const root = makeTempRoot();
        const cwd = makeTempRoot("eidnara-pi-doctor-cwd-");
        writeHealthyFiles(setEnv(root, cwd), cwd);
        const warned = async () => {
            const prompts = new MockPrompts();
            await runDoctor(baseOptions(root, cwd, prompts));
            return prompts.messages.some((message) =>
                message.includes(
                    `WARN By the files that doctor reads: ${MEMORY_EXTRACTION_WAITS_NOTICE}`,
                ),
            );
        };
        expect(await warned()).toBe(true);
        writeFileSync(
            join(root, ".config", "eidnara", "eidnara.jsonc"),
            JSON.stringify({ history_summarizer: { model: "anthropic/claude-haiku-4-5" } }),
        );
        expect(await warned()).toBe(false);
    });

    // Rejects a `WARN` or a `FAIL` for a switch that the person set.
    it("says that Eidnara is disabled by the user's file, as no warning, and nothing without the key there", async () => {
        const root = makeTempRoot();
        const cwd = makeTempRoot("eidnara-pi-doctor-cwd-");
        writeHealthyFiles(setEnv(root, cwd), cwd);
        mkdirSync(join(cwd, ".git"));
        // A directory whose name clears the line is shown with that escaped.
        const home = join(root, "c\u001b[2K");
        process.env.XDG_CONFIG_HOME = home;
        mkdirSync(join(home, "eidnara"), { recursive: true });
        const user = join(home, "eidnara", "eidnara.jsonc");
        const project = join(cwd, ".eidnara", "eidnara.jsonc");
        // With no capture nothing waits for a model, whichever way `enabled` stands, so no warning on that comes or goes.
        const memory = { auto_capture: false };
        const run = async (ofUser: object, ofProject: object) => {
            writeFileSync(user, JSON.stringify({ memory, ...ofUser }));
            writeFileSync(project, JSON.stringify(ofProject));
            const { output, summary } = await runCapturing(
                baseOptions(root, cwd, new MockPrompts()),
            );
            const lines = output.split("\n").filter((line) => line.includes("is disabled"));
            return { lines, summary };
        };
        const without = await run({}, {});
        expect(without.lines).toEqual([]);
        expect(without.summary).toBeDefined();
        expect(await run({ enabled: true }, {})).toEqual(without);
        expect(await run({ enabled: false }, {})).toEqual({
            lines: [
                `info:INFO Eidnara is disabled (enabled: false in ${user.replace("\u001b", "\\u001b")}): Pi loads none of its tools and commands, and nothing that you type is read for memory.`,
            ],
            summary: without.summary,
        });
        expect((await run({}, { enabled: false })).lines).toEqual([]);
        // No value but the literal is that switch.
        for (const enabled of ["false", 0, null])
            expect([enabled, (await run({ enabled }, {})).lines]).toEqual([enabled, []]);
    });

    it("names each file that turns a memory switch off, and the switch", async () => {
        const root = makeTempRoot();
        // A repository can hold a directory whose name moves the cursor.
        const cwd = join(makeTempRoot("eidnara-pi-doctor-cwd-"), "pr\u001b[2K");
        writeHealthyFiles(setEnv(root, cwd), cwd);
        mkdirSync(join(cwd, ".git"));
        const user = join(root, ".config", "eidnara", "eidnara.jsonc");
        const project = join(realpathSync(cwd), ".eidnara", "eidnara.jsonc");
        const lines = async (ofUser: string, ofProject: string) => {
            writeFileSync(user, ofUser);
            writeFileSync(project, ofProject);
            const prompts = new MockPrompts();
            await runDoctor(baseOptions(root, cwd, prompts));
            return prompts.messages.filter((line) => line.includes("Memory switches"));
        };
        const off = '{ "memory": { "enabled": false } } // mine';
        const inject = '{ "memory": { "auto_inject": { "enabled": false } } }';
        const both = '{ "memory": { "enabled": false, "auto_inject": { "enabled": false } } }';
        const capture = '{ "memory": { "auto_capture": false } }';
        const taking = '{ "memory": { "auto_promote": false, "auto_capture": false } }';
        const says = (path: string, what: string) =>
            `info:INFO Memory switches: ${path.replace("\u001b", "\\u001b")} holds ${what}.`;

        expect(await lines("{}", off)).toEqual([says(project, "memory.enabled: false")]);
        expect(await lines(inject, "{}")).toEqual([
            says(user, "memory.auto_inject.enabled: false"),
        ]);
        expect(await lines(both, off)).toEqual([
            says(user, "memory.enabled: false and memory.auto_inject.enabled: false"),
            says(project, "memory.enabled: false"),
        ]);
        expect(await lines(capture, taking)).toEqual([
            says(user, "memory.auto_capture: false"),
            says(project, "memory.auto_promote: false and memory.auto_capture: false"),
        ]);
        for (const none of [
            '{ "memory": { "enabled": "false", "auto_inject": { "enabled": "false" } } }',
            '{ "memory": { "enabled": true, "auto_inject": { "enabled": true } } }',
            '{ "memory": { "auto_promote": true, "auto_capture": true } }',
            // No value but the literal makes a line: not one that a loose reading takes for it.
            '{ "memory": { "enabled": 0, "auto_inject": { "enabled": 0 } } }',
            '{ "memory": { "enabled": null, "auto_inject": { "enabled": null } } }',
            '{ "memory": { "auto_promote": "false", "auto_capture": null } }',
            // The switch of the whole product is another key.
            '{ "enabled": false }',
            '{ "memory": false }',
            '{ "memory": { "enabled": false }',
        ])
            expect(await lines(none, none)).toEqual([]);
    });

    it("fails on a project configuration that does not load, and goes on, from the root and below it", async () => {
        const root = makeTempRoot();
        const repository = makeTempRoot("eidnara-pi-doctor-cwd-");
        const agentDir = setEnv(root, repository);
        writeHealthyFiles(agentDir, repository);
        const below = join(repository, "src");
        mkdirSync(below);
        mkdirSync(join(repository, ".git"));
        const project = join(repository, ".eidnara", "eidnara.jsonc");
        writeFileSync(project, JSON.stringify({ no_such_key: true }));
        const run = async (cwd: string, force: boolean) => {
            let reads = 0;
            const prompts = new MockPrompts();
            const options = baseOptions(root, cwd, prompts);
            const ran = await runCapturing({
                ...options,
                deps: { ...options.deps, ...(force ? { installedPiPackage } : {}) },
                prompts,
                force,
                daemonStorage: observeDaemonStorage(async () => {
                    reads += 1;
                    return storageResult("pass", "healthy", null);
                }),
            });
            return { ...ran, reads };
        };
        const refused =
            'FAIL Pi Eidnara config does not load: Unknown Eidnara configuration key "no_such_key" in ';

        for (const cwd of [repository, below]) {
            const { code, output, reads, summary } = await run(cwd, false);
            expect({ code, reads }).toEqual({ code: 1, reads: 1 });
            expect(output).toContain(refused);
            expect(output).toContain(
                "INFO Pasted blocks, by the files that doctor reads: cannot tell: the Eidnara config does not load.",
            );
            expect(output).toContain("PASS Daemon check readiness.storage: pass (healthy)");
            expect(summary).toEndWith("FAIL 1");
        }

        // What --force repairs does not hang on the project's file.
        rmSync(join(root, ".config", "eidnara", "eidnara.jsonc"));
        writeFileSync(join(agentDir, "settings.json"), JSON.stringify({ packages: [] }));
        const repaired = await run(below, true);
        expect(repaired.output).not.toContain(" is another install than ");
        expect(repaired.output).toContain("Repair attempted; 2 item(s) changed");
        expect(repaired.output).toContain(
            `PASS @eidnara/pi is registered at ${installedPiPackage()}`,
        );
        expect(repaired.output.split(refused)).toHaveLength(3);
        expect(repaired.summary).toEndWith("FAIL 1");
        expect(repaired.code).toBe(1);
    });

    it("passes Phase 1 with a healthy mocked environment", async () => {
        const root = makeTempRoot();
        const cwd = makeTempRoot("eidnara-pi-doctor-cwd-");
        const agentDir = setEnv(root, cwd);
        writeHealthyFiles(agentDir, cwd);
        const prompts = new MockPrompts();

        const code = await runDoctor(baseOptions(root, cwd, prompts));

        expect(code).toBe(0);
        const output = prompts.messages.join("\n");
        expect(output).toContain("PASS Pi 1.10.0 detected");
        expect(output).not.toContain("Gemini");
        expect(output).toContain("PASS @eidnara/pi is registered at ");
        expect(output).toContain("PASS No conflicting Eidnara entries in Pi packages[]");
        expect(output).toContain("INFO Other Pi extensions registered: npm:other-pi-extension");
        expect(output).toContain("Summary: PASS");
        expect(output).toContain("FAIL 0");
    });

    it.each([
        PI_MINIMUM_VERSION,
        "1.10.0",
    ])("repairs missing package entry and missing user config in --force mode on Pi %s", async (version) => {
        const root = makeTempRoot();
        const cwd = makeTempRoot("eidnara-pi-doctor-cwd-");
        const agentDir = setEnv(root, cwd);
        writeFileSync(join(agentDir, "settings.json"), JSON.stringify({ packages: [] }));
        writeFileSync(join(cwd, ".eidnara", "eidnara.jsonc"), JSON.stringify({ enabled: true }));
        const prompts = new MockPrompts();
        const options = baseOptions(root, cwd, prompts);

        const code = await runDoctor({
            ...options,
            deps: { ...options.deps, getPiVersion: () => version },
            force: true,
        });

        expect(code).toBe(0);
        const settings = parseJsonc(readFileSync(join(agentDir, "settings.json"), "utf-8")) as {
            packages?: string[];
        };
        expect(settings.packages).toEqual([installedPiPackage()]);
        const userConfig = join(root, ".config", "eidnara", "eidnara.jsonc");
        expect(Object.keys(JSON.parse(readFileSync(userConfig, "utf-8")))).toEqual(["$schema"]);
        const output = prompts.messages.join("\n");
        expect(output).toContain(`Added ${installedPiPackage()} to`);
        expect(output).toContain("Wrote default Eidnara config");
        expect(output).toContain("Repair attempted; 2 item(s) changed");
        expect(output).toContain(`PASS Pi ${version} detected`);
        expect(output).toContain(`PASS Pi version meets minimum ${PI_MINIMUM_VERSION} requirement`);
    });

    it("leaves settings that another program saves during a --force repair, and says so", async () => {
        const root = makeTempRoot();
        const cwd = makeTempRoot("eidnara-pi-doctor-cwd-");
        const settingsPath = join(setEnv(root, cwd), "settings.json");
        const source = installedPiPackage();
        // The checks ask for the package too: each save has to find the one ahead of it.
        const saves = [`{ "packages": [] }`];
        const found: string[] = [];
        writeFileSync(settingsPath, saves[0]);
        const lookup = spyOn(piHelpers, "installedPiPackage").mockImplementation(() => {
            found.push(readFileSync(settingsPath, "utf-8"));
            saves.push(`{ "packages": ["npm:theirs"], "save": ${saves.length} }`);
            writeFileSync(settingsPath, saves.at(-1) ?? "");
            return source;
        });
        const prompts = new MockPrompts();
        try {
            const run = await runCapturing({
                ...baseOptions(root, cwd, prompts),
                prompts,
                force: true,
            });
            expect(run.code).toBe(1);
            expect(run.output.split("\n")).toContain(
                `FAIL Failed to update ${settingsPath}: ${settingsPath} changed while the doctor was running, so the doctor wrote nothing there and that edit is kept. Run \`eidnara doctor --harness pi --force\` again.`,
            );
        } finally {
            lookup.mockRestore();
        }

        expect([...found, readFileSync(settingsPath, "utf-8")]).toEqual(saves);
        expect(found.length).toBeGreaterThan(0);
    });

    it("names the settings without effect in the user's file, and asks for no thinking level of the summarizer", async () => {
        const root = makeTempRoot();
        const cwd = makeTempRoot("eidnara-pi-doctor-cwd-");
        const agentDir = setEnv(root, cwd);
        writeHealthyFiles(agentDir, cwd);
        const user = join(process.env.XDG_CONFIG_HOME ?? "", "eidnara", "eidnara.jsonc");
        const run = async (history_summarizer: Record<string, unknown>) => {
            writeFileSync(user, JSON.stringify({ history_summarizer }));
            const prompts = new MockPrompts();
            await runDoctor(baseOptions(root, cwd, prompts));
            return prompts.messages.filter((message) =>
                /no effect|thinking_level|memory_reviewer/.test(message),
            );
        };
        const model = "github-copilot/gpt-5.4";
        expect(await run({ model })).toEqual([]);
        expect(await run({ model, thinking_level: "medium" })).toEqual([
            expect.stringContaining("have no effect: history_summarizer.thinking_level."),
        ]);
        writeFileSync(
            join(cwd, ".eidnara", "eidnara.jsonc"),
            JSON.stringify({ memory_reviewer: { enabled: false } }),
        );
        expect(await run({ model })).toEqual([
            "warn:WARN [project config] memory_reviewer.enabled: false in this project's file keeps this project out of review; its other memory_reviewer keys are ignored (they need your own file).",
        ]);
    });

    it("names history_summarizer.disable as the cause that nothing folds", async () => {
        const root = makeTempRoot();
        const cwd = makeTempRoot("eidnara-pi-doctor-cwd-");
        const agentDir = setEnv(root, cwd);
        writeHealthyFiles(agentDir, cwd);
        const user = join(process.env.XDG_CONFIG_HOME ?? "", "eidnara", "eidnara.jsonc");
        const run = async (history_summarizer: Record<string, unknown>) => {
            writeFileSync(user, JSON.stringify({ history_summarizer }));
            const prompts = new MockPrompts();
            await runDoctor(baseOptions(root, cwd, prompts));
            return prompts.messages.filter((message) =>
                /history_summarizer\.disable|still waits/.test(message),
            );
        };
        const model = "openai/gpt-6";
        expect(await run({ model })).toEqual([]);
        expect(await run({ model, disable: true })).toEqual([
            expect.stringContaining(
                "history_summarizer.disable is true: no history is folded, no memory is taken from new messages, and none is reviewed.",
            ),
            expect.stringContaining("would give none: history_summarizer.disable is true."),
            expect.stringContaining(
                "INFO By the files that doctor reads: What you say still waits ",
            ),
        ]);
    });

    it("prints the loader's own line on a list of transient tools that cannot be read, and none on one that can", async () => {
        const root = makeTempRoot();
        const cwd = makeTempRoot("eidnara-pi-doctor-cwd-");
        const agentDir = setEnv(root, cwd);
        writeHealthyFiles(agentDir, cwd);
        const user = join(process.env.XDG_CONFIG_HOME ?? "", "eidnara", "eidnara.jsonc");
        for (const [transient_tools, lines] of [
            [["bash"], []],
            [
                "bash",
                [
                    `warn:WARN [user config] ${user}: /retention/transient_tools is not an array, so retention.transient_tools cannot be read and every tool's result is transient: Eidnara keeps, summarizes and captures none until you repair the file and start your harness again`,
                ],
            ],
        ] as const) {
            writeFileSync(user, JSON.stringify({ retention: { transient_tools } }));
            const prompts = new MockPrompts();
            await runDoctor(baseOptions(root, cwd, prompts));
            expect(prompts.messages.filter((m) => m.includes("retention"))).toEqual([...lines]);
        }
    });

    it("an_unread_json_beside_a_jsonc_is_a_warning_of_the_doctor", async () => {
        const root = makeTempRoot();
        const cwd = realpathSync(makeTempRoot("eidnara-pi-doctor-cwd-"));
        writeHealthyFiles(setEnv(root, cwd), cwd);
        mkdirSync(join(cwd, ".git"));
        const user = join(root, ".config", "eidnara", "eidnara.jsonc");
        const project = join(cwd, ".eidnara", "eidnara.jsonc");
        const said = (tier: string, path: string) =>
            `warn:WARN [${tier} config] ${path}: the eidnara.json beside it is not read. Move what it sets into this file.`;
        const line = said("user", user);
        const run = async () => {
            const prompts = new MockPrompts();
            const { code, summary } = await runCapturing({
                ...baseOptions(root, cwd, prompts),
                prompts,
            });
            const named = prompts.messages.filter((m) => /beside it|more config warning/.test(m));
            return { code, named, warned: Number(summary?.match(/WARN (\d+)/)?.[1]) };
        };
        const alone = await run();
        expect(alone).toMatchObject({ code: 0, named: [] });
        expect(alone.warned).toBeGreaterThanOrEqual(0);
        writeFileSync(user.slice(0, -1), '{ "memory": { "auto_capture": false } }');
        expect(await run()).toEqual({ code: 0, named: [line], warned: alone.warned + 1 });
        // A project's pair is printed behind the user's, and the doctor looks at each run: a line goes with its file.
        writeFileSync(project.slice(0, -1), "{}");
        const both = [line, said("project", project)];
        expect(await run()).toEqual({ code: 0, named: both, warned: alone.warned + 2 });
        for (const path of [user, project]) rmSync(path.slice(0, -1));
        expect(await run()).toEqual(alone);
        // The doctor cuts a configuration's warnings off behind four, and the pair's is the first of them.
        writeFileSync(user.slice(0, -1), "{}");
        writeFileSync(
            user,
            '{ "memory": { "auto_capture": 1, "auto_capture": 1, "auto_promote": 1, "auto_promote": 1 } }',
        );
        const more = expect.stringContaining("more config warning(s)");
        expect(await run()).toMatchObject({ code: 0, named: [line, more] });
    });

    it("a_name_not_in_force_is_a_warning_of_the_doctor", async () => {
        const root = makeTempRoot();
        const cwd = makeTempRoot("eidnara-pi-doctor-cwd-");
        writeHealthyFiles(setEnv(root, cwd), cwd);
        const project = join(cwd, ".eidnara", "eidnara.jsonc");
        writeFileSync(project, '{ "principal": "tovik" }');
        const prompts = new MockPrompts();
        const { code } = await runCapturing({ ...baseOptions(root, cwd, prompts), prompts });
        expect(code).toBe(0);
        expect(prompts.messages.filter((message) => /principal|tovik/.test(message))).toEqual([
            `warn:WARN [project config] ${project} writes a "principal", and Eidnara does not read a name there. No name is in force: what Eidnara keeps of what you state is kept for the project, and any of its sessions can be given it. Write the name into ${join(root, ".config", "eidnara", "eidnara.jsonc")}, then start Pi or OpenCode again.`,
        ]);
    });

    it("writes a user config that both plugins resolve like the defaults the schema writes out, and that keeps a project opt-out in Pi", async () => {
        const root = makeTempRoot();
        const cwd = makeTempRoot("eidnara-pi-doctor-cwd-");
        const agentDir = setEnv(root, cwd);
        writeFileSync(join(agentDir, "settings.json"), JSON.stringify({ packages: [] }));
        const userConfig = join(root, ".config", "eidnara", "eidnara.jsonc");
        const resolved = () => {
            // A file that spells out `allow_home_project` answers for the home directory, and one without the key does not.
            const { isHomeDeclined: _isHomeDeclined, ...pi } = loadPiConfig({ cwd });
            return { pi, openCode: loadPluginConfigDetailed(cwd).config };
        };

        await runDoctor({ ...baseOptions(root, cwd, new MockPrompts()), force: true });
        const written = resolved();
        // A project's opt-out beside a value that Pi refuses holds where the user's file does not name
        // the key. A user's file that names it takes the whole key back.
        const project = join(cwd, ".eidnara", "eidnara.jsonc");
        const todowriteUnderProject = () => {
            writeFileSync(
                project,
                JSON.stringify({ todowrite: { enabled: false, overlay: "off" } }),
            );
            const { enabled } = loadPiConfig({ cwd }).config.todowrite;
            rmSync(project);
            return enabled;
        };
        expect(todowriteUnderProject()).toBe(false);
        const schemaLine = JSON.parse(readFileSync(userConfig, "utf-8"));
        writeFileSync(
            userConfig,
            JSON.stringify({ ...schemaLine, ...EidnaraConfigSchema.parse({}) }),
        );

        expect(written.pi.warnings).toEqual([]);
        expect(written).toEqual(resolved());
        expect(todowriteUnderProject()).toBe(true);
    });

    it("names a user config that is a dangling link as one that cannot be read, and leaves it as it is", async () => {
        const root = makeTempRoot();
        const cwd = makeTempRoot("eidnara-pi-doctor-cwd-");
        const agentDir = setEnv(root, cwd);
        writeFileSync(join(agentDir, "settings.json"), JSON.stringify({ packages: [] }));
        const userConfig = join(root, ".config", "eidnara", "eidnara.jsonc");
        const target = join(root, "dotfiles.jsonc");
        symlinkSync(target, userConfig);
        const prompts = new MockPrompts();
        const errorSpy = spyOn(console, "error").mockImplementation(() => {});
        try {
            const code = await runDoctor({ ...baseOptions(root, cwd, prompts), force: true });
            expect(code).toBe(1);
            const errors = errorSpy.mock.calls.flat().join("\n");
            expect(errors).toContain("FAIL user eidnara.jsonc cannot be read: ENOENT");
            expect(errors).not.toContain("Could not write");
        } finally {
            errorSpy.mockRestore();
        }
        expect(readlinkSync(userConfig)).toBe(target);
        expect(existsSync(target)).toBe(false);
        expect(prompts.messages.join("\n")).not.toContain("Wrote default Eidnara config");
    });

    for (const [label, override] of [
        ["below the floor", { getPiVersion: () => "0.79.0" }],
        ["not executable", { getPiVersion: () => null }],
        ["not installed", { detectPiBinary: () => null }],
    ] as const) {
        it(`leaves packages[] untouched in --force mode when Pi is ${label}`, async () => {
            const root = makeTempRoot();
            const cwd = makeTempRoot("eidnara-pi-doctor-cwd-");
            const agentDir = setEnv(root, cwd);
            writeFileSync(join(agentDir, "settings.json"), JSON.stringify({ packages: [] }));
            writeFileSync(
                join(cwd, ".eidnara", "eidnara.jsonc"),
                JSON.stringify({ enabled: true }),
            );
            const prompts = new MockPrompts();
            const options = baseOptions(root, cwd, prompts);
            const stderr: string[] = [];
            const originalConsoleError = console.error;
            console.error = (...args: unknown[]) => {
                stderr.push(args.map(String).join(" "));
            };

            let code: number;
            try {
                code = await runDoctor({
                    ...options,
                    force: true,
                    deps: { ...options.deps, ...override },
                });
            } finally {
                console.error = originalConsoleError;
            }

            expect(code).toBe(1);
            const settings = parseJsonc(readFileSync(join(agentDir, "settings.json"), "utf-8")) as {
                packages?: string[];
            };
            expect(settings.packages).toEqual([]);
            // The config repair does not depend on the host and still runs.
            expect(existsSync(join(root, ".config", "eidnara", "eidnara.jsonc"))).toBe(true);
            expect(stderr.join("\n")).toContain("FAIL Leaving Pi packages[] untouched");
            expect(prompts.messages.join("\n")).not.toContain("Added ");
        });
    }

    // Rejects a doctor that calls a file valid JSONC which the plugin and the daemon both refuse.
    it("fails on a user config nested past the bound of the loaders", async () => {
        const root = makeTempRoot();
        const cwd = makeTempRoot("eidnara-pi-doctor-cwd-");
        const agentDir = setEnv(root, cwd);
        writeHealthyFiles(agentDir, cwd);
        const path = join(process.env.XDG_CONFIG_HOME ?? "", "eidnara", "eidnara.jsonc");
        writeFileSync(path, `{"protected_tags":${"[".repeat(127)}${"]".repeat(127)}}`);
        const prompts = new MockPrompts();
        const { code, output } = await runCapturing({
            ...baseOptions(root, cwd, prompts),
            prompts,
        });
        expect(code).toBe(1);
        expect(output).toContain(
            "FAIL user eidnara.jsonc cannot be read: nested deeper than 127 levels",
        );
        expect(output).not.toContain("PASS user eidnara.jsonc is valid JSONC");
    });

    it.if(process.platform !== "win32")(
        "reports a FIFO project config as invalid instead of blocking the loader",
        async () => {
            const root = makeTempRoot();
            const cwd = makeTempRoot("eidnara-pi-doctor-cwd-");
            const agentDir = setEnv(root, cwd);
            writeHealthyFiles(agentDir, cwd);
            const projectConfig = join(cwd, ".eidnara", "eidnara.jsonc");
            rmSync(projectConfig);
            execFileSync("mkfifo", [projectConfig]);
            const prompts = new MockPrompts();
            const stderr: string[] = [];
            const originalConsoleError = console.error;
            console.error = (...args: unknown[]) => {
                stderr.push(args.map(String).join(" "));
            };

            const started = performance.now();
            let code: number;
            try {
                code = await runDoctor(baseOptions(root, cwd, prompts));
            } finally {
                console.error = originalConsoleError;
            }

            expect(performance.now() - started).toBeLessThan(5_000);
            expect(code).toBe(1);
            expect(stderr.join("\n")).toContain("not a regular file");
            expect(prompts.messages.join("\n")).toContain("not a regular file");
        },
    );

    it("asks for a thinking level where the researcher runs on GitHub Copilot, and praises none of the summarizer's", async () => {
        const LEVELLESS =
            'context_researcher runs github-copilot/gpt-5.4 without a thinking level, which GitHub Copilot refuses for a reasoning model. Set context_researcher.thinking_level in your eidnara.jsonc, such as "medium".';
        const model = "github-copilot/gpt-5.4";
        for (const [config, levelless, uncallable] of [
            [{ context_researcher: { model } }, 1, 0],
            [{ context_researcher: { model, thinking_level: "medium" } }, 0, 0],
            [{ context_researcher: { model, disable: true } }, 0, 0],
            [{ context_researcher: { model: "openai/gpt-6" } }, 0, 0],
            [{ history_summarizer: { model } }, 0, 1],
            [{ history_summarizer: { model, thinking_level: "medium" } }, 0, 1],
        ] as const) {
            const root = makeTempRoot();
            const cwd = makeTempRoot("eidnara-pi-doctor-cwd-");
            const agentDir = setEnv(root, cwd);
            writeHealthyFiles(agentDir, cwd);
            writeFileSync(
                join(root, ".config", "eidnara", "eidnara.jsonc"),
                JSON.stringify(config),
            );
            const prompts = new MockPrompts();
            await runDoctor(baseOptions(root, cwd, prompts));
            const said = (text: string) => prompts.messages.filter((line) => line.includes(text));
            expect(said(`WARN ${LEVELLESS}`)).toHaveLength(levelless);
            expect(said(`WARN The daemon cannot call ${model}, `)).toHaveLength(uncallable);
            expect(said(model)).toHaveLength(levelless + uncallable);
            expect(said("without a thinking level")).toHaveLength(levelless);
        }
    });

    it.if(process.platform !== "win32")(
        "fails a symlinked log path instead of reading the link target",
        async () => {
            const root = makeTempRoot();
            const cwd = makeTempRoot("eidnara-pi-doctor-cwd-");
            const agentDir = setEnv(root, cwd);
            writeHealthyFiles(agentDir, cwd);
            const target = join(root, "private.txt");
            writeFileSync(target, "not an eidnara log\n");
            const link = join(root, "eidnara.log");
            symlinkSync(target, link);
            process.env.EIDNARA_LOG_PATH = link;
            const prompts = new MockPrompts();
            const stderr: string[] = [];
            const originalConsoleError = console.error;
            console.error = (...args: unknown[]) => {
                stderr.push(args.map(String).join(" "));
            };

            let code: number;
            try {
                code = await runDoctor(baseOptions(root, cwd, prompts));
            } finally {
                console.error = originalConsoleError;
            }

            expect(code).toBe(1);
            expect(stderr.join("\n")).toContain(
                `FAIL Log file ${link} exists but could not be read: not a regular file`,
            );
            expect(prompts.messages.join("\n")).not.toContain("not an eidnara log");
        },
    );

    it("reports a log path that exists but cannot be read instead of aborting", async () => {
        const root = makeTempRoot();
        const cwd = makeTempRoot("eidnara-pi-doctor-cwd-");
        const agentDir = setEnv(root, cwd);
        writeHealthyFiles(agentDir, cwd);
        const logDir = join(root, "log-as-directory");
        mkdirSync(logDir, { recursive: true });
        process.env.EIDNARA_LOG_PATH = logDir;
        const prompts = new MockPrompts();
        const stderr: string[] = [];
        const originalConsoleError = console.error;
        console.error = (...args: unknown[]) => {
            stderr.push(args.map(String).join(" "));
        };

        let code: number;
        try {
            code = await runDoctor(baseOptions(root, cwd, prompts));
        } finally {
            console.error = originalConsoleError;
        }

        expect(code).toBe(1);
        expect(stderr.join("\n")).toContain(`FAIL Log file ${logDir} exists but could not be read`);
        expect(prompts.messages.join("\n")).toContain("Doctor found failures");
    });

    it("generates a sanitized markdown report in --issue mode without calling gh create", async () => {
        const root = makeTempRoot();
        const cwd = makeTempRoot("eidnara-pi-doctor-cwd-");
        const agentDir = setEnv(root, cwd);
        writeHealthyFiles(agentDir, cwd);
        writeFileSync(
            join(root, ".config", "eidnara", "eidnara.jsonc"),
            JSON.stringify({ history_summarizer: { model: "anthropic/claude-haiku-4-5" } }),
        );
        writeFileSync(
            join(tmpdir(), "eidnara.log"),
            `token=abc123\nUser path ${root}/secret with sk-12345678901234567890\n`,
        );
        const ghCalls: Array<{ command: string; args: readonly string[] }> = [];
        const logged: unknown[] = [];
        const originalConsoleLog = console.log;
        console.log = (...args: unknown[]) => {
            logged.push(...args);
        };
        const prompts = new MockPrompts({
            texts: ["# Bug title", `Failure in ${os.homedir()}/notes`],
            // A report on all sessions, which can tell of the summarizer.
            confirms: [true],
        });
        const failed = {
            model_chain_digest: "0a".repeat(32),
            models: [{ position: 1, cause: "refused" }],
        };
        const diagnosticReport: PiDiagnosticReport = {
            timestamp: "2026-04-28T12:34:56.000Z",
            platform: "darwin",
            arch: "arm64",
            nodeVersion: "v24.0.0",
            pluginVersion: "0.1.0",
            piInstalled: true,
            piPath: join(root, ".pi", "bin", "pi"),
            piVersion: "1.10.0",
            settings: {
                path: join(agentDir, "settings.json"),
                exists: true,
                hasEidnaraPackage: true,
                packages: ["npm:@eidnara/pi"],
            },
            configPaths: {
                agentDir,
                userConfig: join(root, ".config", "eidnara", "eidnara.jsonc"),
                projectConfig: join(cwd, ".eidnara", "eidnara.jsonc"),
            },
            userConfig: {
                path: join(root, ".config", "eidnara", "eidnara.jsonc"),
                exists: true,
                shown: NO_SETTINGS,
                flags: { enabled: true },
            },
            projectConfig: {
                path: join(cwd, ".eidnara", "eidnara.jsonc"),
                exists: true,
                shown: NO_SETTINGS,
                flags: { enabled: true },
            },
            loadedConfigPaths: ["<HOME>/.config/eidnara/eidnara.jsonc"],
            loadWarnings: [],
            conflicts: { knownConflicts: [], otherPiExtensions: [] },
            logFile: {
                path: join(tmpdir(), "eidnara.log"),
                exists: true,
                sizeKb: 1,
            },
            recentSessions: [],
            sessionDiscovery: "ok",
            history_summarizerDumps: {
                byProject: [],
                legacyDumps: {
                    dir: join(tmpdir(), "pi", "context", "history_summarizer"),
                    count: 0,
                    recent: [],
                },
            },
        };

        const options = baseOptions(root, cwd, prompts);
        try {
            const code = await runDoctor({
                ...options,
                issue: true,
                daemonStorage: async () => ({
                    status: "fail",
                    reason: "storage_unavailable",
                    message: "",
                    summarizerFailures: { pi: failed },
                }),
                deps: {
                    ...options.deps,
                    collectDiagnostics: async () => diagnosticReport,
                    execFileSync: () => {
                        throw new Error("gh unavailable");
                    },
                    spawnSync: ((command: string, args: readonly string[]) => {
                        ghCalls.push({ command, args });
                        return { status: 0, stdout: "", stderr: "" };
                    }) as never,
                },
            });

            expect(code).toBe(0);
        } finally {
            console.log = originalConsoleLog;
        }

        expect(ghCalls).toEqual([]);
        expect(logged.join("\n")).toContain("[pi] Bug title");
        const reportPath = join(cwd, "eidnara-pi-issue-20260428-123456.md");
        expect(existsSync(reportPath)).toBe(true);
        const report = readFileSync(reportPath, "utf-8");
        expect(report).toContain("[pi] Bug title");
        expect(report).toContain("Failure in ~/notes");
        for (const text of [root, "abc123", ["sk-", "12345678901234567890"].join("")])
            expect(report).not.toContain(text);
        expect(report).toContain("- storage: fail (storage_unavailable)\n");
        expect(report).toContain("- model 1 of the summarizer: anthropic, claude-haiku-4-5\n");
        expect(report).toContain("- last failed summary, model 1: refused\n");
        expect(report).toContain(
            "- that summary had other models than the configuration has now\n",
        );
    });

    it("filters the log to a lone discovered session without showing the picker", async () => {
        const root = makeTempRoot();
        const cwd = makeTempRoot("eidnara-pi-doctor-cwd-");
        const agentDir = setEnv(root, cwd);
        writeHealthyFiles(agentDir, cwd);
        const logPath = join(root, "eidnara.log");
        writeFileSync(
            logPath,
            [
                "[2026-04-28T12:00:00.000Z] [eidnara][only-session] line from the only session",
                "[2026-04-28T12:00:01.000Z] [eidnara][older-session] line from an older session",
            ].join("\n"),
        );
        const originalConsoleLog = console.log;
        console.log = () => {};
        const prompts = new MockPrompts({ texts: ["Title", "Description"] });
        const diagnosticReport: PiDiagnosticReport = {
            timestamp: "2026-04-28T12:34:56.000Z",
            platform: "linux",
            arch: "x64",
            nodeVersion: "v24.0.0",
            pluginVersion: "0.1.0",
            piInstalled: true,
            piPath: join(root, ".pi", "bin", "pi"),
            piVersion: "1.10.0",
            settings: {
                path: join(agentDir, "settings.json"),
                exists: true,
                hasEidnaraPackage: true,
                packages: ["npm:@eidnara/pi"],
            },
            configPaths: {
                agentDir,
                userConfig: join(root, ".config", "eidnara", "eidnara.jsonc"),
                projectConfig: join(cwd, ".eidnara", "eidnara.jsonc"),
            },
            userConfig: {
                path: join(root, ".config", "eidnara", "eidnara.jsonc"),
                exists: true,
                shown: NO_SETTINGS,
                flags: {},
            },
            projectConfig: {
                path: join(cwd, ".eidnara", "eidnara.jsonc"),
                exists: true,
                shown: NO_SETTINGS,
                flags: {},
            },
            loadedConfigPaths: [],
            loadWarnings: [],
            conflicts: { knownConflicts: [], otherPiExtensions: [] },
            logFile: { path: logPath, exists: true, sizeKb: 1 },
            recentSessions: [
                {
                    sessionId: "only-session",
                    directory: cwd,
                    lastActiveAt: "2026-04-28T12:00:00.000Z",
                },
            ],
            sessionDiscovery: "ok",
            history_summarizerDumps: {
                byProject: [],
                legacyDumps: { dir: join(root, "dumps"), count: 0, recent: [] },
            },
        };

        const options = baseOptions(root, cwd, prompts);
        try {
            const code = await runDoctor({
                ...options,
                issue: true,
                deps: { ...options.deps, collectDiagnostics: async () => diagnosticReport },
            });
            expect(code).toBe(0);
        } finally {
            console.log = originalConsoleLog;
        }

        const report = readFileSync(join(cwd, "eidnara-pi-issue-20260428-123456.md"), "utf-8");
        expect(report).toContain("- lines read from its end: 2\n");
        expect(report).toContain("- 1 lines of free text, ");
    });

    it.each([
        "unavailable",
        "ok",
    ] as const)("excludes session-tagged records when discovery is %s with no sessions and the user declines all sessions", async (sessionDiscovery) => {
        const root = makeTempRoot();
        const cwd = makeTempRoot("eidnara-pi-doctor-cwd-");
        const agentDir = setEnv(root, cwd);
        writeHealthyFiles(agentDir, cwd);
        const logPath = join(root, "eidnara.log");
        writeFileSync(
            logPath,
            [
                "[2026-04-28T12:00:00.000Z] [eidnara][some-session] tagged line",
                "[2026-04-28T12:00:01.000Z] untagged startup line",
            ].join("\n"),
        );
        const originalConsoleLog = console.log;
        console.log = () => {};
        // The single confirm answered here is the include-all-sessions question.
        const prompts = new MockPrompts({ texts: ["Title", "Description"], confirms: [false] });
        const diagnosticReport: PiDiagnosticReport = {
            timestamp: "2026-04-28T12:34:56.000Z",
            platform: "linux",
            arch: "x64",
            nodeVersion: "v24.0.0",
            pluginVersion: "0.1.0",
            piInstalled: true,
            piPath: join(root, ".pi", "bin", "pi"),
            piVersion: "1.10.0",
            settings: {
                path: join(agentDir, "settings.json"),
                exists: true,
                hasEidnaraPackage: true,
                packages: ["npm:@eidnara/pi"],
            },
            configPaths: {
                agentDir,
                userConfig: join(root, ".config", "eidnara", "eidnara.jsonc"),
                projectConfig: join(cwd, ".eidnara", "eidnara.jsonc"),
            },
            userConfig: {
                path: join(root, ".config", "eidnara", "eidnara.jsonc"),
                exists: true,
                shown: NO_SETTINGS,
                flags: {},
            },
            projectConfig: {
                path: join(cwd, ".eidnara", "eidnara.jsonc"),
                exists: true,
                shown: NO_SETTINGS,
                flags: {},
            },
            loadedConfigPaths: [],
            loadWarnings: [],
            conflicts: { knownConflicts: [], otherPiExtensions: [] },
            logFile: { path: logPath, exists: true, sizeKb: 1 },
            recentSessions: [],
            sessionDiscovery,
            history_summarizerDumps: {
                byProject: [],
                legacyDumps: { dir: join(root, "dumps"), count: 0, recent: [] },
            },
        };

        const options = baseOptions(root, cwd, prompts);
        try {
            const code = await runDoctor({
                ...options,
                issue: true,
                deps: { ...options.deps, collectDiagnostics: async () => diagnosticReport },
            });
            expect(code).toBe(0);
        } finally {
            console.log = originalConsoleLog;
        }

        const report = readFileSync(join(cwd, "eidnara-pi-issue-20260428-123456.md"), "utf-8");
        expect(report).toContain("- lines read from its end: 2\n");
        expect(report).toContain("- 0 lines of free text, ");
    });

    it("collects diagnostics from the selected session's directory when it differs from cwd", async () => {
        const root = makeTempRoot();
        const cwd = makeTempRoot("eidnara-pi-doctor-cwd-");
        const otherProject = makeTempRoot("eidnara-pi-doctor-other-");
        const agentDir = setEnv(root, cwd);
        writeHealthyFiles(agentDir, cwd);
        const originalConsoleLog = console.log;
        console.log = () => {};
        class PickSecondSession extends MockPrompts {
            override async selectOne(_message: string, options: SelectOption[]): Promise<string> {
                return options[1]?.value ?? options[0].value;
            }
        }
        const prompts = new PickSecondSession({ texts: ["Title", "Description"] });
        const collected: string[] = [];
        const reportFor = (directory: string): PiDiagnosticReport => ({
            timestamp: "2026-04-28T12:34:56.000Z",
            platform: "linux",
            arch: "x64",
            nodeVersion: "v24.0.0",
            pluginVersion: "0.1.0",
            piInstalled: true,
            piPath: join(root, ".pi", "bin", "pi"),
            piVersion: "1.10.0",
            settings: {
                path: join(agentDir, "settings.json"),
                exists: true,
                hasEidnaraPackage: true,
                packages: ["npm:@eidnara/pi"],
            },
            configPaths: {
                agentDir,
                userConfig: join(root, ".config", "eidnara", "eidnara.jsonc"),
                projectConfig: join(directory, ".eidnara", "eidnara.jsonc"),
            },
            userConfig: {
                path: join(root, ".config", "eidnara", "eidnara.jsonc"),
                exists: true,
                shown: NO_SETTINGS,
                flags: {},
            },
            projectConfig: {
                path: join(directory, ".eidnara", "eidnara.jsonc"),
                exists: true,
                shown: shownSettings({ protected_tags: directory === cwd ? 7 : 8 }),
                flags: {},
            },
            loadedConfigPaths: [],
            loadWarnings: [],
            conflicts: { knownConflicts: [], otherPiExtensions: [] },
            logFile: { path: join(root, "missing.log"), exists: false, sizeKb: 0 },
            recentSessions: [
                {
                    sessionId: "cwd-session",
                    directory: cwd,
                    lastActiveAt: "2026-04-28T12:00:00.000Z",
                },
                {
                    sessionId: "other-session",
                    directory: otherProject,
                    lastActiveAt: "2026-04-28T11:00:00.000Z",
                },
            ],
            sessionDiscovery: "ok",
            history_summarizerDumps: {
                byProject: [],
                legacyDumps: { dir: join(root, "dumps"), count: 0, recent: [] },
            },
        });

        const options = baseOptions(root, cwd, prompts);
        try {
            const code = await runDoctor({
                ...options,
                issue: true,
                deps: {
                    ...options.deps,
                    collectDiagnostics: async (directory: string) => {
                        collected.push(directory);
                        return reportFor(directory);
                    },
                },
            });
            expect(code).toBe(0);
        } finally {
            console.log = originalConsoleLog;
        }

        expect(collected).toEqual([cwd, otherProject]);
        const report = readFileSync(join(cwd, "eidnara-pi-issue-20260428-123456.md"), "utf-8");
        expect(report).toContain("## Project configuration\n- `protected_tags`: 8\n");
    });

    it("keeps the cwd report for a session labelled with a raw slug and sanitizes the spinner line", async () => {
        const root = makeTempRoot();
        const cwd = makeTempRoot("eidnara-pi-doctor-cwd-");
        const otherProject = makeTempRoot("eidnara-pi-doctor-other-");
        const agentDir = setEnv(root, cwd);
        writeHealthyFiles(agentDir, cwd);
        const originalConsoleLog = console.log;
        console.log = () => {};
        const hostileProject = `${otherProject}\u001b[2K\rforged`;
        // The first session has a slug label (no absolute cwd in its header); the second an
        // absolute directory carrying terminal controls.
        const pickIndex = { value: 0 };
        class PickSession extends MockPrompts {
            override async selectOne(_message: string, options: SelectOption[]): Promise<string> {
                return options[pickIndex.value]?.value ?? options[0].value;
            }
        }
        const collected: string[] = [];
        const reportFor = (directory: string): PiDiagnosticReport => ({
            timestamp: "2026-04-28T12:34:56.000Z",
            platform: "linux",
            arch: "x64",
            nodeVersion: "v24.0.0",
            pluginVersion: "0.1.0",
            piInstalled: true,
            piPath: join(root, ".pi", "bin", "pi"),
            piVersion: "1.10.0",
            settings: {
                path: join(agentDir, "settings.json"),
                exists: true,
                hasEidnaraPackage: true,
                packages: ["npm:@eidnara/pi"],
            },
            configPaths: {
                agentDir,
                userConfig: join(root, ".config", "eidnara", "eidnara.jsonc"),
                projectConfig: join(directory, ".eidnara", "eidnara.jsonc"),
            },
            userConfig: null,
            projectConfig: {
                path: join(directory, ".eidnara", "eidnara.jsonc"),
                exists: true,
                shown: NO_SETTINGS,
                flags: {},
            },
            loadedConfigPaths: [],
            loadWarnings: [],
            conflicts: { knownConflicts: [], otherPiExtensions: [] },
            logFile: { path: join(root, "missing.log"), exists: false, sizeKb: 0 },
            recentSessions: [
                {
                    sessionId: "slug-session",
                    directory: "--tmp-plainproject--",
                    lastActiveAt: "2026-04-28T12:00:00.000Z",
                },
                {
                    sessionId: "hostile-session",
                    directory: hostileProject,
                    lastActiveAt: "2026-04-28T11:00:00.000Z",
                },
            ],
            sessionDiscovery: "ok",
            history_summarizerDumps: {
                byProject: [],
                legacyDumps: { dir: join(root, "dumps"), count: 0, recent: [] },
            },
        });
        const deps = (options: RunDoctorOptions) => ({
            ...options.deps,
            collectDiagnostics: async (directory: string) => {
                collected.push(directory);
                return reportFor(directory);
            },
        });

        try {
            const first = new PickSession({ texts: ["Title", "Description"] });
            const firstOptions = baseOptions(root, cwd, first);
            expect(
                await runDoctor({ ...firstOptions, issue: true, deps: deps(firstOptions) }),
            ).toBe(0);
            // The slug names no directory, so nothing is recollected under `<cwd>/<slug>`.
            expect(collected).toEqual([cwd]);
            expect(first.messages.join("\n")).not.toContain("Collecting diagnostics for");

            pickIndex.value = 1;
            collected.length = 0;
            const second = new PickSession({ texts: ["Title", "Description"] });
            const secondOptions = baseOptions(root, cwd, second);
            expect(
                await runDoctor({ ...secondOptions, issue: true, deps: deps(secondOptions) }),
            ).toBe(0);
            expect(collected).toEqual([cwd, hostileProject]);
            const spinnerLine = second.messages.find((message) =>
                message.startsWith("spinner-start:Collecting diagnostics for"),
            );
            expect(spinnerLine).toBeDefined();
            expect(spinnerLine).toContain("forged");
            for (const forbidden of ["\u001b", "\r", "[2K"]) {
                expect(spinnerLine).not.toContain(forbidden);
            }
        } finally {
            console.log = originalConsoleLog;
        }
    });

    it("flattens and bounds hostile session labels before opening the picker", async () => {
        const root = makeTempRoot();
        const cwd = makeTempRoot("eidnara-pi-doctor-cwd-");
        const agentDir = setEnv(root, cwd);
        writeHealthyFiles(agentDir, cwd);
        const originalConsoleLog = console.log;
        console.log = () => {};
        const seenLabels: string[] = [];
        class CaptureLabels extends MockPrompts {
            override async selectOne(_message: string, options: SelectOption[]): Promise<string> {
                seenLabels.push(...options.map((option) => option.label));
                return "__all__";
            }
        }
        const prompts = new CaptureLabels({ texts: ["Title", "Description"] });
        const hostileDirectory = `${cwd}\u001b[2K\rforged\n${"x".repeat(200)}`;
        const report: PiDiagnosticReport = {
            timestamp: "2026-04-28T12:34:56.000Z",
            platform: "linux",
            arch: "x64",
            nodeVersion: "v24.0.0",
            pluginVersion: "0.1.0",
            piInstalled: true,
            piPath: join(root, ".pi", "bin", "pi"),
            piVersion: "1.10.0",
            settings: {
                path: join(agentDir, "settings.json"),
                exists: true,
                hasEidnaraPackage: true,
                packages: ["npm:@eidnara/pi"],
            },
            configPaths: {
                agentDir,
                userConfig: join(root, ".config", "eidnara", "eidnara.jsonc"),
                projectConfig: join(cwd, ".eidnara", "eidnara.jsonc"),
            },
            userConfig: null,
            projectConfig: {
                path: join(cwd, ".eidnara", "eidnara.jsonc"),
                exists: true,
                shown: NO_SETTINGS,
                flags: {},
            },
            loadedConfigPaths: [],
            loadWarnings: [],
            conflicts: { knownConflicts: [], otherPiExtensions: [] },
            logFile: { path: join(root, "missing.log"), exists: false, sizeKb: 0 },
            recentSessions: [
                {
                    sessionId: "session\u202eone",
                    directory: hostileDirectory,
                    lastActiveAt: "2026-04-28T12:00:00.000Z",
                },
                { sessionId: "two", directory: cwd, lastActiveAt: "2026-04-28T11:00:00.000Z" },
            ],
            sessionDiscovery: "ok",
            history_summarizerDumps: {
                byProject: [],
                legacyDumps: { dir: join(root, "dumps"), count: 0, recent: [] },
            },
        };

        const options = baseOptions(root, cwd, prompts);
        try {
            const code = await runDoctor({
                ...options,
                issue: true,
                deps: { ...options.deps, collectDiagnostics: async () => report },
            });
            expect(code).toBe(0);
        } finally {
            console.log = originalConsoleLog;
        }

        expect(seenLabels).toHaveLength(3);
        const [hostile] = seenLabels;
        for (const forbidden of ["\u001b", "\r", "\n", "\u007f", "\u202e"]) {
            expect(hostile).not.toContain(forbidden);
        }
        expect(hostile.length).toBeLessThanOrEqual(120 + " (most recent)".length);
        expect(hostile).toEndWith("... (most recent)");
        expect(hostile).toContain("forged");
    });

    it("sanitizes the issue title before passing it to gh issue create, and asks for a public issue with no as the default", async () => {
        const root = makeTempRoot();
        const cwd = makeTempRoot("eidnara-pi-doctor-cwd-");
        const agentDir = setEnv(root, cwd);
        writeHealthyFiles(agentDir, cwd);
        const ghCalls: Array<{ command: string; args: readonly string[]; input: unknown }> = [];
        const probes: string[][] = [];
        const originalConsoleLog = console.log;
        console.log = () => {};
        const prompts = new MockPrompts({
            texts: [`Crash in ${join(os.homedir(), "private")} token=abc123`, "Description"],
            confirms: [false, true],
        });
        const diagnosticReport: PiDiagnosticReport = {
            timestamp: "2026-04-28T12:34:56.000Z",
            platform: "linux",
            arch: "x64",
            nodeVersion: "v24.0.0",
            pluginVersion: "0.1.0",
            piInstalled: true,
            piPath: join(root, ".pi", "bin", "pi"),
            piVersion: "1.10.0",
            settings: {
                path: join(agentDir, "settings.json"),
                exists: true,
                hasEidnaraPackage: true,
                packages: ["npm:@eidnara/pi"],
            },
            configPaths: {
                agentDir,
                userConfig: join(root, ".config", "eidnara", "eidnara.jsonc"),
                projectConfig: join(cwd, ".eidnara", "eidnara.jsonc"),
            },
            userConfig: {
                path: join(root, ".config", "eidnara", "eidnara.jsonc"),
                exists: true,
                shown: NO_SETTINGS,
                flags: {},
            },
            projectConfig: {
                path: join(cwd, ".eidnara", "eidnara.jsonc"),
                exists: true,
                shown: NO_SETTINGS,
                flags: {},
            },
            loadedConfigPaths: [],
            loadWarnings: [],
            conflicts: { knownConflicts: [], otherPiExtensions: [] },
            logFile: { path: join(root, "missing.log"), exists: false, sizeKb: 0 },
            recentSessions: [],
            sessionDiscovery: "ok",
            history_summarizerDumps: {
                byProject: [],
                legacyDumps: { dir: join(root, "dumps"), count: 0, recent: [] },
            },
        };

        const options = baseOptions(root, cwd, prompts);
        try {
            const code = await runDoctor({
                ...options,
                issue: true,
                deps: {
                    ...options.deps,
                    collectDiagnostics: async () => diagnosticReport,
                    execFileSync: ((_command: string, args: readonly string[]) => {
                        probes.push([...args]);
                        return "";
                    }) as never,
                    spawnSync: ((
                        command: string,
                        args: readonly string[],
                        { input }: { input?: unknown },
                    ) => {
                        ghCalls.push({ command, args, input });
                        return { status: 0, stdout: "https://github.com/x/1", stderr: "" };
                    }) as never,
                },
            });
            expect(code).toBe(0);
        } finally {
            console.log = originalConsoleLog;
        }

        expect(ghCalls).toHaveLength(1);
        // Both calls name the host: `GH_HOST`, or a login at one other host alone, would choose another.
        expect(probes).toContainEqual(["auth", "status", "--hostname", "github.com"]);
        expect(ghCalls[0]?.args.slice(0, 4)).toEqual([
            "issue",
            "create",
            "-R",
            "github.com/ahrav/eidnara",
        ]);
        const titleArg = ghCalls[0]?.args[ghCalls[0].args.indexOf("--title") + 1] ?? "";
        expect(titleArg).toStartWith("[pi] Crash in ");
        expect(titleArg).not.toContain(os.homedir());
        expect(titleArg).not.toContain("abc123");
        const question = prompts.asked.at(-1);
        expect(question?.defaultYes).toBe(false);
        expect(question?.message).toContain("as a public issue on GitHub under your name.");
        expect(question?.message).toContain(
            "You may not be able to delete it yourself. Read the report. Eidnara hides what looks like a secret and cannot know all of them.",
        );
        // What the file holds that the question names is what is posted, and it is masked.
        const [, report = ""] = question?.message.match(/the report at (.+?) as a public/) ?? [];
        const body = readFileSync(report, "utf-8");
        expect(ghCalls[0]?.args.slice(-2)).toEqual(["--body-file", "-"]);
        expect(String(ghCalls[0]?.input)).toBe(body);
        expect(body).toContain("[pi] Crash in ");
        expect(body).not.toContain("abc123");
    });

    it("posts the title that the file holds, and prints no other for a post by hand", async () => {
        const root = makeTempRoot();
        const cwd = makeTempRoot("eidnara-pi-doctor-cwd-");
        writeHealthyFiles(setEnv(root, cwd), cwd);
        const EDITED = "## Title\nCrash & more\n\n## Description\nIt stops\n";
        const calls: { readonly title: string | undefined; readonly input: string }[] = [];
        const printed: string[] = [];
        const originalConsoleLog = console.log;
        console.log = (text: unknown) => void printed.push(String(text));
        /** `answers` holds the answer to each question, and what the user writes into the file ahead of it. */
        const run = async (
            status: number | undefined,
            answers: { readonly write?: string; readonly yes: boolean }[],
        ) => {
            printed.length = 0;
            calls.length = 0;
            const prompts = new MockPrompts({ texts: ["Crash at redwing", "It stops"] });
            prompts.confirm = async (message) => {
                const [, report] = message.match(/the report at (.+?) as a public/) ?? [];
                if (report === undefined) return false;
                const answer = answers.shift();
                if (answer?.write !== undefined) writeFileSync(report, answer.write);
                return answer?.yes ?? false;
            };
            const { deps, ...options } = baseOptions(root, cwd, prompts);
            const code = await runDoctor({
                ...options,
                issue: true,
                deps: {
                    ...deps,
                    reportDirectory: () => makeTempRoot(),
                    ...(status === undefined ? {} : { execFileSync: (() => "") as never }),
                    spawnSync: ((
                        _command: string,
                        args: readonly string[],
                        { input }: { input?: unknown },
                    ) => {
                        calls.push({
                            title: args[args.indexOf("--title") + 1],
                            input: String(input),
                        });
                        return { status, stdout: "", stderr: "" };
                    }) as never,
                },
            });
            expect([code, answers]).toEqual([0, []]);
            return printed.join("\n");
        };
        try {
            const twice = () => [{ write: EDITED, yes: true }, { yes: true }];
            const posted = { title: "Crash & more", input: EDITED };
            expect(await run(0, twice())).toBe("");
            expect(calls).toEqual([posted]);
            // `gh` fails, or the user changes the file and says no.
            expect(`${await run(1, twice())}\n`).toBe(EDITED);
            expect(calls).toEqual([posted]);
            expect(`${await run(0, [{ write: EDITED, yes: false }])}\n`).toBe(EDITED);
            expect(calls).toEqual([]);
            // Where there is no `gh`, nobody was asked about the file.
            expect(await run(undefined, [])).toStartWith("## Title\n[pi] Crash at redwing\n");
            expect(await run(0, [{ yes: true }])).toBe("");
            expect(calls[0]?.title).toBe("[pi] Crash at redwing");
        } finally {
            console.log = originalConsoleLog;
        }
    });

    it("tells of the checkout of the selected session in each part of the report", async () => {
        const root = makeTempRoot();
        const cwd = makeTempRoot("eidnara-pi-doctor-cwd-");
        const other = makeTempRoot("eidnara-pi-doctor-other-");
        const agentDir = setEnv(root, cwd);
        writeHealthyFiles(agentDir, cwd);
        writeFileSync(
            join(root, ".config", "eidnara", "eidnara.jsonc"),
            JSON.stringify({
                history_summarizer: { model: "anthropic/claude-haiku-4-5" },
                host: { connection_file: join(root, "connection.json") },
            }),
        );
        // The selected session began below the root of its checkout, whose configuration does not load.
        const below = join(other, "packages", "one");
        mkdirSync(join(other, ".git"));
        mkdirSync(below, { recursive: true });
        mkdirSync(join(other, ".eidnara"));
        writeFileSync(
            join(other, ".eidnara", "eidnara.jsonc"),
            plain(`{"acme_key¦":1,"protected_tags":8}`),
        );
        for (const [name, directory] of [
            ["a_mine", cwd],
            ["b_other", below],
        ] as const) {
            const sessions = join(agentDir, "sessions", `--${name}--`);
            mkdirSync(sessions, { recursive: true });
            writeFileSync(
                join(sessions, `2026-04-28T12-00-00-000Z_${name}.jsonl`),
                `${JSON.stringify({ type: "session", id: name, cwd: directory })}\n`,
            );
        }
        const originalConsoleLog = console.log;
        console.log = () => {};
        let observed = 0;
        const reportOn = async (id: string) => {
            const prompts = new MockPrompts({ texts: ["Title", `In ${cwd} and ${below}`] });
            prompts.selectOne = async (_message, choices) =>
                choices.find(({ label, value }) => value.includes(id) || label.includes(id))
                    ?.value ?? "no such session";
            const { deps, ...options } = baseOptions(root, cwd, prompts);
            expect(
                await runDoctor({
                    ...options,
                    deps: { ...deps, reportDirectory: () => makeTempRoot() },
                    issue: true,
                    daemonStorage: async () => {
                        observed += 1;
                        return { status: "pass", reason: "healthy", message: "" };
                    },
                }),
            ).toBe(0);
            const path = prompts.messages.join("\n").match(/Report written to (.+)/)?.[1] ?? "";
            return readFileSync(path, "utf-8");
        };
        try {
            const mine = await reportOn("mine");
            expect(mine).toContain("## Project configuration\n- `enabled`: true\n");
            expect(mine).toContain(
                "## Daemon\n- storage: info\n- model 1 of the summarizer: anthropic, claude-haiku-4-5\n",
            );
            expect(observed).toBe(0);

            const others = await reportOn("other");
            expect(others).toContain(
                "## Project configuration\n- `protected_tags`: 8\n- keys that the schema does not know: 1\n",
            );
            expect(others).toContain(
                "## Daemon\n- storage: pass (healthy)\n- models of the summarizer: the configuration cannot be read\n",
            );
            expect(observed).toBe(1);
            // Where the report was asked for is hidden as well.
            expect(others).toContain("In [project] and [project 2]/packages/one\n");
        } finally {
            console.log = originalConsoleLog;
        }
    });

    it("reports user-level Pi paths as unavailable without a home and still checks the project", async () => {
        const root = makeTempRoot();
        const cwd = makeTempRoot("eidnara-pi-doctor-cwd-");
        const agentDir = setEnv(root, cwd);
        writeHealthyFiles(agentDir, cwd);
        delete process.env.HOME;
        delete process.env.PI_CODING_AGENT_DIR;
        delete process.env.XDG_CONFIG_HOME;
        // An empty PATH sends binary detection to its home-relative candidates, the path CI takes.
        const originalPath = process.env.PATH;
        process.env.PATH = "";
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
        const stderr: string[] = [];
        const originalConsoleError = console.error;
        console.error = (message: string) => {
            stderr.push(message);
        };
        // The lookup of a session's project binds `homedir` by its name, past the spy.
        __setProjectIdentityTestHooks({ homeDirectory: () => os.homedir() });
        try {
            const code = await runDoctor({ ...baseOptions(root, cwd, prompts), force: true });

            expect(code).toBe(1);
            const failures = stderr.join("\n");
            expect(failures).toContain("FAIL Pi user-level paths are unavailable");
            expect(failures).toContain("FAIL No user Eidnara config path");
            expect(prompts.messages.join("\n")).toContain(
                "PASS project eidnara.jsonc is valid JSONC",
            );
            // No session of such a user starts, so none has a project.
            expect(prompts.messages.join("\n")).not.toContain("Project: ");
            expect(prompts.messages.join("\n")).not.toContain("allow_home_project");
            // Nothing is written relative to the working directory.
            expect(existsSync(join(cwd, ".pi"))).toBe(false);
            expect(existsSync(join(process.cwd(), ".pi", "agent", "settings.json"))).toBe(false);
        } finally {
            console.error = originalConsoleError;
            __resetProjectIdentityForTests();
            homedirSpy.mockRestore();
            userInfoSpy.mockRestore();
            if (originalPath === undefined) delete process.env.PATH;
            else process.env.PATH = originalPath;
        }
    });

    it("reports an unknown CLI version as info instead of pass-current", async () => {
        const root = makeTempRoot();
        const cwd = makeTempRoot("eidnara-pi-doctor-cwd-");
        const agentDir = setEnv(root, cwd);
        writeHealthyFiles(agentDir, cwd);
        const prompts = new MockPrompts();
        const options = baseOptions(root, cwd, prompts);

        const code = await runDoctor({
            ...options,
            deps: {
                ...options.deps,
                selfVersion: () => "unknown",
            },
        });

        expect(code).toBe(0);
        const output = prompts.messages.join("\n");
        expect(output).toContain("INFO Eidnara for Pi CLI version unknown");
        expect(output).not.toContain("PASS Eidnara for Pi CLI");
    });

    it("fails when `pi --version` prints output that is not a version", async () => {
        const root = makeTempRoot();
        const cwd = makeTempRoot("eidnara-pi-doctor-cwd-");
        const agentDir = setEnv(root, cwd);
        writeHealthyFiles(agentDir, cwd);
        const prompts = new MockPrompts();
        const options = baseOptions(root, cwd, prompts);
        const stderr: string[] = [];
        const originalConsoleError = console.error;
        console.error = (...args: unknown[]) => {
            stderr.push(args.map(String).join(" "));
        };

        let code: number;
        try {
            code = await runDoctor({
                ...options,
                deps: {
                    ...options.deps,
                    getPiVersion: () =>
                        "node:internal/modules/cjs/loader:1228\n  throw err;\nError: Cannot find module",
                },
            });
        } finally {
            console.error = originalConsoleError;
        }

        expect(code).toBe(1);
        const output = prompts.messages.join("\n");
        expect(output).not.toContain("PASS Pi version meets minimum");
        expect(output).not.toContain("detected at");
        expect(stderr.join("\n")).toContain("FAIL Pi CLI at");
        expect(stderr.join("\n")).toContain("printed unrecognized version output");
        expect(stderr.join("\n")).not.toContain("\n  throw err;");
    });

    it("compares Pi's own version line, not a warning that quotes another version", async () => {
        const root = makeTempRoot();
        const cwd = makeTempRoot("eidnara-pi-doctor-cwd-");
        const agentDir = setEnv(root, cwd);
        writeHealthyFiles(agentDir, cwd);
        const prompts = new MockPrompts();
        const options = baseOptions(root, cwd, prompts);
        const stderr: string[] = [];
        const originalConsoleError = console.error;
        console.error = (...args: unknown[]) => {
            stderr.push(args.map(String).join(" "));
        };

        let code: number;
        try {
            code = await runDoctor({
                ...options,
                deps: { ...options.deps, getPiVersion: () => "Node 24.15.0 is deprecated\n0.70.0" },
            });
        } finally {
            console.error = originalConsoleError;
        }

        expect(code).toBe(1);
        expect(prompts.messages.join("\n")).toContain("PASS Pi 0.70.0 detected");
        expect(stderr.join("\n")).toContain("Pi 0.70.0 is older than required 1.8.0");
    });

    it("says what there is for the daemon's own Pi calls: this Pi, what setup fetched, or a copy from before", async () => {
        const root = makeTempRoot();
        const cwd = makeTempRoot("eidnara-pi-doctor-cwd-");
        writeHealthyFiles(setEnv(root, cwd), cwd);
        const data = process.env.XDG_DATA_HOME ?? "";
        let why: string | undefined = "this is Pi 99.0.0";
        let fetched: string | undefined;
        let place: { root: string } | { refused: string } = { root: data };
        const run = () => {
            const prompts = new MockPrompts();
            const options = baseOptions(root, cwd, prompts);
            const runner = { whyNotPinned: () => why, root: () => place, fetchedPi: () => fetched };
            return runCapturing({
                ...options,
                prompts,
                deps: { ...options.deps, runner },
                daemonStorage: observeDaemonStorage(async () =>
                    storageResult("pass", "healthy", null),
                ),
            });
        };
        const releases = pinnedReleases(productionInputs.harnesses.pi);
        const lost =
            "Without a Pi of its own the daemon does not fold history or sort memories for Pi sessions.";
        const toSetup = "o fetch one, run `eidnara setup --harness pi`, which leaves your Pi ";
        const canFetch = isRunnersPlatform();

        const none = await run();
        expect(none.output).toContain(
            `WARN The daemon's own Pi calls need Pi ${anyRelease(releases)} under Node.js ${productionInputs.harness_runtimes.node} from nodejs.org, and this one does not bring them: this is Pi 99.0.0. ${lost}`,
        );
        expect(none.output.includes(toSetup)).toBe(canFetch);
        place = { refused: "It is open to others." };
        expect((await run()).output).not.toContain(toSetup);
        // No Pi helps a machine on which no daemon runs.
        const restore = asUnsupportedMachine();
        const unsupported = await run().finally(restore);
        expect(unsupported.output).not.toContain("The daemon's own Pi calls");
        place = { root: data };
        fetched = "torn";
        const torn = await run();
        expect(torn.output).toContain(
            "this is Pi 99.0.0, and what setup fetched for them is damaged, or of a release that this ",
        );
        expect(torn.output).toContain(lost);
        expect(torn.output.includes(toSetup)).toBe(canFetch);

        // A copy from before goes by its name, and the daemon looks at it.
        const [oldest] = lockedHarnessClosures("pi");
        if (oldest === undefined) throw new Error("the lock names no Pi");
        const copy = join(managedSubtreePath(data), "harness-closures", oldest.manifest_sha256);
        mkdirSync(copy, { recursive: true });
        writeFileSync(join(copy, "manifest.json"), "{}");
        fetched = undefined;
        const copied = await run();
        expect(copied.output).toContain(
            `INFO The daemon has a copy of Pi ${oldest.version} for its own Pi calls from an earlier session, and compares each file of it as it starts. It gets no other from here, since this one does not bring them: this is Pi 99.0.0.`,
        );
        expect(copied.output).not.toContain(lost);
        expect(copied.output.includes(`To fetch Pi ${releases.at(-1)} for them, run `)).toBe(
            canFetch,
        );

        for (const release of releases) {
            fetched = release;
            const { output } = await run();
            expect(output).toContain(`PASS Setup fetched Pi ${release} and Node.js `);
            // An update of Eidnara can name a newer Pi than the one that setup fetched.
            const isOlder = release !== releases.at(-1);
            expect(output.includes(` To fetch Pi ${releases.at(-1)} for them, run `)).toBe(
                canFetch && isOlder,
            );
        }
        // This Pi goes first, whatever is there beside it.
        why = undefined;
        fetched = "torn";
        const own = await run();
        expect(own.output).not.toContain("damaged");
        expect(own.output).toContain("and the Node.js that runs it are, file by file, what ");
        expect(own.output).not.toContain("Setup fetched");
        expect(own.code).toBe(none.code);

        // No session brings the files of this Pi to a daemon that the user's file names.
        writeFileSync(
            join(root, ".config", "eidnara", "eidnara.jsonc"),
            JSON.stringify({ enabled: true, host: { connection_file: "/srv/x/connection.json" } }),
        );
        const named = await run();
        expect(named.output).toContain("INFO Your host.connection_file names a daemon. ");
        expect(named.output).not.toContain("file by file");
    });

    it.if(process.platform !== "win32")(
        "looks at the Pi that it found for the daemon's own Pi calls",
        async () => {
            const root = makeTempRoot();
            const cwd = makeTempRoot("eidnara-pi-doctor-cwd-");
            writeHealthyFiles(setEnv(root, cwd), cwd);
            const pi = join(root, "pi");
            writeFileSync(pi, "#!/bin/sh\n");
            const prompts = new MockPrompts();
            const options = baseOptions(root, cwd, prompts);
            const { runner: _stub, ...deps } = options.deps ?? {};

            const run = await runCapturing({
                ...options,
                prompts,
                deps: {
                    ...deps,
                    detectPiBinary: () => ({ path: pi, source: "path" }),
                    getPiVersion: () => productionInputs.harnesses.pi.version,
                },
                daemonStorage: observeDaemonStorage(async () =>
                    storageResult("pass", "healthy", null),
                ),
            });

            expect(run.output).toContain(
                "and this one does not bring them: its launcher does not show where Pi lies. ",
            );
        },
    );

    it("treats a prerelease of the minimum as older than the minimum", async () => {
        const root = makeTempRoot();
        const cwd = makeTempRoot("eidnara-pi-doctor-cwd-");
        const agentDir = setEnv(root, cwd);
        writeHealthyFiles(agentDir, cwd);
        const prompts = new MockPrompts();
        const options = baseOptions(root, cwd, prompts);
        const stderr: string[] = [];
        const originalConsoleError = console.error;
        console.error = (...args: unknown[]) => {
            stderr.push(args.map(String).join(" "));
        };

        let code: number;
        try {
            code = await runDoctor({
                ...options,
                deps: { ...options.deps, getPiVersion: () => "1.8.0-beta.1" },
            });
        } finally {
            console.error = originalConsoleError;
        }

        expect(code).toBe(1);
        expect(stderr.join("\n")).toContain("Pi 1.8.0-beta.1 is older than required 1.8.0");
    });

    it("does not write a default eidnara.jsonc over an existing eidnara.json in --force mode", async () => {
        const root = makeTempRoot();
        const cwd = makeTempRoot("eidnara-pi-doctor-cwd-");
        const agentDir = setEnv(root, cwd);
        writeHealthyFiles(agentDir, cwd);
        const configDir = join(root, ".config", "eidnara");
        rmSync(join(configDir, "eidnara.jsonc"));
        writeFileSync(join(configDir, "eidnara.json"), JSON.stringify({ enabled: false }));
        const prompts = new MockPrompts();

        const code = await runDoctor({ ...baseOptions(root, cwd, prompts), force: true });

        expect(code).toBe(0);
        expect(existsSync(join(configDir, "eidnara.jsonc"))).toBe(false);
        const output = prompts.messages.join("\n");
        expect(output).toContain("PASS user eidnara.json is valid JSONC");
        expect(output).not.toContain("No user eidnara.jsonc found");
        expect(output).not.toContain("Wrote default Eidnara config");
        expect(output).toContain("Repair attempted; 0 item(s) changed");
    });

    it("reads the last log line without loading a log larger than the tail window", async () => {
        const root = makeTempRoot();
        const cwd = makeTempRoot("eidnara-pi-doctor-cwd-");
        const agentDir = setEnv(root, cwd);
        writeHealthyFiles(agentDir, cwd);
        const logPath = join(root, "eidnara.log");
        const filler = `${"x".repeat(1023)}\n`.repeat(200);
        writeFileSync(logPath, `${filler}final line marker\n\n`);
        process.env.EIDNARA_LOG_PATH = logPath;
        const prompts = new MockPrompts();

        const code = await runDoctor(baseOptions(root, cwd, prompts));

        expect(code).toBe(0);
        const output = prompts.messages.join("\n");
        expect(output).toContain(`Log file: ${logPath} (200 KB)`);
        expect(output).toContain("Last plugin log line: final line marker");
    });

    it("flattens terminal controls out of the echoed last log line", async () => {
        const root = makeTempRoot();
        const cwd = makeTempRoot("eidnara-pi-doctor-cwd-");
        const agentDir = setEnv(root, cwd);
        writeHealthyFiles(agentDir, cwd);
        const logPath = join(root, "eidnara.log");
        writeFileSync(logPath, `first\n[error] provider said\u202e desrever\u001b[2K ok\n`);
        process.env.EIDNARA_LOG_PATH = logPath;
        const prompts = new MockPrompts();

        const code = await runDoctor(baseOptions(root, cwd, prompts));

        expect(code).toBe(0);
        const line = prompts.messages.find((message) => message.includes("Last plugin log line"));
        expect(line).toBeDefined();
        expect(line).toContain("provider said");
        expect(line).toContain("ok");
        for (const forbidden of ["\u202e", "\u001b", "[2K"]) expect(line).not.toContain(forbidden);
    });

    it("treats a local checkout of @eidnara/pi as registered and adds nothing beside it", async () => {
        const root = makeTempRoot();
        const cwd = makeTempRoot("eidnara-pi-doctor-cwd-");
        const agentDir = setEnv(root, cwd);
        writeHealthyFiles(agentDir, cwd);
        const checkout = join(root, "eidnara-pi-checkout");
        mkdirSync(checkout, { recursive: true });
        writeFileSync(join(checkout, "package.json"), JSON.stringify({ name: "@eidnara/pi" }));
        writeFileSync(join(agentDir, "settings.json"), JSON.stringify({ packages: [checkout] }));
        const prompts = new MockPrompts();

        const code = await runDoctor({ ...baseOptions(root, cwd, prompts), force: true });

        expect(code).toBe(0);
        const settings = parseJsonc(readFileSync(join(agentDir, "settings.json"), "utf-8")) as {
            packages?: unknown[];
        };
        expect(settings.packages).toEqual([checkout]);
        const output = prompts.messages.join("\n");
        expect(output).toContain(`PASS @eidnara/pi is registered at ${checkout}`);
        expect(output).toContain("PASS No conflicting Eidnara entries in Pi packages[]");
        expect(output).not.toContain("Added ");
    });

    // Rejects a doctor that passes every entry that loads and says no more, one that fails a checkout registered on
    // purpose, and one that compares the paths as text. The line names the entry's own path, since `pi remove` finds it
    // by that one and not by the real path behind a link.
    it("the_doctor_warns_of_an_entry_that_names_another_install_than_its_own", async () => {
        const root = realpathSync(makeTempRoot());
        const cwd = makeTempRoot("eidnara-pi-doctor-cwd-");
        const agentDir = setEnv(root, cwd);
        writeHealthyFiles(agentDir, cwd);
        const own = join(root, "eidnara-install", "node_modules", "@eidnara", "pi");
        const older = join(root, "older-install");
        mkdirSync(older);
        writeFileSync(join(older, "package.json"), JSON.stringify({ name: "@eidnara/pi" }));
        const toOwn = join(root, "link-to-own");
        symlinkSync(own, toOwn);
        const toOlder = join(root, "link-to-older");
        symlinkSync(older, toOlder);
        const run = async (
            entry: string,
            installed: (() => string) | undefined,
            filters?: Record<string, string[]>,
        ) => {
            const packages = [filters ? { source: entry, ...filters } : entry];
            const settings = JSON.stringify({ packages });
            writeFileSync(join(agentDir, "settings.json"), settings);
            const prompts = new MockPrompts();
            const options = baseOptions(root, cwd, prompts);
            const deps = { ...options.deps, installedPiPackage: installed };
            if (installed === undefined) delete deps.installedPiPackage;
            const { code } = await runCapturing({ ...options, prompts, deps } as typeof options & {
                prompts: MockPrompts;
            });
            const at = prompts.messages.indexOf(
                `success:PASS @eidnara/pi is registered at ${entry}`,
            );
            expect(at).toBeGreaterThan(-1);
            expect(code).toBe(0);
            expect(readFileSync(join(agentDir, "settings.json"), "utf-8")).toBe(settings);
            const warnings = prompts.messages.filter((line) =>
                line.includes(" is another install than "),
            );
            return { behind: prompts.messages[at + 1], warnings };
        };
        const told = (path: string, here = own, out = `with \`pi remove ${path}\``) =>
            `warn:WARN @eidnara/pi at ${path} is another install than this CLI's, which has it at ${here}. Pi loads the entry; where the two are of two builds, its sessions run without memory and folds. Take it out ${out} and run \`eidnara setup --harness pi\``;

        for (const entry of [older, toOlder]) {
            const another = await run(entry, () => own);
            expect(another.behind).toBe(told(entry));
            expect(another.warnings).toEqual([told(entry)]);
        }

        // A filter on the extensions can leave the entry's extension off, and nobody says then that Pi loads it.
        expect((await run(older, () => own, { extensions: [] })).warnings).toEqual([]);
        expect((await run(older, () => own, { skills: [] })).warnings).toEqual([told(older)]);
        const entries = [older, { source: own, extensions: [] }];
        writeFileSync(join(agentDir, "settings.json"), JSON.stringify({ packages: entries }));
        const prompts = new MockPrompts();
        await runCapturing({ ...baseOptions(root, cwd, prompts), prompts });
        expect(prompts.messages).toContain(told(older));
        const named = join(root, "old\nest");
        symlinkSync(older, named);
        const shown = told(named.replace("\n", String.raw`\u000a`), own, "of packages[]");
        expect((await run(named, () => own)).warnings).toEqual([shown]);
        const spaced = join(root, "old one's");
        symlinkSync(older, spaced);
        const [line = ""] = (await run(spaced, () => own)).warnings;
        const [, command = ""] = line.match(/Take it out with `(.+?)` and run/) ?? [];
        const sh = ["-c", `pi() { printf '%s\n' "$@"; }; ${command}`];
        expect(execFileSync("/bin/sh", sh, { encoding: "utf-8" })).toBe(`remove\n${spaced}\n`);

        // Where a test sets no directory, the doctor goes by the package beside this CLI.
        const real = await run(older, undefined);
        expect(real.warnings).toEqual([told(older, installedPiPackage())]);

        // One directory by two names is one install, whichever side the link is on.
        expect((await run(toOwn, () => own)).warnings).toEqual([]);
        expect((await run(own, () => toOwn)).warnings).toEqual([]);
        // With no package beside this CLI there is nothing to compare with, and the entry is told as before.
        const alone = await run(older, () => installedPiPackage(pathToFileURL(root).href));
        expect(alone.warnings).toEqual([]);
    });

    it.each([
        ["a comment", ` // mine\n`],
        ["a last comma", ",\n"],
    ])("fails settings with %s, which Pi does not load, and --force leaves them", async (_what, behind) => {
        const root = makeTempRoot();
        const cwd = makeTempRoot("eidnara-pi-doctor-cwd-");
        const agentDir = setEnv(root, cwd);
        writeHealthyFiles(agentDir, cwd);
        const settingsPath = join(agentDir, "settings.json");
        const before = `{ "packages": [${JSON.stringify(INSTALLED_ENTRY)}]${behind}}`;
        writeFileSync(settingsPath, before);
        for (const force of [false, true]) {
            const prompts = new MockPrompts();
            const options = { ...baseOptions(root, cwd, prompts), prompts, force };

            const { code, output } = await runCapturing(options);

            expect(code).toBe(1);
            expect(output).toContain(`FAIL Could not parse Pi settings ${settingsPath}: Pi reads`);
            expect(output).toContain("as strict JSON and refuses it");
            expect(output).not.toContain("PASS @eidnara/pi is registered");
            expect(readFileSync(settingsPath, "utf-8")).toBe(before);
        }
    });

    it("names a package entry whose directory is gone, and --force registers the installed package in its place", async () => {
        const root = makeTempRoot();
        const cwd = makeTempRoot("eidnara-pi-doctor-cwd-");
        const agentDir = setEnv(root, cwd);
        writeHealthyFiles(agentDir, cwd);
        rmSync(join(root, "eidnara-install"), { recursive: true });
        const settingsPath = join(agentDir, "settings.json");
        const before = JSON.stringify({
            packages: ["npm:first", { source: INSTALLED_ENTRY, skills: [] }, "npm:last"],
        });
        writeFileSync(settingsPath, before);
        const prompts = new MockPrompts();

        const looked = await runCapturing({ ...baseOptions(root, cwd, prompts), prompts });

        expect(looked.code).toBe(1);
        expect(looked.output).toContain(
            `FAIL packages[] names ${join(root, "eidnara-install", "node_modules", "@eidnara", "pi")}, which is not there`,
        );
        expect(looked.output).toContain("Other Pi extensions registered: npm:first, npm:last");
        expect(readFileSync(settingsPath, "utf-8")).toBe(before);

        const repairing = new MockPrompts();
        const repaired = await runCapturing({
            ...baseOptions(root, cwd, repairing),
            prompts: repairing,
            force: true,
        });

        expect(repaired.code).toBe(0);
        expect(repaired.output).toContain(
            `PASS @eidnara/pi is registered at ${installedPiPackage()}`,
        );
        expect(JSON.parse(readFileSync(settingsPath, "utf-8")).packages).toEqual([
            "npm:first",
            { source: installedPiPackage(), skills: [] },
            "npm:last",
        ]);
    });

    it.if(process.platform !== "win32" && process.getuid?.() !== 0)(
        "names an entry that it may not look up, and --force leaves it with its filters",
        async () => {
            const root = makeTempRoot();
            const cwd = makeTempRoot("eidnara-pi-doctor-cwd-");
            const agentDir = setEnv(root, cwd);
            writeHealthyFiles(agentDir, cwd);
            const settingsPath = join(agentDir, "settings.json");
            const install = join(root, "eidnara-install");
            const where = join(install, "node_modules", "@eidnara", "pi");
            const checkout = join(root, "eidnara-pi-checkout");
            mkdirSync(checkout);
            writeFileSync(join(checkout, "package.json"), JSON.stringify({ name: "@eidnara/pi" }));
            const filtered = { source: INSTALLED_ENTRY, extensions: [] };
            const forced = async (packages: unknown[]) => {
                const before = JSON.stringify({ packages });
                writeFileSync(settingsPath, before);
                const prompts = new MockPrompts();
                const options = { ...baseOptions(root, cwd, prompts), prompts, force: true };
                const { code, output } = await runCapturing(options);
                expect(readFileSync(settingsPath, "utf-8")).toBe(before);
                return { code, output };
            };
            const named = `packages[] names ${where}, which cannot be looked up (EACCES)`;
            chmodSync(install, 0o000);
            try {
                const alone = await forced([filtered]);
                expect(alone.code).toBe(1);
                expect(alone.output).toContain(`FAIL ${named}`);
                expect(alone.output).not.toContain("is missing from packages[]");

                const beside = await forced([filtered, checkout]);
                expect(beside.code).toBe(0);
                expect(beside.output).toContain(`WARN ${named}`);
                expect(beside.output).toContain(`PASS @eidnara/pi is registered at ${checkout}`);
            } finally {
                chmodSync(install, 0o755);
            }
        },
    );

    it("fails an npm entry, which Pi cannot load, and --force removes it beside a local one", async () => {
        const root = makeTempRoot();
        const cwd = makeTempRoot("eidnara-pi-doctor-cwd-");
        const agentDir = setEnv(root, cwd);
        writeHealthyFiles(agentDir, cwd);
        const settingsPath = join(agentDir, "settings.json");
        const dead =
            "FAIL packages[] names npm:@eidnara/pi, but this release is not published to the npm registry";
        const check = async (packages: unknown[], force: boolean) => {
            writeFileSync(settingsPath, JSON.stringify({ packages }));
            const prompts = new MockPrompts();
            return runCapturing({ ...baseOptions(root, cwd, prompts), prompts, force });
        };

        const alone = await check(["npm:@eidnara/pi"], false);
        expect(alone.code).toBe(1);
        expect(alone.output).toContain(dead);
        expect(alone.output).not.toContain("PASS @eidnara/pi is registered");

        const beside = await check([INSTALLED_ENTRY, "npm:@eidnara/pi"], true);
        expect(beside.code).toBe(0);
        expect(beside.output).toContain(dead);
        expect(JSON.parse(readFileSync(settingsPath, "utf-8")).packages).toEqual([INSTALLED_ENTRY]);
    });

    it("fails when two local packages are registered", async () => {
        const root = makeTempRoot();
        const cwd = makeTempRoot("eidnara-pi-doctor-cwd-");
        const agentDir = setEnv(root, cwd);
        writeHealthyFiles(agentDir, cwd);
        const checkout = join(root, "eidnara-pi-checkout");
        mkdirSync(checkout, { recursive: true });
        writeFileSync(join(checkout, "package.json"), JSON.stringify({ name: "@eidnara/pi" }));
        writeFileSync(
            join(agentDir, "settings.json"),
            JSON.stringify({ packages: [checkout, INSTALLED_ENTRY] }),
        );
        const prompts = new MockPrompts();
        const originalConsoleError = console.error;
        const stderr: string[] = [];
        console.error = (...args: unknown[]) => {
            stderr.push(args.map(String).join(" "));
        };

        let code: number;
        try {
            code = await runDoctor(baseOptions(root, cwd, prompts));
        } finally {
            console.error = originalConsoleError;
        }

        expect(code).toBe(1);
        expect(stderr.join("\n")).toContain(
            `Multiple Eidnara entries in Pi packages[]: ${checkout}, ${join(agentDir, INSTALLED_ENTRY)}. Pi runs the first of them`,
        );
        expect(stderr.join("\n")).toContain("pi remove <path>");
    });

    /** `doctor --force` on a healthy setup in which `replace` puts something else where the user config's directory was. */
    async function forcedBeside(replace: (configDir: string, root: string) => void) {
        const root = makeTempRoot();
        const cwd = makeTempRoot("eidnara-pi-doctor-cwd-");
        const agentDir = setEnv(root, cwd);
        writeFileSync(
            join(agentDir, "settings.json"),
            JSON.stringify({ packages: [INSTALLED_ENTRY] }),
        );
        installPiPackage(agentDir);
        writeFileSync(join(cwd, ".eidnara", "eidnara.jsonc"), JSON.stringify({ enabled: true }));
        const configDir = join(root, ".config", "eidnara");
        rmSync(configDir, { recursive: true });
        replace(configDir, root);
        const prompts = new MockPrompts();
        const stderr: string[] = [];
        const originalConsoleError = console.error;
        console.error = (...args: unknown[]) => {
            stderr.push(args.map(String).join(" "));
        };
        try {
            const code = await runDoctor({ ...baseOptions(root, cwd, prompts), force: true });
            const output = prompts.messages.join("\n");
            return { code, output, errors: stderr.join("\n"), configDir };
        } finally {
            console.error = originalConsoleError;
        }
    }

    it("names a user config that cannot be read, and --force writes none", async () => {
        const { code, output, errors, configDir } = await forcedBeside((configDir) =>
            writeFileSync(configDir, "not a directory"),
        );
        expect(code).toBe(1);
        expect(errors).toContain("FAIL user eidnara.jsonc cannot be read: ENOTDIR");
        expect(errors).not.toContain("Could not write");
        expect(output).not.toContain("No user eidnara.jsonc found");
        expect(output).toContain("Repair attempted; 0 item(s) changed. ");
        expect(readFileSync(configDir, "utf8")).toBe("not a directory");
    });

    it("judges each file by the daemon's verdict on it, and keeps invalid JSONC for a document that does not parse", async () => {
        const root = makeTempRoot();
        const cwd = makeTempRoot("eidnara-pi-doctor-cwd-");
        writeHealthyFiles(setEnv(root, cwd), cwd);
        const user = join(root, ".config", "eidnara", "eidnara.jsonc");
        const project = join(cwd, ".eidnara", "eidnara.jsonc");
        const settings = join(root, "settings.jsonc");
        writeFileSync(settings, JSON.stringify({ enabled: true }));
        const run = async () => {
            const prompts = new MockPrompts();
            const { code, output } = await runCapturing({
                ...baseOptions(root, cwd, prompts),
                prompts,
                force: true,
                daemonStorage: observeDaemonStorage(async () =>
                    storageResult("pass", "healthy", null),
                ),
            });
            return { code, output };
        };

        rmSync(user);
        symlinkSync(settings, user);
        const linkedUser = await run();
        expect(linkedUser.code).toBe(0);
        expect(linkedUser.output).toContain(`PASS user eidnara.jsonc is valid JSONC: ${user}`);
        expect(linkedUser.output).toContain("PASS project eidnara.jsonc is valid JSONC: ");

        rmSync(project);
        symlinkSync(settings, project);
        const linkedProject = await run();
        expect(linkedProject.code).toBe(1);
        expect(linkedProject.output).toContain(
            "FAIL project eidnara.jsonc cannot be read: a symbolic link in the place of a project's file",
        );
        expect(linkedProject.output).not.toContain("PASS project eidnara.jsonc");
        rmSync(project);

        const latin1 = Buffer.from('{ /* r\u00e9glages */ "enabled": true }', "latin1");
        writeFileSync(settings, latin1);
        const undecodable = await run();
        expect(undecodable.code).toBe(1);
        expect(undecodable.output).toContain(
            "FAIL user eidnara.jsonc cannot be read: not valid UTF-8",
        );
        expect(undecodable.output).not.toContain("invalid JSONC");
        expect(undecodable.output).not.toContain("PASS user eidnara.jsonc");
        expect(readFileSync(settings)).toEqual(latin1);

        for (const [text, where] of [
            ['{\n  "enabled": tru\n}', " at line 2, "],
            ["[]", "expected a JSON object at the document root"],
            ['{ "__proto__": {} }', "unsafe prototype-pollution key at __proto__"],
        ]) {
            writeFileSync(settings, text);
            const unparsed = await run();
            expect(unparsed.code).toBe(1);
            const line = unparsed.output
                .split("\n")
                .find((shown) => shown.startsWith("FAIL user eidnara.jsonc is invalid JSONC: "));
            expect(line).toContain(where);
        }
    });

    // Rejects a doctor that says the sentence and still writes, at the decoded or at the folded place.
    it.each([
        [
            "home-\uFFFD",
            "the name of the directory that `XDG_CONFIG_HOME` gives is not UTF-8. Memory is off until it is.",
        ],
        [
            "missing/../cfg",
            "the path that `XDG_CONFIG_HOME` gives goes up with `..` from a directory that is not there. Memory is off until that directory exists or the `..` is gone.",
        ],
    ])("--force writes no user config under a home that no reader reads: %s", async (home, why) => {
        const root = makeTempRoot();
        const cwd = makeTempRoot("eidnara-pi-doctor-cwd-");
        writeHealthyFiles(setEnv(root, cwd), cwd);
        process.env.XDG_CONFIG_HOME = `${root}/${home}`;
        const before = readdirSync(root, { recursive: true }).sort();
        const prompts = new MockPrompts();

        await runCapturing({ ...baseOptions(root, cwd, prompts), prompts, force: true });

        const output = prompts.messages.join("\n");
        expect(output).toContain(`Eidnara did not read your configuration: ${why}`);
        expect(output).not.toContain("No user eidnara.jsonc found");
        expect(output).not.toContain("Wrote default Eidnara config");
        expect(readdirSync(root, { recursive: true }).sort()).toEqual(before);

        // A key that no schema names ends the load, and its warnings with it.
        writeFileSync(join(cwd, ".eidnara", "eidnara.jsonc"), '{ "no_such_key": 1 }');
        const refused = new MockPrompts();
        await runCapturing({ ...baseOptions(root, cwd, refused), prompts: refused });
        expect(refused.messages).toContain(
            `warn:WARN Eidnara did not read your configuration: ${why}`,
        );
    });

    // Rejects a repair that goes by the checks ahead of it alone.
    it("--force writes no user config once the directory from which the home goes up is gone", async () => {
        const root = makeTempRoot();
        const cwd = makeTempRoot("eidnara-pi-doctor-cwd-");
        writeHealthyFiles(setEnv(root, cwd), cwd);
        const up = join(root, "up");
        mkdirSync(up);
        process.env.XDG_CONFIG_HOME = `${up}/../cfg`;
        const prompts = new MockPrompts();
        // The summary of the checks stands ahead of the repair.
        prompts.log.message = (message) => {
            if (message.startsWith("Summary")) rmSync(up, { recursive: true, force: true });
            return prompts.messages.push(`message:${message}`);
        };

        await runCapturing({ ...baseOptions(root, cwd, prompts), prompts, force: true });

        const output = prompts.messages.join("\n");
        expect(output).toContain("No user eidnara.jsonc found");
        expect(output).not.toContain("Wrote default Eidnara config");
        expect(existsSync(join(root, "cfg"))).toBe(false);
    });

    // One run for each look of the doctor at the variable, with the link made or taken away at that look. The folded place
    // is the user's at no moment: with the link the file behind it is read, and without it none. Rejects a doctor that
    // looks for the fault on one side alone of the path that it makes, and then judges the file at the folded place as
    // the user's. The run without the change is the control: it judges the file behind the link, or says the sentence.
    it.each([
        "comes",
        "goes away",
    ])("judges no file at the folded place where a link %s at any look of a run at the home", async (what) => {
        const root = realpathSync(makeTempRoot());
        const cwd = makeTempRoot("eidnara-pi-doctor-cwd-");
        writeHealthyFiles(setEnv(root, cwd), cwd);
        mkdirSync(join(root, "real", "deep"), { recursive: true });
        for (const home of ["cfg", join("real", "cfg")]) {
            mkdirSync(join(root, home, "eidnara"), { recursive: true });
            writeFileSync(join(root, home, "eidnara", "eidnara.jsonc"), '{ "enabled": true }');
        }
        const makeLink = () => symlinkSync(join("real", "deep"), join(root, "link"));
        const given = process.env;
        let looks = 0;
        for (let changesAt = 0; changesAt <= looks; changesAt++) {
            rmSync(join(root, "link"), { force: true });
            if (what === "goes away") makeLink();
            process.env.XDG_CONFIG_HOME = `${root}/link/../cfg`;
            let reads = 0;
            process.env = new Proxy(given, {
                get(env, name) {
                    if (name === "XDG_CONFIG_HOME" && ++reads === changesAt) {
                        if (what === "comes") makeLink();
                        else rmSync(join(root, "link"));
                    }
                    return env[name as string];
                },
            });
            const prompts = new MockPrompts();
            try {
                await runCapturing({ ...baseOptions(root, cwd, prompts), prompts });
            } finally {
                process.env = given;
            }
            looks = Math.max(looks, reads);
            const judged = prompts.messages.filter((line) => / user eidnara\.jsonc /.test(line));
            const folded = join(root, "cfg", "eidnara");
            const wrong = judged.filter((line) => line.includes(folded));
            expect({ changesAt, wrong }).toEqual({ changesAt, wrong: [] });
            if (changesAt > 0) continue;
            const behind = join(root, "real", "cfg", "eidnara", "eidnara.jsonc");
            expect(judged.map((line) => line.replace(/^.*?PASS /, ""))).toEqual(
                what === "comes" ? [] : [`user eidnara.jsonc is valid JSONC: ${behind}`],
            );
            const said = prompts.messages.filter((line) => line.includes("Eidnara did not read"));
            expect(said).toHaveLength(what === "comes" ? 1 : 0);
        }
        // The variable was read through the stand-in, so the runs behind the first had their change.
        expect(looks).toBeGreaterThan(0);
    });

    it("makes no user config behind a directory link without a target", async () => {
        const { code, errors, configDir } = await forcedBeside((configDir, root) =>
            symlinkSync(join(root, "gone"), configDir),
        );
        expect(code).toBe(1);
        expect(errors).toContain("FAIL user eidnara.jsonc cannot be read: ENOENT");
        expect(errors).not.toContain("Could not write");
        expect(existsSync(configDir)).toBe(false);
    });

    it.if(process.platform !== "win32" && process.getuid?.() !== 0)(
        "exits non-zero when --force cannot write the default user config",
        async () => {
            const { code, output, errors } = await forcedBeside((configDir) =>
                mkdirSync(configDir, { mode: 0o500 }),
            );
            expect(code).toBe(1);
            expect(errors).toContain("FAIL Could not write");
            expect(output).toContain("Repair attempted; 0 item(s) changed, 1 item(s) failed");
            expect(output).toContain("outro:Doctor could not complete the requested repair");
            expect(output).not.toContain("Doctor repair complete");
        },
    );
});
