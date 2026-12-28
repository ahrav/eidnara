import { describe, expect, it } from "bun:test";
import { loadUserTierConfigText } from "@eidnara/opencode/config";
import { MEMORY_EXTRACTION_WAITS_NOTICE } from "@eidnara/opencode/shared/memory-capture";
import { keylessModelNotice, waitingExtractionWarning } from "./waiting-extraction";

const load = (config: unknown) => loadUserTierConfigText("/eidnara.jsonc", JSON.stringify(config));

describe("the notice of a shell without a key for the first model", () => {
    const of = (model: string | undefined, env: Record<string, string> = {}, more = {}) =>
        keylessModelNotice(load({ history_summarizer: { model }, ...more }).config, env);

    it("names what is missing for each provider that the daemon asks", () => {
        for (const [model, missing] of [
            ["anthropic/claude-haiku-4-5", "ANTHROPIC_API_KEY"],
            ["openai/gpt-6", "OPENAI_API_KEY"],
            ["openai-codex/gpt-6", "OPENAI_API_KEY"],
            ["google/gemini-3-flash", "GEMINI_API_KEY"],
            ["amazon-bedrock/claude-haiku-4-5", "AWS credentials"],
        ] as const) {
            const notice = of(model);
            expect(notice).toStartWith(`This shell has no ${missing}. The daemon asks ${model} `);
            expect(notice).toContain("a sign-in inside OpenCode or Pi does not serve for that.");
        }
        expect(of("anthropic/claude-haiku-4-5", { ANTHROPIC_API_KEY: "" })).toBeDefined();
        expect(of("anthropic/claude-haiku-4-5", { OPENAI_API_KEY: "a-key" })).toBeDefined();
    });

    it("names what the daemon does with that model, and says nothing where that is nothing", () => {
        const haiku = "anthropic/claude-haiku-4-5";
        const noFold = { compaction: { enabled: false } };
        const noMemory = { memory: { enabled: false } };
        for (const [more, jobs] of [
            [{}, "fold history and sort memories"],
            [noFold, "sort memories"],
            [noMemory, "fold history"],
            [{ memory: { auto_capture: false } }, "fold history"],
        ] as const)
            expect(of(haiku, {}, more)).toContain(` The daemon asks ${haiku} to ${jobs}, with `);
        expect(of(haiku, {}, { ...noFold, ...noMemory })).toBeUndefined();
        expect(of("openai-codex/gpt-6")).toEndWith(
            " With that key the model is written openai/gpt-6.",
        );
        expect(of("openai/gpt-6")).not.toContain("is written");
    });

    it("is absent with the key, without a model, and where the daemon's key is not this shell's", () => {
        const haiku = "anthropic/claude-haiku-4-5";
        const bedrock = "amazon-bedrock/claude-haiku-4-5";
        expect(of(haiku, { ANTHROPIC_API_KEY: "a-key" })).toBeUndefined();
        expect(of(bedrock, { AWS_PROFILE: "work" })).toBeUndefined();
        const keys = { AWS_ACCESS_KEY_ID: "id", AWS_SECRET_ACCESS_KEY: "s", AWS_REGION: "r" };
        expect(of(bedrock, keys)).toBeUndefined();
        expect(of(undefined)).toBeUndefined();
        expect(of("another-provider/model")).toBeUndefined();
        expect(of(haiku, {}, { enabled: false })).toBeUndefined();
        const host = { connection_file: "/run/connection.json" };
        expect(of(haiku, {}, { host })).toBeUndefined();
    });
});

describe("doctor's warning of messages that wait for a summarizer", () => {
    it("stands where messages are queued and no model is named", () => {
        for (const config of [{}, { history_summarizer: {} }]) {
            expect(waitingExtractionWarning(load(config))).toBe(
                `By the files that doctor reads: ${MEMORY_EXTRACTION_WAITS_NOTICE}`,
            );
        }
        // A daemon that the user started elsewhere can have a model by a file that doctor does not see.
        expect(
            waitingExtractionWarning(load({ host: { connection_file: "/run/connection.json" } })),
        ).toBe(
            `By the files that doctor reads, and the daemon of your host.connection_file can go by others: ${MEMORY_EXTRACTION_WAITS_NOTICE}`,
        );
    });

    it("is absent with a model, and where nothing new is queued or doctor cannot tell", () => {
        for (const config of [
            { history_summarizer: { model: "anthropic/claude-haiku-4-5" } },
            { history_summarizer: { model: "anthropic/claude-haiku-4-5", disable: true } },
            { enabled: false },
            { memory: { enabled: false } },
            { memory: { auto_capture: false } },
            { compaction: { enabled: "false" } },
        ]) {
            expect([config, waitingExtractionWarning(load(config))]).toEqual([config, undefined]);
        }
        expect(waitingExtractionWarning(undefined)).toBeUndefined();
        expect(waitingExtractionWarning(load({}), "nothing loads Eidnara")).toBeUndefined();
    });
});
