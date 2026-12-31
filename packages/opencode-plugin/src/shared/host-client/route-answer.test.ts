import { expect, test } from "bun:test";
import { readRouteAnswer } from "./route-answer";
import { RouteHandle } from "./route-handle";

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

test("the file that turned a route's memory off is read, also with a word of a later host, and no value of another form is", () => {
    const user = { cause: "switch", tier: "user", file: "eidnara.json" };
    const read = { cause: "switch", tier: "user", unread: false, shownPath: "eidnara.json" };
    for (const [memory_off, memoryOff] of [
        [user, read],
        [
            { cause: "unread_file", tier: "project", file: "eidnara.jsonc" },
            { cause: "unread_file", tier: "project", unread: true, shownPath: "eidnara.jsonc" },
        ],
        [
            { ...user, tier: "checkout_root" },
            { ...read, tier: "checkout_root" },
        ],
        [
            { ...user, cause: "a_later_cause" },
            { ...read, cause: "other" },
        ],
        [
            { ...user, tier: "a_later_tier" },
            { ...read, tier: undefined },
        ],
        [
            { ...user, file: "a\u001b[2J/b" },
            { ...read, shownPath: "a??2J?b" },
        ],
    ] as const) {
        const answer = readRouteAnswer({ memory_off });
        expect(answer).toStrictEqual({ memoryOff });
        expect(new RouteHandle(7, 1, answer).memoryOff).toStrictEqual(memoryOff);
    }
    const { file: _, ...withoutFile } = user;
    for (const other of [undefined, null, true, "switch", [], withoutFile, { ...user, tier: 1 }])
        expect(readRouteAnswer({ memory_off: other })).toStrictEqual({});
});

test("the words for a route's addresses are read beside those for its credentials, and a later one is left out", () => {
    const address_differences = {
        anthropic: "absent_on_route",
        google: "absent_on_host",
        openai: "differs",
        "amazon-bedrock": 1,
        mistral: "differs",
    };
    const addressDifferences = { anthropic: "absent_on_route", openai: "differs" } as const;
    const credential_differences = { google: "differs", openai: "absent_on_host" };
    const answer = readRouteAnswer({ address_differences, credential_differences });
    expect(answer).toEqual({
        addressDifferences,
        credentialDifferences: { google: "differs", openai: "absent_on_host" },
        keyless: ["anthropic", "amazon-bedrock"],
    });
    expect(new RouteHandle(7, 1, answer)).toMatchObject(answer);
    expect(readRouteAnswer({ address_differences: {} })).toEqual({ addressDifferences: {} });
    // A host that compared nothing has not agreed.
    for (const nothing of [undefined, null, "differs"])
        expect(readRouteAnswer({ address_differences: nothing })).toEqual({});
});

test("a provider that the route claims, or that the host has a word for, is not one that both lack a key for", () => {
    const differences = { google: "absent_on_route", "amazon-bedrock": "a_later_word" };
    const read = (answer: Record<string, unknown>) =>
        readRouteAnswer(answer, { openai: "claim" }).keyless;
    expect(read({ credential_differences: differences })).toEqual(["anthropic"]);
    // A host that compares nothing says nothing of its keys.
    expect(read({})).toBeUndefined();
});
