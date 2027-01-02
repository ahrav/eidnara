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
import { pathToFileURL } from "node:url";
import { loadUserTierConfigDetailed } from "@eidnara/opencode/config";
import { MAX_CONFIG_TIER_BYTES } from "@eidnara/opencode/config/config-paths";
import { foldAuthorityOf } from "@eidnara/opencode/config/fold-authority";
import { detectConflicts } from "@eidnara/opencode/shared/conflict-detector";
import { getDataDir } from "@eidnara/opencode/shared/data-path";
import { managedSubtreePath } from "@eidnara/opencode/shared/host-lifecycle/paths";
import { parse as parseJsonc } from "comment-json";
import productionInputs from "../../../../release/production-inputs.lock.json";
import * as opencodeAdapter from "../adapters/opencode";
import { DISABLED_LINE } from "../lib/__tests__/disabled-line";
import { countCheckoutAsBuilt, layPlugin, openCodeLayers } from "../lib/__tests__/opencode-layers";
import { expectStoreFromBefore } from "../lib/__tests__/store-from-before";
import * as atomicWrite from "../lib/atomic-write";
import * as openCodeHelpers from "../lib/opencode-helpers";
import * as paths from "../lib/paths";
import { log, type PromptIO, type PromptSpinner, type SelectOption } from "../lib/prompts";
import { proposeEidnaraConfig, QUALIFIED_OPENCODE_VERSION, runSetup } from "./setup-opencode";

const MODEL = "anthropic/claude-haiku-4-5";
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
    "RESEARCH_LEVEL",
] as const;

class ScriptedPrompts implements PromptIO {
    readonly messages: string[] = [];
    readonly optionLabels: string[] = [];
    readonly confirmDefaults: Array<[string, boolean | undefined]> = [];
    interactive?: boolean;
    /** The answer on pasted blocks. Unset, it is the one that setup gives to Enter. */
    keepPasted?: boolean;
    constructor(
        private readonly confirms: boolean[],
        private readonly selections: string[],
        private readonly beforePrompt: (message: string) => void = () => {},
    ) {}
    readonly log = {
        lines: this.messages,
        info: (m: string) => this.messages.push(`info:${m}`),
        success: (m: string) => this.messages.push(`success:${m}`),
        warn(m: string) {
            this.lines.push(`warn:${m}`);
        },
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
        this.confirmDefaults.push([message, initialValue]);
        this.beforePrompt(message);
        if (message.startsWith("Keep pasted blocks")) {
            return this.keepPasted ?? initialValue ?? true;
        }
        const answer = this.confirms.shift();
        if (answer === undefined) throw new Error(`unexpected confirm: ${message}`);
        return answer;
    };
    async text(message: string): Promise<string> {
        throw new Error(`unexpected text: ${message}`);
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

/** Presses Enter at each question. */
class EnterPrompts extends ScriptedPrompts {
    constructor() {
        super([], []);
    }
    override confirm = async (_message: string, initialValue?: boolean): Promise<boolean> =>
        initialValue ?? true;
    override async selectOne(_message: string, options: SelectOption[]): Promise<string> {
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

describe("runSetup derives the fold authority from the proposed document", () => {
    const saved = new Map<string, string | undefined>();
    let root: string;
    let opencodeConfig: string;
    let eidnaraConfig: string;
    let cwd: string;
    let checkoutIsBuilt: ReturnType<typeof countCheckoutAsBuilt>;

    beforeEach(() => {
        checkoutIsBuilt = countCheckoutAsBuilt();
        for (const key of ENV_KEYS) saved.set(key, process.env[key]);
        root = mkdtempSync(join(tmpdir(), "eidnara-setup-authority-"));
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
        checkoutIsBuilt.mockRestore();
        process.chdir(cwd);
        for (const [key, value] of saved) {
            if (value === undefined) delete process.env[key];
            else process.env[key] = value;
        }
        rmSync(root, { recursive: true, force: true });
    });

    const readJson = (path: string) =>
        parseJsonc(readFileSync(path, "utf-8")) as Record<string, Record<string, unknown>>;

    it("a fresh setup by Enter alone names no model, and its last line says so", async () => {
        const dry = new EnterPrompts();
        expect(await runSetup(true, { io: dry })).toBe(0);
        const prompts = new EnterPrompts();
        expect(await runSetup(false, { io: prompts })).toBe(0);
        expect(readJson(eidnaraConfig).history_summarizer).toBeUndefined();
        expect(dry.messages.at(-1)).toBe(prompts.messages.at(-1) as string);
        expect(prompts.messages.at(-1)).toBe(
            'outro:No summarizer model is named: Eidnara makes no summaries, and memory capture makes no memories. What is said until then waits in Eidnara\'s store, except in a project whose own file turns memory capture off. With memory.auto_capture set to false, no new message waits. To name one, run this again and choose "Choose a summarizer model".',
        );
    });

    // Rejects a setup that adds to the person's own directory, and one that registers the plugin a second time.
    it("writes its own entries to the directory that OPENCODE_CONFIG_DIR names, and none to the person's own", async () => {
        const named = join(root, "named");
        process.env.OPENCODE_CONFIG_DIR = named;
        const entry = pathToFileURL(
            realpathSync(join(import.meta.dir, "..", "..", "..", "opencode-plugin")),
        ).href;
        const variables = join(named, "opencode.jsonc");
        for (const [own, plugin] of [
            ['{ "theme": "mine" }', [entry]],
            [JSON.stringify({ plugin: [entry] }), undefined],
        ] as const) {
            writeFileSync(opencodeConfig, own);
            rmSync(named, { recursive: true, force: true });
            const prompts = new EnterPrompts();
            const elsewhere: string[] = [];
            const info = spyOn(log, "info").mockImplementation((message: string) => {
                elsewhere.push(message);
            });
            try {
                expect(await runSetup(false, { io: prompts })).toBe(0);
            } finally {
                info.mockRestore();
            }
            expect(prompts.messages).toContain(`success:OpenCode config is in place: ${variables}`);
            expect(elsewhere).toEqual(
                plugin === undefined
                    ? [
                          `Eidnara is already registered in another OpenCode config file; not adding it to ${variables}.`,
                      ]
                    : [],
            );

            expect(readFileSync(opencodeConfig, "utf-8")).toBe(own);
            expect(existsSync(join(root, ".config", "opencode", "tui.jsonc"))).toBe(false);
            expect(readJson(variables)).toEqual({
                ...(plugin === undefined ? {} : { plugin }),
                compaction: { auto: true },
            } as never);
            expect(readJson(join(named, "tui.jsonc")).plugin).toEqual([entry]);
        }

        // The repair that the user says yes to is no entry of setup's: it goes to each file that holds the conflict.
        writeFileSync(opencodeConfig, '{ "plugin": ["@tarquinen/opencode-dcp", "mine"] }');
        const yes = new EnterPrompts();
        const byEnter = yes.confirm;
        yes.confirm = async (question, initialValue) =>
            question.startsWith("Apply automatic conflict fixes") ||
            byEnter(question, initialValue);
        expect(await runSetup(false, { io: yes })).toBe(0);
        expect(readJson(opencodeConfig) as unknown).toEqual({ plugin: ["mine"] });
    });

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

    it("asks nothing about another OpenCode where the daemon has its copy of the pinned one from before", async () => {
        reportVersion("99.0.0");
        const { sha256 } = productionInputs.harnesses.opencode.closure;
        const copy = join(managedSubtreePath(getDataDir()), "harness-closures", sha256);
        mkdirSync(copy, { recursive: true });
        writeFileSync(join(copy, "manifest.json"), "{}");
        const prompts = new ScriptedPrompts([false, false], ["remove"]);
        expect(await runSetup(true, { io: prompts })).toBe(0);

        expect(prompts.confirmDefaults.map(([message]) => message)).not.toContain(
            "Continue with setup anyway?",
        );
        expect(prompts.transcript()).toContain(
            `info:This is OpenCode 99.0.0. The daemon makes its own OpenCode model calls with its copy of OpenCode ${QUALIFIED_OPENCODE_VERSION} from before.`,
        );
    });

    it("a_store_from_before_is_named_with_its_place_and_day", async () => {
        const run = async () => {
            const prompts = new EnterPrompts();
            expect(await runSetup(true, { io: prompts })).toBe(0);
            expect(prompts.messages.join("\n")).not.toContain(DISABLED_LINE);
            return prompts.messages.flatMap(
                (line) => line.split(/^info:(?=A store from)/)[1] ?? [],
            );
        };
        await expectStoreFromBefore(process.env.XDG_DATA_HOME ?? "", run);
        process.env.RESEARCH_LEVEL = "connection_file";
        for (const [key, value, lines] of [
            ["connection_file", "/srv/x/connection.json", 0],
            ["{env:RESEARCH_LEVEL}", "/srv/x/connection.json", 0],
            ["connection_file", " ", 1],
        ] as const) {
            writeFileSync(eidnaraConfig, JSON.stringify({ host: { [key]: value } }));
            expect(await run()).toHaveLength(lines);
        }
    });

    it("accepting the unpinned-release prompt continues setup and writes the plugin entry", async () => {
        reportVersion("1.18.22");
        const prompts = new ScriptedPrompts([true, false, false], ["remove"]);
        expect(await runSetup(false, { io: prompts })).toBe(0);

        const entry = pathToFileURL(
            realpathSync(join(import.meta.dir, "..", "..", "..", "opencode-plugin")),
        ).href;
        expect(readJson(opencodeConfig).plugin).toEqual([entry]);
        expect(readJson(join(root, ".config", "opencode", "tui.jsonc")).plugin).toEqual([entry]);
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

    it("asks OpenCode for its models without its plugins while its configuration names ours", async () => {
        const log = join(root, "calls.log");
        writeFileSync(
            join(root, "bin", "opencode"),
            `#!/bin/sh\necho "$*" >> "${log}"\nif [ "$1" = "models" ]; then echo ${MODEL}; else echo ${QUALIFIED_OPENCODE_VERSION}; fi\n`,
        );
        const project = join(process.cwd(), "opencode.json");
        const callsWith = async (path: string, plugin: unknown[], dryRun = true) => {
            rmSync(log, { force: true });
            writeFileSync(path, JSON.stringify({ plugin }));
            const prompts = new ScriptedPrompts([false, false], ["remove"]);
            expect(await runSetup(dryRun, { io: prompts })).toBe(0);
            rmSync(path);
            const said = prompts.transcript().includes("OpenCode was asked without its plugins");
            return [...readFileSync(log, "utf-8").trim().split("\n"), said];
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
        expect(await callsWith(opencodeConfig, ["@eidnara/opencode"], false)).toEqual(pure);
        expect(await callsWith(project, ["@eidnara/opencode"])).toEqual(pure);
        const local = pathToFileURL(layPlugin(join(root, "local"))).href;
        expect(await callsWith(opencodeConfig, [local])).toEqual(pure);
        expect(await callsWith(project, [local])).toEqual(pure);
        rmSync(log, { force: true });
        writeFileSync(project, JSON.stringify({ plugin: [local, 7] }));
        expect(await runSetup(true, { io: new EnterPrompts() })).toBe(1);
        rmSync(project);
        expect(readFileSync(log, "utf-8")).toContain("models --pure");
        // Another plugin can add models, so its presence alone changes nothing.
        expect(await callsWith(opencodeConfig, ["other-plugin"])).toEqual([
            "--version",
            "models",
            false,
        ]);
    });

    it("says_that_OpenCode_gave_no_answer_in_time_and_why_that_can_be", async () => {
        const said = async () => {
            const prompts = new EnterPrompts();
            const stops: string[] = [];
            prompts.spinner = () => ({
                start() {},
                stop: (line) => void stops.push(line ?? ""),
                message() {},
            });
            expect(await runSetup(true, { io: prompts })).toBe(0);
            const reason = prompts.messages.some((line) => line.includes("within 20 seconds"));
            return [stops.at(-1), reason];
        };
        const probe = spyOn(openCodeHelpers, "getAvailableModels");
        try {
            probe.mockReturnValue(undefined);
            expect(await said()).toEqual(["OpenCode did not answer in time", true]);
            probe.mockReturnValue([]);
            expect(await said()).toEqual(["No models found", false]);
        } finally {
            probe.mockRestore();
        }
    });

    it("says that OpenCode does not list the model that is to read what is typed, by a whole list alone", async () => {
        const chosen = "openai/gpt-6";
        const said = async (plugin: string[], models: string) => {
            writeFileSync(
                join(root, "bin", "opencode"),
                `#!/bin/sh\nif [ "$1" = "models" ]; then echo ${models}; else echo ${QUALIFIED_OPENCODE_VERSION}; fi\n`,
            );
            writeFileSync(opencodeConfig, JSON.stringify({ plugin }));
            mkdirSync(dirname(eidnaraConfig), { recursive: true });
            const text = JSON.stringify({ history_summarizer: { model: chosen } });
            writeFileSync(eidnaraConfig, text);
            const prompts = new ScriptedPrompts([false, false], ["keep"]);
            expect(await runSetup(true, { io: prompts })).toBe(0);
            return prompts.messages.filter((line) => line.includes(" lists no model "));
        };
        expect(await said([], MODEL)).toEqual([
            expect.stringMatching(/^warn:OpenCode lists no model openai\/gpt-6\. /),
        ]);
        expect(await said([], chosen)).toEqual([]);
        // Asked without its plugins, OpenCode leaves out the models that one of them adds.
        expect(await said(["another-plugin", "@eidnara/opencode"], MODEL)).toEqual([]);
    });

    it("a dry run prints the same native proposal and writes nothing", async () => {
        const prompts = new ScriptedPrompts([false, false], ["remove"]);
        expect(await runSetup(true, { io: prompts })).toBe(0);

        expect(existsSync(opencodeConfig)).toBe(false);
        expect(existsSync(eidnaraConfig)).toBe(false);
        const text = prompts.transcript();
        expect(text).toContain("[dry-run] would add the plugin");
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

    it.each([
        ["lists it as well", ["@tarquinen/opencode-dcp", "mine"], false],
        ["does not list it", ["mine"], true],
    ])("takes the yes to opencode-dcp in the file that it names for that file alone, where the project's file %s", async (_, plugin, byEnter) => {
        writeFileSync(
            opencodeConfig,
            JSON.stringify({ plugin: ["@tarquinen/opencode-dcp"], compaction: { auto: true } }),
        );
        const own = join(process.cwd(), "opencode.json");
        writeFileSync(own, JSON.stringify({ plugin }));
        const prompts = new ScriptedPrompts([false, false, true, false], ["model", MODEL]);
        // The refused fixes leave a conflict, which setup ends on.
        expect(await runSetup(false, { io: prompts })).toBe(1);

        expect(prompts.confirmDefaults.slice(-2)).toEqual([
            ["Remove opencode-dcp from your config?", false],
            ["Apply automatic conflict fixes to your OpenCode and OMO config files?", byEnter],
        ]);
        expect(readJson(opencodeConfig).plugin).not.toContain("@tarquinen/opencode-dcp");
        expect(readJson(own)).toEqual({ plugin } as never);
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
        const removed = `warn:When setup writes ${eidnaraConfig}, it takes out history_summarizer.module_model and history_summarizer.module_fallback_models, by your answer on the summarizer.`;
        expect(prompts.messages.filter((line) => line.includes("module_"))).toEqual([removed]);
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
        expect(keep.transcript()).not.toContain("your answer on the summarizer");
        expect(keep.transcript()).toContain(
            `Fold authority: Eidnara folds (summarizer chain: ${MODEL}, google/gemini-3.5-flash)`,
        );
        expect(readJson(opencodeConfig).compaction).toEqual({ auto: false, prune: false });

        const removed = `warn:When setup writes ${eidnaraConfig}, it takes out history_summarizer.module_model and history_summarizer.module_fallback_models, by your answer on the summarizer.`;
        const saved = readFileSync(eidnaraConfig, "utf-8");
        const dry = new ScriptedPrompts([false, false, true], ["remove"]);
        expect(await runSetup(true, { io: dry })).toBe(0);
        expect(
            dry.messages.filter((line) => line.includes("your answer on the summarizer")),
        ).toEqual([removed]);
        expect(readFileSync(eidnaraConfig, "utf-8")).toBe(saved);

        const remove = new ScriptedPrompts([false, false, true], ["remove"]);
        expect(await runSetup(false, { io: remove })).toBe(0);
        expect(
            remove.messages.filter((line) => line.includes("your answer on the summarizer")),
        ).toEqual([removed]);
        expect(readJson(eidnaraConfig).history_summarizer).toEqual({ variant: "high" });
        expect(readJson(opencodeConfig).compaction).toEqual({ auto: true, prune: false });
        const again = new ScriptedPrompts([false, false, true], ["remove"]);
        expect(await runSetup(false, { io: again })).toBe(0);
        expect(again.transcript()).not.toContain("your answer on the summarizer");

        // A chain that the user has turned off stays as written, and OpenCode gets its own compaction back.
        const off = { ...chain, disable: true };
        writeFileSync(eidnaraConfig, JSON.stringify({ history_summarizer: off }));
        writeFileSync(
            opencodeConfig,
            JSON.stringify({ compaction: { auto: false, prune: false } }),
        );
        const keepOff = new ScriptedPrompts([false, false, true], ["keep"]);
        expect(await runSetup(false, { io: keepOff })).toBe(0);
        // The last line of all says what is missing, and the one that ends each run stands ahead of it.
        const missing = (prompts: ScriptedPrompts) => prompts.messages.slice(-2);
        const none =
            "Eidnara makes no summaries, and memory capture makes no memories. What is said until then waits in Eidnara's store, except in a project whose own file turns memory capture off. With memory.auto_capture set to false, no new message waits.";
        const way = 'run this again and choose "Choose a summarizer model".';
        const written = "message:Written; restart OpenCode to apply the changes.";
        expect(missing(remove)).toEqual([
            written,
            `outro:No summarizer model is named: ${none} To name one, ${way}`,
        ]);
        expect(missing(keepOff)).toEqual([
            written,
            `outro:history_summarizer.disable is true: ${none} To have them, take that key out of the file, or ${way}`,
        ]);
        expect(missing(keep).at(-1)).toBe("outro:Written; restart OpenCode to apply the changes.");
        expect(keep.transcript()).toContain("HistorySummarizer: existing chain kept");
        expect(keepOff.transcript()).toContain(
            "HistorySummarizer: kept as it stands, without a model",
        );
        expect(readJson(eidnaraConfig).history_summarizer).toEqual(off);
        expect(keepOff.optionLabels).toContain(
            "History summarizer: Keep the existing summarizer settings (history_summarizer.disable is true)",
        );
        expect(keepOff.transcript()).toContain(
            "Fold authority: Eidnara does not fold (history_summarizer.disable is true: ",
        );
        expect(keepOff.transcript()).toContain("turns the summarizer off");
        expect(keepOff.transcript()).not.toContain("names no summarizer model");
        expect(readJson(opencodeConfig).compaction).toEqual({ auto: true, prune: false });
    });

    it.each([
        ["on", {}],
        // The list has the model in both of its spellings.
        ["on by a provider of Pi alone", { model: "google-antigravity/gemini-3-flash" }],
        ["on by the provider that both have", { model: "google/gemini-3-flash" }],
        ["on with a disable of false", { disable: false }],
        ["on with a level by reference", { thinking_level: "{env:RESEARCH_LEVEL}" }],
        ["on without a model", { model: undefined }],
        ["off", { disable: true }],
        // The loaders refuse such a file and give no chain for it.
        ["off in the old spelling", { enabled: false }],
        ["off in a wrong form", { disable: "true" }],
        // A truth test of the value would read this one as on. The loaders read it as the string above.
        ["off in a wrong form that is no yes", { disable: 0 }],
    ])("a run by Enter leaves the file of a chain and a researcher that is %s", async (_state, own) => {
        const saved = {
            $schema: "https://example.test/eidnara.schema.json",
            history_summarizer: {
                model: "openai/gpt-5.6",
                fallback_models: ["google/gemini-3.5-flash"],
                module_model: "openai/gpt-5.6-mini",
            },
            context_researcher: { model: "openai/gpt-5.4", prompt: "Be brief.", ...own },
            memory: { pasted_text: { enabled: true } },
        };
        // Tabs and a comment: a file that is only written anew would lose the first.
        const text = `// mine\n${JSON.stringify(saved, null, "\t")}\n`;
        writeFileSync(eidnaraConfig, text);
        const { ino } = statSync(eidnaraConfig);
        process.env.RESEARCH_LEVEL = "high";
        const models = ["google-antigravity/gemini-3-flash", "google/gemini-3-flash"].join("\\n");
        writeFileSync(
            join(root, "bin", "opencode"),
            `#!/bin/sh\nif [ "$1" = "models" ]; then printf '${models}\\n'; else echo ${QUALIFIED_OPENCODE_VERSION}; fi\n`,
        );
        const prompts = new EnterPrompts();
        expect(await runSetup(false, { io: prompts })).toBe(0);
        const written = readFileSync(eidnaraConfig, "utf-8");
        if ("enabled" in own || ("disable" in own && typeof own.disable !== "boolean")) {
            // Setup takes the old key out and writes the value in its right form, and the no stays.
            const { enabled: _old, ...rest } = { enabled: false, ...saved.context_researcher };
            const context_researcher = { ...rest, disable: true };
            const values = JSON.parse(JSON.stringify(parseJsonc(written)));
            expect(values).toEqual({ ...saved, context_researcher });
        } else {
            expect(written).toBe(text);
            // A write goes to a sibling that is renamed over the file.
            expect(statSync(eidnaraConfig).ino).toBe(ino);
            expect(prompts.transcript()).not.toContain(`Config written to ${eidnaraConfig}`);
        }
    });

    it("asks for a model of the researcher that has none where the user wants to change that", async () => {
        const researcher = { prompt: "Be brief." };
        writeFileSync(
            eidnaraConfig,
            JSON.stringify({
                history_summarizer: { model: MODEL },
                context_researcher: researcher,
            }),
        );
        // It is to change, and to stay on. There is no Claude subscription.
        const prompts = new ScriptedPrompts([true, true, false], ["keep", MODEL]);
        expect(await runSetup(false, { io: prompts })).toBe(0);
        const question =
            "context_researcher names no model in your file, so OpenCode runs it with its own and Pi runs none. Change that?";
        expect(prompts.confirmDefaults).toContainEqual([question, false]);
        expect(readJson(eidnaraConfig).context_researcher).toEqual({ ...researcher, model: MODEL });
    });

    it.each([
        ["U+2028", "\u2028"],
        ["U+2029", "\u2029"],
    ])("asks nothing about a file with JSON behind %s in a comment, and takes nothing from there", async (_name, end) => {
        const saved = `{ "language": "fr" // later:${end}, "memory": { "pasted_text": { "enabled": true } }\n}\n`;
        const host = `{ "autoupdate": false // later:${end}, "plugin": ["@eidnara/opencode"]\n}\n`;
        const said = "behind U+2028 or U+2029, which the daemon takes for comment";

        writeFileSync(eidnaraConfig, saved);
        const first = new ScriptedPrompts([], []);
        expect(await runSetup(false, { io: first })).toBe(1);
        expect(first.confirmDefaults).toEqual([]);
        expect(first.transcript()).toContain(said);
        expect(first.transcript()).not.toContain("Pasted blocks:");
        expect(readFileSync(eidnaraConfig, "utf-8")).toBe(saved);
        expect(existsSync(opencodeConfig)).toBe(false);

        rmSync(eidnaraConfig);
        writeFileSync(opencodeConfig, host);
        const second = new ScriptedPrompts([], []);
        expect(await runSetup(false, { io: second })).toBe(1);
        expect(second.confirmDefaults).toEqual([]);
        expect(second.transcript()).toContain(said);
        expect(readFileSync(opencodeConfig, "utf-8")).toBe(host);
        expect(existsSync(eidnaraConfig)).toBe(false);
    });

    it.each([
        ["Enter", undefined, false],
        ["yes", true, true],
        ["no", false, false],
    ])("writes the answer on pasted blocks for %s, and asks once", async (_answer, keep, written) => {
        const question: [string, boolean] = ["Keep pasted blocks for later search?", false];
        const first = new ScriptedPrompts([false, false], ["model", MODEL]);
        first.keepPasted = keep;
        expect(await runSetup(false, { io: first })).toBe(0);
        expect(first.confirmDefaults).toContainEqual(question);
        expect(readJson(eidnaraConfig).memory).toEqual({ pasted_text: { enabled: written } });

        const again = new ScriptedPrompts([false, false], ["keep"]);
        again.keepPasted = !written;
        expect(await runSetup(false, { io: again })).toBe(0);
        expect(again.confirmDefaults).not.toContainEqual(question);
        expect(again.transcript()).toContain(
            `memory.pasted_text.enabled is ${written ? "on" : "off"} in ${eidnaraConfig}`,
        );
        expect(readJson(eidnaraConfig).memory).toEqual({ pasted_text: { enabled: written } });
    });

    it("asks about pasted blocks behind a kept chain, and writes no key without a question", async () => {
        const run = async (selections: string[], confirms: boolean[], interactive?: boolean) => {
            writeFileSync(eidnaraConfig, JSON.stringify({ history_summarizer: { model: MODEL } }));
            const prompts = new ScriptedPrompts(confirms, selections);
            prompts.keepPasted = true;
            prompts.interactive = interactive;
            expect(await runSetup(false, { io: prompts })).toBe(0);
            return readJson(eidnaraConfig).memory;
        };
        expect(await run(["keep"], [false, false])).toEqual({ pasted_text: { enabled: true } });
        expect(await run(["keep"], [false, false], false)).toBeUndefined();
        expect(await run(["remove"], [false, false, true])).toBeUndefined();
    });

    it("stops ahead of any write where the answer puts the file above what is read, and not at that size", async () => {
        const chain = { history_summarizer: { model: MODEL } };
        const hostFiles = [opencodeConfig, join(root, ".config", "opencode", "tui.jsonc")];
        // Each run is a first setup: a host file that an earlier one left would bring the question on conflicts.
        const save = (padding: number): string => {
            const text = `// ${"x".repeat(padding)}\n${JSON.stringify(chain, null, 2)}\n`;
            writeFileSync(eidnaraConfig, text);
            for (const file of hostFiles) rmSync(file, { force: true });
            return text;
        };
        const run = async (dryRun: boolean) => {
            const prompts = new ScriptedPrompts([false, false], ["keep"]);
            prompts.keepPasted = true;
            const code = await runSetup(dryRun, { io: prompts });
            const question: [string, boolean] = ["Keep pasted blocks for later search?", false];
            expect(prompts.confirmDefaults).toContainEqual(question);
            return { code, said: prompts.transcript() };
        };

        save(0);
        expect((await run(false)).code).toBe(0);
        const fits = MAX_CONFIG_TIER_BYTES - statSync(eidnaraConfig).size;
        save(fits);
        expect((await run(true)).code).toBe(0);
        expect((await run(false)).code).toBe(0);
        expect(statSync(eidnaraConfig).size).toBe(MAX_CONFIG_TIER_BYTES);
        expect(hostFiles.map((file) => existsSync(file))).toEqual([true, true]);

        const text = save(fits + 1);
        for (const dryRun of [true, false]) {
            const { code, said } = await run(dryRun);
            expect(code).toBe(1);
            expect(said).toContain(
                `Setup edits no host setting because ${eidnaraConfig} would hold ${MAX_CONFIG_TIER_BYTES + 1} bytes`,
            );
            expect(readFileSync(eidnaraConfig, "utf-8") === text).toBe(true);
            expect(hostFiles.map((file) => existsSync(file))).toEqual([false, false]);
        }
    });

    it("an edit made behind the question on pasted blocks stops setup before any write", async () => {
        const edited = {
            history_summarizer: { model: MODEL },
            memory: { pasted_text: { enabled: false } },
        };
        const prompts = new ScriptedPrompts([false, false], ["model", MODEL], (message) => {
            if (message.startsWith("Enable context_researcher")) {
                writeFileSync(eidnaraConfig, JSON.stringify(edited));
            }
        });
        prompts.keepPasted = true;
        expect(await runSetup(false, { io: prompts })).toBe(1);

        expect(readJson(eidnaraConfig)).toEqual(edited);
        expect(existsSync(opencodeConfig)).toBe(false);
        expect(prompts.transcript()).toContain(`${eidnaraConfig} changed while setup was running`);
    });

    it("a proposal is made from the text that the question went by, not from one between", async () => {
        writeFileSync(
            opencodeConfig,
            JSON.stringify({ plugin: ["@tarquinen/opencode-dcp"], compaction: { auto: false } }),
        );
        const written = (enabled: boolean) =>
            JSON.stringify({
                history_summarizer: { model: MODEL },
                memory: { pasted_text: { enabled } },
            });
        writeFileSync(eidnaraConfig, written(false));
        const prompts = new ScriptedPrompts([false, false, true, true], ["keep"], (message) => {
            if (message.startsWith("Enable context_researcher")) {
                writeFileSync(eidnaraConfig, written(true));
            }
            if (message.startsWith("Remove opencode-dcp")) {
                writeFileSync(eidnaraConfig, written(false));
            }
        });
        prompts.keepPasted = true;
        expect(await runSetup(false, { io: prompts })).toBe(0);

        const asked = prompts.confirmDefaults.map(([message]) => message);
        expect(asked).toContain("Remove opencode-dcp from your config?");
        expect(asked).not.toContain("Keep pasted blocks for later search?");
        expect(readJson(eidnaraConfig).memory).toEqual({ pasted_text: { enabled: false } });
    });

    it("a user file that comes to count behind the question stops setup before any write", async () => {
        const fallback = eidnaraConfig.replace(/c$/, "");
        const saved = JSON.stringify({ memory: { pasted_text: { enabled: false } } });
        const prompts = new ScriptedPrompts([false, false], ["model", MODEL], (message) => {
            if (message.startsWith("Enable context_researcher")) writeFileSync(fallback, saved);
        });
        prompts.keepPasted = true;
        expect(await runSetup(false, { io: prompts })).toBe(1);

        expect(readFileSync(fallback, "utf-8")).toBe(saved);
        expect(existsSync(eidnaraConfig)).toBe(false);
        expect(existsSync(opencodeConfig)).toBe(false);
        expect(prompts.transcript()).toContain(`${fallback} became the user configuration`);
    });

    // The loaders and the daemon choose an eidnara.json that cannot be looked at and refuse it, so an
    // eidnara.jsonc beside it would take its place. A link to itself cannot be looked at by anyone.
    it("a user file that cannot be looked at stops setup, there from the start or saved behind the question", async () => {
        const fallback = eidnaraConfig.replace(/c$/, "");
        const link = () => symlinkSync(basename(fallback), fallback);
        const later = new ScriptedPrompts([false, false], ["model", MODEL], (message) => {
            if (message.startsWith("Enable context_researcher")) link();
        });
        const untouched = async (prompts: ScriptedPrompts, dryRun = false) => {
            expect(await runSetup(dryRun, { io: prompts })).toBe(1);
            expect(readlinkSync(fallback)).toBe(basename(fallback));
            expect(existsSync(eidnaraConfig)).toBe(false);
            expect(existsSync(opencodeConfig)).toBe(false);
            return prompts.transcript();
        };
        expect(await untouched(later)).toContain(`${fallback} became the user configuration`);
        for (const dryRun of [false, true]) {
            const first = new ScriptedPrompts([], []);
            expect(await untouched(first, dryRun)).toContain(fallback);
            expect(first.confirmDefaults).toEqual([]);
        }
    });

    // Its settings can be on a disk that is not mounted, and a new file in their place would hide them.
    it.each([
        false,
        true,
    ])("a user file that is a link without a target stops setup, dry run %s", async (dryRun) => {
        const target = join(dirname(eidnaraConfig), "dotfiles.jsonc");
        const beside = eidnaraConfig.replace(/c$/, "");
        writeFileSync(beside, "{}");
        symlinkSync(target, eidnaraConfig);
        const prompts = new ScriptedPrompts([], []);
        expect(await runSetup(dryRun, { io: prompts })).toBe(1);

        expect(prompts.confirmDefaults).toEqual([]);
        expect(prompts.transcript()).toContain(`${eidnaraConfig}: a link that stands there`);
        expect(prompts.transcript()).toContain("put the user configuration right as said above");
        expect(prompts.transcript()).not.toContain("malformed");
        expect(existsSync(target)).toBe(false);
        expect(readFileSync(beside, "utf-8")).toBe("{}");
        expect(existsSync(opencodeConfig)).toBe(false);
    });

    // The harness's own files lie under that home too. Rejects a setup that asks for answers no reader would read, and one
    // that stops behind the registration.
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
    ])("a home that no reader reads, %s, stops setup ahead of any question or write", async (home, stands, why) => {
        const file = join(root, stands, "eidnara", "eidnara.jsonc");
        mkdirSync(dirname(file), { recursive: true });
        writeFileSync(file, '{ "memory": { "enabled": true } }');
        process.env.XDG_CONFIG_HOME = `${root}/${home}`;
        const before = readdirSync(root, { recursive: true }).sort();
        const prompts = new ScriptedPrompts([], []);
        expect(await runSetup(false, { io: prompts })).toBe(1);

        expect(prompts.messages.slice(1)).toEqual([
            `error:Eidnara did not read your configuration: ${why}`,
            "outro:Setup stopped: put the user configuration right as said above and rerun setup.",
        ]);
        expect(readdirSync(root, { recursive: true }).sort()).toEqual(before);
        expect(readFileSync(file, "utf-8")).toBe('{ "memory": { "enabled": true } }');
    });

    it.each([
        false,
        true,
    ])("a file that the writer refuses stops setup ahead of the question, dry run %s", async (dryRun) => {
        const twice = '{ "language": "fr", "language": "de" }';
        writeFileSync(eidnaraConfig, twice);
        const prompts = new ScriptedPrompts([], ["model", MODEL]);
        expect(await runSetup(dryRun, { io: prompts })).toBe(1);

        expect(prompts.confirmDefaults).toEqual([]);
        expect(prompts.transcript()).toContain('a duplicate "language" property');
        expect(readFileSync(eidnaraConfig, "utf-8")).toBe(twice);
        expect(existsSync(opencodeConfig)).toBe(false);
    });

    it("keeps a comment behind a last comma when it writes the user file", async () => {
        const comments = ["// my own chain", "// and nothing else", "// French", "// for now"];
        writeFileSync(
            eidnaraConfig,
            `{\n  "history_summarizer": {\n    "model": "${MODEL}", ${comments[0]}\n    ${comments[1]}\n  },\n  "language": "fr", ${comments[2]}\n  ${comments[3]}\n}\n`,
        );
        const prompts = new ScriptedPrompts([false, false], ["keep"]);
        expect(await runSetup(false, { io: prompts })).toBe(0);
        const written = readFileSync(eidnaraConfig, "utf-8");
        for (const comment of comments) expect(written.split(comment)).toHaveLength(2);
        expect(readJson(eidnaraConfig)).toMatchObject({
            history_summarizer: { model: MODEL },
            language: "fr",
            memory: { pasted_text: { enabled: false } },
        });
    });

    it("says that messages wait for a model and when they can be dropped where the proposed file names none", async () => {
        const warning =
            "warn:The proposed user configuration names no summarizer model. Until it names one, memory extraction waits. " +
            "A message that waits can be dropped once it has waited more than seven days and you have worked in its project with its harness for an hour, and once it has waited more than 30 days in any case; memories already saved are unaffected.";
        for (const [existing, selections, warned] of [
            [{}, ["remove"], true],
            [{}, ["keep"], true],
            [{ context_researcher: { enabled: false } }, ["remove"], true],
            [{ history_summarizer: { model: MODEL } }, ["remove"], true],
            [{ history_summarizer: { model: MODEL } }, ["keep"], false],
            [{}, ["model", MODEL], false],
            [{ memory: { enabled: false } }, ["remove"], false],
            [{ memory: { auto_promote: false } }, ["remove"], false],
            [{ memory: { auto_capture: false } }, ["remove"], false],
            [{ memory: { auto_capture: "false" } }, ["remove"], false],
            [{ enabled: false }, ["remove"], false],
        ] as const) {
            writeFileSync(eidnaraConfig, JSON.stringify(existing));
            const prompts = new ScriptedPrompts([false, false], [...selections]);
            expect(await runSetup(true, { io: prompts })).toBe(0);
            expect([existing, selections, prompts.messages.includes(warning)]).toEqual([
                existing,
                selections,
                warned,
            ]);
            expect(prompts.messages.at(-1)?.includes("until then waits")).toBe(warned);
        }
        // To the daemon an `enabled` that is written as text is off, and it queues nothing. The loader takes it for on.
        writeFileSync(eidnaraConfig, '{ "enabled": "false" }');
        const written = new ScriptedPrompts([false, false], ["remove"]);
        expect(await runSetup(true, { io: written })).toBe(0);
        expect(written.messages.at(-1)).toStartWith("outro:No summarizer model is named: ");
        expect(written.messages.at(-1)).not.toContain("until then waits");

        // A setup that a project file stops writes nothing, so the model that is configured stays.
        const configured = JSON.stringify({ history_summarizer: { model: MODEL } });
        writeFileSync(eidnaraConfig, configured);
        mkdirSync(".eidnara");
        writeFileSync(join(".eidnara", "eidnara.jsonc"), JSON.stringify({ no_such_key: true }));
        const stopped = new ScriptedPrompts([false, false], ["remove"]);
        expect(await runSetup(false, { io: stopped })).toBe(1);
        expect(readFileSync(eidnaraConfig, "utf-8")).toBe(configured);
        expect(stopped.messages).not.toContain(warning);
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

    /** Makes the working directory a checkout and setup's start `start` of it. Returns the checkout's root. */
    function startIn(start: string): string {
        const project = process.cwd();
        mkdirSync(join(project, ".git"));
        mkdirSync(join(project, start), { recursive: true });
        process.chdir(join(project, start));
        return project;
    }

    it.each([
        [".", "."],
        ["sub", "."],
        ["sub", "sub"],
    ])("a project edit made while a prompt is open stops setup before any write, started in %s, edited in %s", async (start, edited) => {
        writeFileSync(opencodeConfig, JSON.stringify({ compaction: { auto: false } }));
        const project = startIn(start);
        const prompts = new ScriptedPrompts([false, false, true], ["remove"], (message) => {
            if (message.startsWith("Apply automatic conflict fixes")) {
                mkdirSync(join(project, edited, ".eidnara"));
                writeFileSync(
                    join(project, edited, ".eidnara", "eidnara.jsonc"),
                    JSON.stringify({ compaction: { bogus: true } }),
                );
            }
        });
        expect(await runSetup(false, { io: prompts })).toBe(1);

        expect(readJson(opencodeConfig).compaction).toEqual({ auto: false });
        expect(existsSync(eidnaraConfig)).toBe(false);
        expect(prompts.transcript()).toContain("the project Eidnara config does not load");
    });

    it("a checkout that is made nearer while a prompt is open is the one that setup's last look goes by", async () => {
        writeFileSync(opencodeConfig, JSON.stringify({ compaction: { auto: false } }));
        const project = startIn("near/sub");
        mkdirSync(join(project, ".eidnara"));
        writeFileSync(join(project, ".eidnara", "eidnara.jsonc"), "{}");
        const prompts = new ScriptedPrompts([false, false, true], ["remove"], (message) => {
            if (message.startsWith("Apply automatic conflict fixes")) {
                for (const dir of [".git", ".eidnara"]) mkdirSync(join(project, "near", dir));
                writeFileSync(join(project, "near", ".eidnara", "eidnara.jsonc"), "{");
            }
        });
        expect(await runSetup(false, { io: prompts })).toBe(1);

        expect(readJson(opencodeConfig).compaction).toEqual({ auto: false });
        expect(prompts.transcript()).toContain("the project Eidnara config does not load");
    });

    it("a yes to a researcher whose disable has a wrong form turns it on with the model it has", async () => {
        writeFileSync(
            eidnaraConfig,
            JSON.stringify({ context_researcher: { model: MODEL, disable: "true" } }),
        );
        const prompts = new ScriptedPrompts([true, false], ["model", MODEL, MODEL]);
        await runSetup(false, { io: prompts });

        expect(prompts.confirmDefaults).toContainEqual(["Enable context_researcher?", false]);
        expect(readJson(eidnaraConfig).context_researcher).toEqual({ model: MODEL });
    });

    // The questions go by the text that setup took ahead of the first of them.
    it("an edit made at the first question stops setup before any write", async () => {
        writeFileSync(opencodeConfig, JSON.stringify({ compaction: { auto: false } }));
        writeFileSync(eidnaraConfig, JSON.stringify({ enabled: false }));
        const prompts = new ScriptedPrompts([false, false, true], ["remove"], (message) => {
            if (message === "History summarizer") writeFileSync(eidnaraConfig, "{}");
        });
        expect(await runSetup(false, { io: prompts })).toBe(1);

        expect(readFileSync(eidnaraConfig, "utf-8")).toBe("{}");
        expect(readJson(opencodeConfig)).toEqual({ compaction: { auto: false } });
        expect(prompts.transcript()).toContain("changed while setup was running");
    });

    it("a disabled setup leaves both compaction settings as found and says so", async () => {
        writeFileSync(opencodeConfig, JSON.stringify({ compaction: { auto: false, prune: true } }));
        writeFileSync(eidnaraConfig, JSON.stringify({ enabled: false }));
        const prompts = new ScriptedPrompts([false, false], ["remove"]);
        expect(await runSetup(false, { io: prompts })).toBe(0);

        expect(readJson(opencodeConfig).compaction).toEqual({ auto: false, prune: true });
        const disabled = prompts.messages.findIndex((line) => line.includes("Eidnara is disabled"));
        expect(prompts.messages.slice(disabled, disabled + 2)).toEqual([
            `warn:Eidnara is disabled (\`enabled: false\`) in ${eidnaraConfig}; setup keeps that setting and leaves OpenCode's compaction settings as they are.`,
            `info:${DISABLED_LINE}`,
        ]);
        expect(prompts.messages.filter((line) => line.includes(DISABLED_LINE))).toHaveLength(1);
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

    it("a first setup offers to disable the OMO hooks", async () => {
        const omo = join(root, ".config", "opencode", "oh-my-opencode.json");
        writeFileSync(omo, JSON.stringify({ disabled_hooks: [] }));
        const prompts = new ScriptedPrompts([false, false, true], ["remove"]);
        expect(await runSetup(false, { io: prompts })).toBe(0);

        expect(prompts.transcript()).toContain("Found oh-my-opencode config");
        expect(readJson(omo).disabled_hooks).toEqual([
            "context-window-monitor",
            "preemptive-compaction",
            "anthropic-context-window-limit-recovery",
        ]);
    });

    it("Enter alone changes nothing of another plugin, and says that Eidnara stays off", async () => {
        const omo = join(root, ".config", "opencode", "oh-my-opencode.json");
        const hooks = JSON.stringify({ disabled_hooks: [] });
        const DCP = "@tarquinen/opencode-dcp";
        for (const [plugins, configured, skipped] of [
            // The first setup, and then a later one with each of the two plugins.
            [undefined, false, "while oh-my-opencode runs one of them"],
            [["oh-my-opencode"], true, "Skipped automatic conflict fixes"],
            [[DCP], true, "while opencode-dcp is loaded"],
        ] as const) {
            writeFileSync(omo, hooks);
            rmSync(opencodeConfig, { force: true });
            rmSync(eidnaraConfig, { force: true });
            if (plugins !== undefined)
                writeFileSync(opencodeConfig, JSON.stringify({ plugin: plugins }));
            if (configured)
                writeFileSync(
                    eidnaraConfig,
                    JSON.stringify({ history_summarizer: { model: MODEL } }),
                );
            const prompts = new EnterPrompts();
            await runSetup(false, { io: prompts });

            expect(readFileSync(omo, "utf-8")).toBe(hooks);
            expect(readJson(opencodeConfig).plugin).toEqual(
                expect.arrayContaining([...(plugins ?? [])]),
            );
            expect(prompts.transcript()).toContain(skipped);
        }
    });

    it("Enter still settles a conflict that is OpenCode's own setting alone", async () => {
        const omo = join(root, ".config", "opencode", "oh-my-opencode.json");
        writeFileSync(omo, "{}");
        writeFileSync(opencodeConfig, JSON.stringify({ compaction: { auto: true } }));
        writeFileSync(eidnaraConfig, JSON.stringify({ history_summarizer: { model: MODEL } }));
        const prompts = new EnterPrompts();
        expect(await runSetup(false, { io: prompts })).toBe(0);

        expect(prompts.transcript()).toContain("Found conflicting configuration");
        expect(prompts.transcript()).not.toContain("Skipped automatic conflict fixes");
        expect(readJson(opencodeConfig).compaction).toEqual({ auto: false, prune: false });
        expect(readFileSync(omo, "utf-8")).toBe("{}");
    });

    it("a first setup of a disabled Eidnara leaves the OMO hooks alone", async () => {
        writeFileSync(eidnaraConfig, JSON.stringify({ enabled: false }));
        const omo = join(root, ".config", "opencode", "oh-my-opencode.json");
        writeFileSync(omo, JSON.stringify({ disabled_hooks: [] }));
        const prompts = new ScriptedPrompts([false, false, true], ["remove"]);
        expect(await runSetup(false, { io: prompts })).toBe(0);

        expect(prompts.transcript()).not.toContain("Found oh-my-opencode config");
        expect(readJson(omo).disabled_hooks).toEqual([]);
    });

    it("a user's eidnara.jsonc that cannot be looked at stops setup before any write, also beside an eidnara.json", async () => {
        symlinkSync("eidnara.jsonc", eidnaraConfig);
        const beside = eidnaraConfig.slice(0, -1);
        writeFileSync(beside, "{}");
        const prompts = new ScriptedPrompts([false, false], ["model", MODEL]);
        expect(await runSetup(false, { io: prompts })).toBe(1);

        expect(prompts.transcript()).toContain("ELOOP");
        expect(readFileSync(beside, "utf8")).toBe("{}");
        expect(existsSync(opencodeConfig)).toBe(false);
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

    it.each([
        ".",
        "sub",
    ])("a project tier that stops the plugin blocks every host edit, started in %s", async (start) => {
        const project = startIn(start);
        mkdirSync(join(project, ".eidnara"));
        writeFileSync(
            join(project, ".eidnara", "eidnara.jsonc"),
            JSON.stringify({ history_summarizer: { bogus: true }, memory: { enabled: false } }),
        );
        const prompts = new ScriptedPrompts([false, false], ["model", MODEL]);
        expect(await runSetup(false, { io: prompts })).toBe(1);

        expect(existsSync(opencodeConfig)).toBe(false);
        expect(prompts.transcript()).toContain("the project Eidnara config does not load");
        expect(prompts.transcript()).toContain("Eidnara memory is off in this project");
        // A dry run has the first look at the project's file alone.
        const dry = new ScriptedPrompts([false, false], ["model", MODEL]);
        expect(await runSetup(true, { io: dry })).toBe(1);
        expect(dry.transcript()).toContain("Eidnara memory is off in this project");

        if (start === "sub") {
            // Under another user's root the plugin keeps the session's own directory, which holds no file, and so does setup.
            const user = spyOn(process, "getuid").mockReturnValue(statSync(project).uid + 1);
            try {
                const own = new ScriptedPrompts([false, false], ["model", MODEL]);
                await runSetup(true, { io: own });
                expect(own.transcript()).not.toContain("Eidnara memory is off in this project");
                expect(own.transcript()).not.toContain("the project Eidnara config does not load");
            } finally {
                user.mockRestore();
            }
        }
    });

    it("declining the OpenCode edit leaves the authority and the host settings as they are", async () => {
        writeFileSync(opencodeConfig, JSON.stringify({ compaction: { auto: false } }));
        const prompts = new ScriptedPrompts([false, false, false], ["remove"]);
        expect(await runSetup(false, { io: prompts })).toBe(1);

        expect(readJson(opencodeConfig).compaction).toEqual({ auto: false });
        expect(readJson(eidnaraConfig).history_summarizer).toBeUndefined();
        expect(prompts.transcript()).toContain("Eidnara runs with a warning");
    });

    it.each([
        ["stays off behind a no", false, 1],
        ["is on again behind a yes", true, 0],
    ])("OpenCode's compaction %s where setup is run again with `compaction.enabled` false", async (_, yes, status) => {
        const history_summarizer = { model: MODEL };
        const compaction = { enabled: false };
        writeFileSync(eidnaraConfig, JSON.stringify({ history_summarizer, compaction }));
        writeFileSync(
            opencodeConfig,
            JSON.stringify({ compaction: { auto: false, prune: false } }),
        );
        const prompts = new ScriptedPrompts([false, false, yes], ["keep"]);
        expect(await runSetup(false, { io: prompts })).toBe(status);
        expect(prompts.confirmDefaults.at(-1)?.[0]).toBe(
            "Apply automatic conflict fixes to your OpenCode and OMO config files?",
        );
        expect(readJson(opencodeConfig).compaction).toEqual({ auto: yes, prune: false });
        const kept = readJson(eidnaraConfig);
        expect(kept.history_summarizer).toEqual(history_summarizer);
        expect(kept.compaction).toEqual(compaction);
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
    confirm: async (message, initial) =>
        message.startsWith("Keep pasted blocks") ? initial : (confirms.shift() ?? false),
    text: async () => "",
    selectOne: async () => selections.shift() ?? "",
    selectMany: async () => [],
    selectAutocomplete: async () => selections.shift() ?? "",
};
await runSetup(false, { io, betweenWrites: () => process.kill(process.pid, "SIGKILL") });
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

    it("a rolled-back rerun whose files already match the proposal is not reported as written", async () => {
        writeFileSync(
            opencodeConfig,
            JSON.stringify({ compaction: { auto: false, prune: false } }),
        );
        const previous = proposeEidnaraConfig(eidnaraConfig, {
            summarizer: { kind: "model", model: MODEL },
            pastedText: false,
            context_researcherEnabled: false,
            context_researcherModel: null,
            claudeMax: false,
        });
        writeFileSync(eidnaraConfig, previous);
        const prompts = new ScriptedPrompts([false, false], ["model", MODEL]);
        const code = await runSetup(false, {
            io: prompts,
            betweenWrites: () => {
                throw new Error("simulated failure between the two writes");
            },
        });
        expect(code).toBe(1);
        const text = prompts.transcript();
        expect(text).toContain("Read back:");
        expect(text).toContain("rolled back");
        expect(text).not.toContain("Written, restart required");
        expect(readFileSync(eidnaraConfig, "utf-8")).toBe(previous);
    });

    it("keeps a user file that is saved behind the write of OpenCode's, and takes that one back", async () => {
        const host = JSON.stringify({ compaction: { auto: false, prune: false } });
        writeFileSync(opencodeConfig, host);
        // OpenCode folds by this file, so its own settings are written first.
        const saved = { history_summarizer: { model: MODEL }, compaction: { enabled: false } };
        writeFileSync(eidnaraConfig, JSON.stringify(saved));
        const newer = `{ "memory": { "pasted_text": { "enabled": false } } } // mine\n`;
        const prompts = new ScriptedPrompts([false, false, true], ["keep"]);
        prompts.keepPasted = true;
        let between = "";
        const code = await runSetup(false, {
            io: prompts,
            betweenWrites: () => {
                between = readFileSync(opencodeConfig, "utf-8");
                writeFileSync(eidnaraConfig, newer);
            },
        });

        expect(code).toBe(1);
        expect(between).not.toBe(host);
        expect(readFileSync(eidnaraConfig, "utf-8")).toBe(newer);
        expect(readFileSync(opencodeConfig, "utf-8")).toBe(host);
        const text = prompts.transcript();
        expect(text).toContain(
            `${eidnaraConfig} changed while setup was running, so setup did not write your answers there`,
        );
        expect(text).not.toContain("wrote nothing");
        expect(text).not.toContain(`Config written to ${eidnaraConfig}`);
        expect(text).toContain("rolled back OpenCode changes");
    });

    it.if(process.platform !== "win32")(
        "takes back the user file that it wrote, where a link led to another one of the same text by then",
        async () => {
            writeFileSync(
                opencodeConfig,
                JSON.stringify({ compaction: { auto: false, prune: false } }),
            );
            // OpenCode folds by this file, so its own settings are written first.
            const own = JSON.stringify({
                history_summarizer: { model: MODEL },
                compaction: { enabled: false },
            });
            const [first, second] = ["first.jsonc", "second.jsonc"].map((name) =>
                join(dirname(eidnaraConfig), name),
            ) as [string, string];
            for (const file of [first, second]) writeFileSync(file, own);
            rmSync(eidnaraConfig, { force: true });
            symlinkSync(first, eidnaraConfig);
            const prompts = new ScriptedPrompts([false, false, true], ["keep"]);
            prompts.keepPasted = true;
            let written = "";
            prompts.log.success = (message) => {
                if (message.startsWith("TUI")) {
                    written = readFileSync(second, "utf-8");
                    throw new Error("simulated failure behind the user file");
                }
                return prompts.messages.push(`success:${message}`);
            };
            const { getSharedUserConfigPath } = paths;
            let isBetween = false;
            // Setup asks for the name of the file at the start of the step that writes it.
            const asked = spyOn(paths, "getSharedUserConfigPath").mockImplementation(() => {
                if (isBetween) {
                    isBetween = false;
                    rmSync(eidnaraConfig);
                    symlinkSync(second, eidnaraConfig);
                }
                return getSharedUserConfigPath();
            });
            let code: number;
            try {
                code = await runSetup(false, {
                    io: prompts,
                    betweenWrites: () => {
                        isBetween = true;
                    },
                });
            } finally {
                asked.mockRestore();
            }

            expect(code).toBe(1);
            expect(written).not.toBe(own);
            for (const file of [first, second]) expect(readFileSync(file, "utf-8")).toBe(own);
            expect(prompts.messages.at(-1)).toBe(
                "outro:Setup stopped: rolled back OpenCode changes.",
            );
        },
    );

    it("takes back no file that somebody has saved since, and says which one setup had written", async () => {
        writeFileSync(
            opencodeConfig,
            JSON.stringify({ compaction: { auto: false, prune: false } }),
        );
        writeFileSync(eidnaraConfig, "{}");
        const newer = `{ "language": "fr" } // mine\n`;
        const prompts = new ScriptedPrompts([false, false], ["model", MODEL]);
        const code = await runSetup(false, {
            io: prompts,
            // Eidnara folds, so the user file is written by now and that of OpenCode is not.
            betweenWrites: () => {
                expect(readJson(eidnaraConfig).history_summarizer).toEqual({ model: MODEL });
                for (const path of [eidnaraConfig, opencodeConfig]) writeFileSync(path, newer);
                throw new Error("simulated failure between the two writes");
            },
        });

        expect(code).toBe(1);
        for (const path of [eidnaraConfig, opencodeConfig])
            expect(readFileSync(path, "utf-8")).toBe(newer);
        const text = prompts.transcript();
        expect(text).toContain(
            `error:Changed after setup wrote it, so left as it is: ${eidnaraConfig}`,
        );
        expect(text).not.toContain(`left as it is: ${opencodeConfig}`);
        expect(text).toContain("only partly rolled back");
    });

    it.each([
        "opencode.jsonc",
        "tui.jsonc",
    ])("setup_stops_and_says_which_file_it_left: %s", async (name) => {
        const host = JSON.stringify({ compaction: { auto: true } });
        writeFileSync(opencodeConfig, host);
        const own = `{ "language": "fr" } // mine\n`;
        writeFileSync(eidnaraConfig, own);
        const tuiConfig = join(dirname(opencodeConfig), "tui.jsonc");
        const left = join(dirname(opencodeConfig), name);
        const saved = `{ "plugin": ["theirs"] } // saved meanwhile\n`;
        // Eidnara folds, so the user file is written by now, and ahead of the TUI file OpenCode's too.
        const written: boolean[] = [];
        const entry = opencodeAdapter.installedPluginEntry();
        const asked = spyOn(opencodeAdapter, "installedPluginEntry").mockImplementation(() => {
            if (readFileSync(eidnaraConfig, "utf-8") === own) return entry;
            written.push(true);
            if (left === opencodeConfig || readFileSync(opencodeConfig, "utf-8") !== host)
                writeFileSync(left, saved);
            return entry;
        });
        const prompts = new ScriptedPrompts([false, false, true], ["model", MODEL]);
        let code: number;
        try {
            code = await runSetup(false, { io: prompts });
        } finally {
            asked.mockRestore();
        }

        expect(code).toBe(1);
        expect(written).toEqual(left === opencodeConfig ? [true] : [true, true]);
        expect(readFileSync(left, "utf-8")).toBe(saved);
        expect(readFileSync(eidnaraConfig, "utf-8")).toBe(own);
        if (left === opencodeConfig) expect(existsSync(tuiConfig)).toBe(false);
        else expect(readFileSync(opencodeConfig, "utf-8")).toBe(host);
        const refusal = prompts.messages.indexOf(
            `error:${left} changed while setup was running, so setup wrote nothing there and that edit is kept. Run \`eidnara setup\` again.`,
        );
        expect(refusal).toBeGreaterThan(-1);
        expect(prompts.messages.slice(refusal + 1).filter((m) => m.startsWith("error:"))).toEqual(
            [],
        );
        expect(prompts.messages.at(-1)).toBe("outro:Setup stopped: rolled back OpenCode changes.");
    });

    it("takes back none of its files that another program saved right behind setup's write", async () => {
        const tuiConfig = join(dirname(opencodeConfig), "tui.jsonc");
        writeFileSync(
            opencodeConfig,
            JSON.stringify({ compaction: { auto: false, prune: false } }),
        );
        writeFileSync(eidnaraConfig, "{}");
        const newer = `{ "plugin": ["theirs"] } // saved meanwhile\n`;
        const { replaceFileAtomic } = atomicWrite;
        const write = spyOn(atomicWrite, "replaceFileAtomic").mockImplementation((path, text) => {
            replaceFileAtomic(path, text);
            writeFileSync(path, newer);
        });
        const prompts = new ScriptedPrompts([false, false], ["model", MODEL]);
        prompts.log.success = (message) => {
            if (message.startsWith("TUI")) {
                // The rollback's own writes are seen as they are.
                write.mockRestore();
                throw new Error("simulated failure behind each write");
            }
            return prompts.messages.push(`success:${message}`);
        };
        let code: number;
        try {
            code = await runSetup(false, { io: prompts });
        } finally {
            write.mockRestore();
        }

        expect(code).toBe(1);
        for (const path of [eidnaraConfig, opencodeConfig, tuiConfig])
            expect(readFileSync(path, "utf-8")).toBe(newer);
        expect(prompts.messages).toContain(
            `error:Changed after setup wrote it, so left as it is: ${tuiConfig}, ${opencodeConfig}, ${eidnaraConfig}`,
        );
    });

    it.each([
        ["the conflict fixes", JSON.stringify({ plugin: ["oh-my-opencode"] }), "TUI sidebar"],
        ["a first setup's change of the hooks", null, "Hooks disabled"],
    ])("takes back %s when a later step fails", async (_what, host, failing) => {
        if (host !== null) writeFileSync(opencodeConfig, host);
        const omo = join(dirname(opencodeConfig), "oh-my-opencode.json");
        const hooks = JSON.stringify({ disabled_hooks: ["mine"] });
        writeFileSync(omo, hooks);
        const prompts = new ScriptedPrompts([false, false, true], ["model", MODEL]);
        let repaired = "";
        prompts.log.success = (message) => {
            if (message.startsWith(failing)) {
                repaired = readFileSync(omo, "utf-8");
                throw new Error("simulated failure behind the repair");
            }
            return prompts.messages.push(`success:${message}`);
        };

        expect(await runSetup(false, { io: prompts })).toBe(1);

        expect(repaired).toContain("preemptive-compaction");
        expect(readFileSync(omo, "utf-8")).toBe(hooks);
        expect(existsSync(opencodeConfig) ? readFileSync(opencodeConfig, "utf-8") : null).toBe(
            host,
        );
        expect(prompts.messages.at(-1)).toBe("outro:Setup stopped: rolled back OpenCode changes.");
    });

    // Rejects a setup that says "added" where it wrote nothing, and one that keeps another install's entry without a word.
    it("setup_says_what_it_kept_and_what_it_added", async () => {
        const tuiConfig = join(dirname(opencodeConfig), "tui.jsonc");
        const own = realpathSync(join(import.meta.dir, "..", "..", "..", "opencode-plugin"));
        const older = join(realpathSync(root), "older-install");
        mkdirSync(older);
        writeFileSync(join(older, "package.json"), JSON.stringify({ name: "@eidnara/opencode" }));
        const link = join(root, "link-to-own");
        symlinkSync(own, link);
        const textOf = (entry: string) => `{ "plugin": [${JSON.stringify(entry)}] } // mine\n`;
        const run = async (entry: string | undefined) => {
            for (const file of [opencodeConfig, tuiConfig]) {
                if (entry === undefined) rmSync(file, { force: true });
                else writeFileSync(file, textOf(entry));
            }
            const prompts = new EnterPrompts();
            expect(await runSetup(false, { io: prompts })).toBe(0);
            if (entry !== undefined) expect(readFileSync(tuiConfig, "utf-8")).toBe(textOf(entry));
            const plugins = [opencodeConfig, tuiConfig].map((file) => readJson(file).plugin);
            return {
                sidebar: prompts.messages.filter((line) => line.includes("TUI sidebar")),
                kept: prompts.messages.filter((line) => line.includes("OpenCode keeps")),
                plugins: plugins as unknown,
            };
        };
        const url = (path: string) => pathToFileURL(path).href;
        const added = "success:TUI sidebar plugin added to tui.jsonc";
        const stood = "success:TUI sidebar plugin is registered in tui.jsonc already";

        expect(await run(undefined)).toEqual({
            sidebar: [added],
            kept: [],
            plugins: [[url(own)], [url(own)]],
        });
        expect(await run(url(link))).toEqual({
            sidebar: [stood],
            kept: [],
            plugins: [[url(link)], [url(link)]],
        });
        expect(await run(url(older))).toEqual({
            sidebar: [stood],
            kept: [opencodeConfig, tuiConfig].map(
                (file) =>
                    `warn:OpenCode keeps the plugin entry that names ${older}, which is another install than this one (${own}). To use this one, take the entry out of ${file} and run setup again.`,
            ),
            plugins: [[url(older)], [url(older)]],
        });

        const told = async () => {
            const prompts = new EnterPrompts();
            expect(await runSetup(false, { io: prompts })).toBe(0);
            return prompts.messages.filter((line) => /TUI sidebar|OpenCode keeps/.test(line));
        };
        // A file without an entry gets one. An entry that stands in a project's file is named with that file.
        rmSync(opencodeConfig);
        writeFileSync(tuiConfig, JSON.stringify({ theme: "mine" }));
        const folder = join(realpathSync(root), "two\nlines");
        const project = join(folder, ".opencode", "opencode.json");
        mkdirSync(dirname(project), { recursive: true });
        process.chdir(folder);
        writeFileSync(project, JSON.stringify({ plugin: [url(older)] }));
        const [sidebar, kept, ...rest] = await told();
        expect(sidebar).toBe(added);
        expect(kept).toStartWith(`warn:OpenCode keeps the plugin entry that names ${older}, `);
        expect(kept).toEndWith(
            `take the entry out of ${project.replace("\n", String.raw`\u000a`)} and run setup again.`,
        );
        expect(rest).toEqual([]);
        expect(readJson(opencodeConfig).plugin).toBeUndefined();
        rmSync(project);

        // A relative entry is resolved beside its file, and not in the directory that setup runs in.
        symlinkSync(own, join(dirname(opencodeConfig), "plug"));
        symlinkSync(older, "plug");
        writeFileSync(opencodeConfig, JSON.stringify({ plugin: ["./plug"] }));
        expect(await told()).toEqual([stood]);

        // Each entry of a list is looked at, and a file that the variable names in another way is looked at once.
        process.env.OPENCODE_CONFIG = relative(process.cwd(), opencodeConfig);
        writeFileSync(opencodeConfig, JSON.stringify({ plugin: ["./plug", url(older)] }));
        expect(await told()).toEqual([
            stood,
            expect.stringContaining(`OpenCode keeps the plugin entry that names ${older}, `),
        ]);
    });

    // Rejects an edit beside a list that OpenCode refuses in any file that it reads, also one that is written and taken back.
    it("setup_stops_ahead_of_any_write_at_a_list_that_OpenCode_refuses", async () => {
        const tuiConfig = join(dirname(opencodeConfig), "tui.jsonc");
        const { cwd: sub, layers } = openCodeLayers(root);
        process.chdir(sub);
        const older = layPlugin(join(root, "older"));
        const files = [opencodeConfig, tuiConfig];
        writeFileSync(opencodeConfig, '{ "compaction": { "auto": false } }');
        writeFileSync(tuiConfig, "{}");
        const state = () =>
            files.map((file) => {
                const { ino, mtimeNs } = statSync(file, { bigint: true });
                return `${ino} ${mtimeNs}`;
            });
        const before = state();
        for (const { name, kind, source, put, take } of layers)
            for (const [text, reason] of [
                [
                    JSON.stringify({ plugin: [older, 7] }),
                    'its "plugin" list has an entry of a form that OpenCode refuses. An entry is a text, or an array of a text and an object of options.',
                ],
                ['{ "plugin": 7 }', 'its "plugin" value is no list, which OpenCode refuses.'],
                ['{ "plugin": [', "it does not parse."],
            ] as const) {
                if (kind === "tui" && text.endsWith("[")) {
                    if (name.endsWith("OPENCODE_CONFIG_DIR") || name.endsWith("person's .json"))
                        continue;
                    put(text);
                    const code = await runSetup(true, { io: new EnterPrompts() });
                    take();
                    expect({ name, code }).toEqual({ name, code: 0 });
                    continue;
                }
                // Ahead of the first question, and while one is open.
                for (const isLate of [false, true]) {
                    const isTarget = name.endsWith("OPENCODE_CONFIG_DIR") && text.endsWith("7 }");
                    if (!isLate) put(text);
                    const prompts = new EnterPrompts();
                    const { confirm } = prompts;
                    prompts.confirm = async (...asked) => {
                        if (isLate && asked[0].startsWith("Apply automatic")) put(text);
                        return confirm(...asked);
                    };
                    const dry = isLate ? 1 : await runSetup(true, { io: new EnterPrompts() });
                    const code = await runSetup(false, { io: prompts });
                    take();
                    expect({ name, isLate, dry, code }).toEqual({ name, isLate, dry: 1, code: 1 });
                    const said = prompts.transcript();
                    if (isLate || reason.startsWith("its"))
                        expect(said).toContain(
                            isTarget && !isLate
                                ? `error:Refusing to overwrite ${source}: "plugin" must be an array`
                                : `error:Refusing to edit ${source}: ${reason}`,
                        );
                    expect(said).not.toContain("OpenCode keeps");
                    expect(state()).toEqual(before);
                    expect(existsSync(eidnaraConfig)).toBe(false);
                }
            }
    }, 60_000);

    it("setup_writes_the_false_into_the_projects_file_that_alone_names_the_plugin", async () => {
        const project = join(process.cwd(), "opencode.json");
        const folder = join(process.cwd(), ".opencode", "opencode.json");
        const named = join(root, "named", "opencode.json");
        mkdirSync(dirname(folder));
        mkdirSync(dirname(named));
        const built = layPlugin(join(root, "built"));
        const run = async (files: Record<string, object | string>, model = true) => {
            for (const file of [opencodeConfig, project, folder, named]) {
                const value = files[file];
                if (value === undefined) rmSync(file, { force: true });
                else writeFileSync(file, typeof value === "string" ? value : JSON.stringify(value));
            }
            if (files[named]) process.env.OPENCODE_CONFIG_DIR = dirname(named);
            const prompts = new ScriptedPrompts(
                [false, false, true],
                model ? ["model", MODEL] : ["remove"],
            );
            const code = await runSetup(false, { io: prompts });
            delete process.env.OPENCODE_CONFIG_DIR;
            rmSync(eidnaraConfig);
            const settings = Object.keys(files).map((file) => readJson(file).compaction);
            return { code, settings, said: prompts.transcript() };
        };
        const plugin = [built];
        const off = { auto: false, prune: false };
        const on = { auto: true, prune: true };

        const alone = await run({ [opencodeConfig]: { compaction: on }, [project]: { plugin } });
        expect(alone).toMatchObject({ code: 0, settings: [on, off] });
        expect(alone.said).toContain(`success:OpenCode config is in place: ${project}`);
        expect(alone.said).toContain(`${project} → compaction.auto=false`);
        expect(
            await run({ [opencodeConfig]: {}, [project]: { plugin }, [folder]: { plugin } }),
        ).toMatchObject({ code: 0, settings: [undefined, undefined, off] });
        expect(await run({ [opencodeConfig]: { plugin }, [project]: { plugin } })).toMatchObject({
            code: 0,
            settings: [off, undefined],
        });
        expect(await run({ [opencodeConfig]: {}, [project]: {} })).toMatchObject({
            code: 0,
            settings: [off, undefined],
        });
        const text = `{\n  "plugin": ["${built}", "@eidnara/opencode"], "compaction": {"auto": true /* kept */}\n}\n`;
        expect((await run({ [opencodeConfig]: {}, [project]: text })).code).toBe(0);
        const after = readFileSync(project, "utf8");
        expect(after).toContain(text.split(', "compaction')[0]);
        expect(after).toContain("/* kept */");
        const native = await run({ [opencodeConfig]: {}, [project]: { plugin } }, false);
        expect(native).toMatchObject({ code: 0, settings: [{ auto: true }, undefined] });
        const odd = { [opencodeConfig]: {}, [project]: { plugin, compaction: 7 } };
        expect(await run(odd)).toMatchObject({ code: 0, settings: [undefined, off] });
        const above = await run({
            [opencodeConfig]: {},
            [project]: { plugin },
            [named]: { compaction: { auto: true } },
        });
        expect(above).toMatchObject({ code: 1, settings: [undefined, off, { auto: true }] });
        expect(above.said).toContain("OpenCode auto-compaction is enabled");
        rmSync(named);

        const before = JSON.stringify({ plugin, compaction: { auto: true } });
        const attempt = async (io: ScriptedPrompts, dryRun = false) => {
            writeFileSync(opencodeConfig, "{}");
            writeFileSync(project, before);
            const code = await runSetup(dryRun, { io });
            expect(readFileSync(project, "utf8")).toBe(before);
            expect(readJson(opencodeConfig).compaction).toBeUndefined();
            return code;
        };
        const failing = new ScriptedPrompts([false, false, true], ["model", MODEL]);
        let written = "";
        failing.log.success = (message) => {
            if (message.startsWith("TUI")) {
                written = readFileSync(project, "utf8");
                throw new Error("simulated failure behind the repair");
            }
            return failing.messages.push(`success:${message}`);
        };
        expect(await attempt(failing)).toBe(1);
        expect(JSON.parse(written).compaction).toEqual(off);
        expect(failing.transcript()).toContain(`${project} → compaction.auto=true`);
        const dry = new ScriptedPrompts([false, false], ["model", MODEL]);
        expect(await attempt(dry, true)).toBe(0);
        expect(dry.transcript()).toMatch(new RegExp(`compaction\\.auto=false.* in ${project}`));
        writeFileSync(eidnaraConfig, JSON.stringify({ history_summarizer: { model: MODEL } }));
        const declined = new EnterPrompts();
        declined.confirm = async (message, initial) =>
            message.startsWith("Apply automatic") ? false : (initial ?? true);
        expect(await attempt(declined)).toBe(1);
    });

    // Rejects a setup after which nobody folds: beside an entry without its module, here or in the project, and behind an
    // entry of its own that is not built.
    it("setup_leaves_native_compaction_on_where_no_entry_is_shown_to_load", async () => {
        const project = join(process.cwd(), "opencode.json");
        const bare = layPlugin(join(root, "bare"), []);
        const built = layPlugin(join(root, "built"));
        const own = opencodeAdapter.installedPluginEntry();
        const run = async (entries: string[], ofProject: string[] = [], auto = true) => {
            writeFileSync(
                opencodeConfig,
                JSON.stringify({ compaction: { auto }, plugin: entries }),
            );
            writeFileSync(project, JSON.stringify({ plugin: ofProject }));
            const prompts = new ScriptedPrompts([false, false, true], ["model", MODEL]);
            const code = await runSetup(false, { io: prompts });
            rmSync(eidnaraConfig);
            const { compaction, plugin } = readJson(opencodeConfig);
            const ofThis = readJson(project).compaction ?? compaction;
            const isTold = prompts.messages.some((line) => line.startsWith("warn:Nothing shows "));
            return { code, auto: ofThis?.auto, plugin: plugin as unknown, isTold };
        };

        expect(await run([bare])).toEqual({ code: 1, auto: true, plugin: [bare], isTold: true });
        expect(await run([bare], [], false)).toEqual({
            code: 1,
            auto: false,
            plugin: [bare],
            isTold: true,
        });
        expect(await run([], [bare])).toEqual({ code: 1, auto: true, plugin: [], isTold: true });
        expect(await run([bare, built])).toEqual({
            code: 0,
            auto: false,
            plugin: [bare, built],
            isTold: false,
        });
        expect(await run([bare], [built])).toEqual({
            code: 0,
            auto: false,
            plugin: [bare],
            isTold: false,
        });
        expect(readJson(opencodeConfig).compaction).toEqual({ auto: true });
        expect(await run([])).toEqual({ code: 0, auto: false, plugin: [own], isTold: false });
        const meanwhile = new ScriptedPrompts(
            [false, false, true],
            ["model", MODEL],
            (question) => {
                if (question.startsWith("Apply automatic"))
                    writeFileSync(project, JSON.stringify({ plugin: [bare] }));
            },
        );
        writeFileSync(opencodeConfig, '{ "compaction": { "auto": true } }');
        writeFileSync(project, JSON.stringify({ plugin: [built] }));
        expect(await runSetup(false, { io: meanwhile })).toBe(1);
        expect(meanwhile.transcript()).toContain("configuration changed meanwhile");
        expect(readFileSync(opencodeConfig, "utf-8")).toBe('{ "compaction": { "auto": true } }');
        rmSync(project);

        const refused = JSON.stringify({ plugin: [built, 7] });
        for (const file of [opencodeConfig, join(dirname(opencodeConfig), "tui.jsonc")]) {
            writeFileSync(file, JSON.stringify({ plugin: [built] }));
            const between = new ScriptedPrompts([false, false, true], ["model", MODEL]);
            const betweenWrites = () => writeFileSync(file, refused);
            expect(await runSetup(false, { io: between, betweenWrites })).toBe(1);
            expect(between.transcript()).toContain(`Refusing to edit ${file}`);
            expect(readFileSync(file, "utf-8")).toBe(refused);
            rmSync(file);
        }

        checkoutIsBuilt.mockRestore();
        const unbuilt = spyOn(opencodeAdapter, "openCodePlugin").mockReturnValue({
            root: bare,
            state: "unbuilt",
        });
        try {
            expect(await run([])).toEqual({ code: 1, auto: true, plugin: [own], isTold: true });
        } finally {
            unbuilt.mockRestore();
        }
    });

    // Rejects a second entry beside one of another file, and a word that the file without one holds it.
    it("setup_adds_no_entry_where_another_file_that_OpenCode_reads_has_one", async () => {
        const tuiConfig = join(dirname(opencodeConfig), "tui.jsonc");
        const { cwd: sub, layers } = openCodeLayers(root);
        process.chdir(sub);
        const own = opencodeAdapter.installedPluginEntry();
        const present = (file: string) =>
            existsSync(file) ? (readJson(file).plugin as unknown) : undefined;
        for (const { name, kind, project, put, take } of layers) {
            if (name.endsWith("OPENCODE_CONFIG_DIR")) continue;
            for (const text of [undefined, "{}", '{ "plugin": [] }']) {
                if (text === undefined && name.endsWith("person's .json")) continue;
                for (const file of [opencodeConfig, tuiConfig])
                    if (text === undefined) rmSync(file, { force: true });
                    else writeFileSync(file, text);
                put(JSON.stringify({ plugin: [own] }));
                const prompts = new EnterPrompts();
                expect(await runSetup(false, { io: prompts })).toBe(0);
                take();
                const [server, sidebar] = [present(opencodeConfig), present(tuiConfig)];
                const none = text?.includes("plugin") ? [] : undefined;
                const isReplaced = name.startsWith("server: the person's") && none !== undefined;
                expect({ name, server, sidebar }).toEqual({
                    name,
                    server: kind === "server" && project !== "above" && !isReplaced ? none : [own],
                    sidebar: kind === "tui" && !project ? none : [own],
                });
                expect(prompts.messages).toContain(
                    kind === "tui" && !project
                        ? "success:TUI sidebar plugin is registered in another OpenCode config file already"
                        : "success:TUI sidebar plugin added to tui.jsonc",
                );
            }
        }
    }, 60_000);

    // Rejects a second entry beside one that loads, and a package in the working directory that counts for a file elsewhere.
    it("setup_adds_no_entry_beside_one_by_which_OpenCode_loads_the_plugin", async () => {
        const configDir = dirname(opencodeConfig);
        const tuiConfig = join(configDir, "tui.jsonc");
        const project = join(process.cwd(), ".opencode", "opencode.json");
        const lay = (directory: string) => {
            mkdirSync(join(directory, "dist"), { recursive: true });
            const exports = { ".": "./dist/index.js", "./tui": "./dist/sidebar.mjs" };
            const manifest = { name: "@eidnara/opencode", main: "dist/index.js", exports };
            writeFileSync(join(directory, "package.json"), JSON.stringify(manifest));
            for (const module of ["index.js", "sidebar.mjs"])
                writeFileSync(join(directory, "dist", module), "");
        };
        for (const directory of [join(configDir, "beside"), join(configDir, ".hidden"), "here"])
            lay(directory);
        lay(join(dirname(project), "own"));
        mkdirSync(join(root, "linked"));
        // A server plugin of its own, which OpenCode would load in place of a link, and no sidebar.
        writeFileSync(join(root, "linked", "package.json"), '{ "main": "server.js" }');
        const sidebarLink = join(root, "linked", "sidebar.mjs");
        symlinkSync(join(configDir, "beside", "dist", "sidebar.mjs"), sidebarLink);
        const serverLink = join(root, "plugin.js");
        symlinkSync(join(configDir, "beside", "dist", "index.js"), serverLink);
        let kept: string[] = [];
        const run = async (entry: string, ofProject?: string, sidebar = entry) => {
            const plugin = ofProject === undefined ? [entry] : [];
            writeFileSync(opencodeConfig, JSON.stringify({ plugin }));
            writeFileSync(tuiConfig, JSON.stringify({ plugin: [sidebar] }));
            if (ofProject === undefined) rmSync(project, { force: true });
            else writeFileSync(project, JSON.stringify({ plugin: [ofProject] }));
            const prompts = new EnterPrompts();
            expect(await runSetup(false, { io: prompts })).toBe(0);
            kept = prompts.messages.filter((line) => line.includes("OpenCode keeps"));
            return [opencodeConfig, tuiConfig].map((file) => readJson(file).plugin as unknown);
        };
        const installed = opencodeAdapter.installedPluginEntry();

        for (const entry of ["./beside", ".hidden"])
            expect(await run(entry)).toEqual([[entry], [entry]]);
        const [server, sidebar] = [serverLink, sidebarLink].map((it) => pathToFileURL(it).href);
        expect(await run(server, undefined, sidebar)).toEqual([[server], [sidebar]]);
        expect(kept).toHaveLength(2);
        mkdirSync(join(configDir, "beside", "empty"));
        for (const entry of ["./here", "./beside/empty"])
            expect(await run(entry)).toEqual([
                [entry, installed],
                [entry, installed],
            ]);
        expect(await run("./beside", "./own")).toEqual([[], ["./beside"]]);
        for (const dead of ["./here", "./beside", "@eidnara/opencode", "@eidnara/opencode@latest"])
            expect(await run("./beside", dead)).toEqual([[installed], ["./beside"]]);
    });

    it("a layer that cannot be looked at stops setup before any write", async () => {
        writeFileSync(join(root, "file"), "");
        process.env.OPENCODE_CONFIG = join(root, "file", "opencode.json");
        const prompts = new ScriptedPrompts([false, false, true], ["model", MODEL]);

        expect(await runSetup(false, { io: prompts })).toBe(1);

        expect(prompts.messages.at(-1)).toStartWith("outro:Setup stopped before writing");
        expect(existsSync(opencodeConfig)).toBe(false);
        expect(existsSync(eidnaraConfig)).toBe(false);
    });

    it("a failure between the two writes reports the read-back of both files", async () => {
        writeFileSync(
            opencodeConfig,
            JSON.stringify({ compaction: { auto: false, prune: false } }),
        );
        const prompts = new ScriptedPrompts([false, false, true], ["remove"]);
        const code = await runSetup(false, {
            io: prompts,
            betweenWrites: () => {
                throw new Error("simulated failure between the two writes");
            },
        });
        expect(code).toBe(1);

        const text = prompts.transcript();
        expect(text).toContain("simulated failure between the two writes");
        expect(text).toContain("Read back:");
        expect(text).toContain("rolled back");
        expect(text).not.toContain("Written, restart required");
        expect(readJson(opencodeConfig).compaction).toEqual({ auto: false, prune: false });
    });

    it.each([
        false,
        true,
    ])("holds a summarizer that the daemon cannot call at its question in OpenCode setup (dry run: %p)", async (dryRun) => {
        const copilot = "github-copilot/gpt-5.4";
        writeFileSync(
            join(root, "bin", "opencode"),
            `#!/bin/sh\nif [ "$1" = "models" ]; then echo ${copilot}; else echo ${QUALIFIED_OPENCODE_VERSION}; fi\n`,
        );
        const config = '{"history_summarizer":{"module_model":"openai/gpt-5.4"}}\n';
        writeFileSync(eidnaraConfig, config);
        const prompts = new ScriptedPrompts([false, false], ["model"]);
        let refused: string | undefined;
        prompts.text = async (
            _message: string,
            { validate }: { validate?: (value: string) => string | undefined } = {},
        ) => {
            refused = validate?.(copilot);
            return "openai/gpt-5.5";
        };

        expect(await runSetup(dryRun, { io: prompts })).toBe(0);
        expect(refused).toStartWith(
            "The daemon calls models of these providers alone: anthropic, ",
        );
        expect(existsSync(opencodeConfig)).toBe(!dryRun);
        const written = readFileSync(eidnaraConfig, "utf-8");
        if (dryRun) expect(written).toBe(config);
        else expect(written).toContain('"openai/gpt-5.5"');
    });
});
