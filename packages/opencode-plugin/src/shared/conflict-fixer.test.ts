/// <reference types="bun-types" />

import { afterEach, beforeEach, describe, expect, it } from "bun:test";
import { execFileSync } from "node:child_process";
import {
    chmodSync,
    existsSync,
    lstatSync,
    mkdirSync,
    mkdtempSync,
    readFileSync,
    rmSync,
    statSync,
    symlinkSync,
    writeFileSync,
} from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { fileURLToPath, pathToFileURL } from "node:url";
import { parse as parseJsonc } from "comment-json";
import { type ConflictResult, detectConflicts } from "./conflict-detector";
import { fixConflicts, placeOfPlugin } from "./conflict-fixer";
import { getOpenCodeConfigPaths } from "./opencode-config-dir";

const noOmoConflicts = {
    omoPreemptiveCompaction: false,
    omoContextWindowMonitor: false,
    omoAnthropicRecovery: false,
};

type ConflictFlags = Omit<ConflictResult["conflicts"], "noFoldAuthority">;

function eidnaraRepair(conflicts: ConflictFlags) {
    return {
        conflicts: { ...conflicts, noFoldAuthority: false },
        compactionPatch: {
            ...(conflicts.compactionAuto ? { auto: false } : {}),
            ...(conflicts.compactionPrune ? { prune: false } : {}),
        },
    };
}

function nativeRepair(conflicts: ConflictFlags) {
    return {
        conflicts: {
            ...conflicts,
            compactionAuto: false,
            compactionPrune: false,
            noFoldAuthority: false,
        },
        compactionPatch: {},
    };
}

describe("fixConflicts", () => {
    let root: string;
    let projectDir: string;
    let userConfigDir: string;
    let homeDir: string;
    let originalEnv: Record<string, string | undefined>;

    beforeEach(() => {
        root = mkdtempSync(join(tmpdir(), "eidnara-conflict-fixer-"));
        projectDir = join(root, "project");
        userConfigDir = join(root, "user-config", "opencode");
        homeDir = join(root, "home");
        mkdirSync(projectDir, { recursive: true });
        mkdirSync(userConfigDir, { recursive: true });
        mkdirSync(homeDir, { recursive: true });
        originalEnv = {
            OPENCODE_CONFIG_DIR: process.env.OPENCODE_CONFIG_DIR,
            XDG_CONFIG_HOME: process.env.XDG_CONFIG_HOME,
            OPENCODE_CONFIG: process.env.OPENCODE_CONFIG,
            OPENCODE_CONFIG_CONTENT: process.env.OPENCODE_CONFIG_CONTENT,
            OPENCODE_DISABLE_PROJECT_CONFIG: process.env.OPENCODE_DISABLE_PROJECT_CONFIG,
            HOME: process.env.HOME,
        };
        delete process.env.OPENCODE_CONFIG_DIR;
        process.env.HOME = homeDir;
        process.env.XDG_CONFIG_HOME = join(root, "user-config");
        // On Windows the variable does not lead to it, and no test may write to the developer's own files.
        expect(getOpenCodeConfigPaths({ binary: "opencode" }).configDir).toBe(userConfigDir);
        delete process.env.OPENCODE_CONFIG;
        delete process.env.OPENCODE_CONFIG_CONTENT;
        delete process.env.OPENCODE_DISABLE_PROJECT_CONFIG;
    });

    afterEach(() => {
        for (const [key, value] of Object.entries(originalEnv)) {
            if (value === undefined) delete process.env[key];
            else process.env[key] = value;
        }
        try {
            rmSync(root, { recursive: true, force: true, maxRetries: 10, retryDelay: 100 });
        } catch {
            /* */
        }
    });

    it("writes_the_false_into_the_projects_file_that_alone_names_the_plugin", () => {
        const plugin = [pathToFileURL(join(import.meta.dir, "..", "..")).href];
        const user = join(userConfigDir, "opencode.json");
        const named = join(root, "named", "opencode.json");
        const [top, folder] = ["", ".opencode"].map((at) => join(projectDir, at, "opencode.json"));
        const files = { user, top, folder, named };
        mkdirSync(join(projectDir, ".opencode"));
        mkdirSync(join(root, "named"));
        symlinkSync(fileURLToPath(plugin[0] ?? ""), join(projectDir, ".opencode", "own"));
        const both = { compactionAuto: true, compactionPrune: true, dcpPlugin: false };
        const run = (given: Partial<Record<keyof typeof files, object>>) => {
            for (const [name, file] of Object.entries(files)) {
                const value = given[name as keyof typeof files];
                if (value === undefined) rmSync(file as string, { force: true });
                else writeFileSync(file as string, JSON.stringify(value));
            }
            process.env.OPENCODE_CONFIG_DIR = join(root, "named");
            const repair = eidnaraRepair({ ...both, ...noOmoConflicts });
            fixConflicts(projectDir, repair, placeOfPlugin(projectDir)?.projectFile);
            const written: Record<string, unknown> = {};
            for (const [name, file] of Object.entries(files))
                if (given[name as keyof typeof files])
                    written[name] = JSON.parse(readFileSync(file as string, "utf8")).compaction;
            return written;
        };
        const on = { auto: true, prune: true };
        const off = { auto: false, prune: false };

        expect(run({ user: { compaction: on }, top: { plugin } })).toEqual({ user: on, top: off });
        expect(run({ user: {}, top: { plugin, compaction: { auto: true } } })).toEqual({
            user: undefined,
            top: { auto: false },
        });
        expect(run({ user: { compaction: on }, top: { plugin }, folder: { plugin } })).toEqual({
            user: on,
            top: undefined,
            folder: off,
        });
        expect(run({ user: { compaction: on }, top: {}, folder: { plugin: ["./own"] } })).toEqual({
            user: on,
            top: undefined,
            folder: off,
        });
        expect(run({ top: { plugin }, folder: { compaction: { auto: true } } })).toEqual({
            top: undefined,
            folder: { auto: false },
        });
        for (const compaction of [on, off])
            expect(run({ top: { plugin }, named: { compaction } })).toEqual({
                top: undefined,
                named: compaction,
            });
        expect(run({ top: { plugin }, named: {} })).toEqual({ top: { auto: false } });
        const theirs = [join(projectDir, "theirs")];
        mkdirSync(theirs[0] as string);
        const ofAll = { compaction: on, plugin: theirs };
        expect(run({ user: ofAll, top: { plugin: [[...plugin, {}]] } })).toEqual({
            user: on,
            top: off,
        });
        const twice = `{ "plugin": ${JSON.stringify(plugin)}, "theme": "a", "theme": "b" }`;
        writeFileSync(join(projectDir, "opencode.json"), twice);
        writeFileSync(user, JSON.stringify({ compaction: on }));
        const place = placeOfPlugin(projectDir)?.projectFile;
        expect(place).toBe(join(projectDir, "opencode.json"));
        const repair = eidnaraRepair({ ...both, ...noOmoConflicts });
        expect(fixConflicts(projectDir, repair, place)).toEqual([]);
        expect(JSON.parse(readFileSync(user, "utf8"))).toEqual({ compaction: on });
        writeFileSync(join(projectDir, "opencode.json"), JSON.stringify({ plugin }));
        writeFileSync(user, JSON.stringify({ compaction: { auto: false } }));
        const turnsOn = { ...repair, compactionPatch: { auto: true } };
        expect(fixConflicts(projectDir, turnsOn, place)).toHaveLength(1);
        expect(JSON.parse(readFileSync(user, "utf8"))).toEqual({ compaction: { auto: true } });
        const everywhere = { compaction: on, plugin };
        expect(run({ user: everywhere, top: { plugin } })).toEqual({ user: on, top: off });
        expect(run({ user: everywhere, top: {} })).toEqual({ user: off, top: undefined });
        process.env.OPENCODE_CONFIG_CONTENT = JSON.stringify({ plugin });
        expect(run({ user: { compaction: on }, top: {} })).toEqual({ user: off, top: undefined });
    });

    it("finds_the_plugin_by_the_package_that_an_entry_leads_to", () => {
        const file = join(projectDir, "opencode.json");
        const lay = (name: string, at: string) => {
            mkdirSync(join(at, "dist"), { recursive: true });
            writeFileSync(join(at, "package.json"), JSON.stringify({ name }));
            writeFileSync(join(at, "dist", "index.js"), "");
        };
        lay("@eidnara/opencode", join(homeDir, "older"));
        lay("another", join(homeDir, "another"));
        const found = (...plugin: unknown[]) => {
            writeFileSync(file, JSON.stringify({ plugin }));
            return placeOfPlugin(projectDir);
        };
        const older = join(homeDir, "older");
        for (const entry of [
            older,
            pathToFileURL(older).href,
            [older, {}],
            join(older, "dist", "index.js"),
            "../home/older",
        ])
            expect(found("theirs", entry)).toEqual({ projectFile: file });
        for (const entry of [
            join(homeDir, "another"),
            "@eidnara/opencode",
            "",
            7,
            join(root, "gone"),
        ])
            expect(found(entry)).toBeUndefined();
        found(older);
        mkdirSync(join(projectDir, "below"));
        expect(placeOfPlugin(join(projectDir, "below"))).toBeUndefined();
        process.env.OPENCODE_CONFIG_CONTENT = JSON.stringify({ plugin: [older] });
        expect(placeOfPlugin(join(projectDir, "below"))).toEqual({ projectFile: undefined });
    });

    it("preserves JSONC comments and tuple plugin entries while removing canonical DCP", () => {
        const configPath = join(projectDir, "opencode.jsonc");
        writeFileSync(
            configPath,
            `{
  // The JSONC rewrite preserves this file-level comment.
  "plugin": [
    ["@plannotator/opencode@latest", { "workflow": "plan-agent" }],
    ["@tarquinen/opencode-dcp@latest", { "enabled": true }],
    "@eidnara/opencode@latest"
  ],
  "compaction": {
    // The JSONC rewrite preserves this compaction comment.
    "auto": true,
    "prune": true
  }
}
`,
        );

        const actions = fixConflicts(
            projectDir,
            eidnaraRepair({
                compactionAuto: true,
                compactionPrune: true,
                dcpPlugin: true,
                ...noOmoConflicts,
            }),
        );

        const updatedText = readFileSync(configPath, "utf-8");
        const updated = parseJsonc(updatedText) as Record<string, unknown>;
        expect(actions).toEqual([
            "Disabled auto-compaction",
            "Disabled prune",
            "Removed opencode-dcp plugin",
        ]);
        expect(updatedText).toContain("The JSONC rewrite preserves this file-level comment");
        expect(updatedText).toContain("The JSONC rewrite preserves this compaction comment");
        expect(updated.compaction).toEqual({ auto: false, prune: false });
        expect(updated.plugin).toEqual([
            ["@plannotator/opencode@latest", { workflow: "plan-agent" }],
            "@eidnara/opencode@latest",
        ]);
    });

    it("skips non-existent target files instead of creating user config", () => {
        const actions = fixConflicts(
            projectDir,
            eidnaraRepair({
                compactionAuto: true,
                compactionPrune: true,
                dcpPlugin: true,
                ...noOmoConflicts,
            }),
        );

        expect(actions).toEqual([]);
        expect(existsSync(join(userConfigDir, "opencode.json"))).toBe(false);
        expect(existsSync(join(userConfigDir, "opencode.jsonc"))).toBe(false);
    });

    it("leaves project files untouched when OPENCODE_DISABLE_PROJECT_CONFIG is set", () => {
        const projectPath = join(projectDir, "opencode.json");
        const original = JSON.stringify({
            plugin: ["@tarquinen/opencode-dcp"],
            compaction: { auto: true },
        });
        writeFileSync(projectPath, original);
        const userPath = join(userConfigDir, "opencode.json");
        writeFileSync(userPath, JSON.stringify({ plugin: ["@tarquinen/opencode-dcp"] }));

        const prev = process.env.OPENCODE_DISABLE_PROJECT_CONFIG;
        process.env.OPENCODE_DISABLE_PROJECT_CONFIG = "1";
        let actions: string[];
        try {
            actions = fixConflicts(
                projectDir,
                eidnaraRepair({
                    compactionAuto: true,
                    compactionPrune: false,
                    dcpPlugin: true,
                    ...noOmoConflicts,
                }),
            );
        } finally {
            if (prev === undefined) delete process.env.OPENCODE_DISABLE_PROJECT_CONFIG;
            else process.env.OPENCODE_DISABLE_PROJECT_CONFIG = prev;
        }

        expect(actions).toEqual(["Disabled auto-compaction", "Removed opencode-dcp plugin"]);
        expect(readFileSync(projectPath, "utf-8")).toBe(original);
        expect(JSON.parse(readFileSync(userPath, "utf-8"))).toEqual({
            plugin: [],
            compaction: { auto: false },
        });
    });

    it("keeps DCP forks and substring-only names because matching is canonical", () => {
        const configPath = join(projectDir, "opencode.json");
        writeFileSync(
            configPath,
            JSON.stringify({
                plugin: [
                    "@some-fork/opencode-dcp-fork",
                    "file:///tmp/opencode-dcp-dev",
                    ["@other/opencode-dcp-slim@latest", { enabled: true }],
                ],
            }),
        );

        const actions = fixConflicts(
            projectDir,
            eidnaraRepair({
                compactionAuto: false,
                compactionPrune: false,
                dcpPlugin: true,
                ...noOmoConflicts,
            }),
        );

        const updated = parseJsonc(readFileSync(configPath, "utf-8")) as Record<string, unknown>;
        expect(actions).toEqual([]);
        expect(updated.plugin).toEqual([
            "@some-fork/opencode-dcp-fork",
            "file:///tmp/opencode-dcp-dev",
            ["@other/opencode-dcp-slim@latest", { enabled: true }],
        ]);
    });

    // oh-my-openagent 4.19.0+ uses the unified OMO config format.

    // The fixer removes DCP from each user-level file that lists it; otherwise
    // detectConflicts keeps the plugin disabled while doctor reports nothing fixed.
    describe("user-level opencode.json and opencode.jsonc both present", () => {
        it("removes DCP from opencode.json when opencode.jsonc also exists", () => {
            const jsoncPath = join(userConfigDir, "opencode.jsonc");
            const jsonPath = join(userConfigDir, "opencode.json");
            writeFileSync(jsoncPath, `{\n  // user theme\n  "theme": "dark"\n}\n`);
            writeFileSync(
                jsonPath,
                JSON.stringify({ plugin: ["@tarquinen/opencode-dcp@latest", "@keep/one"] }),
            );

            const actions = fixConflicts(
                projectDir,
                eidnaraRepair({
                    compactionAuto: false,
                    compactionPrune: false,
                    dcpPlugin: true,
                    ...noOmoConflicts,
                }),
            );

            expect(actions).toEqual(["Removed opencode-dcp plugin"]);
            expect(JSON.parse(readFileSync(jsonPath, "utf-8")).plugin).toEqual(["@keep/one"]);
            expect(readFileSync(jsoncPath, "utf-8")).toBe(
                `{\n  // user theme\n  "theme": "dark"\n}\n`,
            );
            expect(detectConflicts(projectDir).conflicts.dcpPlugin).toBe(false);
        });

        it("removes DCP from both user files when each lists it", () => {
            const jsoncPath = join(userConfigDir, "opencode.jsonc");
            const jsonPath = join(userConfigDir, "opencode.json");
            writeFileSync(jsoncPath, JSON.stringify({ plugin: ["@tarquinen/opencode-dcp"] }));
            writeFileSync(jsonPath, JSON.stringify({ plugin: ["@tarquinen/opencode-dcp"] }));

            fixConflicts(
                projectDir,
                eidnaraRepair({
                    compactionAuto: false,
                    compactionPrune: false,
                    dcpPlugin: true,
                    ...noOmoConflicts,
                }),
            );

            expect(JSON.parse(readFileSync(jsoncPath, "utf-8")).plugin).toEqual([]);
            expect(JSON.parse(readFileSync(jsonPath, "utf-8")).plugin).toEqual([]);
        });
    });

    // The host resolves `compaction` by merging layers with later layers winning, so the
    // repair lands in the layer whose value the host uses. Writing into every existing file
    // would disable native compaction machine-wide for a project-scoped conflict.
    describe("compaction repair targets the layer that produced the conflict", () => {
        const compactionConflict = {
            compactionAuto: true,
            compactionPrune: false,
            dcpPlugin: false,
            ...noOmoConflicts,
        };

        it("leaves the user config untouched when the project layer set auto=true", () => {
            const userPath = join(userConfigDir, "opencode.json");
            const userOriginal = `{\n  "theme": "dark"\n}\n`;
            writeFileSync(userPath, userOriginal);
            const projectPath = join(projectDir, "opencode.json");
            writeFileSync(projectPath, JSON.stringify({ compaction: { auto: true } }));

            const actions = fixConflicts(projectDir, eidnaraRepair(compactionConflict));

            expect(actions).toEqual(["Disabled auto-compaction"]);
            expect(readFileSync(userPath, "utf-8")).toBe(userOriginal);
            expect(JSON.parse(readFileSync(projectPath, "utf-8")).compaction).toEqual({
                auto: false,
            });
        });

        it("edits the user config when it is the layer that set auto=true", () => {
            const userPath = join(userConfigDir, "opencode.json");
            writeFileSync(userPath, JSON.stringify({ compaction: { auto: true } }));
            const projectPath = join(projectDir, "opencode.json");
            const projectOriginal = `{\n  "plugin": ["@eidnara/opencode"]\n}\n`;
            writeFileSync(projectPath, projectOriginal);

            const actions = fixConflicts(projectDir, eidnaraRepair(compactionConflict));

            expect(actions).toEqual(["Disabled auto-compaction"]);
            expect(JSON.parse(readFileSync(userPath, "utf-8")).compaction).toEqual({
                auto: false,
            });
            expect(readFileSync(projectPath, "utf-8")).toBe(projectOriginal);
        });

        it("writes the default-derived auto conflict into the highest-precedence existing layer only", () => {
            const userPath = join(userConfigDir, "opencode.json");
            const userOriginal = `{\n  "theme": "dark"\n}\n`;
            writeFileSync(userPath, userOriginal);
            const projectPath = join(projectDir, "opencode.json");
            writeFileSync(projectPath, JSON.stringify({ plugin: ["@eidnara/opencode"] }));

            const actions = fixConflicts(projectDir, eidnaraRepair(compactionConflict));

            expect(actions).toEqual(["Disabled auto-compaction"]);
            expect(readFileSync(userPath, "utf-8")).toBe(userOriginal);
            expect(JSON.parse(readFileSync(projectPath, "utf-8")).compaction).toEqual({
                auto: false,
            });
        });

        it("does not touch prune when only auto conflicts", () => {
            const projectPath = join(projectDir, "opencode.json");
            writeFileSync(
                projectPath,
                JSON.stringify({ compaction: { auto: true, prune: false } }),
            );

            fixConflicts(projectDir, eidnaraRepair(compactionConflict));

            expect(JSON.parse(readFileSync(projectPath, "utf-8")).compaction).toEqual({
                auto: false,
                prune: false,
            });
        });

        it("reports only the prune action when auto was already off", () => {
            const projectPath = join(projectDir, "opencode.json");
            writeFileSync(
                projectPath,
                JSON.stringify({ compaction: { auto: false, prune: true } }),
            );

            const actions = fixConflicts(
                projectDir,
                eidnaraRepair({
                    ...compactionConflict,
                    compactionAuto: false,
                    compactionPrune: true,
                }),
            );

            expect(actions).toEqual(["Disabled prune"]);
            expect(JSON.parse(readFileSync(projectPath, "utf-8")).compaction).toEqual({
                auto: false,
                prune: false,
            });
        });

        it("replaces a non-object compaction value instead of throwing", () => {
            const projectPath = join(projectDir, "opencode.json");
            writeFileSync(projectPath, JSON.stringify({ compaction: "legacy", theme: "dark" }));

            const actions = fixConflicts(
                projectDir,
                eidnaraRepair({
                    ...compactionConflict,
                    compactionPrune: true,
                }),
            );

            // No layer sets `prune`, and OpenCode's default is off.
            expect(actions).toEqual(["Disabled auto-compaction"]);
            expect(JSON.parse(readFileSync(projectPath, "utf-8"))).toEqual({
                compaction: { auto: false },
                theme: "dark",
            });
        });

        // Rejects a block of both keys in the variable's file, where `prune` would stand over every project's from then on.
        it("writes into a file without a compaction block the key alone that it was chosen for", () => {
            const named = join(root, "named");
            mkdirSync(named);
            process.env.OPENCODE_CONFIG_DIR = named;
            const address = { provider: { local: { options: { baseURL: "http://127.0.0.1:9" } } } };
            writeFileSync(join(named, "opencode.json"), JSON.stringify(address));
            const projectPath = join(projectDir, "opencode.json");
            writeFileSync(projectPath, JSON.stringify({ compaction: { prune: true } }));

            const actions = fixConflicts(
                projectDir,
                eidnaraRepair({ ...compactionConflict, compactionPrune: true }),
            );

            expect(actions).toEqual(["Disabled auto-compaction", "Disabled prune"]);
            expect(JSON.parse(readFileSync(join(named, "opencode.json"), "utf-8"))).toEqual({
                ...address,
                compaction: { auto: false },
            });
            expect(JSON.parse(readFileSync(projectPath, "utf-8"))).toEqual({
                compaction: { prune: false },
            });

            // Another project's own word on `prune` still counts beside the variable's file.
            const other = join(root, "other");
            mkdirSync(other);
            writeFileSync(join(other, "opencode.json"), '{"compaction":{"prune":true}}');
            expect(detectConflicts(other).nativeCompaction).toEqual({ auto: false, prune: true });

            // A file that the editor refuses keeps its key, and no other file gets it or is said to have it.
            const refused = '{"compaction":{"prune":true},"compaction":{"prune":true}}';
            writeFileSync(projectPath, refused);
            writeFileSync(join(named, "opencode.json"), JSON.stringify(address));
            expect(
                fixConflicts(
                    projectDir,
                    eidnaraRepair({ ...compactionConflict, compactionPrune: true }),
                ),
            ).toEqual(["Disabled auto-compaction"]);
            expect(readFileSync(projectPath, "utf-8")).toBe(refused);
            expect(JSON.parse(readFileSync(join(named, "opencode.json"), "utf-8"))).toEqual({
                ...address,
                compaction: { auto: false },
            });
        });

        it("repairs prune in its own winning layer, separately from auto", () => {
            const userPath = join(userConfigDir, "opencode.json");
            writeFileSync(userPath, JSON.stringify({ compaction: { prune: true } }));
            const projectPath = join(projectDir, "opencode.json");
            writeFileSync(projectPath, JSON.stringify({ compaction: { auto: true } }));

            const actions = fixConflicts(
                projectDir,
                eidnaraRepair({
                    ...compactionConflict,
                    compactionPrune: true,
                }),
            );

            expect(actions).toEqual(["Disabled auto-compaction", "Disabled prune"]);
            expect(JSON.parse(readFileSync(userPath, "utf-8")).compaction).toEqual({
                prune: false,
            });
            expect(JSON.parse(readFileSync(projectPath, "utf-8")).compaction).toEqual({
                auto: false,
            });
            expect(detectConflicts(projectDir).disposition).toBe("none");
        });
    });

    describe("unified OMO config paths", () => {
        const omoConflicts = {
            compactionAuto: false,
            compactionPrune: false,
            dcpPlugin: false,
            omoPreemptiveCompaction: true,
            omoContextWindowMonitor: true,
            omoAnthropicRecovery: true,
        };

        it("disables hooks inside [opencode] block in ~/.omo/omo.jsonc, comments survive, detector confirms", () => {
            const omoDir = join(homeDir, ".omo");
            mkdirSync(omoDir, { recursive: true });
            const configPath = join(omoDir, "omo.jsonc");
            writeFileSync(
                configPath,
                `{
  // top-level comment
  "some-omo-setting": true,
  "[opencode]": {
    // opencode block comment
    "other_setting": "value"
  }
}
`,
            );

            const actions = fixConflicts(projectDir, eidnaraRepair(omoConflicts));

            expect(actions).toEqual(["Disabled conflicting oh-my-opencode hooks"]);

            const updatedText = readFileSync(configPath, "utf-8");
            expect(updatedText).toContain("top-level comment");
            expect(updatedText).toContain("opencode block comment");
            expect(updatedText).toContain("some-omo-setting");

            const updated = parseJsonc(updatedText) as Record<string, unknown>;
            const opencodeBlock = updated["[opencode]"] as Record<string, unknown>;
            expect(opencodeBlock.disabled_hooks).toEqual([
                "context-window-monitor",
                "preemptive-compaction",
                "anthropic-context-window-limit-recovery",
            ]);
            expect(opencodeBlock.other_setting).toBe("value");

            // detectConflicts requires a project-level opencode.json containing the OMO plugin.
            writeFileSync(
                join(projectDir, "opencode.json"),
                JSON.stringify({ plugin: ["oh-my-opencode"] }),
            );
            const result = detectConflicts(projectDir);
            expect(result.conflicts.omoPreemptiveCompaction).toBe(false);
            expect(result.conflicts.omoContextWindowMonitor).toBe(false);
            expect(result.conflicts.omoAnthropicRecovery).toBe(false);
        });

        it("creates [opencode] block when missing in unified omo.jsonc", () => {
            const omoDir = join(homeDir, ".omo");
            mkdirSync(omoDir, { recursive: true });
            const configPath = join(omoDir, "omo.jsonc");
            writeFileSync(
                configPath,
                `{
  // top-level setting
  "some-omo-setting": true
}
`,
            );

            const actions = fixConflicts(projectDir, eidnaraRepair(omoConflicts));

            expect(actions).toEqual(["Disabled conflicting oh-my-opencode hooks"]);

            const updatedText = readFileSync(configPath, "utf-8");
            expect(updatedText).toContain("top-level setting");

            const updated = parseJsonc(updatedText) as Record<string, unknown>;
            const opencodeBlock = updated["[opencode]"] as Record<string, unknown>;
            expect(opencodeBlock.disabled_hooks).toEqual([
                "context-window-monitor",
                "preemptive-compaction",
                "anthropic-context-window-limit-recovery",
            ]);
        });

        it.each([
            [
                "project-level .omo/omo.jsonc",
                (project: string, _home: string) => join(project, ".omo"),
                "omo.jsonc",
            ],
            [
                "omo.json (fallback) when omo.jsonc does not exist",
                (_project: string, home: string) => join(home, ".omo"),
                "omo.json",
            ],
        ] as Array<
            [string, (project: string, home: string) => string, string]
        >)("writes to %s", (_title, dirFor, filename) => {
            const omoDir = dirFor(projectDir, homeDir);
            mkdirSync(omoDir, { recursive: true });
            const configPath = join(omoDir, filename);
            writeFileSync(configPath, JSON.stringify({ "[opencode]": {} }));

            const actions = fixConflicts(projectDir, eidnaraRepair(omoConflicts));

            expect(actions).toEqual(["Disabled conflicting oh-my-opencode hooks"]);
            const updated = parseJsonc(readFileSync(configPath, "utf-8")) as Record<
                string,
                unknown
            >;
            const opencodeBlock = updated["[opencode]"] as Record<string, unknown>;
            expect(opencodeBlock.disabled_hooks).toEqual([
                "context-window-monitor",
                "preemptive-compaction",
                "anthropic-context-window-limit-recovery",
            ]);
        });

        it("writes only omo.jsonc when omo.json sits beside it, like OMO reads it", () => {
            const omoDir = join(homeDir, ".omo");
            mkdirSync(omoDir, { recursive: true });
            const jsoncPath = join(omoDir, "omo.jsonc");
            const jsonPath = join(omoDir, "omo.json");
            const jsonOriginal = JSON.stringify({ "[opencode]": {} });
            writeFileSync(jsoncPath, JSON.stringify({ "[opencode]": {} }));
            writeFileSync(jsonPath, jsonOriginal);

            const actions = fixConflicts(projectDir, eidnaraRepair(omoConflicts));

            expect(actions).toEqual(["Disabled conflicting oh-my-opencode hooks"]);
            expect(
                JSON.parse(readFileSync(jsoncPath, "utf-8"))["[opencode]"].disabled_hooks,
            ).toEqual([
                "context-window-monitor",
                "preemptive-compaction",
                "anthropic-context-window-limit-recovery",
            ]);
            expect(readFileSync(jsonPath, "utf-8")).toBe(jsonOriginal);
        });

        it.each([
            ["null", "null"],
            ["boolean", "true"],
            ["string", '"x"'],
            ["array", "[]"],
        ])("replaces a %s `[opencode]` value instead of throwing, and the detector confirms", (_kind, literal) => {
            writeFileSync(
                join(projectDir, "opencode.json"),
                JSON.stringify({ plugin: ["oh-my-opencode"] }),
            );
            const omoDir = join(homeDir, ".omo");
            mkdirSync(omoDir, { recursive: true });
            const configPath = join(omoDir, "omo.jsonc");
            writeFileSync(
                configPath,
                `{\n  // keep\n  "[opencode]": ${literal},\n  "other": 1\n}\n`,
            );

            let actions: string[] = [];
            expect(() => {
                actions = fixConflicts(projectDir, eidnaraRepair(omoConflicts));
            }).not.toThrow();

            expect(actions).toEqual(["Disabled conflicting oh-my-opencode hooks"]);
            const text = readFileSync(configPath, "utf-8");
            expect(text).toContain("// keep");
            const updated = parseJsonc(text) as Record<string, unknown>;
            expect(updated.other).toBe(1);
            expect(updated["[opencode]"]).toEqual({
                disabled_hooks: [
                    "context-window-monitor",
                    "preemptive-compaction",
                    "anthropic-context-window-limit-recovery",
                ],
            });
            const after = detectConflicts(projectDir).conflicts;
            expect(after.omoPreemptiveCompaction).toBe(false);
            expect(after.omoContextWindowMonitor).toBe(false);
            expect(after.omoAnthropicRecovery).toBe(false);
        });

        it("updates both legacy and unified config when both exist", () => {
            // The fixer supports project-level .opencode/oh-my-opencode.json as a legacy configuration format.
            const legacyDir = join(projectDir, ".opencode");
            mkdirSync(legacyDir, { recursive: true });
            const legacyPath = join(legacyDir, "oh-my-opencode.json");
            writeFileSync(legacyPath, JSON.stringify({ disabled_hooks: [] }));

            // Unified: ~/.omo/omo.jsonc
            const omoDir = join(homeDir, ".omo");
            mkdirSync(omoDir, { recursive: true });
            const unifiedPath = join(omoDir, "omo.jsonc");
            writeFileSync(
                unifiedPath,
                JSON.stringify({
                    "[opencode]": {},
                }),
            );

            const actions = fixConflicts(projectDir, eidnaraRepair(omoConflicts));

            expect(actions).toEqual(["Disabled conflicting oh-my-opencode hooks"]);

            // The legacy configuration stores disabled_hooks at the top level.
            const legacy = JSON.parse(readFileSync(legacyPath, "utf-8"));
            expect(legacy.disabled_hooks).toEqual([
                "context-window-monitor",
                "preemptive-compaction",
                "anthropic-context-window-limit-recovery",
            ]);

            // The unified configuration stores disabled_hooks in the [opencode] block.
            const unified = JSON.parse(readFileSync(unifiedPath, "utf-8"));
            expect(unified["[opencode]"].disabled_hooks).toEqual([
                "context-window-monitor",
                "preemptive-compaction",
                "anthropic-context-window-limit-recovery",
            ]);
        });

        it("skips non-existent unified paths (no create)", () => {
            // Without a .omo directory, the fixer finds no targets.
            const actions = fixConflicts(projectDir, eidnaraRepair(omoConflicts));
            expect(actions).toEqual([]);
        });
    });

    describe("native-folds repair writes the patch's target values", () => {
        function detectNative() {
            const prev = process.env.OPENCODE_DISABLE_AUTOCOMPACT;
            delete process.env.OPENCODE_DISABLE_AUTOCOMPACT;
            try {
                return detectConflicts(projectDir, { compactionEnabled: false });
            } finally {
                if (prev !== undefined) process.env.OPENCODE_DISABLE_AUTOCOMPACT = prev;
            }
        }

        it("turns auto back on in the winning layer, leaves prune, and re-detects clean", () => {
            const userPath = join(userConfigDir, "opencode.json");
            writeFileSync(userPath, JSON.stringify({ compaction: { auto: true } }));
            const projectPath = join(projectDir, "opencode.jsonc");
            writeFileSync(
                projectPath,
                `{\n  // keep comment\n  "compaction": { "auto": false, "prune": true }\n}\n`,
            );

            const detected = detectNative();
            expect(detected.disposition).toBe("warn");
            expect(fixConflicts(projectDir, detected)).toEqual(["Enabled auto-compaction"]);

            const text = readFileSync(projectPath, "utf-8");
            expect(text).toContain("keep comment");
            expect(parseJsonc(text)).toMatchObject({ compaction: { auto: true, prune: true } });
            expect(JSON.parse(readFileSync(userPath, "utf-8")).compaction).toEqual({ auto: true });
            expect(detectNative().disposition).toBe("none");
        });

        it("writes through a symlink to the shared file", () => {
            const realPath = join(root, "shared-opencode.json");
            writeFileSync(realPath, JSON.stringify({ compaction: { auto: false } }));
            symlinkSync(realPath, join(projectDir, "opencode.json"));

            expect(fixConflicts(projectDir, detectNative())).toEqual(["Enabled auto-compaction"]);
            expect(JSON.parse(readFileSync(realPath, "utf-8")).compaction).toEqual({ auto: true });
            expect(lstatSync(join(projectDir, "opencode.json")).isSymbolicLink()).toBe(true);
        });

        it("edits no file for an environment-forced auto=false", () => {
            const projectPath = join(projectDir, "opencode.json");
            const original = JSON.stringify({ compaction: { auto: true } });
            writeFileSync(projectPath, original);
            process.env.OPENCODE_DISABLE_AUTOCOMPACT = "1";
            try {
                const detected = detectConflicts(projectDir, { compactionEnabled: false });
                expect(detected.unresolved).toHaveLength(1);
                expect(fixConflicts(projectDir, detected)).toEqual([]);
                expect(readFileSync(projectPath, "utf-8")).toBe(original);
            } finally {
                delete process.env.OPENCODE_DISABLE_AUTOCOMPACT;
            }
        });
    });

    describe("compaction-off mode parity (issue #266)", () => {
        it("does NOT flip compaction.auto to false when compaction-off", () => {
            const configPath = join(projectDir, "opencode.jsonc");
            const original = `{
  // keep comment
  "compaction": {
    "auto": true,
    "prune": true
  }
}
`;
            writeFileSync(configPath, original);

            const actions = fixConflicts(
                projectDir,
                nativeRepair({
                    compactionAuto: true,
                    compactionPrune: true,
                    dcpPlugin: false,
                    ...noOmoConflicts,
                }),
            );

            expect(actions).toEqual([]);
            expect(readFileSync(configPath, "utf-8")).toBe(original);
        });

        it("still removes DCP plugin in compaction-off mode (DCP policy is mode-independent)", () => {
            const configPath = join(projectDir, "opencode.jsonc");
            writeFileSync(
                configPath,
                JSON.stringify({
                    plugin: ["@tarquinen/opencode-dcp@latest"],
                    compaction: { auto: true, prune: true },
                }),
            );

            const actions = fixConflicts(
                projectDir,
                nativeRepair({
                    compactionAuto: true,
                    compactionPrune: true,
                    dcpPlugin: true,
                    ...noOmoConflicts,
                }),
            );

            expect(actions).toEqual(["Removed opencode-dcp plugin"]);
            const updated = parseJsonc(readFileSync(configPath, "utf-8")) as Record<
                string,
                unknown
            >;
            expect(updated.compaction).toEqual({ auto: true, prune: true });
            expect(updated.plugin).toEqual([]);
        });

        it("still disables OMO hooks in compaction-off mode (OMO policy is mode-independent)", () => {
            const configPath = join(projectDir, "opencode.json");
            writeFileSync(configPath, JSON.stringify({ plugin: ["oh-my-opencode"] }));
            const omoDir = join(homeDir, ".omo");
            mkdirSync(omoDir, { recursive: true });
            const omoPath = join(omoDir, "omo.jsonc");
            writeFileSync(omoPath, JSON.stringify({ "[opencode]": {} }));

            const actions = fixConflicts(
                projectDir,
                nativeRepair({
                    compactionAuto: false,
                    compactionPrune: false,
                    dcpPlugin: false,
                    omoPreemptiveCompaction: true,
                    omoContextWindowMonitor: true,
                    omoAnthropicRecovery: true,
                }),
            );

            expect(actions).toEqual(["Disabled conflicting oh-my-opencode hooks"]);
        });
    });

    describe("JSONC byte preservation", () => {
        it("writes through a same-directory temp file and keeps the destination's mode", () => {
            const configPath = join(projectDir, "opencode.json");
            writeFileSync(configPath, JSON.stringify({ compaction: { auto: true } }));
            chmodSync(configPath, 0o600);

            fixConflicts(
                projectDir,
                eidnaraRepair({
                    compactionAuto: true,
                    compactionPrune: false,
                    dcpPlugin: false,
                    ...noOmoConflicts,
                }),
            );

            expect(JSON.parse(readFileSync(configPath, "utf-8")).compaction).toEqual({
                auto: false,
            });
            expect(statSync(configPath).mode & 0o777).toBe(0o600);
            expect(existsSync(`${configPath}.tmp`)).toBe(false);
        });

        it("removes DCP and disables compaction without changing comments or formatting elsewhere", () => {
            const configPath = join(projectDir, "opencode.jsonc");
            const original =
                "// leading file comment\r\n" +
                "{\r\n" +
                '\t"plugin": [\r\n' +
                "\t\t// first plugin comment\r\n" +
                '\t\t"@keep/first",\r\n' +
                "\t\t// removed DCP comment\r\n" +
                '\t\t"@tarquinen/opencode-dcp@latest",\r\n' +
                "\t\t// second plugin comment\r\n" +
                '\t\t"@keep/second",\r\n' +
                "\t], // trailing array comment\r\n" +
                '\t"compaction": {\r\n' +
                "\t\t// nested compaction comment\r\n" +
                '\t\t"auto": true,\r\n' +
                '\t\t"prune": true,\r\n' +
                "\t},\r\n" +
                '\t"theme": "dark",\r\n' +
                "}\r\n";
            const expected =
                "// leading file comment\r\n" +
                "{\r\n" +
                '\t"plugin": [\r\n' +
                "\t\t// first plugin comment\r\n" +
                '\t\t"@keep/first",\r\n' +
                "\t\t// second plugin comment\r\n" +
                '\t\t"@keep/second",\r\n' +
                "\t], // trailing array comment\r\n" +
                '\t"compaction": {\r\n' +
                "\t\t// nested compaction comment\r\n" +
                '\t\t"auto": false,\r\n' +
                '\t\t"prune": false,\r\n' +
                "\t},\r\n" +
                '\t"theme": "dark",\r\n' +
                "}\r\n";
            writeFileSync(configPath, original);

            const actions = fixConflicts(
                projectDir,
                eidnaraRepair({
                    compactionAuto: true,
                    compactionPrune: true,
                    dcpPlugin: true,
                    ...noOmoConflicts,
                }),
            );

            expect(actions).toEqual([
                "Disabled auto-compaction",
                "Disabled prune",
                "Removed opencode-dcp plugin",
            ]);
            expect(readFileSync(configPath, "utf-8")).toBe(expected);
            expect(readFileSync(configPath, "utf-8")).not.toContain("removed DCP comment");
        });

        it("keeps each survivor's own comment when removing a middle plugin entry", () => {
            const configPath = join(projectDir, "opencode.jsonc");
            const original = `{
    "plugin": [
        // first plugin
        "@keep/first",
        // removed plugin
        "@tarquinen/opencode-dcp@latest",
        // second plugin
        "@keep/second",
    ],
    "theme": "dark",
}
`;
            const expected = `{
    "plugin": [
        // first plugin
        "@keep/first",
        // second plugin
        "@keep/second",
    ],
    "theme": "dark",
}
`;
            writeFileSync(configPath, original);

            fixConflicts(
                projectDir,
                eidnaraRepair({
                    compactionAuto: false,
                    compactionPrune: false,
                    dcpPlugin: true,
                    ...noOmoConflicts,
                }),
            );

            expect(readFileSync(configPath, "utf-8")).toBe(expected);
        });

        it("preserves CRLF and the array's trailing comment when DCP is the final entry", () => {
            const configPath = join(projectDir, "opencode.jsonc");
            const original =
                "{\r\n" +
                '\t"plugin": [\r\n' +
                "\t\t// surviving plugin\r\n" +
                '\t\t"@keep/first",\r\n' +
                "\t\t// removed final plugin\r\n" +
                '\t\t"@tarquinen/opencode-dcp@latest",\r\n' +
                "\t], // array trailing comment\r\n" +
                "}\r\n";
            const expected =
                "{\r\n" +
                '\t"plugin": [\r\n' +
                "\t\t// surviving plugin\r\n" +
                '\t\t"@keep/first",\r\n' +
                "\t], // array trailing comment\r\n" +
                "}\r\n";
            writeFileSync(configPath, original);

            fixConflicts(
                projectDir,
                eidnaraRepair({
                    compactionAuto: false,
                    compactionPrune: false,
                    dcpPlugin: true,
                    ...noOmoConflicts,
                }),
            );

            expect(readFileSync(configPath, "utf-8")).toBe(expected);
        });

        it("leaves an already conflict-free config byte-identical", () => {
            const configPath = join(projectDir, "opencode.jsonc");
            const original = '// preserve every byte\r\n{\r\n\t"plugin": ["@keep/one",],\r\n}\r\n';
            writeFileSync(configPath, original);

            const actions = fixConflicts(
                projectDir,
                eidnaraRepair({
                    compactionAuto: false,
                    compactionPrune: false,
                    dcpPlugin: true,
                    ...noOmoConflicts,
                }),
            );

            expect(actions).toEqual([]);
            expect(readFileSync(configPath, "utf-8")).toBe(original);
        });

        it("appends OMO hooks without reformatting the existing JSONC", () => {
            const omoDir = join(homeDir, ".omo");
            mkdirSync(omoDir, { recursive: true });
            const configPath = join(omoDir, "omo.jsonc");
            const original = `{
    // The fixer preserves this leading comment.
    "[opencode]": {
        "disabled_hooks": [
            // The fixer preserves this custom-hook comment.
            "custom-hook",
        ], // preserve this array comment
    },
}
`;
            const expected = `{
    // The fixer preserves this leading comment.
    "[opencode]": {
        "disabled_hooks": [
            // The fixer preserves this custom-hook comment.
            "custom-hook",
            "context-window-monitor",
        ], // preserve this array comment
    },
}
`;
            writeFileSync(configPath, original);

            const actions = fixConflicts(
                projectDir,
                eidnaraRepair({
                    compactionAuto: false,
                    compactionPrune: false,
                    dcpPlugin: false,
                    omoPreemptiveCompaction: false,
                    omoContextWindowMonitor: true,
                    omoAnthropicRecovery: false,
                }),
            );

            expect(actions).toEqual(["Disabled conflicting oh-my-opencode hooks"]);
            expect(readFileSync(configPath, "utf-8")).toBe(expected);
        });

        it("appends to a multiline array whose closing bracket shares the last entry's line", () => {
            const omoDir = join(homeDir, ".omo");
            mkdirSync(omoDir, { recursive: true });
            const configPath = join(omoDir, "omo.jsonc");
            const original = `{
  "[opencode]": {
    "disabled_hooks": [
      "a",
      "b"]
  }
}
`;
            const expected = `{
  "[opencode]": {
    "disabled_hooks": [
      "a",
      "b",
      "context-window-monitor"]
  }
}
`;
            writeFileSync(configPath, original);

            const actions = fixConflicts(
                projectDir,
                eidnaraRepair({
                    compactionAuto: false,
                    compactionPrune: false,
                    dcpPlugin: false,
                    omoPreemptiveCompaction: false,
                    omoContextWindowMonitor: true,
                    omoAnthropicRecovery: false,
                }),
            );

            expect(actions).toEqual(["Disabled conflicting oh-my-opencode hooks"]);
            const text = readFileSync(configPath, "utf-8");
            expect(text).toBe(expected);
            expect(
                (parseJsonc(text) as Record<string, Record<string, unknown>>)["[opencode]"]
                    .disabled_hooks,
            ).toEqual(["a", "b", "context-window-monitor"]);
        });

        it("treats an uneditable higher layer as a repair blocker instead of falling through", () => {
            const userPath = join(userConfigDir, "opencode.json");
            const userOriginal = JSON.stringify({ compaction: { auto: true } });
            writeFileSync(userPath, userOriginal);
            // The project layer wins for `auto` but has duplicate keys, so the editor refuses it.
            const projectPath = join(projectDir, "opencode.json");
            const projectOriginal = `{"compaction":{"auto":false},"compaction":{"auto":true}}`;
            writeFileSync(projectPath, projectOriginal);

            const actions = fixConflicts(
                projectDir,
                eidnaraRepair({
                    compactionAuto: true,
                    compactionPrune: false,
                    dcpPlugin: false,
                    ...noOmoConflicts,
                }),
            );

            expect(actions).toEqual([]);
            expect(readFileSync(userPath, "utf-8")).toBe(userOriginal);
            expect(readFileSync(projectPath, "utf-8")).toBe(projectOriginal);
        });

        it("writes the default-derived auto conflict into the highest editable layer", () => {
            const userPath = join(userConfigDir, "opencode.json");
            writeFileSync(userPath, JSON.stringify({ theme: "dark" }));
            // The project layer is uneditable but sets no compaction key, so a lower write still wins.
            const projectPath = join(projectDir, "opencode.json");
            const projectOriginal = `{"theme":"a","theme":"b"}`;
            writeFileSync(projectPath, projectOriginal);

            const actions = fixConflicts(
                projectDir,
                eidnaraRepair({
                    compactionAuto: true,
                    compactionPrune: false,
                    dcpPlugin: false,
                    ...noOmoConflicts,
                }),
            );

            expect(actions).toEqual(["Disabled auto-compaction"]);
            expect(JSON.parse(readFileSync(userPath, "utf-8")).compaction).toEqual({ auto: false });
            expect(readFileSync(projectPath, "utf-8")).toBe(projectOriginal);
        });

        it("composes edits through symlinked aliases of one file", () => {
            // Both the user and the project layer are links to one real file.
            const realPath = join(root, "shared-opencode.json");
            writeFileSync(
                realPath,
                JSON.stringify({
                    plugin: ["@tarquinen/opencode-dcp", "@keep/one"],
                    compaction: { auto: true },
                }),
            );
            symlinkSync(realPath, join(userConfigDir, "opencode.json"));
            symlinkSync(realPath, join(projectDir, "opencode.json"));

            const actions = fixConflicts(
                projectDir,
                eidnaraRepair({
                    compactionAuto: true,
                    compactionPrune: false,
                    dcpPlugin: true,
                    ...noOmoConflicts,
                }),
            );

            expect(actions).toEqual(["Disabled auto-compaction", "Removed opencode-dcp plugin"]);
            expect(JSON.parse(readFileSync(realPath, "utf-8"))).toEqual({
                plugin: ["@keep/one"],
                compaction: { auto: false },
            });
            expect(lstatSync(join(userConfigDir, "opencode.json")).isSymbolicLink()).toBe(true);
            expect(lstatSync(join(projectDir, "opencode.json")).isSymbolicLink()).toBe(true);
        });

        it("composes edits when an ancestor directory symlink aliases one file", () => {
            // The user config dir is a symlink to the project dir, so the two `opencode.json`
            // layer paths differ in their ancestors but name one physical file.
            const configPath = join(projectDir, "opencode.json");
            writeFileSync(
                configPath,
                JSON.stringify({
                    plugin: ["@tarquinen/opencode-dcp", "@keep/one"],
                    compaction: { auto: true },
                }),
            );
            const aliasDir = join(root, "alias-config");
            symlinkSync(projectDir, aliasDir, "dir");
            const prevConfigDir = process.env.OPENCODE_CONFIG_DIR;
            process.env.OPENCODE_CONFIG_DIR = aliasDir;
            let actions: string[];
            try {
                actions = fixConflicts(
                    projectDir,
                    eidnaraRepair({
                        compactionAuto: true,
                        compactionPrune: false,
                        dcpPlugin: true,
                        ...noOmoConflicts,
                    }),
                );
            } finally {
                if (prevConfigDir === undefined) delete process.env.OPENCODE_CONFIG_DIR;
                else process.env.OPENCODE_CONFIG_DIR = prevConfigDir;
            }

            expect(actions).toEqual(["Disabled auto-compaction", "Removed opencode-dcp plugin"]);
            expect(JSON.parse(readFileSync(configPath, "utf-8"))).toEqual({
                plugin: ["@keep/one"],
                compaction: { auto: false },
            });
        });

        it("keeps a leading UTF-8 BOM through a repair", () => {
            const projectPath = join(projectDir, "opencode.json");
            writeFileSync(projectPath, '\uFEFF{\n  "compaction": { "auto": true }\n}\n');

            const actions = fixConflicts(
                projectDir,
                eidnaraRepair({
                    compactionAuto: true,
                    compactionPrune: false,
                    dcpPlugin: false,
                    ...noOmoConflicts,
                }),
            );

            expect(actions).toEqual(["Disabled auto-compaction"]);
            const bytes = readFileSync(projectPath);
            expect([bytes[0], bytes[1], bytes[2]]).toEqual([0xef, 0xbb, 0xbf]);
            expect(bytes.toString("utf8")).toBe('\uFEFF{\n  "compaction": { "auto": false }\n}\n');
        });

        it("leaves a file with malformed UTF-8 untouched instead of rewriting it with U+FFFD", () => {
            const projectPath = join(projectDir, "opencode.json");
            // A lone 0xFF inside a comment is not valid UTF-8; the JSON itself is fine.
            const original = Buffer.concat([
                Buffer.from("{\n  // bad byte: ", "utf8"),
                Buffer.from([0xff]),
                Buffer.from('\n  "compaction": { "auto": true }\n}\n', "utf8"),
            ]);
            writeFileSync(projectPath, original);

            const actions = fixConflicts(
                projectDir,
                eidnaraRepair({
                    compactionAuto: true,
                    compactionPrune: false,
                    dcpPlugin: false,
                    ...noOmoConflicts,
                }),
            );

            expect(actions).toEqual([]);
            expect(readFileSync(projectPath)).toEqual(original);
        });

        it("refuses a FIFO at a config path instead of blocking on it", () => {
            const fifoPath = join(projectDir, "opencode.json");
            execFileSync("mkfifo", [fifoPath]);
            writeFileSync(
                join(userConfigDir, "opencode.json"),
                JSON.stringify({ compaction: { auto: true } }),
            );

            const actions = fixConflicts(
                projectDir,
                eidnaraRepair({
                    compactionAuto: true,
                    compactionPrune: false,
                    dcpPlugin: false,
                    ...noOmoConflicts,
                }),
            );

            expect(actions).toEqual(["Disabled auto-compaction"]);
            expect(lstatSync(fifoPath).isFIFO()).toBe(true);
        });

        it("skips a file with duplicate object keys instead of editing the shadowed value", () => {
            const configPath = join(projectDir, "opencode.json");
            // JSON parsing keeps the second `compaction`, so the effective value is `auto: true`.
            const original = `{"compaction":{"auto":false},"compaction":{"auto":true}}`;
            writeFileSync(configPath, original);
            expect(
                detectConflicts(projectDir, { compactionEnabled: true }).conflicts.compactionAuto,
            ).toBe(true);

            const actions = fixConflicts(
                projectDir,
                eidnaraRepair({
                    compactionAuto: true,
                    compactionPrune: false,
                    dcpPlugin: false,
                    ...noOmoConflicts,
                }),
            );

            expect(actions).toEqual([]);
            expect(readFileSync(configPath, "utf-8")).toBe(original);
        });
    });
});
