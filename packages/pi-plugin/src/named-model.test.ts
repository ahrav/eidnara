import { afterEach, expect, it, mock, spyOn } from "bun:test";

import { createCountingPi } from "./__tests__/test-utils";
import {
    ANOTHER_MODEL_STATUS,
    holdToNamedModel,
    NAMED_MODEL_ENV,
    withIdForTitle,
} from "./named-model";

afterEach(() => {
    delete process.env[NAMED_MODEL_ENV];
    mock.restore();
});

/** Whether a child that was started for `named` sends a request where Pi gave it the model `provider/id`. */
function sends(named: string | undefined, provider: string, id: string): boolean {
    if (named === undefined) delete process.env[NAMED_MODEL_ENV];
    else process.env[NAMED_MODEL_ENV] = named;
    const { pi, allHandlers } = createCountingPi();
    holdToNamedModel(pi);
    const exit = spyOn(process, "exit").mockImplementation((() => undefined) as never);
    const write = spyOn(process.stderr, "write").mockImplementation(() => true);
    for (const handler of allHandlers.get("before_provider_request") ?? [])
        (handler as (event: object, ctx: object) => void)({}, { model: { provider, id } });
    const ends = exit.mock.calls.map(([status]) => status);
    write.mockRestore();
    exit.mockRestore();
    if (ends.length > 0) expect(ends).toEqual([ANOTHER_MODEL_STATUS]);
    return ends.length === 0;
}

it.each([
    ["the id itself", "anthropic/claude-haiku-4-5", "anthropic", "claude-haiku-4-5"],
    ["another case", "Anthropic/Claude-Haiku-4-5", "anthropic", "claude-haiku-4-5"],
    ["a date", "anthropic/claude-haiku-4-5", "anthropic", "claude-haiku-4-5-20251001"],
    [
        "a region, a vendor, a date and a version",
        "amazon-bedrock/claude-haiku-4-5",
        "amazon-bedrock",
        "us.anthropic.claude-haiku-4-5-20251001-v1:0",
    ],
    ["a level of thinking", "anthropic/claude-haiku-4-5:high", "anthropic", "claude-haiku-4-5"],
    ["an id with a slash", "openrouter/z-ai/glm-5.1", "openrouter", "z-ai/glm-5.1"],
    ["a name without a provider", "claude-haiku-4-5", "anthropic", "claude-haiku-4-5"],
])("lets a request go to the named model: %s", (_what, named, provider, id) => {
    expect(sends(named, provider, id)).toBe(true);
});

it.each([
    ["a later version", "anthropic/claude-opus", "anthropic", "claude-opus-5-5"],
    ["a cut name", "anthropic/claude-sonnet-4-", "anthropic", "claude-sonnet-4-6"],
    ["a smaller model", "openai/gpt-5.4", "openai", "gpt-5.4-mini"],
    ["another provider", "openai/gpt-5.4", "openrouter", "gpt-5.4"],
    ["a later version of a name without a provider", "claude-opus", "anthropic", "claude-opus-5-5"],
])("ends the child ahead of a request to another model: %s", (_what, named, provider, id) => {
    expect(sends(named, provider, id)).toBe(false);
});

// Pi sends the request all the same behind a handler that throws. An extension can change the model between two requests.
it("ends the child at a later request too, and where the model cannot be read or the reason written", () => {
    process.env[NAMED_MODEL_ENV] = "anthropic/claude-opus";
    const { pi, allHandlers } = createCountingPi();
    holdToNamedModel(pi);
    const [handler] = allHandlers.get("before_provider_request") as [
        (event: object, ctx: object) => void,
    ];
    const exit = spyOn(process, "exit").mockImplementation((() => undefined) as never);
    spyOn(process.stderr, "write").mockImplementation(() => {
        throw new Error("the pipe is closed");
    });
    const unreadable = {
        get model() {
            throw new Error("Pi replaced this context");
        },
    };
    const [named, other] = ["claude-opus", "claude-opus-5-5"].map((id) => ({
        model: { provider: "anthropic", id },
    })) as [object, object];
    handler({}, named);
    expect(exit).not.toHaveBeenCalled();
    for (const ctx of [other, unreadable, { model: undefined }]) handler({}, ctx);
    expect(exit.mock.calls).toEqual([[86], [86], [86]] as never);
});

it("leaves a child that was started for no named model alone", () => {
    expect(sends(undefined, "anthropic", "claude-opus-5-5")).toBe(true);
});

/** Some of the models that Pi 1.10.0 lists, and some that a user's own list can hold. */
const LISTED = [
    ["anthropic", "claude-haiku-4-5", "Claude Haiku 4.5 (latest)"],
    ["anthropic", "claude-haiku-4-5-20251001", "Claude Haiku 4.5"],
    ["anthropic", "claude-opus-5", "Claude Opus 5"],
    ["anthropic", "claude-opus-5-5", "Claude Opus 5.5"],
    ["own", "twice-1", "Twice"],
    ["own", "twice-2", "Twice"],
    ["own", "other", "twice-1"],
    // Pi lists the models of an OpenAI login under a provider of its own.
    ["openai", "gpt-6.2-sol", "GPT-6.2 Sol"],
    ["openai-codex", "gpt-6.2-sol", "GPT-6.2 Sol"],
    ["openai", "writer-a", "Writer"],
    ["openai-codex", "writer-b", "Writer"],
    ["openai-codex", "login-1", "Login Alone"],
].map(([provider, id, name]) => ({ provider, id, name }));

it.each([
    ["a whole title that begins a later one", "anthropic/Claude Opus 5", "anthropic/claude-opus-5"],
    ["another case", "Anthropic/claude HAIKU 4.5", "Anthropic/claude-haiku-4-5-20251001"],
    ["a part of a title", "anthropic/Claude Opus", "anthropic/Claude Opus"],
    ["a title of two models", "own/Twice", "own/Twice"],
    ["an id that is another model's title", "own/twice-1", "own/twice-1"],
    ["a title of another provider", "own/Claude Opus 5", "own/Claude Opus 5"],
    ["a title under both names of OpenAI", "openai/GPT-6.2 Sol", "openai/gpt-6.2-sol"],
    ["a title with another id under each", "openai/Writer", "openai/Writer"],
    ["a title under the other name alone", "openai/Login Alone", "openai/login-1"],
    ["an id", "Anthropic/claude-opus-5", "Anthropic/claude-opus-5"],
])("gives the id for a whole title alone: %s", (_what, named, expected) => {
    expect(withIdForTitle(named, { getAll: () => LISTED as never })).toBe(expected);
});
