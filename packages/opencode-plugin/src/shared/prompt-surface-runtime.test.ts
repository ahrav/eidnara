import { afterEach, describe, expect, it } from "bun:test";
import { mkdirSync, mkdtempSync, rmSync, symlinkSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import {
    modelKeyLookupOrder,
    promptSurfaceConfigIdentity,
    resolveModelConfigOrDefault,
    resolvePromptSurface,
} from "./prompt-surface";
import {
    createPromptSurfaceGuidanceEpochCache,
    createPromptSurfaceRuntime,
    LIGHT_TOOL_DESCRIPTIONS,
    MAX_GUIDANCE_OVERRIDE_BYTES,
    type PromptSurfaceRuntime,
    promptSurfaceWireFields,
} from "./prompt-surface-runtime";

const tempDirs: string[] = [];

function tempDir(): string {
    const directory = mkdtempSync(join(tmpdir(), "prompt-surface-runtime-"));
    tempDirs.push(directory);
    return directory;
}

afterEach(() => {
    for (const directory of tempDirs) {
        rmSync(directory, { recursive: true, force: true });
    }
    tempDirs.length = 0;
});

describe("model key lookup order", () => {
    it("walks the dash-stripped bare ladder for a bare model key", () => {
        expect(modelKeyLookupOrder("claude-sonnet-4-6")).toEqual([
            { key: "claude-sonnet-4-6", source: "bare" },
            { key: "claude-sonnet-4", source: "bare" },
            { key: "claude-sonnet", source: "bare" },
            { key: "claude", source: "bare" },
        ]);
    });

    it("resolves the same bare models entry whether or not the provider prefix is present", () => {
        const config = {
            default: "full" as const,
            models: { "claude-sonnet-4-6": "light" as const },
        };

        expect(resolvePromptSurface(config, "anthropic/claude-sonnet-4-6")).toEqual({
            preset: "light",
            source: "bare",
        });
        expect(resolvePromptSurface(config, "claude-sonnet-4-6")).toEqual({
            preset: "light",
            source: "bare",
        });
    });

    it("keeps provider-qualified and wildcard rungs off the bare ladder", () => {
        const config = {
            default: "full" as const,
            models: {
                "anthropic/claude-sonnet-4-6": "light" as const,
                "anthropic/*": "light" as const,
            },
        };

        expect(resolvePromptSurface(config, "claude-sonnet-4-6")).toEqual({
            preset: "full",
            source: "default",
        });
    });

    it("yields no candidates for an empty provider or model segment", () => {
        expect(modelKeyLookupOrder("/claude-sonnet-4-6")).toEqual([]);
        expect(modelKeyLookupOrder("anthropic/")).toEqual([]);
        expect(modelKeyLookupOrder("")).toEqual([]);
    });

    it("ignores inherited Object.prototype members when matching model keys", () => {
        const config = { models: {} };

        for (const modelKey of [
            "anthropic/toString",
            "anthropic/constructor",
            "anthropic/hasOwnProperty",
            "valueOf",
        ]) {
            expect(resolvePromptSurface(config, modelKey)).toEqual({
                preset: "full",
                source: "default",
            });
        }
        expect(resolveModelConfigOrDefault({}, "anthropic/constructor", 42)).toBe(42);
    });
});

describe("prompt-surface runtime", () => {
    it("does not resolve a relative override against the CWD when HOME is relative", () => {
        const saved = { XDG_CONFIG_HOME: process.env.XDG_CONFIG_HOME, HOME: process.env.HOME };
        const cwd = process.cwd();
        const directory = tempDir();
        writeFileSync(join(directory, "guidance.md"), "## Eidnara\n\nFrom the project tree");
        try {
            delete process.env.XDG_CONFIG_HOME;
            process.env.HOME = "relative/home";
            process.chdir(directory);
            const warnings: string[] = [];
            const runtime = createPromptSurfaceRuntime({
                warn: (warning) => warnings.push(warning),
            });

            const selection = runtime.resolveGuidance(
                { default: "full", guidance_override_path: "guidance.md" },
                "provider/model",
            );

            expect(selection.primaryOverride).toBeUndefined();
            expect(warnings).toHaveLength(1);
            expect(warnings[0]).toContain("no user configuration directory");
        } finally {
            process.chdir(cwd);
            for (const [key, value] of Object.entries(saved)) {
                if (value === undefined) delete process.env[key];
                else process.env[key] = value;
            }
        }
    });

    it("accepts a guidance override exactly at the 1 MiB cap and rejects one byte over it", () => {
        const directory = tempDir();
        const marker = "## Eidnara\n\n";
        const atCap = `${marker}${"x".repeat(MAX_GUIDANCE_OVERRIDE_BYTES - marker.length)}`;
        const overCap = `${marker}${"x".repeat(MAX_GUIDANCE_OVERRIDE_BYTES - marker.length + 1)}`;
        writeFileSync(join(directory, "max.md"), atCap);
        writeFileSync(join(directory, "big.md"), overCap);
        const warnings: string[] = [];
        const runtime = createPromptSurfaceRuntime({
            userConfigDirectory: directory,
            warn: (warning) => warnings.push(warning),
        });

        const accepted = runtime.resolveGuidance(
            { default: "full", guidance_override_path: "max.md" },
            "provider/model",
        );
        expect(accepted.primaryOverride).toBe(atCap);
        expect(warnings).toEqual([]);

        const rejected = runtime.resolveGuidance(
            { default: "full", guidance_override_path: "big.md" },
            "provider/model",
        );
        expect(rejected.primaryOverride).toBeUndefined();
        expect(warnings).toHaveLength(1);
        expect(warnings[0]).toContain(`exceeds ${MAX_GUIDANCE_OVERRIDE_BYTES} bytes`);
    });

    it.skipIf(process.platform === "win32")("does not follow a symlinked guidance override", () => {
        const directory = tempDir();
        const target = join(directory, "target.md");
        writeFileSync(target, "## Eidnara\n\nBehind a symlink");
        symlinkSync(target, join(directory, "link.md"));
        const warnings: string[] = [];
        const runtime = createPromptSurfaceRuntime({
            userConfigDirectory: directory,
            warn: (warning) => warnings.push(warning),
        });

        const selection = runtime.resolveGuidance(
            { default: "full", guidance_override_path: "link.md" },
            "provider/model",
        );

        expect(selection.primaryOverride).toBeUndefined();
        expect(warnings).toHaveLength(1);
        expect(warnings[0]).toContain("could not be read");
    });

    it("rejects guidance overrides with zero or two section markers", () => {
        for (const [name, content, expectedCount] of [
            ["zero.md", "Custom guidance without a section marker", 0],
            ["two.md", "## Eidnara\n\nFirst\n\n## Eidnara\n\nSecond", 2],
        ] as const) {
            const directory = tempDir();
            writeFileSync(join(directory, name), content);
            const warnings: string[] = [];
            const runtime = createPromptSurfaceRuntime({
                userConfigDirectory: directory,
                warn: (warning) => warnings.push(warning),
            });

            const selection = runtime.resolveGuidance(
                { default: "full", guidance_override_path: name },
                "provider/model",
            );

            expect(selection.primaryOverride).toBeUndefined();
            expect(warnings).toHaveLength(1);
            expect(warnings[0]).toContain("must contain exactly one");
            expect(warnings[0]).toContain(`found ${expectedCount}`);
        }
    });

    it("captures a valid relative override once per model-key epoch", () => {
        const directory = tempDir();
        const path = join(directory, "guidance.md");
        const first = "## Eidnara\n\nFirst epoch";
        const second = "## Eidnara\n\nSecond epoch";
        writeFileSync(path, first);
        const runtime = createPromptSurfaceRuntime({
            userConfigDirectory: directory,
            warn: () => undefined,
        });
        const epochs = createPromptSurfaceGuidanceEpochCache(runtime);
        const config = {
            default: "full" as const,
            models: { "provider/light": "light" as const },
            guidance_override_path: "guidance.md",
        };

        const initial = epochs.resolve("session", config, "provider/full");
        writeFileSync(path, second);
        const fiveDeferred = Array.from({ length: 5 }, () =>
            epochs.resolve("session", config, "provider/full"),
        );
        const changedModel = epochs.resolve("session", config, "provider/light");

        expect(initial.primaryOverride).toBe(first);
        expect(fiveDeferred.every((selection) => selection === initial)).toBe(true);
        expect(changedModel.preset).toBe("light");
        expect(changedModel.primaryOverride).toBe(second);
    });

    it("keeps the epoch when a caller re-parses an equivalent config object", () => {
        const directory = tempDir();
        const path = join(directory, "guidance.md");
        const first = "## Eidnara\n\nFirst epoch";
        writeFileSync(path, first);
        const runtime = createPromptSurfaceRuntime({
            userConfigDirectory: directory,
            warn: () => undefined,
        });
        const epochs = createPromptSurfaceGuidanceEpochCache(runtime);
        const parse = () => ({
            default: "full" as const,
            models: { "provider/light": "light" as const },
            guidance_override_path: "guidance.md",
        });

        const initial = epochs.resolve("session", parse(), "provider/full");
        writeFileSync(path, "## Eidnara\n\nEdited mid-epoch");
        const reparsed = epochs.resolve("session", parse(), "provider/full");
        const changedConfig = epochs.resolve(
            "session",
            { ...parse(), default: "light" },
            "provider/full",
        );

        expect(reparsed).toBe(initial);
        expect(reparsed.primaryOverride).toBe(first);
        expect(changedConfig).not.toBe(initial);
        expect(changedConfig.preset).toBe("light");
    });

    it("uses registration default, applies known overrides, and reports invalid IDs", () => {
        const warnings: string[] = [];
        const runtime = createPromptSurfaceRuntime({
            userConfigDirectory: tempDir(),
            warn: (warning) => warnings.push(warning),
        });
        const registration = runtime.resolveRegistration({
            default: "full",
            models: { "provider/model": "light" },
            tool_descriptions: {
                eidnara_search: "Custom search description",
                unknown_tool: "Not allowed",
            },
        });

        expect(registration.preset).toBe("full");
        expect(registration.descriptionFor("eidnara_search", "Full search")).toBe(
            "Custom search description",
        );
        expect(registration.descriptionFor("eidnara_reduce", "Full reduce")).toBe("Full reduce");
        expect(warnings).toHaveLength(1);
        expect(warnings[0]).toBe(
            "prompt_surface.tool_descriptions.<key> is not a known eidnara_* tool ID; the override was ignored.",
        );
    });

    // Rejects a cure of one warning that leaves another with the key, the path or the message of an error, which holds the path.
    it("prints no byte of a tool-description key or of the guidance override's path", () => {
        const value = ["quokka", "zephyr", "obelisk"].join("-");
        const directory = tempDir();
        const inDirectory = (name: string) => join(directory, `${value}-${name}`);
        mkdirSync(inDirectory("directory"));
        writeFileSync(inDirectory("empty"), " \n");
        writeFileSync(inDirectory("unmarked"), "no marker");
        writeFileSync(inDirectory("large"), "x".repeat(MAX_GUIDANCE_OVERRIDE_BYTES + 1));
        const saved = { XDG_CONFIG_HOME: process.env.XDG_CONFIG_HOME, HOME: process.env.HOME };
        const warnings: string[] = [];
        const warn = (warning: string) => warnings.push(warning);
        const runtime = createPromptSurfaceRuntime({ userConfigDirectory: directory, warn });
        const paths = ["directory", "empty", "unmarked", "large", "missing"].map(inDirectory);
        for (const path of paths)
            runtime.resolveGuidance({ default: "full", guidance_override_path: path }, "a/b");
        try {
            for (const key of Object.keys(saved)) delete process.env[key];
            createPromptSurfaceRuntime({ warn }).resolveGuidance(
                { default: "full", guidance_override_path: value },
                "a/b",
            );
        } finally {
            for (const [key, was] of Object.entries(saved))
                if (was !== undefined) process.env[key] = was;
        }
        runtime.resolveRegistration({ default: "full", tool_descriptions: { [value]: "text" } });

        const named = (at: number) =>
            `prompt_surface.guidance_override_path (string, ${paths[at]?.length} chars)`;
        expect(warnings).toEqual([
            expect.stringContaining(`${named(0)} is not a file`),
            expect.stringContaining(`${named(1)} is empty`),
            expect.stringContaining(`${named(2)} must contain exactly one`),
            expect.stringContaining(`${named(3)} exceeds`),
            expect.stringContaining(`${named(4)} could not be read (ENOENT)`),
            expect.stringContaining(`path (string, ${value.length} chars) is relative`),
            expect.stringContaining("prompt_surface.tool_descriptions.<key> is not a known"),
        ]);
        for (const part of [...value.split("-"), directory])
            expect(warnings.join("\n")).not.toContain(part);
    });

    it("serves built-in light descriptions without a fallback notice and lets a user description override them", () => {
        const warnings: string[] = [];
        const runtime = createPromptSurfaceRuntime({
            userConfigDirectory: tempDir(),
            warn: (warning) => warnings.push(warning),
        });
        const config = {
            default: "light" as const,
            tool_descriptions: { eidnara_search: "User light search" },
        };

        const registration = runtime.resolveRegistration(config);
        const guidance = runtime.resolveGuidance(config, "provider/model");
        runtime.resolveGuidance(config, "provider/other");

        expect(registration.descriptionFor("eidnara_search", "Full search")).toBe(
            "User light search",
        );
        expect(registration.descriptionFor("eidnara_reduce", "Full reduce")).toBe(
            LIGHT_TOOL_DESCRIPTIONS.eidnara_reduce,
        );
        expect(guidance.preset).toBe("light");
        expect(warnings).toEqual([]);
    });
});

describe("prompt-surface wire fields", () => {
    const config = { default: "light", tool_descriptions: { eidnara_search: "x" } } as const;

    it("takes the preset and override from the runtime and the rest from the config", () => {
        const runtime = {
            resolveRegistration: () => {
                throw new Error("not used");
            },
            resolveGuidance: () => ({ preset: "full", primaryOverride: "## Eidnara\n\nO" }),
        } satisfies PromptSurfaceRuntime;
        expect(promptSurfaceWireFields(runtime, config, "provider/model")).toEqual({
            prompt_surface_preset: "full",
            prompt_surface_model_key: "provider/model",
            prompt_surface_config_identity: promptSurfaceConfigIdentity(config),
            prompt_surface_tool_descriptions: { eidnara_search: "x" },
            prompt_surface_guidance_override: "## Eidnara\n\nO",
        });
    });

    it("falls back to the configured preset without a runtime and passes a null model key through", () => {
        expect(promptSurfaceWireFields(undefined, config, null)).toEqual({
            prompt_surface_preset: "light",
            prompt_surface_model_key: null,
            prompt_surface_config_identity: promptSurfaceConfigIdentity(config),
            prompt_surface_tool_descriptions: { eidnara_search: "x" },
            prompt_surface_guidance_override: undefined,
        });
        expect(promptSurfaceWireFields(undefined, undefined, undefined)).toMatchObject({
            prompt_surface_preset: "full",
            prompt_surface_tool_descriptions: {},
        });
    });
});
