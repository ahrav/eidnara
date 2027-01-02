import { afterEach, expect, it, mock, spyOn } from "bun:test";

import { createCountingPi } from "./__tests__/test-utils";
import { ANOTHER_MODEL_STATUS, holdToNamedModel, NAMED_MODEL_ENV } from "./named-model";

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
])("lets a request go to the named model: %s", (_what, named, provider, id) => {
    expect(sends(named, provider, id)).toBe(true);
});

it.each([
    ["a later version", "anthropic/claude-opus", "anthropic", "claude-opus-5-5"],
    ["a cut name", "anthropic/claude-sonnet-4-", "anthropic", "claude-sonnet-4-6"],
    ["a smaller model", "openai/gpt-5.4", "openai", "gpt-5.4-mini"],
    ["another provider", "openai/gpt-5.4", "openrouter", "gpt-5.4"],
])("ends the child ahead of a request to another model: %s", (_what, named, provider, id) => {
    expect(sends(named, provider, id)).toBe(false);
});

it("leaves a child that was started for no named model alone", () => {
    expect(sends(undefined, "anthropic", "claude-opus-5-5")).toBe(true);
});
