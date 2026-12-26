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
        harnessUnavailable: "closure_incomplete",
    });
});
