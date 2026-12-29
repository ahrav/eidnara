import { describe, expect, it } from "bun:test";
import { pickModel, pickSummarizer, validateModelId } from "./model-picker";
import type { PromptIO, SelectOption } from "./prompts";

describe("pickModel", () => {
    it.each([
        [
            "openai-codex/gpt-5.5",
            ["anthropic/claude", "openai-codex/gpt-5.5"],
            "openai-codex/gpt-5.5",
        ],
        // Another spelling in the list can be another provider for Pi.
        [
            "openai/gpt-5.5",
            ["openai/gpt-5.5", "anthropic/claude", "openai-codex/gpt-5.5"],
            "openai/gpt-5.5",
        ],
        ["openai/gone", ["openai/gone", "anthropic/claude", "openai-codex/gpt-5.5"], "openai/gone"],
        [undefined, ["anthropic/claude", "openai-codex/gpt-5.5"], undefined],
    ])("offers %s, the model of the file, as the answer to Enter", async (standing, listed, first) => {
        const seen: unknown[] = [];
        const prompts = {
            note() {},
            async selectAutocomplete(
                message: string,
                options: SelectOption[],
                opts?: { initialValue?: string },
            ) {
                expect(message).toContain("by name, not by price");
                seen.push(
                    options.map((option) => option.value),
                    opts?.initialValue,
                );
                return options[0].value;
            },
        } as unknown as PromptIO;
        const catalog = ["openai-codex/gpt-5.5", "anthropic/claude"];
        await pickModel(prompts, catalog, "context-researcher", standing);
        expect(seen).toEqual([listed, first]);
    });

    it("takes the model of the file by Enter where no list is there, also one that nobody could type", async () => {
        for (const [typed, picked] of [
            ["{env:RESEARCH_MODEL}", "{env:RESEARCH_MODEL}"],
            ["  openai/gpt-5.5 ", "openai/gpt-5.5"],
        ]) {
            const prompts = {
                note() {},
                async text(
                    _message: string,
                    options: { initialValue?: string; validate: (value: string) => unknown },
                ) {
                    expect(options.initialValue).toBe("{env:RESEARCH_MODEL}");
                    expect(options.validate(typed)).toBeUndefined();
                    expect(options.validate("{env:OTHER}")).toBeDefined();
                    return typed;
                },
            } as unknown as PromptIO;
            const standing = "{env:RESEARCH_MODEL}";
            expect(await pickModel(prompts, [], "context-researcher", standing)).toBe(picked);
        }
    });
});

describe("pickSummarizer", () => {
    const model = "openai/gpt-6";
    it.each([
        ["no block", undefined, false, "settings (no model is configured)"],
        ["a blank model", { model: " " }, false, "settings (no model is configured)"],
        [
            "a chain that is turned off",
            { model, disable: true },
            false,
            "settings (history_summarizer.disable is true)",
        ],
        ["a chain", { model, fallback_models: ["google/a"] }, true, `chain (${model}, google/a)`],
    ])("offers to keep the file first, and a model only by choice: %s", async (_name, block, stands, kept) => {
        for (const harness of ["pi", "opencode"] as const) {
            let offered: SelectOption[] = [];
            const picks: string[] = [];
            const prompts = {
                note() {},
                log: { success() {} },
                async selectOne(_message: string, options: SelectOption[]) {
                    offered = options;
                    return picks.shift() ?? options[0].value;
                },
                async selectAutocomplete(_message: string, options: SelectOption[]) {
                    return options[0].value;
                },
            } as unknown as PromptIO;
            const pick = (answer?: string) => {
                if (answer !== undefined) picks.push(answer);
                return pickSummarizer(prompts, ["google/b", "ollama/local"], block, harness);
            };

            expect(await pick()).toEqual({ kind: "keep" });
            expect(offered.map(({ label, recommended }) => [label, recommended ?? false])).toEqual([
                [`Keep the existing summarizer ${kept}`, stands],
                ["Choose a summarizer model", false],
                ["No summarizer: remove every summarizer model field", false],
            ]);
            expect(await pick("remove")).toEqual({ kind: "remove" });
            expect(await pick("model")).toEqual({ kind: "model", model: "google/b" });
        }
    });
});

describe("validateModelId", () => {
    it("accepts canonical provider/model ids, including ids that carry additional slashes", () => {
        expect(validateModelId("anthropic/claude-haiku-4-5")).toBeUndefined();
        expect(validateModelId("  openai/gpt-4o-mini  ")).toBeUndefined();
        expect(validateModelId("openrouter/anthropic/claude-3.5-haiku")).toBeUndefined();
    });

    it("rejects blank input", () => {
        expect(validateModelId("")).toBe("A model id is required");
        expect(validateModelId("   ")).toBe("A model id is required");
    });

    it("rejects a bare model name without a provider", () => {
        expect(validateModelId("claude-haiku")).toMatch(/provider\/model/);
    });

    it("rejects an empty provider or empty model segment", () => {
        expect(validateModelId("/claude-haiku")).toMatch(/provider\/model/);
        expect(validateModelId("anthropic/")).toMatch(/provider\/model/);
        expect(validateModelId("/")).toMatch(/provider\/model/);
    });

    it("rejects whitespace inside the id", () => {
        expect(validateModelId("openai / gpt-5")).toMatch(/without spaces/);
        expect(validateModelId("openai/ gpt-5")).toMatch(/without spaces/);
        expect(validateModelId("open ai/gpt-5")).toMatch(/without spaces/);
        expect(validateModelId("openai/gpt\t5")).toMatch(/without spaces/);
    });

    it("rejects NUL and other control characters inside the id", () => {
        expect(validateModelId("openai/gpt-5\u0000")).toMatch(/control characters/);
        expect(validateModelId("open\u0000ai/gpt-5")).toMatch(/control characters/);
        expect(validateModelId("openai/gpt\u001b5")).toMatch(/control characters/);
        expect(validateModelId("openai/gpt\u007f5")).toMatch(/control characters/);
    });

    it("rejects a provider or model segment that starts with a dash", () => {
        expect(validateModelId("-openai/gpt-5")).toMatch(/start with '-'/);
        expect(validateModelId("openai/-gpt-5")).toMatch(/start with '-'/);
        expect(validateModelId("openai/gpt-5-mini")).toBeUndefined();
    });

    it("rejects a provider or model segment over 256 UTF-8 bytes", () => {
        const emoji = "🙂".repeat(100); // 400 bytes, 200 UTF-16 code units
        expect(validateModelId(`p/${emoji}`)).toMatch(/at most 256 bytes/);
        expect(validateModelId(`${emoji}/m`)).toMatch(/at most 256 bytes/);
        expect(validateModelId(`p/${"m".repeat(256)}`)).toBeUndefined();
        expect(validateModelId(`p/${"m".repeat(257)}`)).toMatch(/at most 256 bytes/);
    });
});
