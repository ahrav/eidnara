import { Database } from "bun:sqlite";
import { afterEach, beforeEach, describe, expect, it, mock, spyOn } from "bun:test";
import { execFileSync } from "node:child_process";
import {
    chmodSync,
    existsSync,
    mkdirSync,
    mkdtempSync,
    readdirSync,
    readFileSync,
    realpathSync,
    renameSync,
    rmSync,
    statSync,
    symlinkSync,
    writeFileSync,
} from "node:fs";
import os, { tmpdir } from "node:os";
import { dirname, join } from "node:path";
import { pathToFileURL } from "node:url";
import { shownFilePath } from "@eidnara/opencode/config/schema/eidnara";
import {
    __resetProjectIdentityForTests,
    __setProjectIdentityTestHooks,
} from "@eidnara/opencode/features/context/project-identity";
import { detectConflicts } from "@eidnara/opencode/shared/conflict-detector";
import {
    DAEMON_RESTART_STEP,
    RESTART_OTHER_INSTANCES_STEP,
} from "@eidnara/opencode/shared/fold-authority-status";
import * as hostLifecycle from "@eidnara/opencode/shared/host-lifecycle";
import { managedSubtreePath } from "@eidnara/opencode/shared/host-lifecycle/paths";
import { MEMORY_EXTRACTION_WAITS_NOTICE } from "@eidnara/opencode/shared/memory-capture";
import * as configDirs from "@eidnara/opencode/shared/opencode-config-dir";
import { CAPTURE_QUEUE } from "@eidnara/opencode/testing/capture-queue-block";
import { checkoutTree, OWN_PROJECT_SENTENCE } from "@eidnara/opencode/testing/checkout-tree";
import { plain } from "@eidnara/opencode/testing/plain";
import { parse as parseJsonc } from "comment-json";
import productionInputs from "../../../../release/production-inputs.lock.json";
import { DISABLED_LINE } from "../lib/__tests__/disabled-line";
import { countCheckoutAsBuilt, layPlugin, openCodeLayers } from "../lib/__tests__/opencode-layers";
import { expectStoreFromBefore } from "../lib/__tests__/store-from-before";
import * as installedPackage from "../lib/installed-package";
import * as prompts from "../lib/prompts";
import { log } from "../lib/prompts";
import {
    type DaemonStorageObservation,
    EXPLICIT_CONNECTION_STORAGE,
    observeDaemonStorage,
} from "./daemon";
import { runDoctor as runDoctorHere } from "./doctor-opencode";

/** Reads no daemon, so no test depends on the install of this machine. A test of the daemon's line passes its own `daemonStorage`. */
const runDoctor: typeof runDoctorHere = (options) =>
    runDoctorHere({ daemonStorage: async () => undefined, ...options });

const ENV_KEYS = [
    "HOME",
    "XDG_CONFIG_HOME",
    "XDG_DATA_HOME",
    "PATH",
    "OPENCODE_CONFIG_DIR",
    "OPENCODE_CONFIG",
    "OPENCODE_CONFIG_CONTENT",
    "OPENCODE_DISABLE_AUTOCOMPACT",
    "OPENCODE_DISABLE_PRUNE",
    "OPENCODE_DISABLE_PROJECT_CONFIG",
    "OPENCODE_TUI_CONFIG",
    "EIDNARA_LOG_PATH",
] as const;

const tempDirs: string[] = [];
const originalEnv = new Map<string, string | undefined>();
const originalFetch = globalThis.fetch;

function makeTempDir(prefix = "eidnara-doctor-"): string {
    const dir = realpathSync(mkdtempSync(join(tmpdir(), prefix)));
    tempDirs.push(dir);
    return dir;
}

function snapshotEnv(): void {
    for (const key of ENV_KEYS) originalEnv.set(key, process.env[key]);
}

let checkoutIsBuilt: ReturnType<typeof countCheckoutAsBuilt>;
beforeEach(() => {
    checkoutIsBuilt = countCheckoutAsBuilt();
});

afterEach(() => {
    checkoutIsBuilt.mockRestore();
    for (const [key, value] of originalEnv) {
        if (value === undefined) delete process.env[key];
        else process.env[key] = value;
    }
    originalEnv.clear();
    globalThis.fetch = originalFetch;
    for (const dir of tempDirs.splice(0)) {
        rmSync(dir, { recursive: true, force: true });
    }
});

/**
 * The fixture isolates every path doctor touches: `HOME`, the XDG config and
 * data roots, and `PATH` (which carries only a fake `opencode` binary so the
 * host's real installation cannot leak into detection).
 */
/** The release the harness closure pins, which the doctor requires. */
const OPENCODE_VERSION = productionInputs.harnesses.opencode.version;

function installIsolatedHome(): { configDir: string; opencodeConfigPath: string } {
    snapshotEnv();
    delete process.env.OPENCODE_DISABLE_PROJECT_CONFIG;
    const root = makeTempDir();
    const binDir = join(root, "bin");
    const configHome = join(root, ".config");
    const configDir = join(configHome, "opencode");
    mkdirSync(binDir, { recursive: true });
    mkdirSync(configDir, { recursive: true });

    const fakeOpenCode = join(binDir, "opencode");
    writeFileSync(fakeOpenCode, `#!/bin/sh\necho ${OPENCODE_VERSION}\n`);
    chmodSync(fakeOpenCode, 0o755);

    process.env.HOME = root;
    process.env.XDG_CONFIG_HOME = configHome;
    process.env.XDG_DATA_HOME = join(root, ".local", "share");
    process.env.PATH = binDir;
    // The default is one place for every process of this user, so a doctor would read the log of the machine.
    process.env.EIDNARA_LOG_PATH = join(root, "eidnara.log");
    delete process.env.OPENCODE_CONFIG_DIR;
    // The conflict detector reads these as extra config layers; the host's own config must not leak in.
    delete process.env.OPENCODE_CONFIG;
    delete process.env.OPENCODE_CONFIG_CONTENT;
    delete process.env.OPENCODE_DISABLE_AUTOCOMPACT;
    delete process.env.OPENCODE_DISABLE_PRUNE;
    delete process.env.OPENCODE_TUI_CONFIG;

    mkdirSync(join(configHome, "eidnara"), { recursive: true });
    writeJsonc(join(configHome, "eidnara", "eidnara.jsonc"), {
        history_summarizer: { model: "anthropic/claude-haiku-4-5" },
    });

    const opencodeConfigPath = join(configDir, "opencode.jsonc");
    return { configDir, opencodeConfigPath };
}

function installThrowingFetch(): unknown[] {
    const fetchCalls: unknown[] = [];
    globalThis.fetch = ((input: unknown) => {
        fetchCalls.push(input);
        throw new Error("network access is disabled in this test");
    }) as unknown as typeof fetch;
    return fetchCalls;
}

/** A line of the doctor without the word for how it was judged. */
const unjudged = (line: string): string => line.replace(/^(?:PASS|WARN|FAIL) /, "");

function captureDoctorLog(): { errors: string[]; successes: string[]; restore: () => void } {
    const errors: string[] = [];
    const successes: string[] = [];
    const errorSpy = spyOn(log, "error").mockImplementation((message: string) => {
        errors.push(unjudged(message));
    });
    const successSpy = spyOn(log, "success").mockImplementation((message: string) => {
        successes.push(unjudged(message));
    });
    return {
        errors,
        successes,
        restore: () => {
            errorSpy.mockRestore();
            successSpy.mockRestore();
        },
    };
}

function writeJsonc(path: string, value: unknown): void {
    writeFileSync(path, `${JSON.stringify(value, null, 2)}\n`);
}

/** The repository's plugin package by its directory URL, the entry setup writes. */
const PLUGIN_ENTRY = pathToFileURL(join(import.meta.dir, "..", "..", "..", "opencode-plugin")).href;
const REGISTERED_TUI = { plugin: [PLUGIN_ENTRY] };
// `detectConflicts` treats an absent `compaction` block as `auto: true`.
const REGISTERED_PLUGIN = {
    plugin: [PLUGIN_ENTRY],
    compaction: { auto: false, prune: false },
};
const CONFLICTING_PLUGIN = { plugin: [PLUGIN_ENTRY], compaction: { auto: true } };
const isRoot = typeof process.getuid === "function" && process.getuid() === 0;

describe("doctor OpenCode conflict repair", () => {
    it("reports a native compaction conflict, repairs it only under --force, and never touches the network", async () => {
        const { configDir, opencodeConfigPath } = installIsolatedHome();
        writeJsonc(opencodeConfigPath, CONFLICTING_PLUGIN);
        writeJsonc(join(configDir, "tui.jsonc"), REGISTERED_TUI);
        const fetchCalls = installThrowingFetch();

        const { errors, successes, restore } = captureDoctorLog();

        try {
            const detectCode = await runDoctor({});

            expect(detectCode).toBe(1);
            expect(errors).toContain(
                "Conflict: OpenCode auto-compaction is enabled (compaction.auto=true)",
            );
            expect(successes.some((message) => message.startsWith("Fixed:"))).toBe(false);
            const untouched = parseJsonc(readFileSync(opencodeConfigPath, "utf-8")) as {
                compaction?: { auto?: boolean };
            };
            expect(untouched.compaction?.auto).toBe(true);

            errors.length = 0;
            successes.length = 0;

            const repairCode = await runDoctor({ force: true });

            expect(repairCode).toBe(0);
            expect(errors).toContain(
                "Conflict: OpenCode auto-compaction is enabled (compaction.auto=true)",
            );
            expect(successes).toContain("Fixed: Disabled auto-compaction");
            const repaired = parseJsonc(readFileSync(opencodeConfigPath, "utf-8")) as {
                plugin?: unknown[];
                compaction?: { auto?: boolean; prune?: boolean };
            };
            expect(repaired.compaction?.auto).toBe(false);
            // Only `auto` conflicted, so the fixer leaves `prune` untouched.
            expect(repaired.compaction?.prune).toBeUndefined();
            expect(repaired.plugin).toEqual([PLUGIN_ENTRY]);

            errors.length = 0;
            const cleanCode = await runDoctor({});
            expect(cleanCode).toBe(0);
            expect(errors.some((message) => message.startsWith("Conflict:"))).toBe(false);

            expect(fetchCalls).toEqual([]);
        } finally {
            restore();
        }
    });

    it("leaves native compaction on under --force while the server plugin is unregistered", async () => {
        const { configDir, opencodeConfigPath } = installIsolatedHome();
        writeJsonc(opencodeConfigPath, { plugin: [], compaction: { auto: true } });
        writeJsonc(join(configDir, "tui.jsonc"), REGISTERED_TUI);
        const cwd = makeTempDir("eidnara-doctor-project-");
        const { errors, successes, restore } = captureDoctorLog();

        try {
            const code = await runDoctor({ force: true, cwd });

            expect(code).toBe(1);
            expect(successes.some((message) => message.startsWith("Fixed:"))).toBe(false);
            expect(errors).toContain(
                "Plugin @eidnara/opencode is not registered in opencode.jsonc",
            );
            expect(
                errors.some((message) => message.startsWith("Leaving conflicts in place:")),
            ).toBe(true);
            const untouched = parseJsonc(readFileSync(opencodeConfigPath, "utf-8")) as {
                compaction?: { auto?: boolean };
            };
            expect(untouched.compaction?.auto).toBe(true);
        } finally {
            restore();
        }
    });

    it.each([
        {
            label: "a project-only config file",
            register: (cwd: string) => {
                mkdirSync(join(cwd, ".opencode"), { recursive: true });
                writeJsonc(join(cwd, ".opencode", "opencode.json"), { plugin: [PLUGIN_ENTRY] });
            },
        },
        {
            label: "OPENCODE_CONFIG_CONTENT",
            register: () => {
                process.env.OPENCODE_CONFIG_CONTENT = JSON.stringify({ plugin: [PLUGIN_ENTRY] });
            },
        },
    ])("counts a plugin registration supplied through $label and lets --force repair the conflict", async ({
        register,
    }) => {
        const { configDir, opencodeConfigPath } = installIsolatedHome();
        writeJsonc(opencodeConfigPath, { plugin: [], compaction: { auto: true } });
        writeJsonc(join(configDir, "tui.jsonc"), REGISTERED_TUI);
        const cwd = makeTempDir("eidnara-doctor-project-");
        register(cwd);
        const { errors, successes, restore } = captureDoctorLog();

        try {
            const code = await runDoctor({ force: true, cwd });

            expect(code).toBe(0);
            expect(
                successes.some((message) =>
                    message.startsWith("Plugin registered in another loaded OpenCode config layer"),
                ),
            ).toBe(true);
            expect(successes).toContain("Fixed: Disabled auto-compaction");
            expect(
                errors.some((message) => message.startsWith("Leaving conflicts in place:")),
            ).toBe(false);
        } finally {
            restore();
        }
    });

    it.each([
        ["only a package name", () => ["@eidnara/opencode"], true],
        ["a package name before a local entry", () => ["@eidnara/opencode", PLUGIN_ENTRY], false],
        ["a package name after a local entry", () => [PLUGIN_ENTRY, "@eidnara/opencode"], false],
    ])("with %s in opencode.jsonc, --force fails and repairs only when a local entry exists", async (_label, plugins, autoStaysOn) => {
        const { configDir, opencodeConfigPath } = installIsolatedHome();
        writeJsonc(opencodeConfigPath, { plugin: plugins(), compaction: { auto: true } });
        writeJsonc(join(configDir, "tui.jsonc"), REGISTERED_TUI);
        const cwd = makeTempDir("eidnara-doctor-project-");
        const { errors, successes, restore } = captureDoctorLog();

        try {
            const code = await runDoctor({ force: true, cwd });

            expect(code).toBe(1);
            expect(successes.includes("Fixed: Disabled auto-compaction")).toBe(!autoStaysOn);
            expect(
                errors.some((message) => message.startsWith("Leaving conflicts in place:")),
            ).toBe(autoStaysOn);
            expect(
                errors.some((message) =>
                    message.startsWith(
                        "Leaving conflicts in place: doctor found no local @eidnara/opencode entry",
                    ),
                ),
            ).toBe(autoStaysOn);
            expect(
                (
                    parseJsonc(readFileSync(opencodeConfigPath, "utf-8")) as {
                        compaction: { auto: boolean };
                    }
                ).compaction.auto,
            ).toBe(autoStaysOn);
        } finally {
            restore();
        }
    });

    it("counts no package-name entry in another layer and leaves native compaction on under --force", async () => {
        const { configDir, opencodeConfigPath } = installIsolatedHome();
        writeJsonc(opencodeConfigPath, { plugin: [], compaction: { auto: true } });
        writeJsonc(join(configDir, "tui.jsonc"), REGISTERED_TUI);
        const cwd = makeTempDir("eidnara-doctor-project-");
        mkdirSync(join(cwd, ".opencode"), { recursive: true });
        writeJsonc(join(cwd, ".opencode", "opencode.json"), { plugin: ["@eidnara/opencode"] });
        const { errors, successes, restore } = captureDoctorLog();

        try {
            const code = await runDoctor({ force: true, cwd });

            expect(code).toBe(1);
            expect(successes).not.toContain("Fixed: Disabled auto-compaction");
            expect(
                errors.some((message) => message.startsWith("Leaving conflicts in place:")),
            ).toBe(true);
            expect(JSON.parse(readFileSync(opencodeConfigPath, "utf-8")).compaction.auto).toBe(
                true,
            );
        } finally {
            restore();
        }
    });

    it.if(process.platform !== "win32")(
        "fails on a FIFO opencode.jsonc instead of blocking on it",
        async () => {
            const mkfifo = execFileSync("which", ["mkfifo"], { encoding: "utf8" }).trim();
            const { configDir, opencodeConfigPath } = installIsolatedHome();
            execFileSync(mkfifo, [opencodeConfigPath]);
            writeJsonc(join(configDir, "tui.jsonc"), REGISTERED_TUI);
            const { errors, restore } = captureDoctorLog();

            try {
                const started = performance.now();
                const code = await runDoctor({});

                expect(performance.now() - started).toBeLessThan(5_000);
                expect(code).toBe(1);
                expect(errors.some((message) => message.includes("not a regular file"))).toBe(true);
            } finally {
                restore();
            }
        },
    );

    // Rejects a doctor that calls a file valid JSONC which the plugin and the daemon both refuse.
    it("fails on a user config nested past the bound of the loaders", async () => {
        const { configDir, opencodeConfigPath } = installIsolatedHome();
        writeJsonc(opencodeConfigPath, REGISTERED_TUI);
        writeJsonc(join(configDir, "tui.jsonc"), REGISTERED_TUI);
        const nested = `${"[".repeat(127)}${"]".repeat(127)}`;
        const eidnara = join(configDir, "..", "eidnara");
        writeFileSync(join(eidnara, "nested"), nested);
        const { errors, successes, restore } = captureDoctorLog();
        try {
            for (const written of [nested, "{file:./nested}"]) {
                errors.length = 0;
                writeFileSync(join(eidnara, "eidnara.jsonc"), `{"protected_tags":${written}}`);
                expect(await runDoctor({})).toBe(1);
                expect(errors).toContain(
                    "Eidnara user eidnara.jsonc parse failed: nested deeper than 127 levels",
                );
            }
            expect(successes).not.toContain("Eidnara user eidnara.jsonc parses as valid JSONC");
        } finally {
            restore();
        }
    });

    it("fails when EIDNARA_LOG_PATH names a directory instead of a log file", async () => {
        const { configDir, opencodeConfigPath } = installIsolatedHome();
        writeJsonc(opencodeConfigPath, REGISTERED_TUI);
        writeJsonc(join(configDir, "tui.jsonc"), REGISTERED_TUI);
        const logDir = makeTempDir("eidnara-doctor-log-dir-");
        process.env.EIDNARA_LOG_PATH = logDir;
        const { errors, restore } = captureDoctorLog();

        try {
            const code = await runDoctor({});

            expect(code).toBe(1);
            expect(errors).toContain(
                `Log file ${logDir} exists but could not be read: not a regular file`,
            );
        } finally {
            restore();
        }
    });

    it("returns 1 when --force repairs a conflict but another failure remains", async () => {
        const { configDir, opencodeConfigPath } = installIsolatedHome();
        writeJsonc(opencodeConfigPath, CONFLICTING_PLUGIN);
        writeJsonc(join(configDir, "tui.jsonc"), { plugin: [] });
        const cwd = makeTempDir("eidnara-doctor-project-");
        const { errors, successes, restore } = captureDoctorLog();

        try {
            const code = await runDoctor({ force: true, cwd });

            expect(code).toBe(1);
            expect(successes).toContain("Fixed: Disabled auto-compaction");
            expect(errors).toContain(
                "TUI sidebar plugin @eidnara/opencode is not registered in tui.jsonc",
            );
        } finally {
            restore();
        }
    });

    it.skipIf(isRoot)(
        "reports a failed --force repair and returns 1 instead of throwing",
        async () => {
            const { configDir, opencodeConfigPath } = installIsolatedHome();
            writeJsonc(opencodeConfigPath, CONFLICTING_PLUGIN);
            writeJsonc(join(configDir, "tui.jsonc"), REGISTERED_TUI);
            // The fixer replaces the file through a temporary sibling, so only a read-only
            // directory refuses the write.
            chmodSync(configDir, 0o555);
            const cwd = makeTempDir("eidnara-doctor-project-");
            const { errors, successes, restore } = captureDoctorLog();

            try {
                const code = await runDoctor({ force: true, cwd });

                expect(code).toBe(1);
                expect(
                    errors.some((message) => message.startsWith("Conflict repair failed:")),
                ).toBe(true);
                expect(successes.some((message) => message.startsWith("Fixed:"))).toBe(false);
                const untouched = parseJsonc(readFileSync(opencodeConfigPath, "utf-8")) as {
                    compaction?: { auto?: boolean };
                };
                expect(untouched.compaction?.auto).toBe(true);
            } finally {
                chmodSync(configDir, 0o755);
                restore();
            }
        },
    );

    it("names the settings without effect in the user's file, and none in a project's", async () => {
        const { configDir } = installIsolatedHome();
        const cwd = makeTempDir("eidnara-doctor-project-");
        mkdirSync(join(cwd, ".eidnara"), { recursive: true });
        const { restore } = captureDoctorLog();
        const warns: string[] = [];
        const warnSpy = spyOn(log, "warn").mockImplementation((m: string) => {
            warns.push(m);
        });
        const run = async (user: unknown) => {
            writeJsonc(join(configDir, "..", "eidnara", "eidnara.jsonc"), user);
            writeJsonc(join(cwd, ".eidnara", "eidnara.jsonc"), {
                sqlite: { cache_size_mb: 256 },
                memory_reviewer: { enabled: false },
            });
            warns.length = 0;
            await runDoctor({ cwd });
            return warns.filter((m) => m.includes("have no effect"));
        };
        const ofTheProject =
            "Ignoring sqlite.* from project config (no effect: nothing reads it, whichever file sets it).";
        try {
            expect(await run({ history_summarizer: { model: "openai/gpt-6" } })).toEqual([]);
            const said = await run({
                history_summarizer: { model: "openai/gpt-6", prompt: "Be brief." },
                disabled_hooks: ["a-hook"],
            });
            expect(said).toEqual([
                expect.stringContaining(
                    "have no effect: disabled_hooks, history_summarizer.prompt.",
                ),
            ]);
            expect(warns.filter((m) => m.includes("sqlite"))).toEqual([
                expect.stringContaining(ofTheProject),
            ]);
            // One key in both files is told of both, and neither says that it does something.
            expect(await run({ sqlite: { cache_size_mb: 128 } })).toEqual([
                expect.stringContaining("have no effect: sqlite."),
            ]);
            expect(warns.filter((m) => m.includes(ofTheProject))).toHaveLength(1);
            expect(warns.filter((m) => m.includes("memory_reviewer"))).toEqual([
                expect.stringContaining(
                    "memory_reviewer.enabled: false in this project's file keeps this project out of review; its other memory_reviewer keys are ignored (they need your own file).",
                ),
            ]);
        } finally {
            warnSpy.mockRestore();
            restore();
        }
    });

    it("names history_summarizer.disable as the cause that nothing folds", async () => {
        const { configDir, opencodeConfigPath } = installIsolatedHome();
        writeJsonc(join(configDir, "..", "eidnara", "eidnara.jsonc"), {
            history_summarizer: { model: "openai/gpt-6", disable: true },
        });
        writeJsonc(opencodeConfigPath, { plugin: [], compaction: { auto: false } });
        const { restore } = captureDoctorLog();
        const infos: string[] = [];
        const infoSpy = spyOn(log, "info").mockImplementation((m: string) => {
            infos.push(m);
        });
        try {
            await runDoctor({ cwd: makeTempDir("eidnara-doctor-project-") });
            expect(infos).toContain(
                "Fold authority: Eidnara does not fold (history_summarizer.disable is true: no memory is taken from new messages or reviewed either, and OpenCode's own compaction may be off as well)",
            );
        } finally {
            infoSpy.mockRestore();
            restore();
        }
    });

    it("reports the fold authority and repairs a native-folds auto=false without a registered plugin", async () => {
        const { configDir, opencodeConfigPath } = installIsolatedHome();
        writeJsonc(join(configDir, "..", "eidnara", "eidnara.jsonc"), {});
        writeJsonc(opencodeConfigPath, { plugin: [], compaction: { auto: false } });
        writeJsonc(join(configDir, "tui.jsonc"), REGISTERED_TUI);
        const cwd = makeTempDir("eidnara-doctor-project-");
        const { errors, successes, restore } = captureDoctorLog();
        const infos: string[] = [];
        const warns: string[] = [];
        const infoSpy = spyOn(log, "info").mockImplementation((m: string) => {
            infos.push(m);
        });
        const warnSpy = spyOn(log, "warn").mockImplementation((m: string) => {
            warns.push(unjudged(m));
        });

        try {
            await runDoctor({ force: true, cwd });

            expect(infos).toContain(
                "Fold authority: OpenCode's native compaction folds (no summarizer model is configured)",
            );
            expect(infos.some((m) => m.includes(DAEMON_RESTART_STEP))).toBe(true);
            expect(infos.some((m) => m.includes(RESTART_OTHER_INSTANCES_STEP))).toBe(true);
            expect(warns.some((m) => m.includes("no fold authority"))).toBe(true);
            expect(successes).toContain("Fixed: Enabled auto-compaction");
            expect(errors.some((m) => m.startsWith("Leaving conflicts in place:"))).toBe(false);
            const repaired = parseJsonc(readFileSync(opencodeConfigPath, "utf-8")) as {
                compaction?: { auto?: boolean };
            };
            expect(repaired.compaction?.auto).toBe(true);
            expect(warns.some((m) => m.startsWith("Still unresolved after repair:"))).toBe(false);
        } finally {
            infoSpy.mockRestore();
            warnSpy.mockRestore();
            restore();
        }
    });

    it("turns auto back on under native folds even when a DCP conflict blocks the other repairs", async () => {
        const { configDir, opencodeConfigPath } = installIsolatedHome();
        writeJsonc(join(configDir, "..", "eidnara", "eidnara.jsonc"), {});
        writeJsonc(opencodeConfigPath, {
            plugin: ["@tarquinen/opencode-dcp"],
            compaction: { auto: false },
        });
        writeJsonc(join(configDir, "tui.jsonc"), REGISTERED_TUI);
        const cwd = makeTempDir("eidnara-doctor-project-");
        const { errors, successes, restore } = captureDoctorLog();
        const messages: string[] = [];
        const outros: string[] = [];
        const messageSpy = spyOn(log, "message").mockImplementation((m: string) => {
            messages.push(m);
        });
        const outroSpy = spyOn(prompts, "outro").mockImplementation((m: string) => {
            outros.push(m);
        });

        try {
            expect(await runDoctor({ force: true, cwd })).toBe(1);

            expect(errors.some((m) => m.startsWith("Leaving conflicts in place:"))).toBe(true);
            expect(successes).toContain("Fixed: Enabled auto-compaction");
            const repaired = parseJsonc(readFileSync(opencodeConfigPath, "utf-8")) as {
                plugin?: unknown[];
                compaction?: { auto?: boolean };
            };
            expect(repaired.compaction?.auto).toBe(true);
            expect(repaired.plugin).toEqual(["@tarquinen/opencode-dcp"]);
            const failCount = Number(
                messages.find((m) => m.startsWith("Summary:"))?.match(/FAIL (\d+)/)?.[1],
            );
            expect(outros).toEqual([
                `Fixed 1 issue(s); ${failCount - 1} issue(s) still need manual attention. Restart OpenCode to apply the fixes.`,
            ]);
        } finally {
            messageSpy.mockRestore();
            outroSpy.mockRestore();
            restore();
        }
    });

    it("treats a configuration that does not load as unresolved and leaves host settings alone", async () => {
        const { configDir, opencodeConfigPath } = installIsolatedHome();
        writeJsonc(join(configDir, "..", "eidnara", "eidnara.jsonc"), {
            compaction: { enabled: "false" },
        });
        const original = { plugin: ["@eidnara/opencode"], compaction: { auto: false } };
        writeJsonc(opencodeConfigPath, original);
        writeJsonc(join(configDir, "tui.jsonc"), REGISTERED_TUI);
        const { errors, successes, restore } = captureDoctorLog();

        try {
            expect(await runDoctor({ force: true })).toBe(1);

            expect(errors.some((m) => m.includes("the fold authority is unresolved"))).toBe(true);
            expect(successes.some((m) => m.startsWith("Fixed:"))).toBe(false);
            expect(parseJsonc(readFileSync(opencodeConfigPath, "utf-8"))).toEqual(original);
        } finally {
            restore();
        }
    });

    it("names a user file that the daemon cannot decode, says where OpenCode's own compaction is off too, and calls it valid nowhere", async () => {
        const { configDir, opencodeConfigPath } = installIsolatedHome();
        const eidnaraConfig = join(configDir, "..", "eidnara", "eidnara.jsonc");
        writeJsonc(join(configDir, "tui.jsonc"), REGISTERED_TUI);
        const { errors, successes, restore } = captureDoctorLog();
        const warns: string[] = [];
        const warnSpy = spyOn(log, "warn").mockImplementation((message: string) => {
            warns.push(unjudged(message));
        });

        try {
            for (const [enabled, auto, unfolded] of [
                [true, false, 1],
                [true, true, 0],
                [false, false, 0],
            ] as const) {
                const text = `{ /* r\u00e9glages */ "enabled": ${enabled}, "history_summarizer": { "model": "a/b" } }`;
                writeFileSync(eidnaraConfig, Buffer.from(text, "latin1"));
                writeJsonc(opencodeConfigPath, { plugin: [PLUGIN_ENTRY], compaction: { auto } });
                const before = readFileSync(opencodeConfigPath, "utf-8");
                for (const lines of [errors, successes, warns]) lines.length = 0;
                expect(await runDoctor({ force: true })).toBe(1);

                const authority = errors.filter((m) =>
                    m.includes("the fold authority is unresolved"),
                );
                expect(authority).toHaveLength(1);
                expect(authority[0]).toContain(
                    `${eidnaraConfig}: not valid UTF-8, so Eidnara's daemon does not read it`,
                );
                expect(warns.filter((m) => m.includes("transient"))).toEqual([
                    `[user config] ${eidnaraConfig}: the file does not read as a JSON object, so retention.transient_tools cannot be read and every tool's result is transient: Eidnara keeps, summarizes and captures none until you repair the file and start your harness again`,
                ]);
                expect(successes.filter((m) => m.includes("parses as valid JSONC"))).toEqual([]);
                const nobody = warns.filter((m) =>
                    m.startsWith(
                        "OpenCode's auto-compaction is off in its configuration as well, so a new session has no compaction at all",
                    ),
                );
                expect({ enabled, auto, count: nobody.length }).toEqual({
                    enabled,
                    auto,
                    count: unfolded,
                });
                expect(readFileSync(opencodeConfigPath, "utf-8")).toBe(before);
            }
            // A reference in the list is replaced by no one, so one that is not closed leaves the file whole.
            writeFileSync(
                eidnaraConfig,
                '{ "retention": { "transient_tools": ["{env:MADE_UP"] }, "history_summarizer": { "model": "a/b" } }',
            );
            for (const lines of [errors, successes, warns]) lines.length = 0;
            await runDoctor({ force: true });
            expect(successes.filter((m) => m.includes("parses as valid JSONC"))).toHaveLength(1);
            expect(warns.filter((m) => m.includes("tool's result is transient"))).toHaveLength(1);
        } finally {
            warnSpy.mockRestore();
            restore();
        }
    });

    it("an_unread_json_beside_a_jsonc_is_a_warning_of_the_doctor", async () => {
        const { configDir, opencodeConfigPath } = installIsolatedHome();
        writeJsonc(opencodeConfigPath, REGISTERED_PLUGIN);
        writeJsonc(join(configDir, "tui.jsonc"), REGISTERED_TUI);
        const user = join(configDir, "..", "eidnara", "eidnara.jsonc");
        writeJsonc(user, {});
        const line = `WARN [user config] ${user}: the eidnara.json beside it is not read. Move what it sets into this file.`;
        const cwd = makeTempDir("eidnara-doctor-project-");
        const { restore } = captureDoctorLog();
        const warnings: string[] = [];
        const summaries: string[] = [];
        const spies = [
            spyOn(log, "warn").mockImplementation((message) => void warnings.push(message)),
            spyOn(log, "message").mockImplementation((message) => void summaries.push(message)),
        ];
        const run = async (dir = cwd) => {
            warnings.length = 0;
            summaries.length = 0;
            const code = await runDoctor({ cwd: dir });
            const named = warnings.filter((w) => /beside it|more config warning/.test(w));
            return { code, named, warned: Number(summaries.join().match(/WARN (\d+)/)?.[1]) };
        };
        try {
            const alone = await run();
            expect(alone).toMatchObject({ code: 0, named: [] });
            expect(alone.warned).toBeGreaterThanOrEqual(0);
            writeJsonc(user.slice(0, -1), { memory: { auto_capture: false } });
            expect(await run()).toEqual({ code: 0, named: [line], warned: alone.warned + 1 });
            // The doctor looks at each run: the line goes with the file.
            rmSync(user.slice(0, -1));
            expect(await run()).toEqual(alone);
            writeJsonc(user.slice(0, -1), {});
            // In a folder below a checkout's root the daemon goes by the session's own pair, which is named behind the warning on
            // its file and ahead of the user's, whether or not the root holds a file.
            const own = join(cwd, "sub", ".eidnara", "eidnara.jsonc");
            const roots = join(cwd, ".eidnara", "eidnara.jsonc");
            for (const made of [join(cwd, ".git"), join(own, "..")])
                mkdirSync(made, { recursive: true });
            for (const path of [own, own.slice(0, -1)]) writeJsonc(path, {});
            const below = `WARN [config] ${own}: the eidnara.json beside it is not read. Move what it sets into this file.`;
            expect(await run(join(cwd, "sub"))).toMatchObject({ code: 0, named: [below, line] });
            // The root's file has none beside it, and is not the one that is looked at. The line stays where the session's file
            // is refused for a setting, behind which the doctor ends with 1.
            mkdirSync(join(roots, ".."));
            writeJsonc(roots, {});
            for (const [text, code] of [
                ["{}", 0],
                ['{"compaction":{"edits":1,"__proto__":{}}}', 1],
            ] as const) {
                writeFileSync(own, text);
                expect(await run(join(cwd, "sub"))).toMatchObject({ code, named: [below, line] });
                const first = warnings.findIndex((w) => w.includes("is not the project's file"));
                expect(warnings.slice(first, first + 2)).toEqual([expect.any(String), below]);
            }
            // A link in its place is refused whole, as a project's, and gets none.
            rmSync(own);
            symlinkSync(roots, own);
            expect(await run(join(cwd, "sub"))).toMatchObject({ named: [line] });
            // The doctor cuts a configuration's warnings off behind four, and the pair's is the first of them.
            writeFileSync(
                user,
                '{ "memory": { "enabled": 1, "enabled": 1, "auto_capture": 1, "auto_capture": 1 } }',
            );
            const more = expect.stringContaining("more config warning(s)");
            expect(await run()).toMatchObject({ named: [line, more] });
        } finally {
            for (const spy of spies) spy.mockRestore();
            restore();
        }
    });

    it("a_name_not_in_force_is_a_warning_of_the_doctor", async () => {
        const { configDir, opencodeConfigPath } = installIsolatedHome();
        writeJsonc(opencodeConfigPath, REGISTERED_PLUGIN);
        writeJsonc(join(configDir, "tui.jsonc"), REGISTERED_TUI);
        const user = join(configDir, "..", "eidnara", "eidnara.jsonc");
        writeJsonc(user, {});
        const cwd = makeTempDir("eidnara-doctor-project-");
        const project = join(cwd, ".eidnara", "eidnara.jsonc");
        mkdirSync(join(cwd, ".eidnara"));
        writeJsonc(project, { principal: "tovik" });
        const { restore } = captureDoctorLog();
        const warnings: string[] = [];
        const spy = spyOn(log, "warn").mockImplementation((message) => void warnings.push(message));
        const run = async () => {
            warnings.length = 0;
            const code = await runDoctor({ cwd });
            return { code, told: warnings.filter((line) => /principal|tovik|No eid/.test(line)) };
        };
        const unread = (tier: string, file: string, place: string) =>
            `WARN [${tier} config] ${file} writes a "principal", and Eidnara does not read a name there. No name is in force: what Eidnara keeps of what you state is kept for the project, and any of its sessions can be given it. Write the name into ${place}, then start Pi or OpenCode again.`;
        try {
            expect(await run()).toEqual({ code: 0, told: [unread("project", project, user)] });
            rmSync(project);
            writeJsonc(user, { principal: "tovik" });
            process.env.OPENCODE_CONFIG_DIR = configDir;
            const xdg = (process.env.XDG_CONFIG_HOME = makeTempDir("eidnara-doctor-xdg-"));
            const told = unread("user", user, join(xdg, "eidnara", "eidnara.jsonc"));
            const none = "WARN No eidnara.jsonc found — using defaults";
            expect(await run()).toEqual({ code: 0, told: [none, told] });
        } finally {
            spy.mockRestore();
            restore();
        }
    });

    // Rejects a doctor that is silent where no tier file stands, and one that lists the file at the decoded or the folded place
    // as the user's.
    it("says why no user's file is read under a home that was not decoded or not resolved, and lists none", async () => {
        const { configDir } = installIsolatedHome();
        const root = join(configDir, "..", "..");
        const cwd = makeTempDir("eidnara-doctor-project-");
        const { successes, restore } = captureDoctorLog();
        const warns: string[] = [];
        const warnSpy = spyOn(log, "warn").mockImplementation((message: string) => {
            warns.push(unjudged(message));
        });
        try {
            for (const [home, stands, why] of [
                [
                    "home-\uFFFD",
                    "home-\uFFFD",
                    "the name of the directory that `XDG_CONFIG_HOME` gives is not UTF-8. Memory is off until it is.",
                ],
                [
                    "missing/../cfg",
                    "cfg",
                    "the path that `XDG_CONFIG_HOME` gives goes up with `..` from a directory that is not there. Memory is off until that directory exists or the `..` is gone.",
                ],
            ]) {
                process.env.XDG_CONFIG_HOME = `${root}/${home}`;
                for (const text of [undefined, { memory: { enabled: true } }]) {
                    for (const lines of [successes, warns]) lines.length = 0;
                    if (text !== undefined) {
                        mkdirSync(join(root, stands, "eidnara"), { recursive: true });
                        writeJsonc(join(root, stands, "eidnara", "eidnara.jsonc"), text);
                    }
                    expect(await runDoctor({ cwd })).toBe(1);
                    const said = warns.filter((line) =>
                        line.includes(`Eidnara did not read your configuration: ${why}`),
                    );
                    expect(said).toHaveLength(1);
                    expect(warns.join("\n")).not.toContain("No eidnara.jsonc found");
                    expect(successes.join("\n")).not.toContain("Eidnara user");
                }
                // A key that no schema names ends the load, and its warnings with it.
                const project = join(cwd, ".eidnara");
                mkdirSync(project, { recursive: true });
                writeJsonc(join(project, "eidnara.jsonc"), { no_such_key: 1 });
                warns.length = 0;
                expect(await runDoctor({ cwd })).toBe(1);
                expect(warns).toContain(`Eidnara did not read your configuration: ${why}`);
                rmSync(project, { recursive: true });
            }
        } finally {
            warnSpy.mockRestore();
            restore();
        }
    });

    // One run for each look of the doctor at the variable, with the link made or taken away at that look. The folded place
    // is the user's at no moment: with the link the file behind it is read, and without it none. Rejects a doctor that
    // looks for the fault on one side alone of the path that it makes, and then lists the file at the folded place. The
    // run without the change is the control: it lists the file behind the link, or says the sentence.
    it.each([
        "comes",
        "goes away",
    ])("lists no file at the folded place where a link %s at any look of a run at the home", async (what) => {
        const { configDir } = installIsolatedHome();
        const root = join(configDir, "..", "..");
        const cwd = makeTempDir("eidnara-doctor-project-");
        mkdirSync(join(root, "real", "deep"), { recursive: true });
        for (const home of ["cfg", join("real", "cfg")]) {
            mkdirSync(join(root, home, "eidnara"), { recursive: true });
            writeJsonc(join(root, home, "eidnara", "eidnara.jsonc"), { memory: { enabled: true } });
        }
        const makeLink = () => symlinkSync(join("real", "deep"), join(root, "link"));
        const { successes, restore } = captureDoctorLog();
        const warns: string[] = [];
        const warnSpy = spyOn(log, "warn").mockImplementation((message: string) => {
            warns.push(unjudged(message));
        });
        // Each run says some dozen lines of its own.
        const infoSpy = spyOn(log, "info").mockImplementation(() => {});
        const given = process.env;
        try {
            let looks = 0;
            for (let changesAt = 0; changesAt <= looks; changesAt++) {
                rmSync(join(root, "link"), { force: true });
                if (what === "goes away") makeLink();
                process.env.XDG_CONFIG_HOME = `${root}/link/../cfg`;
                for (const lines of [successes, warns]) lines.length = 0;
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
                await runDoctor({ cwd });
                process.env = given;
                looks = Math.max(looks, reads);
                const listed = successes.filter((line) => line.startsWith("Eidnara user config: "));
                const folded = join(root, "cfg", "eidnara");
                const wrong = listed.filter((line) => line.includes(folded));
                expect({ changesAt, wrong }).toEqual({ changesAt, wrong: [] });
                if (changesAt > 0) continue;
                const behind = join(root, "real", "cfg", "eidnara", "eidnara.jsonc");
                expect(listed).toEqual(what === "comes" ? [] : [`Eidnara user config: ${behind}`]);
                const said = warns.filter((line) => line.includes("Eidnara did not read"));
                expect(said).toHaveLength(what === "comes" ? 1 : 0);
            }
            // The variable was read through the stand-in, so the runs behind the first had their change.
            expect(looks).toBeGreaterThan(0);
        } finally {
            process.env = given;
            infoSpy.mockRestore();
            warnSpy.mockRestore();
            restore();
        }
    });

    it("names the project of a session in its working directory, and below a checkout's root the other root too", async () => {
        installIsolatedHome();
        const tree = checkoutTree();
        tempDirs.push(tree.base);
        const infos: string[] = [];
        const { restore } = captureDoctorLog();
        const infoSpy = spyOn(log, "info").mockImplementation((message: string) => {
            infos.push(message);
        });
        const named = async (cwd: string) => {
            infos.length = 0;
            await runDoctor({ cwd });
            expect(infos.some((message) => message.startsWith("Fold authority: "))).toBe(true);
            const at = infos.findIndex((message) => message.startsWith("Project: "));
            return at < 0 ? [] : infos.slice(at, at + 2);
        };
        const line = (project: string) =>
            `Project: ${project}. Memory is kept under this path; another worktree or clone has its own.`;
        const git = mock((): never => {
            throw new Error("the doctor asked git for a project's identity");
        });
        const hooks = { execFileSync: git as unknown as typeof execFileSync };
        __setProjectIdentityTestHooks(hooks);
        try {
            const [project, next] = await named(tree.first);
            expect(project).toBe(line(tree.first));
            expect(next).not.toMatch(/of its own|A session's memory/);
            expect(await named(tree.below)).toEqual([
                line(tree.first),
                `Where Eidnara already holds a memory or a message under ${tree.below}, OpenCode's block, capture and list go by that there.`,
            ]);
            expect(await named(tree.linked)).toEqual([line(tree.linked), OWN_PROJECT_SENTENCE]);
            // A session in the home directory has no project until the user's file allows one.
            const home = String(process.env.HOME);
            __setProjectIdentityTestHooks({ ...hooks, homeDirectory: () => home });
            expect(await named(home)).toEqual([]);
            const file = join(home, ".config", "eidnara", "eidnara.jsonc");
            writeJsonc(file, { allow_home_project: true });
            expect((await named(home))[0]).toBe(line(realpathSync(home)));
            expect(git).not.toHaveBeenCalled();
        } finally {
            __resetProjectIdentityForTests();
            infoSpy.mockRestore();
            restore();
        }
    });

    // Rejects a doctor that warns in every folder, and one that says nothing of a folder without a project.
    it("warns that a session has no project where the project root is the home directory, until the user's file allows one", async () => {
        const { configDir, opencodeConfigPath } = installIsolatedHome();
        writeJsonc(opencodeConfigPath, REGISTERED_PLUGIN);
        writeJsonc(join(configDir, "tui.jsonc"), REGISTERED_TUI);
        const home = String(process.env.HOME);
        const [below, project] = [join(home, "notes"), join(home, "work")];
        for (const made of [join(home, ".git"), below, join(project, ".git")])
            mkdirSync(made, { recursive: true });
        const infos: string[] = [];
        const warns: string[] = [];
        const spies = [
            spyOn(log, "success").mockImplementation(() => {}),
            spyOn(log, "error").mockImplementation(() => {}),
            spyOn(log, "info").mockImplementation((line) => void infos.push(line)),
            spyOn(log, "warn").mockImplementation((line) => void warns.push(line)),
            spyOn(log, "message").mockImplementation((line) => void infos.push(line)),
        ];
        const run = async (cwd: string, settings: object | string) => {
            infos.length = 0;
            warns.length = 0;
            const file = join(home, ".config", "eidnara", "eidnara.jsonc");
            writeFileSync(file, typeof settings === "string" ? settings : JSON.stringify(settings));
            await runDoctor({ cwd });
            return {
                noProject: [...infos, ...warns].filter((line) =>
                    line.includes("has no project for a session"),
                ),
                project: infos.filter((line) => line.startsWith("Project: ")).length,
                warned: Number(infos.join("\n").match(/Summary: PASS \d+ \/ WARN (\d+)/)?.[1]),
            };
        };
        __setProjectIdentityTestHooks({ homeDirectory: () => home });
        try {
            const allowed = await run(below, { allow_home_project: true });
            expect(allowed).toMatchObject({ noProject: [], project: 1 });
            for (const cwd of [below, home])
                for (const settings of [{}, { allow_home_project: false }])
                    expect(await run(cwd, settings)).toEqual({
                        noProject: [
                            'WARN Eidnara has no project for a session in this directory: its project root is your home directory, which is a project only where your own file sets "allow_home_project": true.',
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
            mkdirSync(join(home, ".eidnara"));
            writeFileSync(join(home, ".eidnara", "eidnara.jsonc"), cut);
            expect(await run(below, {})).toMatchObject({ noProject });
            expect(noProject).toHaveLength(1);
        } finally {
            __resetProjectIdentityForTests();
            for (const spy of spies) spy.mockRestore();
        }
    });

    it("does not say that Eidnara folds beside a project tier that it cannot look at", async () => {
        const { configDir, opencodeConfigPath } = installIsolatedHome();
        writeJsonc(opencodeConfigPath, REGISTERED_PLUGIN);
        writeJsonc(join(configDir, "tui.jsonc"), REGISTERED_TUI);
        const cwd = makeTempDir("eidnara-doctor-project-");
        const infos: string[] = [];
        const { errors, restore } = captureDoctorLog();
        const infoSpy = spyOn(log, "info").mockImplementation((message: string) => {
            infos.push(message);
        });
        const authority = () => infos.splice(0).filter((m) => m.startsWith("Fold authority: "));

        try {
            await runDoctor({ cwd });
            expect(authority()).toEqual([expect.stringContaining("Eidnara folds")]);

            // A file in the place of the directory fails each look below it, for root as well.
            writeFileSync(join(cwd, ".eidnara"), "");
            errors.length = 0;
            expect(await runDoctor({ cwd })).toBe(1);
            const reason = `${join(cwd, ".eidnara", "eidnara.jsonc")}: failed to read config: ENOTDIR`;
            expect(authority()).toEqual([expect.stringContaining(`unresolved (${reason}`)]);
            expect(errors.some((m) => m.includes(reason))).toBe(true);
        } finally {
            infoSpy.mockRestore();
            restore();
        }
    });
});

describe("doctor OpenCode read-only checks", () => {
    it("says by a word how it judged each line, as many of each as the summary counts", async () => {
        const { configDir, opencodeConfigPath } = installIsolatedHome();
        writeJsonc(opencodeConfigPath, CONFLICTING_PLUGIN);
        writeJsonc(join(configDir, "tui.jsonc"), REGISTERED_TUI);
        const cwd = makeTempDir("eidnara-doctor-project-");
        mkdirSync(join(cwd, ".eidnara"));
        // A project cannot turn this one on, and the doctor warns of the try.
        writeJsonc(join(cwd, ".eidnara", "eidnara.jsonc"), {
            memory: { pasted_text: { enabled: true } },
        });
        const lines: [string, string][] = [];
        const summaries: string[] = [];
        const spies = [
            spyOn(log, "success").mockImplementation((line) => void lines.push(["PASS", line])),
            spyOn(log, "warn").mockImplementation((line) => void lines.push(["WARN", line])),
            spyOn(log, "error").mockImplementation((line) => void lines.push(["FAIL", line])),
            spyOn(log, "message").mockImplementation((line) => void summaries.push(line)),
        ];
        try {
            await runDoctor({ cwd });
            expect(lines.filter(([word, line]) => !line.startsWith(`${word} `))).toEqual([]);
            const [passed, warned, failed] = ["PASS", "WARN", "FAIL"].map(
                (word) => lines.filter(([judged]) => judged === word).length,
            );
            expect(Math.min(passed ?? 0, warned ?? 0, failed ?? 0)).toBeGreaterThan(0);
            expect(summaries).toEqual([
                `Summary: PASS ${passed} / WARN ${warned} / FAIL ${failed}`,
            ]);
        } finally {
            for (const spy of spies) spy.mockRestore();
        }
    });

    it("says whether pasted blocks can be kept, from the user's own file, and what OpenCode puts in the way", async () => {
        const { configDir, opencodeConfigPath } = installIsolatedHome();
        writeJsonc(opencodeConfigPath, REGISTERED_PLUGIN);
        writeJsonc(join(configDir, "tui.jsonc"), REGISTERED_TUI);
        const cwd = makeTempDir("eidnara-doctor-project-");
        const userConfig = join(configDir, "..", "eidnara", "eidnara.jsonc");
        const off = { history_summarizer: { model: "anthropic/claude-haiku-4-5" } };
        const memory = { pasted_text: { enabled: true } };
        const on = { ...off, memory };
        mkdirSync(join(cwd, ".eidnara"), { recursive: true });
        writeJsonc(join(cwd, ".eidnara", "eidnara.jsonc"), { memory });
        const { restore } = captureDoctorLog();
        const infos: string[] = [];
        const infoSpy = spyOn(log, "info").mockImplementation((message: string) => {
            infos.push(message);
        });
        const said = async (config: unknown, force = false) => {
            infos.length = 0;
            writeJsonc(userConfig, config);
            const code = await runDoctor({ cwd, force });
            const lines = infos.filter((message) => message.startsWith("Pasted blocks"));
            return { code, line: lines.join("\n") };
        };
        const kept =
            "Pasted blocks, by the files that doctor reads: memory.pasted_text.enabled is true, so fenced blocks of new messages can be kept for search.";
        const none =
            "Pasted blocks, by the files that doctor reads: memory.pasted_text.enabled is true, but new messages give none: ";

        try {
            const without = await said(off);
            expect(without.line).toStartWith(
                "Pasted blocks, by the files that doctor reads: no new one is kept.",
            );
            // The line never decides the exit code.
            expect(await said(on)).toEqual({ code: without.code, line: kept });

            process.env.OPENCODE_DISABLE_PROJECT_CONFIG = "1";
            expect((await said(on)).line).toBe(
                `${none}OPENCODE_DISABLE_PROJECT_CONFIG is set, and OpenCode's sessions save nothing under it.`,
            );
            delete process.env.OPENCODE_DISABLE_PROJECT_CONFIG;

            writeJsonc(opencodeConfigPath, { ...REGISTERED_PLUGIN, plugin: [] });
            expect((await said(on)).line).toBe(
                `${none}doctor found no entry in OpenCode's configuration that loads Eidnara.`,
            );
            process.env.OPENCODE_CONFIG_CONTENT = JSON.stringify({ plugin: [PLUGIN_ENTRY] });
            expect((await said(on)).line).toBe(kept);
            delete process.env.OPENCODE_CONFIG_CONTENT;

            writeJsonc(opencodeConfigPath, CONFLICTING_PLUGIN);
            const conflicting = await said(off);
            expect(await said(on)).toEqual({
                code: conflicting.code,
                line: `${none}a conflict named above turns Eidnara off.`,
            });
            // A conflict that this run repairs stands in nobody's way.
            expect((await said(on, true)).line).toBe(kept);
        } finally {
            infoSpy.mockRestore();
            restore();
        }
    });

    it("warns that the daemon may open too few files, and says nothing of a daemon that may open enough", async () => {
        const { configDir, opencodeConfigPath } = installIsolatedHome();
        writeJsonc(opencodeConfigPath, REGISTERED_PLUGIN);
        writeJsonc(join(configDir, "tui.jsonc"), REGISTERED_TUI);
        const cwd = makeTempDir("eidnara-doctor-project-");
        const { restore } = captureDoctorLog();
        const warnings: string[] = [];
        const warnSpy = spyOn(log, "warn").mockImplementation((message: string) => {
            warnings.push(unjudged(message));
        });
        try {
            for (const openFiles of [{ limit: 700, needed: 864 }, undefined]) {
                warnings.length = 0;
                await runDoctor({
                    cwd,
                    daemonStorage: async () => ({
                        status: "pass",
                        message: "",
                        ...(openFiles === undefined ? {} : { openFiles }),
                    }),
                });
                const said = warnings.filter((line) => line.includes("files at once"));
                expect(said).toEqual(
                    openFiles === undefined
                        ? []
                        : [expect.stringContaining("may open 700 files at once and needs 864 ")],
                );
            }
        } finally {
            warnSpy.mockRestore();
            restore();
        }
    });

    it("warns that messages wait for a summarizer and when they can be dropped, until a model is named", async () => {
        const { configDir, opencodeConfigPath } = installIsolatedHome();
        writeJsonc(opencodeConfigPath, REGISTERED_PLUGIN);
        writeJsonc(join(configDir, "tui.jsonc"), REGISTERED_TUI);
        const cwd = makeTempDir("eidnara-doctor-project-");
        const userConfig = join(configDir, "..", "eidnara", "eidnara.jsonc");
        const { restore } = captureDoctorLog();
        const warns: string[] = [];
        const warnSpy = spyOn(log, "warn").mockImplementation((message: string) => {
            warns.push(unjudged(message));
        });
        try {
            for (const [config, warned] of [
                [{}, true],
                [{ history_summarizer: { model: "anthropic/claude-haiku-4-5" } }, false],
            ] as const) {
                warns.length = 0;
                writeJsonc(userConfig, config);
                await runDoctor({ cwd });
                const warning = `By the files that doctor reads: ${MEMORY_EXTRACTION_WAITS_NOTICE}`;
                expect(warns.includes(warning)).toBe(warned);
            }
        } finally {
            warnSpy.mockRestore();
            restore();
        }
    });

    it("says that messages wait also while the user's own key turns the summarizer off", async () => {
        const { configDir, opencodeConfigPath } = installIsolatedHome();
        writeJsonc(opencodeConfigPath, REGISTERED_PLUGIN);
        writeJsonc(join(configDir, "tui.jsonc"), REGISTERED_TUI);
        const cwd = makeTempDir("eidnara-doctor-project-");
        const { restore } = captureDoctorLog();
        const infos: string[] = [];
        const infoSpy = spyOn(log, "info").mockImplementation((message: string) => {
            infos.push(message);
        });
        try {
            for (const [disable, times] of [
                [true, 1],
                [false, 0],
            ] as const) {
                infos.length = 0;
                writeJsonc(join(configDir, "..", "eidnara", "eidnara.jsonc"), {
                    history_summarizer: { model: "openai/gpt-6", disable },
                });
                await runDoctor({ cwd });
                const lead = "By the files that doctor reads: What you say still waits ";
                expect(infos.filter((line) => line.startsWith(lead))).toHaveLength(times);
            }
        } finally {
            infoSpy.mockRestore();
            restore();
        }
    });

    it("warns of a summarizer that the daemon cannot call, though OpenCode can", async () => {
        const { configDir, opencodeConfigPath } = installIsolatedHome();
        writeJsonc(opencodeConfigPath, REGISTERED_PLUGIN);
        writeJsonc(join(configDir, "tui.jsonc"), REGISTERED_TUI);
        const cwd = makeTempDir("eidnara-doctor-project-");
        const { restore } = captureDoctorLog();
        const warns: string[] = [];
        const warnSpy = spyOn(log, "warn").mockImplementation((message: string) => {
            warns.push(unjudged(message));
        });
        try {
            for (const [model, times] of [
                ["github-copilot/gpt-5.4", 1],
                ["openai/gpt-6", 0],
            ] as const) {
                warns.length = 0;
                const config = { history_summarizer: { model } };
                writeJsonc(join(configDir, "..", "eidnara", "eidnara.jsonc"), config);
                await runDoctor({ cwd });
                const said = warns.filter((line) =>
                    line.startsWith(`The daemon cannot call ${model}, `),
                );
                expect(said).toHaveLength(times);
            }
        } finally {
            warnSpy.mockRestore();
            restore();
        }
    });

    it("names each file that turns a memory switch off as it is written, and the switch", async () => {
        const { configDir, opencodeConfigPath } = installIsolatedHome();
        writeJsonc(opencodeConfigPath, REGISTERED_PLUGIN);
        writeJsonc(join(configDir, "tui.jsonc"), REGISTERED_TUI);
        const cwd = makeTempDir("eidnara-doctor-project-");
        mkdirSync(join(cwd, ".eidnara"));
        const user = join(configDir, "..", "eidnara", "eidnara.jsonc");
        const project = join(cwd, ".eidnara", "eidnara.jsonc");
        const { successes, restore } = captureDoctorLog();
        const infos: string[] = [];
        const infoSpy = spyOn(log, "info").mockImplementation((message: string) => {
            infos.push(message);
        });
        const lines = async (ofUser: string, ofProject: string) => {
            infos.length = 0;
            successes.length = 0;
            writeFileSync(user, ofUser);
            writeFileSync(project, ofProject);
            await runDoctor({ cwd });
            return infos.filter((line) => line.includes("Memory switches"));
        };
        const off = '{ "memory": { "enabled": false } } // mine';
        const inject = '{ "memory": { "auto_inject": { "enabled": false } } }';
        try {
            expect(await lines("{}", off)).toEqual([
                `Memory switches: ${project} holds memory.enabled: false.`,
            ]);
            expect(await lines(inject, "{}")).toEqual([
                `Memory switches: ${user} holds memory.auto_inject.enabled: false.`,
            ]);
            const capture = '{ "memory": { "auto_capture": false } }';
            expect(await lines(capture, capture)).toEqual([
                `Memory switches: ${user} holds memory.auto_capture: false.`,
                `Memory switches: ${project} holds memory.auto_capture: false.`,
            ]);
            const text = '{ "memory": { "enabled": "false" } }';
            expect(await lines(text, text)).toEqual([]);
            // The variable makes a literal `false` of this file, which is valid behind it alone.
            process.env.EIDNARA_LOG_PATH = "false";
            const variable = '{ "memory": { "enabled": {env:EIDNARA_LOG_PATH} } }';
            expect(await lines(variable, "{}")).toEqual([]);
            expect(successes).toContain(
                "Eidnara user eidnara.jsonc parses as valid JSONC only behind the replacement of its tokens",
            );
            expect(successes).toContain("Eidnara project eidnara.jsonc parses as valid JSONC");
        } finally {
            infoSpy.mockRestore();
            restore();
        }
    });

    it("ends by sending to the warnings where one stands, and praises only where none does", async () => {
        const { configDir, opencodeConfigPath } = installIsolatedHome();
        writeJsonc(opencodeConfigPath, REGISTERED_PLUGIN);
        writeJsonc(join(configDir, "tui.jsonc"), REGISTERED_TUI);
        const userConfig = join(process.env.XDG_CONFIG_HOME ?? "", "eidnara", "eidnara.jsonc");
        writeJsonc(userConfig, { history_summarizer: { model: "openai/gpt-6" } });
        const cwd = makeTempDir("eidnara-doctor-project-");
        const { restore } = captureDoctorLog();
        const warnings: string[] = [];
        const last: string[] = [];
        const spies = [
            spyOn(log, "warn").mockImplementation((line) => void warnings.push(line)),
            spyOn(prompts, "outro").mockImplementation((line) => void last.push(line)),
        ];
        const id = "readiness.storage";
        const checks = [{ id, status: "pass", reason: "healthy", remediation: null }];
        const run = (failures: object) =>
            runDoctor({
                cwd,
                daemonStorage: observeDaemonStorage(
                    async () => ({ state: "running", checks, ...failures }) as never,
                ),
            });
        try {
            expect(await run({})).toBe(0);
            expect(warnings).toEqual([]);
            const models = [{ position: 1, cause: "credential_refused" }];
            const opencode = { model_chain_digest: "0", models };
            expect(await run({ summarizer_failures: { opencode } })).toBe(0);
            expect(warnings).toHaveLength(1);
            expect(last).toEqual([
                "Everything looks good! ✨",
                "Nothing failed, but 1 warning stands above. Look for WARN.",
            ]);
        } finally {
            for (const spy of spies) spy.mockRestore();
            restore();
        }
    });

    it("the_doctor_warns_where_messages_wait_behind_failed_tries", async () => {
        const { configDir, opencodeConfigPath } = installIsolatedHome();
        writeJsonc(opencodeConfigPath, REGISTERED_PLUGIN);
        writeJsonc(join(configDir, "tui.jsonc"), REGISTERED_TUI);
        const userConfig = join(process.env.XDG_CONFIG_HOME ?? "", "eidnara", "eidnara.jsonc");
        const history_summarizer = { model: "openai/gpt-6" };
        writeJsonc(userConfig, { history_summarizer });
        const cwd = makeTempDir("eidnara-doctor-project-");
        const id = "readiness.storage";
        const checks = [{ id, status: "pass", reason: "healthy", remediation: null }];
        const run = async (more: object) => {
            const { restore } = captureDoctorLog();
            const warnings: string[] = [];
            const last: string[] = [];
            const spies = [
                spyOn(log, "warn").mockImplementation((line) => void warnings.push(line)),
                spyOn(prompts, "outro").mockImplementation((line) => void last.push(line)),
            ];
            try {
                const daemon = { state: "running", checks, ...more } as never;
                await runDoctor({ cwd, daemonStorage: observeDaemonStorage(async () => daemon) });
                return [...warnings, ...last];
            } finally {
                for (const spy of spies) spy.mockRestore();
                restore();
            }
        };
        const failing = { memory_capture: { ...CAPTURE_QUEUE, retrying: 2, paused: 1 } };
        expect(await run(failing)).toEqual([
            expect.stringMatching(
                /^WARN 3 messages on this data root were tried and still wait to be read for memory;/,
            ),
            "Nothing failed, but 1 warning stands above. Look for WARN.",
        ]);
        const praise = ["Everything looks good! ✨"];
        expect(await run({})).toEqual(praise);
        expect(await run({ memory_capture: { ...CAPTURE_QUEUE, waiting: 4 } })).toEqual(praise);
        writeJsonc(userConfig, {
            history_summarizer,
            host: { connection_file: "/srv/x/connection.json" },
        });
        expect(await run(failing)).toEqual(praise);
    });

    it("a_store_from_before_is_named_with_its_place_and_day", async () => {
        const { configDir, opencodeConfigPath } = installIsolatedHome();
        writeJsonc(opencodeConfigPath, REGISTERED_PLUGIN);
        writeJsonc(join(configDir, "tui.jsonc"), REGISTERED_TUI);
        let refused: string[] = [];
        const run = async (daemonStorage?: DaemonStorageObservation) => {
            const infos: string[] = [];
            const infoSpy = spyOn(log, "info").mockImplementation((line) => void infos.push(line));
            const { errors, restore } = captureDoctorLog();
            try {
                await runDoctor(daemonStorage ? { daemonStorage } : {});
                refused = errors;
                expect(infos).not.toContain(DISABLED_LINE);
                return infos.filter((line) => line.startsWith("A store from before"));
            } finally {
                infoSpy.mockRestore();
                restore();
            }
        };
        await expectStoreFromBefore(process.env.XDG_DATA_HOME ?? "", run);
        const told = (status: string) => {
            const reason = "storage_unavailable";
            const id = "readiness.storage";
            const checks = [{ id, status, reason, remediation: "inspect_storage" }];
            return observeDaemonStorage(async () => ({ state: "running", checks }) as never);
        };
        expect(await run(told("warn"))).toHaveLength(1);
        expect(await run(told("fail"))).toEqual([]);
        expect(refused).toEqual([
            "Daemon check readiness.storage: fail (storage_unavailable) remediation=inspect_storage",
        ]);
        const userConfig = join(process.env.XDG_CONFIG_HOME ?? "", "eidnara", "eidnara.jsonc");
        writeJsonc(userConfig, { host: { connection_file: "/srv/x/connection.json" } });
        expect(await run()).toEqual([]);
        writeJsonc(userConfig, { no_such_key: 1 });
        expect(await run()).toEqual([]);
        expect(refused.join("\n")).toContain("Could not load Eidnara config");
    });

    it("warns that the last summary failed and names the model where the configured chain is the failed one", async () => {
        const { configDir, opencodeConfigPath } = installIsolatedHome();
        writeJsonc(opencodeConfigPath, REGISTERED_PLUGIN);
        writeJsonc(join(configDir, "tui.jsonc"), REGISTERED_TUI);
        const cwd = makeTempDir("eidnara-doctor-project-");
        const { restore } = captureDoctorLog();
        const warnings: string[] = [];
        const warnSpy = spyOn(log, "warn").mockImplementation((message: string) => {
            warnings.push(unjudged(message));
        });
        const userConfig = join(process.env.XDG_CONFIG_HOME ?? "", "eidnara", "eidnara.jsonc");
        const run = async (model: string | undefined) => {
            writeJsonc(userConfig, { history_summarizer: { model: model ?? "" } });
            if (model === undefined)
                writeFileSync(userConfig, '{ "history_summarizer": { "model": ');
            warnings.length = 0;
            const code = await runDoctor({
                cwd,
                daemonStorage: observeDaemonStorage(
                    async () =>
                        ({
                            state: "running",
                            checks: [
                                {
                                    id: "readiness.storage",
                                    status: "pass",
                                    reason: "healthy",
                                    remediation: null,
                                },
                            ],
                            summarizer_failures: {
                                opencode: {
                                    // SHA-256 of ["openai/gpt-6"].
                                    model_chain_digest:
                                        "e4708b8fe36353b965837d65e33d47fea0197e1adaa7e4cb13399c806f8c7a9f",
                                    models: [{ position: 1, cause: "credential_refused" }],
                                },
                            },
                        }) as never,
                ),
            });
            return { code, said: warnings.filter((line) => line.includes("last try")) };
        };
        try {
            const failed = await run("openai/gpt-6");
            expect(failed.code).toBe(0);
            expect(failed.said).toEqual([
                expect.stringContaining(
                    "The last try to summarize a session of OpenCode failed. The call to `openai/gpt-6` was not authorized",
                ),
            ]);
            const [said] = (await run("anthropic/claude-haiku-4-5")).said;
            expect(said).toContain(
                "The call to the first model of your summarizer's chain was not authorized",
            );
            expect(said).not.toContain("claude-haiku");
            const [broken] = (await run(undefined)).said;
            expect(broken).toContain("Your configuration cannot be read");
            expect(broken).toContain("The call to the first model of your summarizer's chain");
        } finally {
            warnSpy.mockRestore();
            restore();
        }
    });

    it("tells of the storage in every issue report, and of a failed summary in one on all sessions alone", async () => {
        installIsolatedHome();
        const cwd = makeTempDir("eidnara-doctor-issue-");
        const userConfig = join(process.env.XDG_CONFIG_HOME ?? "", "eidnara");
        mkdirSync(userConfig, { recursive: true });
        // The configuration is broken, as by a user who tries to mend what the doctor told.
        writeFileSync(join(userConfig, "eidnara.jsonc"), '{ "history_summarizer": { "model": ');
        let asked = 0;
        const daemonStorage = async () => {
            asked += 1;
            const models = [{ position: 1, cause: "refused" }];
            const opencode = { model_chain_digest: "0a".repeat(32), models };
            return {
                status: "pass" as const,
                reason: "healthy" as const,
                message: "",
                summarizerFailures: { opencode },
            };
        };
        const { restore } = captureDoctorLog();
        const textSpy = spyOn(prompts, "text").mockImplementation(async () => "no summaries");
        const answers: boolean[] = [];
        let path = "";
        const confirmSpy = spyOn(prompts, "confirm").mockImplementation(async (message) => {
            path = message.match(/the report at (.+?) as a public/)?.[1] ?? path;
            return answers.shift() ?? false;
        });
        const originalCwd = process.cwd();
        process.chdir(cwd);
        const report = async (allSessions: boolean) => {
            // No session is found here, so the flow asks whether to take them all, and then whether to submit.
            answers.splice(0, answers.length, allSessions, false);
            expect(await runDoctor({ cwd, issue: true, daemonStorage })).toBe(0);
            const body = readFileSync(path, "utf8");
            rmSync(path);
            return body;
        };
        try {
            const lead =
                "## Daemon\n- storage: pass (healthy)\n- models of the summarizer: the configuration cannot be read\n- last failed summary";
            expect(await report(false)).toContain(
                `${lead}: left out, since it can be of another session\n`,
            );
            expect(asked).toBe(1);
            const all = await report(true);
            expect(all).toContain(`${lead}, model 1: refused\n`);
            // Nobody knows the chain that is configured now, so nobody can say that it is another one.
            expect(all).not.toContain("had other models");
            expect(all).toContain("- Eidnara enabled: true\n");
            expect(asked).toBe(2);
        } finally {
            process.chdir(originalCwd);
            confirmSpy.mockRestore();
            textSpy.mockRestore();
            restore();
        }
    });

    it("prints a running daemon's storage check and exits 1 when it fails", async () => {
        const { configDir, opencodeConfigPath } = installIsolatedHome();
        writeJsonc(opencodeConfigPath, REGISTERED_PLUGIN);
        writeJsonc(join(configDir, "tui.jsonc"), REGISTERED_TUI);
        const cwd = makeTempDir("eidnara-doctor-project-");
        const { errors, successes, restore } = captureDoctorLog();
        const infos: string[] = [];
        const infoSpy = spyOn(log, "info").mockImplementation((message: string) => {
            infos.push(message);
        });
        const storage = (status: string, reason: string, remediation: string | null) => ({
            state: "running",
            checks: [{ id: "readiness.storage", status, reason, remediation }],
        });
        const daemonLines = () =>
            [...errors, ...successes, ...infos].filter((line) => line.startsWith("Daemon"));
        let reads = 0;
        const daemonStorage = (daemon: unknown) =>
            observeDaemonStorage(async () => {
                reads += 1;
                return daemon as never;
            });

        try {
            const stoppedCode = await runDoctor({
                cwd,
                daemonStorage: daemonStorage({
                    state: "stopped",
                    reason: "not_running",
                    remediation: "run_daemon_start",
                    checks: [],
                }),
            });
            expect(stoppedCode).toBe(0);
            expect(errors).toEqual([]);
            expect(daemonLines()).toHaveLength(1);

            const refusedCode = await runDoctor({
                cwd,
                daemonStorage: daemonStorage({
                    state: "unavailable",
                    reason: "data_dir_insecure",
                    remediation: "secure_data_directory",
                    obstacle: "What its step knew.",
                    checks: [],
                }),
            });
            expect(refusedCode).toBe(1);
            expect(errors.splice(0)).toEqual([
                "No daemon can start (data_dir_insecure). What its step knew. Remediation: secure_data_directory.",
            ]);

            // The package beside this command is the plugin's too, unless the plugin finds another that is whole.
            const refusal = spyOn(hostLifecycle, "payloadRefusal");
            const warnings: string[] = [];
            const warnSpy = spyOn(log, "warn").mockImplementation((message: string) => {
                warnings.push(unjudged(message));
            });
            try {
                for (const [plugins, code, line] of [
                    [
                        "native_payload_missing",
                        1,
                        "The daemon package that the plugin needs is missing or damaged",
                    ],
                    [undefined, 0, "The package beside this command cannot be used"],
                ] as const) {
                    refusal.mockReturnValue(plugins);
                    const damaged = await runDoctor({
                        cwd,
                        daemonStorage: daemonStorage({
                            state: "stopped",
                            reason: "native_payload_invalid",
                            remediation: "reinstall_eidnara",
                            checks: [],
                        }),
                    });
                    expect(damaged).toBe(code);
                    expect([...errors.splice(0), ...warnings.splice(0)].join("\n")).toContain(line);
                }
                const plugin = join(import.meta.dir, "..", "..", "..", "opencode-plugin");
                expect(refusal.mock.calls).toEqual([[plugin], [plugin]]);
            } finally {
                refusal.mockRestore();
                warnSpy.mockRestore();
            }

            const healthyCode = await runDoctor({
                cwd,
                daemonStorage: daemonStorage(storage("pass", "healthy", null)),
            });
            expect(healthyCode).toBe(0);
            expect(successes).toContain("Daemon check readiness.storage: pass (healthy)");
            expect(errors).toEqual([]);

            const failing = storage("fail", "storage_unavailable", "inspect_storage");
            const failingCode = await runDoctor({ cwd, daemonStorage: daemonStorage(failing) });
            expect(failingCode).toBe(1);
            expect(errors).toEqual([
                "Daemon check readiness.storage: fail (storage_unavailable) remediation=inspect_storage",
            ]);

            writeJsonc(join(process.env.XDG_CONFIG_HOME ?? "", "eidnara", "eidnara.jsonc"), {
                history_summarizer: { model: "anthropic/claude-haiku-4-5" },
                host: { connection_file: "/srv/x/connection.json" },
            });
            errors.length = 0;
            reads = 0;
            const explicitCode = await runDoctor({ cwd, daemonStorage: daemonStorage(failing) });
            expect(reads).toBe(0);
            expect(infos).toContain(EXPLICIT_CONNECTION_STORAGE.message);
            expect(errors).toEqual([]);
            expect(explicitCode).toBe(0);
        } finally {
            infoSpy.mockRestore();
            restore();
        }
    });

    it("reports a missing TUI entry without creating tui.json, and leaves a bare entry unchanged", async () => {
        const { configDir, opencodeConfigPath } = installIsolatedHome();
        writeJsonc(opencodeConfigPath, REGISTERED_PLUGIN);
        const cwd = makeTempDir("eidnara-doctor-project-");
        const tuiConfigPath = join(configDir, "tui.jsonc");
        const { errors, restore } = captureDoctorLog();

        try {
            const missingCode = await runDoctor({ cwd });

            expect(missingCode).toBe(1);
            expect(
                errors.some((message) =>
                    message.startsWith("TUI sidebar plugin @eidnara/opencode is not registered"),
                ),
            ).toBe(true);
            expect(existsSync(tuiConfigPath)).toBe(false);
            expect(existsSync(join(configDir, "tui.json"))).toBe(false);

            const bareEntry = `${JSON.stringify(REGISTERED_TUI, null, 2)}\n`;
            writeFileSync(tuiConfigPath, bareEntry);
            errors.length = 0;

            expect(await runDoctor({ cwd })).toBe(0);
            expect(await runDoctor({ force: true, cwd })).toBe(0);
            expect(readFileSync(tuiConfigPath, "utf-8")).toBe(bareEntry);
            expect(errors).toEqual([]);
        } finally {
            restore();
        }
    });

    it("fails when opencode.jsonc cannot be parsed", async () => {
        const { configDir, opencodeConfigPath } = installIsolatedHome();
        writeFileSync(opencodeConfigPath, '{ "plugin": ["@eidnara/opencode"], \n');
        writeJsonc(join(configDir, "tui.jsonc"), REGISTERED_TUI);
        const cwd = makeTempDir("eidnara-doctor-project-");
        const { errors, restore } = captureDoctorLog();

        try {
            const code = await runDoctor({ cwd });

            expect(code).toBe(1);
            expect(
                errors.some((message) =>
                    message.startsWith("Could not parse opencode.jsonc to verify the Plugin entry"),
                ),
            ).toBe(true);
        } finally {
            restore();
        }
    });

    it.each([
        "eidnara.jsonc",
        "eidnara.json",
    ])("fails on a malformed project-only %s", async (fileName) => {
        const { configDir, opencodeConfigPath } = installIsolatedHome();
        writeJsonc(opencodeConfigPath, REGISTERED_PLUGIN);
        writeJsonc(join(configDir, "tui.jsonc"), REGISTERED_TUI);
        const cwd = makeTempDir("eidnara-doctor-project-");
        mkdirSync(join(cwd, ".eidnara"), { recursive: true });
        const projectConfigPath = join(cwd, ".eidnara", fileName);
        writeFileSync(projectConfigPath, '{ "history_summarizer": { \n');
        const { errors, successes, restore } = captureDoctorLog();

        try {
            const code = await runDoctor({ cwd });

            expect(code).toBe(1);
            expect(
                errors.some((message) =>
                    message.startsWith(`Eidnara project ${fileName} parse failed:`),
                ),
            ).toBe(true);
            expect(successes).toContain(`Eidnara project config: ${projectConfigPath}`);
        } finally {
            restore();
        }
    });

    it("reports a startup error for a project config that names a removed key", async () => {
        const { configDir, opencodeConfigPath } = installIsolatedHome();
        writeJsonc(opencodeConfigPath, REGISTERED_PLUGIN);
        writeJsonc(join(configDir, "tui.jsonc"), REGISTERED_TUI);
        const cwd = makeTempDir("eidnara-doctor-project-");
        mkdirSync(join(cwd, ".eidnara"), { recursive: true });
        writeJsonc(join(cwd, ".eidnara", "eidnara.jsonc"), {
            memory_classifier: { enabled: true },
        });
        const warnings: string[] = [];
        const warnSpy = spyOn(log, "warn").mockImplementation((message: string) => {
            warnings.push(unjudged(message));
        });
        const { errors, restore } = captureDoctorLog();

        try {
            const code = await runDoctor({ cwd });

            expect(code).toBe(1);
            expect(errors.join("\n")).toContain("Unknown Eidnara configuration key");
        } finally {
            warnSpy.mockRestore();
            restore();
        }
    });

    it("goes by the project's file at the checkout's root from a subdirectory, as the plugin does", async () => {
        const { configDir, opencodeConfigPath } = installIsolatedHome();
        writeJsonc(opencodeConfigPath, REGISTERED_PLUGIN);
        writeJsonc(join(configDir, "tui.jsonc"), REGISTERED_TUI);
        const checkout = makeTempDir("eidnara-doctor-project-");
        const sub = join(checkout, "sub");
        for (const dir of [".git", ".eidnara", "sub"]) mkdirSync(join(checkout, dir));
        const atRoot = join(checkout, ".eidnara", "eidnara.jsonc");
        writeJsonc(atRoot, { no_such_key: 1 });
        const told: string[] = [];
        const infoSpy = spyOn(log, "info").mockImplementation((message: string) => {
            told.push(message);
        });
        const warnSpy = spyOn(log, "warn").mockImplementation((message: string) => {
            told.push(message);
        });
        const { errors, successes, restore } = captureDoctorLog();

        try {
            expect(await runDoctor({ cwd: sub })).toBe(1);

            const unknown = `Unknown Eidnara configuration key "no_such_key" in ${atRoot}.`;
            expect(successes).toContain(`Eidnara project config: ${atRoot}`);
            expect(errors.join("\n")).toContain(`Could not load Eidnara config: ${unknown}`);
            expect(told.join("\n")).toContain(`Fold authority: unresolved (${unknown}`);

            // The daemon still goes by a file in the subdirectory for the session's folds.
            writeJsonc(atRoot, {});
            mkdirSync(join(sub, ".eidnara"));
            const left = join(sub, ".eidnara", "eidnara.jsonc");
            writeJsonc(left, { no_such_key: 1 });
            await runDoctor({ cwd: sub });
            expect(told.join("\n")).toContain(`${left} is not the project's file`);

            // While the daemon refuses it nobody folds there, so no repair turns OpenCode's own compaction off.
            writeJsonc(opencodeConfigPath, CONFLICTING_PLUGIN);
            const before = readFileSync(opencodeConfigPath, "utf-8");
            await runDoctor({ cwd: sub, force: true });
            expect(readFileSync(opencodeConfigPath, "utf-8")).toBe(before);
            writeJsonc(left, {});
            await runDoctor({ cwd: sub, force: true });
            expect(readFileSync(opencodeConfigPath, "utf-8")).not.toBe(before);

            // Under another user's root the plugin keeps the session's own directory, and so does the listing.
            const user = spyOn(process, "getuid").mockReturnValue(statSync(checkout).uid + 1);
            try {
                successes.length = 0;
                await runDoctor({ cwd: sub });
                const listed = successes.filter((line) =>
                    line.startsWith("Eidnara project config:"),
                );
                expect(listed).toEqual([`Eidnara project config: ${left}`]);
            } finally {
                user.mockRestore();
            }
        } finally {
            infoSpy.mockRestore();
            warnSpy.mockRestore();
            restore();
        }
    });

    it("keeps native compaction on when Eidnara is disabled with enabled: false", async () => {
        const { configDir, opencodeConfigPath } = installIsolatedHome();
        writeJsonc(opencodeConfigPath, CONFLICTING_PLUGIN);
        writeJsonc(join(configDir, "tui.jsonc"), REGISTERED_TUI);
        const eidnaraDir = join(configDir, "..", "eidnara");
        mkdirSync(eidnaraDir, { recursive: true });
        writeJsonc(join(eidnaraDir, "eidnara.jsonc"), { enabled: false });
        const { errors, successes, restore } = captureDoctorLog();

        try {
            const code = await runDoctor({ force: true });

            expect(code).toBe(0);
            expect(errors.some((message) => message.startsWith("Conflict:"))).toBe(false);
            expect(successes.some((message) => message.startsWith("Fixed:"))).toBe(false);
            const untouched = parseJsonc(readFileSync(opencodeConfigPath, "utf-8")) as {
                compaction?: { auto?: boolean };
            };
            expect(untouched.compaction?.auto).toBe(true);
        } finally {
            restore();
        }
    });

    it("reports no fold authority when Eidnara compaction is off and only prune is on", async () => {
        const { configDir, opencodeConfigPath } = installIsolatedHome();
        writeJsonc(opencodeConfigPath, {
            plugin: ["@eidnara/opencode"],
            compaction: { auto: false, prune: true },
        });
        writeJsonc(join(configDir, "tui.jsonc"), REGISTERED_TUI);
        writeJsonc(join(configDir, "..", "eidnara", "eidnara.jsonc"), {});
        const warnings: string[] = [];
        const warnSpy = spyOn(log, "warn").mockImplementation((message: string) => {
            warnings.push(unjudged(message));
        });
        const { successes, restore } = captureDoctorLog();

        try {
            await runDoctor({ force: false });

            expect(warnings.some((m) => m.startsWith("No compaction manager is active"))).toBe(
                true,
            );
            expect(successes.some((m) => m.includes("native compaction active"))).toBe(false);
        } finally {
            warnSpy.mockRestore();
            restore();
        }
    });

    it("leaves DCP and OMO hooks in place under --force when Eidnara is disabled", async () => {
        const { configDir, opencodeConfigPath } = installIsolatedHome();
        writeJsonc(opencodeConfigPath, {
            plugin: [PLUGIN_ENTRY, "@tarquinen/opencode-dcp"],
            compaction: { auto: true },
        });
        writeJsonc(join(configDir, "tui.jsonc"), REGISTERED_TUI);
        const eidnaraDir = join(configDir, "..", "eidnara");
        mkdirSync(eidnaraDir, { recursive: true });
        writeJsonc(join(eidnaraDir, "eidnara.jsonc"), { enabled: false });
        const { errors, successes, restore } = captureDoctorLog();
        const infoSpy = spyOn(log, "info").mockImplementation((line) => void successes.push(line));

        try {
            const code = await runDoctor({ force: true });

            expect(code).toBe(0);
            expect(errors.some((message) => message.startsWith("Conflict:"))).toBe(false);
            expect(successes.some((message) => message.startsWith("Fixed:"))).toBe(false);
            const disabled = successes.findIndex((line) => line.startsWith("Eidnara is disabled"));
            expect(successes.slice(disabled, disabled + 2)).toEqual([
                "Eidnara is disabled (enabled: false); doctor leaves OpenCode's compaction settings, DCP, and OMO hooks as found",
                DISABLED_LINE,
            ]);
            const untouched = parseJsonc(readFileSync(opencodeConfigPath, "utf-8")) as {
                plugin?: unknown[];
            };
            expect(untouched.plugin).toContain("@tarquinen/opencode-dcp");
            writeJsonc(join(eidnaraDir, "eidnara.jsonc"), { enabled: true });
            successes.length = 0;
            await runDoctor({});
            expect(successes).not.toContain(DISABLED_LINE);
        } finally {
            infoSpy.mockRestore();
            restore();
        }
    });

    it("fails a package-name plugin entry, which OpenCode fetches from the npm registry", async () => {
        const { configDir, opencodeConfigPath } = installIsolatedHome();
        writeJsonc(opencodeConfigPath, { ...REGISTERED_PLUGIN, plugin: ["@eidnara/opencode"] });
        writeJsonc(join(configDir, "tui.jsonc"), REGISTERED_TUI);
        const { errors, restore } = captureDoctorLog();

        try {
            const code = await runDoctor({});

            expect(code).toBe(1);
            expect(errors).toContain(
                "Plugin is registered in opencode.jsonc by the package name @eidnara/opencode, which OpenCode installs from the npm registry; @eidnara/opencode is not published there, so OpenCode does not load it",
            );
        } finally {
            restore();
        }
    });

    it.each([
        "1.18.22",
        "99.0.0",
        `${OPENCODE_VERSION}+local`,
    ])("fails OpenCode %s, which is not the release the harness closure pins", async (version) => {
        const { configDir, opencodeConfigPath } = installIsolatedHome();
        writeFileSync(
            join(configDir, "..", "..", "bin", "opencode"),
            `#!/bin/sh\necho ${version}\n`,
        );
        writeJsonc(opencodeConfigPath, REGISTERED_PLUGIN);
        writeJsonc(join(configDir, "tui.jsonc"), REGISTERED_TUI);
        const { errors, restore } = captureDoctorLog();

        try {
            const code = await runDoctor({});

            expect(code).toBe(1);
            expect(errors).toContain(
                `OpenCode ${version} is not OpenCode ${OPENCODE_VERSION}, the release the daemon's harness closure pins; the daemon runs OpenCode model calls only with that release's binary. Install opencode-ai@${OPENCODE_VERSION} with npm, and open OpenCode again.`,
            );
        } finally {
            restore();
        }
    });

    it("passes an OpenCode of another release where the daemon has its copy of the pinned one from before", async () => {
        const { configDir, opencodeConfigPath } = installIsolatedHome();
        writeFileSync(join(configDir, "..", "..", "bin", "opencode"), "#!/bin/sh\necho 99.0.0\n");
        writeJsonc(opencodeConfigPath, REGISTERED_PLUGIN);
        writeJsonc(join(configDir, "tui.jsonc"), REGISTERED_TUI);
        const copy = join(
            managedSubtreePath(process.env.XDG_DATA_HOME ?? ""),
            "harness-closures",
            productionInputs.harnesses.opencode.closure.sha256,
        );
        // A directory alone is what a copy that broke off leaves.
        mkdirSync(copy, { recursive: true });
        const unlike = `OpenCode 99.0.0 is not OpenCode ${OPENCODE_VERSION}`;
        const run = async () => {
            const { errors, successes, restore } = captureDoctorLog();
            try {
                await runDoctor({});
                return { errors: errors.join("\n"), successes };
            } finally {
                restore();
            }
        };

        expect((await run()).errors).toContain(unlike);
        writeFileSync(join(copy, "manifest.json"), "{}");
        const copied = await run();
        expect(copied.errors).not.toContain(unlike);
        expect(copied.successes).toContain(
            `This is OpenCode 99.0.0. The daemon makes its own OpenCode model calls with its copy of OpenCode ${OPENCODE_VERSION} from before.`,
        );
    });

    it.each([
        ["a package name before the local entry", (local: string) => ["@eidnara/opencode", local]],
        ["a package name after the local entry", (local: string) => [local, "@eidnara/opencode"]],
    ])("fails %s in one config", async (_label, plugins) => {
        const { configDir, opencodeConfigPath } = installIsolatedHome();
        writeJsonc(opencodeConfigPath, { ...REGISTERED_PLUGIN, plugin: plugins(PLUGIN_ENTRY) });
        writeJsonc(join(configDir, "tui.jsonc"), REGISTERED_TUI);
        const { errors, restore } = captureDoctorLog();

        try {
            const code = await runDoctor({});

            expect(code).toBe(1);
            expect(errors).toContain(
                `opencode.jsonc lists Plugin by the package name @eidnara/opencode beside ${PLUGIN_ENTRY}; OpenCode tries to install the package name from the npm registry, where @eidnara/opencode is not published`,
            );
        } finally {
            restore();
        }
    });

    it("fails when the installed OpenCode is older than the plugin's minimum", async () => {
        const { configDir, opencodeConfigPath } = installIsolatedHome();
        writeFileSync(join(configDir, "..", "..", "bin", "opencode"), "#!/bin/sh\necho 1.14.9\n");
        writeJsonc(opencodeConfigPath, REGISTERED_PLUGIN);
        writeJsonc(join(configDir, "tui.jsonc"), REGISTERED_TUI);
        const { errors, restore } = captureDoctorLog();

        try {
            const code = await runDoctor({});

            expect(code).toBe(1);
            expect(errors).toContain(
                "OpenCode 1.14.9 is older than the required 1.15.0; the plugin may fail to load. Upgrade OpenCode.",
            );
        } finally {
            restore();
        }
    });

    it("fails an Eidnara config whose root is an array", async () => {
        const { configDir, opencodeConfigPath } = installIsolatedHome();
        writeJsonc(opencodeConfigPath, REGISTERED_PLUGIN);
        writeJsonc(join(configDir, "tui.jsonc"), REGISTERED_TUI);
        const eidnaraDir = join(configDir, "..", "eidnara");
        mkdirSync(eidnaraDir, { recursive: true });
        writeFileSync(join(eidnaraDir, "eidnara.jsonc"), "[1]\n");
        const { errors, restore } = captureDoctorLog();

        try {
            const code = await runDoctor({});

            expect(code).toBe(1);
            expect(
                errors.some(
                    (message) =>
                        message.startsWith("Eidnara user eidnara.jsonc parse failed:") &&
                        message.includes("expected a JSON object at the document root"),
                ),
            ).toBe(true);
        } finally {
            restore();
        }
    });

    it.each([
        {
            label: "only OpenCode Desktop is installed",
            prepare: (configDir: string) => {
                rmSync(join(configDir, "..", "..", "bin", "opencode"));
                const desktopDir = join(configDir, "..", "ai.opencode.desktop");
                mkdirSync(desktopDir, { recursive: true });
                writeFileSync(join(desktopDir, "opencode.settings"), "{}\n");
            },
            reason: "Leaving conflicts in place: OpenCode Desktop reports no version",
        },
        {
            label: "the OpenCode version cannot be read",
            prepare: (configDir: string) => {
                writeFileSync(
                    join(configDir, "..", "..", "bin", "opencode"),
                    "#!/bin/sh\nexit 1\n",
                );
            },
            reason: "Leaving conflicts in place: the OpenCode CLI version could not be read",
        },
        {
            label: "OpenCode is below the minimum",
            prepare: (configDir: string) => {
                writeFileSync(
                    join(configDir, "..", "..", "bin", "opencode"),
                    "#!/bin/sh\necho 1.14.9\n",
                );
            },
            reason: "Leaving conflicts in place: this OpenCode is older than",
        },
        ...["1.18.22", "99.0.0"].map((version) => ({
            label: `OpenCode is ${version}, not the pinned release`,
            prepare: (configDir: string) => {
                writeFileSync(
                    join(configDir, "..", "..", "bin", "opencode"),
                    `#!/bin/sh\necho ${version}\n`,
                );
            },
            reason: "Leaving conflicts in place: the daemon's harness closure pins OpenCode",
        })),
    ])("leaves conflicts in place under --force when $label", async ({ prepare, reason }) => {
        const { configDir, opencodeConfigPath } = installIsolatedHome();
        prepare(configDir);
        writeJsonc(opencodeConfigPath, CONFLICTING_PLUGIN);
        writeJsonc(join(configDir, "tui.jsonc"), REGISTERED_TUI);
        const { errors, successes, restore } = captureDoctorLog();

        try {
            const code = await runDoctor({ force: true });

            expect(code).toBe(1);
            expect(successes.some((message) => message.startsWith("Fixed:"))).toBe(false);
            expect(errors.some((message) => message.startsWith(reason))).toBe(true);
            const untouched = parseJsonc(readFileSync(opencodeConfigPath, "utf-8")) as {
                compaction?: { auto?: boolean };
            };
            expect(untouched.compaction?.auto).toBe(true);
        } finally {
            restore();
        }
    });
});

describe("doctor OpenCode without any home directory", () => {
    it("reports unavailable user-level paths and still checks the project config", async () => {
        installIsolatedHome();
        const cwd = makeTempDir("eidnara-doctor-project-");
        mkdirSync(join(cwd, ".eidnara"), { recursive: true });
        writeFileSync(join(cwd, ".eidnara", "eidnara.jsonc"), '{ "enabled": true, \n');
        delete process.env.HOME;
        delete process.env.XDG_CONFIG_HOME;
        delete process.env.XDG_DATA_HOME;
        const dirsSpy = spyOn(configDirs, "openCodeConfigDirs").mockImplementation(() => {
            throw new Error("uv_os_homedir returned ENOENT");
        });
        const homedirSpy = spyOn(os, "homedir").mockImplementation(() => {
            throw Object.assign(new Error("uv_os_homedir returned ENOENT"), {
                code: "ERR_SYSTEM_ERROR",
            });
        });
        const { errors, successes, restore } = captureDoctorLog();
        const infos: string[] = [];
        const spies = [
            spyOn(log, "info").mockImplementation((line) => void infos.push(line)),
            spyOn(log, "warn").mockImplementation((line) => void infos.push(line)),
        ];
        // The lookup of a session's project binds `homedir` by its name, past the spy.
        __setProjectIdentityTestHooks({ homeDirectory: () => os.homedir() });

        try {
            const code = await runDoctor({ cwd });

            expect(code).toBe(1);
            expect(
                errors.some((message) =>
                    message.startsWith("User-level configuration paths are unavailable"),
                ),
            ).toBe(true);
            expect(successes.some((message) => message.startsWith("Eidnara project config:"))).toBe(
                true,
            );
            expect(
                errors.some((message) =>
                    message.startsWith("Eidnara project eidnara.jsonc parse failed"),
                ),
            ).toBe(true);
            expect(infos.some((message) => message.startsWith("Fold authority: "))).toBe(true);
            expect(infos.filter((message) => message.startsWith("Project: "))).toEqual([]);
            expect(infos.join("\n")).not.toContain("allow_home_project");
        } finally {
            for (const spy of spies) spy.mockRestore();
            restore();
            __resetProjectIdentityForTests();
            homedirSpy.mockRestore();
            dirsSpy.mockRestore();
        }
    });
});

describe("doctor OpenCode --issue", () => {
    it("tells of the directory of the selected session in each part of the report", async () => {
        installIsolatedHome();
        const cwd = makeTempDir("eidnara-doctor-mine-");
        const other = makeTempDir("eidnara-doctor-other-");
        writeJsonc(join(process.env.XDG_CONFIG_HOME ?? "", "eidnara", "eidnara.jsonc"), {
            history_summarizer: { model: "anthropic/claude-haiku-4-5" },
            host: { connection_file: join(cwd, "connection.json") },
        });
        // This one has a key that the schema does not know, so it does not load.
        mkdirSync(join(other, ".eidnara"));
        writeJsonc(join(other, ".eidnara", "eidnara.jsonc"), { acme_key: 1, protected_tags: 8 });
        const data = join(process.env.XDG_DATA_HOME ?? "", "opencode");
        mkdirSync(data, { recursive: true });
        const db = new Database(join(data, "opencode.db"));
        db.run(
            "CREATE TABLE session (id TEXT, directory TEXT, title TEXT, time_updated INTEGER, time_archived INTEGER, parent_id TEXT)",
        );
        for (const [id, directory] of [
            ["ses_mine00001", cwd],
            ["ses_other0001", other],
        ])
            db.run("INSERT INTO session VALUES (?, ?, 'a title', 1700000000000, NULL, NULL)", [
                id as string,
                directory as string,
            ]);
        db.close();
        let observed = 0;
        let picked = "";
        let path = "";
        const quiet = { start: () => undefined, stop: () => undefined, message: () => undefined };
        const spies = [
            spyOn(prompts, "spinner").mockReturnValue(quiet),
            spyOn(prompts, "text").mockResolvedValue(`In ${cwd} and ${other}`),
            spyOn(prompts, "selectOne").mockImplementation(async () => picked),
            spyOn(prompts, "confirm").mockImplementation(async (message) => {
                path = message.match(/the report at (.+?) as a public/)?.[1] ?? path;
                return false;
            }),
        ];
        const reportOn = async (session: string) => {
            picked = session;
            const daemonStorage = async () => {
                observed += 1;
                return { status: "pass" as const, reason: "healthy" as const, message: "" };
            };
            expect(await runDoctor({ cwd, issue: true, daemonStorage })).toBe(0);
            tempDirs.push(path);
            return readFileSync(path, "utf-8");
        };
        try {
            const mine = await reportOn("ses_mine00001");
            expect(mine).toContain("## Project configuration\n- no file\n");
            expect(mine).toContain("- Eidnara enabled: true\n");
            expect(mine).toContain(
                "## Daemon\n- storage: info\n- model 1 of the summarizer: anthropic, claude-haiku-4-5\n",
            );
            expect(observed).toBe(0);

            const others = await reportOn("ses_other0001");
            expect(others).toContain(
                "## Project configuration\n- `protected_tags`: 8\n- keys that the schema does not know: 1\n",
            );
            expect(others).toContain("- Eidnara enabled: unknown\n");
            expect(others).toContain(
                "## Daemon\n- storage: pass (healthy)\n- models of the summarizer: the configuration cannot be read\n",
            );
            expect(observed).toBe(1);
            // Where the report was asked for is hidden as well.
            expect(others).toContain("In [project] and [project 2]\n");
        } finally {
            for (const spy of spies) spy.mockRestore();
        }
    });

    it("posts the report by a typed yes alone, and says ahead of it that the issue is public", async () => {
        installIsolatedHome();
        const cwd = makeTempDir("eidnara-doctor-issue-");
        const posted = join(cwd, "posted");
        const gh = join(process.env.PATH ?? "", "gh");
        writeFileSync(
            gh,
            `#!/bin/sh\n[ "$1" = issue ] && { echo "$@"; while IFS= read -r line; do echo "$line"; done; } >> "${posted}"\nexit 0\n`,
        );
        chmodSync(gh, 0o755);
        const asked: string[] = [];
        let typed: boolean | undefined;
        const reportOf = (question = "") =>
            question.match(/the report at (.+?) as a public/)?.[1] ?? "";
        const quiet = { start: () => undefined, stop: () => undefined, message: () => undefined };
        const spies = [
            spyOn(process, "cwd").mockReturnValue(cwd),
            spyOn(prompts, "spinner").mockReturnValue(quiet),
            spyOn(prompts, "text").mockResolvedValue("Crash token=abc123"),
            // Enter takes the default.
            spyOn(prompts, "confirm").mockImplementation(async (message, defaultYes = true) => {
                if (!message.includes("GitHub")) return defaultYes;
                asked.push(message);
                // The user takes something out of the file while the second question stands.
                if (asked.length === 2)
                    writeFileSync(reportOf(message), "## Title\nWhat is left €\n");
                return typed ?? defaultYes;
            }),
        ];
        try {
            expect(await runDoctor({ cwd, issue: true })).toBe(0);
            expect(existsSync(posted)).toBe(false);
            // Not in the project, where it could be committed.
            expect(readdirSync(cwd).filter((name) => name.endsWith(".md"))).toEqual([]);
            expect(asked).toHaveLength(1);
            const declined = reportOf(asked[0]);
            tempDirs.push(declined);
            expect(readFileSync(declined, "utf-8")).not.toContain(cwd);
            expect(asked[0]).toContain("as a public issue on GitHub under your name.");
            expect(asked[0]).toContain(
                "You may not be able to delete it yourself. Read the report. Eidnara hides what looks like a secret and cannot know all of them.",
            );

            typed = true;
            expect(await runDoctor({ cwd, issue: true })).toBe(0);
            const report = reportOf(asked[1]);
            tempDirs.push(report);
            // What the file held at the second yes is what is posted, over standard input.
            expect(asked).toHaveLength(3);
            expect(asked[2]).toBe(asked[1] as string);
            const [call = "", body] = readFileSync(posted, "utf-8").split(/\n(.*)/s);
            expect(call).toBe(
                "issue create -R github.com/ahrav/eidnara --title What is left € --body-file -",
            );
            expect(body).toBe("## Title\nWhat is left €\n");

            expect(await runDoctor({ cwd, issue: true })).toBe(0);
            const written = reportOf(asked[3]);
            tempDirs.push(written);
            const whole = readFileSync(written, "utf-8");
            const [, title] = whole.split("\n");
            expect(title).toStartWith(plain("Crash token¦=<REDACTED"));
            expect(whole).not.toContain("abc123");
            expect(readFileSync(posted, "utf-8")).toEndWith(
                ` --title ${title} --body-file -\n${whole}`,
            );
        } finally {
            for (const spy of spies) spy.mockRestore();
        }
    });

    it("fills GitHub's form with the title that the file holds, and shows no other", async () => {
        installIsolatedHome();
        const cwd = makeTempDir("eidnara-doctor-issue-");
        const bin = process.env.PATH ?? "";
        const opened = join(cwd, "opened");
        // The names under which a browser is opened here and on a Mac.
        for (const name of ["xdg-open", "open"]) {
            writeFileSync(join(bin, name), `#!/bin/sh\necho "$1" >> "${opened}"\n`);
            chmodSync(join(bin, name), 0o755);
        }
        const quiet = { start: () => undefined, stop: () => undefined, message: () => undefined };
        const shown: string[] = [];
        const tell = (message: string) => void shown.push(message);
        let answers: { readonly write?: string; readonly yes: boolean }[] = [];
        const spies = [
            spyOn(process, "cwd").mockReturnValue(cwd),
            spyOn(prompts, "spinner").mockReturnValue(quiet),
            spyOn(prompts, "text").mockResolvedValue("Crash at redwing"),
            spyOn(log, "info").mockImplementation(tell),
            spyOn(log, "warn").mockImplementation(tell),
            spyOn(prompts, "confirm").mockImplementation(async (message, defaultYes = true) => {
                const [, report] = message.match(/the report at (.+?) as a public/) ?? [];
                if (report === undefined) return defaultYes;
                tempDirs.push(report);
                const answer = answers.shift();
                if (answer?.write !== undefined) writeFileSync(report, answer.write);
                return answer?.yes ?? defaultYes;
            }),
        ];
        const FORM = "https://github.com/ahrav/eidnara/issues/new";
        const EDITED = "## Title\nCrash & more\n\n## Description\nIt stops\n";
        const ANOTHER = `${FORM}?title=Crash%20%26%20more&template=bug_report.yml`;
        const UNTITLED = `${FORM}?template=bug_report.yml`;
        try {
            // Without `gh`, and then with one that fails.
            for (const gh of [undefined, `#!/bin/sh\n[ "$1" != issue ]\n`]) {
                if (gh !== undefined) {
                    writeFileSync(join(bin, "gh"), gh);
                    chmodSync(join(bin, "gh"), 0o755);
                }
                for (const [given, address, isOpened] of [
                    [[{ write: EDITED, yes: true }, { yes: true }], ANOTHER, true],
                    [[{ write: EDITED, yes: false }], ANOTHER, false],
                    [[{ write: "It stops\n", yes: false }], UNTITLED, false],
                ] as const) {
                    answers = [...given];
                    shown.length = 0;
                    rmSync(opened, { force: true });
                    expect(await runDoctor({ cwd, issue: true })).toBe(0);
                    expect(answers).toEqual([]);
                    expect(shown).toContain(address);
                    expect(shown.join("\n")).not.toContain("redwing");
                    expect(existsSync(opened)).toBe(isOpened);
                    if (isOpened) expect(readFileSync(opened, "utf-8")).toBe(`${address}\n`);
                }
            }
        } finally {
            for (const spy of spies) spy.mockRestore();
        }
    });
});

/** What the doctor tells of a run in `cwd`. */
const OR_FILE = "or read a file that it names by {file:...}";

async function toldBy(
    cwd: string,
    force = false,
): Promise<{ code: number; errors: string[]; told: string[] }> {
    const { errors, successes, restore } = captureDoctorLog();
    const infos: string[] = [];
    const infoSpy = spyOn(log, "info").mockImplementation((message: string) => {
        infos.push(message);
    });
    try {
        const code = await runDoctor({ cwd, force });
        return { code, errors, told: [...successes, ...infos] };
    } finally {
        infoSpy.mockRestore();
        restore();
    }
}

describe("doctor OpenCode with OPENCODE_CONFIG_DIR", () => {
    // Rejects a repair behind which nobody folds: beside an entry without its module, in any file that OpenCode reads, and
    // beside one of which nothing shows that it loads. An entry that loads goes for the others.
    it("the_doctor_turns_native_compaction_off_only_beside_an_entry_that_loads", async () => {
        const { configDir, opencodeConfigPath } = installIsolatedHome();
        const home = process.env.HOME as string;
        const { cwd, layers } = openCodeLayers(home);
        const built = layPlugin(join(home, "built"));
        const bare = layPlugin(join(home, "ba\nre"), ["tui"]);
        writeFileSync(join(built, "dist", "other.js"), "");
        const native = { auto: true, prune: true };
        const missing = `${bare.replace("\n", String.raw`\u000a`)} names \`@eidnara/opencode\`, and no built plugin stands there: OpenCode loads nothing of it. Build it, or take the entry out.`;
        const run = async (sidebar = built) => {
            writeJsonc(opencodeConfigPath, { compaction: native });
            writeJsonc(join(configDir, "tui.jsonc"), { plugin: [sidebar] });
            const warnings: string[] = [];
            const spy = spyOn(log, "warn").mockImplementation((line) => {
                warnings.push(unjudged(line));
            });
            const before = detectConflicts(cwd).conflicts.compactionAuto;
            const { code, errors, told } = await toldBy(cwd, true).finally(() => spy.mockRestore());
            return {
                code,
                before,
                after: detectConflicts(cwd).conflicts.compactionAuto,
                held: errors.filter((line) => line.startsWith("Leaving conflicts in place: ")),
                unbuilt: warnings.filter((line) => line.includes("no built plugin")),
                isCaptured: !told.some((line) => line.includes("doctor found no entry in")),
            };
        };
        const loads = {
            code: 0,
            before: true,
            after: false,
            held: [],
            unbuilt: [],
            isCaptured: true,
        };
        const holds = (reason: string, unbuilt: string[] = []) => ({
            code: 1,
            before: true,
            after: true,
            held: [
                `Leaving conflicts in place: ${reason}, so Eidnara may not run to replace native compaction.`,
            ],
            unbuilt,
            isCaptured: false,
        });
        const notBuilt = holds("no built plugin stands at an entry of OpenCode's configuration", [
            missing,
        ]);
        const far = (unbuilt: string[] = []) => ({
            ...holds(
                "the entry that loads the plugin stands in a file alone whose compaction settings doctor does not read",
                unbuilt,
            ),
            isCaptured: true,
        });
        const unknown = holds("doctor cannot tell whether OpenCode loads the plugin by its entry");

        for (const { name, kind, project, put, take } of layers) {
            if (kind !== "server") continue;
            const isFar = project === "above" || /config\.json|of the home/.test(name);
            for (const [plugin, told] of [
                [[built], isFar ? far() : loads],
                [[bare], notBuilt],
                [[join(built, "dist", "other.js")], unknown],
                [["@eidnara/opencode", bare], notBuilt],
                [[bare, built], isFar ? far([missing]) : { ...loads, unbuilt: [missing] }],
            ] as const) {
                put(JSON.stringify({ plugin }));
                const ran = await run();
                take();
                expect({ name, plugin, ran }).toEqual({ name, plugin, ran: told });
            }
        }
        writeJsonc(join(configDir, "tui.jsonc"), { plugin: [built] });
        writeJsonc(opencodeConfigPath, { ...REGISTERED_PLUGIN, plugin: [built, bare] });
        const warnings: string[] = [];
        const warnSpy = spyOn(log, "warn").mockImplementation((line) => void warnings.push(line));
        const { told } = await toldBy(cwd).finally(() => warnSpy.mockRestore());
        const shown = bare.replace("\n", String.raw`\u000a`);
        expect(told).toContain(`Plugin registered in opencode.jsonc (${shown})`);
        writeJsonc(opencodeConfigPath, { ...REGISTERED_PLUGIN, plugin: [bare, PLUGIN_ENTRY] });
        expect((await toldBy(cwd)).told).toContain(
            `Plugin registered in opencode.jsonc (${PLUGIN_ENTRY})`,
        );
        expect(warnings.filter((line) => line.includes("OpenCode loads the entry"))).toEqual([
            expect.stringContaining(`Plugin registered in opencode.jsonc names ${built}, and`),
            expect.stringContaining(`registered in tui.jsonc names ${built}, and`),
        ]);

        // An entry that loads in one file goes for one of another file that does not.
        const [first, second] = ["config.json", "OPENCODE_CONFIG"].map((end) =>
            layers.find(({ name }) => name.endsWith(end)),
        );
        first?.put(JSON.stringify({ plugin: [join(built, "dist", "other.js")] }));
        expect(await run(layPlugin(join(home, "half"), ["server"]))).toEqual(unknown);
        first?.put(JSON.stringify({ plugin: [bare] }));
        second?.put(JSON.stringify({ plugin: [built] }));
        expect(await run()).toEqual({ ...loads, unbuilt: [missing] });
    }, 60_000);

    // Rejects a word that an entry is missing that stands in another file, and one that names a variable in its file's place.
    it("the_doctor_names_the_file_of_an_entry_that_stands_in_no_file_of_setup", async () => {
        const { configDir, opencodeConfigPath } = installIsolatedHome();
        const { cwd, layers } = openCodeLayers(process.env.HOME as string);
        const built = layPlugin(join(process.env.HOME as string, "built"));
        const entry = JSON.stringify({ plugin: [built], compaction: REGISTERED_PLUGIN.compaction });
        const tuiConfig = join(configDir, "tui.jsonc");
        for (const { name, kind, source, put, take } of layers) {
            if (name.endsWith("OPENCODE_CONFIG_DIR") || name.endsWith("the person's .json"))
                continue;
            rmSync(opencodeConfigPath, { force: true });
            rmSync(tuiConfig, { force: true });
            if (kind === "tui") writeFileSync(opencodeConfigPath, entry);
            else writeJsonc(tuiConfig, { plugin: [built] });
            const refused = join(configDir, "config.json");
            if (source !== refused) writeJsonc(refused, { plugin: [built, 7] });
            put(entry);
            const { errors, told } = await toldBy(cwd);
            if (source !== refused) rmSync(refused);
            take();
            expect({ name, errors: errors.filter((line) => line.includes("registered")) }).toEqual({
                name,
                errors: [],
            });
            expect(told).toContain(
                kind === "tui"
                    ? `TUI sidebar plugin registered in another loaded OpenCode config layer (not in tui.jsonc)`
                    : `Plugin registered in a loaded OpenCode config layer (${shownFilePath(source)})`,
            );
        }

        writeFileSync(
            opencodeConfigPath,
            Buffer.from(`{ "plugin": [${JSON.stringify(built)}] } // \xe9\n`, "latin1"),
        );
        expect((await toldBy(cwd)).errors).toContain(
            `Could not parse opencode.jsonc to verify the Plugin entry, ${OR_FILE}`,
        );

        const project = join(cwd, "opencode.json");
        writeFileSync(project, readFileSync(opencodeConfigPath));
        writeFileSync(opencodeConfigPath, entry);
        expect((await toldBy(cwd)).errors).toContain(
            `Could not parse ${shownFilePath(project)} to verify the Plugin entry, ${OR_FILE}`,
        );
        rmSync(project);

        mkdirSync(join(built, "linked"));
        writeJsonc(join(built, "linked", "package.json"), { name: "a-server", main: "server.js" });
        symlinkSync(join(built, "dist", "tui.js"), join(built, "linked", "sidebar.js"));
        writeJsonc(tuiConfig, { plugin: [join(built, "linked", "sidebar.js")] });
        process.env.OPENCODE_CONFIG = tuiConfig;
        const both = await toldBy(cwd);
        expect(both.told.filter((line) => line.startsWith("TUI sidebar plugin reg"))).toEqual([]);
        expect(both.errors.filter((line) => line.startsWith("TUI sidebar"))).toEqual([]);
        delete process.env.OPENCODE_CONFIG;

        const half = layPlugin(join(process.env.HOME as string, "half"), ["server"]);
        writeJsonc(opencodeConfigPath, { ...REGISTERED_PLUGIN, plugin: [half] });
        writeJsonc(tuiConfig, { plugin: [half] });
        const warnings: string[] = [];
        const spy = spyOn(log, "warn").mockImplementation((line) => void warnings.push(line));
        await toldBy(cwd).finally(() => spy.mockRestore());
        expect(warnings.filter((line) => line.includes("no built"))).toEqual([
            expect.stringContaining("no built sidebar stands there"),
        ]);
    });

    // Rejects a PASS for a list that OpenCode refuses in any file that it reads, and a write beside one, in either direction.
    it("the_doctor_fails_a_list_that_OpenCode_refuses_and_writes_to_no_file_beside_it", async () => {
        const { configDir, opencodeConfigPath } = installIsolatedHome();
        const home = process.env.HOME as string;
        const { cwd, layers } = openCodeLayers(home);
        const built = layPlugin(join(home, "built"));
        const eidnaraConfig = join(dirname(configDir), "eidnara", "eidnara.jsonc");
        const tuiConfig = join(configDir, "tui.jsonc");
        writeJsonc(tuiConfig, { plugin: [built] });
        const run = async (auto: boolean, plugin = [built]) => {
            writeJsonc(eidnaraConfig, auto ? { history_summarizer: { model: "a/b" } } : {});
            writeJsonc(opencodeConfigPath, { compaction: { auto }, plugin });
            const state = () =>
                [opencodeConfigPath, eidnaraConfig, tuiConfig].map((file) => {
                    const { ino, mtimeNs } = statSync(file, { bigint: true });
                    return `${ino} ${mtimeNs}`;
                });
            const before = state();
            const { code, errors } = await toldBy(cwd, true);
            const [server, ...others] = state();
            const isWritten = before[0] !== server;
            expect(others).toEqual(before.slice(1));
            expect(JSON.parse(readFileSync(opencodeConfigPath, "utf-8"))).toEqual({
                compaction: { auto: auto !== isWritten },
                plugin,
            });
            return { code, isWritten, errors };
        };
        for (const auto of [true, false])
            expect(await run(auto)).toEqual({
                code: 0,
                isWritten: true,
                errors: auto ? [expect.any(String)] : [],
            });

        for (const { name, kind, source, put, take } of layers) {
            const shown = shownFilePath(source);
            for (const [text, form] of [
                [JSON.stringify({ plugin: [built, 7] }), "has an entry of a form"],
                [JSON.stringify({ plugin: { built } }), "is a value"],
            ] as const)
                for (const auto of [true, false]) {
                    put(text);
                    const { code, isWritten, errors } = await run(auto);
                    take();
                    const [what, lost] =
                        kind === "server" ? ["Plugin", "file"] : ["TUI sidebar plugin", "list"];
                    const isFreed = kind === "tui" && !auto;
                    expect({ name, code, isWritten }).toEqual({
                        name,
                        code: 1,
                        isWritten: isFreed,
                    });
                    expect(errors).toContain(
                        `${what} list in ${shown} ${form} that OpenCode refuses, so OpenCode loads nothing of the ${lost}. An entry is a text, or an array of a text and an object of options.`,
                    );
                    expect(errors.filter((line) => line.startsWith("Leaving conflicts"))).toEqual(
                        isFreed
                            ? []
                            : [
                                  `Leaving conflicts in place: OpenCode refuses ${shown}, and doctor writes nothing beside it.`,
                              ],
                    );
                }
            // A server's list that is refused goes ahead of a sidebar's, with which OpenCode still starts.
            if (source === "OPENCODE_CONFIG_CONTENT") {
                writeJsonc(join(configDir, "tui.json"), { plugin: [7] });
                put(JSON.stringify({ plugin: [7] }));
                expect((await run(false)).isWritten).toBe(false);
                take();
                rmSync(join(configDir, "tui.json"));
            }
            if (kind === "server") {
                writeJsonc(eidnaraConfig, { history_summarizer: { model: "a/b" } });
                writeJsonc(opencodeConfigPath, {});
                put(JSON.stringify({ plugin: [built, 7] }));
                const { code, told } = await toldBy(cwd);
                take();
                expect({ name, code }).toEqual({ name, code: 1 });
                expect(told.filter((line) => line.startsWith("Plugin registered"))).toEqual([]);
                expect(told.join()).toContain("doctor found no entry in OpenCode's configuration");
            }
            // A text that does not parse holds back what turns compaction off, and not what turns it on.
            put('{ "plugin": [');
            const held = await run(true);
            const on = await run(false);
            take();
            expect({ name, held: held.isWritten, on: on.isWritten }).toEqual({
                name,
                held: kind === "tui",
                on: true,
            });
            expect(held.errors.filter((line) => line.includes("could not be parsed"))).toEqual(
                kind === "tui"
                    ? []
                    : [
                          `Leaving conflicts in place: ${shown} could not be parsed, or a file that it names by {file:...} could not be read, so Eidnara may not run to replace native compaction.`,
                      ],
            );
            expect(held.errors.some((line) => line.startsWith("Could not parse "))).toBe(true);
        }
        writeJsonc(join(configDir, "tui.json"), { plugin: [7] });
        const withDcp = [built, "@tarquinen/opencode-dcp"];
        expect(await run(false, withDcp)).toMatchObject({ code: 1, isWritten: true });
        expect(await run(true, withDcp)).toMatchObject({ code: 1, isWritten: false });
    }, 60_000);

    // Rejects an entry read as it is written, a value of a variable or a file in any line, a token beside the working
    // directory, a list under `tui` that goes unseen or ahead of one on top, and one that counts in opencode.json.
    it("the_doctor_reads_an_entry_as_OpenCode_replaces_it_and_prints_it_as_written", async () => {
        const { configDir, opencodeConfigPath } = installIsolatedHome();
        const cwd = makeTempDir("eidnara-doctor-project-");
        const hidden = realpathSync(makeTempDir("eidnara-doctor-value-"));
        layPlugin(join(hidden, "older"));
        layPlugin(join(configDir, "beside"));
        writeFileSync(join(configDir, "where"), `${hidden}/older\n`);
        writeFileSync(join(configDir, "name"), "./beside");
        process.env.EIDNARA_TEST_PLUGIN = join(hidden, "older");
        process.env.EIDNARA_TEST_FILE = "where";
        const run = async (entry: unknown, sidebar: object = { plugin: [entry] }) => {
            writeJsonc(opencodeConfigPath, { ...REGISTERED_PLUGIN, plugin: [entry] });
            writeJsonc(join(configDir, "tui.jsonc"), sidebar);
            const warnings: string[] = [];
            const spy = spyOn(log, "warn").mockImplementation((line) => void warnings.push(line));
            try {
                const { code, errors, told } = await toldBy(cwd);
                expect([...warnings, ...errors, ...told].join("\n")).not.toContain(hidden);
                return {
                    code,
                    named: warnings.filter((line) => line.includes(`${[entry].flat()[0]}`)),
                };
            } finally {
                spy.mockRestore();
            }
        };
        try {
            for (const entry of [
                "{env:EIDNARA_TEST_PLUGIN}",
                "file://{env:EIDNARA_TEST_PLUGIN}",
                ["{env:EIDNARA_TEST_PLUGIN}", {}],
                "{file:./where}",
                "{file:./{env:EIDNARA_TEST_FILE}}",
                "{file:name}",
                "./{env:EIDNARA_TEST_UNSET}beside",
            ]) {
                const { code, named } = await run(entry);
                expect({ entry, code, lines: named.length }).toEqual({ entry, code: 0, lines: 2 });
            }
            for (const entry of ["{env:EIDNARA_TEST_UNSET}", "{file:./nowhere}"])
                expect(await run(entry)).toEqual({ code: 1, named: [] });

            rmSync(join(hidden, "older", "dist"), { recursive: true });
            const unbuilt = (what: string) =>
                `WARN {env:EIDNARA_TEST_PLUGIN} names \`@eidnara/opencode\`, and no built ${what} stands there: OpenCode loads nothing of it. Build it, or take the entry out.`;
            expect((await run("{env:EIDNARA_TEST_PLUGIN}")).named).toEqual([
                unbuilt("plugin"),
                unbuilt("sidebar"),
            ]);

            process.env["EIDNARA_\u001b"] = join(hidden, "older");
            const escaped = await run("{env:EIDNARA_\u001b}").finally(() => {
                delete process.env["EIDNARA_\u001b"];
            });
            expect(escaped).toEqual({ code: 0, named: [] });
            const nested = { tui: { plugin: [PLUGIN_ENTRY] } };
            layPlugin(join(configDir, "other-context"), [], "another-plugin");
            const unnamed = { tui: { plugin: [PLUGIN_ENTRY, "./other-context"] } };
            writeJsonc(join(configDir, "tui.jsonc"), unnamed);
            const warned: string[] = [];
            const spy = spyOn(log, "warn").mockImplementation((line) => void warned.push(line));
            await toldBy(cwd).finally(() => spy.mockRestore());
            expect(warned.join()).toContain("An unverifiable local TUI sidebar plugin path");
            expect((await run(PLUGIN_ENTRY, nested)).code).toBe(0);
            expect((await run(PLUGIN_ENTRY, { ...nested, plugin: [] })).code).toBe(1);
            expect((await run(PLUGIN_ENTRY, { tui: { plugin: [[PLUGIN_ENTRY]] } })).code).toBe(1);
            writeJsonc(join(configDir, "tui.jsonc"), REGISTERED_TUI);
            writeJsonc(opencodeConfigPath, { ...nested, compaction: REGISTERED_PLUGIN.compaction });
            expect((await toldBy(cwd)).code).toBe(1);
            process.env.EIDNARA_TEST_PLUGIN = "@eidnara/opencode";
            const byToken = { plugin: ["{env:EIDNARA_TEST_PLUGIN}", PLUGIN_ENTRY] };
            writeJsonc(opencodeConfigPath, { ...REGISTERED_PLUGIN, ...byToken });
            expect((await toldBy(cwd)).told).toContain(
                "  Take the package name out of opencode.jsonc by hand",
            );
        } finally {
            delete process.env.EIDNARA_TEST_PLUGIN;
            delete process.env.EIDNARA_TEST_FILE;
        }
    });
    // Rejects a look in the working directory, a path that is no entry for its first sign, and a package named for the
    // place of a link or for a manifest above it. OpenCode 1.19.6 loads the plugin from each entry that is to be found.
    it("the_doctor_finds_each_entry_by_which_OpenCode_loads_the_plugin", async () => {
        const mkfifo = execFileSync("which", ["mkfifo"], { encoding: "utf8" }).trim();
        const { configDir, opencodeConfigPath } = installIsolatedHome();
        const cwd = makeTempDir("eidnara-doctor-project-");
        const elsewhere = makeTempDir("eidnara-doctor-entries-");
        const lay = (directory: string, name = "@eidnara/opencode") => {
            mkdirSync(join(directory, "dist"), { recursive: true });
            mkdirSync(join(directory, "tui"));
            const exports = { ".": "./dist/index.js", "./tui": { import: "./tui/entry.mjs" } };
            writeJsonc(join(directory, "package.json"), { name, main: "dist/index.js", exports });
            writeFileSync(join(directory, "dist", "index.js"), "");
            writeFileSync(join(directory, "tui", "entry.mjs"), "");
        };
        for (const name of ["beside", ".hidden"]) lay(join(configDir, name));
        lay(join(cwd, "here"));
        const install = join(elsewhere, "install");
        lay(install);
        lay(join(elsewhere, "another"), "another-plugin");
        const module = join(install, "dist", "index.js");
        const sidebarModule = join(install, "tui", "entry.mjs");
        writeJsonc(join(elsewhere, "package.json"), { name: "above-the-links" });
        const working = process.cwd();
        process.chdir(cwd);
        let unnamed: string[] = [];
        // Which of the two lists the doctor finds without the plugin.
        const missing = async (server: unknown, sidebar: unknown) => {
            writeJsonc(opencodeConfigPath, { ...REGISTERED_PLUGIN, plugin: [server] });
            writeJsonc(join(configDir, "tui.jsonc"), { plugin: [sidebar] });
            const warnings: string[] = [];
            const warnSpy = spyOn(log, "warn").mockImplementation(
                (line) => void warnings.push(line),
            );
            const { code, errors } = await toldBy(cwd).finally(() => warnSpy.mockRestore());
            const lists = errors.flatMap(
                (line) => line.match(/is not registered in (.*)$/)?.[1] ?? [],
            );
            expect(code).toBe(lists.length === 0 ? 0 : 1);
            const ofInstalls = warnings.filter((line) =>
                line.includes("is of the install that has"),
            );
            expect(ofInstalls).toHaveLength(2 - lists.length);
            unnamed = warnings.flatMap(
                (line) => line.match(/An unverifiable local .* in (.*) was/)?.[1] ?? [],
            );
            return lists;
        };
        const url = (...path: string[]) => pathToFileURL(join(elsewhere, ...path)).href;
        const both = ["opencode.jsonc", "tui.jsonc"];
        try {
            // A link to each module, beside a manifest that names a module for a kind of plugin or for none.
            for (const [name, manifest, lists] of [
                ["links", undefined, []],
                ["named", { name: "no-module" }, []],
                ["library", { exports: { ".": "./index.js" } }, []],
                ["types", { exports: { "./server": { types: "./index.d.ts" } } }, []],
                ["blank", { main: " ", exports: { "./server": "" } }, []],
                ["number", { main: 7, exports: { "./tui": 7 } }, []],
                ["broken", '{ "main": "index.js", }', []],
                ["nothing", null, both],
                ["main", { main: "index.js" }, ["opencode.jsonc"]],
                ["server", { exports: { "./server": "./index.js" } }, ["opencode.jsonc"]],
                ["import", { exports: { "./server": { import: "./a.js" } } }, ["opencode.jsonc"]],
                ["sidebar", { exports: { "./tui": { default: "./a.js" } } }, ["tui.jsonc"]],
            ] as const) {
                mkdirSync(join(elsewhere, name));
                if (typeof manifest === "string")
                    writeFileSync(join(elsewhere, name, "package.json"), manifest);
                else if (manifest !== undefined)
                    writeJsonc(join(elsewhere, name, "package.json"), manifest);
                symlinkSync(module, join(elsewhere, name, "plugin.js"));
                symlinkSync(sidebarModule, join(elsewhere, name, "sidebar.mjs"));
                const found = await missing(url(name, "plugin.js"), url(name, "sidebar.mjs"));
                expect({ name, lists: found }).toEqual({ name, lists: [...lists] });
            }

            // A directory on the way is a link, to another package's modules and to this one's. A build that no
            // package holds is of the package on the written path.
            const output = makeTempDir("eidnara-doctor-output-");
            for (const [name, directory, target] of [
                ["@eidnara/opencode", "built-by-another", join(elsewhere, "another")],
                ["another-plugin", "built-here", install],
                ["@eidnara/opencode", "built-outside", output],
            ] as const) {
                mkdirSync(join(elsewhere, directory));
                writeJsonc(join(elsewhere, directory, "package.json"), { name });
                symlinkSync(join(target, "dist"), join(elsewhere, directory, "dist"));
                symlinkSync(join(target, "tui"), join(elsewhere, directory, "tui"));
            }
            for (const path of ["dist/index.js", "tui/entry.mjs"]) {
                mkdirSync(join(output, path, ".."));
                writeFileSync(join(output, path), "");
            }
            // A directory without a manifest loads its index file. What is no file and no directory loads nothing.
            mkdirSync(join(install, "empty"));
            mkdirSync(join(install, "source"));
            writeFileSync(join(install, "source", "index.ts"), "");
            symlinkSync(module, join(elsewhere, "links", "index.cjs"));
            mkdirSync(join(install, "module"));
            writeJsonc(join(install, "module", "package.json"), { type: "module" });
            for (const name of ["index.js", "entry.mjs"])
                writeFileSync(join(install, "module", name), "");
            mkdirSync(join(install, "vendor"));
            writeFileSync(join(install, "vendor", "package.json"), "{,");
            writeFileSync(join(install, "vendor", "plugin.js"), "");
            mkdirSync(join(elsewhere, "built-by-nobody-knows"));
            writeJsonc(join(elsewhere, "built-by-nobody-knows", "package.json"), {
                name: "@eidnara/opencode",
            });
            symlinkSync(join(install, "vendor"), join(elsewhere, "built-by-nobody-knows", "dist"));
            mkdirSync(join(install, "pipes"));
            execFileSync(mkfifo, [join(install, "pipes", "plugin.js")]);
            execFileSync(mkfifo, [join(install, "plugin.js")]);
            for (const [server, sidebar, lists] of [
                ["./beside", "./beside", []],
                [".hidden", ".hidden", []],
                ["./here", "./here", both],
                [url("another", "dist", "index.js"), url("another", "tui", "entry.mjs"), both],
                ["built-by-another", "", both],
                ["built-here", "", []],
                ["built-outside", "", []],
                [url("install", "empty"), url("install", "empty"), both],
                [url("install", "source"), url("install", "source"), []],
                [url("links"), url("links", "sidebar.mjs"), []],
                [url("install", "pipes", "plugin.js"), url("install", "pipes", "plugin.js"), both],
                [url("install", "plugin.js"), url("install", "plugin.js"), []],
                [url("install", "gone.js"), url("install", "gone.js"), []],
                [url("install", "module", "index.js"), url("install", "module", "entry.mjs"), []],
                [
                    url("install", "vendor", "plugin.js"),
                    url("install", "vendor", "plugin.js"),
                    both,
                ],
                [
                    url("built-by-nobody-knows", "dist", "plugin.js"),
                    url("built-by-nobody-knows", "dist", "plugin.js"),
                    both,
                ],
            ] as const) {
                const found = server.startsWith("built-")
                    ? await missing(
                          url(server, "dist", "index.js"),
                          url(server, "tui", "entry.mjs"),
                      )
                    : await missing(server, sidebar);
                expect({ server, lists: found }).toEqual({ server, lists: [...lists] });
                if (lists.length === 0) continue;
                const text = JSON.stringify({
                    compaction: { auto: true },
                    plugin: JSON.parse(readFileSync(opencodeConfigPath, "utf-8")).plugin,
                });
                writeFileSync(opencodeConfigPath, text);
                await toldBy(cwd, true);
                expect(readFileSync(opencodeConfigPath, "utf-8")).toBe(text);
            }

            lay(join(configDir, "context"));
            lay(join(cwd, "context"), "another-plugin");
            lay(join(configDir, "other-context"), "another-plugin");
            renameSync(join(elsewhere, "main"), join(elsewhere, "main-context"));
            for (const [server, sidebar, lists] of [
                ["./context", "./context", []],
                ["./beside", "./other-context", ["tui.jsonc"]],
                ["./other-context", "./beside", ["opencode.jsonc"]],
                ["./beside", url("main-context", "sidebar.mjs"), []],
            ] as const) {
                expect(await missing(server, sidebar)).toEqual([...lists]);
                expect(unnamed).toEqual([...lists]);
                expect(
                    await missing([server, { toString: "context" }], [sidebar, { toString: 1 }]),
                ).toEqual([...lists]);
                expect(unnamed).toEqual([...lists]);
            }

            writeJsonc(opencodeConfigPath, { compaction: REGISTERED_PLUGIN.compaction });
            writeJsonc(join(configDir, "tui.jsonc"), { plugin: ["./beside"] });
            const folder = join(cwd, ".opencode");
            lay(join(folder, "own"));
            for (const [entry, code] of [
                ["./own", 0],
                ["./here", 1],
            ] as const) {
                writeJsonc(join(folder, "opencode.json"), { plugin: [entry] });
                expect({ entry, code: (await toldBy(cwd)).code }).toEqual({ entry, code });
            }
            process.env.OPENCODE_CONFIG_CONTENT = '{ "plugin": ["./here"] }';
            expect((await toldBy(cwd)).code).toBe(0);
            process.env.OPENCODE_CONFIG_CONTENT = '{ "plugin": ["./own"] }';
            expect((await toldBy(cwd)).code).toBe(1);
        } finally {
            process.chdir(working);
        }
    });

    // Rejects a doctor that passes every live local entry: behind an update into another directory, with the old URL
    // left in the files, OpenCode loads the old install while setup and this CLI are of the new one.
    it("the_doctor_warns_of_an_entry_that_names_another_install_than_its_own", async () => {
        const { configDir, opencodeConfigPath } = installIsolatedHome();
        const cwd = makeTempDir("eidnara-doctor-project-");
        const older = realpathSync(makeTempDir("eidnara-doctor-older-install-"));
        layPlugin(older);
        const olderEntry = pathToFileURL(older).href;
        const own = realpathSync(join(import.meta.dir, "..", "..", "..", "opencode-plugin"));
        writeJsonc(opencodeConfigPath, { ...REGISTERED_PLUGIN, plugin: [olderEntry] });
        writeJsonc(join(configDir, "tui.jsonc"), REGISTERED_TUI);
        const warnings: string[] = [];
        const warnSpy = spyOn(log, "warn").mockImplementation((message: string) => {
            warnings.push(unjudged(message));
        });
        try {
            const tester = await toldBy(cwd);
            // The entry loads, so nothing fails; the server's entry is told as another install, the sidebar's as before.
            expect(tester.code).toBe(0);
            expect(warnings.filter((line) => line.includes(" registered in "))).toEqual([
                `Plugin registered in opencode.jsonc names ${older}, and this CLI is of the install that has @eidnara/opencode at ${own}. OpenCode loads the entry; where the two are of two builds, its sessions run without memory and folds. Take the entry out of opencode.jsonc and run \`eidnara setup --harness opencode\``,
            ]);
            expect(tester.told.filter((line) => line.includes(" registered in "))).toEqual([
                `TUI sidebar plugin registered in tui.jsonc (${PLUGIN_ENTRY})`,
            ]);
        } finally {
            warnSpy.mockRestore();
        }
    });

    // Rejects a comparison of the paths as text, and a warning of another install where an entry's directory is gone.
    it("an_entry_is_compared_with_this_install_by_its_directory", async () => {
        const { configDir, opencodeConfigPath } = installIsolatedHome();
        const cwd = makeTempDir("eidnara-doctor-project-");
        const elsewhere = makeTempDir("eidnara-doctor-link-");
        const link = join(elsewhere, "opencode");
        symlinkSync(join(import.meta.dir, "..", "..", "..", "opencode-plugin"), link);
        const linked = pathToFileURL(link).href;
        const gone = pathToFileURL(join(elsewhere, "gone")).href;
        const older = realpathSync(makeTempDir("eidnara-doctor-older-install-"));
        layPlugin(older);
        const olderEntry = pathToFileURL(older).href;
        const run = async (plugins: unknown[], sidebar: string) => {
            writeJsonc(opencodeConfigPath, { ...REGISTERED_PLUGIN, plugin: plugins });
            writeJsonc(join(configDir, "tui.jsonc"), { plugin: [sidebar] });
            const warnings: string[] = [];
            const last: string[] = [];
            const spies = [
                spyOn(log, "warn").mockImplementation((message: string) => {
                    warnings.push(unjudged(message));
                }),
                spyOn(prompts, "outro").mockImplementation((line) => void last.push(line)),
            ];
            const files = [opencodeConfigPath, join(configDir, "tui.jsonc")];
            const texts = () => files.map((file) => readFileSync(file, "utf-8"));
            const before = texts();
            try {
                const { code, errors, told } = await toldBy(cwd);
                expect(texts()).toEqual(before);
                const isFound = !told.join("\n").includes("doctor found no entry");
                const entries = (lines: string[]) =>
                    lines.filter((line) => line.includes("registered in "));
                return {
                    code,
                    warned: entries(warnings),
                    failed: entries(errors),
                    told: entries(told),
                    isFound,
                    last,
                };
            } finally {
                for (const spy of spies) spy.mockRestore();
            }
        };

        const clean = ["Everything looks good! ✨"];
        const warned = (count: string) => [`Nothing failed, but ${count} above. Look for WARN.`];

        expect(await run([linked], linked)).toEqual({
            code: 0,
            warned: [],
            failed: [],
            told: [
                `Plugin registered in opencode.jsonc (${linked})`,
                `TUI sidebar plugin registered in tui.jsonc (${linked})`,
            ],
            isFound: true,
            last: clean,
        });
        expect(await run([gone], linked)).toMatchObject({
            code: 1,
            warned: [],
            failed: ["Plugin @eidnara/opencode is not registered in opencode.jsonc"],
            told: [`TUI sidebar plugin registered in tui.jsonc (${linked})`],
            isFound: false,
        });
        // The sidebar's entry is compared as well, under the name that its lines have.
        const sidebar = await run([linked], olderEntry);
        expect(sidebar).toMatchObject({ code: 0, isFound: true, last: warned("1 warning stands") });
        expect(sidebar.told).toEqual([`Plugin registered in opencode.jsonc (${linked})`]);
        const own = realpathSync(link);
        const sentence = (what: string, file: string, path: string, effect: string) =>
            `${what} registered in ${file} names ${path}, and this CLI is of the install that has @eidnara/opencode at ${own}. OpenCode loads the entry; where the two are of two builds, ${effect}. Take the entry out of ${file} and run \`eidnara setup --harness opencode\``;
        expect(sidebar.warned).toEqual([
            sentence("TUI sidebar plugin", "tui.jsonc", older, "its sidebar is of the other build"),
        ]);
        // OpenCode loads each entry of the list, so an older one behind this install's is told too.
        const both = await run([linked, olderEntry], olderEntry);
        expect(both).toMatchObject({ code: 0, isFound: true, last: warned("2 warnings stand") });
        const server = (path: string) =>
            sentence("Plugin", "opencode.jsonc", path, "its sessions run without memory and folds");
        expect(both.warned[0]).toBe(server(older));
        // Two other installs are two entries to take out. A name prints no control that it holds.
        const oldest = join(realpathSync(elsewhere), "old\nest");
        layPlugin(oldest);
        const two = await run([olderEntry, pathToFileURL(oldest).href], linked);
        expect(two).toMatchObject({ code: 0, isFound: true, last: warned("2 warnings stand") });
        expect(two.warned).toEqual([
            server(older),
            server(oldest.replace("\n", String.raw`\u000a`)),
        ]);
        // A relative entry is resolved beside its file.
        symlinkSync(older, join(configDir, "older"));
        expect((await run([linked, "./older"], linked)).warned).toEqual([both.warned[0]]);

        // An entry can have options. OpenCode refuses a file with an entry of another shape, so nobody says that it loads one.
        for (const [list, lines] of [
            [[[olderEntry, { on: true }]], [server(older)]],
            [[[olderEntry]], []],
            [[olderEntry, 7], []],
            [[olderEntry, [7, {}]], []],
        ] as const)
            expect((await run([...list], linked)).warned).toEqual([...lines]);

        const missing = spyOn(installedPackage, "installedPackageDir").mockImplementation(() => {
            throw new installedPackage.MissingPackageError("no package beside this CLI");
        });
        try {
            const alone = await run([olderEntry], olderEntry);
            expect(alone).toMatchObject({ code: 0, warned: [], isFound: true, last: clean });
            expect(alone.told).toEqual([
                `Plugin registered in opencode.jsonc (${olderEntry})`,
                `TUI sidebar plugin registered in tui.jsonc (${olderEntry})`,
            ]);
        } finally {
            missing.mockRestore();
        }

        // OpenCode loads nothing of a directory that it may not look into, and no package above it is named in its place.
        if (isRoot) return;
        const closed = join(older, "closed");
        mkdirSync(closed);
        chmodSync(closed, 0o600);
        try {
            const refused = await run([pathToFileURL(closed).href], linked);
            expect(refused).toMatchObject({
                code: 1,
                warned: [],
                isFound: false,
                last: ["Found 1 issue(s) that need manual attention."],
            });
        } finally {
            chmodSync(closed, 0o700);
        }
    });

    // Rejects a look into the variable's directory alone, and a line that does not say which file holds the entry.
    it("the_doctor_names_the_file_that_holds_the_entry", async () => {
        const { configDir: own, opencodeConfigPath } = installIsolatedHome();
        const cwd = makeTempDir("eidnara-doctor-project-");
        const named = makeTempDir("eidnara-doctor-named-");
        const address = { provider: { local: { options: { baseURL: "http://127.0.0.1:9" } } } };
        process.env.OPENCODE_CONFIG_DIR = named;
        const persons = [opencodeConfigPath, join(own, "tui.json")] as const;
        const variables = [join(named, "opencode.json"), join(named, "tui.jsonc")] as const;
        const entries = (told: string[]) => told.filter((line) => line.includes(" registered in "));

        // The person's directory holds both entries, and the variable's a provider's address alone.
        writeJsonc(persons[0], REGISTERED_PLUGIN);
        writeJsonc(persons[1], REGISTERED_TUI);
        writeJsonc(variables[0], address);
        const tester = await toldBy(cwd);
        expect(tester.errors).toEqual([]);
        expect(tester.code).toBe(0);
        expect(entries(tester.told)).toEqual([
            `Plugin registered in ${persons[0]} (${PLUGIN_ENTRY})`,
            `TUI sidebar plugin registered in ${persons[1]} (${PLUGIN_ENTRY})`,
        ]);
        expect(tester.told).toContain(`OpenCode config: ${persons[0]}`);
        expect(tester.told).toContain(`OpenCode config: ${variables[0]}`);

        // The other way round.
        writeJsonc(persons[0], address);
        rmSync(persons[1]);
        writeJsonc(variables[0], REGISTERED_PLUGIN);
        writeJsonc(variables[1], REGISTERED_TUI);
        const other = await toldBy(cwd);
        expect(other.errors).toEqual([]);
        expect(entries(other.told)).toEqual([
            `Plugin registered in ${variables[0]} (${PLUGIN_ENTRY})`,
            `TUI sidebar plugin registered in ${variables[1]} (${PLUGIN_ENTRY})`,
        ]);

        // Both hold both, as setup left them before it knew of the person's: each file is named, and nothing is wrong.
        writeJsonc(persons[0], REGISTERED_PLUGIN);
        writeJsonc(persons[1], REGISTERED_TUI);
        const twice = await toldBy(cwd);
        expect(twice.errors).toEqual([]);
        expect(entries(twice.told)).toEqual([
            ...[persons[0], variables[0]].map(
                (path) => `Plugin registered in ${path} (${PLUGIN_ENTRY})`,
            ),
            ...[persons[1], variables[1]].map(
                (path) => `TUI sidebar plugin registered in ${path} (${PLUGIN_ENTRY})`,
            ),
        ]);

        // OpenCode reads both siblings of a directory, so an entry counts beside a `.jsonc` without one.
        writeJsonc(variables[1], {});
        writeJsonc(join(own, "tui.jsonc"), {});
        writeJsonc(join(own, "opencode.json"), REGISTERED_PLUGIN);
        writeJsonc(persons[0], {});
        writeJsonc(variables[0], address);
        const sibling = await toldBy(cwd);
        expect(sibling.errors.filter((line) => !line.startsWith("Conflict"))).toEqual([]);
        expect(entries(sibling.told)).toEqual([
            `Plugin registered in ${join(own, "opencode.json")} (${PLUGIN_ENTRY})`,
            `TUI sidebar plugin registered in ${persons[1]} (${PLUGIN_ENTRY})`,
        ]);
        for (const path of [persons[1], join(own, "tui.jsonc"), join(own, "opencode.json")])
            rmSync(path);

        // Neither holds one. The directory without a file is named by the file that would be made there.
        writeJsonc(persons[0], { compaction: { auto: false } });
        writeJsonc(variables[0], address);
        writeJsonc(variables[1], {});
        const neither = await toldBy(cwd);
        expect(neither.code).toBe(1);
        expect(neither.errors).toEqual([
            `Plugin @eidnara/opencode is not registered in ${persons[0]} or ${variables[0]}`,
            `TUI sidebar plugin @eidnara/opencode is not registered in ${join(own, "tui.jsonc")} or ${variables[1]}`,
        ]);

        rmSync(persons[0]);
        rmSync(variables[0]);
        rmSync(variables[1]);
        const files = (name: string) =>
            `${join(own, `${name}.jsonc`)} or ${join(named, `${name}.jsonc`)}`;
        const none = await toldBy(cwd);
        expect(none.errors).toContain(`No opencode.json found at ${files("opencode")}`);
        expect(none.errors).toContain(
            `TUI sidebar plugin @eidnara/opencode is not registered (no tui.json at ${files("tui")})`,
        );
    });

    // Rejects a pass on the strength of one file that hides what is wrong with the other.
    it("tells what is wrong in one directory beside an entry in the other, and names both where a third layer holds it", async () => {
        const { configDir: own, opencodeConfigPath } = installIsolatedHome();
        const cwd = makeTempDir("eidnara-doctor-project-");
        const named = makeTempDir("eidnara-doctor-named-");
        process.env.OPENCODE_CONFIG_DIR = named;
        const variables = join(named, "opencode.json");
        writeJsonc(opencodeConfigPath, REGISTERED_PLUGIN);
        writeJsonc(join(own, "tui.json"), REGISTERED_TUI);

        writeJsonc(variables, { plugin: ["@eidnara/opencode"] });
        expect((await toldBy(cwd)).errors).toEqual([
            `Plugin is registered in ${variables} by the package name @eidnara/opencode, which OpenCode installs from the npm registry; @eidnara/opencode is not published there, so OpenCode does not load it`,
        ]);
        writeFileSync(variables, '{ "plugin": [');
        expect((await toldBy(cwd)).errors).toEqual([
            expect.stringContaining(`Could not parse ${variables} to verify the Plugin entry`),
        ]);

        // The good entry is told, but no repair goes by the files that are left: the bad one can hold what counts.
        const conflicting = '{ "compaction": { "auto": true } }';
        writeFileSync(join(cwd, "opencode.json"), conflicting);
        const withheld = await toldBy(cwd, true);
        expect(readFileSync(join(cwd, "opencode.json"), "utf-8")).toBe(conflicting);
        expect(withheld.told).toContain(
            `Plugin registered in ${opencodeConfigPath} (${PLUGIN_ENTRY})`,
        );
        expect(withheld.errors.at(-1)).toBe(
            `Leaving conflicts in place: ${variables} could not be parsed, or a file that it names by {file:...} could not be read, so Eidnara may not run to replace native compaction.`,
        );
        writeJsonc(variables, {});
        await toldBy(cwd, true);
        expect(parseJsonc(readFileSync(join(cwd, "opencode.json"), "utf-8"))).toEqual({
            compaction: { auto: false },
        });
        writeFileSync(variables, '{ "plugin": [');

        writeJsonc(join(cwd, "opencode.json"), REGISTERED_PLUGIN);
        writeJsonc(opencodeConfigPath, { compaction: { auto: false } });
        // One bad file is one failure: the other lacks the entry, and the project's holds it.
        expect((await toldBy(cwd)).errors).toEqual([
            expect.stringContaining(`Could not parse ${variables} to verify the Plugin entry`),
        ]);
        writeJsonc(variables, {});
        const third = await toldBy(cwd);
        expect(third.errors).toEqual([]);
        expect(third.told).toContain(
            `Plugin registered in another loaded OpenCode config layer (not in ${opencodeConfigPath} or ${variables})`,
        );

        rmSync(join(cwd, "opencode.json"));
        writeFileSync(variables, '{ "plugin": [');
        expect((await toldBy(cwd)).errors.filter((line) => line.includes("Plugin"))).toEqual([
            expect.stringContaining(`Could not parse ${variables} to verify the Plugin entry`),
        ]);

        const advice = "  Run 'setup' to register the installed @eidnara/opencode package";
        const projects = join(cwd, "opencode.json");
        writeJsonc(projects, {});
        // Setup writes to the variable's directory alone, so in the person's file the package name goes by hand.
        for (const [file, other, byHand] of [
            [variables, opencodeConfigPath, []],
            [opencodeConfigPath, variables, [opencodeConfigPath]],
        ] as const) {
            writeJsonc(file, { plugin: ["@eidnara/opencode"], compaction: { auto: false } });
            writeJsonc(other, { compaction: { auto: false } });
            const bare = await toldBy(cwd);
            expect(bare.errors).toEqual([
                expect.stringContaining(`Plugin is registered in ${file} by the package name`),
            ]);
            expect(bare.told.filter((line) => line.startsWith("  "))).toEqual([
                advice,
                ...byHand.map((path) => `  Take the package name out of ${path} by hand`),
            ]);
        }
        const sidebars = join(named, "tui.jsonc");
        writeJsonc(opencodeConfigPath, REGISTERED_PLUGIN);
        writeJsonc(sidebars, { plugin: ["@eidnara/opencode"] });
        expect((await toldBy(cwd)).told.filter((line) => line.startsWith("  "))).toEqual([advice]);
    });

    // Rejects a changed line for whoever sets no variable, and a second look where it names the person's own directory.
    it("goes by one directory where the variable is unset or names the person's own", async () => {
        const { configDir, opencodeConfigPath } = installIsolatedHome();
        const cwd = makeTempDir("eidnara-doctor-project-");
        writeJsonc(opencodeConfigPath, REGISTERED_PLUGIN);
        writeJsonc(join(configDir, "tui.json"), REGISTERED_TUI);
        for (const variable of [undefined, configDir]) {
            if (variable !== undefined) process.env.OPENCODE_CONFIG_DIR = variable;
            const { code, told } = await toldBy(cwd);
            expect(code).toBe(0);
            expect(told.filter((line) => /registered|OpenCode config:/.test(line))).toEqual([
                `OpenCode config: ${opencodeConfigPath}`,
                `Plugin registered in opencode.jsonc (${PLUGIN_ENTRY})`,
                `TUI sidebar plugin registered in tui.json (${PLUGIN_ENTRY})`,
            ]);
        }
    });
});

describe("doctor OpenCode below a checkout's root", () => {
    // Rejects a line for the user's file and the root's alone.
    it("the_doctor_says_the_switches_of_a_sessions_own_file", async () => {
        const { configDir, opencodeConfigPath } = installIsolatedHome();
        writeJsonc(opencodeConfigPath, REGISTERED_PLUGIN);
        writeJsonc(join(configDir, "tui.jsonc"), REGISTERED_TUI);
        const repo = join(makeTempDir("eidnara-doctor-checkout-"), "repo");
        const sub = join(repo, "sub");
        mkdirSync(join(repo, ".git"), { recursive: true });
        mkdirSync(join(sub, ".eidnara"), { recursive: true });
        const file = join(sub, ".eidnara", "eidnara.jsonc");
        writeFileSync(file, '{"memory":{"enabled":false}}');
        const warnings: string[] = [];
        const warnSpy = spyOn(log, "warn").mockImplementation((message: string) => {
            warnings.push(unjudged(message));
        });
        const switches = async (cwd: string) =>
            (await toldBy(cwd)).told.filter((line) => line.startsWith("Memory switches"));
        const line = `Memory switches: ${file} holds memory.enabled: false.`;
        try {
            expect(await switches(sub)).toEqual([line]);
            expect(warnings[0]).toStartWith(
                `[config] ${file} is not the project's file: the plugin goes by the checkout's root, ${repo}. Where the folder keeps a memory of its own, or this file turns memory or capture off, Eidnara's daemon still goes by this one, and by what the root's turns off, for the folds, the memory block, the capture and the review of a session that starts there.`,
            );
            // At the root the file is no session's own, and with no user file beside it the line stands as well.
            expect(await switches(repo)).toEqual([]);
            rmSync(join(configDir, "..", "eidnara"), { recursive: true });
            warnings.length = 0;
            expect(await switches(sub)).toEqual([line]);
            expect(warnings[0]).toStartWith(`[config] ${file} is not the project's file`);
            expect(warnings).not.toContain("No eidnara.jsonc found — using defaults");
            // A file at the root has a line of its own beside it.
            mkdirSync(join(repo, ".eidnara"));
            const roots = join(repo, ".eidnara", "eidnara.jsonc");
            writeFileSync(roots, '{"memory":{"enabled":false}}');
            expect(await switches(sub)).toEqual([line.replace(file, roots), line]);
            expect(await switches(repo)).toEqual([line.replace(file, roots)]);
        } finally {
            warnSpy.mockRestore();
        }
    });
});
