import { afterEach, beforeEach, describe, expect, it, spyOn } from "bun:test";
import {
    chmodSync,
    existsSync,
    mkdirSync,
    mkdtempSync,
    readFileSync,
    realpathSync,
    rmSync,
    symlinkSync,
    writeFileSync,
} from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { pathToFileURL } from "node:url";
import { loadUserTierConfigDetailed } from "@eidnara/opencode/config";
import { foldAuthorityOf } from "@eidnara/opencode/config/fold-authority";
import { detectConflicts, pluginEntriesOutside } from "@eidnara/opencode/shared/conflict-detector";
import { parse as parseJsonc } from "comment-json";
import * as openCodeAdapter from "../adapters/opencode";
import { MissingPackageError } from "../lib/installed-package";
import type { PromptIO, PromptSpinner, SelectOption } from "../lib/prompts";
import { QUALIFIED_OPENCODE_VERSION, runSetup } from "./setup-opencode";

const MODEL = "anthropic/claude-haiku-4-5";
/** The repository's plugin package, which a checkout's CLI registers by its directory URL. */
const PLUGIN_ENTRY = pathToFileURL(
    realpathSync(join(import.meta.dir, "..", "..", "..", "opencode-plugin")),
).href;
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
] as const;

class ScriptedPrompts implements PromptIO {
    readonly messages: string[] = [];
    readonly optionLabels: string[] = [];
    readonly confirmDefaults: Array<[string, boolean | undefined]> = [];
    /** The question ahead of a start of OpenCode is answered here, and the others by `confirms`. */
    readonly starts: Array<[string, boolean | undefined]> = [];
    startsHarness = true;
    constructor(
        private readonly confirms: boolean[],
        private readonly selections: string[],
        private readonly beforePrompt: (message: string) => void = () => {},
    ) {}
    readonly log = {
        info: (m: string) => this.messages.push(`info:${m}`),
        success: (m: string) => this.messages.push(`success:${m}`),
        warn: (m: string) => this.messages.push(`warn:${m}`),
        error: (m: string) => this.messages.push(`error:${m}`),
        message: (m: string) => this.messages.push(`message:${m}`),
        step: (m: string) => this.messages.push(`step:${m}`),
    };
    intro(m: string): void {
        this.messages.push(`intro:${m}`);
    }
    outro(m: string): void {
        this.messages.push(`outro:${m}`);
    }
    note(m: string, title?: string): void {
        this.messages.push(`note:${title ?? ""}:${m}`);
    }
    spinner(): PromptSpinner {
        return { start() {}, stop() {}, message() {} };
    }
    // `resolveDcpConflictBeforeSetup` destructures `confirm` off the PromptIO, so it is bound here.
    confirm = async (message: string, initialValue?: boolean): Promise<boolean> => {
        if (message.startsWith("Start OpenCode")) {
            this.starts.push([message, initialValue]);
            return this.startsHarness;
        }
        this.confirmDefaults.push([message, initialValue]);
        this.beforePrompt(message);
        const answer = this.confirms.shift();
        if (answer === undefined) throw new Error(`unexpected confirm: ${message}`);
        return answer;
    };
    async text(message: string): Promise<string> {
        const value = this.selections.shift();
        if (value === undefined) throw new Error(`unexpected text: ${message}`);
        return value;
    }
    async selectOne(message: string, options: SelectOption[]): Promise<string> {
        this.beforePrompt(message);
        this.optionLabels.push(...options.map((option) => `${message}: ${option.label}`));
        const value = this.selections.shift();
        if (value === undefined || !options.some((option) => option.value === value)) {
            throw new Error(`unexpected select: ${message} -> ${value}`);
        }
        return value;
    }
    async selectMany(message: string): Promise<string[]> {
        throw new Error(`unexpected selectMany: ${message}`);
    }
    async selectAutocomplete(message: string, options: SelectOption[]): Promise<string> {
        return this.selectOne(message, options);
    }
    transcript(): string {
        return this.messages.join("\n");
    }
}

describe("runSetup derives the fold authority from the proposed document", () => {
    const saved = new Map<string, string | undefined>();
    let root: string;
    let opencodeConfig: string;
    let eidnaraConfig: string;
    let cwd: string;

    beforeEach(() => {
        for (const key of ENV_KEYS) saved.set(key, process.env[key]);
        root = realpathSync(mkdtempSync(join(tmpdir(), "eidnara-setup-authority-")));
        const bin = join(root, "bin");
        mkdirSync(bin);
        const fake = join(bin, "opencode");
        writeFileSync(
            fake,
            `#!/bin/sh\nif [ "$1" = "models" ]; then echo ${MODEL}; else echo ${QUALIFIED_OPENCODE_VERSION}; fi\n`,
        );
        chmodSync(fake, 0o755);
        const configHome = join(root, ".config");
        mkdirSync(join(configHome, "opencode"), { recursive: true });
        mkdirSync(join(configHome, "eidnara"), { recursive: true });
        process.env.HOME = root;
        process.env.XDG_CONFIG_HOME = configHome;
        process.env.XDG_DATA_HOME = join(root, ".local", "share");
        process.env.PATH = bin;
        for (const key of ENV_KEYS.slice(4)) delete process.env[key];
        opencodeConfig = join(configHome, "opencode", "opencode.jsonc");
        eidnaraConfig = join(configHome, "eidnara", "eidnara.jsonc");
        const project = join(root, "project");
        mkdirSync(project);
        cwd = process.cwd();
        process.chdir(project);
    });

    afterEach(() => {
        process.chdir(cwd);
        for (const [key, value] of saved) {
            if (value === undefined) delete process.env[key];
            else process.env[key] = value;
        }
        rmSync(root, { recursive: true, force: true });
    });

    const readJson = (path: string) =>
        parseJsonc(readFileSync(path, "utf-8")) as Record<string, Record<string, unknown>>;

    it("a fresh setup without a summarizer turns OpenCode's compaction on and says why", async () => {
        const prompts = new ScriptedPrompts([false, false], ["remove"]);
        expect(await runSetup(false, { io: prompts })).toBe(0);

        expect(readJson(opencodeConfig).compaction).toEqual({ auto: true });
        expect(readJson(eidnaraConfig).history_summarizer).toBeUndefined();
        const text = prompts.transcript();
        expect(text).toContain(
            "Fold authority: OpenCode's native compaction folds (no summarizer model is configured)",
        );
        expect(text).toContain("compaction.auto=true, compaction.prune left as found");
        expect(text).toContain("Written, restart required");
        expect(text).not.toContain("applied");
    });

    const reportVersion = (version: string) =>
        writeFileSync(
            join(root, "bin", "opencode"),
            `#!/bin/sh\nif [ "$1" = "models" ]; then echo ${MODEL}; else echo "${version}"; fi\n`,
        );

    it.each([
        "1.18.22",
        "99.0.0",
        `${QUALIFIED_OPENCODE_VERSION}+local`,
    ])("OpenCode %s warns once with a default-no prompt, and declining writes nothing", async (version) => {
        reportVersion(version);
        const prompts = new ScriptedPrompts([false], []);
        expect(await runSetup(false, { io: prompts })).toBe(1);

        expect(existsSync(opencodeConfig)).toBe(false);
        expect(existsSync(eidnaraConfig)).toBe(false);
        expect(existsSync(join(root, ".config", "opencode", "tui.jsonc"))).toBe(false);
        expect(prompts.confirmDefaults).toEqual([["Continue with setup anyway?", false]]);
        expect(prompts.transcript()).toContain(
            `warn:OpenCode ${version} is not OpenCode ${QUALIFIED_OPENCODE_VERSION}, the release the daemon's harness closure pins`,
        );
    });

    it("accepting the unpinned-release prompt continues setup and writes the plugin entry", async () => {
        reportVersion("1.18.22");
        const prompts = new ScriptedPrompts([true, false, false], ["remove"]);
        expect(await runSetup(false, { io: prompts })).toBe(0);

        expect(readJson(opencodeConfig).plugin).toEqual([PLUGIN_ENTRY]);
        expect(readJson(join(root, ".config", "opencode", "tui.jsonc")).plugin).toEqual([
            PLUGIN_ENTRY,
        ]);
        expect(prompts.confirmDefaults[0]).toEqual(["Continue with setup anyway?", false]);
    });

    it("accepting the below-minimum prompt asks once and continues", async () => {
        reportVersion("1.14.9");
        const prompts = new ScriptedPrompts([true, false, false], ["remove"]);
        expect(await runSetup(false, { io: prompts })).toBe(0);
        expect(
            prompts.confirmDefaults.filter(
                ([message]) => message === "Continue with setup anyway?",
            ),
        ).toEqual([["Continue with setup anyway?", false]]);
        expect(prompts.transcript()).not.toContain("the release the daemon's harness closure pins");
    });

    it("a wrapper line above an off-pin version warns with the parsed version", async () => {
        writeFileSync(
            join(root, "bin", "opencode"),
            `#!/bin/sh\nif [ "$1" = "models" ]; then echo ${MODEL}; else echo "notice: wrapper"; echo "v1.18.22"; fi\n`,
        );
        const prompts = new ScriptedPrompts([false], []);
        expect(await runSetup(false, { io: prompts })).toBe(1);
        expect(prompts.transcript()).toContain("warn:OpenCode 1.18.22 is not OpenCode");
        expect(prompts.transcript()).not.toContain("notice: wrapper");
        expect(existsSync(opencodeConfig)).toBe(false);
    });

    it.each([
        ["a failing version probe", "exit 1"],
        ["a version probe with no standalone version line", 'echo "OpenCode 1.14.9 build"'],
    ])("%s warns once with a default-no prompt, and declining writes nothing", async (_label, probe) => {
        writeFileSync(
            join(root, "bin", "opencode"),
            `#!/bin/sh\nif [ "$1" = "models" ]; then echo ${MODEL}; else ${probe}; fi\n`,
        );
        const prompts = new ScriptedPrompts([false], []);
        expect(await runSetup(false, { io: prompts })).toBe(1);

        expect(prompts.confirmDefaults).toEqual([["Continue with setup anyway?", false]]);
        expect(prompts.transcript()).toContain(
            `warn:The OpenCode version could not be read, so setup cannot check it against OpenCode ${QUALIFIED_OPENCODE_VERSION}`,
        );
        expect(prompts.transcript()).not.toContain("OpenCode 1.14.9 build");
        expect(prompts.transcript()).toContain("--version` print its version on a line of its own");
        expect(existsSync(opencodeConfig)).toBe(false);
        expect(existsSync(eidnaraConfig)).toBe(false);
        expect(existsSync(join(root, ".config", "opencode", "tui.jsonc"))).toBe(false);
    });

    it("accepting the unreadable-version prompt continues setup with native folds", async () => {
        writeFileSync(
            join(root, "bin", "opencode"),
            `#!/bin/sh\nif [ "$1" = "models" ]; then echo ${MODEL}; else exit 1; fi\n`,
        );
        const prompts = new ScriptedPrompts([true, false, false], ["remove"]);
        expect(await runSetup(false, { io: prompts })).toBe(0);

        expect(
            prompts.confirmDefaults.filter(
                ([message]) => message === "Continue with setup anyway?",
            ),
        ).toEqual([["Continue with setup anyway?", false]]);
        expect(readJson(opencodeConfig).compaction).toEqual({ auto: true });
    });

    it("a release below the minimum warns about the minimum alone and asks once", async () => {
        reportVersion("1.14.9");
        const prompts = new ScriptedPrompts([false], []);
        expect(await runSetup(false, { io: prompts })).toBe(1);

        const text = prompts.transcript();
        expect(text).toContain("warn:OpenCode 1.14.9 is older than the required 1.15.0");
        expect(text).not.toContain("the release the daemon's harness closure pins");
        expect(prompts.confirmDefaults).toHaveLength(1);
    });

    it("a wrapper line above a v-prefixed pinned version raises no version prompt", async () => {
        writeFileSync(
            join(root, "bin", "opencode"),
            `#!/bin/sh\nif [ "$1" = "models" ]; then echo ${MODEL}; else echo "notice: wrapper"; echo "v${QUALIFIED_OPENCODE_VERSION}"; fi\n`,
        );
        const prompts = new ScriptedPrompts([false, false], ["remove"]);
        expect(await runSetup(false, { io: prompts })).toBe(0);
        expect(prompts.confirmDefaults.map(([message]) => message)).not.toContain(
            "Continue with setup anyway?",
        );
    });

    /** An OpenCode that writes down how it was started. */
    const recordCalls = () => {
        const log = join(root, "calls.log");
        writeFileSync(
            join(root, "bin", "opencode"),
            `#!/bin/sh\necho "$*" >> "${log}"\nif [ "$1" = "models" ]; then echo ${MODEL}; else echo ${QUALIFIED_OPENCODE_VERSION}; fi\n`,
        );
        return () => {
            const calls = existsSync(log) ? readFileSync(log, "utf-8").trim().split("\n") : [];
            rmSync(log, { force: true });
            return calls;
        };
    };

    it("starts no OpenCode in a dry run, and for its models only behind a yes", async () => {
        const calls = recordCalls();

        const dry = new ScriptedPrompts([false, false], ["model", MODEL]);
        expect(await runSetup(true, { io: dry })).toBe(0);
        expect(calls()).toEqual([]);
        expect(dry.starts).toEqual([]);
        expect(dry.transcript()).toContain("A dry run does not start OpenCode");

        // The id is typed where there is no list.
        const declined = new ScriptedPrompts([false, false], ["model", MODEL]);
        declined.startsHarness = false;
        expect(await runSetup(false, { io: declined })).toBe(0);
        expect(calls()).toEqual(["--version"]);
        expect(declined.starts).toEqual([["Start OpenCode for the list of its models?", false]]);
        expect(declined.transcript()).toContain(
            "OpenCode can change files of its own and install packages",
        );
        expect(readJson(eidnaraConfig).history_summarizer?.model).toBe(MODEL);

        const accepted = new ScriptedPrompts([false, false], ["model", MODEL]);
        expect(await runSetup(false, { io: accepted })).toBe(0);
        expect(calls()).toEqual(["--version", "models"]);

        // A refusal comes ahead of that question.
        writeFileSync(join(root, ".config", "opencode", "tui.jsonc"), "{ malformed");
        const refused = new ScriptedPrompts([], []);
        expect(await runSetup(false, { io: refused })).toBe(1);
        expect(calls()).toEqual(["--version"]);
        expect(refused.starts).toEqual([]);
    });

    it("asks OpenCode for its models without its plugins while its configuration names ours by package name", async () => {
        const calls = recordCalls();
        const project = join(process.cwd(), "opencode.json");
        const callsWith = async (path: string, plugin: unknown[]) => {
            for (const dir of ["opencode", "eidnara"]) {
                rmSync(join(root, ".config", dir), { recursive: true, force: true });
                mkdirSync(join(root, ".config", dir));
            }
            writeFileSync(path, JSON.stringify({ plugin }));
            const prompts = new ScriptedPrompts([false, false], ["remove"]);
            expect(await runSetup(false, { io: prompts })).toBe(0);
            rmSync(path);
            const said = prompts.transcript().includes("OpenCode was asked without its plugins");
            return [...calls(), said];
        };
        const pure = ["--version", "models --pure", true];

        for (const entry of [
            "@eidnara/opencode",
            "@eidnara/opencode@0.1.0",
            "npm:@eidnara/opencode",
            ["@eidnara/opencode", { option: 1 }],
        ]) {
            expect(await callsWith(opencodeConfig, ["other-plugin", entry])).toEqual(pure);
        }
        expect(await callsWith(project, ["@eidnara/opencode"])).toEqual(pure);
        // Another plugin can add models, so its presence alone changes nothing.
        expect(await callsWith(opencodeConfig, ["other-plugin"])).toEqual([
            "--version",
            "models",
            false,
        ]);
    });

    it("a dry run prints the same native proposal and writes nothing", async () => {
        const prompts = new ScriptedPrompts([false, false], ["remove"]);
        expect(await runSetup(true, { io: prompts })).toBe(0);

        expect(existsSync(opencodeConfig)).toBe(false);
        expect(existsSync(eidnaraConfig)).toBe(false);
        const text = prompts.transcript();
        expect(text).toContain("[dry-run] would add ");
        expect(text).toContain("compaction.auto=true, compaction.prune left as found");
        expect(text).toContain(
            "OpenCode's native compaction folds (no summarizer model is configured)",
        );
    });

    it("a setup that picks a model turns OpenCode's compaction off as before", async () => {
        const prompts = new ScriptedPrompts([false, false], ["model", MODEL]);
        expect(await runSetup(false, { io: prompts })).toBe(0);

        expect(readJson(opencodeConfig).compaction).toEqual({ auto: false, prune: false });
        expect(readJson(eidnaraConfig).history_summarizer?.model).toBe(MODEL);
        expect(prompts.transcript()).toContain(
            `Fold authority: Eidnara folds (summarizer chain: ${MODEL})`,
        );
    });

    it("repairs an existing native-folds host for the summarizer it is about to write", async () => {
        // The current file leaves the folds to OpenCode, which would target `auto = true`; the
        // repair follows the proposed document instead.
        writeFileSync(
            opencodeConfig,
            JSON.stringify({ plugin: ["@tarquinen/opencode-dcp"], compaction: { auto: false } }),
        );
        const prompts = new ScriptedPrompts([false, false, true, true], ["model", MODEL]);
        expect(await runSetup(false, { io: prompts })).toBe(0);

        const written = readJson(opencodeConfig);
        expect(written.compaction).toEqual({ auto: false, prune: false });
        expect(written.plugin).not.toContain("@tarquinen/opencode-dcp");
        expect(detectConflicts(process.cwd(), { compactionEnabled: true }).disposition).toBe(
            "none",
        );
        const text = prompts.transcript();
        expect(text).toContain(`Fold authority: Eidnara folds (summarizer chain: ${MODEL})`);
        expect(text).not.toContain("Conflicts remain");
    });

    it("a picked model replaces a module_model that would otherwise shadow it", async () => {
        writeFileSync(
            eidnaraConfig,
            JSON.stringify({
                history_summarizer: {
                    model: "openai/gpt-5.6",
                    fallback_models: ["openai/gpt-5.6-mini"],
                    module_model: "google/gemini-3.5-pro",
                    module_fallback_models: ["google/gemini-3.5-flash"],
                },
            }),
        );
        const prompts = new ScriptedPrompts([false, false], ["model", MODEL]);
        expect(await runSetup(false, { io: prompts })).toBe(0);

        expect(readJson(eidnaraConfig).history_summarizer).toEqual({
            model: MODEL,
            fallback_models: ["openai/gpt-5.6-mini"],
        });
        expect(prompts.transcript()).toContain(
            `Fold authority: Eidnara folds (summarizer chain: ${MODEL}, openai/gpt-5.6-mini)`,
        );
    });

    it("keeps prune as found and re-enables auto under native folds", async () => {
        writeFileSync(opencodeConfig, JSON.stringify({ compaction: { auto: false, prune: true } }));
        const prompts = new ScriptedPrompts([false, false, true], ["remove"]);
        expect(await runSetup(false, { io: prompts })).toBe(0);

        expect(readJson(opencodeConfig).compaction).toEqual({ auto: true, prune: true });
        expect(prompts.transcript()).toContain("no fold authority");
    });

    it("keep and remove derive the authority from the resulting document", async () => {
        const chain = {
            model: "openai/gpt-5.6",
            fallback_models: ["openai/gpt-5.6-mini"],
            module_model: MODEL,
            module_fallback_models: "google/gemini-3.5-flash",
            variant: "high",
        };
        writeFileSync(eidnaraConfig, JSON.stringify({ history_summarizer: chain }));
        const keep = new ScriptedPrompts([false, false], ["keep"]);
        expect(await runSetup(false, { io: keep })).toBe(0);
        expect(readJson(eidnaraConfig).history_summarizer).toEqual(chain);
        expect(keep.transcript()).toContain(
            `Fold authority: Eidnara folds (summarizer chain: ${MODEL}, google/gemini-3.5-flash)`,
        );
        expect(readJson(opencodeConfig).compaction).toEqual({ auto: false, prune: false });

        const remove = new ScriptedPrompts([false, false, true], ["remove"]);
        expect(await runSetup(false, { io: remove })).toBe(0);
        expect(readJson(eidnaraConfig).history_summarizer).toEqual({ variant: "high" });
        expect(readJson(opencodeConfig).compaction).toEqual({ auto: true, prune: false });
    });

    it("a dry run prints the proposed document itself", async () => {
        const prompts = new ScriptedPrompts([false, false], ["model", MODEL]);
        expect(await runSetup(true, { io: prompts })).toBe(0);
        const text = prompts.transcript();
        expect(text).toContain(`[dry-run] proposed ${eidnaraConfig}:`);
        expect(text).toContain(`"model": "${MODEL}"`);
        expect(text).toContain("compaction.auto=false and compaction.prune=false");
    });

    it("an edit made while a prompt is open stops setup before any write", async () => {
        writeFileSync(opencodeConfig, JSON.stringify({ compaction: { auto: false } }));
        const prompts = new ScriptedPrompts([false, false, true], ["remove"], (message) => {
            if (message.startsWith("Apply automatic conflict fixes")) {
                writeFileSync(eidnaraConfig, JSON.stringify({ language: "fr" }));
            }
        });
        expect(await runSetup(false, { io: prompts })).toBe(1);

        expect(readJson(eidnaraConfig)).toEqual({ language: "fr" });
        expect(readJson(opencodeConfig).compaction).toEqual({ auto: false });
        expect(prompts.transcript()).toContain("changed while setup was running");
    });

    it("a project edit made while a prompt is open stops setup before any write", async () => {
        writeFileSync(opencodeConfig, JSON.stringify({ compaction: { auto: false } }));
        const project = process.cwd();
        const prompts = new ScriptedPrompts([false, false, true], ["remove"], (message) => {
            if (message.startsWith("Apply automatic conflict fixes")) {
                mkdirSync(join(project, ".eidnara"));
                writeFileSync(
                    join(project, ".eidnara", "eidnara.jsonc"),
                    JSON.stringify({ compaction: { bogus: true } }),
                );
            }
        });
        expect(await runSetup(false, { io: prompts })).toBe(1);

        expect(readJson(opencodeConfig).compaction).toEqual({ auto: false });
        expect(existsSync(eidnaraConfig)).toBe(false);
        expect(prompts.transcript()).toContain("the project Eidnara config does not load");
    });

    it("enablement follows the proposal when the file changes before it is built", async () => {
        writeFileSync(opencodeConfig, JSON.stringify({ compaction: { auto: false } }));
        writeFileSync(eidnaraConfig, JSON.stringify({ enabled: false }));
        const prompts = new ScriptedPrompts([false, false, true], ["remove"], (message) => {
            if (message === "History summarizer") writeFileSync(eidnaraConfig, "{}");
        });
        expect(await runSetup(false, { io: prompts })).toBe(0);

        expect(readJson(opencodeConfig).compaction).toEqual({ auto: true });
    });

    it("a disabled setup leaves both compaction settings as found and says so", async () => {
        writeFileSync(opencodeConfig, JSON.stringify({ compaction: { auto: false, prune: true } }));
        writeFileSync(eidnaraConfig, JSON.stringify({ enabled: false }));
        const prompts = new ScriptedPrompts([false, false], ["remove"]);
        expect(await runSetup(false, { io: prompts })).toBe(0);

        expect(readJson(opencodeConfig).compaction).toEqual({ auto: false, prune: true });
        expect(prompts.messages).toContain(
            `warn:Eidnara is disabled (\`enabled: false\`) in ${eidnaraConfig}; setup keeps that setting and leaves OpenCode's compaction settings as they are.`,
        );
        expect(prompts.messages).toContain(
            "info:Fold authority: Eidnara does not fold (Eidnara is disabled (`enabled: false`))",
        );
        expect(prompts.transcript()).not.toContain("OpenCode's native compaction folds");
        expect(prompts.optionLabels).toContain(
            "History summarizer: No summarizer: remove every summarizer model field",
        );
        expect(prompts.optionLabels.filter((label) => label.includes("folds"))).toEqual([]);
    });

    it("declining a plugin-only conflict fix still writes the compaction setting and says so", async () => {
        writeFileSync(opencodeConfig, JSON.stringify({ compaction: { auto: false } }));
        writeFileSync(
            join(process.cwd(), "opencode.json"),
            JSON.stringify({ compaction: { auto: true }, plugin: ["oh-my-opencode"] }),
        );
        const prompts = new ScriptedPrompts([false, false, false], ["remove"]);
        await runSetup(false, { io: prompts });

        expect(readJson(opencodeConfig).compaction).toEqual({ auto: true });
        expect(prompts.messages).toContain(
            "warn:Skipped automatic conflict fixes: the plugin and hook conflicts stay as they are, and setup still writes its compaction settings",
        );
    });

    it("OMO repair follows the proposal's enablement", async () => {
        writeFileSync(eidnaraConfig, JSON.stringify({ enabled: false }));
        const omo = join(root, ".config", "opencode", "oh-my-opencode.json");
        writeFileSync(omo, JSON.stringify({ disabled_hooks: [] }));
        const prompts = new ScriptedPrompts([false, false, true], ["remove"], (message) => {
            if (message === "History summarizer") writeFileSync(eidnaraConfig, "{}");
        });
        expect(await runSetup(false, { io: prompts })).toBe(0);

        expect(prompts.transcript()).toContain("Found oh-my-opencode config");
        expect(readJson(omo).disabled_hooks).toEqual([
            "context-window-monitor",
            "preemptive-compaction",
            "anthropic-context-window-limit-recovery",
        ]);
    });

    it("an existing user config with an unknown key stops setup and names the file once", async () => {
        writeFileSync(eidnaraConfig, JSON.stringify({ memory: { future_memory_option: 1 } }));
        const prompts = new ScriptedPrompts([false, false], ["model", MODEL]);
        expect(await runSetup(false, { io: prompts })).toBe(1);

        const stop = prompts.messages.filter((message) =>
            message.startsWith("error:Setup edits no host setting because"),
        );
        expect(stop).toEqual([
            "error:Setup edits no host setting because the proposed user Eidnara config does not load: " +
                `Unknown Eidnara configuration key "memory.future_memory_option" in ${eidnaraConfig}. ` +
                "Remove or rename the key, or update Eidnara to a version that recognizes it.",
        ]);
        expect(stop[0]?.split(eidnaraConfig)).toHaveLength(2);
        expect(existsSync(opencodeConfig)).toBe(false);
    });

    it("an unknown key under a config directory whose name holds a newline shows only the escaped path", async () => {
        const configHome = join(root, "cfg\nhome");
        mkdirSync(join(configHome, "opencode"), { recursive: true });
        mkdirSync(join(configHome, "eidnara"), { recursive: true });
        process.env.XDG_CONFIG_HOME = configHome;
        const rawPath = join(configHome, "eidnara", "eidnara.jsonc");
        writeFileSync(rawPath, JSON.stringify({ memory: { future_memory_option: 1 } }));
        const prompts = new ScriptedPrompts([false, false], ["model", MODEL]);
        expect(await runSetup(false, { io: prompts })).toBe(1);

        const escapedPath = rawPath.replace("\n", "\\n");
        const stop = prompts.messages.filter((message) =>
            message.startsWith("error:Setup edits no host setting because"),
        );
        expect(stop).toHaveLength(1);
        expect(stop[0]).toContain(`"memory.future_memory_option" in ${escapedPath}.`);
        expect(stop[0]?.split(escapedPath)).toHaveLength(2);
        expect(prompts.transcript()).not.toContain(rawPath);
        expect(existsSync(join(configHome, "opencode", "opencode.jsonc"))).toBe(false);
    });

    it("a project tier that stops the plugin blocks every host edit", async () => {
        const project = process.cwd();
        mkdirSync(join(project, ".eidnara"));
        writeFileSync(
            join(project, ".eidnara", "eidnara.jsonc"),
            JSON.stringify({ history_summarizer: { bogus: true } }),
        );
        const prompts = new ScriptedPrompts([false, false], ["model", MODEL]);
        expect(await runSetup(false, { io: prompts })).toBe(1);

        expect(existsSync(opencodeConfig)).toBe(false);
        expect(prompts.transcript()).toContain("the project Eidnara config does not load");
    });

    it("declining the OpenCode edit leaves the authority and the host settings as they are", async () => {
        writeFileSync(opencodeConfig, JSON.stringify({ compaction: { auto: false } }));
        const prompts = new ScriptedPrompts([false, false, false], ["remove"]);
        expect(await runSetup(false, { io: prompts })).toBe(1);

        expect(readJson(opencodeConfig).compaction).toEqual({ auto: false });
        expect(readJson(eidnaraConfig).history_summarizer).toBeUndefined();
        expect(prompts.transcript()).toContain("Eidnara runs with a warning");
    });

    it("a declined repair under Eidnara folds leaves OpenCode's compaction on and reports it", async () => {
        writeFileSync(opencodeConfig, JSON.stringify({ compaction: { auto: true } }));
        writeFileSync(eidnaraConfig, JSON.stringify({ history_summarizer: { model: MODEL } }));
        const prompts = new ScriptedPrompts([false, false, false], ["keep"]);
        expect(await runSetup(false, { io: prompts })).toBe(1);

        expect(readJson(opencodeConfig).compaction).toEqual({ auto: true });
        expect(prompts.transcript()).toContain("Eidnara stays disabled");
        expect(prompts.messages).toContain(
            "warn:Skipped automatic conflict fixes: the fold authority stays as configured and OpenCode's compaction settings stay as they are",
        );
    });

    it("reports an environment-forced auto=false as unresolved by its source", async () => {
        writeFileSync(opencodeConfig, JSON.stringify({ compaction: { auto: true } }));
        process.env.OPENCODE_DISABLE_AUTOCOMPACT = "1";
        const prompts = new ScriptedPrompts([false, false, true], ["remove"]);
        expect(await runSetup(false, { io: prompts })).toBe(1);

        const text = prompts.transcript();
        expect(text).toContain("compaction.auto is set by OPENCODE_DISABLE_AUTOCOMPACT");
        expect(text).toContain("Eidnara runs with a warning");
        expect(text).toContain("No additional conflict changes were needed");
    });

    it("an unresolved proposed document blocks every host edit", async () => {
        writeFileSync(eidnaraConfig, JSON.stringify({ compaction: { enabled: "false" } }));
        const prompts = new ScriptedPrompts([false, false], ["remove"]);
        expect(await runSetup(false, { io: prompts })).toBe(1);

        expect(existsSync(opencodeConfig)).toBe(false);
        expect(prompts.transcript()).toContain("Fold authority: unresolved");
        expect(prompts.transcript()).toContain("edits no host setting");
    });

    function killSetupBetweenWrites(confirms: boolean[], selections: string[]): void {
        const child = join(root, "setup-child.ts");
        writeFileSync(
            child,
            `import { runSetup } from ${JSON.stringify(join(import.meta.dir, "setup-opencode.ts"))};
const confirms = ${JSON.stringify(confirms)};
const selections = ${JSON.stringify(selections)};
const noop = () => {};
const io = {
    intro: noop, outro: noop, note: noop,
    log: { info: noop, success: noop, warn: noop, error: noop, message: noop, step: noop },
    spinner: () => ({ start: noop, stop: noop, message: noop }),
    confirm: async (message) => message.startsWith("Start OpenCode") || (confirms.shift() ?? false),
    text: async () => "",
    selectOne: async () => selections.shift() ?? "",
    selectMany: async () => [],
    selectAutocomplete: async () => selections.shift() ?? "",
};
await runSetup(false, { io, afterWrite: () => process.kill(process.pid, "SIGKILL") });
`,
        );
        const result = Bun.spawnSync([process.execPath, child], {
            cwd: process.cwd(),
            env: process.env,
        });
        expect(result.signalCode).toBe("SIGKILL");
    }

    it("a process killed while removing the summarizer leaves a mismatch detection reports", async () => {
        writeFileSync(
            opencodeConfig,
            JSON.stringify({ compaction: { auto: false, prune: false } }),
        );
        writeFileSync(eidnaraConfig, JSON.stringify({ history_summarizer: { model: MODEL } }));
        killSetupBetweenWrites([false, false, true], ["remove"]);

        expect(readJson(opencodeConfig).compaction).toEqual({ auto: true, prune: false });
        expect(readJson(eidnaraConfig).history_summarizer).toEqual({ model: MODEL });
        const authority = foldAuthorityOf(loadUserTierConfigDetailed(eidnaraConfig));
        expect(authority.kind).toBe("eidnara");
        expect(detectConflicts(process.cwd(), { compactionEnabled: true }).disposition).toBe(
            "disable",
        );
    });

    it("a process killed while adding a summarizer leaves OpenCode's compaction folding", async () => {
        writeFileSync(opencodeConfig, JSON.stringify({ compaction: { auto: true } }));
        writeFileSync(eidnaraConfig, "{}");
        killSetupBetweenWrites([false, false, true], ["model", MODEL]);

        expect(readJson(opencodeConfig).compaction).toEqual({ auto: true });
        expect(readJson(eidnaraConfig).history_summarizer).toEqual({ model: MODEL });
        const authority = foldAuthorityOf(loadUserTierConfigDetailed(eidnaraConfig));
        expect(authority.kind).toBe("eidnara");
        const detected = detectConflicts(process.cwd(), { compactionEnabled: true });
        expect(detected.conflicts.noFoldAuthority).toBe(false);
        expect(detected.disposition).toBe("disable");
    });

    it.each([
        false,
        true,
    ])("says so ahead of its questions where the package to register is missing (dry run: %p)", async (dryRun) => {
        const lookup = spyOn(openCodeAdapter, "installedPluginEntry").mockImplementation(() => {
            throw new MissingPackageError("@eidnara/opencode is not installed beside @eidnara/cli");
        });
        const prompts = new ScriptedPrompts([], []);
        try {
            expect(await runSetup(dryRun, { io: prompts })).toBe(1);
        } finally {
            lookup.mockRestore();
        }

        expect(prompts.messages).toContain(
            "error:@eidnara/opencode is not installed beside @eidnara/cli",
        );
        expect(prompts.starts).toEqual([]);
        expect(existsSync(opencodeConfig)).toBe(false);
        expect(existsSync(eidnaraConfig)).toBe(false);
    });

    it("stops ahead of its questions at a link that cannot be followed, and writes nothing", async () => {
        symlinkSync(join(root, "gone", "opencode.jsonc"), opencodeConfig);
        const prompts = new ScriptedPrompts([], []);

        expect(await runSetup(false, { io: prompts })).toBe(1);

        expect(prompts.transcript()).toContain(
            `error:${opencodeConfig} is a link that cannot be followed (ENOENT)`,
        );
        expect(existsSync(join(root, "gone"))).toBe(false);
        expect(existsSync(eidnaraConfig)).toBe(false);
    });

    it("a link turned while a prompt is open gives neither file the other's settings", async () => {
        const first = join(root, "first.jsonc");
        const second = join(root, "second.jsonc");
        const other = JSON.stringify({ toast_duration_ms: 7000 });
        writeFileSync(first, JSON.stringify({ language: "fr" }));
        writeFileSync(second, other);
        symlinkSync(first, eidnaraConfig);
        const prompts = new ScriptedPrompts([false, false], ["model", MODEL], (message) => {
            if (message !== "Enable context_researcher?") return;
            rmSync(eidnaraConfig);
            symlinkSync(second, eidnaraConfig);
        });
        expect(await runSetup(false, { io: prompts })).toBe(1);

        const written = readJson(first);
        expect(written).toMatchObject({
            language: "fr",
            history_summarizer: { model: MODEL },
        });
        expect(written.toast_duration_ms).toBeUndefined();
        expect(readFileSync(second, "utf-8")).toBe(other);
        expect(prompts.transcript()).toContain("The files do not both hold the proposed settings");
    });

    /** A directory that holds this plugin under `dir`. */
    const pluginAt = (dir: string) => {
        mkdirSync(dir, { recursive: true });
        writeFileSync(join(dir, "package.json"), JSON.stringify({ name: "@eidnara/opencode" }));
    };

    it("looks for a relative entry beside the file that declares it", async () => {
        const configDir = join(root, ".config", "opencode");
        const setup = async () => {
            const prompts = new ScriptedPrompts([false, false], ["remove"]);
            expect(await runSetup(false, { io: prompts })).toBe(0);
            return readJson(opencodeConfig).plugin;
        };
        // One is under the working directory alone, so OpenCode finds nothing behind the user's entry.
        pluginAt(join(process.cwd(), "decoy"));
        writeFileSync(opencodeConfig, JSON.stringify({ plugin: ["./decoy"] }));
        expect(await setup()).toEqual(["./decoy", PLUGIN_ENTRY]);

        pluginAt(join(configDir, "beside"));
        writeFileSync(opencodeConfig, JSON.stringify({ plugin: ["./beside"] }));
        expect(await setup()).toEqual(["./beside"]);

        // A project's `.opencode/opencode.json` stands in for the user's file, from its own directory.
        pluginAt(join(process.cwd(), "packages", "plugin"));
        mkdirSync(join(process.cwd(), ".opencode"));
        const project = join(process.cwd(), ".opencode", "opencode.json");
        writeFileSync(project, JSON.stringify({ plugin: ["../packages/plugin"] }));
        writeFileSync(opencodeConfig, "{}");
        expect(await setup()).toBeUndefined();
        writeFileSync(project, JSON.stringify({ plugin: ["./packages/plugin"] }));
        expect(await setup()).toEqual([PLUGIN_ENTRY]);
    });

    it.each([
        false,
        true,
    ])("names the other files that hold the package name, and changes none (dry run: %p)", async (dryRun) => {
        const project = join(process.cwd(), "opencode.json");
        const tuiSibling = join(root, ".config", "opencode", "tui.json");
        const sibling = join(root, ".config", "opencode", "opencode.json");
        const before = JSON.stringify({ plugin: ["@eidnara/opencode", "other"] });
        for (const path of [project, sibling, tuiSibling]) writeFileSync(path, before);
        for (const path of [opencodeConfig, `${tuiSibling}c`]) {
            writeFileSync(path, JSON.stringify({ plugin: [PLUGIN_ENTRY] }));
        }
        process.env.OPENCODE_CONFIG_CONTENT = before;
        const prompts = new ScriptedPrompts([false, false], ["remove"]);

        expect(await runSetup(dryRun, { io: prompts })).toBe(0);

        const named = prompts.messages.filter((message) =>
            message.includes("by package name, which"),
        );
        expect(named.map((message) => message.replace(/ names .*/, ""))).toEqual([
            `warn:${sibling}`,
            `warn:${project}`,
            "warn:OPENCODE_CONFIG_CONTENT",
            `warn:${tuiSibling}`,
        ]);
        for (const path of [project, sibling, tuiSibling]) {
            expect(readFileSync(path, "utf-8")).toBe(before);
        }
    });

    it("a dry run says of each file what a real run does to it", async () => {
        const dcp = "@tarquinen/opencode-dcp@latest";
        const plugin = [PLUGIN_ENTRY, dcp];
        writeFileSync(opencodeConfig, JSON.stringify({ plugin }));
        const tui = join(root, ".config", "opencode", "tui.jsonc");

        const dry = new ScriptedPrompts([false, false], ["remove"]);
        expect(await runSetup(true, { io: dry })).toBe(0);
        const said = dry.transcript();
        expect(said).toContain(
            `[dry-run] would keep the entry ${PLUGIN_ENTRY} of ${opencodeConfig}`,
        );
        expect(said).toContain(`[dry-run] would ask to remove ${dcp} from ${opencodeConfig}`);
        expect(said).toContain(`[dry-run] would add ${PLUGIN_ENTRY} to ${tui}`);
        expect(readJson(opencodeConfig).plugin).toEqual(plugin);

        const real = new ScriptedPrompts([false, false, true, true], ["remove"]);
        expect(await runSetup(false, { io: real })).toBe(0);
        expect(real.messages).toContain(
            `success:Kept the entry ${PLUGIN_ENTRY} of ${opencodeConfig}`,
        );
        expect(real.messages).toContain(`success:Added ${PLUGIN_ENTRY} to ${tui}`);
        expect(readJson(opencodeConfig).plugin).toEqual([PLUGIN_ENTRY]);

        // With Eidnara off nothing asks about opencode-dcp.
        writeFileSync(opencodeConfig, JSON.stringify({ plugin }));
        writeFileSync(eidnaraConfig, JSON.stringify({ enabled: false }));
        const off = new ScriptedPrompts([false, false], ["remove"]);
        expect(await runSetup(true, { io: off })).toBe(0);
        expect(off.transcript()).not.toContain("would ask to remove");
    });

    /** Who folds by the files as they stand. The plugin turns itself off beside a conflict. */
    const whoFolds = () => {
        const authority = foldAuthorityOf(loadUserTierConfigDetailed(eidnaraConfig));
        const compactionEnabled = authority.kind === "eidnara";
        const found = detectConflicts(process.cwd(), { compactionEnabled });
        const registered = pluginEntriesOutside(process.cwd()).some(({ entry, baseDir }) =>
            openCodeAdapter.isDevPathPluginEntry(entry, baseDir),
        );
        if (compactionEnabled && registered && found.disposition === "none") return "Eidnara";
        if (found.nativeCompaction.auto) return "OpenCode";
        return found.conflicts.omoPreemptiveCompaction ? "oh-my-opencode" : "nobody";
    };

    const USER = ".config/opencode/opencode.jsonc";
    const OMO = ".config/opencode/oh-my-opencode.json";
    const TUI = ".config/opencode/tui.jsonc";
    const CHAIN = ".config/eidnara/eidnara.jsonc";
    const PROJECT = "project/opencode.json";

    it.each([
        {
            label: "a first setup",
            files: {},
            pick: ["model", MODEL],
            before: "OpenCode",
            writes: [
                [CHAIN, "OpenCode"],
                [USER, "Eidnara"],
                [TUI, "Eidnara"],
            ],
        },
        {
            label: "a project that keeps OpenCode's compaction on, with oh-my-opencode",
            files: {
                [USER]: {},
                [PROJECT]: { plugin: ["oh-my-opencode"], compaction: { auto: true } },
                [OMO]: {},
            },
            pick: ["model", MODEL],
            before: "OpenCode",
            writes: [
                [CHAIN, "OpenCode"],
                [OMO, "OpenCode"],
                [USER, "OpenCode"],
                [PROJECT, "Eidnara"],
                [TUI, "Eidnara"],
            ],
        },
        {
            label: "a project whose file says nothing of compaction, and is left",
            files: { [USER]: {}, [PROJECT]: { theme: "dark" } },
            pick: ["model", MODEL],
            before: "OpenCode",
            writes: [
                [CHAIN, "OpenCode"],
                [USER, "Eidnara"],
                [TUI, "Eidnara"],
            ],
        },
        {
            label: "hooks of oh-my-opencode that alone fold",
            files: {
                [USER]: { plugin: ["oh-my-opencode"], compaction: { auto: false } },
                [OMO]: {},
            },
            pick: ["model", MODEL],
            before: "oh-my-opencode",
            writes: [
                [CHAIN, "oh-my-opencode"],
                [USER, "oh-my-opencode"],
                [OMO, "Eidnara"],
                [TUI, "Eidnara"],
            ],
        },
        {
            label: "a handback to OpenCode, which a project's file holds off too",
            files: {
                [USER]: { plugin: [PLUGIN_ENTRY], compaction: { auto: false } },
                [PROJECT]: { compaction: { auto: false } },
                [CHAIN]: { history_summarizer: { model: MODEL } },
            },
            pick: ["remove"],
            before: "Eidnara",
            writes: [
                [USER, "Eidnara"],
                [PROJECT, "OpenCode"],
                [CHAIN, "OpenCode"],
                [TUI, "OpenCode"],
            ],
        },
    ])("somebody folds behind each write: $label", async ({ files, pick, before, writes }) => {
        for (const [path, value] of Object.entries(files)) {
            writeFileSync(join(root, path), JSON.stringify(value));
        }
        expect(whoFolds()).toBe(before);
        const seen: string[][] = [];

        const code = await runSetup(false, {
            io: new ScriptedPrompts([false, false, true], pick),
            // Nothing is undone, so these are the files of a run that ended here.
            afterWrite: (path) => seen.push([path.slice(root.length + 1), whoFolds()]),
        });

        expect(code).toBe(0);
        expect(seen).toEqual(writes);
    });

    it("a file that somebody saves meanwhile stops the run, which undoes nothing, and a second run finishes it", async () => {
        const tui = join(root, ".config", "opencode", "tui.jsonc");
        writeFileSync(opencodeConfig, JSON.stringify({ compaction: { auto: true } }));
        writeFileSync(eidnaraConfig, "{}");
        const hers = JSON.stringify({ theme: "dark", compaction: { auto: true } });
        const prompts = new ScriptedPrompts([false, false, true], ["model", MODEL]);

        const code = await runSetup(false, {
            io: prompts,
            afterWrite: (path) => {
                if (path === eidnaraConfig) writeFileSync(opencodeConfig, hers);
            },
        });

        expect(code).toBe(1);
        const text = prompts.transcript();
        expect(text).toContain(
            `error:Could not write ${opencodeConfig}: it changed after it was read.`,
        );
        expect(text).toContain(
            `Written: ${eidnaraConfig}. Not written: ${opencodeConfig}, ${tui}.`,
        );
        expect(text).toContain("Read back:");
        expect(text).toContain("outro:Setup stopped part-way: what is written stays.");
        expect(text).not.toContain("Written, restart required");
        expect(readFileSync(opencodeConfig, "utf-8")).toBe(hers);
        expect(readJson(eidnaraConfig).history_summarizer).toEqual({ model: MODEL });
        expect(existsSync(tui)).toBe(false);
        expect(whoFolds()).toBe("OpenCode");

        const again = new ScriptedPrompts([false, false, true], ["model", MODEL]);
        expect(await runSetup(false, { io: again })).toBe(0);
        expect(readJson(opencodeConfig)).toEqual({
            theme: "dark",
            compaction: { auto: false, prune: false },
            plugin: [PLUGIN_ENTRY],
        } as never);
        expect(readJson(tui).plugin).toEqual([PLUGIN_ENTRY] as never);
        expect(whoFolds()).toBe("Eidnara");
    });

    it.if(process.platform !== "win32" && process.getuid?.() !== 0)(
        "says that nothing was changed where the first write fails",
        async () => {
            const directory = join(root, ".config", "eidnara");
            const prompts = new ScriptedPrompts([false, false], ["model", MODEL]);
            chmodSync(directory, 0o555);
            try {
                expect(await runSetup(false, { io: prompts })).toBe(1);
            } finally {
                chmodSync(directory, 0o755);
            }

            const text = prompts.transcript();
            expect(text).toContain("EACCES");
            expect(text).toContain("Written: nothing.");
            expect(text).toContain("outro:Setup stopped: nothing was changed.");
            expect(text).not.toContain("Read back:");
            expect(existsSync(opencodeConfig)).toBe(false);
        },
    );
});
