import { describe, expect, test } from "bun:test";

import { ALICE, aliceScopeId } from "../../testing/named-person";
import {
    FakeKernel,
    FakeKernelTransport,
    fakeProjectScopeId,
} from "../kernel-client-testing/fake-kernel";
import type { NamedPerson } from "../named-person";
import { isAvailable, KernelClient } from "./client";
import { personTerm, servedTo } from "./person-scope";

const PROJECT = "/repo/project";

/** `printf 'eidnara.principal.v1\0\0\0\0\0\0\0\003bob' | sha256sum`. */
const BOB_TERM = "principal:7ad01cc4f26b8562fec5952d4870a35c1480dc092762e5cfad59019fa360d78b";
const bobScopeId = `${fakeProjectScopeId(PROJECT)}:${BOB_TERM}`;
const BOB: NamedPerson = {
    name: "bob",
    file: "/home/bob/.config/eidnara/eidnara.jsonc",
    readAtMs: 0,
};

describe("personTerm", () => {
    // Rejects a term of another tag, of the length in another form, and of the name alone.
    test("is the entity value that the wire document works out, and the one that sha256sum gives", () => {
        // The worked example of Section 7.2 of `docs/host-wire-protocol.md`.
        expect(personTerm("alice")).toBe(
            "principal:87e9eb5ef64cbb861e3b6fdc4ccbc203a68960f1c4335dc2bbbed534c7a63fc5",
        );
        expect(personTerm("bob")).toBe(BOB_TERM);
    });
});

describe("servedTo", () => {
    // Rejects a reader that takes every row of the form `:principal:` as the session's person's own.
    test("holds a row kept for one person to the person whom the route names", () => {
        const kept = (scope_id: string | null) => ({ scope_id });
        for (const reader of [ALICE, BOB, undefined]) {
            expect(servedTo(kept(fakeProjectScopeId(PROJECT)), reader)).toBe(true);
            expect(servedTo(kept(null), reader)).toBe(true);
            expect(servedTo(kept(`workspace:${"a".repeat(64)}`), reader)).toBe(true);
        }
        expect(servedTo(kept(aliceScopeId(PROJECT)), ALICE)).toBe(true);
        expect(servedTo(kept(bobScopeId), BOB)).toBe(true);
        expect(servedTo(kept(bobScopeId), ALICE)).toBe(false);
        expect(servedTo(kept(aliceScopeId(PROJECT)), BOB)).toBe(false);
        expect(servedTo(kept(aliceScopeId(PROJECT)), undefined)).toBe(false);
    });
});

describe("a read of the client", () => {
    const rule = (n: number) => `mem_${n.toString(16).padStart(32, "0")}`;

    /** A daemon that serves four rows to every route: the project's, alice's, bob's and one of no scope. */
    function served(person: NamedPerson | undefined) {
        const kernel = new FakeKernel();
        const transport = new FakeKernelTransport(kernel);
        transport.person = person;
        for (const n of [1, 2, 3, 4]) {
            kernel.seedDecision({
                object_id: rule(n),
                projectRoot: PROJECT,
                decision_kind: "PROJECT_RULES",
                summary: `Rule ${n}.`,
            });
        }
        kernel.scopeIds.set(rule(2), aliceScopeId(PROJECT));
        kernel.scopeIds.set(rule(3), bobScopeId);
        kernel.scopeIds.set(rule(4), null);
        const client = new KernelClient({
            transport,
            enabled: true,
            clock: () => 0,
            sessionId: "ses-person",
            projectRoot: PROJECT,
        });
        return client.read({ surface: "explicit_search" });
    }

    async function ids(person: NamedPerson | undefined): Promise<string[]> {
        const read = await served(person);
        if (!isAvailable(read)) throw new Error(`not available: ${JSON.stringify(read.state)}`);
        return read.rows.map((row) => row.object.object_id).sort();
    }

    // Rejects a client that hands on each row the daemon answers: it gives alice bob's rule, as the client of
    // `0c8b9e4804` did, where one fault below the plugin lets a second person's row through.
    test("hands on no row that is kept for another person than the session's", async () => {
        expect(await ids(ALICE)).toEqual([rule(1), rule(2), rule(4)]);
        expect(await ids(BOB)).toEqual([rule(1), rule(3), rule(4)]);
        expect(await ids(undefined)).toEqual([rule(1), rule(4)]);
    });
});
