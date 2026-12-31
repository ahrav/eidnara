/// <reference types="bun-types" />

import { afterEach, beforeEach, describe, expect, it } from "bun:test";
import { execFileSync } from "node:child_process";
import { mkdirSync, mkdtempSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import {
    type CompactionPatch,
    type ConflictDisposition,
    detectConflicts,
    formatConflictShort,
    hasOmoPlugin,
    NO_FOLD_AUTHORITY_REASON,
    omoConfigCandidatePaths,
    openCodeConfigLayerPaths,
    pluginEntriesOutside,
    projectOpenCodeConfigPaths,
    projectPluginEntries,
    resolveCompactionForBoot,
} from "./conflict-detector";
import { getOpenCodeConfigPaths } from "./opencode-config-dir";

describe("projectOpenCodeConfigPaths", () => {
    it("lists .opencode/ before the project root and .jsonc before .json", () => {
        expect(projectOpenCodeConfigPaths("/proj")).toEqual([
            join("/proj", ".opencode", "opencode.jsonc"),
            join("/proj", ".opencode", "opencode.json"),
            join("/proj", "opencode.jsonc"),
            join("/proj", "opencode.json"),
        ]);
    });
});

/**
 */
describe("detectConflicts", () => {
    let root: string;
    let projectDir: string;
    let userConfigDir: string;
    let homeDir: string;
    let originalEnv: Record<string, string | undefined>;

    beforeEach(() => {
        root = mkdtempSync(join(tmpdir(), "eidnara-conflict-"));
        projectDir = join(root, "project");
        mkdirSync(projectDir, { recursive: true });
        userConfigDir = join(root, "user-config", "opencode");
        mkdirSync(userConfigDir, { recursive: true });
        homeDir = join(root, "home");
        mkdirSync(homeDir, { recursive: true });

        // The test isolates config-path resolution from inherited environment variables.
        // `XDG_CONFIG_HOME` gives the person's own directory, and `OPENCODE_CONFIG_DIR` would add a second one.
        originalEnv = {
            OPENCODE_CONFIG_DIR: process.env.OPENCODE_CONFIG_DIR,
            XDG_CONFIG_HOME: process.env.XDG_CONFIG_HOME,
            OPENCODE_DISABLE_AUTOCOMPACT: process.env.OPENCODE_DISABLE_AUTOCOMPACT,
            OPENCODE_DISABLE_PRUNE: process.env.OPENCODE_DISABLE_PRUNE,
            OPENCODE_DISABLE_PROJECT_CONFIG: process.env.OPENCODE_DISABLE_PROJECT_CONFIG,
            OPENCODE_CONFIG: process.env.OPENCODE_CONFIG,
            OPENCODE_CONFIG_CONTENT: process.env.OPENCODE_CONFIG_CONTENT,
            HOME: process.env.HOME,
        };
        delete process.env.OPENCODE_CONFIG_DIR;
        process.env.HOME = homeDir;
        process.env.XDG_CONFIG_HOME = join(root, "user-config");
        // On Windows the variable does not lead to it, and no test may read or write the developer's own files.
        expect(getOpenCodeConfigPaths({ binary: "opencode" }).configDir).toBe(userConfigDir);
        // Setting `OPENCODE_DISABLE_AUTOCOMPACT=1` isolates plugin detection from compaction detection.
        process.env.OPENCODE_DISABLE_AUTOCOMPACT = "1";
        // An inherited `OPENCODE_DISABLE_PRUNE` would hide every prune conflict under test.
        delete process.env.OPENCODE_DISABLE_PRUNE;
        // An inherited `OPENCODE_DISABLE_PROJECT_CONFIG` would hide every project-layer fixture.
        delete process.env.OPENCODE_DISABLE_PROJECT_CONFIG;
        // An inherited `OPENCODE_CONFIG` or `OPENCODE_CONFIG_CONTENT` would add a layer the test did not write.
        delete process.env.OPENCODE_CONFIG;
        delete process.env.OPENCODE_CONFIG_CONTENT;
    });

    afterEach(() => {
        for (const [k, v] of Object.entries(originalEnv)) {
            if (v === undefined) delete process.env[k];
            else process.env[k] = v;
        }
        try {
            rmSync(root, { recursive: true, force: true, maxRetries: 10, retryDelay: 100 });
        } catch (error) {
            console.warn(
                `temp root ${root} left behind: ${error instanceof Error ? error.message : String(error)}`,
            );
        }
    });

    function writeProjectConfig(plugins: Array<string | [string, unknown]>): void {
        writeFileSync(join(projectDir, "opencode.json"), JSON.stringify({ plugin: plugins }));
    }

    describe("plugin entries across sibling config files", () => {
        it("reads a plugin entry from opencode.json when an opencode.jsonc sibling exists", () => {
            writeFileSync(join(projectDir, "opencode.jsonc"), JSON.stringify({ plugin: [] }));
            writeProjectConfig(["oh-my-opencode", "@tarquinen/opencode-dcp"]);

            expect(hasOmoPlugin(projectDir)).toBe(true);
            const result = detectConflicts(projectDir);
            expect(result.conflicts.dcpPlugin).toBe(true);
            expect(result.conflicts.omoPreemptiveCompaction).toBe(true);
        });

        it("exposes the raw project plugin entries from both project locations", () => {
            mkdirSync(join(projectDir, ".opencode"), { recursive: true });
            writeFileSync(
                join(projectDir, ".opencode", "opencode.json"),
                JSON.stringify({ plugin: [["file:///dev/eidnara", { dev: true }]] }),
            );
            writeProjectConfig(["other"]);
            expect(projectPluginEntries(projectDir)).toEqual([
                ["file:///dev/eidnara", { dev: true }],
                "other",
            ]);
        });

        // Rejects the bound of Eidnara's own tiers in the parser that OpenCode's files share with them.
        it("reads a layer of OpenCode's nested past the bound of Eidnara's own tiers", () => {
            const nested = `${"[".repeat(127)}${"]".repeat(127)}`;
            writeFileSync(
                join(projectDir, "opencode.json"),
                `{"plugin":["oh-my-opencode"],"provider":${nested}}`,
            );
            expect(projectPluginEntries(projectDir)).toEqual(["oh-my-opencode"]);
        });

        it("exposes no project plugin entries when OPENCODE_DISABLE_PROJECT_CONFIG is set", () => {
            writeProjectConfig(["file:///dev/eidnara"]);
            const prev = process.env.OPENCODE_DISABLE_PROJECT_CONFIG;
            process.env.OPENCODE_DISABLE_PROJECT_CONFIG = "1";
            try {
                expect(projectPluginEntries(projectDir)).toEqual([]);
            } finally {
                if (prev === undefined) delete process.env.OPENCODE_DISABLE_PROJECT_CONFIG;
                else process.env.OPENCODE_DISABLE_PROJECT_CONFIG = prev;
            }
        });
    });

    // OpenCode also accepts `["pkg@version", { ...options }]` tuple entries, which the
    // detector normalizes to the package string before matching.
    describe("plugin entry matching", () => {
        const none = { dcp: false, omo: false };
        const dcp = { dcp: true, omo: false };
        const omo = { dcp: false, omo: true };
        it.each([
            ["an empty plugin list", [], none],
            ["unrelated plugins", ["@eidnara/opencode@latest", "some-other-plugin"], none],
            ["the canonical @tarquinen/opencode-dcp package", ["@tarquinen/opencode-dcp"], dcp],
            ["canonical DCP with a version suffix", ["@tarquinen/opencode-dcp@latest"], dcp],
            ["canonical DCP with a semver range suffix", ["@tarquinen/opencode-dcp@^3.1.0"], dcp],
            ["a DCP fork under a different package name", ["@some-fork/opencode-dcp-fork"], none],
            [
                "a file:// path that contains 'opencode-dcp'",
                ["file:///home/user/work/opencode-dcp-fork"],
                none,
            ],
            ["the canonical oh-my-opencode package", ["oh-my-opencode"], omo],
            ["the canonical oh-my-openagent package alias", ["oh-my-openagent"], omo],
            [
                "canonical OMO with a version suffix",
                ["oh-my-opencode@3.17.5", "oh-my-openagent@latest"],
                omo,
            ],
            ["oh-my-opencode-slim (issue #43)", ["oh-my-opencode-slim"], none],
            [
                "oh-my-opencode-slim with a version suffix (issue #43)",
                ["oh-my-opencode-slim@latest", "oh-my-opencode-slim@1.0.3"],
                none,
            ],
            [
                "a file:// path containing 'oh-my-opencode' (issue #43)",
                ["file:///home/user/workspace/oh-my-opencode-slim-dev"],
                none,
            ],
            [
                "other OMO forks under different package names",
                [
                    "oh-my-opencode-cli",
                    "@some-org/oh-my-opencode-fork",
                    "my-oh-my-opencode-customizations",
                ],
                none,
            ],
            [
                "canonical OMO installed beside slim",
                ["oh-my-opencode-slim", "oh-my-opencode@latest"],
                omo,
            ],
            [
                "DCP expressed as a tuple (issue #49)",
                ["@eidnara/opencode@latest", ["@tarquinen/opencode-dcp@latest", {}]],
                dcp,
            ],
            ["OMO expressed as a tuple (issue #49)", [["oh-my-opencode@latest", {}]], omo],
            [
                "mixed string and tuple entries with unrelated packages (issue #49)",
                [
                    "oh-my-opencode-slim",
                    [
                        "@plannotator/opencode@latest",
                        { workflow: "plan-agent", planningAgents: ["plan"] },
                    ],
                    "@eidnara/opencode@latest",
                ],
                none,
            ],
        ] as Array<
            [string, Array<string | [string, unknown]>, { dcp: boolean; omo: boolean }]
        >)("%s", (_title, plugins, expected) => {
            writeProjectConfig(plugins);
            const result = detectConflicts(projectDir);
            expect(result.conflicts.dcpPlugin).toBe(expected.dcp);
            // Without an OMO config, every default-active OMO hook conflicts.
            expect(result.conflicts.omoPreemptiveCompaction).toBe(expected.omo);
            expect(result.conflicts.omoContextWindowMonitor).toBe(expected.omo);
            expect(result.conflicts.omoAnthropicRecovery).toBe(expected.omo);
            // `OPENCODE_DISABLE_AUTOCOMPACT=1` from `beforeEach` rules out a compaction conflict.
            expect(result.disposition).toBe(expected.dcp || expected.omo ? "disable" : "none");
        });

        // OpenCode 1.19.6 loads a package that a `file:` URL or a path names as it loads the registry's: `opencode debug
        // config` lists it under `plugin_origins` and its hooks run, DCP 3.2.2's among them (outside seat h462, record
        // b04 and the session `dcp-path`).
        it("finds a copy of DCP that is named by its path", () => {
            const copy = join(root, "copies", "dcp");
            mkdirSync(join(copy, "dist"), { recursive: true });
            writeFileSync(
                join(copy, "package.json"),
                JSON.stringify({ name: "@tarquinen/opencode-dcp" }),
            );
            writeFileSync(join(copy, "dist", "index.js"), "");
            for (const entry of [
                `file://${copy}`,
                copy,
                `file://${join(copy, "dist", "index.js")}`,
            ]) {
                writeProjectConfig(["@eidnara/opencode@latest", entry]);
                expect(detectConflicts(projectDir).conflicts.dcpPlugin).toBe(true);
            }
        });

        it("passes a package of another name at a path, whatever the path is called", () => {
            const other = join(root, "copies", "opencode-dcp");
            mkdirSync(other, { recursive: true });
            writeFileSync(join(other, "package.json"), JSON.stringify({ name: "my-own-plugin" }));
            writeProjectConfig([`file://${other}`, other]);
            expect(detectConflicts(projectDir).conflicts.dcpPlugin).toBe(false);
        });
    });

    describe("OMO detection", () => {
        // Each row writes an OMO config that disables all three hooks at one
        // supported config location/format and asserts the conflict clears
        // (the wrapped "[opencode]" form is the unified omo.jsonc of
        // oh-my-openagent >= 4.19.0).
        // Project-scoped rows avoid relying on user config-path resolution,
        // which can be leaked across files by `spyOn(getOpenCodeConfigPaths)`
        // mocks in sibling tests.
        it.each([
            [
                "respects disabled_hooks in project-level .opencode/oh-my-opencode.json (old format)",
                "project-opencode",
                "oh-my-opencode.json",
                false,
            ],
            [
                "respects disabled_hooks in user-level oh-my-openagent.jsonc (old format)",
                "user-config",
                "oh-my-openagent.jsonc",
                false,
            ],
            [
                "detects disabled_hooks in new ~/.omo/omo.jsonc (user-level)",
                "home-omo",
                "omo.jsonc",
                true,
            ],
            [
                "detects disabled_hooks in new .omo/omo.jsonc (project-level)",
                "project-omo",
                "omo.jsonc",
                true,
            ],
            [
                "reads omo.json (fallback) when omo.jsonc does not exist",
                "home-omo",
                "omo.json",
                true,
            ],
        ] as Array<
            [string, string, string, boolean]
        >)("%s", (_title, location, filename, wrapped) => {
            writeProjectConfig(["oh-my-opencode"]);
            const disabled = {
                disabled_hooks: [
                    "preemptive-compaction",
                    "context-window-monitor",
                    "anthropic-context-window-limit-recovery",
                ],
            };
            const dirs: Record<string, string> = {
                "project-opencode": join(projectDir, ".opencode"),
                "user-config": userConfigDir,
                "project-omo": join(projectDir, ".omo"),
                "home-omo": join(homeDir, ".omo"),
            };
            const dir = dirs[location];
            if (!dir) throw new Error(`unknown location ${location}`);
            mkdirSync(dir, { recursive: true });
            writeFileSync(
                join(dir, filename),
                JSON.stringify(wrapped ? { "[opencode]": disabled } : disabled),
            );
            const result = detectConflicts(projectDir);
            expect(result.disposition).toBe("none");
        });

        it("ignores a legacy oh-my-opencode.json at the project root, which OMO never reads", () => {
            writeProjectConfig(["oh-my-opencode"]);
            writeFileSync(
                join(projectDir, "oh-my-opencode.json"),
                JSON.stringify({
                    disabled_hooks: [
                        "preemptive-compaction",
                        "context-window-monitor",
                        "anthropic-context-window-limit-recovery",
                    ],
                }),
            );
            const result = detectConflicts(projectDir);
            expect(result.conflicts.omoPreemptiveCompaction).toBe(true);
            expect(result.conflicts.omoContextWindowMonitor).toBe(true);
            expect(result.conflicts.omoAnthropicRecovery).toBe(true);
        });

        it("reads only omo.jsonc when omo.json sits beside it, like OMO does", () => {
            writeProjectConfig(["oh-my-opencode"]);
            const omoDir = join(homeDir, ".omo");
            mkdirSync(omoDir, { recursive: true });
            // The active file leaves preemptive-compaction enabled.
            writeFileSync(
                join(omoDir, "omo.jsonc"),
                JSON.stringify({
                    "[opencode]": {
                        disabled_hooks: [
                            "context-window-monitor",
                            "anthropic-context-window-limit-recovery",
                        ],
                    },
                }),
            );
            // The stale fallback file disables it; OMO ignores this file, so the detector must too.
            writeFileSync(
                join(omoDir, "omo.json"),
                JSON.stringify({
                    "[opencode]": { disabled_hooks: ["preemptive-compaction"] },
                }),
            );
            const result = detectConflicts(projectDir);
            expect(result.conflicts.omoPreemptiveCompaction).toBe(true);
            expect(result.conflicts.omoContextWindowMonitor).toBe(false);
            expect(result.conflicts.omoAnthropicRecovery).toBe(false);
        });

        it("reads disabled_hooks from both old and new config paths", () => {
            writeProjectConfig(["oh-my-opencode"]);
            // The legacy config path disables only preemptive-compaction.
            const legacyDir = join(projectDir, ".opencode");
            mkdirSync(legacyDir, { recursive: true });
            writeFileSync(
                join(legacyDir, "oh-my-opencode.json"),
                JSON.stringify({
                    disabled_hooks: ["preemptive-compaction"],
                }),
            );
            // The unified config path disables the hooks not disabled by the legacy config.
            const omoDir = join(homeDir, ".omo");
            mkdirSync(omoDir, { recursive: true });
            writeFileSync(
                join(omoDir, "omo.jsonc"),
                JSON.stringify({
                    "[opencode]": {
                        disabled_hooks: [
                            "context-window-monitor",
                            "anthropic-context-window-limit-recovery",
                        ],
                    },
                }),
            );
            const result = detectConflicts(projectDir);
            // Together, the legacy and unified configs disable all three OMO hooks.
            expect(result.disposition).toBe("none");
        });

        it("ignores disabled_hooks in a shadowed omo.json when omo.jsonc exists", () => {
            writeProjectConfig(["oh-my-opencode"]);
            const omoDir = join(homeDir, ".omo");
            mkdirSync(omoDir, { recursive: true });
            writeFileSync(join(omoDir, "omo.jsonc"), JSON.stringify({ "[opencode]": {} }));
            writeFileSync(
                join(omoDir, "omo.json"),
                JSON.stringify({
                    "[opencode]": {
                        disabled_hooks: [
                            "preemptive-compaction",
                            "context-window-monitor",
                            "anthropic-context-window-limit-recovery",
                        ],
                    },
                }),
            );
            const result = detectConflicts(projectDir);
            // The effective omo.jsonc leaves every hook active; the stale omo.json is not consulted.
            expect(result.conflicts.omoPreemptiveCompaction).toBe(true);
            expect(result.conflicts.omoContextWindowMonitor).toBe(true);
            expect(result.conflicts.omoAnthropicRecovery).toBe(true);
        });

        it("ignores new omo.jsonc when OMO is not installed", () => {
            writeProjectConfig([]);
            const omoDir = join(homeDir, ".omo");
            mkdirSync(omoDir, { recursive: true });
            writeFileSync(
                join(omoDir, "omo.jsonc"),
                JSON.stringify({
                    "[opencode]": {
                        disabled_hooks: ["preemptive-compaction"],
                    },
                }),
            );
            const result = detectConflicts(projectDir);
            expect(result.disposition).toBe("none");
        });
    });

    // `readJsoncFile<T>` asserts a TypeScript type but never checks the runtime shape, so a
    // repo-controlled config can hand the detector any JSON value where an array is expected.
    describe("malformed config shapes are ignored, not thrown", () => {
        it.each([
            5,
            true,
            {},
            { "0": "@tarquinen/opencode-dcp" },
            "oh-my-opencode",
        ])("non-array `plugin` value %j in project config does not throw", (plugin) => {
            writeFileSync(join(projectDir, "opencode.json"), JSON.stringify({ plugin }));
            mkdirSync(join(projectDir, ".opencode"), { recursive: true });
            writeFileSync(
                join(projectDir, ".opencode", "opencode.json"),
                JSON.stringify({ plugin }),
            );
            let result: ReturnType<typeof detectConflicts> | undefined;
            expect(() => {
                result = detectConflicts(projectDir);
            }).not.toThrow();
            expect(result?.disposition).toBe("none");
        });

        it.each([
            [
                "project legacy",
                (dir: string) => join(dir, ".opencode", "oh-my-opencode.json"),
                false,
            ],
            ["home unified", (_dir: string, home: string) => join(home, ".omo", "omo.json"), true],
            ["project unified", (dir: string) => join(dir, ".omo", "omo.json"), true],
        ] as Array<
            [string, (dir: string, home: string) => string, boolean]
        >)("non-array `disabled_hooks` in %s OMO config does not throw and leaves hooks active", (_label, pathFor, wrapped) => {
            writeProjectConfig(["oh-my-opencode"]);
            const target = pathFor(projectDir, homeDir);
            mkdirSync(join(target, ".."), { recursive: true });
            const body = { disabled_hooks: { "preemptive-compaction": true } };
            writeFileSync(target, JSON.stringify(wrapped ? { "[opencode]": body } : body));
            let result: ReturnType<typeof detectConflicts> | undefined;
            expect(() => {
                result = detectConflicts(projectDir);
            }).not.toThrow();
            expect(result?.conflicts.omoPreemptiveCompaction).toBe(true);
        });

        it("refuses a FIFO at a config path instead of blocking on it", () => {
            execFileSync("mkfifo", [join(projectDir, "opencode.json")]);
            writeFileSync(
                join(userConfigDir, "opencode.json"),
                JSON.stringify({ plugin: ["@tarquinen/opencode-dcp"] }),
            );
            let result: ReturnType<typeof detectConflicts> | undefined;
            expect(() => {
                result = detectConflicts(projectDir);
            }).not.toThrow();
            expect(result?.conflicts.dcpPlugin).toBe(true);
        });

        it("non-string entries inside `disabled_hooks` are skipped", () => {
            writeProjectConfig(["oh-my-opencode"]);
            const legacyDir = join(projectDir, ".opencode");
            mkdirSync(legacyDir, { recursive: true });
            writeFileSync(
                join(legacyDir, "oh-my-opencode.json"),
                JSON.stringify({ disabled_hooks: [42, null, "preemptive-compaction", {}] }),
            );
            const result = detectConflicts(projectDir);
            expect(result.conflicts.omoPreemptiveCompaction).toBe(false);
            expect(result.conflicts.omoContextWindowMonitor).toBe(true);
        });
    });

    // When Eidnara compaction is off, the detector must not treat native compaction.auto or compaction.prune as a plugin-disabling conflict.
    // When Eidnara compaction is on, the detector treats `compaction.auto` and `compaction.prune` as conflicts.
    //
    describe("compaction-off mode matrix (issue #266)", () => {
        // Tests that exercise compaction detection clear `OPENCODE_DISABLE_AUTOCOMPACT`, which the suite setup sets to `1`.
        function writeCompactionConfig(auto: boolean, prune = false): void {
            const prev = process.env.OPENCODE_DISABLE_AUTOCOMPACT;
            delete process.env.OPENCODE_DISABLE_AUTOCOMPACT;
            writeFileSync(
                join(projectDir, "opencode.json"),
                JSON.stringify({ compaction: { auto, prune } }),
            );
            if (prev !== undefined) process.env.OPENCODE_DISABLE_AUTOCOMPACT = prev;
        }

        function detectWithMode(
            compactionEnabled: boolean,
            more?: Parameters<typeof detectConflicts>[1],
        ) {
            const prev = process.env.OPENCODE_DISABLE_AUTOCOMPACT;
            delete process.env.OPENCODE_DISABLE_AUTOCOMPACT;
            try {
                return detectConflicts(projectDir, { compactionEnabled, ...more });
            } finally {
                if (prev !== undefined) process.env.OPENCODE_DISABLE_AUTOCOMPACT = prev;
            }
        }

        it.each([
            [
                "Eidnara folds + auto=true → disable, patch auto=false",
                true,
                true,
                false,
                "disable",
                { auto: false },
            ],
            ["Eidnara folds + auto=false → none", true, false, false, "none", {}],
            [
                "Eidnara folds + auto=false, prune=true → disable, patch prune=false",
                true,
                false,
                true,
                "disable",
                { prune: false },
            ],
            [
                "native folds + auto=true → none (native compaction folds)",
                false,
                true,
                false,
                "none",
                {},
            ],
            [
                "native folds + auto=false → warn, patch auto=true",
                false,
                false,
                false,
                "warn",
                { auto: true },
            ],
            [
                "native folds + auto=false, prune=true → warn (prune is not a fold)",
                false,
                false,
                true,
                "warn",
                { auto: true },
            ],
            ["native folds + auto=true, prune=true → none", false, true, true, "none", {}],
        ] as Array<
            [string, boolean, boolean, boolean, ConflictDisposition, CompactionPatch]
        >)("%s", (_title, compactionEnabled, auto, prune, disposition, patch) => {
            writeCompactionConfig(auto, prune);
            const result = detectWithMode(compactionEnabled);
            expect(result.disposition).toBe(disposition);
            expect(result.compactionPatch).toEqual(patch);
            expect(result.unresolved).toEqual([]);
            expect(result.conflicts.noFoldAuthority).toBe(disposition === "warn");
            expect(result.reasons.includes(NO_FOLD_AUTHORITY_REASON)).toBe(disposition === "warn");
            expect(result.nativeCompaction).toEqual({ auto, prune });
        });

        it.each([
            [true, true],
            [true, false],
            [false, true],
            [false, false],
        ])("a refused configuration leaves auto=%s, prune=%s alone, and another plugin stays a conflict", (auto, prune) => {
            for (const plugin of [[], ["@tarquinen/opencode-dcp"]]) {
                writeFileSync(
                    join(projectDir, "opencode.json"),
                    JSON.stringify({ plugin, compaction: { auto, prune } }),
                );
                for (const resolvedCompaction of [undefined, { auto, prune }]) {
                    const result = detectWithMode(false, {
                        authorityUnknown: true,
                        resolvedCompaction,
                    });
                    expect(result.disposition).toBe(plugin.length > 0 ? "disable" : "none");
                    expect(result.reasons).toHaveLength(plugin.length);
                    expect(result.compactionPatch).toEqual({});
                    expect(result.unresolved).toEqual([]);
                    expect(result.nativeCompaction).toEqual({ auto, prune });
                }
            }
        });

        it.each([
            ["DCP", ["@tarquinen/opencode-dcp"]],
            ["OMO", ["oh-my-opencode"]],
        ])("native folds + auto=false + %s → disable, keeping the auto=true patch", (_name, plugins) => {
            const prev = process.env.OPENCODE_DISABLE_AUTOCOMPACT;
            delete process.env.OPENCODE_DISABLE_AUTOCOMPACT;
            try {
                writeFileSync(
                    join(projectDir, "opencode.json"),
                    JSON.stringify({ plugin: plugins, compaction: { auto: false } }),
                );
                const result = detectConflicts(projectDir, { compactionEnabled: false });
                expect(result.conflicts.noFoldAuthority).toBe(true);
                expect(result.disposition).toBe("disable");
                expect(result.compactionPatch).toEqual({ auto: true });
            } finally {
                if (prev !== undefined) process.env.OPENCODE_DISABLE_AUTOCOMPACT = prev;
            }
        });

        it("reports an environment-forced auto=false under native folds as unresolved by its source", () => {
            writeCompactionConfig(true);
            process.env.OPENCODE_DISABLE_AUTOCOMPACT = "1";
            const result = detectConflicts(projectDir, { compactionEnabled: false });
            expect(result.disposition).toBe("warn");
            expect(result.compactionPatch).toEqual({});
            expect(result.unresolved).toEqual([
                "compaction.auto is set by OPENCODE_DISABLE_AUTOCOMPACT; a config file edit cannot change it to true",
            ]);
        });

        it("reports an inline OPENCODE_CONFIG_CONTENT auto=false under native folds as unresolved by its source", () => {
            const prevInline = process.env.OPENCODE_CONFIG_CONTENT;
            process.env.OPENCODE_CONFIG_CONTENT = JSON.stringify({ compaction: { auto: false } });
            try {
                writeCompactionConfig(true);
                const result = detectWithMode(false);
                expect(result.disposition).toBe("warn");
                expect(result.compactionPatch).toEqual({});
                expect(result.unresolved).toEqual([
                    "compaction.auto is set by OPENCODE_CONFIG_CONTENT; a config file edit cannot change it to true",
                ]);
            } finally {
                if (prevInline === undefined) delete process.env.OPENCODE_CONFIG_CONTENT;
                else process.env.OPENCODE_CONFIG_CONTENT = prevInline;
            }
        });

        it("reports a host-resolved auto=false the config files do not set as unresolved", () => {
            writeCompactionConfig(true);
            const prev = process.env.OPENCODE_DISABLE_AUTOCOMPACT;
            delete process.env.OPENCODE_DISABLE_AUTOCOMPACT;
            try {
                const result = detectConflicts(projectDir, {
                    compactionEnabled: false,
                    resolvedCompaction: { auto: false, prune: false },
                });
                expect(result.disposition).toBe("warn");
                expect(result.compactionPatch).toEqual({});
                expect(result.unresolved).toEqual([
                    "compaction.auto is set by a host configuration layer outside the config files; a config file edit cannot change it to true",
                ]);
            } finally {
                if (prev !== undefined) process.env.OPENCODE_DISABLE_AUTOCOMPACT = prev;
            }
        });

        it("formats a warning without claiming Eidnara is disabled", () => {
            writeCompactionConfig(false);
            const text = formatConflictShort(detectWithMode(false));
            expect(text).toContain("running with a configuration warning");
            expect(text).toContain(NO_FOLD_AUTHORITY_REASON);
            expect(text).not.toContain("disabled");
            expect(text).toContain("Fix: run `eidnara doctor`");
        });

        it("points an unresolved source at the host's resolved config instead of file-based doctor", () => {
            writeCompactionConfig(true);
            const prev = process.env.OPENCODE_DISABLE_AUTOCOMPACT;
            delete process.env.OPENCODE_DISABLE_AUTOCOMPACT;
            try {
                const text = formatConflictShort(
                    detectConflicts(projectDir, {
                        compactionEnabled: false,
                        resolvedCompaction: { auto: false, prune: false },
                    }),
                );
                expect(text).toContain("opencode debug config");
                expect(text).not.toContain("eidnara doctor");
            } finally {
                if (prev !== undefined) process.env.OPENCODE_DISABLE_AUTOCOMPACT = prev;
            }
        });

        // DCP and OMO conflicts disable the plugin whether compactionEnabled is true or false.
        it("Eidnara OFF + DCP plugin → DCP conflict still fires (compaction-off does not broaden compatibility)", () => {
            writeProjectConfig(["@tarquinen/opencode-dcp"]);
            const result = detectWithMode(false);
            expect(result.conflicts.dcpPlugin).toBe(true);
            expect(result.disposition).toBe("disable");
        });

        it("Eidnara OFF + OMO hooks → OMO conflicts still fire in both modes", () => {
            writeProjectConfig(["oh-my-opencode"]);
            const result = detectWithMode(false);
            expect(result.conflicts.omoPreemptiveCompaction).toBe(true);
            expect(result.disposition).toBe("disable");
        });

        // `detectConflicts` defaults `compactionEnabled` to `true` when options omit it.
        // `detectConflicts` uses file-based compaction detection when `resolvedCompaction` is absent.
        it("default (no options) treats compaction.auto=true as a conflict (fail toward mode-on)", () => {
            writeCompactionConfig(true);
            const prev = process.env.OPENCODE_DISABLE_AUTOCOMPACT;
            delete process.env.OPENCODE_DISABLE_AUTOCOMPACT;
            try {
                const result = detectConflicts(projectDir);
                expect(result.conflicts.compactionAuto).toBe(true);
                expect(result.disposition).toBe("disable");
            } finally {
                if (prev !== undefined) process.env.OPENCODE_DISABLE_AUTOCOMPACT = prev;
            }
        });
    });

    // The terminal hands over the host's resolved config, which the files need not tell.
    describe("resolved-config arm (issue #309)", () => {
        function withoutAutoCompactEnv<T>(fn: () => T): T {
            const prev = process.env.OPENCODE_DISABLE_AUTOCOMPACT;
            delete process.env.OPENCODE_DISABLE_AUTOCOMPACT;
            try {
                return fn();
            } finally {
                if (prev !== undefined) process.env.OPENCODE_DISABLE_AUTOCOMPACT = prev;
            }
        }

        it("resolved auto=false + file layer that would default true → NO conflict (#309)", () => {
            // Without a compaction block or environment override, file-based detection defaults `auto` to `true`.
            // `resolvedCompaction.auto=false` overrides the file-based default.
            withoutAutoCompactEnv(() => {
                const result = detectConflicts(projectDir, {
                    compactionEnabled: true,
                    resolvedCompaction: { auto: false, prune: false },
                });
                expect(result.conflicts.compactionAuto).toBe(false);
                expect(result.disposition).toBe("none");
                expect(result.nativeCompaction.auto).toBe(false);
            });
        });

        it("resolved auto=true → conflict, message carries '(resolved config)'", () => {
            withoutAutoCompactEnv(() => {
                const result = detectConflicts(projectDir, {
                    compactionEnabled: true,
                    resolvedCompaction: { auto: true, prune: false },
                });
                expect(result.conflicts.compactionAuto).toBe(true);
                expect(result.disposition).toBe("disable");
                expect(result.reasons.join("; ")).toContain("(resolved config)");
            });
        });

        it("resolved prune=true → conflict, message carries '(resolved config)'", () => {
            withoutAutoCompactEnv(() => {
                const result = detectConflicts(projectDir, {
                    compactionEnabled: true,
                    resolvedCompaction: { auto: false, prune: true },
                });
                expect(result.conflicts.compactionPrune).toBe(true);
                expect(result.disposition).toBe("disable");
                expect(result.reasons.join("; ")).toContain("(resolved config)");
            });
        });

        it("resolved arm is skipped when resolvedCompaction is absent (file-based fallback unchanged)", () => {
            withoutAutoCompactEnv(() => {
                const result = detectConflicts(projectDir, { compactionEnabled: true });
                expect(result.conflicts.compactionAuto).toBe(true);
                expect(result.disposition).toBe("disable");
                // `resolvedCompaction` is not reported for file-based detection.
                expect(result.reasons.join("; ")).not.toContain("(resolved config)");
            });
        });

        it("OPENCODE_DISABLE_AUTOCOMPACT does not override the resolved arm (host already applied it)", () => {
            // The host folds the flag into the resolved config before the plugin sees it,
            // so the resolved block is authoritative for both `auto` and `prune`.
            process.env.OPENCODE_DISABLE_AUTOCOMPACT = "1";
            try {
                const result = detectConflicts(projectDir, {
                    compactionEnabled: true,
                    resolvedCompaction: { auto: false, prune: true },
                });
                expect(result.conflicts.compactionAuto).toBe(false);
                expect(result.conflicts.compactionPrune).toBe(true);
                expect(result.disposition).toBe("disable");
                expect(result.nativeCompaction.auto).toBe(false);
                expect(result.nativeCompaction.prune).toBe(true);
            } finally {
                delete process.env.OPENCODE_DISABLE_AUTOCOMPACT;
            }
        });

        it("compaction-off mode: resolved auto=true is NOT a conflict (native compaction active)", () => {
            withoutAutoCompactEnv(() => {
                const result = detectConflicts(projectDir, {
                    compactionEnabled: false,
                    resolvedCompaction: { auto: true, prune: false },
                });
                expect(result.conflicts.compactionAuto).toBe(false);
                expect(result.disposition).toBe("none");
                // Native compaction state remains reported when compactionEnabled is false.
                expect(result.nativeCompaction.auto).toBe(true);
            });
        });
    });

    // The host reads OPENCODE_DISABLE_AUTOCOMPACT through `truthy()`: only "true" or "1"
    // (case-insensitive) count, and the flag zeroes `compaction.auto` only. `compaction.prune`
    // has its own OPENCODE_DISABLE_PRUNE flag. The detector must mirror that or it reports a
    // compaction state the host is not actually running.
    // The host deep-merges every config layer (user `opencode.json` then `opencode.jsonc`,
    // then project root, then `.opencode/`) and applies `{auto: true, prune: false}` defaults
    // only to keys no layer set. File-based detection must reproduce that or it reports a
    // compaction state the host is not running.
    describe("file-based compaction resolution mirrors host layer merging", () => {
        function detect() {
            const prev = process.env.OPENCODE_DISABLE_AUTOCOMPACT;
            delete process.env.OPENCODE_DISABLE_AUTOCOMPACT;
            try {
                return detectConflicts(projectDir, { compactionEnabled: true });
            } finally {
                if (prev !== undefined) process.env.OPENCODE_DISABLE_AUTOCOMPACT = prev;
            }
        }

        it("a layer that sets only prune leaves auto at the host default (true)", () => {
            writeFileSync(
                join(projectDir, "opencode.json"),
                JSON.stringify({ compaction: { prune: false } }),
            );
            const result = detect();
            expect(result.nativeCompaction).toEqual({ auto: true, prune: false });
            expect(result.conflicts.compactionAuto).toBe(true);
        });

        it("a layer that sets only auto leaves prune at the host default (false)", () => {
            writeFileSync(
                join(projectDir, "opencode.json"),
                JSON.stringify({ compaction: { auto: false } }),
            );
            const result = detect();
            expect(result.nativeCompaction).toEqual({ auto: false, prune: false });
            expect(result.disposition).toBe("none");
        });

        it("merges keys across layers: project auto=false + user prune=true → prune conflict only", () => {
            mkdirSync(join(projectDir, ".opencode"), { recursive: true });
            writeFileSync(
                join(projectDir, ".opencode", "opencode.json"),
                JSON.stringify({ compaction: { auto: false } }),
            );
            writeFileSync(
                join(userConfigDir, "opencode.json"),
                JSON.stringify({ compaction: { prune: true } }),
            );
            const result = detect();
            expect(result.nativeCompaction).toEqual({ auto: false, prune: true });
            expect(result.conflicts.compactionAuto).toBe(false);
            expect(result.conflicts.compactionPrune).toBe(true);
        });

        it("reads opencode.json even when a sibling opencode.jsonc exists", () => {
            writeFileSync(join(projectDir, "opencode.jsonc"), JSON.stringify({ theme: "dark" }));
            writeFileSync(
                join(projectDir, "opencode.json"),
                JSON.stringify({ compaction: { auto: false } }),
            );
            const result = detect();
            expect(result.nativeCompaction.auto).toBe(false);
            expect(result.conflicts.compactionAuto).toBe(false);
        });

        it("higher layer wins: user auto=true is overridden by .opencode auto=false", () => {
            writeFileSync(
                join(userConfigDir, "opencode.json"),
                JSON.stringify({ compaction: { auto: true } }),
            );
            mkdirSync(join(projectDir, ".opencode"), { recursive: true });
            writeFileSync(
                join(projectDir, ".opencode", "opencode.json"),
                JSON.stringify({ compaction: { auto: false } }),
            );
            const result = detect();
            expect(result.conflicts.compactionAuto).toBe(false);
        });

        it("within one directory opencode.jsonc overrides opencode.json", () => {
            writeFileSync(
                join(projectDir, "opencode.json"),
                JSON.stringify({ compaction: { auto: true } }),
            );
            writeFileSync(
                join(projectDir, "opencode.jsonc"),
                JSON.stringify({ compaction: { auto: false } }),
            );
            const result = detect();
            expect(result.conflicts.compactionAuto).toBe(false);
        });

        it("ignores non-boolean compaction values instead of coercing them", () => {
            writeFileSync(
                join(projectDir, "opencode.json"),
                JSON.stringify({ compaction: { auto: "false", prune: 1 } }),
            );
            const result = detect();
            expect(result.nativeCompaction).toEqual({ auto: true, prune: false });
        });
    });

    // OpenCode 1.19.6 reads the project files of every directory from the checkout's root down to the one a session
    // starts in, and `~/.opencode/` behind them. Each expectation is what `opencode debug config` printed for the same
    // files, run in `<project>/packages/app` or with the home below: `"auto": true` over the user's `"auto": false`,
    // and the plugin under `plugin_origins` (outside seat h462, records a06, a12, a10, b06, b14, b08, p01, p02).
    describe("a layer above the session's directory, and ~/.opencode", () => {
        let sessionDir: string;

        beforeEach(() => {
            execFileSync("git", ["init", "-q", projectDir]);
            sessionDir = join(projectDir, "packages", "app");
            mkdirSync(sessionDir, { recursive: true });
            writeFileSync(
                join(userConfigDir, "opencode.json"),
                JSON.stringify({ compaction: { auto: false, prune: false } }),
            );
            delete process.env.OPENCODE_DISABLE_AUTOCOMPACT;
        });

        const detect = (directory: string) =>
            detectConflicts(directory, { compactionEnabled: true });
        const layer = (dir: string, config: unknown) => {
            mkdirSync(dir, { recursive: true });
            writeFileSync(join(dir, "opencode.json"), JSON.stringify(config));
        };

        it("finds compaction.auto=true in the project file of the checkout's root", () => {
            layer(projectDir, { compaction: { auto: true } });
            expect(detect(projectDir).conflicts.compactionAuto).toBe(true);
            expect(detect(sessionDir).conflicts.compactionAuto).toBe(true);
        });

        it("finds compaction.prune=true in .opencode/ of the checkout's root", () => {
            layer(join(projectDir, ".opencode"), { compaction: { prune: true } });
            expect(detect(sessionDir).conflicts.compactionPrune).toBe(true);
        });

        it("finds DCP where `opencode plugin`, run below the root, wrote it", () => {
            layer(join(projectDir, ".opencode"), { plugin: ["@tarquinen/opencode-dcp@latest"] });
            expect(detect(sessionDir).conflicts.dcpPlugin).toBe(true);
        });

        it("lets the nearer project file win over the root's", () => {
            layer(projectDir, { compaction: { auto: true } });
            layer(sessionDir, { compaction: { auto: false } });
            expect(detect(sessionDir).conflicts.compactionAuto).toBe(false);
        });

        it("finds compaction.auto=true in ~/.opencode/opencode.json, over the project's files", () => {
            layer(join(homeDir, ".opencode"), { compaction: { auto: true } });
            layer(join(projectDir, ".opencode"), { compaction: { auto: false } });
            expect(detect(projectDir).conflicts.compactionAuto).toBe(true);
        });

        it("finds DCP in ~/.opencode/opencode.json", () => {
            layer(join(homeDir, ".opencode"), { plugin: ["@tarquinen/opencode-dcp@latest"] });
            expect(detect(projectDir).conflicts.dcpPlugin).toBe(true);
        });
    });

    describe("OPENCODE_DISABLE_PROJECT_CONFIG removes the project layers, like the host", () => {
        function withFlag<T>(run: () => T): T {
            const prev = process.env.OPENCODE_DISABLE_PROJECT_CONFIG;
            process.env.OPENCODE_DISABLE_PROJECT_CONFIG = "1";
            try {
                return run();
            } finally {
                if (prev === undefined) delete process.env.OPENCODE_DISABLE_PROJECT_CONFIG;
                else process.env.OPENCODE_DISABLE_PROJECT_CONFIG = prev;
            }
        }

        it("lists only the user layers", () => {
            const user = getOpenCodeConfigPaths({ binary: "opencode" });
            // `~/.opencode/` is no project file: OpenCode 1.19.6 reads it under the flag too (record p10).
            expect(withFlag(() => openCodeConfigLayerPaths(projectDir))).toEqual([
                user.configJson,
                user.configJsonc,
                join(homeDir, ".opencode", "opencode.json"),
                join(homeDir, ".opencode", "opencode.jsonc"),
            ]);
        });

        it("ignores a DCP entry in a project file the host does not load", () => {
            writeProjectConfig(["@tarquinen/opencode-dcp"]);
            mkdirSync(join(projectDir, ".opencode"), { recursive: true });
            writeFileSync(
                join(projectDir, ".opencode", "opencode.jsonc"),
                JSON.stringify({ plugin: ["oh-my-opencode"] }),
            );
            const result = withFlag(() => detectConflicts(projectDir));
            expect(result.disposition).toBe("none");
        });

        it("still reads the user layer", () => {
            writeFileSync(
                join(userConfigDir, "opencode.json"),
                JSON.stringify({ plugin: ["@tarquinen/opencode-dcp"] }),
            );
            const result = withFlag(() => detectConflicts(projectDir));
            expect(result.conflicts.dcpPlugin).toBe(true);
        });
    });

    describe("OPENCODE_CONFIG adds a file layer between the user and project layers", () => {
        function withCustom<T>(filePath: string, run: () => T): T {
            const prev = process.env.OPENCODE_CONFIG;
            process.env.OPENCODE_CONFIG = filePath;
            try {
                return run();
            } finally {
                if (prev === undefined) delete process.env.OPENCODE_CONFIG;
                else process.env.OPENCODE_CONFIG = prev;
            }
        }

        it("places the custom file after the user layers and before the project layers", () => {
            const custom = join(root, "custom.jsonc");
            const user = getOpenCodeConfigPaths({ binary: "opencode" });
            // The project is a checkout's root, so its file is the first project file.
            mkdirSync(join(projectDir, ".git"));
            const layers = withCustom(custom, () => openCodeConfigLayerPaths(projectDir));
            expect(layers.slice(0, 3)).toEqual([user.configJson, user.configJsonc, custom]);
            expect(layers[3]).toBe(join(projectDir, "opencode.json"));
        });

        it("detects a DCP plugin supplied only through the custom file", () => {
            const custom = join(root, "custom.jsonc");
            writeFileSync(custom, JSON.stringify({ plugin: ["@tarquinen/opencode-dcp"] }));
            writeProjectConfig([]);
            const result = withCustom(custom, () => detectConflicts(projectDir));
            expect(result.conflicts.dcpPlugin).toBe(true);
        });

        it("lets the custom file override the user layer and the project layer override it", () => {
            const prevAuto = process.env.OPENCODE_DISABLE_AUTOCOMPACT;
            delete process.env.OPENCODE_DISABLE_AUTOCOMPACT;
            try {
                const custom = join(root, "custom.jsonc");
                writeFileSync(
                    join(userConfigDir, "opencode.json"),
                    JSON.stringify({ compaction: { auto: true, prune: true } }),
                );
                writeFileSync(
                    custom,
                    JSON.stringify({ compaction: { auto: false, prune: false } }),
                );
                writeFileSync(
                    join(projectDir, "opencode.json"),
                    JSON.stringify({ compaction: { prune: true } }),
                );
                const result = withCustom(custom, () =>
                    detectConflicts(projectDir, { compactionEnabled: true }),
                );
                expect(result.nativeCompaction).toEqual({ auto: false, prune: true });
            } finally {
                if (prevAuto === undefined) delete process.env.OPENCODE_DISABLE_AUTOCOMPACT;
                else process.env.OPENCODE_DISABLE_AUTOCOMPACT = prevAuto;
            }
        });
    });

    describe("OPENCODE_CONFIG_CONTENT is the highest file-arm layer", () => {
        function withInline<T>(content: string | undefined, run: () => T): T {
            const prev = process.env.OPENCODE_CONFIG_CONTENT;
            if (content === undefined) delete process.env.OPENCODE_CONFIG_CONTENT;
            else process.env.OPENCODE_CONFIG_CONTENT = content;
            try {
                return run();
            } finally {
                if (prev === undefined) delete process.env.OPENCODE_CONFIG_CONTENT;
                else process.env.OPENCODE_CONFIG_CONTENT = prev;
            }
        }

        it("detects a DCP plugin supplied only through the inline config", () => {
            writeProjectConfig(["@eidnara/opencode"]);
            const result = withInline(
                JSON.stringify({ plugin: ["@tarquinen/opencode-dcp@latest"] }),
                () => detectConflicts(projectDir),
            );
            expect(result.conflicts.dcpPlugin).toBe(true);
        });

        it("detects OMO supplied only through the inline config", () => {
            writeProjectConfig([]);
            const result = withInline(JSON.stringify({ plugin: ["oh-my-opencode"] }), () =>
                detectConflicts(projectDir),
            );
            expect(result.conflicts.omoPreemptiveCompaction).toBe(true);
        });

        it("inline compaction overrides every file layer, like the host merge order", () => {
            const prevAuto = process.env.OPENCODE_DISABLE_AUTOCOMPACT;
            delete process.env.OPENCODE_DISABLE_AUTOCOMPACT;
            try {
                mkdirSync(join(projectDir, ".opencode"), { recursive: true });
                writeFileSync(
                    join(projectDir, ".opencode", "opencode.jsonc"),
                    JSON.stringify({ compaction: { auto: true, prune: true } }),
                );
                const result = withInline(
                    JSON.stringify({ compaction: { auto: false, prune: false } }),
                    () => detectConflicts(projectDir, { compactionEnabled: true }),
                );
                expect(result.nativeCompaction).toEqual({ auto: false, prune: false });
                expect(result.conflicts.compactionAuto).toBe(false);
                expect(result.conflicts.compactionPrune).toBe(false);
            } finally {
                if (prevAuto === undefined) delete process.env.OPENCODE_DISABLE_AUTOCOMPACT;
                else process.env.OPENCODE_DISABLE_AUTOCOMPACT = prevAuto;
            }
        });

        it.each([
            "{ not json",
            "[]",
            "42",
            "",
        ])("malformed or non-object inline content %j contributes nothing", (content) => {
            writeProjectConfig(["@tarquinen/opencode-dcp"]);
            let result: ReturnType<typeof detectConflicts> | undefined;
            expect(() => {
                result = withInline(content, () => detectConflicts(projectDir));
            }).not.toThrow();
            expect(result?.conflicts.dcpPlugin).toBe(true);
        });
    });

    describe("OPENCODE_DISABLE_AUTOCOMPACT host semantics (file-based arm)", () => {
        function detectWithEnv(value: string | undefined) {
            return detectWithFlag("OPENCODE_DISABLE_AUTOCOMPACT", value);
        }

        it.each([
            "0",
            "false",
            "no",
            "off",
            "yes",
        ])("value %j is NOT a disable signal, so auto=true still conflicts", (value) => {
            writeFileSync(
                join(projectDir, "opencode.json"),
                JSON.stringify({ compaction: { auto: true, prune: false } }),
            );
            const result = detectWithEnv(value);
            expect(result.conflicts.compactionAuto).toBe(true);
            expect(result.nativeCompaction.auto).toBe(true);
        });

        it.each([
            "1",
            "true",
            "TRUE",
            "True",
        ])("value %j disables auto exactly like the host", (value) => {
            writeFileSync(
                join(projectDir, "opencode.json"),
                JSON.stringify({ compaction: { auto: true, prune: false } }),
            );
            const result = detectWithEnv(value);
            expect(result.conflicts.compactionAuto).toBe(false);
            expect(result.nativeCompaction.auto).toBe(false);
        });

        it("leaves prune untouched: OPENCODE_DISABLE_AUTOCOMPACT=1 + prune=true still conflicts on prune", () => {
            writeFileSync(
                join(projectDir, "opencode.json"),
                JSON.stringify({ compaction: { auto: true, prune: true } }),
            );
            const result = detectWithEnv("1");
            expect(result.conflicts.compactionAuto).toBe(false);
            expect(result.conflicts.compactionPrune).toBe(true);
            expect(result.disposition).toBe("disable");
            expect(result.nativeCompaction).toEqual({ auto: false, prune: true });
        });
    });

    describe("OPENCODE_DISABLE_PRUNE host semantics (file-based arm)", () => {
        function detectWithEnv(value: string | undefined) {
            return detectWithFlag("OPENCODE_DISABLE_PRUNE", value);
        }

        // The spelling rule is shared with OPENCODE_DISABLE_AUTOCOMPACT.
        it.each([
            ["0", true],
            ["1", false],
        ])("value %j leaves prune conflicting = %p, like the host", (value, conflicts) => {
            writeFileSync(
                join(projectDir, "opencode.json"),
                JSON.stringify({ compaction: { auto: false, prune: true } }),
            );
            const result = detectWithEnv(value);
            expect(result.conflicts.compactionPrune).toBe(conflicts);
            expect(result.nativeCompaction.prune).toBe(conflicts);
            expect(result.disposition).toBe(conflicts ? "disable" : "none");
        });

        it("leaves auto untouched: OPENCODE_DISABLE_PRUNE=1 + auto=true still conflicts on auto", () => {
            // The suite's `beforeEach` sets OPENCODE_DISABLE_AUTOCOMPACT=1; clear it so auto is
            // decided by the file layer alone.
            const prevAuto = process.env.OPENCODE_DISABLE_AUTOCOMPACT;
            delete process.env.OPENCODE_DISABLE_AUTOCOMPACT;
            try {
                writeFileSync(
                    join(projectDir, "opencode.json"),
                    JSON.stringify({ compaction: { auto: true, prune: true } }),
                );
                const result = detectWithEnv("1");
                expect(result.conflicts.compactionAuto).toBe(true);
                expect(result.conflicts.compactionPrune).toBe(false);
                expect(result.nativeCompaction).toEqual({ auto: true, prune: false });
            } finally {
                if (prevAuto === undefined) delete process.env.OPENCODE_DISABLE_AUTOCOMPACT;
                else process.env.OPENCODE_DISABLE_AUTOCOMPACT = prevAuto;
            }
        });

        it("does not override the resolved arm (host already applied it)", () => {
            const prev = process.env.OPENCODE_DISABLE_PRUNE;
            process.env.OPENCODE_DISABLE_PRUNE = "1";
            try {
                const result = detectConflicts(projectDir, {
                    compactionEnabled: true,
                    resolvedCompaction: { auto: false, prune: true },
                });
                expect(result.conflicts.compactionPrune).toBe(true);
            } finally {
                if (prev === undefined) delete process.env.OPENCODE_DISABLE_PRUNE;
                else process.env.OPENCODE_DISABLE_PRUNE = prev;
            }
        });
    });

    function detectWithFlag(
        name: "OPENCODE_DISABLE_AUTOCOMPACT" | "OPENCODE_DISABLE_PRUNE",
        value: string | undefined,
    ) {
        const prev = process.env[name];
        if (value === undefined) delete process.env[name];
        else process.env[name] = value;
        try {
            return detectConflicts(projectDir, { compactionEnabled: true });
        } finally {
            if (prev === undefined) delete process.env[name];
            else process.env[name] = prev;
        }
    }

    describe("omoConfigCandidatePaths", () => {
        it("returns nothing when no OMO config file exists", () => {
            expect(omoConfigCandidatePaths(projectDir)).toEqual([]);
        });

        it("selects one existing file per location and marks unified entries by location", () => {
            writeFileSync(join(userConfigDir, "oh-my-opencode.jsonc"), "{}");
            writeFileSync(join(userConfigDir, "oh-my-openagent.json"), "{}");
            writeFileSync(join(userConfigDir, "oh-my-openagent.jsonc"), "{}");
            const projectLegacyDir = join(projectDir, ".opencode");
            mkdirSync(projectLegacyDir, { recursive: true });
            writeFileSync(join(projectLegacyDir, "oh-my-opencode.json"), "{}");
            writeFileSync(join(projectDir, "oh-my-opencode.json"), "{}");
            const homeOmoDir = join(homeDir, ".omo");
            mkdirSync(homeOmoDir, { recursive: true });
            writeFileSync(join(homeOmoDir, "omo.json"), "{}");
            writeFileSync(join(homeOmoDir, "omo.jsonc"), "{}");
            const projectOmoDir = join(projectDir, ".omo");
            mkdirSync(projectOmoDir, { recursive: true });
            writeFileSync(join(projectOmoDir, "omo.json"), "{}");

            expect(omoConfigCandidatePaths(projectDir)).toEqual([
                { path: join(userConfigDir, "oh-my-openagent.jsonc"), unified: false },
                { path: join(projectLegacyDir, "oh-my-opencode.json"), unified: false },
                { path: join(homeOmoDir, "omo.jsonc"), unified: true },
                { path: join(projectOmoDir, "omo.json"), unified: true },
            ]);
        });
    });

    describe("resolveCompactionForBoot", () => {
        it("returns the resolved compaction block from the client", async () => {
            const client = {
                config: {
                    get: async () => ({
                        data: { compaction: { auto: false, prune: true } },
                    }),
                },
            };
            const result = await resolveCompactionForBoot(client);
            expect(result).toEqual({ auto: false, prune: true });
        });

        // An absent compaction block is not evidence that the host resolved default values,
        // so every non-boolean shape and every client failure falls back to file-based detection.
        it.each([
            ["the compaction block is absent", async () => ({ data: {} })],
            [
                "compaction values are not explicit booleans",
                async () => ({ data: { compaction: { auto: "true", prune: null } } }),
            ],
            [
                "the response data is missing entirely",
                async () => ({}) as { data?: Record<string, unknown> },
            ],
            [
                "the client throws",
                async () => {
                    throw new Error("boom");
                },
            ],
        ] as Array<
            [string, () => Promise<{ data?: Record<string, unknown> }>]
        >)("returns null when %s (file-based fallback, not host defaults)", async (_title, get) => {
            const result = await resolveCompactionForBoot({ config: { get } });
            expect(result).toBeNull();
        });

        it("returns null when the client times out (boot never hangs)", async () => {
            const client = {
                config: {
                    get: () => new Promise<never>(() => {}), // never resolves
                },
            };
            const result = await resolveCompactionForBoot(client, 20);
            expect(result).toBeNull();
        });
    });
});

describe("pluginEntriesOutside", () => {
    it("collects entries from every loaded layer except the target file", () => {
        const root = mkdtempSync(join(tmpdir(), "eidnara-plugin-layers-"));
        const savedConfig = process.env.OPENCODE_CONFIG;
        const savedContent = process.env.OPENCODE_CONFIG_CONTENT;
        const savedXdg = process.env.XDG_CONFIG_HOME;
        const savedNamed = process.env.OPENCODE_CONFIG_DIR;
        try {
            // The preload's directory is shared with every other test file of the run.
            delete process.env.OPENCODE_CONFIG_DIR;
            process.env.XDG_CONFIG_HOME = join(root, "xdg");
            const user = getOpenCodeConfigPaths({ binary: "opencode" });
            expect(user.configDir).toBe(join(root, "xdg", "opencode"));
            mkdirSync(user.configDir, { recursive: true });
            writeFileSync(user.configJson, `{ "plugin": ["from-sibling"] }`);
            writeFileSync(user.configJsonc, `{ "plugin": ["from-target"] }`);
            const custom = join(root, "custom.json");
            writeFileSync(custom, `{ "plugin": ["from-custom"] }`);
            process.env.OPENCODE_CONFIG = custom;
            process.env.OPENCODE_CONFIG_CONTENT = `{ "plugin": ["from-inline"] }`;
            const project = join(root, "project");
            mkdirSync(join(project, ".opencode"), { recursive: true });
            writeFileSync(
                join(project, ".opencode", "opencode.json"),
                `{ "plugin": ["from-project"] }`,
            );

            const entries = pluginEntriesOutside(project, user.configJsonc);
            expect(entries).toContain("from-sibling");
            expect(entries).toContain("from-custom");
            expect(entries).toContain("from-project");
            expect(entries).toContain("from-inline");
            expect(entries).not.toContain("from-target");
        } finally {
            if (savedConfig === undefined) delete process.env.OPENCODE_CONFIG;
            else process.env.OPENCODE_CONFIG = savedConfig;
            if (savedContent === undefined) delete process.env.OPENCODE_CONFIG_CONTENT;
            else process.env.OPENCODE_CONFIG_CONTENT = savedContent;
            if (savedXdg === undefined) delete process.env.XDG_CONFIG_HOME;
            else process.env.XDG_CONFIG_HOME = savedXdg;
            if (savedNamed === undefined) delete process.env.OPENCODE_CONFIG_DIR;
            else process.env.OPENCODE_CONFIG_DIR = savedNamed;
            rmSync(root, { recursive: true, force: true });
        }
    });
});
