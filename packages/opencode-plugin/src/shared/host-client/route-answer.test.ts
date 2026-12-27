import { expect, test } from "bun:test";
import { readRouteAnswer } from "./route-answer";

test("a host's word for a missing runner is read in the form of the contract's, whether this client knows it or not", () => {
    for (const [word, read] of [
        ["descriptor_absent", { harnessUnavailable: "descriptor_absent" }],
        ["a_later_word", { harnessUnavailable: "a_later_word" }],
        ["no word\u001b[2J", {}],
        ["x".repeat(65), {}],
        ["", {}],
        [true, {}],
        [null, {}],
        [undefined, {}],
    ] as const) {
        expect(readRouteAnswer({ harness_unavailable: word })).toEqual(read);
    }
    expect(
        readRouteAnswer({
            credential_differences: { anthropic: "differs" },
            harness_unavailable: "closure_incomplete",
        }),
    ).toEqual({
        credentialDifferences: { anthropic: "differs" },
        keyless: ["google", "openai", "amazon-bedrock"],
        harnessUnavailable: "closure_incomplete",
    });
});

test("a provider that the route claims, or that the host has a word for, is not one that both lack a key for", () => {
    const differences = { google: "absent_on_route", "amazon-bedrock": "a_later_word" };
    const read = (answer: Record<string, unknown>) =>
        readRouteAnswer(answer, { openai: "claim" }).keyless;
    expect(read({ credential_differences: differences })).toEqual(["anthropic"]);
    // A host that compares nothing says nothing of its keys.
    expect(read({})).toBeUndefined();
});
