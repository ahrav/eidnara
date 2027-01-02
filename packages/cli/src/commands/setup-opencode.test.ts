import { afterEach, beforeEach, describe, expect, it, spyOn } from "bun:test";
import {
    existsSync,
    mkdirSync,
    mkdtempSync,
    readdirSync,
    readFileSync,
    realpathSync,
    rmSync,
    symlinkSync,
    writeFileSync,
} from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { pathToFileURL } from "node:url";
import {
    type ConflictResult,
    DCP_CONFLICT_REASON,
    detectConflicts,
} from "@eidnara/opencode/shared/conflict-detector";
import { getOpenCodeConfigPaths } from "@eidnara/opencode/shared/opencode-config-dir";
import { parse as parseJsonc } from "comment-json";
import { assertJsoncConfigsParseable } from "../lib/jsonc-config";
import { log } from "../lib/prompts";
import {
    addPluginToOpenCodeConfig,
    addPluginToTuiConfig,
    assertPluginListShape,
    EIDNARA_FOLDS_COMPACTION,
    findDcpPluginIndexes,
    hasAnthropicModel,
    hasExistingOpenCodeSetup,
    preflightConfigPaths,
    proposeEidnaraConfig,
    reportRemainingConflicts,
    withClaudeMaxCacheTtl,
    withoutDcpConflict,
} from "./setup-opencode";

/** The repository's plugin package, which a checkout's CLI registers by its directory URL. */
const CHECKOUT_PLUGIN_ENTRY = pathToFileURL(
    realpathSync(join(import.meta.dir, "..", "..", "..", "opencode-plugin")),
).href;

const tempDirs: string[] = [];

function writeProposal(path: string, options: Parameters<typeof proposeEidnaraConfig>[1]): void {
    writeFileSync(path, proposeEidnaraConfig(path, options));
}

function tempDir(): string {
    const path = mkdtempSync(join(tmpdir(), "eidnara-opencode-setup-"));
    tempDirs.push(path);
    return path;
}

afterEach(() => {
    for (const path of tempDirs.splice(0)) rmSync(path, { recursive: true, force: true });
});

describe("setup-opencode config safety", () => {
    it("leaves malformed existing config unchanged", () => {
        const path = join(tempDir(), "eidnara.jsonc");
        const malformed = `{\n  "history_summarizer": {\n`;
        writeFileSync(path, malformed);

        expect(() =>
            writeProposal(path, {
                summarizer: { kind: "model", model: "anthropic/claude-sonnet-4-6" },
                context_researcherEnabled: false,
                context_researcherModel: null,
                claudeMax: false,
            }),
        ).toThrow(`Refusing to overwrite unparseable config ${path}`);
        expect(readFileSync(path, "utf-8")).toBe(malformed);
    });

    it("writes the schema URL, history_summarizer model, and context_researcher block into a new config", () => {
        const path = join(tempDir(), "eidnara.jsonc");

        writeProposal(path, {
            summarizer: { kind: "model", model: "anthropic/claude-haiku-4-5" },
            context_researcherEnabled: true,
            context_researcherModel: "openai/gpt-5-mini",
            claudeMax: false,
        });

        const written = parseJsonc(readFileSync(path, "utf-8")) as Record<string, unknown>;
        expect(written.$schema).toBe(
            "https://raw.githubusercontent.com/ahrav/eidnara/main/assets/eidnara.schema.json",
        );
        expect(written.history_summarizer).toEqual({ model: "anthropic/claude-haiku-4-5" });
        expect(written.context_researcher).toEqual({ model: "openai/gpt-5-mini" });

        writeProposal(path, {
            summarizer: { kind: "model", model: "anthropic/claude-haiku-4-5" },
            context_researcherEnabled: true,
            context_researcherModel: "openai/gpt-5-nano",
            claudeMax: false,
        });

        const rewritten = parseJsonc(readFileSync(path, "utf-8")) as Record<string, unknown>;
        expect(rewritten.$schema).toBe(written.$schema);
        expect(rewritten.context_researcher).toEqual({ model: "openai/gpt-5-nano" });
    });

    it("lifts a scalar cache_ttl into the record default when Claude Max is selected", () => {
        const path = join(tempDir(), "eidnara.jsonc");
        writeFileSync(path, `{"cache_ttl":"10m","history_summarizer":{"model":"openai/gpt-5"}}`);

        writeProposal(path, {
            summarizer: { kind: "model", model: "anthropic/claude-haiku-4-5" },
            context_researcherEnabled: false,
            context_researcherModel: null,
            claudeMax: true,
        });

        const written = parseJsonc(readFileSync(path, "utf-8")) as Record<string, unknown>;
        expect(written.cache_ttl).toEqual({
            default: "10m",
            "anthropic/claude-sonnet-4-6": "59m",
            "anthropic/claude-opus-4-6": "59m",
            "anthropic/claude-haiku-4-5": "59m",
        });
    });

    it("keeps comments inside existing agent blocks", () => {
        const path = join(tempDir(), "eidnara.jsonc");
        writeFileSync(
            path,
            `{\n  // top keep\n  "history_summarizer": {\n    // inner keep\n    "model": "old"\n  },\n  "context_researcher": {\n    // context_researcher keep\n    "disable": true\n  }\n}\n`,
        );

        writeProposal(path, {
            summarizer: { kind: "model", model: "anthropic/claude-haiku-4-5" },
            context_researcherEnabled: false,
            context_researcherModel: null,
            claudeMax: false,
        });

        const text = readFileSync(path, "utf-8");
        expect(text).toContain("top keep");
        expect(text).toContain("inner keep");
        expect(text).toContain("context_researcher keep");
        const written = parseJsonc(text) as Record<string, unknown>;
        expect(written.history_summarizer).toEqual({ model: "anthropic/claude-haiku-4-5" });
    });

    it("clears a history_summarizer opt-out when a history_summarizer model is chosen", () => {
        const path = join(tempDir(), "eidnara.jsonc");
        writeFileSync(
            path,
            `{"history_summarizer":{"disable":true,"enabled":false,"model":"old"},"context_researcher":{"disable":true}}`,
        );

        writeProposal(path, {
            summarizer: { kind: "model", model: "anthropic/claude-haiku-4-5" },
            context_researcherEnabled: false,
            context_researcherModel: null,
            claudeMax: false,
        });

        const written = parseJsonc(readFileSync(path, "utf-8")) as Record<string, unknown>;
        expect(written.history_summarizer).toEqual({ model: "anthropic/claude-haiku-4-5" });
        expect(written.context_researcher).toEqual({ disable: true });
    });

    it("drops schema-invalid agent fields so the runtime keeps the block", () => {
        const path = join(tempDir(), "eidnara.jsonc");
        writeFileSync(
            path,
            `{"history_summarizer":{"temperature":"hot","top_p":0.5},"context_researcher":{"color":"red","prompt":"keep"}}`,
        );

        writeProposal(path, {
            summarizer: { kind: "model", model: "anthropic/claude-haiku-4-5" },
            context_researcherEnabled: true,
            context_researcherModel: "openai/gpt-5-mini",
            claudeMax: false,
        });

        const written = parseJsonc(readFileSync(path, "utf-8")) as Record<string, unknown>;
        expect(written.history_summarizer).toEqual({
            model: "anthropic/claude-haiku-4-5",
            top_p: 0.5,
        });
        expect(written.context_researcher).toEqual({ model: "openai/gpt-5-mini", prompt: "keep" });
    });

    it("replaces schema-invalid agent blocks instead of throwing on them", () => {
        const path = join(tempDir(), "eidnara.jsonc");
        writeFileSync(path, `{"history_summarizer":"old-model","context_researcher":["stale"]}`);

        writeProposal(path, {
            summarizer: { kind: "model", model: "anthropic/claude-haiku-4-5" },
            context_researcherEnabled: true,
            context_researcherModel: "openai/gpt-5-mini",
            claudeMax: false,
        });

        const written = parseJsonc(readFileSync(path, "utf-8")) as Record<string, unknown>;
        expect(written.history_summarizer).toEqual({ model: "anthropic/claude-haiku-4-5" });
        expect(written.context_researcher).toEqual({ model: "openai/gpt-5-mini" });
    });

    it("normalizes every cache_ttl shape before adding the Claude Max overrides", () => {
        const overrides = {
            "anthropic/claude-sonnet-4-6": "59m",
            "anthropic/claude-opus-4-6": "59m",
        };
        expect(withClaudeMaxCacheTtl(undefined)).toEqual({ default: "5m", ...overrides });
        expect(withClaudeMaxCacheTtl("never")).toEqual({ default: "never", ...overrides });
        expect(withClaudeMaxCacheTtl({ "openai/gpt-5": "1h" })).toEqual({
            default: "5m",
            "openai/gpt-5": "1h",
            ...overrides,
        });
        expect(withClaudeMaxCacheTtl(["5m"])).toEqual({ default: "5m", ...overrides });
        // Non-string members would fail the schema for the whole record; they are dropped.
        expect(withClaudeMaxCacheTtl({ default: 10, "openai/gpt-5": 30, "x/y": "1h" })).toEqual({
            default: "5m",
            "x/y": "1h",
            ...overrides,
        });
    });

    it("keeps comments inside an existing cache_ttl record", () => {
        const path = join(tempDir(), "eidnara.jsonc");
        writeFileSync(
            path,
            `{\n  "cache_ttl": {\n    // ttl keep\n    "default": "10m",\n    "openai/gpt-5": 30\n  }\n}\n`,
        );

        writeProposal(path, {
            summarizer: { kind: "keep" },
            context_researcherEnabled: false,
            context_researcherModel: null,
            claudeMax: true,
        });

        const text = readFileSync(path, "utf-8");
        expect(text).toContain("ttl keep");
        const written = parseJsonc(text) as Record<string, unknown>;
        expect(written.cache_ttl).toEqual({
            default: "10m",
            "anthropic/claude-sonnet-4-6": "59m",
            "anthropic/claude-opus-4-6": "59m",
        });
    });

    it("extends the Claude Max overrides to the selected Anthropic models only", () => {
        expect(
            withClaudeMaxCacheTtl(undefined, ["anthropic/claude-haiku-4-5", "openai/gpt-5", null]),
        ).toEqual({
            default: "5m",
            "anthropic/claude-sonnet-4-6": "59m",
            "anthropic/claude-opus-4-6": "59m",
            "anthropic/claude-haiku-4-5": "59m",
        });
    });

    it("offers the Claude Max prompt for a manually entered Anthropic model", () => {
        expect(hasAnthropicModel([])).toBe(false);
        expect(hasAnthropicModel(["openai/gpt-5", null])).toBe(false);
        expect(hasAnthropicModel(["anthropic/claude-haiku-4-5"])).toBe(true);
        expect(hasAnthropicModel(["openai/gpt-5", "anthropic/claude-haiku-4-5", null])).toBe(true);
    });

    it("appends the installed plugin's directory URL once and leaves a second run unchanged", () => {
        const path = join(tempDir(), "opencode.jsonc");
        writeFileSync(path, `{"plugin":["other"]}`);

        addPluginToOpenCodeConfig(path, "jsonc");
        const afterFirst = readFileSync(path, "utf-8");
        expect(parseJsonc(afterFirst)).toMatchObject({
            plugin: ["other", CHECKOUT_PLUGIN_ENTRY],
        });

        addPluginToOpenCodeConfig(path, "jsonc");
        expect(readFileSync(path, "utf-8")).toBe(afterFirst);
    });

    it("replaces a package-name entry, which OpenCode would fetch from npm, in both configs", () => {
        const root = tempDir();
        const opencodePath = join(root, "opencode.jsonc");
        const tuiPath = join(root, "tui.jsonc");
        writeFileSync(
            opencodePath,
            `{\n  // keep\n  "plugin": ["other", "@eidnara/opencode", "@eidnara/opencode@latest"]\n}\n`,
        );
        writeFileSync(tuiPath, `{"plugin":["@eidnara/opencode"]}`);

        addPluginToOpenCodeConfig(opencodePath, "jsonc");
        addPluginToTuiConfig(tuiPath, "jsonc");

        const opencode = readFileSync(opencodePath, "utf-8");
        expect(opencode).toContain("// keep");
        expect((parseJsonc(opencode) as { plugin: string[] }).plugin).toEqual([
            "other",
            CHECKOUT_PLUGIN_ENTRY,
        ]);
        expect((parseJsonc(readFileSync(tuiPath, "utf-8")) as { plugin: string[] }).plugin).toEqual(
            [CHECKOUT_PLUGIN_ENTRY],
        );
    });

    it("does not add the global entry when a project config already registers Eidnara", () => {
        const root = tempDir();
        const path = join(root, "opencode.jsonc");
        writeFileSync(path, `{"plugin":["other"]}`);
        addPluginToOpenCodeConfig(path, "jsonc", false, EIDNARA_FOLDS_COMPACTION, true);
        expect(parseJsonc(readFileSync(path, "utf-8"))).toMatchObject({
            plugin: ["other"],
            compaction: { auto: false, prune: false },
        });

        const fresh = join(root, "fresh", "opencode.jsonc");
        addPluginToOpenCodeConfig(fresh, "none", false, EIDNARA_FOLDS_COMPACTION, true);
        expect(parseJsonc(readFileSync(fresh, "utf-8"))).toEqual({
            compaction: { auto: false, prune: false },
        });
    });

    it("warns_of_a_path_that_is_not_Eidnaras_and_of_none_that_is", () => {
        const root = tempDir();
        const lay = (directory: string, manifest: object) => {
            mkdirSync(join(root, directory));
            writeFileSync(join(root, directory, "package.json"), JSON.stringify(manifest));
        };
        lay("context", { name: "@eidnara/opencode" });
        lay("other-context", { name: "another-plugin" });
        lay("context-links", { name: "a-server", main: "server.js" });
        writeFileSync(join(root, "context", "sidebar.js"), "");
        symlinkSync(join(root, "context", "sidebar.js"), join(root, "context-links", "sidebar.js"));
        const warnings: string[] = [];
        const warnSpy = spyOn(log, "warn").mockImplementation((line) => void warnings.push(line));
        try {
            for (const [file, add, rows] of [
                [
                    "opencode.json",
                    addPluginToOpenCodeConfig,
                    [
                        ["./context", 0],
                        ["./other-context", 1],
                        ["./context-links/sidebar.js", 1],
                    ],
                ],
                [
                    "tui.json",
                    addPluginToTuiConfig,
                    [
                        ["./context", 0],
                        ["./other-context", 1],
                        ["./context-links/sidebar.js", 0],
                    ],
                ],
            ] as const)
                for (const [entry, count] of rows) {
                    const plugin = [
                        [entry, { toString: "context" }],
                        ["plugin", { toString: "context" }],
                    ];
                    writeFileSync(join(root, file), JSON.stringify({ plugin }));
                    warnings.length = 0;
                    add(join(root, file), "json");
                    expect({ file, entry, count: warnings.length }).toEqual({ file, entry, count });
                }
        } finally {
            warnSpy.mockRestore();
        }
    });

    it("re-detects targets created after discovery and merges them", () => {
        const root = tempDir();
        const opencodePath = join(root, "opencode.jsonc");
        const tuiPath = join(root, "tui.jsonc");
        writeFileSync(opencodePath, `{"theme":"dark","plugin":["other"]}`);
        writeFileSync(tuiPath, `{"layout":"wide","plugin":["other-tui"]}`);

        // "none" is the stale pre-prompt detection result.
        addPluginToOpenCodeConfig(opencodePath, "none");
        addPluginToTuiConfig(tuiPath, "none");

        expect(parseJsonc(readFileSync(opencodePath, "utf-8"))).toMatchObject({
            theme: "dark",
            plugin: ["other", CHECKOUT_PLUGIN_ENTRY],
        });
        expect(parseJsonc(readFileSync(tuiPath, "utf-8"))).toMatchObject({
            layout: "wide",
            plugin: ["other-tui", CHECKOUT_PLUGIN_ENTRY],
        });
    });

    it("creates a missing config and merges a valid config", () => {
        const root = tempDir();
        const missingPath = join(root, "opencode.json");
        addPluginToOpenCodeConfig(missingPath, "none");
        expect(parseJsonc(readFileSync(missingPath, "utf-8"))).toMatchObject({
            compaction: { auto: false, prune: false },
        });

        const validPath = join(root, "existing.jsonc");
        writeFileSync(
            validPath,
            `{"theme":"dark","plugin":["other","@tarquinen/opencode-dcp@latest"]}`,
        );
        addPluginToOpenCodeConfig(validPath, "jsonc", true);
        const merged = parseJsonc(readFileSync(validPath, "utf-8")) as {
            theme?: string;
            plugin?: string[];
            compaction?: { auto?: boolean; prune?: boolean };
        };
        expect(merged).toMatchObject({
            theme: "dark",
            compaction: { auto: false, prune: false },
        });
        expect(merged.plugin).toContain("other");
        expect(merged.plugin).not.toContain("@tarquinen/opencode-dcp@latest");
    });

    const writers = {
        "opencode.jsonc": (path: string, entry: () => string) =>
            addPluginToOpenCodeConfig(path, "jsonc", false, EIDNARA_FOLDS_COMPACTION, false, entry),
        "tui.jsonc": (path: string, entry: () => string) =>
            addPluginToTuiConfig(path, "jsonc", entry),
    };
    const theirs = `{ "plugin": ["theirs"] } // saved meanwhile\n`;
    for (const [name, write] of Object.entries(writers)) {
        it.each([
            ["over the text", `{ "plugin": ["other"] }\n`, theirs],
            ["where there was no file", null, theirs],
            ["that takes the file away", `{ "plugin": ["other"] }\n`, null],
            [
                "of a comment alone",
                `{ "plugin": ["other"] }\n`,
                `{ "plugin": ["other"] } // mine\n`,
            ],
            [
                "that is not UTF-8, over a text that a lenient reader takes it for",
                `{ "plugin": ["\uFFFD"] }\n`,
                Buffer.from(`{ "plugin": ["\xFF"] }\n`, "latin1"),
            ],
            ["that is not UTF-8, where there was no file", null, Buffer.from([0x7b, 0xff, 0x7d])],
        ])(`a_save_between_a_writers_read_and_its_write_stays: ${name}, a save %s`, (_what, before, saved) => {
            const root = tempDir();
            const path = join(root, name);
            if (before !== null) writeFileSync(path, before);

            // The writer asks for the entry behind its read and ahead of its write.
            const run = () =>
                write(path, () => {
                    if (saved === null) rmSync(path);
                    else writeFileSync(path, saved);
                    return CHECKOUT_PLUGIN_ENTRY;
                });

            let refusal = "";
            try {
                run();
            } catch (error) {
                refusal = (error as Error).message;
            }
            expect({
                bytes: existsSync(path) ? readFileSync(path) : null,
                files: readdirSync(root),
                refusal,
            }).toEqual({
                bytes: saved === null ? null : Buffer.from(saved),
                files: saved === null ? [] : [name],
                refusal: `${path} changed while setup was running, so setup wrote nothing there and that edit is kept. Run \`eidnara setup\` again.`,
            });
        });
    }
});

describe("hasExistingOpenCodeSetup", () => {
    const none = { opencodeConfigFormat: "none" as const, tuiConfigFormat: "none" as const };

    it("counts a custom or inline config layer as an existing setup", () => {
        const root = tempDir();
        const savedConfig = process.env.OPENCODE_CONFIG;
        const savedContent = process.env.OPENCODE_CONFIG_CONTENT;
        const savedXdg = process.env.XDG_CONFIG_HOME;
        try {
            process.env.XDG_CONFIG_HOME = join(root, "xdg");
            delete process.env.OPENCODE_CONFIG;
            delete process.env.OPENCODE_CONFIG_CONTENT;
            expect(hasExistingOpenCodeSetup(none, root)).toBe(false);

            const custom = join(root, "custom.json");
            writeFileSync(custom, `{ "plugin": ["opencode-dcp"] }`);
            process.env.OPENCODE_CONFIG = custom;
            expect(hasExistingOpenCodeSetup(none, root)).toBe(true);

            delete process.env.OPENCODE_CONFIG;
            process.env.OPENCODE_CONFIG_CONTENT = `{ "plugin": ["opencode-dcp"] }`;
            expect(hasExistingOpenCodeSetup(none, root)).toBe(true);
        } finally {
            if (savedConfig === undefined) delete process.env.OPENCODE_CONFIG;
            else process.env.OPENCODE_CONFIG = savedConfig;
            if (savedContent === undefined) delete process.env.OPENCODE_CONFIG_CONTENT;
            else process.env.OPENCODE_CONFIG_CONTENT = savedContent;
            if (savedXdg === undefined) delete process.env.XDG_CONFIG_HOME;
            else process.env.XDG_CONFIG_HOME = savedXdg;
        }
    });
});

describe("reportRemainingConflicts", () => {
    const isolatedKeys = [
        "OPENCODE_CONFIG_DIR",
        "XDG_CONFIG_HOME",
        "HOME",
        "OPENCODE_CONFIG",
        "OPENCODE_CONFIG_CONTENT",
        "OPENCODE_DISABLE_AUTOCOMPACT",
        "OPENCODE_DISABLE_PRUNE",
    ] as const;
    const savedEnv = new Map<string, string | undefined>();
    beforeEach(() => {
        for (const key of isolatedKeys) savedEnv.set(key, process.env[key]);
        process.env.OPENCODE_CONFIG_DIR = join(tempDir(), "opencode");
        process.env.XDG_CONFIG_HOME = tempDir();
        process.env.HOME = tempDir();
        delete process.env.OPENCODE_CONFIG;
        delete process.env.OPENCODE_CONFIG_CONTENT;
        delete process.env.OPENCODE_DISABLE_AUTOCOMPACT;
        delete process.env.OPENCODE_DISABLE_PRUNE;
    });
    afterEach(() => {
        for (const key of isolatedKeys) {
            const value = savedEnv.get(key);
            if (value === undefined) delete process.env[key];
            else process.env[key] = value;
        }
    });

    it("reports OMO hooks that a refused repair left enabled, and stays quiet once they are off", () => {
        const root = tempDir();
        mkdirSync(join(root, ".opencode"), { recursive: true });
        // Native compaction is already off, so the only conflict left is the OMO hook set.
        writeFileSync(
            join(root, ".opencode", "opencode.json"),
            JSON.stringify({
                plugin: ["oh-my-opencode"],
                compaction: { auto: false, prune: false },
            }),
        );
        const omo = join(root, ".opencode", "oh-my-opencode.json");
        writeFileSync(omo, JSON.stringify({ disabled_hooks: [] }));
        const messages: string[] = [];
        const output = {
            warn: (message: string) => messages.push(`warn:${message}`),
            message: (message: string) => messages.push(`message:${message}`),
        };

        expect(
            reportRemainingConflicts(detectConflicts(root, { compactionEnabled: true }), output),
        ).toBe(true);
        expect(messages.join("\n")).toContain("warn:Conflicts remain after the automatic fixes");
        expect(messages.join("\n")).toContain("oh-my-opencode");

        writeFileSync(
            omo,
            JSON.stringify({
                disabled_hooks: [
                    "context-window-monitor",
                    "preemptive-compaction",
                    "anthropic-context-window-limit-recovery",
                ],
            }),
        );
        messages.length = 0;
        expect(
            reportRemainingConflicts(detectConflicts(root, { compactionEnabled: true }), output),
        ).toBe(false);
        expect(messages).toEqual([]);
    });

    it("reports a warning left after a repair, naming the source a file edit cannot change", () => {
        const root = tempDir();
        writeFileSync(join(root, "opencode.json"), JSON.stringify({ compaction: { auto: true } }));
        process.env.OPENCODE_DISABLE_AUTOCOMPACT = "1";
        const messages: string[] = [];
        const output = {
            warn: (message: string) => messages.push(`warn:${message}`),
            message: (message: string) => messages.push(`message:${message}`),
        };

        expect(
            reportRemainingConflicts(detectConflicts(root, { compactionEnabled: false }), output),
        ).toBe(true);
        const text = messages.join("\n");
        expect(text).toContain("Eidnara runs with a warning");
        expect(text).toContain("no fold authority");
        expect(text).toContain("compaction.auto is set by OPENCODE_DISABLE_AUTOCOMPACT");
    });
});

describe("setup-opencode preflight targets", () => {
    // The preflight reads every OpenCode layer the host loads, so the developer's own user config
    // and `OPENCODE_CONFIG` must not leak into these fixtures.
    const isolatedKeys = [
        "OPENCODE_CONFIG_DIR",
        "XDG_CONFIG_HOME",
        "OPENCODE_CONFIG",
        "OPENCODE_CONFIG_CONTENT",
    ] as const;
    const savedEnv = new Map<string, string | undefined>();
    beforeEach(() => {
        for (const key of isolatedKeys) savedEnv.set(key, process.env[key]);
        // `OPENCODE_CONFIG_DIR` outranks `XDG_CONFIG_HOME`, so each test gets its own directory.
        process.env.OPENCODE_CONFIG_DIR = join(tempDir(), "opencode");
        process.env.XDG_CONFIG_HOME = tempDir();
        delete process.env.OPENCODE_CONFIG;
        delete process.env.OPENCODE_CONFIG_CONTENT;
    });
    afterEach(() => {
        for (const key of isolatedKeys) {
            const value = savedEnv.get(key);
            if (value === undefined) delete process.env[key];
            else process.env[key] = value;
        }
    });

    it("checks every existing project config file, since the host loads both siblings", () => {
        const root = tempDir();
        mkdirSync(join(root, ".opencode"), { recursive: true });
        writeFileSync(join(root, ".opencode", "opencode.jsonc"), "{}");
        writeFileSync(join(root, ".opencode", "opencode.json"), "{ malformed");
        writeFileSync(join(root, "opencode.json"), "{}");
        const userPaths = {
            configDir: join(root, "user"),
            opencodeConfig: join(root, "user", "opencode.jsonc"),
            opencodeConfigFormat: "none" as const,
            eidnaraConfig: join(root, "user", "eidnara.jsonc"),
            omoConfig: null,
            tuiConfig: join(root, "user", "tui.jsonc"),
            tuiConfigFormat: "none" as const,
        };

        const targets = preflightConfigPaths(userPaths, root, { omoRepairReachable: false });

        expect(targets).toContain(join(root, ".opencode", "opencode.jsonc"));
        expect(targets).toContain(join(root, ".opencode", "opencode.json"));
        expect(targets).toContain(join(root, "opencode.json"));
        expect(targets).not.toContain(join(root, "opencode.jsonc"));
        expect(targets.slice(0, 3)).toEqual([
            userPaths.opencodeConfig,
            userPaths.eidnaraConfig,
            userPaths.tuiConfig,
        ]);
        // The malformed `.json` sibling is a loaded layer, so the preflight refuses it.
        expect(() => assertJsoncConfigsParseable(targets)).toThrow(/opencode\.json/);
    });

    it("preflights the other user sibling and OPENCODE_CONFIG when they exist", () => {
        const root = tempDir();
        {
            const user = getOpenCodeConfigPaths({ binary: "opencode" });
            mkdirSync(user.configDir, { recursive: true });
            writeFileSync(user.configJson, "{ malformed");
            const custom = join(root, "custom.json");
            writeFileSync(custom, "{}");
            process.env.OPENCODE_CONFIG = custom;
            const userPaths = {
                configDir: user.configDir,
                opencodeConfig: user.configJsonc,
                opencodeConfigFormat: "none" as const,
                eidnaraConfig: join(root, "user", "eidnara.jsonc"),
                omoConfig: null,
                tuiConfig: join(user.configDir, "tui.jsonc"),
                tuiConfigFormat: "none" as const,
            };

            const targets = preflightConfigPaths(userPaths, root, { omoRepairReachable: false });

            expect(targets).toContain(user.configJson);
            expect(targets).toContain(custom);
            expect(targets.filter((path) => path === user.configJsonc)).toHaveLength(1);
            expect(() => assertJsoncConfigsParseable(targets)).toThrow(/opencode\.json/);
        }
    });

    it("includes OMO configs only when the fixer can reach them", () => {
        const root = tempDir();
        mkdirSync(join(root, ".omo"), { recursive: true });
        // oh-my-opencode reads its project config from `.opencode/`, so the fixer only reaches it there.
        mkdirSync(join(root, ".opencode"), { recursive: true });
        writeFileSync(join(root, ".opencode", "oh-my-opencode.jsonc"), "{}");
        writeFileSync(join(root, ".omo", "omo.json"), "{ malformed");
        const userPaths = {
            configDir: join(root, "user"),
            opencodeConfig: join(root, "user", "opencode.jsonc"),
            opencodeConfigFormat: "none" as const,
            eidnaraConfig: join(root, "user", "eidnara.jsonc"),
            omoConfig: null,
            tuiConfig: join(root, "user", "tui.jsonc"),
            tuiConfigFormat: "none" as const,
        };

        // Unreachable: the stale file is not a target.
        const unrelated = preflightConfigPaths(userPaths, root, { omoRepairReachable: false });
        expect(unrelated).not.toContain(join(root, ".omo", "omo.json"));
        expect(() => assertJsoncConfigsParseable(unrelated)).not.toThrow();

        // Reachable: the fixer may edit these files, so they are checked.
        const firstTime = preflightConfigPaths(userPaths, root, { omoRepairReachable: true });
        expect(firstTime).toContain(join(root, ".opencode", "oh-my-opencode.jsonc"));
        expect(firstTime).toContain(join(root, ".omo", "omo.json"));
        expect(() => assertJsoncConfigsParseable(firstTime)).toThrow(/omo\.json/);

        // The caller derives reachability from the enabled mode and the OMO plugin entry; the helper only honors it.
    });
});

describe("setup-opencode plugin list shape", () => {
    it("refuses a scalar or object plugin value and accepts arrays or absence", () => {
        const root = tempDir();
        const scalar = join(root, "scalar.json");
        const object = join(root, "object.json");
        const array = join(root, "array.json");
        writeFileSync(scalar, `{"plugin":"@other/plugin"}`);
        writeFileSync(object, `{"plugin":{"name":"@other/plugin"}}`);
        writeFileSync(array, `{"plugin":["@other/plugin"]}`);

        expect(() => assertPluginListShape([scalar])).toThrow(/"plugin" must be an array/);
        expect(() => assertPluginListShape([object])).toThrow(/object\.json/);
        expect(() => assertPluginListShape([array, join(root, "missing.json")])).not.toThrow();

        // The writers repeat the check on the value they re-read at commit time.
        expect(() => addPluginToOpenCodeConfig(scalar, "json")).toThrow(
            /"plugin" must be an array/,
        );
        expect(() => addPluginToTuiConfig(object, "json")).toThrow(/"plugin" must be an array/);
        expect(readFileSync(scalar, "utf-8")).toBe(`{"plugin":"@other/plugin"}`);
        expect(readFileSync(object, "utf-8")).toBe(`{"plugin":{"name":"@other/plugin"}}`);
    });
});

describe("setup-opencode DCP preflight", () => {
    it("is tuple-safe and only matches canonical opencode-dcp entries", () => {
        const plugins: unknown[] = [
            ["@plannotator/opencode@latest", { workflow: "plan-agent" }],
            "@some-fork/opencode-dcp-fork",
            ["@tarquinen/opencode-dcp@latest", { enabled: true }],
            "file:///tmp/opencode-dcp-dev",
        ];

        expect(() => findDcpPluginIndexes(plugins)).not.toThrow();
        expect(findDcpPluginIndexes(plugins)).toEqual([2]);
    });

    it("keeps a retained DCP plugin out of the broader automatic-fix pass", () => {
        const detected: ConflictResult = {
            disposition: "disable",
            reasons: [
                "OpenCode auto-compaction is enabled (compaction.auto=true)",
                DCP_CONFLICT_REASON,
            ],
            conflicts: {
                compactionAuto: true,
                compactionPrune: false,
                noFoldAuthority: false,
                dcpPlugin: true,
                omoPreemptiveCompaction: false,
                omoContextWindowMonitor: false,
                omoAnthropicRecovery: false,
            },
            compactionPatch: { auto: false },
            unresolved: [],
            nativeCompaction: { auto: true, prune: false },
        };

        const masked = withoutDcpConflict(detected);
        expect(masked.conflicts.dcpPlugin).toBe(false);
        expect(masked.conflicts.compactionAuto).toBe(true);
        expect(masked.reasons).toEqual([
            "OpenCode auto-compaction is enabled (compaction.auto=true)",
        ]);
        expect(masked.disposition).toBe("disable");
        expect(detected.conflicts.dcpPlugin).toBe(true);

        const dcpOnly = withoutDcpConflict({
            ...detected,
            reasons: [DCP_CONFLICT_REASON],
            conflicts: { ...detected.conflicts, compactionAuto: false },
        });
        expect(dcpOnly.disposition).toBe("none");
        expect(dcpOnly.reasons).toEqual([]);
    });
});

describe("setup-opencode compaction-off writer (issue #266)", () => {
    it("leaves compaction untouched for an empty compaction patch and turns it off once mode is on", () => {
        const root = tempDir();
        const configPath = join(root, "opencode.jsonc");
        writeFileSync(configPath, JSON.stringify({ compaction: { auto: true, prune: true } }));

        addPluginToOpenCodeConfig(configPath, "jsonc", false, {});
        const afterOff = parseJsonc(readFileSync(configPath, "utf-8")) as {
            compaction?: { auto?: boolean; prune?: boolean };
        };
        expect(afterOff.compaction).toEqual({ auto: true, prune: true });

        // The same config is rewritten with the mode on, so only the mode flag can explain the change.
        addPluginToOpenCodeConfig(configPath, "jsonc", false, EIDNARA_FOLDS_COMPACTION);
        const afterOn = parseJsonc(readFileSync(configPath, "utf-8")) as {
            compaction?: { auto?: boolean; prune?: boolean };
        };
        expect(afterOn.compaction).toEqual({ auto: false, prune: false });
    });

    it("does not create a compaction block for an empty compaction patch when none exists", () => {
        const root = tempDir();
        const configPath = join(root, "opencode.jsonc");
        addPluginToOpenCodeConfig(configPath, "jsonc", false, {});

        const merged = parseJsonc(readFileSync(configPath, "utf-8")) as {
            compaction?: unknown;
        };
        expect(merged.compaction).toBeUndefined();
    });
});

describe("setup-opencode JSONC byte preservation", () => {
    it("removes DCP and updates compaction without reformatting the existing config", () => {
        const root = tempDir();
        const configPath = join(root, "opencode.jsonc");
        const devPlugin = join(root, "plugin");
        mkdirSync(devPlugin, { recursive: true });
        writeFileSync(
            join(devPlugin, "package.json"),
            JSON.stringify({ name: "@eidnara/opencode" }),
        );
        const eidnara = JSON.stringify(pathToFileURL(devPlugin).href);
        const original =
            "// leading comment\r\n" +
            "{\r\n" +
            '\t"plugin": [\r\n' +
            "\t\t// first plugin\r\n" +
            '\t\t"@keep/first",\r\n' +
            "\t\t// removed DCP plugin\r\n" +
            '\t\t"@tarquinen/opencode-dcp@latest",\r\n' +
            "\t\t// Eidnara stays\r\n" +
            `\t\t${eidnara},\r\n` +
            "\t], // array comment\r\n" +
            '\t"compaction": {\r\n' +
            "\t\t// preserve nested comment\r\n" +
            '\t\t"auto": true,\r\n' +
            '\t\t"prune": true,\r\n' +
            "\t},\r\n" +
            '\t"theme": "dark",\r\n' +
            "}\r\n";
        const expected =
            "// leading comment\r\n" +
            "{\r\n" +
            '\t"plugin": [\r\n' +
            "\t\t// first plugin\r\n" +
            '\t\t"@keep/first",\r\n' +
            "\t\t// Eidnara stays\r\n" +
            `\t\t${eidnara},\r\n` +
            "\t], // array comment\r\n" +
            '\t"compaction": {\r\n' +
            "\t\t// preserve nested comment\r\n" +
            '\t\t"auto": false,\r\n' +
            '\t\t"prune": false,\r\n' +
            "\t},\r\n" +
            '\t"theme": "dark",\r\n' +
            "}\r\n";
        writeFileSync(configPath, original);

        addPluginToOpenCodeConfig(configPath, "jsonc", true);

        expect(readFileSync(configPath, "utf-8")).toBe(expected);
        expect(readFileSync(configPath, "utf-8")).not.toContain("removed DCP plugin");
    });
});
