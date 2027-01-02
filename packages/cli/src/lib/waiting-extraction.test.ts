import { describe, expect, it } from "bun:test";
import { loadUserTierConfigText } from "@eidnara/opencode/config";
import { MEMORY_EXTRACTION_WAITS_NOTICE } from "@eidnara/opencode/shared/memory-capture";
import { CHOOSE_MODEL_ANSWER } from "@eidnara/opencode/shared/setup-answers";
import {
    endSetup,
    keylessModelNotice,
    proposedWithoutModelWarning,
    uncallableModelWarning,
    unlistedModelNotice,
    waitingExtractionWarning,
    waitsWhileOffNotice,
} from "./waiting-extraction";

const load = (config: unknown) => loadUserTierConfigText("/eidnara.jsonc", JSON.stringify(config));

describe("a doctor's warning of a summarizer that the daemon cannot call", () => {
    type Harness = "OpenCode" | "Pi";
    const of = (history_summarizer: object, more = {}, harness: Harness = "OpenCode") =>
        uncallableModelWarning(load({ history_summarizer, ...more }).config, harness);
    const COPILOT = "github-copilot/gpt-5.4";
    const CALLS = "It calls Anthropic, OpenAI, Google and Amazon Bedrock.";
    const SETUP = `Run \`eidnara setup\` and answer \`${CHOOSE_MODEL_ANSWER}\`.`;
    const byHand = (models: string) =>
        `Take ${models} out of history_summarizer.fallback_models by hand: setup leaves that key as it is.`;

    it("names each such model by its key, and the step that ends the warning", () => {
        const good = "openai/gpt-6";
        // The block, what it says of the models, its steps, and the block as it stands behind them.
        for (const [block, named, steps, then] of [
            [
                { model: `github-copilot /gpt-5.4`, thinking_level: "medium" },
                `${COPILOT}, which history_summarizer.model names, so it does not use it`,
                SETUP,
                { model: good },
            ],
            [
                { model: good, fallback_models: ["openrouter/a", COPILOT] },
                `openrouter/a or ${COPILOT}, which history_summarizer.fallback_models names, so it does not use them`,
                byHand(`openrouter/a and ${COPILOT}`),
                { model: good, fallback_models: [] },
            ],
            // A fallback is asked first where no model stands ahead of it.
            [
                { fallback_models: [COPILOT] },
                `${COPILOT}, which history_summarizer.fallback_models names, so it does not use it`,
                byHand(COPILOT),
                {},
            ],
            [
                { model: "openrouter/a", fallback_models: [good, COPILOT] },
                `openrouter/a, which history_summarizer.model names, or ${COPILOT}, which history_summarizer.fallback_models names, so it does not use them`,
                `${SETUP} ${byHand(COPILOT)}`,
                { model: good, fallback_models: [good] },
            ],
            // Setup takes both keys of the module out, and then the third one counts again.
            [
                {
                    module_model: good,
                    module_fallback_models: ["openrouter/a"],
                    fallback_models: [COPILOT],
                },
                "openrouter/a, which history_summarizer.module_fallback_models names, so it does not use it",
                `${SETUP} ${byHand(COPILOT)}`,
                { model: good, fallback_models: [] },
            ],
        ] as const) {
            expect(of(block)).toBe(
                `The daemon cannot call ${named} to fold history and sort memories. ${CALLS} ${steps}`,
            );
            expect(of(then)).toBeUndefined();
        }
    });

    it("tells OpenCode's user how a name that Pi alone has is written there", () => {
        for (const [model, written] of [
            ["openai-codex/gpt-6", "openai/gpt-6"],
            ["google-antigravity/gemini-3-flash", "google/gemini-3-flash"],
        ] as const) {
            expect(of({ model })).toBe(
                `The daemon cannot call ${model}, which history_summarizer.model names, so it does not use it to fold history and sort memories. ${CALLS} Write ${written} for ${model}, a name that Pi alone has.`,
            );
            expect(of({ model: written })).toBeUndefined();
            expect(of({ model }, {}, "Pi")).toBeUndefined();
            // The line on a missing key would say that the daemon asks this model.
            const { config } = load({ history_summarizer: { model } });
            expect(keylessModelNotice(config, {}, "OpenCode")).toBeUndefined();
            expect(keylessModelNotice(config, {}, "Pi")).toContain(`The daemon asks ${model} to`);
        }
    });

    it("says nothing of a model that the daemon calls, or where it calls none", () => {
        for (const harness of ["OpenCode", "Pi"] as const)
            for (const model of [
                "anthropic/claude-haiku-4-5",
                "openai/gpt-6",
                "google/gemini-3-flash",
                "amazon-bedrock/claude-haiku-4-5",
            ])
                expect(of({ model }, {}, harness)).toBeUndefined();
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
            expect(notice).toContain(" A charge goes to that key or account.");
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
    const waits = (once: string) =>
        `What you say still waits and is read once you ${once}; a message can be dropped once it has waited more than seven days and you have worked in its project with its harness for an hour, and once it has waited more than 30 days in any case. To keep none of it, set memory.auto_capture to false.`;

    it("says that they wait, and how to keep none", () => {
        expect(waitsWhileOffNotice(load(off))).toBe(
            `By the files that doctor reads: ${waits("take the key out")}`,
        );
        // Without a model nothing reads them once the key is out.
        expect(waitsWhileOffNotice(load({ history_summarizer: { disable: true } }))).toBe(
            `By the files that doctor reads: ${waits("take the key out and name a summarizer model")}`,
        );
        for (const block of [{ module_model: model }, { fallback_models: [model] }]) {
            const config = { history_summarizer: { ...block, disable: true } };
            expect(waitsWhileOffNotice(load(config))).toContain("take the key out; ");
        }
        const host = { connection_file: "/run/connection.json" };
        expect(waitsWhileOffNotice(load({ ...off, host }))).toBe(
            `By the files that doctor reads, and the daemon of your host.connection_file can go by others: ${waits("take the key out")}`,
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

describe("what setup says at its end of a name that Pi alone has", () => {
    const wordsFor = (harness: "OpenCode" | "Pi", more = {}) => {
        const warned: string[] = [];
        const prompts = {
            log: { message: () => {}, warn: (text: string) => warned.push(text) },
            outro: () => {},
        } as unknown as Parameters<typeof endSetup>[0];
        const saved = process.env.OPENAI_API_KEY;
        delete process.env.OPENAI_API_KEY;
        try {
            const file = { history_summarizer: { model: "openai-codex/gpt-6" }, ...more };
            endSetup(prompts, file, "Done.", { harness, models: [] }, load(file));
        } finally {
            if (saved !== undefined) process.env.OPENAI_API_KEY = saved;
        }
        return warned;
    };

    it("is that OpenCode's daemon cannot call it, and for Pi that the key is missing", () => {
        expect(wordsFor("OpenCode")).toEqual([
            expect.stringMatching(
                /^The daemon cannot call openai-codex\/gpt-6, .* Write openai\/gpt-6 for/,
            ),
        ]);
        expect(wordsFor("Pi")).toEqual([
            expect.stringMatching(
                /^This shell has no OPENAI_API_KEY\. The daemon asks openai-codex\/gpt-6 /,
            ),
        ]);
        // A daemon that the file names was started elsewhere. A blank name is none to the daemon and the plugin.
        const named = (connection_file: string) => wordsFor("Pi", { host: { connection_file } });
        expect([named("/srv/connection.json").length, named(" ").length]).toEqual([0, 1]);
    });
});

describe("what setup says where no model is asked", () => {
    const model = "anthropic/claude-haiku-4-5";
    const off = (more = {}) => ({ history_summarizer: { ...more, disable: true } });
    const lastLine = (file: Record<string, unknown>) => {
        let last = "";
        const prompts = {
            log: { message: () => {}, warn: () => {} },
            outro: (text: string) => {
                last = text;
            },
        } as unknown as Parameters<typeof endSetup>[0];
        endSetup(prompts, file, "Done.", { harness: "Pi", models: [] }, load(file));
        return last;
    };

    it("says that taking the key out brings it back only where a model stands beside it", () => {
        for (const [more, alone] of [
            [{ model }, "take that key out of the file, or "],
            [{ fallback_models: [model] }, "take that key out of the file, or "],
            [{}, ""],
        ] as const) {
            expect(lastLine(off(more))).toBe(
                `history_summarizer.disable is true: Eidnara makes no summaries, and memory capture makes no memories. What is said until then waits in Eidnara's store, except in a project whose own file turns memory capture off. With memory.auto_capture set to false, no new message waits. To have them, ${alone}run this again and choose "${CHOOSE_MODEL_ANSWER}".`,
            );
        }
    });

    // Rejects two sentences that are always printed, and a condition written anew that asks for `auto_capture` alone.
    it.each([
        "auto_capture",
        "auto_promote",
        "enabled",
    ])("promises no wait where memory.%s is false", (key) => {
        for (const [file, line] of [
            [
                {},
                'No summarizer model is named: Eidnara makes no summaries, and memory capture makes no memories. To name one, run this again and choose "Choose a summarizer model".',
            ],
            [
                off({ model }),
                'history_summarizer.disable is true: Eidnara makes no summaries, and memory capture makes no memories. To have them, take that key out of the file, or run this again and choose "Choose a summarizer model".',
            ],
        ] as const)
            expect(lastLine({ ...file, memory: { [key]: false } })).toBe(line);
    });

    it("says of the file that it is about to write what ends the wait", () => {
        for (const [more, does, until] of [
            [{ model }, "(history_summarizer.disable)", "it is on again"],
            [
                {},
                "(history_summarizer.disable) and names no model for it",
                "it is on again and has one",
            ],
        ] as const)
            expect(proposedWithoutModelWarning(load(off(more)))).toBe(
                `The proposed user configuration turns the summarizer off ${does}. Until ${until}, memory extraction waits. A message that waits can be dropped once it has waited more than seven days and you have worked in its project with its harness for an hour, and once it has waited more than 30 days in any case; memories already saved are unaffected.`,
            );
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
