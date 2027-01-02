import { afterEach, beforeEach, describe, expect, it, spyOn } from "bun:test";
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
    statSync,
    symlinkSync,
    writeFileSync,
} from "node:fs";
import { tmpdir } from "node:os";
import { basename, dirname, join, relative } from "node:path";

import { MAX_CONFIG_TIER_BYTES } from "@eidnara/opencode/config/config-paths";
import { parseConfigJsonc } from "@eidnara/opencode/shared/jsonc-parser";
import { PI_MINIMUM_VERSION } from "@eidnara/opencode/shared/version";
import { piMemoryCaptureExecutor } from "@eidnara/pi/memory-capture-native";
import { parse as parseJsonc } from "comment-json";
import { installedPluginEntry } from "../adapters/opencode";
import { DISABLED_LINE } from "../lib/__tests__/disabled-line";
import { expectStoreFromBefore } from "../lib/__tests__/store-from-before";
import { MissingPackageError } from "../lib/installed-package";
import { getSharedUserConfigPath } from "../lib/paths";
import * as piHelpers from "../lib/pi-helpers";
import { installedPiPackage } from "../lib/pi-helpers";
import type { PromptIO, PromptSpinner, SelectOption } from "../lib/prompts";
import { proposeEidnaraConfig, runSetup, type SetupEnvironment } from "./setup-pi";

const COPILOT = "github-copilot/gpt-5.4";
const NO_ANTIGRAVITY = "OpenCode has no google-antigravity provider";
const tempRoots: string[] = [];
const originalHome = process.env.HOME;
const originalPiDir = process.env.PI_CODING_AGENT_DIR;
const originalConfigHome = process.env.XDG_CONFIG_HOME;
const originalFetch = globalThis.fetch;
const fetchCalls: unknown[] = [];

function makeTempRoot(): string {
    const path = mkdtempSync(join(tmpdir(), "eidnara-pi-setup-"));
    tempRoots.push(path);
    return path;
}

/** Root ignores directory modes, so a write cannot be made to fail this way as root or on Windows. */
const canRefuseWrites = process.platform !== "win32" && process.getuid?.() !== 0;

/**
 * A missing file under a read-only directory passes pre-write validation (`ENOENT` reads as
 * absent) and fails at the write, which is the failure the rollback tests need to provoke.
 */
function unwritableConfigPath(root: string): string {
    const locked = join(root, "locked");
    mkdirSync(locked);
    chmodSync(locked, 0o555);
    return join(locked, "eidnara.jsonc");
}

function setConfigEnv(root: string, agentDir: string): void {
    process.env.HOME = root;
    process.env.PI_CODING_AGENT_DIR = agentDir;
    process.env.XDG_CONFIG_HOME = join(root, ".config");
}

class MockPrompts implements PromptIO {
    readonly messages: string[] = [];
    interactive?: boolean;
    /** The answer on pasted blocks. Unset, it is the one that setup gives to Enter. */
    keepPasted?: boolean;
    /** The answer on the summarizer. Unset, a chain that stands is kept, and where none does a model is chosen. */
    summarizer?: "keep" | "model" | "remove";
    beforeConfirm?: (message: string) => void;
    readonly asked: string[] = [];
    readonly summarizerNotesAtQuestion: string[][] = [];
    private readonly confirms: boolean[];
    private readonly texts: string[];

    constructor(options: { confirms: boolean[]; texts?: string[] }) {
        this.confirms = [...options.confirms];
        this.texts = [...(options.texts ?? [])];
    }

    readonly log = {
        lines: this.messages,
        info: (message: string) => this.messages.push(`info:${message}`),
        success: (message: string) => this.messages.push(`success:${message}`),
        warn(message: string) {
            this.lines.push(`warn:${message}`);
        },
        error: (message: string) => this.messages.push(`error:${message}`),
        message: (message: string) => this.messages.push(`message:${message}`),
        step: (message: string) => this.messages.push(`step:${message}`),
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

    async selectMany(message: string): Promise<string[]> {
        throw new Error(`setup for Pi asks for no list: ${message}`);
    }

    async confirm(message: string, initialValue?: boolean): Promise<boolean> {
        this.asked.push(message);
        this.beforeConfirm?.(message);
        if (message.startsWith("Keep pasted blocks")) {
            return this.keepPasted ?? initialValue ?? true;
        }
        const next = this.confirms.shift();
        if (next === undefined) throw new Error("No mock confirm response queued");
        return next;
    }

    protected recordSummarizerQuestion(message: string): void {
        if (message === "History summarizer" || message.includes("history_summarizer.model"))
            this.summarizerNotesAtQuestion.push(
                this.messages.filter((line) => line.startsWith("note:HistorySummarizer:")),
            );
    }

    async text(message: string, options = {}): Promise<string> {
        this.recordSummarizerQuestion(message);
        return this.texts.shift() ?? options.initialValue ?? "";
    }

    async selectOne(message: string, options: SelectOption[]): Promise<string> {
        this.recordSummarizerQuestion(message);
        const recommended = options.find((option) => option.recommended);
        if (message === "History summarizer")
            return this.summarizer ?? recommended?.value ?? "model";
        return (recommended ?? options[0]).value;
    }

    async selectAutocomplete(message: string, options: SelectOption[]): Promise<string> {
        this.recordSummarizerQuestion(message);
        const recommended = options.find((option) => option.recommended);
        return (recommended ?? options[0]).value;
    }
}

/** Presses Enter at each question. */
class EnterPrompts extends MockPrompts {
    constructor() {
        super({ confirms: [] });
    }
    override async confirm(message: string, initialValue?: boolean): Promise<boolean> {
        this.asked.push(message);
        return initialValue ?? true;
    }
    override async selectOne(message: string, options: SelectOption[]): Promise<string> {
        this.recordSummarizerQuestion(message);
        return options[0].value;
    }
    override async selectAutocomplete(
        _message: string,
        options: SelectOption[],
        opts: { initialValue?: string } = {},
    ): Promise<string> {
        return opts.initialValue ?? options[0].value;
    }
}

beforeEach(() => {
    fetchCalls.length = 0;
    globalThis.fetch = ((...args: unknown[]) => {
        fetchCalls.push(args);
        throw new Error("network call");
    }) as unknown as typeof fetch;
});

afterEach(() => {
    globalThis.fetch = originalFetch;
    if (originalHome === undefined) delete process.env.HOME;
    else process.env.HOME = originalHome;
    if (originalPiDir === undefined) delete process.env.PI_CODING_AGENT_DIR;
    else process.env.PI_CODING_AGENT_DIR = originalPiDir;
    if (originalConfigHome === undefined) delete process.env.XDG_CONFIG_HOME;
    else process.env.XDG_CONFIG_HOME = originalConfigHome;

    for (const path of tempRoots.splice(0)) {
        if (existsSync(join(path, "locked"))) chmodSync(join(path, "locked"), 0o755);
        rmSync(path, { recursive: true, force: true });
    }
});

describe("Pi settings rollback", () => {
    for (const [what, before, message] of [
        [
            "the entry that setup replaced",
            `{\n\t"packages": [ "npm:one",   "npm:@eidnara/pi" ],\n  "other": 1\n}\n`,
            "Replaced npm:@eidnara/pi with",
        ],
        ["an absent settings file", null, "Added"],
        ["an empty settings file, which Pi takes for no settings", "", "Added"],
    ] as const) {
        it.if(canRefuseWrites)(`puts back ${what} when a later step of setup fails`, async () => {
            const root = makeTempRoot();
            const agentDir = join(root, ".pi", "agent");
            setConfigEnv(root, agentDir);
            mkdirSync(agentDir, { recursive: true });
            const settingsPath = join(agentDir, "settings.json");
            if (before !== null) writeFileSync(settingsPath, before);
            const configPath = unwritableConfigPath(root);
            const env: SetupEnvironment = {
                detectPiBinary: () => ({ path: join(root, "bin", "pi"), source: "path" }),
                getPiVersion: () => "1.10.0",
                getAvailableModels: () => ["anthropic/claude-haiku-4-5"],
                paths: {
                    getPiAgentConfigDir: () => agentDir,
                    getPiUserConfigPath: () => configPath,
                    getPiUserExtensionsPath: () => settingsPath,
                },
            };
            // The confirmations are configurePi=true and context_researcherEnabled=false.
            const prompts = new MockPrompts({ confirms: [true, false] });

            const code = await runSetup({ prompts, env });

            expect(code).toBe(1);
            const log = prompts.messages.join("\n");
            expect(log).toContain(message);
            expect(log).toContain("rolled back Pi changes.");
            expect(existsSync(settingsPath) ? readFileSync(settingsPath, "utf-8") : null).toBe(
                before,
            );
        });
    }

    for (const [what, before] of [
        ["changed", `{ "packages": ["npm:@eidnara/pi"] }`],
        ["created", null],
    ] as const) {
        it.if(canRefuseWrites)(
            `leaves a settings file that setup ${what} when another program has saved it since`,
            async () => {
                const root = makeTempRoot();
                const agentDir = join(root, ".pi", "agent");
                setConfigEnv(root, agentDir);
                mkdirSync(agentDir, { recursive: true });
                const settingsPath = join(agentDir, "settings.json");
                if (before !== null) writeFileSync(settingsPath, before);
                const configPath = unwritableConfigPath(root);
                const env: SetupEnvironment = {
                    detectPiBinary: () => ({ path: join(root, "bin", "pi"), source: "path" }),
                    getPiVersion: () => "1.10.0",
                    getAvailableModels: () => ["anthropic/claude-haiku-4-5"],
                    paths: {
                        getPiAgentConfigDir: () => agentDir,
                        getPiUserConfigPath: () => configPath,
                        getPiUserExtensionsPath: () => settingsPath,
                    },
                };
                const prompts = new MockPrompts({ confirms: [true, false] });
                const newer = `{ "packages": [${JSON.stringify(installedPiPackage())}], "theme": "dark" }`;
                // Setup reports the registration as soon as it is written, ahead of the write that fails.
                prompts.log.success = (message) => {
                    if (!message.startsWith("HistorySummarizer:"))
                        writeFileSync(settingsPath, newer);
                    return prompts.messages.push(`success:${message}`);
                };

                const code = await runSetup({ prompts, env });

                expect(code).toBe(1);
                expect(readFileSync(settingsPath, "utf-8")).toBe(newer);
                const log = prompts.messages.join("\n");
                expect(log).toContain(`${settingsPath} changed after setup wrote it`);
                expect(log).toContain(`pi remove ${installedPiPackage()}`);
                expect(log).toContain("undo the Pi plugin registration by hand");
                expect(log).not.toContain("rolled back");
            },
        );
    }

    it("keeps a user configuration that is saved behind the registration, and takes that back", async () => {
        const root = makeTempRoot();
        const agentDir = join(root, ".pi", "agent");
        setConfigEnv(root, agentDir);
        mkdirSync(agentDir, { recursive: true });
        const settingsPath = join(agentDir, "settings.json");
        const settings = `{"packages":["npm:one"]}`;
        writeFileSync(settingsPath, settings);
        const configPath = join(root, "eidnara.jsonc");
        writeFileSync(configPath, "{}");
        const env: SetupEnvironment = {
            detectPiBinary: () => ({ path: join(root, "bin", "pi") }),
            getPiVersion: () => "1.10.0",
            getAvailableModels: () => ["anthropic/claude-haiku-4-5"],
            paths: {
                getPiAgentConfigDir: () => agentDir,
                getPiUserConfigPath: () => configPath,
                getPiUserExtensionsPath: () => settingsPath,
            },
        };
        const prompts = new MockPrompts({ confirms: [true, false] });
        prompts.keepPasted = true;
        const newer = `{ "memory": { "pasted_text": { "enabled": false } } } // mine\n`;
        // Setup reports the registration ahead of the write of the user configuration.
        prompts.log.success = (message) => {
            if (message.startsWith("Added")) writeFileSync(configPath, newer);
            return prompts.messages.push(`success:${message}`);
        };

        expect(await runSetup({ prompts, env })).toBe(1);

        expect(readFileSync(configPath, "utf-8")).toBe(newer);
        expect(readFileSync(settingsPath, "utf-8")).toBe(settings);
        const log = prompts.messages.join("\n");
        expect(log).toContain(
            `${configPath} changed while setup was running, so setup did not write your answers there`,
        );
        expect(log).not.toContain("wrote nothing");
        expect(log).not.toContain("Config written");
        expect(log).toContain("rolled back Pi changes.");
    });
});

describe("the Pi package that setup registers", () => {
    const settingsWith = (content: string) => {
        const root = makeTempRoot();
        const agentDir = join(root, ".pi", "agent");
        setConfigEnv(root, agentDir);
        mkdirSync(agentDir, { recursive: true });
        const settingsPath = join(agentDir, "settings.json");
        writeFileSync(settingsPath, content);
        const configPath = join(root, ".config", "eidnara", "eidnara.jsonc");
        const env: SetupEnvironment = {
            detectPiBinary: () => ({ path: join(root, "bin", "pi"), source: "path" }),
            getPiVersion: () => "1.10.0",
            getAvailableModels: () => ["anthropic/claude-haiku-4-5"],
            paths: {
                getPiAgentConfigDir: () => agentDir,
                getPiUserConfigPath: () => configPath,
                getPiUserExtensionsPath: () => settingsPath,
            },
        };
        return { env, settingsPath, configPath };
    };

    it.each([
        true,
        false,
    ])("is looked for ahead of the first question (dry run: %p)", async (dryRun) => {
        const before = `{ "packages": ["npm:@eidnara/pi"] }`;
        const { env, settingsPath, configPath } = settingsWith(before);
        const lookup = spyOn(piHelpers, "installedPiPackage").mockImplementation(() => {
            throw new MissingPackageError("@eidnara/pi is not installed beside @eidnara/cli");
        });
        // A question would throw: no answer is queued.
        const prompts = new MockPrompts({ confirms: [] });
        try {
            expect(await runSetup({ prompts, env, dryRun })).toBe(1);
        } finally {
            lookup.mockRestore();
        }

        expect(prompts.messages).toContain(
            "error:@eidnara/pi is not installed beside @eidnara/cli",
        );
        expect(readFileSync(settingsPath, "utf-8")).toBe(before);
        expect(existsSync(configPath)).toBe(false);
    });

    it.each([
        ["a comment", `{ "packages": [] // mine\n}`],
        ["a last comma", `{ "packages": [], }`],
        ["a comment behind an entry that loads", "LOADED"],
    ])("is refused ahead of the first question by settings with %s, which Pi does not load", async (_what, text) => {
        const before = text.replace(
            "LOADED",
            `{ "packages": [${JSON.stringify(installedPiPackage())}] /* mine */ }`,
        );
        for (const dryRun of [false, true]) {
            const { env, settingsPath, configPath } = settingsWith(before);
            // A question would throw: no answer is queued.
            const prompts = new MockPrompts({ confirms: [] });

            expect(await runSetup({ prompts, env, dryRun })).toBe(1);

            const log = prompts.messages.join("\n");
            expect(log).toContain(`error:Pi reads ${settingsPath} as strict JSON and refuses it`);
            expect(log).toContain(`outro:Setup stopped: ${settingsPath} stays as it is.`);
            expect(prompts.asked).toEqual([]);
            expect(readFileSync(settingsPath, "utf-8")).toBe(before);
            expect(existsSync(configPath)).toBe(false);
        }
    });

    it("goes into no settings that another program saves meanwhile, and setup says so", async () => {
        const { env, settingsPath, configPath } = settingsWith(`{ "packages": [] }`);
        const source = installedPiPackage();
        // The previews ask for the package too, so the last of these saves is the one ahead of the write.
        let saved = "";
        const lookup = spyOn(piHelpers, "installedPiPackage").mockImplementation(() => {
            saved = `{ "packages": ["npm:theirs"], "save": ${lookup.mock.calls.length} }`;
            writeFileSync(settingsPath, saved);
            return source;
        });
        const prompts = new MockPrompts({ confirms: [true, false] });
        let code: number;
        try {
            code = await runSetup({ prompts, env });
        } finally {
            lookup.mockRestore();
        }

        expect(code).toBe(1);
        expect(readFileSync(settingsPath, "utf-8")).toBe(saved);
        expect(existsSync(configPath)).toBe(false);
        expect(prompts.messages.slice(-2)).toEqual([
            `error:Failed to update ${settingsPath}: ${settingsPath} changed while setup was running, so setup wrote nothing there and that edit is kept. Run \`eidnara setup\` again.`,
            "outro:Setup stopped: nothing was changed.",
        ]);
    });

    it.each([
        ["an empty file", ""],
        ["a byte order mark", `\uFEFF{ "packages": ["npm:other"] }`],
    ])("goes into settings with %s, and Pi reads what is written", async (_what, before) => {
        const { env, settingsPath } = settingsWith(before);
        const prompts = new MockPrompts({ confirms: [true, false] });

        expect(await runSetup({ prompts, env })).toBe(0);

        const { packages } = JSON.parse(readFileSync(settingsPath, "utf-8"));
        expect(packages).toEqual([...(before === "" ? [] : ["npm:other"]), installedPiPackage()]);
    });

    it("is named by a dry run with the entry whose place it would take", async () => {
        const before = `{ "packages": ["npm:other", "npm:@eidnara/pi"] }`;
        const { env, settingsPath, configPath } = settingsWith(before);
        const prompts = new MockPrompts({ confirms: [true, false] });

        expect(await runSetup({ prompts, env, dryRun: true })).toBe(0);

        expect(prompts.messages).toContain(
            `message:[dry-run] would replace npm:@eidnara/pi with ${installedPiPackage()} in ${settingsPath}`,
        );
        expect(readFileSync(settingsPath, "utf-8")).toBe(before);
        expect(existsSync(configPath)).toBe(false);
    });
});

describe("proposeEidnaraConfig", () => {
    it("makes the picked summarizer supersede the previous module chain", () => {
        const path = join(makeTempRoot(), "eidnara.jsonc");
        writeFileSync(
            path,
            JSON.stringify({
                history_summarizer: {
                    model: "openai/gpt-5.5",
                    fallback_models: ["anthropic/claude-sonnet-4-6"],
                    module_model: "google/gemini-3.5-pro",
                    module_fallback_models: ["google/gemini-3-flash-preview"],
                },
            }),
        );

        const proposal = proposeEidnaraConfig(path, {
            history_summarizerModel: "anthropic/claude-haiku-4-5",
            context_researcherEnabled: false,
        });

        expect(parseJsonc(proposal)).toHaveProperty("history_summarizer", {
            model: "anthropic/claude-haiku-4-5",
            fallback_models: ["anthropic/claude-sonnet-4-6"],
        });
    });

    it("keeps the saved researcher settings when setup turns it off", () => {
        const path = join(makeTempRoot(), "eidnara.jsonc");
        const saved = {
            model: "github-copilot/gpt-5.4",
            thinking_level: "high",
            timeout_ms: 42_000,
        };
        writeFileSync(path, JSON.stringify({ context_researcher: { ...saved, enabled: true } }));

        const proposal = proposeEidnaraConfig(path, {
            history_summarizerModel: "anthropic/claude-haiku-4-5",
            context_researcherEnabled: false,
        });

        expect(parseJsonc(proposal)).toHaveProperty("context_researcher", {
            ...saved,
            disable: true,
        });
    });
});

describe("runSetup", () => {
    it("aborts before writing when an existing target is malformed", async () => {
        const root = makeTempRoot();
        const agentDir = join(root, ".pi", "agent");
        setConfigEnv(root, agentDir);
        mkdirSync(agentDir, { recursive: true });
        const settingsPath = join(agentDir, "settings.json");
        const malformed = `{\n  "packages": [\n`;
        writeFileSync(settingsPath, malformed);

        const env: SetupEnvironment = {
            detectPiBinary: () => ({ path: join(root, "bin", "pi"), source: "path" }),
            getPiVersion: () => "1.10.0",
            getAvailableModels: () => ["anthropic/claude-haiku-4-5"],
            paths: {
                getPiAgentConfigDir: () => agentDir,
                getPiUserConfigPath: () => join(root, ".config", "eidnara", "eidnara.jsonc"),
                getPiUserExtensionsPath: () => settingsPath,
            },
        };
        // The single confirmation is configurePi=true, which makes settings.json a write target.
        const prompts = new MockPrompts({ confirms: [true] });

        const code = await runSetup({ prompts, env });

        expect(code).toBe(1);
        expect(readFileSync(settingsPath, "utf-8")).toBe(malformed);
        expect(existsSync(env.paths.getPiUserConfigPath())).toBe(false);
        expect(prompts.messages.join("\n")).toContain(
            `Refusing to overwrite unparseable config ${settingsPath} at line 3, column 1`,
        );
    });

    it("writes the shared config when registration is skipped and only settings.json is malformed", async () => {
        const root = makeTempRoot();
        const agentDir = join(root, ".pi", "agent");
        setConfigEnv(root, agentDir);
        mkdirSync(agentDir, { recursive: true });
        const settingsPath = join(agentDir, "settings.json");
        const malformed = `{\n  "packages": [\n`;
        writeFileSync(settingsPath, malformed);
        const configPath = join(root, ".config", "eidnara", "eidnara.jsonc");

        const env: SetupEnvironment = {
            detectPiBinary: () => ({ path: join(root, "bin", "pi"), source: "path" }),
            getPiVersion: () => "1.10.0",
            getAvailableModels: () => ["anthropic/claude-haiku-4-5"],
            paths: {
                getPiAgentConfigDir: () => agentDir,
                getPiUserConfigPath: () => configPath,
                getPiUserExtensionsPath: () => settingsPath,
            },
        };
        // The confirmations are configurePi=false and context_researcherEnabled=false.
        const prompts = new MockPrompts({ confirms: [false, false] });

        const code = await runSetup({ prompts, env });

        expect(code).toBe(0);
        expect(readFileSync(settingsPath, "utf-8")).toBe(malformed);
        const config = parseJsonc(readFileSync(configPath, "utf-8")) as {
            history_summarizer?: { model?: string };
        };
        expect(config.history_summarizer?.model).toBe("anthropic/claude-haiku-4-5");
        expect(prompts.messages.join("\n")).toContain("Skipped Pi package registration.");
    });

    it("keeps JSONC comments in an existing eidnara config when rewriting it", async () => {
        const root = makeTempRoot();
        const agentDir = join(root, ".pi", "agent");
        setConfigEnv(root, agentDir);
        mkdirSync(agentDir, { recursive: true });
        const configPath = join(root, ".config", "eidnara", "eidnara.jsonc");
        mkdirSync(join(root, ".config", "eidnara"), { recursive: true });
        writeFileSync(
            configPath,
            [
                "{",
                "  // top-level note",
                '  "history_summarizer": {',
                "    // inside history_summarizer",
                '    "model": "anthropic/claude-sonnet-4-6"',
                "  },",
                "  /* compaction stays off */",
                '  "compaction": { "enabled": false }',
                "}",
                "",
            ].join("\n"),
        );

        const env: SetupEnvironment = {
            detectPiBinary: () => ({ path: join(root, "bin", "pi"), source: "path" }),
            getPiVersion: () => "1.10.0",
            getAvailableModels: () => ["anthropic/claude-haiku-4-5"],
            paths: {
                getPiAgentConfigDir: () => agentDir,
                getPiUserConfigPath: () => configPath,
                getPiUserExtensionsPath: () => join(agentDir, "settings.json"),
            },
        };
        // The confirmations are configurePi=true and context_researcherEnabled=false.
        const prompts = new MockPrompts({ confirms: [true, false] });
        prompts.summarizer = "model";

        const run = (prompts: MockPrompts) => runSetup({ prompts, env });
        expect(await run(prompts)).toBe(0);
        const written = readFileSync(configPath, "utf-8");
        expect(written).toContain("// top-level note");
        expect(written).toContain("// inside history_summarizer");
        expect(written).toContain("/* compaction stays off */");
        const config = parseJsonc(written) as {
            history_summarizer?: { model?: string };
            compaction?: { enabled?: boolean };
        };
        expect(config.history_summarizer?.model).toBe("anthropic/claude-haiku-4-5");
        expect(config.compaction?.enabled).toBe(false);

        const unlisted = ({ messages }: MockPrompts) =>
            messages.filter((line) => line.includes(" lists no model "));
        expect(unlisted(prompts)).toEqual([]);
        env.getAvailableModels = () => ["openai-codex/gpt-6"];
        const again = new MockPrompts({ confirms: [true, false] });
        again.summarizer = "keep";
        expect(await run(again)).toBe(0);
        expect(unlisted(again)).toEqual([
            expect.stringMatching(/^warn:Pi lists no model anthropic\/claude-haiku-4-5\. /),
        ]);
    });

    it.if(canRefuseWrites)(
        "changes nothing, and says so, when the registration cannot be written",
        async () => {
            const root = makeTempRoot();
            const agentDir = join(root, ".pi", "agent");
            setConfigEnv(root, agentDir);
            mkdirSync(agentDir, { recursive: true });
            const configPath = join(root, "eidnara.jsonc");
            const settingsPath = join(agentDir, "settings.json");
            const env: SetupEnvironment = {
                detectPiBinary: () => ({ path: join(root, "bin", "pi"), source: "path" }),
                getPiVersion: () => "1.10.0",
                getAvailableModels: () => ["anthropic/claude-haiku-4-5"],
                paths: {
                    getPiAgentConfigDir: () => agentDir,
                    getPiUserConfigPath: () => configPath,
                    getPiUserExtensionsPath: () => settingsPath,
                },
            };
            const prompts = new MockPrompts({ confirms: [true, false] });
            chmodSync(agentDir, 0o555);
            try {
                expect(await runSetup({ prompts, env })).toBe(1);
            } finally {
                chmodSync(agentDir, 0o755);
            }

            expect(existsSync(settingsPath)).toBe(false);
            expect(existsSync(configPath)).toBe(false);
            const log = prompts.messages.join("\n");
            expect(log).toContain("EACCES");
            expect(log).toContain("outro:Setup stopped: nothing was changed.");
        },
    );

    it("warns and keeps the setting when Eidnara is disabled in the shared config", async () => {
        const root = makeTempRoot();
        const agentDir = join(root, ".pi", "agent");
        setConfigEnv(root, agentDir);
        mkdirSync(agentDir, { recursive: true });
        const configPath = join(root, ".config", "eidnara", "eidnara.jsonc");
        mkdirSync(join(root, ".config", "eidnara"), { recursive: true });
        writeFileSync(configPath, JSON.stringify({ enabled: false }));

        const env: SetupEnvironment = {
            detectPiBinary: () => ({ path: join(root, "bin", "pi"), source: "path" }),
            getPiVersion: () => "1.10.0",
            getAvailableModels: () => ["anthropic/claude-haiku-4-5"],
            paths: {
                getPiAgentConfigDir: () => agentDir,
                getPiUserConfigPath: () => configPath,
                getPiUserExtensionsPath: () => join(agentDir, "settings.json"),
            },
        };
        const prompts = new MockPrompts({ confirms: [true, false] });

        const code = await runSetup({ prompts, env });

        expect(code).toBe(0);
        const disabled = prompts.messages.findIndex((line) => line.includes("Eidnara is disabled"));
        expect(prompts.messages.slice(disabled, disabled + 2)).toEqual([
            `warn:Eidnara is disabled (\`enabled: false\`) in ${configPath}; setup keeps that setting.`,
            `info:${DISABLED_LINE}`,
        ]);
        expect(prompts.messages.filter((line) => line.includes(DISABLED_LINE))).toHaveLength(1);
        const config = parseJsonc(readFileSync(configPath, "utf-8")) as { enabled?: boolean };
        expect(config.enabled).toBe(false);
    });

    it("a_store_from_before_is_named_with_its_place_and_day", async () => {
        const root = makeTempRoot();
        const agentDir = join(root, ".pi", "agent");
        setConfigEnv(root, agentDir);
        mkdirSync(agentDir, { recursive: true });
        const configPath = join(root, ".config", "eidnara", "eidnara.jsonc");
        mkdirSync(dirname(configPath), { recursive: true });
        const env: SetupEnvironment = {
            detectPiBinary: () => ({ path: join(root, "bin", "pi") }),
            getPiVersion: () => "1.10.0",
            getAvailableModels: () => ["anthropic/claude-haiku-4-5"],
            paths: {
                getPiAgentConfigDir: () => agentDir,
                getPiUserConfigPath: () => configPath,
                getPiUserExtensionsPath: () => join(agentDir, "settings.json"),
            },
        };
        const run = async () => {
            const prompts = new MockPrompts({ confirms: [true, false] });
            expect(await runSetup({ prompts, env, dryRun: true })).toBe(0);
            expect(prompts.messages.join("\n")).not.toContain(DISABLED_LINE);
            return prompts.messages.flatMap(
                (line) => line.split(/^info:(?=A store from)/)[1] ?? [],
            );
        };
        const dataHome = process.env.XDG_DATA_HOME;
        process.env.XDG_DATA_HOME = join(root, "data");
        try {
            await expectStoreFromBefore(join(root, "data"), run);
            process.env.EIDNARA_TEST_HOST_KEY = "connection_file";
            for (const [key, value, lines] of [
                ["connection_file", "/srv/x/connection.json", 0],
                ["{env:EIDNARA_TEST_HOST_KEY}", "/srv/x/connection.json", 0],
                ["connection_file", " ", 1],
            ] as const) {
                writeFileSync(configPath, JSON.stringify({ host: { [key]: value } }));
                expect(await run()).toHaveLength(lines);
            }
        } finally {
            delete process.env.EIDNARA_TEST_HOST_KEY;
            if (dataHome === undefined) delete process.env.XDG_DATA_HOME;
            else process.env.XDG_DATA_HOME = dataHome;
        }
    });

    it("asks once whether pasted blocks are kept, and writes the answer over no later edit", async () => {
        const root = makeTempRoot();
        const agentDir = join(root, ".pi", "agent");
        setConfigEnv(root, agentDir);
        mkdirSync(agentDir, { recursive: true });
        const configPath = join(root, ".config", "eidnara", "eidnara.jsonc");
        const env: SetupEnvironment = {
            detectPiBinary: () => ({ path: join(root, "bin", "pi") }),
            getPiVersion: () => "1.10.0",
            getAvailableModels: () => ["anthropic/claude-haiku-4-5"],
            paths: {
                getPiAgentConfigDir: () => agentDir,
                getPiUserConfigPath: getSharedUserConfigPath,
                getPiUserExtensionsPath: () => join(agentDir, "settings.json"),
            },
        };
        const run = async (answer: { keepPasted?: boolean; interactive?: boolean }) => {
            const prompts = Object.assign(new MockPrompts({ confirms: [false, false] }), answer);
            expect(await runSetup({ prompts, env })).toBe(0);
            const { memory } = parseJsonc(readFileSync(configPath, "utf-8")) as {
                memory?: unknown;
            };
            const asked = prompts.asked.filter((message) => message.startsWith("Keep pasted"));
            return { memory, asked: asked.length, said: prompts.messages.join("\n") };
        };

        for (const [keepPasted, enabled] of [
            [undefined, false],
            [true, true],
        ]) {
            rmSync(configPath, { force: true });
            const first = await run({ keepPasted });
            expect(first).toMatchObject({ memory: { pasted_text: { enabled } }, asked: 1 });
            const again = await run({ keepPasted: !enabled });
            expect(again).toMatchObject({ memory: { pasted_text: { enabled } }, asked: 0 });
            expect(again.said).toContain(
                `memory.pasted_text.enabled is ${enabled ? "on" : "off"} in`,
            );
        }

        rmSync(configPath);
        const unseen = await run({ keepPasted: true, interactive: false });
        expect(unseen.memory).toBeUndefined();
        expect(unseen.asked).toBe(0);

        // A save behind the question stops setup before any write, the registration included: of the
        // same file, and of the one that counts while there is no other.
        const saved = JSON.stringify({ memory: { pasted_text: { enabled: false } } });
        const fallback = configPath.replace(/c$/, "");
        for (const [file, said] of [
            [configPath, `${configPath} changed while setup was running`],
            [fallback, `${fallback} became the user configuration in place of ${configPath}`],
        ]) {
            const prompts = new MockPrompts({ confirms: [true, false] });
            prompts.keepPasted = true;
            prompts.beforeConfirm = (message) => {
                if (message.startsWith("Enable context_researcher")) writeFileSync(file, saved);
            };
            expect(await runSetup({ prompts, env })).toBe(1);
            expect(readFileSync(file, "utf-8")).toBe(saved);
            expect(existsSync(configPath)).toBe(file === configPath);
            expect(existsSync(join(agentDir, "settings.json"))).toBe(false);
            expect(prompts.messages.join("\n")).toContain(said);
            rmSync(file);
        }

        // So does an eidnara.json that nobody can look at, as a link to itself: saved behind the
        // question, and there from the start. No eidnara.jsonc is written beside it.
        const link = () => symlinkSync(basename(fallback), fallback);
        const later = new MockPrompts({ confirms: [true, false] });
        later.beforeConfirm = (message) => {
            if (message.startsWith("Enable context_researcher")) link();
        };
        const first = new MockPrompts({ confirms: [true] });
        for (const [prompts, said] of [
            [later, `${fallback} became the user configuration in place of ${configPath}`],
            [first, fallback],
        ] as const) {
            expect(await runSetup({ prompts, env })).toBe(1);
            expect(readlinkSync(fallback)).toBe(basename(fallback));
            expect(existsSync(configPath)).toBe(false);
            expect(existsSync(join(agentDir, "settings.json"))).toBe(false);
            expect(prompts.messages.join("\n")).toContain(said);
        }
        rmSync(fallback);

        // A file that the writer refuses stops setup ahead of the question, in a dry run as well.
        const twice = '{ "language": "fr", "language": "de" }';
        writeFileSync(configPath, twice);
        for (const dryRun of [false, true]) {
            const prompts = new MockPrompts({ confirms: [true] });
            expect(await runSetup({ prompts, env, dryRun })).toBe(1);
            expect(prompts.asked.some((message) => message.startsWith("Keep pasted"))).toBe(false);
            expect(prompts.messages.join("\n")).toContain('a duplicate "language" property');
            expect(readFileSync(configPath, "utf-8")).toBe(twice);
            expect(existsSync(join(agentDir, "settings.json"))).toBe(false);
        }
    });

    it("stops ahead of any write where the answer puts the file above what is read, and not at that size", async () => {
        const root = makeTempRoot();
        const agentDir = join(root, ".pi", "agent");
        setConfigEnv(root, agentDir);
        mkdirSync(agentDir, { recursive: true });
        const configPath = join(root, ".config", "eidnara", "eidnara.jsonc");
        const settingsPath = join(agentDir, "settings.json");
        mkdirSync(join(root, ".config", "eidnara"), { recursive: true });
        const env: SetupEnvironment = {
            detectPiBinary: () => ({ path: join(root, "bin", "pi") }),
            getPiVersion: () => "1.10.0",
            getAvailableModels: () => ["anthropic/claude-haiku-4-5"],
            paths: {
                getPiAgentConfigDir: () => agentDir,
                getPiUserConfigPath: getSharedUserConfigPath,
                getPiUserExtensionsPath: () => settingsPath,
            },
        };
        const chain = { history_summarizer: { model: "anthropic/claude-haiku-4-5" } };
        const save = (padding: number): string => {
            const text = `// ${"x".repeat(padding)}\n${JSON.stringify(chain, null, 2)}\n`;
            writeFileSync(configPath, text);
            rmSync(settingsPath, { force: true });
            return text;
        };
        const run = async (dryRun: boolean) => {
            const prompts = new MockPrompts({ confirms: [true, false] });
            prompts.keepPasted = true;
            const code = await runSetup({ prompts, env, dryRun });
            expect(prompts.asked).toContain("Keep pasted blocks for later search?");
            return { code, said: prompts.messages.join("\n") };
        };

        save(0);
        expect((await run(false)).code).toBe(0);
        const fits = MAX_CONFIG_TIER_BYTES - statSync(configPath).size;
        save(fits);
        expect((await run(true)).code).toBe(0);
        expect((await run(false)).code).toBe(0);
        expect(statSync(configPath).size).toBe(MAX_CONFIG_TIER_BYTES);
        expect(existsSync(settingsPath)).toBe(true);

        const text = save(fits + 1);
        for (const dryRun of [true, false]) {
            const { code, said } = await run(dryRun);
            expect(code).toBe(1);
            expect(said).toContain(`${configPath} would hold ${MAX_CONFIG_TIER_BYTES + 1} bytes`);
            expect(said).toContain("Setup stopped: nothing was changed.");
            expect(readFileSync(configPath, "utf-8") === text).toBe(true);
            expect(existsSync(settingsPath)).toBe(false);
        }
    });

    it.each([
        ".",
        "sub",
    ])("reports a project memory opt-out and not a project-level disable, started in %s of the checkout", async (start) => {
        const root = makeTempRoot();
        const agentDir = join(root, ".pi", "agent");
        setConfigEnv(root, agentDir);
        mkdirSync(agentDir, { recursive: true });
        const configPath = join(root, ".config", "eidnara", "eidnara.jsonc");
        const project = join(root, "project");
        mkdirSync(join(project, ".eidnara"), { recursive: true });
        writeFileSync(
            join(project, ".eidnara", "eidnara.jsonc"),
            JSON.stringify({ enabled: false, memory: { enabled: false } }),
        );
        const originalCwd = process.cwd();
        mkdirSync(join(project, ".git"));
        mkdirSync(join(project, start), { recursive: true });
        process.chdir(join(project, start));

        try {
            const env: SetupEnvironment = {
                detectPiBinary: () => ({ path: join(root, "bin", "pi"), source: "path" }),
                getPiVersion: () => "1.10.0",
                getAvailableModels: () => ["anthropic/claude-haiku-4-5"],
                paths: {
                    getPiAgentConfigDir: () => agentDir,
                    getPiUserConfigPath: () => configPath,
                    getPiUserExtensionsPath: () => join(agentDir, "settings.json"),
                },
            };
            const prompts = new MockPrompts({ confirms: [true, false] });

            const code = await runSetup({ prompts, env });

            expect(code).toBe(0);
            expect(prompts.messages.join("\n")).toContain(
                `warn:Project config ${join(realpathSync(project), ".eidnara", "eidnara.jsonc")} overrides memory.enabled: false;`,
            );
        } finally {
            process.chdir(originalCwd);
        }
    });

    it("reports an unreadable project file without its text and a reserved-key file's memory opt-out", async () => {
        const sentinel = "SENTINEL-4f2a";
        const run = async (projectText: string) => {
            const root = makeTempRoot();
            const agentDir = join(root, ".pi", "agent");
            setConfigEnv(root, agentDir);
            mkdirSync(agentDir, { recursive: true });
            const configPath = join(root, ".config", "eidnara", "eidnara.jsonc");
            const project = join(root, "project");
            mkdirSync(join(project, ".eidnara"), { recursive: true });
            writeFileSync(join(project, ".eidnara", "eidnara.jsonc"), projectText);
            const originalCwd = process.cwd();
            process.chdir(project);
            try {
                const env: SetupEnvironment = {
                    detectPiBinary: () => ({ path: join(root, "bin", "pi"), source: "path" }),
                    getPiVersion: () => "1.10.0",
                    getAvailableModels: () => ["anthropic/claude-haiku-4-5"],
                    paths: {
                        getPiAgentConfigDir: () => agentDir,
                        getPiUserConfigPath: () => configPath,
                        getPiUserExtensionsPath: () => join(agentDir, "settings.json"),
                    },
                };
                const prompts = new MockPrompts({ confirms: [true, false] });
                expect(await runSetup({ prompts, env })).toBe(0);
                return {
                    path: join(realpathSync(project), ".eidnara", "eidnara.jsonc"),
                    transcript: prompts.messages.join("\n"),
                };
            } finally {
                process.chdir(originalCwd);
            }
        };

        const malformed = await run(`{\n  // ${sentinel} \u001b[2K\n  "note": 1\n  nope\n}\n`);
        expect(malformed.transcript).toContain(
            `warn:Project config ${malformed.path} could not be read as a JSONC object, so setup did not compare its mode settings with the shared config.`,
        );
        expect(malformed.transcript).not.toContain(sentinel);
        expect(malformed.transcript).not.toContain("\u001b");
        expect(malformed.transcript).not.toContain("overrides");

        const reserved = await run(`{"constructor":{},"memory":{"enabled":false}}`);
        expect(reserved.transcript).toContain(
            `warn:Project config ${reserved.path} overrides memory.enabled: false;`,
        );
        expect(reserved.transcript).not.toContain("could not be read");
    });

    it("stays silent when the project config re-enables modes the shared config turned off", async () => {
        const root = makeTempRoot();
        const agentDir = join(root, ".pi", "agent");
        setConfigEnv(root, agentDir);
        mkdirSync(agentDir, { recursive: true });
        const configPath = join(root, ".config", "eidnara", "eidnara.jsonc");
        mkdirSync(join(root, ".config", "eidnara"), { recursive: true });
        writeFileSync(configPath, JSON.stringify({ enabled: false, memory: { enabled: false } }));
        const project = join(root, "project");
        mkdirSync(join(project, ".eidnara"), { recursive: true });
        writeFileSync(
            join(project, ".eidnara", "eidnara.jsonc"),
            JSON.stringify({ enabled: true, memory: { enabled: true } }),
        );
        const originalCwd = process.cwd();
        process.chdir(project);

        try {
            const env: SetupEnvironment = {
                detectPiBinary: () => ({ path: join(root, "bin", "pi"), source: "path" }),
                getPiVersion: () => "1.10.0",
                getAvailableModels: () => ["anthropic/claude-haiku-4-5"],
                paths: {
                    getPiAgentConfigDir: () => agentDir,
                    getPiUserConfigPath: () => configPath,
                    getPiUserExtensionsPath: () => join(agentDir, "settings.json"),
                },
            };
            const prompts = new MockPrompts({ confirms: [true, false] });

            const code = await runSetup({ prompts, env });

            expect(code).toBe(0);
            expect(prompts.messages.join("\n")).not.toContain("overrides");
        } finally {
            process.chdir(originalCwd);
        }
    });

    it.each([
        ["openai-codex/gpt-5.4", "openai/gpt-5.4"],
        ["google-antigravity/gemini-3-flash", "google/gemini-3-flash"],
    ])("offers %s for the summarizer but keeps Copilot for the researcher", async (alias, canonical) => {
        const root = makeTempRoot();
        const agentDir = join(root, ".pi", "agent");
        setConfigEnv(root, agentDir);
        mkdirSync(agentDir, { recursive: true });
        const configPath = join(root, ".config", "eidnara", "eidnara.jsonc");
        const copilot = "github-copilot/gpt-5.4";

        const env: SetupEnvironment = {
            detectPiBinary: () => ({ path: join(root, "bin", "pi"), source: "path" }),
            getPiVersion: () => "1.10.0",
            getAvailableModels: () => [copilot, alias],
            paths: {
                getPiAgentConfigDir: () => agentDir,
                getPiUserConfigPath: () => configPath,
                getPiUserExtensionsPath: () => join(agentDir, "settings.json"),
            },
        };
        const prompts = new MockPrompts({ confirms: [true, true] });
        const picks = spyOn(prompts, "selectAutocomplete");

        const code = await runSetup({ prompts, env });

        expect(picks.mock.calls.map(([, choices]) => choices.map(({ value }) => value))).toEqual([
            [alias],
            [copilot, alias],
        ]);
        // The summarizer runs in the daemon and has no such provider either way.
        const says = picks.mock.calls.map(([question]) => question.includes(NO_ANTIGRAVITY));
        expect(says).toEqual([false, alias.startsWith("google-antigravity/")]);
        expect(code).toBe(0);
        const config = parseJsonc(readFileSync(configPath, "utf-8"));
        expect(config).toHaveProperty("history_summarizer", { model: canonical });
        expect(config).toHaveProperty("context_researcher", {
            model: copilot,
            thinking_level: "medium",
        });
        expect(prompts.messages.join("\n")).toContain(
            `ContextResearcher: ${copilot} (thinking: medium)`,
        );
    });

    it.each([
        "openai/gpt-5.4",
        "google-antigravity/gemini-3-flash",
    ])("explains Pi's account choice before a fresh pick and tests the saved lease: %s", async (picked) => {
        const root = makeTempRoot();
        const agentDir = join(root, ".pi", "agent");
        setConfigEnv(root, agentDir);
        mkdirSync(agentDir, { recursive: true });
        const configPath = join(root, "eidnara.jsonc");
        const direct = picked.startsWith("openai/");
        const [, id] = picked.split("/");
        const providers = direct ? ["openai", "openai-codex"] : ["google-antigravity"];
        const env: SetupEnvironment = {
            detectPiBinary: () => ({ path: join(root, "bin", "pi") }),
            getPiVersion: () => "1.10.0",
            // Also exercise free-text entry where Antigravity was not in a returned catalog.
            getAvailableModels: () =>
                direct ? providers.map((provider) => `${provider}/${id}`) : [],
            paths: {
                getPiAgentConfigDir: () => agentDir,
                getPiUserConfigPath: () => configPath,
                getPiUserExtensionsPath: () => join(agentDir, "settings.json"),
            },
        };
        const prompts = new MockPrompts({ confirms: [true, false], texts: [picked] });
        const choose = prompts.selectAutocomplete.bind(prompts);
        spyOn(prompts, "selectAutocomplete").mockImplementation(async (question, options) => {
            const normal = await choose(question, options);
            return question.includes("history_summarizer.model") ? picked : normal;
        });
        expect(await runSetup({ prompts, env })).toBe(0);
        // The question what becomes of the chain, and the one for the model.
        const note = [
            expect.stringContaining(direct ? "ChatGPT login" : "not an Antigravity login"),
        ];
        expect(prompts.summarizerNotesAtQuestion).toEqual([note, note]);
        expect(prompts.summarizerNotesAtQuestion[0]?.[0]).toContain("already queued and due");
        const config = parseJsonc(readFileSync(configPath, "utf-8")) as {
            history_summarizer: { model: string };
        };
        const saved = config.history_summarizer.model;
        expect(saved).toBe(`${direct ? "openai" : "google"}/${id}`);

        const models = new Map(
            providers.map((provider) => [
                provider,
                {
                    provider,
                    id,
                    api: "fixture",
                    maxTokens: 100,
                    contextWindow: 1000,
                },
            ]),
        );
        const credentials = new Map(
            providers.map((provider) => [provider, `fixture for ${provider}`]),
        );
        const authorized: (string | undefined)[] = [];
        const streamed: unknown[][] = [];
        const capture = piMemoryCaptureExecutor({
            model: models.get(providers[0]),
            modelRegistry: {
                find: (provider: string, named: string) =>
                    named === id ? models.get(provider) : undefined,
                getProviderAuth: async (provider: string) => credentials.get(provider),
                getApiKeyAndHeaders: async ({ provider }: { provider: string }) => {
                    const apiKey = credentials.get(provider);
                    authorized.push(apiKey);
                    return { ok: true, apiKey };
                },
                streamSimple: (
                    { provider }: { provider: string },
                    { messages }: { messages: { content: string }[] },
                ) => {
                    streamed.push([provider, messages[0]?.content]);
                    return {
                        async *[Symbol.asyncIterator]() {
                            yield { type: "text_delta", delta: "read" };
                        },
                        result: async () => ({ provider, model: id, stopReason: "stop" }),
                    };
                },
            },
        } as never);
        const outcome = capture(
            {
                model: saved,
                system: "Read captured text",
                prompt: "One queued turn",
                maxOutputTokens: 20,
                maxOutputBytes: 100,
                maxDurationMs: 1_000,
            },
            new AbortController().signal,
        );
        if (direct) {
            expect(await outcome).toEqual({ model: saved, text: "read" });
            expect(authorized).toEqual([credentials.get("openai-codex")]);
            expect(streamed).toEqual([["openai-codex", "One queued turn"]]);
        } else {
            await expect(outcome).rejects.toMatchObject({ code: "provider_unavailable" });
            expect(authorized).toEqual([]);
            expect(streamed).toEqual([]);
        }
    });

    it.each([
        false,
        true,
    ])("holds a summarizer that the daemon cannot call at its question, and goes on with the next (dry run: %p)", async (dryRun) => {
        const root = makeTempRoot();
        const agentDir = join(root, ".pi", "agent");
        setConfigEnv(root, agentDir);
        mkdirSync(agentDir, { recursive: true });
        const settingsPath = join(agentDir, "settings.json");
        const configPath = join(root, "eidnara.jsonc");
        const settings = '{"packages":["npm:one"]}\n';
        const config = '{"history_summarizer":{"module_model":"openai/gpt-5.4"}}\n';
        writeFileSync(settingsPath, settings);
        writeFileSync(configPath, config);

        const copilot = "github-copilot/gpt-5.4";
        const env: SetupEnvironment = {
            detectPiBinary: () => ({ path: join(root, "bin", "pi") }),
            getPiVersion: () => "1.10.0",
            getAvailableModels: () => [copilot],
            paths: {
                getPiAgentConfigDir: () => agentDir,
                getPiUserConfigPath: () => configPath,
                getPiUserExtensionsPath: () => settingsPath,
            },
        };
        /** Types one name behind the other until the question takes one. */
        class TypingPrompts extends MockPrompts {
            readonly refused: string[] = [];
            override async text(
                _message: string,
                { validate }: { validate?: (value: string) => string | undefined } = {},
            ): Promise<string> {
                for (const typed of [
                    copilot,
                    "claude/haiku-4-5",
                    "Anthropic/Claude-Haiku-4-5",
                    '"anthropic/claude-haiku-4-5"',
                    " openai-codex/gpt-5.5 ",
                ]) {
                    const why = validate?.(typed);
                    if (why === undefined) return typed;
                    this.refused.push(why);
                }
                throw new Error("every name was refused");
            }
        }
        const prompts = new TypingPrompts({ confirms: [true, false] });
        prompts.summarizer = "model";

        expect(await runSetup({ prompts, env, dryRun })).toBe(0);
        expect(prompts.refused).toHaveLength(4);
        expect(new Set(prompts.refused)).toEqual(
            new Set([
                "The daemon calls models of these providers alone: anthropic, google, openai, amazon-bedrock. Write one of them ahead of the slash, in small letters and without quotes",
            ]),
        );
        expect(prompts.messages).toContain("success:HistorySummarizer: openai/gpt-5.5");
        if (dryRun) {
            expect(readFileSync(settingsPath, "utf-8")).toBe(settings);
            expect(readFileSync(configPath, "utf-8")).toBe(config);
        } else expect(readFileSync(configPath, "utf-8")).toContain('"openai/gpt-5.5"');
    });

    it.each([
        ["on", {}],
        // The loaders refuse such a file and give no chain for it.
        ["on beside a key that nobody knows", {}, { langauge: "fr" }],
        ["on with a model that Pi lists in a spelling of its own", { model: "openai/gpt-5.5" }],
        // Pi has the two as two providers, and lists the other one.
        ["on by a provider of Pi alone", { model: "google-antigravity/gemini-3-flash" }],
        ["on with a disable of false", { disable: false }],
        ["on with a level by reference", { thinking_level: "{env:RESEARCH_LEVEL}" }],
        ["on with a model by reference", { model: "{env:RESEARCH_MODEL}" }],
        ["on without a model", { model: undefined }],
        ["on without a level that Copilot asks for", { model: COPILOT, thinking_level: undefined }],
        ["off", { disable: true }],
        ["off in the old spelling", { enabled: false }],
        ["off in a wrong form", { disable: "true" }],
    ])("a run by Enter leaves the file of a chain and a researcher that is %s", async (_state, own, more = {}) => {
        const root = makeTempRoot();
        const agentDir = join(root, ".pi", "agent");
        setConfigEnv(root, agentDir);
        mkdirSync(agentDir, { recursive: true });
        const configPath = join(root, "eidnara.jsonc");
        const saved = {
            $schema: "https://example.test/eidnara.schema.json",
            history_summarizer: {
                model: "openai/gpt-5.6",
                fallback_models: ["google/gemini-3.5-flash"],
                module_model: "openai/gpt-5.6-mini",
            },
            context_researcher: {
                model: "openai/gpt-5.4",
                thinking_level: "high",
                timeout_ms: 42_000,
                ...own,
            },
            memory: { pasted_text: { enabled: true } },
            ...more,
        };
        // Tabs and a comment: a file that is only written anew would lose the first.
        const text = `// mine\n${JSON.stringify(saved, null, "\t")}\n`;
        writeFileSync(configPath, text);
        const { ino } = statSync(configPath);
        const env: SetupEnvironment = {
            detectPiBinary: () => ({ path: join(root, "bin", "pi") }),
            getPiVersion: () => "1.10.0",
            getAvailableModels: () => [
                "anthropic/claude-haiku-4-5",
                "google/gemini-3-flash",
                "openai-codex/gpt-5.5",
            ],
            paths: {
                getPiAgentConfigDir: () => agentDir,
                getPiUserConfigPath: () => configPath,
                getPiUserExtensionsPath: () => join(agentDir, "settings.json"),
            },
        };
        const prompts = new EnterPrompts();
        const picks = spyOn(prompts, "selectAutocomplete");

        expect(await runSetup({ prompts, env })).toBe(0);
        expect(prompts.summarizerNotesAtQuestion).toEqual([
            [expect.stringContaining("already queued and due")],
        ]);
        expect(prompts.summarizerNotesAtQuestion[0]?.[0]).toContain("ChatGPT login");

        // The list has no model of that provider, so the one of the file alone brings the clause.
        const standing = String(saved.context_researcher.model);
        const says = picks.mock.calls.some(([question]) => question.includes(NO_ANTIGRAVITY));
        expect(says).toBe(standing.startsWith("google-antigravity/"));
        const written = readFileSync(configPath, "utf-8");
        if ("enabled" in own || own.disable === "true") {
            // Setup takes the old key out and writes the value in its right form, and the no stays.
            const { enabled: _old, ...rest } = { enabled: false, ...saved.context_researcher };
            const context_researcher = { ...rest, disable: true };
            const values = JSON.parse(JSON.stringify(parseJsonc(written)));
            expect(values).toEqual({ ...saved, context_researcher });
        } else {
            expect(written).toBe(text);
            // A write goes to a sibling that is renamed over the file.
            expect(statSync(configPath).ino).toBe(ino);
            expect(prompts.messages.join("\n")).not.toContain("Config written");
        }
        expect(prompts.messages.join("\n")).toContain("HistorySummarizer: existing chain kept");
        const levelless = `context_researcher runs ${COPILOT} without a thinking level, `;
        const asks = prompts.messages.filter((message) => message.includes(levelless));
        expect(asks).toHaveLength(standing === COPILOT ? 1 : 0);
    });

    it.each([
        ["google/gemini-3-flash", "google-antigravity/gemini-3-flash", undefined],
        ["google-antigravity/gemini-3-flash", "google/gemini-3-flash", undefined],
        ["openai/gpt-5.5", "openai-codex/gpt-5.5", "openai/gpt-5.5"],
        [undefined, "openai-codex/gpt-5.5", "openai/gpt-5.5"],
    ])("a researcher on %s that the user changes to %s is stored so that Pi runs that one", async (standing, picked, stored = picked) => {
        const root = makeTempRoot();
        const agentDir = join(root, ".pi", "agent");
        setConfigEnv(root, agentDir);
        const configPath = join(root, "eidnara.jsonc");
        writeFileSync(
            configPath,
            JSON.stringify({
                history_summarizer: { model: "openai/gpt-5.6" },
                context_researcher: { model: standing, timeout_ms: 42_000 },
            }),
        );
        const env: SetupEnvironment = {
            detectPiBinary: () => ({ path: join(root, "bin", "pi") }),
            getPiVersion: () => "1.10.0",
            getAvailableModels: () => [
                "google-antigravity/gemini-3-flash",
                "google/gemini-3-flash",
                "openai-codex/gpt-5.5",
            ],
            paths: {
                getPiAgentConfigDir: () => agentDir,
                getPiUserConfigPath: () => configPath,
                getPiUserExtensionsPath: () => join(agentDir, "settings.json"),
            },
        };
        // Pi is not configured, a block without a model is to change, and the researcher is on.
        const confirms = [false, ...(standing === undefined ? [true] : []), true];
        const prompts = new MockPrompts({ confirms });
        prompts.selectAutocomplete = async () => picked;

        expect(await runSetup({ prompts, env })).toBe(0);

        expect(parseJsonc(readFileSync(configPath, "utf-8"))).toHaveProperty("context_researcher", {
            model: stored,
            timeout_ms: 42_000,
        });
    });

    it("says of a researcher that is typed that OpenCode has no google-antigravity provider, and stores that one", async () => {
        const root = makeTempRoot();
        const agentDir = join(root, ".pi", "agent");
        setConfigEnv(root, agentDir);
        const configPath = join(root, "eidnara.jsonc");
        const env: SetupEnvironment = {
            detectPiBinary: () => ({ path: join(root, "bin", "pi") }),
            getPiVersion: () => "1.10.0",
            getAvailableModels: () => [],
            paths: {
                getPiAgentConfigDir: () => agentDir,
                getPiUserConfigPath: () => configPath,
                getPiUserExtensionsPath: () => join(agentDir, "settings.json"),
            },
        };
        const picked = "google-antigravity/gemini-3-flash";
        const texts = ["anthropic/claude-haiku-4-5", picked];
        // The confirmations are configurePi=false and context_researcherEnabled=true.
        const prompts = new MockPrompts({ confirms: [false, true], texts });
        const typed = spyOn(prompts, "text");

        expect(await runSetup({ prompts, env })).toBe(0);

        const says = typed.mock.calls.map(([question]) => question.includes(NO_ANTIGRAVITY));
        expect(says).toEqual([false, true]);
        expect(parseJsonc(readFileSync(configPath, "utf-8"))).toHaveProperty("context_researcher", {
            model: picked,
        });
    });

    it.each([
        ["U+2028", "\u2028"],
        ["U+2029", "\u2029"],
    ])("takes no consent from a comment that holds %s, and asks nothing about such a file", async (_name, end) => {
        const root = makeTempRoot();
        const agentDir = join(root, ".pi", "agent");
        setConfigEnv(root, agentDir);
        mkdirSync(agentDir, { recursive: true });
        const configPath = join(root, "eidnara.jsonc");
        // Without a $schema each run of setup would write the file anew.
        const text = `{\n  "language": "fr" // later:${end}, "memory": { "pasted_text": { "enabled": true } }\n}\n`;
        writeFileSync(configPath, text);
        const env: SetupEnvironment = {
            detectPiBinary: () => ({ path: join(root, "bin", "pi") }),
            // An old Pi has a question of its own ahead of the others.
            getPiVersion: () => "1.0.0",
            getAvailableModels: () => ["anthropic/claude-haiku-4-5"],
            paths: {
                getPiAgentConfigDir: () => agentDir,
                getPiUserConfigPath: () => configPath,
                getPiUserExtensionsPath: () => join(agentDir, "settings.json"),
            },
        };
        const prompts = new MockPrompts({ confirms: [] });

        expect(await runSetup({ prompts, env })).toBe(1);

        const log = prompts.messages.join("\n");
        expect(log).toContain("behind U+2028 or U+2029, which the daemon takes for comment");
        expect(log).not.toContain("Pasted blocks:");
        expect(prompts.asked).toEqual([]);
        expect(readFileSync(configPath, "utf-8")).toBe(text);
        expect(parseConfigJsonc<object>(text)).toEqual({ language: "fr" });
        expect(existsSync(join(agentDir, "settings.json"))).toBe(false);
    });

    it.each([
        ["Enter alone", undefined, {}, {}],
        [
            "Enter alone, with the summarizer turned off",
            undefined,
            { model: "openai/gpt-6", disable: true },
            { model: "openai/gpt-6", disable: true },
        ],
        [
            "No summarizer",
            "remove",
            {
                model: "openai/gpt-6",
                fallback_models: ["openai/gpt-6-mini"],
                module_model: "openai/gpt-6",
                module_fallback_models: "openai/gpt-6-mini",
                variant: "high",
            },
            { variant: "high" },
        ],
    ] as const)("names no summarizer model by %s, and says what waits then", async (_name, answer, block, written) => {
        const root = makeTempRoot();
        const agentDir = join(root, ".pi", "agent");
        setConfigEnv(root, agentDir);
        const configPath = join(root, ".config", "eidnara", "eidnara.jsonc");
        mkdirSync(dirname(configPath), { recursive: true });
        mkdirSync(agentDir, { recursive: true });
        writeFileSync(configPath, JSON.stringify({ history_summarizer: block }));
        const env: SetupEnvironment = {
            detectPiBinary: () => ({ path: join(root, "bin", "pi") }),
            getPiVersion: () => "1.10.0",
            getAvailableModels: () => ["anthropic/claude-haiku-4-5", "openai/gpt-6"],
            paths: {
                getPiAgentConfigDir: () => agentDir,
                getPiUserConfigPath: () => configPath,
                getPiUserExtensionsPath: () => join(agentDir, "settings.json"),
            },
        };
        const run = async (dryRun: boolean) => {
            const prompts =
                answer === undefined
                    ? new EnterPrompts()
                    : new MockPrompts({ confirms: [false, false] });
            prompts.summarizer = answer;
            expect(await runSetup({ prompts, env, dryRun })).toBe(0);
            expect(prompts.messages).toContainEqual(
                expect.stringMatching(
                    /^warn:The proposed user configuration .* memory extraction waits\. A message that waits can be dropped once it has waited more than seven days and you have worked in its project with its harness for an hour, and once it has waited more than 30 days in any case; memories already saved are unaffected\.$/,
                ),
            );
            return prompts;
        };
        await run(true);
        const prompts = await run(false);

        const config = parseJsonc(readFileSync(configPath, "utf-8"));
        expect(config.history_summarizer).toEqual(written);
        const said = prompts.messages.join("\n");
        expect(said).not.toContain("existing chain kept");
        expect(said.includes("it takes out history_summarizer.module_model and ")).toBe(
            answer === "remove",
        );
        // What is missing is the last line of all, behind the one that ends each run.
        const again = 'run this again and choose "Choose a summarizer model".';
        const none =
            "Eidnara makes no summaries, and memory capture makes no memories. What is said until then waits in Eidnara's store, except in a project whose own file turns memory capture off. With memory.auto_capture set to false, no new message waits.";
        expect(prompts.messages.slice(-2)).toEqual([
            "message:Start a Pi session",
            answer === undefined && "disable" in block
                ? `outro:history_summarizer.disable is true: ${none} To have them, take that key out of the file, or ${again}`
                : `outro:No summarizer model is named: ${none} To name one, ${again}`,
        ]);
        expect(prompts.asked.some((message) => message.startsWith("Keep pasted blocks"))).toBe(
            false,
        );
    });

    it("says ahead of its last line that this shell has no key for the model that was chosen", async () => {
        const root = makeTempRoot();
        const agentDir = join(root, ".pi", "agent");
        setConfigEnv(root, agentDir);
        mkdirSync(join(root, ".config", "eidnara"), { recursive: true });
        mkdirSync(agentDir, { recursive: true });
        const env: SetupEnvironment = {
            detectPiBinary: () => ({ path: join(root, "bin", "pi") }),
            getPiVersion: () => "1.10.0",
            getAvailableModels: () => ["anthropic/claude-haiku-4-5"],
            paths: {
                getPiAgentConfigDir: () => agentDir,
                getPiUserConfigPath: () => join(root, ".config", "eidnara", "eidnara.jsonc"),
                getPiUserExtensionsPath: () => join(agentDir, "settings.json"),
            },
        };
        const before = process.env.ANTHROPIC_API_KEY;
        const last = async (key: string | undefined) => {
            if (key === undefined) delete process.env.ANTHROPIC_API_KEY;
            else process.env.ANTHROPIC_API_KEY = key;
            const prompts = new MockPrompts({ confirms: [false, false] });
            prompts.summarizer = "model";
            expect(await runSetup({ prompts, env, dryRun: true })).toBe(0);
            return prompts.messages.slice(-2);
        };
        try {
            const [notice, closing] = await last(undefined);
            expect(notice).toStartWith(
                "warn:This shell has no ANTHROPIC_API_KEY. The daemon asks anthropic/claude-haiku-4-5 ",
            );
            expect(closing).toStartWith("outro:");
            expect((await last("a-key")).join("\n")).not.toContain("This shell has no");
        } finally {
            if (before === undefined) delete process.env.ANTHROPIC_API_KEY;
            else process.env.ANTHROPIC_API_KEY = before;
        }
    });

    it("says nothing of a missing model where one stands, also in a file that does not load", async () => {
        const root = makeTempRoot();
        const agentDir = join(root, ".pi", "agent");
        setConfigEnv(root, agentDir);
        const configPath = join(root, ".config", "eidnara", "eidnara.jsonc");
        mkdirSync(dirname(configPath), { recursive: true });
        mkdirSync(agentDir, { recursive: true });
        const env: SetupEnvironment = {
            detectPiBinary: () => ({ path: join(root, "bin", "pi") }),
            getPiVersion: () => "1.10.0",
            getAvailableModels: () => ["anthropic/claude-haiku-4-5"],
            paths: {
                getPiAgentConfigDir: () => agentDir,
                getPiUserConfigPath: () => configPath,
                getPiUserExtensionsPath: () => join(agentDir, "settings.json"),
            },
        };
        const named = { history_summarizer: { model: "openai/gpt-6" } };
        for (const document of [named, { ...named, future_option: 1 }, { enabled: false }]) {
            writeFileSync(configPath, JSON.stringify(document));
            const prompts = new EnterPrompts();

            expect(await runSetup({ prompts, env })).toBe(0);

            expect(prompts.messages.at(-1)).toBe("outro:Start a Pi session");
            expect(prompts.messages.join("\n")).not.toContain("names no summarizer model");
        }
    });

    it("says that OpenCode needs its setup too where the first summarizer meets OpenCode's own compaction", async () => {
        const root = makeTempRoot();
        const agentDir = join(root, ".pi", "agent");
        setConfigEnv(root, agentDir);
        const openCode = join(root, ".config", "opencode");
        const project = join(root, "project");
        for (const dir of [agentDir, openCode, project]) mkdirSync(dir, { recursive: true });
        const env: SetupEnvironment = {
            detectPiBinary: () => ({ path: join(root, "bin", "pi") }),
            getPiVersion: () => "1.10.0",
            getAvailableModels: () => ["anthropic/claude-haiku-4-5"],
            paths: {
                getPiAgentConfigDir: () => agentDir,
                getPiUserConfigPath: getSharedUserConfigPath,
                getPiUserExtensionsPath: () => join(agentDir, "settings.json"),
            },
        };
        const entry = [installedPluginEntry()];
        const config = join(root, ".config", "eidnara", "eidnara.jsonc");
        mkdirSync(dirname(config), { recursive: true });
        const user = { plugin: entry, compaction: { auto: true } };
        const run = async (
            {
                openCodeUser = user,
                openCodeProject = {},
                eidnara = {},
                summarizer,
            }: {
                openCodeUser?: object;
                openCodeProject?: object;
                eidnara?: object;
                summarizer?: "remove";
            },
            dryRun = false,
            savedMeanwhile?: object,
        ) => {
            const files = [
                [join(openCode, "opencode.json"), JSON.stringify(openCodeUser)],
                [join(project, "opencode.json"), JSON.stringify(openCodeProject)],
            ] as const;
            for (const [path, text] of files) writeFileSync(path, text);
            writeFileSync(config, JSON.stringify(eidnara));
            const prompts = new MockPrompts({ confirms: [false, false] });
            prompts.summarizer = summarizer;
            // Behind the moment at which setup has taken the file.
            prompts.beforeConfirm = (message) => {
                if (savedMeanwhile && message.startsWith("Enable context_researcher"))
                    writeFileSync(config, JSON.stringify(savedMeanwhile));
            };
            expect(await runSetup({ prompts, env, dryRun })).toBe(0);
            for (const [path, text] of files) expect(readFileSync(path, "utf-8")).toBe(text);
            return prompts.messages.join("\n").includes("eidnara setup --harness opencode");
        };
        // The test preload names a config directory of OpenCode's, which would hide the one of this home.
        const names = [
            "OPENCODE_CONFIG_DIR",
            "OPENCODE_CONFIG",
            "OPENCODE_CONFIG_CONTENT",
            "OPENCODE_DISABLE_AUTOCOMPACT",
            "OPENCODE_DISABLE_PROJECT_CONFIG",
        ];
        const saved = names.map((name) => [name, process.env[name]] as const);
        for (const name of names) delete process.env[name];
        const originalCwd = process.cwd();
        process.chdir(project);
        try {
            expect(await run({})).toBe(true);
            expect(await run({ openCodeUser: { ...user, compaction: { auto: false } } })).toBe(
                false,
            );
            expect(await run({ openCodeUser: { ...user, plugin: [] } })).toBe(false);
            // The last chain goes: OpenCode compacts by itself, or its setup had turned that off and nothing does.
            const last = {
                eidnara: { history_summarizer: { model: "anthropic/claude-haiku-4-5" } },
                summarizer: "remove",
            } as const;
            expect(await run(last)).toBe(false);
            const off = { openCodeUser: { ...user, compaction: { auto: false } } };
            expect(await run({ ...last, ...off })).toBe(true);
            expect(await run({ ...off, summarizer: "remove" })).toBe(false);
            // A block that names no model is no chain, so this one is the first.
            expect(await run({ eidnara: { history_summarizer: { variant: "high" } } })).toBe(true);
            // Registered by the project alone, as OpenCode loads it too.
            const elsewhere = {
                openCodeUser: { ...user, plugin: [] },
                openCodeProject: { plugin: entry },
            };
            expect(await run(elsewhere)).toBe(true);
            // Beside a project file that does not load, the setup for OpenCode would stop too.
            const own = join(project, ".eidnara");
            mkdirSync(own);
            writeFileSync(join(own, "eidnara.jsonc"), '{ "compaction": { "bogus": true } }');
            expect(await run(elsewhere)).toBe(false);
            // From a subdirectory both go by the file at the checkout's root.
            const sub = join(project, "sub");
            for (const dir of [join(project, ".git"), sub]) mkdirSync(dir);
            process.chdir(sub);
            expect(await run({})).toBe(false);
            rmSync(own, { recursive: true });
            expect(await run({})).toBe(true);
            process.chdir(project);
            // Setup takes the old key out. Any other unknown key stays, and the file does not load.
            expect(await run({ eidnara: { context_researcher: { enabled: false } } })).toBe(true);
            expect(await run({ eidnara: { future_option: 1 } })).toBe(false);
            expect(await run({ eidnara: { enabled: false } })).toBe(false);
            const model = "anthropic/claude-haiku-4-5";
            expect(await run({ eidnara: { history_summarizer: { model } } })).toBe(false);
            expect(await run({}, true)).toBe(false);
            // The user saves a chain of their own while a dry run asks.
            expect(await run({}, true, { history_summarizer: { model } })).toBe(false);
        } finally {
            process.chdir(originalCwd);
            for (const [name, value] of saved)
                if (value === undefined) delete process.env[name];
                else process.env[name] = value;
        }
    });

    // Rejects a setup that asks for answers no reader would read, and one that stops behind the registration.
    it.each([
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
    ])("stops ahead of any question or write under a home that no reader reads, %s", async (home, stands, why) => {
        const root = makeTempRoot();
        const agentDir = join(root, ".pi", "agent");
        setConfigEnv(root, agentDir);
        const file = join(root, stands, "eidnara", "eidnara.jsonc");
        mkdirSync(dirname(file), { recursive: true });
        writeFileSync(file, '{ "memory": { "enabled": true } }');
        process.env.XDG_CONFIG_HOME = `${root}/${home}`;
        const before = readdirSync(root, { recursive: true }).sort();
        const env: SetupEnvironment = {
            detectPiBinary: () => ({ path: join(root, "bin", "pi"), source: "path" }),
            getPiVersion: () => "1.10.0",
            getAvailableModels: () => ["anthropic/claude-haiku-4-5"],
            paths: {
                getPiAgentConfigDir: () => agentDir,
                getPiUserConfigPath: getSharedUserConfigPath,
                getPiUserExtensionsPath: () => join(agentDir, "settings.json"),
            },
        };
        const prompts = new EnterPrompts();

        expect(await runSetup({ prompts, env })).toBe(1);

        expect(prompts.asked).toEqual([]);
        expect(prompts.messages.slice(-2)).toEqual([
            `error:Eidnara did not read your configuration: ${why}`,
            "outro:Setup stopped: put the user configuration right as said above and rerun setup.",
        ]);
        expect(readdirSync(root, { recursive: true }).sort()).toEqual(before);
        expect(readFileSync(file, "utf-8")).toBe('{ "memory": { "enabled": true } }');
    });

    it("updates an existing eidnara.json instead of shadowing it with a new eidnara.jsonc", async () => {
        const root = makeTempRoot();
        const agentDir = join(root, ".pi", "agent");
        setConfigEnv(root, agentDir);
        mkdirSync(agentDir, { recursive: true });
        const configDir = join(root, ".config", "eidnara");
        mkdirSync(configDir, { recursive: true });
        writeFileSync(join(configDir, "eidnara.json"), JSON.stringify({ language: "de" }));

        const env: SetupEnvironment = {
            detectPiBinary: () => ({ path: join(root, "bin", "pi"), source: "path" }),
            getPiVersion: () => "1.10.0",
            getAvailableModels: () => ["anthropic/claude-haiku-4-5"],
            paths: {
                getPiAgentConfigDir: () => agentDir,
                getPiUserConfigPath: getSharedUserConfigPath,
                getPiUserExtensionsPath: () => join(agentDir, "settings.json"),
            },
        };
        const prompts = new MockPrompts({ confirms: [true, false] });

        const code = await runSetup({ prompts, env });

        expect(code).toBe(0);
        expect(existsSync(join(configDir, "eidnara.jsonc"))).toBe(false);
        const config = parseJsonc(readFileSync(join(configDir, "eidnara.json"), "utf-8")) as {
            language?: string;
            history_summarizer?: { model?: string };
        };
        expect(config.language).toBe("de");
        expect(config.history_summarizer?.model).toBe("anthropic/claude-haiku-4-5");
    });

    it("writes Pi settings and eidnara config with mocked prompts", async () => {
        const root = makeTempRoot();
        const agentDir = join(root, ".pi", "agent");
        setConfigEnv(root, agentDir);
        mkdirSync(agentDir, { recursive: true });

        const env: SetupEnvironment = {
            detectPiBinary: () => ({ path: join(root, "bin", "pi"), source: "path" }),
            getPiVersion: () => "1.10.0",
            getAvailableModels: () => [
                "anthropic/claude-haiku-4-5",
                "anthropic/claude-sonnet-4-6",
                "github-copilot/gemini-3-flash-preview",
            ],
            paths: {
                getPiAgentConfigDir: () => agentDir,
                getPiUserConfigPath: () => join(root, ".config", "eidnara", "eidnara.jsonc"),
                getPiUserExtensionsPath: () => join(agentDir, "settings.json"),
            },
        };
        // MockPrompts consumes confirmations as configurePi=true and context_researcherEnabled=false.
        const prompts = new MockPrompts({ confirms: [true, false] });

        const code = await runSetup({ prompts, env });

        expect(code).toBe(0);
        expect(fetchCalls).toEqual([]);
        const settingsPath = join(agentDir, "settings.json");
        const configPath = join(root, ".config", "eidnara", "eidnara.jsonc");
        expect(existsSync(settingsPath)).toBe(true);
        expect(existsSync(configPath)).toBe(true);

        const settings = parseJsonc(readFileSync(settingsPath, "utf-8")) as {
            packages?: string[];
        };
        expect(settings.packages).toContain(installedPiPackage());

        const config = parseJsonc(readFileSync(configPath, "utf-8")) as {
            history_summarizer?: { model?: string; thinking_level?: string };
            context_researcher?: { enabled?: boolean; disable?: boolean };
        };
        // The picker sorts the daemon-supported models alphabetically.
        expect(config.history_summarizer?.model).toBe("anthropic/claude-haiku-4-5");
        expect(config.history_summarizer?.thinking_level).toBeUndefined();
        expect(config.context_researcher?.disable).toBe(true);
        expect(config.context_researcher).not.toHaveProperty("enabled");
    });

    it("does not end by sending the user to /eidnara-aug when it left the researcher off", async () => {
        const root = makeTempRoot();
        const agentDir = join(root, ".pi", "agent");
        setConfigEnv(root, agentDir);
        mkdirSync(agentDir, { recursive: true });
        const env: SetupEnvironment = {
            detectPiBinary: () => ({ path: join(root, "bin", "pi"), source: "path" }),
            getPiVersion: () => "1.10.0",
            getAvailableModels: () => ["anthropic/claude-haiku-4-5"],
            paths: {
                getPiAgentConfigDir: () => agentDir,
                getPiUserConfigPath: () => join(root, ".config", "eidnara", "eidnara.jsonc"),
                getPiUserExtensionsPath: () => join(agentDir, "settings.json"),
            },
        };
        const prompts = new MockPrompts({ confirms: [true, false] });

        expect(await runSetup({ prompts, env })).toBe(0);

        expect(prompts.messages.join("\n")).toContain("ContextResearcher: disabled");
        // The command answers "ContextResearcher is off, since …" for a researcher that is off.
        const closing = prompts.messages.filter((message) => message.startsWith("outro:"));
        expect(closing.join("\n")).not.toContain("/eidnara-aug");
    });

    /** Setup over the user's file as `config` has it. */
    function setupOver(config: unknown) {
        const root = makeTempRoot();
        const agentDir = join(root, ".pi", "agent");
        setConfigEnv(root, agentDir);
        mkdirSync(agentDir, { recursive: true });
        const configPath = join(root, "own\u001b[2K", "eidnara.jsonc");
        mkdirSync(dirname(configPath));
        const text = JSON.stringify(config);
        writeFileSync(configPath, text);
        const env: SetupEnvironment = {
            detectPiBinary: () => ({ path: join(root, "bin", "pi") }),
            getPiVersion: () => "1.10.0",
            getAvailableModels: () => ["anthropic/claude-haiku-4-5"],
            paths: {
                getPiAgentConfigDir: () => agentDir,
                getPiUserConfigPath: () => configPath,
                getPiUserExtensionsPath: () => join(agentDir, "settings.json"),
            },
        };
        return { env, configPath, text };
    }

    it.each([
        [
            "turns off",
            { context_researcher: { model: "anthropic/claude-haiku-4-5" } },
            [false],
            "disabled",
            "",
        ],
        [
            "keeps without a model",
            { context_researcher: {} },
            [false],
            "kept as it stands, without a model",
            "",
        ],
        [
            "keeps",
            { context_researcher: { model: "anthropic/claude-haiku-4-5" } },
            [true],
            "kept as it stands (anthropic/claude-haiku-4-5)",
            " and try /eidnara-aug",
        ],
        [
            "keeps while Eidnara is off",
            { enabled: false, context_researcher: { model: "anthropic/claude-haiku-4-5" } },
            [true],
            "kept as it stands (anthropic/claude-haiku-4-5)",
            "",
        ],
        [
            "keeps while memory is off",
            {
                memory: { enabled: false },
                context_researcher: { model: "anthropic/claude-haiku-4-5" },
            },
            [true],
            "kept as it stands (anthropic/claude-haiku-4-5)",
            " and try /eidnara-aug",
        ],
        [
            "turns on while Eidnara is off",
            { enabled: false, context_researcher: { disable: true } },
            [true],
            "anthropic/claude-haiku-4-5",
            "",
        ],
        [
            "turns on",
            { context_researcher: { disable: true } },
            [true],
            "anthropic/claude-haiku-4-5",
            " and try /eidnara-aug",
        ],
    ])("names /eidnara-aug last where it can run: a researcher that setup %s", async (_what, config, answers, said, pointer) => {
        const { env } = setupOver(config);
        const prompts = new MockPrompts({ confirms: [true, ...answers] });
        expect(await runSetup({ prompts, env })).toBe(0);
        expect(prompts.messages.join("\n")).toContain(`ContextResearcher: ${said}`);
        expect(prompts.messages.at(-1)).toBe(`outro:Start a Pi session${pointer}`);
    });

    // Rejects a condition that leaves out a switch, one that asks the text of the file for a switch, one that asks the load for `enabled`, and one that passes over the loader's no to a key that it does not know.
    it.each([
        ["memory.enabled is false", { memory: { enabled: false } }],
        ["memory.auto_promote is false", { memory: { auto_promote: false } }],
        ["memory.auto_capture is false", { memory: { auto_capture: false } }],
        ["memory.auto_capture is written as text", { memory: { auto_capture: "false" } }],
        ["enabled is written as text", { enabled: "false" }],
        ["enabled is null", { enabled: null }],
        ["Pi does not start with the file", { memory: { auto_captur: false } }],
    ])("promises no wait where %s", async (_what, config) => {
        const { env } = setupOver(config);
        const prompts = new EnterPrompts();
        expect(await runSetup({ prompts, env })).toBe(0);
        expect(prompts.messages.at(-1)).toBe(
            'outro:No summarizer model is named: Eidnara makes no summaries, and memory capture makes no memories. To name one, run this again and choose "Choose a summarizer model".',
        );
    });

    // Rejects a line that goes by the warning ahead of it, which says nothing of a refused file that Pi starts with, one that loads the file as it stood ahead of the answers or stands on the disk, and one that takes a name for a refusal.
    it.each([
        ["is refused for its fold settings alone", { compaction: { enabled: "false" } }, false],
        ["is put right by the answers", { context_researcher: { enabled: false } }, false],
        ["names a person", { principal: "ann" }, false],
        ["is not written yet, in a dry run", undefined, true],
    ])("says what waits where the file %s", async (_what, config, dryRun) => {
        const { env, configPath } = setupOver(config ?? {});
        if (config === undefined) rmSync(configPath);
        const prompts = new EnterPrompts();
        expect(await runSetup({ prompts, env, dryRun })).toBe(0);
        expect(prompts.messages.at(-1)).toBe(
            'outro:No summarizer model is named: Eidnara makes no summaries, and memory capture makes no memories. What is said until then waits in Eidnara\'s store, except in a project whose own file turns memory capture off. With memory.auto_capture set to false, no new message waits. To name one, run this again and choose "Choose a summarizer model".',
        );
    });

    it("names the keys of the module's chain that it takes out of the user's file", async () => {
        const fallback = { fallback_models: ["openai/gpt-5.6"] };
        const module_model = "google/gemini-3.5-pro";
        const module_fallback_models = ["google/gemini-3.5-flash"];
        const run = async (block: object, dryRun: boolean) => {
            const { env, configPath, text } = setupOver({ history_summarizer: block });
            const prompts = new MockPrompts({ confirms: [true, false] });
            prompts.summarizer = "model";
            expect(await runSetup({ prompts, env, dryRun })).toBe(0);
            const lines = prompts.messages
                .filter((line) => line.includes("your answer on the summarizer"))
                .map((line) => line.replace(configPath.replace("\u001b", "\\u001b"), "<file>"));
            const after = readFileSync(configPath, "utf-8");
            return { lines, after, text };
        };
        const one =
            "warn:When setup writes <file>, it takes out history_summarizer.module_model, by your answer on the summarizer.";
        const real = await run({ ...fallback, module_model }, false);
        expect(real.lines).toEqual([one]);
        expect(parseJsonc(real.after)).toHaveProperty("history_summarizer", {
            ...fallback,
            model: "anthropic/claude-haiku-4-5",
        });
        const dry = await run({ ...fallback, module_model }, true);
        expect(dry.lines).toEqual([one]);
        expect(dry.after).toBe(dry.text);
        const both = await run({ module_model, module_fallback_models }, false);
        expect(both.lines).toEqual([
            "warn:When setup writes <file>, it takes out history_summarizer.module_model and history_summarizer.module_fallback_models, by your answer on the summarizer.",
        ]);
        const alone = await run({ ...fallback, module_fallback_models }, false);
        expect(alone.lines).toEqual([one.replace("module_model", "module_fallback_models")]);
        expect(alone.after).not.toContain("module_fallback_models");
        // A key that holds null is in the file as well, and setup took it out before it said so.
        const empty = await run({ ...fallback, module_model: null }, false);
        expect(empty.lines).toEqual([one]);
        expect(empty.after).not.toContain("module_model");
        expect((await run({ ...fallback, model: "openai/gpt-5.5" }, false)).lines).toEqual([]);
    });

    it("refuses a malformed target during a dry run, matching a real run", async () => {
        const root = makeTempRoot();
        const agentDir = join(root, ".pi", "agent");
        setConfigEnv(root, agentDir);
        mkdirSync(agentDir, { recursive: true });
        writeFileSync(join(agentDir, "settings.json"), "{ malformed");
        const env: SetupEnvironment = {
            detectPiBinary: () => ({ path: "/usr/local/bin/pi", source: "path" }),
            getPiVersion: () => "1.10.0",
            getAvailableModels: () => ["anthropic/claude-haiku-4-5"],
            paths: {
                getPiAgentConfigDir: () => agentDir,
                getPiUserConfigPath: () => join(root, ".config", "eidnara", "eidnara.jsonc"),
                getPiUserExtensionsPath: () => join(agentDir, "settings.json"),
            },
        };
        // `true` accepts host registration, which makes settings.json a target.
        const prompts = new MockPrompts({ confirms: [true] });

        const code = await runSetup({ prompts, env, dryRun: true });

        expect(code).toBe(1);
        expect(prompts.messages.join("\n")).toContain("Refusing to overwrite unparseable config");
        expect(readFileSync(join(agentDir, "settings.json"), "utf-8")).toBe("{ malformed");
    });

    it("exits gracefully without writing files when Pi is missing", async () => {
        const root = makeTempRoot();
        const agentDir = join(root, ".pi", "agent");
        setConfigEnv(root, agentDir);
        const env: SetupEnvironment = {
            detectPiBinary: () => null,
            getPiVersion: () => null,
            getAvailableModels: () => [],
            paths: {
                getPiAgentConfigDir: () => agentDir,
                getPiUserConfigPath: () => join(root, ".config", "eidnara", "eidnara.jsonc"),
                getPiUserExtensionsPath: () => join(agentDir, "settings.json"),
            },
        };
        const prompts = new MockPrompts({ confirms: [] });

        const code = await runSetup({ prompts, env });

        expect(code).toBe(1);
        expect(existsSync(agentDir)).toBe(false);
        expect(prompts.messages.join("\n")).toContain("Pi not found");
    });

    it.each([
        {
            label: "Pi version is below 1.8.0",
            version: "0.69.0",
            message: "Pi 0.69.0 is older than the required 1.8.0",
            forbidden: null,
        },
        {
            label: "Pi reports no version",
            version: null,
            message: "Pi did not report a version, so the required 1.8.0 cannot be verified",
            forbidden: null,
        },
        {
            label: "Pi prints a wrapper warning that quotes npm 10.0.0 before its own 0.70.0",
            version: "warning: npm 10.0.0 is out of date\n0.70.0 (pi, unofficial build)",
            message: "Pi did not report a version, so the required 1.8.0 cannot be verified",
            forbidden: "10.0.0",
        },
    ])("warns and exits without writing when $label and the user declines", async ({
        version,
        message,
        forbidden,
    }) => {
        const root = makeTempRoot();
        const agentDir = join(root, ".pi", "agent");
        setConfigEnv(root, agentDir);
        const env: SetupEnvironment = {
            detectPiBinary: () => ({ path: "/usr/local/bin/pi", source: "path" }),
            getPiVersion: () => version,
            getAvailableModels: () => ["anthropic/claude-haiku-4-5"],
            paths: {
                getPiAgentConfigDir: () => agentDir,
                getPiUserConfigPath: () => join(root, ".config", "eidnara", "eidnara.jsonc"),
                getPiUserExtensionsPath: () => join(agentDir, "settings.json"),
            },
        };
        // `false` declines the continue-anyway prompt.
        const prompts = new MockPrompts({ confirms: [false] });

        const code = await runSetup({ prompts, env });

        expect(code).toBe(1);
        const log = prompts.messages.join("\n");
        expect(log).toContain(message);
        if (forbidden !== null) expect(log).not.toContain(forbidden);
        expect(log).toMatch(/outro:Setup cancelled: [^.]+\.$/);
        expect(existsSync(join(root, ".config", "eidnara", "eidnara.jsonc"))).toBe(false);
        expect(existsSync(join(agentDir, "settings.json"))).toBe(false);
    });

    // Rejects a cancel that leaves a person with "cancelled" alone while the package that `pi install` registered runs on.
    it("says behind a cancel on an older Pi that a registered package loads all the same, and what takes it out", async () => {
        const root = realpathSync(makeTempRoot());
        const agentDir = join(root, ".pi", "agent");
        setConfigEnv(root, agentDir);
        const registered = join(root, "an install", "pi");
        mkdirSync(registered, { recursive: true });
        writeFileSync(join(registered, "package.json"), JSON.stringify({ name: "@eidnara/pi" }));
        mkdirSync(agentDir, { recursive: true });
        const settings = JSON.stringify({ packages: [relative(agentDir, registered)] });
        writeFileSync(join(agentDir, "settings.json"), settings);
        const env: SetupEnvironment = {
            detectPiBinary: () => ({ path: "/usr/local/bin/pi", source: "path" }),
            getPiVersion: () => "1.7.0",
            getAvailableModels: () => [],
            paths: {
                getPiAgentConfigDir: () => agentDir,
                getPiUserConfigPath: () => join(root, ".config", "eidnara", "eidnara.jsonc"),
                getPiUserExtensionsPath: () => join(agentDir, "settings.json"),
            },
        };
        const prompts = new MockPrompts({ confirms: [false] });

        expect(await runSetup({ prompts, env })).toBe(1);
        expect(prompts.messages.at(-1)).toBe(
            `outro:Setup cancelled: upgrade Pi and try again. This Pi loads Eidnara all the same, and while capture is on, what is said in it waits in Eidnara's store. To take Eidnara out of Pi, run \`pi remove '${registered}'\`.`,
        );
        expect(readFileSync(join(agentDir, "settings.json"), "utf-8")).toBe(settings);
    });

    it("continues setup when Pi version is below 1.8.0 and user opts in", async () => {
        const root = makeTempRoot();
        const agentDir = join(root, ".pi", "agent");
        setConfigEnv(root, agentDir);
        const env: SetupEnvironment = {
            detectPiBinary: () => ({ path: "/usr/local/bin/pi", source: "path" }),
            getPiVersion: () => "0.69.0",
            getAvailableModels: () => ["anthropic/claude-haiku-4-5"],
            paths: {
                getPiAgentConfigDir: () => agentDir,
                getPiUserConfigPath: () => join(root, ".config", "eidnara", "eidnara.jsonc"),
                getPiUserExtensionsPath: () => join(agentDir, "settings.json"),
            },
        };
        // The confirmations are continue-anyway=true, configurePi=true, and context_researcherEnabled=false.
        const prompts = new MockPrompts({ confirms: [true, true, false] });

        const code = await runSetup({ prompts, env });

        expect(code).toBe(0);
        expect(existsSync(join(root, ".config", "eidnara", "eidnara.jsonc"))).toBe(true);
        expect(prompts.messages.join("\n")).toContain("Pi 0.69.0 is older than the required 1.8.0");
    });

    it("registers without a version warning when Pi reports exactly the minimum", async () => {
        const root = makeTempRoot();
        const agentDir = join(root, ".pi", "agent");
        setConfigEnv(root, agentDir);
        const env: SetupEnvironment = {
            detectPiBinary: () => ({ path: "/usr/local/bin/pi", source: "path" }),
            getPiVersion: () => PI_MINIMUM_VERSION,
            getAvailableModels: () => ["anthropic/claude-haiku-4-5"],
            paths: {
                getPiAgentConfigDir: () => agentDir,
                getPiUserConfigPath: () => join(root, ".config", "eidnara", "eidnara.jsonc"),
                getPiUserExtensionsPath: () => join(agentDir, "settings.json"),
            },
        };
        // The confirmations are configurePi=true and context_researcherEnabled=false.
        const prompts = new MockPrompts({ confirms: [true, false] });

        const code = await runSetup({ prompts, env });

        expect(code).toBe(0);
        expect(prompts.messages.join("\n")).not.toContain("older than the required");
        expect(readFileSync(join(agentDir, "settings.json"), "utf-8")).toContain(
            installedPiPackage(),
        );
    });
});

describe.if(process.platform === "linux" && process.arch === "x64")(
    "the fetch of a Pi for the daemon's own calls",
    () => {
        const setUp = async (last: boolean, dryRun = false) => {
            const root = makeTempRoot();
            setConfigEnv(root, join(root, ".pi", "agent"));
            const prompts = new MockPrompts({ confirms: [true, false, last] });
            const did: unknown[] = [];
            const env: SetupEnvironment = {
                detectPiBinary: () => ({ path: "/usr/bin/pi", source: "path" }),
                getPiVersion: () => "99.0.0",
                getAvailableModels: () => ["anthropic/claude-haiku-4-5"],
                paths: {
                    getPiAgentConfigDir: () => join(root, ".pi", "agent"),
                    getPiUserConfigPath: () => join(root, ".config", "eidnara", "eidnara.jsonc"),
                    getPiUserExtensionsPath: () => join(root, ".pi", "agent", "settings.json"),
                },
                runner: {
                    root: () => ({ root }),
                    settle: () => undefined,
                    hasPi: (_root, pi) => did.push(pi) < 0,
                    freeBytes: () => undefined,
                    fetch: async (_root, pi) => void did.push(`for ${pi.path}`),
                },
            };
            const code = await runSetup({ prompts, env, dryRun });
            const asked = prompts.asked.filter((question) => question.includes("Fetch Pi "));
            return { code, did, asked: asked.length, said: prompts.messages.join("\n") };
        };

        it("goes by the settings that setup writes and the Pi that it found, and by a yes", async () => {
            const looked = { path: "/usr/bin/pi", version: "99.0.0" };
            expect(await setUp(true)).toMatchObject({
                code: 0,
                asked: 1,
                did: [looked, "for /usr/bin/pi"],
            });
            expect(await setUp(false)).toMatchObject({ code: 0, asked: 1, did: [looked] });
            const dry = await setUp(true, true);
            expect(dry).toMatchObject({ code: 0, asked: 0, did: [looked] });
            expect(dry.said).toContain("[dry-run] would ask whether to fetch a Pi ");
        });
    },
);
