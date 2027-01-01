// Outside seat h583 (explore, fields), 1 January 2027: the words that the search tool hands the agent for the answer
// that the daemon's ranked search gave behind 128 expired rejected approaches (the seat's run in
// `crates/daemon/tests/query_route.rs`). It stands on the seat's own branch, and no ticket lands it.
import { expect, test } from "bun:test";
import type { KernelClient } from "../../shared/kernel-client";
import { packSearchResults } from "./render";
import { searchThroughRoute } from "./route-search";

/** The answer of the run, word for word, in the shape that the client's `query` gives it. */
const ANSWER = {
    state: { kind: "available" },
    kind: "fused",
    degraded: true,
    truncated: false,
    entries: [],
    lanes: {
        dense: { status: "undeclared", reason: null, also: [] },
        exact: { status: "undeclared", reason: null, also: [] },
        lexical: { status: "incomplete", reason: "accepted_bound", also: [] },
    },
};

test("h583: what the agent reads where expired approaches took every row of the lexical lane", async () => {
    let reads = 0;
    const client = {
        connectionIdentity: () => "one",
        query: async () => ANSWER,
        read: async () => {
            reads += 1;
            throw new Error("no read is expected");
        },
    } as unknown as KernelClient;
    const routed = await searchThroughRoute({ client, query: "zeta", limit: 5 });
    expect(routed.kind).toBe("ranked");
    if (routed.kind !== "ranked") return;
    const packed = packSearchResults(
        "zeta",
        routed.results,
        "/home/me/project",
        routed.notes.join("\n"),
    );
    console.log(
        `H583 the tool's text:\n${packed.text}\nH583 reads of the store behind the route's answer: ${reads}`,
    );
    expect(routed.results).toHaveLength(0);
    expect(reads).toBe(0);
});
