import { describe, expect, it } from "bun:test";
import { loadUserTierConfigText } from "@eidnara/opencode/config";
import {
    MEMORY_EXTRACTION_WAITS_NOTICE,
    MESSAGES_WAIT_WHILE_OFF,
} from "@eidnara/opencode/shared/memory-capture";
import {
    keylessModelNotice,
    uncallableModelWarning,
    unlistedModelNotice,
    waitingExtractionWarning,
    waitsWhileOffNotice,
} from "./waiting-extraction";

const load = (config: unknown) => loadUserTierConfigText("/eidnara.jsonc", JSON.stringify(config));

describe("a doctor's warning of a summarizer that the daemon cannot call", () => {
    const of = (history_summarizer: object, more = {}) =>
        uncallableModelWarning(load({ history_summarizer, ...more }).config);
    const COPILOT = "github-copilot/gpt-5.4";

    it("names each such model of the chain, whatever stands beside it", () => {
        for (const [block, named] of [
            [{ model: COPILOT }, COPILOT],
            [{ model: COPILOT, thinking_level: "medium" }, COPILOT],
            [{ model: "github-copilot /gpt-5.4" }, COPILOT],
            [
                { model: "openrouter/a", fallback_models: ["openai/gpt-6", COPILOT] },
                `openrouter/a or ${COPILOT}`,
            ],
        ] as const)
            expect(of(block)).toBe(
                `The daemon cannot call ${named}, which history_summarizer names, so it does not use it to fold history and sort memories. It calls Anthropic, OpenAI, Google and Amazon Bedrock. Run \`eidnara setup\` and answer \`Choose a summarizer model\`.`,
            );
    });

    it("says nothing of a model that the daemon calls, by each spelling, or where it calls none", () => {
        for (const model of [
            "anthropic/claude-haiku-4-5",
            "openai/gpt-6",
            "openai-codex/gpt-6",
            "google/gemini-3-flash",
            "google-antigravity/gemini-3-flash",
            "amazon-bedrock/claude-haiku-4-5",
        ])
            expect(of({ model })).toBeUndefined();
        expect(of({})).toBeUndefined();
        expect(of({ model: COPILOT, disable: true })).toBeUndefined();
        expect(of({ model: COPILOT }, { enabled: false })).toBeUndefined();
        const idle = { compaction: { enabled: false }, memory: { enabled: false } };
        expect(of({ model: COPILOT }, idle)).toBeUndefined();
    });
});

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

describe("setup's word on a model that the harness does not list", () => {
    const of = (block: object, models: string[], more = {}) =>
        unlistedModelNotice(load({ history_summarizer: block, ...more }).config, {
            harness: "OpenCode",
            models,
        });
    const haiku = { model: "anthropic/claude-haiku-4-5" };

    it("says that nothing typed there becomes a memory, and what helps", () => {
        const notice = of(haiku, ["openai/gpt-6"]);
        expect(notice).toStartWith("OpenCode lists no model anthropic/claude-haiku-4-5. ");
        expect(notice).toContain(" so it becomes no memory until you connect its provider in ");
        expect(notice).toEndWith("Summaries are the daemon's and go by its own key.");
        const two = { ...haiku, fallback_models: ["google/gemini-3-flash"] };
        expect(of(two, ["openai/gpt-6"])).toContain("4-5 or google/gemini-3-flash. ");
    });

    it("is absent where one of the chain is listed in any spelling, and where nothing is read or known", () => {
        expect(of(haiku, ["openai/gpt-6", haiku.model])).toBeUndefined();
        expect(of({ model: "openai/gpt-6" }, ["openai-codex/gpt-6"])).toBeUndefined();
        expect(
            of({ ...haiku, fallback_models: ["openai/gpt-6"] }, ["openai/gpt-6"]),
        ).toBeUndefined();
        // Its short ids name a model that is listed by a longer one.
        expect(of({ model: "amazon-bedrock/claude-haiku-4-5" }, ["openai/gpt-6"])).toBeUndefined();
        expect(of(haiku, [])).toBeUndefined();
        expect(of({}, ["openai/gpt-6"])).toBeUndefined();
        for (const more of [{ enabled: false }, { memory: { auto_capture: false } }])
            expect(of(haiku, ["openai/gpt-6"], more)).toBeUndefined();
    });
});

describe("what doctor says of messages that wait while the summarizer is off", () => {
    const model = "anthropic/claude-haiku-4-5";
    const off = { history_summarizer: { model, disable: true } };

    it("says that they wait, and how to keep none", () => {
        expect(waitsWhileOffNotice(load(off))).toBe(
            `By the files that doctor reads: ${MESSAGES_WAIT_WHILE_OFF}`,
        );
        const host = { connection_file: "/run/connection.json" };
        expect(waitsWhileOffNotice(load({ ...off, host }))).toBe(
            `By the files that doctor reads, and the daemon of your host.connection_file can go by others: ${MESSAGES_WAIT_WHILE_OFF}`,
        );
    });

    it("says nothing where the key is not set, or where none is queued", () => {
        for (const config of [
            {},
            { history_summarizer: { model } },
            { history_summarizer: { model, disable: false } },
            { ...off, enabled: false },
            { ...off, memory: { auto_capture: false } },
            { ...off, memory: { enabled: false } },
        ])
            expect(waitsWhileOffNotice(load(config))).toBeUndefined();
        expect(waitsWhileOffNotice(load(off), "no entry loads Eidnara")).toBeUndefined();
        expect(waitsWhileOffNotice(undefined)).toBeUndefined();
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
