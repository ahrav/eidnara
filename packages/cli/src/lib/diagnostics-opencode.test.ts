import { Database } from "bun:sqlite";
import { afterEach, describe, expect, it, setDefaultTimeout, spyOn } from "bun:test";
import { execFileSync } from "node:child_process";
import {
    mkdirSync,
    mkdtempSync,
    realpathSync,
    rmSync,
    statSync,
    symlinkSync,
    utimesSync,
    writeFileSync,
} from "node:fs";
import os, { tmpdir } from "node:os";
import { join } from "node:path";
import { pathToFileURL } from "node:url";
import {
    collectDiagnostics,
    collectHistorySummarizerDumps,
    pluginRegisteredInLoadedLayers,
    registeredPluginRoot,
    renderDiagnosticsMarkdown,
} from "./diagnostics-opencode";
import { NO_TARGET } from "./paths";

setDefaultTimeout(15_000);

/** The repository's plugin package by its directory URL, the entry setup writes. */
const PLUGIN_ENTRY = pathToFileURL(join(import.meta.dir, "..", "..", "..", "opencode-plugin")).href;

const tempRoots: string[] = [];
const ENV_KEYS = [
    "HOME",
    "XDG_CONFIG_HOME",
    "XDG_DATA_HOME",
    "XDG_CACHE_HOME",
    "OPENCODE_CONFIG_DIR",
    "OPENCODE_DB_PATH",
    "OPENCODE_DISABLE_PROJECT_CONFIG",
    "OPENCODE_CONFIG",
    "OPENCODE_CONFIG_CONTENT",
    "EIDNARA_LOG_PATH",
] as const;
const originalEnv = Object.fromEntries(ENV_KEYS.map((key) => [key, process.env[key]]));

afterEach(() => {
    for (const key of ENV_KEYS) {
        const value = originalEnv[key];
        if (value === undefined) delete process.env[key];
        else process.env[key] = value;
    }
    for (const root of tempRoots.splice(0)) rmSync(root, { recursive: true, force: true });
});

function isolatedRoot(): { root: string; configHome: string; cwd: string } {
    const root = realpathSync(mkdtempSync(join(tmpdir(), "eidnara-opencode-diagnostics-")));
    tempRoots.push(root);
    const configHome = join(root, "config");
    const cwd = join(root, "workspace");
    process.env.HOME = join(root, "home");
    process.env.XDG_CONFIG_HOME = configHome;
    process.env.XDG_DATA_HOME = join(root, "data");
    process.env.XDG_CACHE_HOME = join(root, "cache");
    delete process.env.OPENCODE_CONFIG_DIR;
    delete process.env.OPENCODE_DB_PATH;
    delete process.env.OPENCODE_CONFIG;
    delete process.env.OPENCODE_CONFIG_CONTENT;
    delete process.env.OPENCODE_DISABLE_PROJECT_CONFIG;
    process.env.EIDNARA_LOG_PATH = join(root, "log", "eidnara.log");
    mkdirSync(join(configHome, "opencode"), { recursive: true });
    mkdirSync(join(configHome, "eidnara"), { recursive: true });
    mkdirSync(join(cwd, ".eidnara"), { recursive: true });
    return { root, configHome, cwd };
}

describe("collectDiagnostics plugin registration", () => {
    it("recognizes the tuple form of a plugin entry", async () => {
        const { configHome, cwd } = isolatedRoot();
        writeFileSync(
            join(configHome, "opencode", "opencode.json"),
            JSON.stringify({
                plugin: [[PLUGIN_ENTRY, { history_summarizer: { disable: true } }]],
            }),
        );
        writeFileSync(
            join(configHome, "opencode", "tui.json"),
            JSON.stringify({ plugin: [PLUGIN_ENTRY] }),
        );

        const report = await collectDiagnostics(cwd);

        expect(report.opencodeConfigHasPlugin).toBe(true);
        expect(report.tuiConfigHasPlugin).toBe(true);
    });

    // Rejects a report that calls the entries missing which stand in the person's directory beside the variable's.
    it("counts the entries of both directories where OPENCODE_CONFIG_DIR names a second one", async () => {
        const { root, configHome, cwd } = isolatedRoot();
        const named = join(root, "named");
        mkdirSync(named);
        process.env.OPENCODE_CONFIG_DIR = named;
        const entry = JSON.stringify({ plugin: [PLUGIN_ENTRY] });
        for (const [holder, other] of [
            [join(configHome, "opencode"), named],
            [named, join(configHome, "opencode")],
        ] as const) {
            for (const name of ["opencode.json", "tui.json"]) {
                writeFileSync(join(holder, name), entry);
                writeFileSync(join(other, name), "{}");
            }
            for (const beside of ["{}", undefined]) {
                // OpenCode reads both siblings, so an empty `.jsonc` hides no entry.
                if (beside === undefined) rmSync(join(holder, "tui.jsonc"));
                else writeFileSync(join(holder, "tui.jsonc"), beside);
                const report = await collectDiagnostics(cwd);
                expect(report.opencodeConfigHasPlugin).toBe(true);
                expect(report.tuiConfigHasPlugin).toBe(true);
            }
        }
    });

    it("does not treat a tuple or a local checkout naming another package as our plugin", async () => {
        const { root, configHome, cwd } = isolatedRoot();
        const other = join(root, "checkout", "eidnara-theme");
        mkdirSync(other, { recursive: true });
        writeFileSync(join(other, "package.json"), JSON.stringify({ name: "eidnara-theme" }));
        writeFileSync(join(other, "index.js"), "");
        const vague = join(cwd, "vague");
        mkdirSync(vague);
        const manifest = JSON.stringify({ name: "@eidnara/opencode", main: "gone" });
        writeFileSync(join(vague, "package.json"), manifest);
        writeFileSync(
            join(configHome, "opencode", "opencode.json"),
            JSON.stringify({
                plugin: [["@eidnara/opencode-theme", {}], "other-plugin", `file://${other}`],
            }),
        );

        const report = await collectDiagnostics(cwd);

        expect(report.opencodeConfigHasPlugin).toBe(false);
    });

    it("records a host-config parse failure instead of reporting a silent absence", async () => {
        const { configHome, cwd } = isolatedRoot();
        writeFileSync(join(configHome, "opencode", "opencode.json"), "{ plugin: [ broken");
        writeFileSync(join(configHome, "opencode", "tui.json"), JSON.stringify({ plugin: [] }));

        const report = await collectDiagnostics(cwd);

        expect(report.opencodeConfigHasPlugin).toBe(false);
        expect(report.opencodeConfigParseError).toBeDefined();
        expect(report.tuiConfigParseError).toBeUndefined();
        expect(renderDiagnosticsMarkdown(report)).toMatch(
            /- opencode config parse error: (?!none)/,
        );
    });

    it("treats a local checkout of this package as a registered plugin", async () => {
        const { root, configHome, cwd } = isolatedRoot();
        const checkout = join(root, "checkout", "packages", "opencode-plugin");
        mkdirSync(checkout, { recursive: true });
        writeFileSync(
            join(checkout, "package.json"),
            JSON.stringify({ name: "@eidnara/opencode", version: "0.0.0" }),
        );
        writeFileSync(
            join(configHome, "opencode", "opencode.json"),
            JSON.stringify({ plugin: [`file://${checkout}`] }),
        );

        const report = await collectDiagnostics(cwd);

        expect(report.opencodeConfigHasPlugin).toBe(true);
    });

    it("reports a registration that only a custom or inline layer provides", async () => {
        const { root, cwd } = isolatedRoot();
        const savedConfig = process.env.OPENCODE_CONFIG;
        const savedContent = process.env.OPENCODE_CONFIG_CONTENT;
        try {
            const custom = join(root, "custom.json");
            writeFileSync(custom, JSON.stringify({ plugin: [PLUGIN_ENTRY] }));
            process.env.OPENCODE_CONFIG = custom;
            delete process.env.OPENCODE_CONFIG_CONTENT;

            const report = await collectDiagnostics(cwd);

            expect(report.opencodeConfigHasPlugin).toBe(false);
            expect(report.projectOpencodeConfig.hasPlugin).toBe(false);
            expect(report.pluginRegisteredInLoadedLayers).toBe(true);
            expect(renderDiagnosticsMarkdown(report)).toContain(
                "- Plugin registered in any loaded OpenCode config layer: true",
            );

            delete process.env.OPENCODE_CONFIG;
            process.env.OPENCODE_CONFIG_CONTENT = JSON.stringify({ plugin: [PLUGIN_ENTRY] });
            expect((await collectDiagnostics(cwd)).pluginRegisteredInLoadedLayers).toBe(true);
        } finally {
            if (savedConfig === undefined) delete process.env.OPENCODE_CONFIG;
            else process.env.OPENCODE_CONFIG = savedConfig;
            if (savedContent === undefined) delete process.env.OPENCODE_CONFIG_CONTENT;
            else process.env.OPENCODE_CONFIG_CONTENT = savedContent;
        }
    });

    it("reads a registration from either user-level sibling, since the host merges both", async () => {
        const { configHome, cwd } = isolatedRoot();
        writeFileSync(join(configHome, "opencode", "opencode.jsonc"), '{ "plugin": [] }');
        writeFileSync(
            join(configHome, "opencode", "opencode.json"),
            JSON.stringify({ plugin: [PLUGIN_ENTRY] }),
        );

        const report = await collectDiagnostics(cwd);

        expect(report.configPaths.opencodeConfig).toBe(
            join(configHome, "opencode", "opencode.jsonc"),
        );
        expect(report.opencodeConfigHasPlugin).toBe(true);
    });

    it("reports registration in the project's own opencode config", async () => {
        const { cwd } = isolatedRoot();
        mkdirSync(join(cwd, ".opencode"), { recursive: true });
        writeFileSync(
            join(cwd, ".opencode", "opencode.jsonc"),
            `// project\n{ "plugin": [${JSON.stringify(PLUGIN_ENTRY)}] }`,
        );
        writeFileSync(join(cwd, "opencode.json"), "{ broken");

        const report = await collectDiagnostics(cwd);

        expect(report.opencodeConfigHasPlugin).toBe(false);
        expect(report.projectOpencodeConfig.hasPlugin).toBe(true);
        expect(report.projectOpencodeConfig.paths).toEqual([
            join(cwd, ".opencode", "opencode.jsonc"),
            join(cwd, "opencode.json"),
        ]);
        expect(report.projectOpencodeConfig.parseErrors).toHaveLength(1);

        const markdown = renderDiagnosticsMarkdown(report);
        expect(markdown).toContain("- Plugin registered in project opencode config: true (");
        expect(markdown).toMatch(/- project opencode config parse errors: (?!none)/);
    });

    it("reads a registration from a `.json` sibling of a project `.jsonc`, matching the host", async () => {
        const { cwd } = isolatedRoot();
        writeFileSync(join(cwd, "opencode.jsonc"), '{ "plugin": [] }');
        writeFileSync(join(cwd, "opencode.json"), JSON.stringify({ plugin: [PLUGIN_ENTRY] }));

        const report = await collectDiagnostics(cwd);

        expect(report.projectOpencodeConfig.paths).toEqual([
            join(cwd, "opencode.jsonc"),
            join(cwd, "opencode.json"),
        ]);
        expect(report.projectOpencodeConfig.hasPlugin).toBe(true);
    });

    it("reports no project registration when OpenCode disables project config", async () => {
        const { cwd } = isolatedRoot();
        writeFileSync(join(cwd, "opencode.json"), JSON.stringify({ plugin: [PLUGIN_ENTRY] }));
        process.env.OPENCODE_DISABLE_PROJECT_CONFIG = "true";

        const report = await collectDiagnostics(cwd);

        expect(report.projectOpencodeConfig.paths).toEqual([]);
        expect(report.projectOpencodeConfig.hasPlugin).toBe(false);
    });

    it("counts no package-name entry as a registration in any layer, since OpenCode fetches it from npm", async () => {
        const { configHome, cwd } = isolatedRoot();
        const savedContent = process.env.OPENCODE_CONFIG_CONTENT;
        try {
            const bare = JSON.stringify({
                plugin: ["@eidnara/opencode", "@eidnara/opencode@latest"],
            });
            writeFileSync(join(configHome, "opencode", "opencode.json"), bare);
            writeFileSync(join(configHome, "opencode", "tui.json"), bare);
            writeFileSync(join(cwd, "opencode.json"), bare);
            process.env.OPENCODE_CONFIG_CONTENT = bare;

            const report = await collectDiagnostics(cwd);

            expect(report.opencodeConfigHasPlugin).toBe(false);
            expect(report.tuiConfigHasPlugin).toBe(false);
            expect(report.projectOpencodeConfig.hasPlugin).toBe(false);
            expect(report.pluginRegisteredInLoadedLayers).toBe(false);
        } finally {
            if (savedContent === undefined) delete process.env.OPENCODE_CONFIG_CONTENT;
            else process.env.OPENCODE_CONFIG_CONTENT = savedContent;
        }
    });

    it.if(process.platform !== "win32")(
        "reports a FIFO at a config path as a parse error instead of blocking",
        async () => {
            const { cwd } = isolatedRoot();
            execFileSync("mkfifo", [join(cwd, "opencode.json")]);

            const report = await collectDiagnostics(cwd);

            expect(report.projectOpencodeConfig.paths).toEqual([join(cwd, "opencode.json")]);
            expect(report.projectOpencodeConfig.hasPlugin).toBe(false);
            expect(report.projectOpencodeConfig.parseErrors.join("\n")).toContain(
                "not a regular file",
            );
        },
    );

    it("reports every absent artifact on a bare root: no project opencode config, canonical tier paths, missing log, unavailable session discovery", async () => {
        const { configHome, cwd } = isolatedRoot();

        const report = await collectDiagnostics(cwd);

        expect(report.projectOpencodeConfig).toEqual({
            paths: [],
            hasPlugin: false,
            parseErrors: [],
        });
        expect(renderDiagnosticsMarkdown(report)).toContain(
            "- Plugin registered in project opencode config: false (no project opencode config)",
        );
        expect(report.eidnaraConfig.path).toBe(join(configHome, "eidnara", "eidnara.jsonc"));
        expect(report.eidnaraConfig.exists).toBe(false);
        expect(report.projectConfig.exists).toBe(false);
        expect(report.projectConfig.flags).toEqual({});
        expect(report.logFile.exists).toBe(false);
        expect(report.logFile.sizeKb).toBe(0);
        // Session discovery returns "unavailable" instead of an empty "ok" because
        // append-only log records can outlive the database that attributes them.
        expect(report.recentSessions).toEqual([]);
        expect(report.sessionDiscovery).toBe("unavailable");
    });
});

describe("collectDiagnostics Eidnara config tiers", () => {
    it("reads the user `.json` fallback and the project tier the loader applies", async () => {
        const { configHome, cwd } = isolatedRoot();
        writeFileSync(
            join(configHome, "eidnara", "eidnara.json"),
            JSON.stringify({ history_summarizer: { disable: true } }),
        );
        writeFileSync(
            join(cwd, ".eidnara", "eidnara.jsonc"),
            '// project override\n{ "context_researcher": { "disable": true } }',
        );

        const report = await collectDiagnostics(cwd);

        expect(report.eidnaraConfig.path).toBe(join(configHome, "eidnara", "eidnara.json"));
        expect(report.eidnaraConfig.exists).toBe(true);
        expect(report.eidnaraConfig.flags).toEqual({ history_summarizer: { disable: true } });
        expect(report.projectConfig.path).toBe(join(cwd, ".eidnara", "eidnara.jsonc"));
        expect(report.projectConfig.exists).toBe(true);
        expect(report.projectConfig.flags).toEqual({ context_researcher: { disable: true } });
    });

    it("names a link without a target as the file that counts, also beside a `.json` that reads", async () => {
        const { configHome, cwd } = isolatedRoot();
        const user = join(configHome, "eidnara", "eidnara.jsonc");
        symlinkSync("gone", user);
        writeFileSync(join(configHome, "eidnara", "eidnara.json"), '{ "enabled": true }');

        const report = await collectDiagnostics(cwd);

        expect(report.eidnaraConfig).toEqual({
            path: user,
            exists: true,
            parseError: NO_TARGET,
            refusal: "unreadable",
            shown: { settings: [], unknown: 0 },
            flags: {},
        });
        expect(report.projectConfig.exists).toBe(false);
        expect(report.projectConfig.parseError).toBeUndefined();
    });

    it("captures a project parse error and renders it sanitized", async () => {
        const { cwd } = isolatedRoot();
        writeFileSync(join(cwd, ".eidnara", "eidnara.jsonc"), "{ not valid jsonc");

        const report = await collectDiagnostics(cwd);
        expect(report.projectConfig.parseError).toBeDefined();
        expect(report.eidnaraConfig.parseError).toBeUndefined();

        const markdown = renderDiagnosticsMarkdown({
            ...report,
            eidnaraConfig: {
                ...report.eidnaraConfig,
                path: "/home/alice/.config/eidnara/eidnara.jsonc",
            },
            projectConfig: {
                ...report.projectConfig,
                parseError: `EACCES: permission denied, open '/home/alice/project/.eidnara/eidnara.jsonc' token=abc123`,
            },
        });
        expect(markdown).toContain(
            "- Project config parse error: EACCES: permission denied, open '/home/<USER>/project/.eidnara/eidnara.jsonc' token=<REDACTED:token>",
        );
        expect(markdown).not.toContain("alice");
        expect(markdown).not.toContain("abc123");
        expect(markdown).toContain(
            "- User config: `/home/<USER>/.config/eidnara/eidnara.jsonc` (missing)",
        );
    });

    it("goes by the project's file at the checkout's root from a subdirectory, as the plugin does", async () => {
        const { cwd } = isolatedRoot();
        const atRoot = join(cwd, ".eidnara", "eidnara.jsonc");
        writeFileSync(atRoot, JSON.stringify({ no_such_key: 1 }));
        for (const dir of [".git", "sub"]) mkdirSync(join(cwd, dir));

        const report = await collectDiagnostics(join(cwd, "sub"));

        expect(report.projectConfig).toMatchObject({ path: atRoot, exists: true });
        expect(report.conflicts.foldAuthority.reason).toContain(`"no_such_key" in ${atRoot}.`);

        // The daemon refuses a file of the session's own directory, whatever stands at the root.
        writeFileSync(atRoot, "{}");
        mkdirSync(join(cwd, "sub", ".eidnara"));
        writeFileSync(join(cwd, "sub", ".eidnara", "eidnara.jsonc"), "{");
        const { foldAuthority } = (await collectDiagnostics(join(cwd, "sub"))).conflicts;
        expect(foldAuthority.kind).toBe("unresolved");

        // Under another user's root the plugin keeps the session's own directory, and so does the report.
        const user = spyOn(process, "getuid").mockReturnValue(statSync(cwd).uid + 1);
        try {
            const ofTheSession = await collectDiagnostics(join(cwd, "sub"));
            expect(ofTheSession.projectConfig).toMatchObject({
                path: join(cwd, "sub", ".eidnara", "eidnara.jsonc"),
                exists: true,
            });
        } finally {
            user.mockRestore();
        }
    });

    it("renders an unknown project key with Markdown punctuation as literal text", async () => {
        const { cwd } = isolatedRoot();
        writeFileSync(
            join(cwd, ".eidnara", "eidnara.jsonc"),
            JSON.stringify({ "**future**[x](y)``z": 1 }),
        );

        const markdown = renderDiagnosticsMarkdown(await collectDiagnostics(cwd));

        const line = markdown.split("\n").find((entry) => entry.startsWith("- Fold authority:"));
        expect(line).toStartWith(
            '- Fold authority: ``` unresolved (Unknown Eidnara configuration key "**future**[x](y)``z" in ',
        );
        expect(line).toEndWith(
            "Remove or rename the key, or update Eidnara to a version that recognizes it.) ```",
        );
    });
});

describe("collectHistorySummarizerDumps", () => {
    it("merges sessions that share a project into one bucket and skips projects without dumps", () => {
        const { root } = isolatedRoot();
        const projectA = join(root, "project-a");
        const projectB = join(root, "project-b");
        mkdirSync(join(projectA, ".eidnara", "context", "history_summarizer"), { recursive: true });
        mkdirSync(join(projectB, ".eidnara", "context", "history_summarizer"), { recursive: true });
        writeFileSync(
            join(projectA, ".eidnara", "context", "history_summarizer", "dump-1.xml"),
            "<x/>",
        );
        writeFileSync(
            join(projectA, ".eidnara", "context", "history_summarizer", "dump-2.xml"),
            "<x/>",
        );

        const dumps = collectHistorySummarizerDumps([
            { sessionId: "ses_a1", title: "", directory: projectA, lastActiveAt: "" },
            { sessionId: "ses_a2", title: "", directory: projectA, lastActiveAt: "" },
            { sessionId: "ses_b1", title: "", directory: projectB, lastActiveAt: "" },
        ]);

        expect(dumps.byProject).toHaveLength(1);
        expect(dumps.byProject[0]?.directory).toBe(projectA);
        expect(dumps.byProject[0]?.primarySessionId).toBe("ses_a1");
        expect(dumps.byProject[0]?.sessionIds).toEqual(["ses_a1", "ses_a2"]);
        expect(dumps.byProject[0]?.count).toBe(2);
    });
});

describe("collectDiagnostics recent sessions", () => {
    function seedSessionDb(path: string, directory: string): void {
        mkdirSync(join(path, ".."), { recursive: true });
        const db = new Database(path);
        try {
            db.run(
                "CREATE TABLE session (id TEXT, directory TEXT, title TEXT, time_updated INTEGER, time_archived INTEGER, parent_id TEXT)",
            );
            db.run(
                "INSERT INTO session VALUES ('ses_channel01', ?, 'channel session', 1700000000000, NULL, NULL)",
                [directory],
            );
        } finally {
            db.close();
        }
    }

    it("reads sessions from a channel-specific database when opencode.db is absent", async () => {
        const { root, cwd } = isolatedRoot();
        const dataHome = process.env.XDG_DATA_HOME as string;
        seedSessionDb(join(dataHome, "opencode", "opencode-dev.db"), join(root, "project"));

        const report = await collectDiagnostics(cwd);

        expect(report.recentSessions.map((session) => session.sessionId)).toEqual([
            "ses_channel01",
        ]);
    });

    it("falls back to the next database when the newest candidate is not a session database and reports discovery ok", async () => {
        const { root, cwd } = isolatedRoot();
        const dataHome = process.env.XDG_DATA_HOME as string;
        seedSessionDb(join(dataHome, "opencode", "opencode.db"), join(root, "project"));
        // A newer file that matches `opencode*.db` but holds no session table.
        const stray = join(dataHome, "opencode", "opencode-backup.db");
        writeFileSync(stray, "not a database");
        const later = Date.now() / 1000 + 60;
        utimesSync(stray, later, later);

        const report = await collectDiagnostics(cwd);

        expect(report.sessionDiscovery).toBe("ok");
        expect(report.recentSessions.map((session) => session.sessionId)).toEqual([
            "ses_channel01",
        ]);
    });

    it("ignores a relative XDG_DATA_HOME instead of reading a database under the working directory", async () => {
        const { root, cwd } = isolatedRoot();
        // A checkout could plant `data/opencode/opencode.db` and point a relative XDG root at it.
        seedSessionDb(join(cwd, "data", "opencode", "opencode.db"), join(root, "project"));
        process.env.XDG_DATA_HOME = "data";
        const originalCwd = process.cwd();
        process.chdir(cwd);
        try {
            const report = await collectDiagnostics(cwd);
            expect(report.recentSessions).toEqual([]);
        } finally {
            process.chdir(originalCwd);
        }
    });

    it("honors OPENCODE_DB_PATH", async () => {
        const { root, cwd } = isolatedRoot();
        const explicit = join(root, "custom", "sessions.db");
        seedSessionDb(explicit, join(root, "project"));
        process.env.OPENCODE_DB_PATH = explicit;

        const report = await collectDiagnostics(cwd);

        expect(report.recentSessions).toHaveLength(1);
    });
});

describe("collectDiagnostics conflicts and the Eidnara enabled flag", () => {
    it("reports no conflicts when Eidnara is disabled, even with DCP and native compaction on", async () => {
        const { configHome, cwd } = isolatedRoot();
        writeFileSync(
            join(configHome, "opencode", "opencode.jsonc"),
            JSON.stringify({
                plugin: ["@eidnara/opencode", "@tarquinen/opencode-dcp"],
                compaction: { auto: true },
            }),
        );
        writeFileSync(
            join(configHome, "eidnara", "eidnara.jsonc"),
            JSON.stringify({ enabled: false }),
        );

        const report = await collectDiagnostics(cwd);

        expect(report.conflicts.eidnaraEnabled).toBe(false);
        expect(report.conflicts.compactionEnabled).toBe(false);
        expect(report.conflicts.disposition).toBe("none");
        expect(report.conflicts.reasons).toEqual([]);
    });

    it("still reports the DCP conflict when Eidnara is enabled", async () => {
        const { configHome, cwd } = isolatedRoot();
        writeFileSync(
            join(configHome, "opencode", "opencode.jsonc"),
            JSON.stringify({
                plugin: ["@eidnara/opencode", "@tarquinen/opencode-dcp"],
                compaction: { auto: false, prune: false },
            }),
        );

        const report = await collectDiagnostics(cwd);

        expect(report.conflicts.eidnaraEnabled).toBe(true);
        expect(report.conflicts.disposition).toBe("disable");
        expect(report.conflicts.reasons.some((reason) => /dcp/i.test(reason))).toBe(true);
    });
});

describe("collectDiagnostics session discovery status", () => {
    it("reports session discovery as unavailable when the database cannot be read", async () => {
        const { cwd } = isolatedRoot();
        const dataHome = process.env.XDG_DATA_HOME as string;
        mkdirSync(join(dataHome, "opencode"), { recursive: true });
        writeFileSync(join(dataHome, "opencode", "opencode.db"), "not a sqlite database");

        const report = await collectDiagnostics(cwd);

        expect(report.recentSessions).toEqual([]);
        expect(report.sessionDiscovery).toBe("unavailable");
    });
});

describe("collectDiagnostics log file", () => {
    it("reports the size of an existing log", async () => {
        const { root, cwd } = isolatedRoot();
        mkdirSync(join(root, "log"), { recursive: true });
        writeFileSync(join(root, "log", "eidnara.log"), "x".repeat(2048));

        const report = await collectDiagnostics(cwd);

        expect(report.logFile.path).toBe(join(root, "log", "eidnara.log"));
        expect(report.logFile.exists).toBe(true);
        expect(report.logFile.sizeKb).toBe(2);
    });
});

describe("collectHistorySummarizerDumps entry failures", () => {
    it("keeps the valid dumps when one directory entry cannot be statted", () => {
        const { root } = isolatedRoot();
        const project = join(root, "project-a");
        const history_summarizerDir = join(project, ".eidnara", "context", "history_summarizer");
        mkdirSync(history_summarizerDir, { recursive: true });
        writeFileSync(join(history_summarizerDir, "dump-1.xml"), "<x/>");
        // A dangling symlink is listed by readdir but fails stat, like a file removed mid-walk.
        symlinkSync(join(root, "gone.xml"), join(history_summarizerDir, "dump-2.xml"));

        const dumps = collectHistorySummarizerDumps([
            { sessionId: "ses_a1", title: "", directory: project, lastActiveAt: "" },
        ]);

        expect(dumps.byProject).toHaveLength(1);
        expect(dumps.byProject[0]?.count).toBe(1);
        expect(dumps.byProject[0]?.recent.map((dump) => dump.name)).toEqual(["dump-1.xml"]);
    });
});

describe("collectDiagnostics relative plugin entries", () => {
    it("resolves a relative local checkout against the inspected project, not process.cwd()", async () => {
        const { cwd } = isolatedRoot();
        const checkout = join(cwd, "vendor", "opencode-plugin");
        mkdirSync(checkout, { recursive: true });
        writeFileSync(
            join(checkout, "package.json"),
            JSON.stringify({ name: "@eidnara/opencode" }),
        );
        writeFileSync(
            join(cwd, "opencode.json"),
            JSON.stringify({ plugin: ["./vendor/opencode-plugin"] }),
        );

        const report = await collectDiagnostics(cwd);

        expect(report.projectOpencodeConfig.hasPlugin).toBe(true);
    });

    it("resolves a relative entry beside the file that holds it, in each file", async () => {
        const { configHome, cwd } = isolatedRoot();
        const userDir = join(configHome, "opencode");
        const ofProject = join(cwd, ".opencode");
        mkdirSync(ofProject);
        const files = [
            [userDir, "opencode.json", "server"],
            [userDir, "tui.json", "sidebar"],
            [ofProject, "opencode.json", "project"],
        ] as const;
        for (const [directory, file, name] of files)
            writeFileSync(join(directory, file), JSON.stringify({ plugin: [`./${name}`] }));
        // A package of each name lies where a look in the wrong directory finds it.
        const wrong = {
            server: [cwd, ofProject],
            sidebar: [cwd, ofProject],
            project: [cwd, userDir],
        };
        const lay = (directory: string) => {
            mkdirSync(directory);
            const manifest = JSON.stringify({ name: "@eidnara/opencode", main: "index.js" });
            writeFileSync(join(directory, "package.json"), manifest);
            writeFileSync(join(directory, "index.js"), "");
        };
        for (const [name, directories] of Object.entries(wrong))
            for (const directory of directories) lay(join(directory, name));
        const found = async () => {
            const report = await collectDiagnostics(cwd);
            return [
                report.opencodeConfigHasPlugin,
                report.tuiConfigHasPlugin,
                report.projectOpencodeConfig.hasPlugin,
            ];
        };

        expect(await found()).toEqual([false, false, false]);
        for (const [at, [directory, , name]] of files.entries()) {
            lay(join(directory, name));
            expect(await found()).toEqual([at === 0, at === 1, at === 2]);
            rmSync(join(directory, name), { recursive: true });
        }
        lay(join(userDir, "sidebar"));
        const nested = { tui: { plugin: ["./sidebar"] } };
        for (const file of ["opencode.json", "tui.json"])
            writeFileSync(join(userDir, file), JSON.stringify(nested));
        expect(await found()).toEqual([false, true, false]);
        rmSync(join(userDir, "sidebar"), { recursive: true });
        lay(join(userDir, "install"));
        mkdirSync(join(userDir, "linked"));
        writeFileSync(join(userDir, "linked", "package.json"), '{ "main": "server.js" }');
        for (const name of ["server", "sidebar"]) {
            writeFileSync(join(userDir, "install", `${name}.js`), "");
            symlinkSync(
                join(userDir, "install", `${name}.js`),
                join(userDir, "linked", `${name}.js`),
            );
        }
        for (const [file, name] of [
            ["opencode.json", "server"],
            ["tui.json", "sidebar"],
        ] as const)
            writeFileSync(join(userDir, file), JSON.stringify({ plugin: [`./linked/${name}.js`] }));
        expect(await found()).toEqual([false, true, false]);

        lay(join(ofProject, "project"));
        const own = `./install`;
        for (const [plugin, isTaken] of [
            [[own], true],
            [[own, 7], false],
        ] as const) {
            for (const file of ["opencode.json", "tui.json"])
                writeFileSync(join(userDir, file), JSON.stringify({ plugin }));
            const project = isTaken ? ["./project"] : ["./project", 7];
            writeFileSync(join(ofProject, "opencode.json"), JSON.stringify({ plugin: project }));
            expect(await found()).toEqual([isTaken, isTaken, isTaken]);
            expect(pluginRegisteredInLoadedLayers(cwd)).toBe(isTaken);
        }
        process.env.EIDNARA_TEST_PLUGIN = join(userDir, "install");
        try {
            for (const more of [{}, { theme: "{file:./gone}" }]) {
                const text = JSON.stringify({ plugin: ["{env:EIDNARA_TEST_PLUGIN}"], ...more });
                for (const at of [userDir, ofProject])
                    for (const name of ["opencode.json", "tui.json"])
                        writeFileSync(join(at, name), text);
                const isWhole = !("theme" in more);
                expect(await found()).toEqual([isWhole, true, isWhole]);
                const report = await collectDiagnostics(cwd);
                const why = isWhole ? [] : ["A file that a token names cannot be read."];
                expect(report.projectOpencodeConfig.parseErrors).toEqual(why);
                expect(renderDiagnosticsMarkdown(report)).not.toContain(join(userDir, "install"));
            }
        } finally {
            delete process.env.EIDNARA_TEST_PLUGIN;
        }
    }, 20_000);

    it("counts a relative entry as registered and does not say which copy it loads", () => {
        const { cwd } = isolatedRoot();
        const checkout = join(cwd, "vendor", "opencode-plugin");
        mkdirSync(checkout, { recursive: true });
        writeFileSync(
            join(checkout, "package.json"),
            JSON.stringify({ name: "@eidnara/opencode" }),
        );
        const relative = "./vendor/opencode-plugin";
        process.env.EIDNARA_TEST_PLUGIN = checkout;
        symlinkSync(checkout, join(cwd, ".vendor"));
        writeFileSync(join(checkout, "index.js"), "");
        const unbuilt = join(cwd, "unbuilt");
        mkdirSync(unbuilt);
        writeFileSync(
            join(unbuilt, "package.json"),
            JSON.stringify({ name: "@eidnara/opencode", main: "gone.js" }),
        );
        const other = join(cwd, "other");
        mkdirSync(other);
        writeFileSync(join(other, "index.js"), "");
        writeFileSync(join(other, "package.json"), JSON.stringify({ name: "@eidnara/opencode" }));
        const vague = join(cwd, "vague");
        mkdirSync(vague);
        const manifest = { name: "@eidnara/opencode", main: "gone" };
        writeFileSync(join(vague, "package.json"), JSON.stringify(manifest));
        for (const [plugin, root] of [
            [[checkout], checkout],
            [[relative], undefined],
            [[".vendor"], undefined],
            [[checkout, [relative, {}]], checkout],
            [[[".vendor", {}], checkout], checkout],
            [[checkout, "./other"], undefined],
            [[checkout, other], checkout],
            [[unbuilt, checkout], checkout],
            [[vague, checkout], checkout],
            [[vague], vague],
            [["{env:EIDNARA_TEST_PLUGIN}"], undefined],
            [[[checkout, { toString: 1 }]], checkout],
        ] as const) {
            writeFileSync(join(cwd, "opencode.json"), JSON.stringify({ plugin }));
            expect(registeredPluginRoot(cwd)).toBe(root);
            expect(pluginRegisteredInLoadedLayers(cwd)).toBe(true);
        }
        delete process.env.EIDNARA_TEST_PLUGIN;
        const refused = [{ toString: 1 }, [{ toString: 1 }, {}], checkout];
        writeFileSync(join(cwd, "opencode.json"), JSON.stringify({ plugin: refused }));
        expect(registeredPluginRoot(cwd)).toBeUndefined();
        expect(pluginRegisteredInLoadedLayers(cwd)).toBe(false);
    });
});

describe("renderDiagnosticsMarkdown path sanitization", () => {
    it("redacts secret material embedded in a reported path", async () => {
        const { root, cwd } = isolatedRoot();
        process.env.EIDNARA_LOG_PATH = join(root, "token=abc123", "eidnara.log");

        const report = await collectDiagnostics(cwd);
        const markdown = renderDiagnosticsMarkdown(report);

        expect(markdown).toContain("- Path: ");
        expect(markdown).not.toContain("abc123");
        expect(markdown).toContain("token=<REDACTED:token>");
    });
});

describe("collectDiagnostics without any home directory", () => {
    it("produces a partial report when user-level paths cannot be resolved", async () => {
        const { root, cwd } = isolatedRoot();
        delete process.env.HOME;
        delete process.env.XDG_CONFIG_HOME;
        delete process.env.XDG_DATA_HOME;
        const spy = spyOn(os, "homedir").mockImplementation(() => {
            throw Object.assign(new Error("uv_os_homedir returned ENOENT"), {
                code: "ERR_SYSTEM_ERROR",
            });
        });
        try {
            const report = await collectDiagnostics(cwd);
            expect(report.configPathsError).toContain("uv_os_homedir");
            expect(report.configPaths.opencodeConfigFormat).toBe("none");
            expect(report.eidnaraConfig.exists).toBe(false);
            expect(report.projectConfig.path).toBe(join(cwd, ".eidnara", "eidnara.jsonc"));
            expect(report.projectDirectory).toBe(cwd);
            expect(report.pluginRegisteredInLoadedLayers).toBe(false);
            expect(renderDiagnosticsMarkdown(report)).toContain("- User-level paths unavailable: ");
            expect(root).toBeTruthy();
        } finally {
            spy.mockRestore();
        }
    });
});
