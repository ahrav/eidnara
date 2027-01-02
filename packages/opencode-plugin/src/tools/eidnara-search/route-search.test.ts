import { describe, expect, it, setSystemTime } from "bun:test";
import { mkdirSync } from "node:fs";
import { join } from "node:path";
import { resolveProjectRootDirectory } from "../../features/context/project-identity";
import { Deadline } from "../../shared/host-client";
import { KernelClient, LaneFullError } from "../../shared/kernel-client";
import { renderAntiMemoryContent } from "../../shared/kernel-client/anti-memory";
import { FakeKernel, FakeKernelTransport } from "../../shared/kernel-client-testing/fake-kernel";
import { checkoutTree } from "../../testing/checkout-tree";
import { ALICE, aliceScopeId } from "../../testing/named-person";
import type { KernelClientResolver } from "../eidnara-memory/types";
import { LABELED_ROW_NOTE } from "./constants";
import { executeEidnaraSearch } from "./execute";
import { ROUTE_MAX_SELECTORS, ROUTE_SEARCH_DEADLINE_MS, searchThroughRoute } from "./route-search";

const ctx = { sessionID: "ses-route", directory: "/tmp/eidnara-route" };
const id = (n: number) => `mem_${String(n).padStart(32, "0")}`;

type Entry = {
    object?: string;
    revision?: number;
    lanes?: string[];
    labeled?: boolean;
    causality?: string;
    /** The fused position; the daemon keeps it when it filters earlier entries out. */
    position?: number;
};

function fused(entries: Entry[], extra: Record<string, unknown> = {}) {
    return {
        kind: "fused",
        degraded: false,
        truncated: false,
        lanes: {
            exact: { status: "complete" },
            lexical: { status: "complete" },
            dense: { status: "complete" },
        },
        entries: entries.map((entry, index) => ({
            occurrence_id: `occ-${index}`,
            position: entry.position ?? index + 1,
            score: 1 / (index + 1),
            lanes: Object.fromEntries(
                (entry.lanes ?? ["dense"]).map((lane) => [lane, { position: index + 1, raw: 0.5 }]),
            ),
            ...(entry.object
                ? {
                      canonical: {
                          decision_object_id: entry.object,
                          source_revision: entry.revision ?? 1,
                          visibility: entry.labeled ? "labeled" : "visible",
                          causality: entry.causality ?? "unknown",
                      },
                  }
                : {}),
        })),
        ...extra,
    };
}

function harness(transport = new FakeKernelTransport(new FakeKernel())) {
    const kernelClient: KernelClientResolver = ({ sessionId, projectRoot }) =>
        new KernelClient({ transport, enabled: true, sessionId, projectRoot });
    const deps = { kernelClient, resolveProjectPath: () => "git:route-project" };
    const run = (args: Record<string, unknown>, abort?: AbortSignal, directory = ctx.directory) =>
        executeEidnaraSearch(deps, args, { ...ctx, directory, ...(abort && { abort }) });
    return { kernel: transport.kernel, transport, run };
}

const methods = (transport: FakeKernelTransport) => transport.calls.map((call) => call.method);

describe("eidnara_search through the fused route", () => {
    it("renders hydrated canonical text in fused order for a match only the route can rank", async () => {
        const { kernel, transport, run } = harness();
        kernel.seedDecision({
            object_id: id(1),
            decision_kind: "CONSTRAINTS",
            summary: "Keep the store embedded.",
        });
        kernel.seedDecision({
            object_id: id(2),
            decision_kind: "NAMING",
            summary: "Handlers end in Handler.",
        });
        kernel.seedDecision({
            object_id: id(3),
            decision_kind: "NAMING",
            summary: "Unranked memory.",
        });
        const bodies: Record<string, unknown>[] = [];
        kernel.routeReply = (body) => {
            bodies.push(body);
            return fused([
                { object: id(2), lanes: ["dense"] },
                {},
                { object: id(1), lanes: ["lexical"] },
                { object: id(2), lanes: ["exact"] },
            ]);
        };
        const execution = await run({ query: "semantic phrasing" });
        expect(execution.status).toBe("complete");
        if (execution.status !== "complete") return;
        expect(execution.prePack.map((result) => result.objectId)).toEqual([id(2), id(1)]);
        expect(execution.text).toContain(`[1] [memory] score=1.00 id=${id(2)}`);
        expect(execution.text).toContain("match=fused lanes=exact,dense");
        expect(execution.text).toContain("Handlers end in Handler.");
        expect(execution.text).toContain("Keep the store embedded.");
        expect(execution.text).not.toContain("Unranked memory.");
        expect(execution.text).not.toContain("legacy snapshot");
        expect(execution.text).not.toContain("ranked search is not set up");
        expect(methods(transport)).toEqual(["retrieval.query", "kernel.read"]);
        expect(transport.calls[1]?.body).toMatchObject({ object_ids: [id(2), id(1)] });
        expect(bodies[0]).toMatchObject({ query: "semantic phrasing", destination: "local" });
        expect(bodies[0]?.remaining_ms as number).toBeLessThanOrEqual(ROUTE_SEARCH_DEADLINE_MS);
        expect(Number.isSafeInteger(bodies[0]?.remaining_ms)).toBe(true);
    });

    it("says that memory is busy where the ranked call or either read of the stored rows finds the lane full", async () => {
        const unranked = { kind: "terminal", terminal: "lane_unavailable" };
        for (const [method, ranked] of [
            ["retrieval.query", unranked],
            ["kernel.read", unranked],
            ["kernel.read", fused([{ object: id(1) }])],
        ] as const) {
            class FullLane extends FakeKernelTransport {
                override async call(args: Parameters<FakeKernelTransport["call"]>[0]) {
                    if (args.method === method) throw new LaneFullError();
                    return super.call(args);
                }
            }
            const { kernel, run } = harness(new FullLane());
            kernel.routeReply = () => ranked;
            expect(await run({ query: "made-up words" })).toEqual({
                status: "invalid",
                text: "Error: Memory is busy with other calls. Nothing is wrong: send this call again by itself.",
            });
        }
    });

    it("puts the agent's own warning that holds every word ahead of ten rules of the user that hold one, wherever the scan answers", async () => {
        const words = "redis session caching";
        for (const [terminal, query] of [
            ["disabled", words],
            ["lane_unavailable", words],
            ["disabled", `${words} `.repeat(6).trim()],
        ] as const) {
            const { kernel, run } = harness();
            kernel.routeReply = () => ({ kind: "terminal", terminal });
            const warning = id(11);
            kernel.seedDecision({
                object_id: warning,
                decision_kind: "REJECTED_APPROACH",
                summary: renderAntiMemoryContent({
                    trigger: "session caching",
                    rejectedStrategy: "Redis",
                    rejectionReason: "it creates split ownership",
                }),
            });
            // Each rule says one of the three words. Capture's record beside it holds the other two, and it is not ranked.
            for (let index = 1; index <= 10; index += 1) {
                kernel.seedDecision({
                    object_id: id(index),
                    decision_kind: "PROJECT_RULES",
                    summary: `User stated: Rule ${index} of a session.`,
                    rationale: JSON.stringify({
                        source: "memory_capture",
                        session: "s1",
                        model: "redis/caching",
                    }),
                    source_id: "memory_capture",
                    labeled: false,
                });
            }
            const found = await run({ query });
            if (found.status !== "complete") throw new Error(found.text);
            expect(found.prePack).toHaveLength(10);
            expect(found.prePack[0]).toMatchObject({ objectId: warning, score: 1 });
            expect(found.prePack[1]?.score).toBeCloseTo(1 / 3);
            expect(found.text).not.toContain("marked stale");
        }
    });

    it("ranks by the score and says so where the daemon does not tell the stale marks", async () => {
        const answers: (() => unknown)[] = [
            () => ({ state: { kind: "unavailable", reason: "store_unavailable" } }),
            () => ({ state: { kind: "available" }, chains: [] }),
            () => {
                throw new Error("no such method");
            },
        ];
        for (const answer of answers) {
            class TellsNoMarks extends FakeKernelTransport {
                override async call(args: Parameters<FakeKernelTransport["call"]>[0]) {
                    return args.method === "kernel.chain" ? answer() : super.call(args);
                }
            }
            const { kernel, run } = harness(new TellsNoMarks(new FakeKernel()));
            for (const [object, summary, disposition] of [
                [id(1), "Cut releases on Thursdays.", "stale"],
                [id(2), "Releases go out on Fridays.", "active"],
            ] as const) {
                kernel.seedDecision({
                    object_id: object,
                    decision_kind: "PROJECT_RULES",
                    summary,
                    labeled: false,
                    disposition,
                });
            }
            const found = await run({ query: "cut releases" });
            if (found.status !== "complete") throw new Error(found.text);
            expect(found.prePack.map(({ objectId }) => objectId)).toEqual([id(1), id(2)]);
            expect(found.text.split("\n").find((line) => line.includes(`id=${id(1)} `))).toEndWith(
                " trust=[labeled] (kept for search; no line of its own in <project-memory>)",
            );
            expect(found.text).toContain(
                "Memory: the daemon did not say which memories are marked stale, so one that is can stand ahead of the others.",
            );
        }
    });

    it("can show a stale rule in a long word search while short queries still rank", async () => {
        const { kernel, transport, run } = harness();
        const projectRoot = resolveProjectRootDirectory(ctx.directory);
        for (const object of [id(1), id(2)]) {
            kernel.seedDecision({
                object_id: object,
                projectRoot,
                decision_kind: "PROJECT_RULES",
                summary: "Keep an explicit retention policy.",
                labeled: false,
            });
        }
        // Model the healthy route's current decisions; the snapshot still reads labeled rows.
        kernel.routeReply = () =>
            fused(
                [id(1), id(2)]
                    .filter((object) => kernel.objects.get(object)?.disposition === "active")
                    .map((object) => ({ object, lanes: ["lexical"] })),
            );
        const before = await run({ query: "retention" });
        if (before.status !== "complete") throw new Error(before.text);
        expect(before.prePack.map(({ objectId, matchType }) => [objectId, matchType])).toEqual([
            [id(1), "fused"],
            [id(2), "fused"],
        ]);
        expect(
            kernel.reply({
                sessionId: ctx.sessionID,
                projectRoot,
                method: "kernel.commit",
                body: {
                    intent: { operation_key: "stale-retention", request_digest: "digest" },
                    tokens: [],
                    operations: [{ op: "disposition", object_id: id(2), event: "mark_stale" }],
                    source_kind: "assistant",
                },
            }),
        ).toMatchObject({ state: { kind: "available" } });

        const short = await run({ query: "retention" });
        if (short.status !== "complete") throw new Error(short.text);
        expect(short.prePack.map(({ objectId, matchType }) => [objectId, matchType])).toEqual([
            [id(1), "fused"],
        ]);
        expect(short.text).not.toContain(id(2));
        const beforeLong = transport.calls.length;
        const long = await run({ query: "retention ".repeat(17).trim() });
        if (long.status !== "complete") throw new Error(long.text);
        const staleLine = long.text.split("\n").find((line) => line.includes(`id=${id(2)}`));
        expect(staleLine).toEndWith(
            " match=lexical trust=[stale] (marked stale: it no longer holds)",
        );
        expect(long.text).not.toContain("legacy snapshot");
        expect(long.text).not.toContain("ranked search is not set up");
        expect(long.text).not.toContain("ask again with fewer words");
        expect(methods(transport).slice(beforeLong)).toEqual(["kernel.read", "kernel.chain"]);
    });

    it("renders the survivors of a ranking whose filtered entries left position gaps", async () => {
        const { kernel, transport, run } = harness();
        kernel.seedDecision({
            object_id: id(1),
            decision_kind: "NAMING",
            summary: "Second survivor.",
        });
        kernel.seedDecision({
            object_id: id(2),
            decision_kind: "NAMING",
            summary: "First survivor.",
        });
        kernel.routeReply = () =>
            fused([
                { object: id(2), position: 2 },
                { object: id(1), position: 4 },
            ]);
        const execution = await run({ query: "survivor" });
        if (execution.status !== "complete") throw new Error(execution.text);
        expect(execution.prePack.map((result) => result.objectId)).toEqual([id(2), id(1)]);
        expect(execution.text).toContain("First survivor.");
        expect(execution.text).toContain("Second survivor.");
        expect(methods(transport)).toEqual(["retrieval.query", "kernel.read"]);
    });

    it("refuses with the daemon's typed state when the route answers a state-only envelope", async () => {
        const cases = [
            {
                state: { kind: "unavailable", reason: "store_starting" },
                text: "Memory is unavailable while the store opens",
            },
            {
                state: { kind: "invalid", reason: "project_mismatch" },
                text: "The request named a project other than the bound one.",
            },
        ];
        for (const { state, text } of cases) {
            const { kernel, transport, run } = harness();
            kernel.seedDecision({
                object_id: id(1),
                decision_kind: "NAMING",
                summary: "memory text",
            });
            kernel.routeReply = () => ({ state });
            const execution = await run({ query: "memory text" });
            expect(execution.status).toBe("invalid");
            expect(execution.text).toContain(text);
            expect(execution.text).not.toContain("does not recognize");
            expect(methods(transport)).toEqual(["retrieval.query"]);
        }
    });

    it("translates explicit memory ids into route selectors and refuses more than the route probes", async () => {
        const { kernel, transport, run } = harness();
        kernel.seedDecision({ object_id: id(1), decision_kind: "NAMING", summary: "Direct hit." });
        let sent: unknown;
        kernel.routeReply = (body) => {
            sent = body.query;
            return fused([{ object: id(1), lanes: ["exact"] }]);
        };
        const direct = await run({ query: `${id(1)}@7 ${id(1)}` });
        expect(sent).toBe(`id:${id(1)}`);
        expect(direct.text).toContain("Direct hit.");

        transport.calls.length = 0;
        const atLimit = Array.from({ length: ROUTE_MAX_SELECTORS }, (_, n) => id(n + 10)).join(" ");
        await run({ query: atLimit });
        expect(methods(transport)).toEqual(["retrieval.query", "kernel.read", "kernel.chain"]);
        transport.calls.length = 0;
        const many = Array.from({ length: ROUTE_MAX_SELECTORS + 1 }, (_, n) => id(n + 10)).join(
            " ",
        );
        const refused = await run({ query: many });
        expect(refused.status).toBe("invalid");
        expect(transport.calls).toHaveLength(0);
    });

    it("limits results and leaves sources: [] without any daemon call", async () => {
        const { kernel, transport, run } = harness();
        for (let n = 1; n <= 40; n += 1) {
            kernel.seedDecision({
                object_id: id(n),
                decision_kind: "NAMING",
                summary: `Memory ${n}.`,
            });
        }
        kernel.routeReply = () =>
            fused(Array.from({ length: 32 }, (_, n) => ({ object: id(n + 1) })));
        const limited = await run({ query: "memory", limit: 3 });
        if (limited.status !== "complete") throw new Error(limited.text);
        expect(limited.prePack.map((result) => result.objectId)).toEqual([id(1), id(2), id(3)]);
        expect(transport.calls[1]?.body).toMatchObject({ object_ids: [id(1), id(2), id(3)] });

        transport.calls.length = 0;
        const none = await run({ query: "memory", sources: [] });
        expect(none.status).toBe("complete");
        expect(transport.calls).toHaveLength(0);
    });

    it("ranks a memory-only source subset through the route exactly as the default sources do", async () => {
        const rendered = async (sources?: string[]) => {
            const { kernel, transport, run } = harness();
            kernel.seedDecision({ object_id: id(1), decision_kind: "NAMING", summary: "First." });
            kernel.seedDecision({ object_id: id(2), decision_kind: "NAMING", summary: "Second." });
            let request: Record<string, unknown> = {};
            kernel.routeReply = (body) => {
                const { remaining_ms: _remaining, ...rest } = body;
                request = rest;
                return fused([{ object: id(2) }, { object: id(1) }]);
            };
            const execution = await run(
                sources === undefined ? { query: "order" } : { query: "order", sources },
            );
            if (execution.status !== "complete") throw new Error(execution.text);
            return {
                order: execution.prePack.map((result) => result.objectId),
                methods: methods(transport),
                request,
                text: execution.text,
            };
        };
        const memoryOnly = await rendered(["memory"]);
        expect(memoryOnly.order).toEqual([id(2), id(1)]);
        expect(memoryOnly.methods).toEqual(["retrieval.query", "kernel.read"]);
        expect(memoryOnly.request).toMatchObject({ query: "order", destination: "local" });
        expect(await rendered()).toEqual(memoryOnly);
    });

    it("renders no memory text when the hydration read answers a project mismatch", async () => {
        const { kernel, transport, run } = harness();
        kernel.seedDecision({
            object_id: id(1),
            decision_kind: "NAMING",
            summary: "Text bound to the ranked project.",
        });
        kernel.routeReply = () => fused([{ object: id(1) }]);
        kernel.surfaceStates.set("explicit_search", {
            kind: "invalid",
            reason: "project_mismatch",
        });
        const execution = await run({ query: "bound project" });
        expect(execution.status).toBe("invalid");
        expect(execution.text).toContain("The request named a project other than the bound one.");
        expect(execution.text).not.toContain("Text bound to the ranked project.");
        expect(methods(transport)).toEqual(["retrieval.query", "kernel.read"]);
    });

    it("answers a healthy empty ranking without the snapshot scan", async () => {
        const { kernel, transport, run } = harness();
        kernel.seedDecision({ object_id: id(1), decision_kind: "NAMING", summary: "memory text" });
        kernel.routeReply = () => fused([]);
        const execution = await run({ query: "memory text" });
        expect(execution.text).toBe(
            `No results found for "memory text" in the memories of ${ctx.directory}.`,
        );
        expect(methods(transport)).toEqual(["retrieval.query"]);

        transport.calls.length = 0;
        kernel.routeReply = () => fused([{}, {}]);
        const unmatched = await run({ query: "memory text" });
        expect(unmatched.text).toContain(
            "Memory: the fused ranking matched no current memory decisions.",
        );
        expect(methods(transport)).toEqual(["retrieval.query"]);
    });

    it("names both roots of a session below a checkout's root ahead of a ranked hit and a ranked miss", async () => {
        const { kernel, transport, run } = harness();
        const { first, below, remove } = checkoutTree();
        kernel.seedDecision({
            object_id: id(1),
            projectRoot: first,
            decision_kind: "NAMING",
            summary: "Handlers end in Handler.",
        });
        const lead = `Memory search and the memory tool go by the memories of ${first}; this session's block, capture and list go by ${below}.\nAn id that the agent's memory search or memory tool gives cannot be marked by /eidnara-memory-mark in this session. Start OpenCode at ${first} to list and change its memories.\n\n`;
        try {
            kernel.routeReply = () => fused([{ object: id(1) }]);
            const hit = await run({ query: "handler names" }, undefined, below);
            expect(hit.text).toStartWith(`${lead}Found 1 result for "handler names":\n\n`);
            expect(hit.text).toContain("Handlers end in Handler.");
            kernel.routeReply = () => fused([]);
            const miss = await run({ query: "handler names" }, undefined, below);
            expect(miss.text).toBe(
                `${lead}No results found for "handler names" in the memories of ${first}.`,
            );
            expect(methods(transport)).toEqual([
                "retrieval.query",
                "kernel.read",
                "retrieval.query",
            ]);
            expect(transport.calls.map((call) => call.projectRoot)).toEqual(Array(3).fill(first));
            kernel.routeReply = () => {
                mkdirSync(join(below, ".git"));
                return fused([]);
            };
            const during = await run({ query: "handler names" }, undefined, below);
            expect(during.text).toBe(miss.text);
        } finally {
            remove();
        }
    });

    // Rejects a search that answers from the ranking alone, whose index holds no memory of one person.
    it("returns a memory that is kept for the person whom the session names, by a question of few words", async () => {
        const { kernel, transport, run } = harness();
        transport.person = ALICE;
        const note = { decision_kind: "NAMING" };
        kernel.seedDecision({
            ...note,
            object_id: id(1),
            summary: "Release notes go to the wiki.",
        });
        kernel.seedDecision({ ...note, object_id: id(2), summary: "Call the staging host heron." });
        kernel.scopeIds.set(id(2), aliceScopeId(ctx.directory));
        // What the daemon ranks on her route: nothing of hers stands in its index.
        kernel.routeReply = () => fused([{ object: id(1) }]);
        const found = await run({ query: "staging host" });
        expect(found.text).toContain("Call the staging host heron.");
        expect(found.text).toContain("Release notes go to the wiki.");
        // Hers alone, where the ranking matches nothing, and by her id, which the daemon's index does not hold either.
        kernel.routeReply = () => fused([]);
        for (const query of ["staging host", id(2), `id:${id(2)}`, `id:"${id(2)}"`]) {
            const alone = await run({ query });
            expect(
                alone.status === "complete" && alone.prePack.map(({ objectId }) => objectId),
            ).toEqual([id(2)]);
        }
        // By a selector among words that her memory does not hold, also ahead of a ranked one, and by no id that the daemon
        // would not read there.
        kernel.routeReply = () => fused([{ object: id(1) }]);
        const named = `id:${id(2)}`;
        for (const query of [
            `what of ${named}, please`,
            `(${named} tells`,
            `is id:"${id(2)}" old?`,
        ]) {
            const first = await run({ query, limit: 1 });
            expect(first.status === "complete" && first.prePack[0]?.objectId).toBe(id(2));
        }
        for (const query of [`what of valid:${id(2)} then`, `what of ${named}. Then`]) {
            const other = await run({ query });
            expect(other.text).toContain("Release notes go to the wiki.");
            expect(other.text).not.toContain("heron.");
        }
        // What the value of another selector holds names nothing, and an id is any text that the daemon reads as one.
        const held = await run({ query: `error:"reported ${named}"` });
        expect(held.text).not.toContain("heron.");
        // Nor is it a word of the question; a value that the daemon refuses is, and what stands in it is read.
        for (const query of ["path:src/heron", "what of sha:0e70 and config:heron"]) {
            expect((await run({ query })).text).not.toContain("heron.");
        }
        for (const query of [
            `find sha:nope/${named}`,
            `find path:/${named}`,
            `a path:%zz/${named}`,
        ]) {
            const inner = await run({ query, limit: 1 });
            expect(inner.status === "complete" && inner.prePack[0]?.objectId).toBe(id(2));
        }
        const spaced = "reviewed decision, 7";
        kernel.seedDecision({ ...note, object_id: spaced, summary: "Herons nest in May." });
        kernel.scopeIds.set(spaced, aliceScopeId(ctx.directory));
        const found7 = await run({ query: `find id:"${spaced}"`, limit: 1 });
        expect(found7.text).toContain("Herons nest in May.");
    });

    /** What a search of `query` returns in alice's session, each by its number: `hers` are kept for her, and the daemon ranks
     * `ranked` in their order. A memory's text is its words and its number. */
    async function laid(query: string, hers: string[], ranked: string[], limit: number) {
        const { kernel, transport, run } = harness();
        transport.person = ALICE;
        for (const [index, summary] of [...hers, ...ranked].entries()) {
            kernel.seedDecision({ object_id: id(index), decision_kind: "NAMING", summary });
            if (index < hers.length) kernel.scopeIds.set(id(index), aliceScopeId(ctx.directory));
        }
        const objects = ranked.map((_, index) => ({ object: id(hers.length + index) }));
        kernel.routeReply = () => fused(objects);
        const found = await run({ query, limit });
        if (found.status !== "complete") throw new Error(found.text);
        // Each place scores by itself, whoever's memory stands there.
        expect(found.prePack.map(({ score }) => score)).toEqual(
            found.prePack.map((_, index) => 1 / (index + 1)),
        );
        return found.prePack.map((result) => (result.source === "memory" ? result.content : ""));
    }

    // Rejects hers behind the ranked ones, hers ahead of them all, hers by turns whatever they hold, and two of hers in a
    // row, by which her weak matches would fill the answer.
    it("lays the person's own memories among the ranked ones by the question's words, and by turns at as many", async () => {
        const staging = "where staging host";
        // Hers is the only good match, and a weak one, each at a limit of 1.
        expect(await laid(staging, ["the staging host is heron"], ["host names"], 1)).toEqual([
            "the staging host is heron",
        ]);
        expect(await laid(staging, ["host names"], ["the staging host is heron"], 1)).toEqual([
            "the staging host is heron",
        ]);
        const weak = ["host a", "host b", "host c"];
        const strong = ["staging host d", "staging host e"];
        // At as many words the ranked one is first, and then they take turns; the newest of hers is her best.
        expect(await laid(staging, weak, ["host x", "host y", "host z"], 5)).toEqual([
            "host x",
            "host c",
            "host y",
            "host b",
            "host z",
        ]);
        // Each ranked one that holds more goes ahead of every weak one of hers.
        expect(await laid(staging, weak, [...strong, "host x"], 4)).toEqual([
            ...strong,
            "host c",
            "host x",
        ]);
        // Each of hers that holds more goes ahead of a ranked one, and one alone of each.
        expect(await laid(staging, strong, ["host x", "a memory by meaning"], 10)).toEqual([
            "staging host e",
            "host x",
            "staging host d",
            "a memory by meaning",
        ]);
    });

    // Rejects an order that takes the message of which capture has one of hers for words that its text holds, among hers and
    // beside the ranked ones.
    it("lays one of hers that the question's message id finds behind one that holds more of its words, and behind a ranked one that holds as few", async () => {
        const { kernel, transport, run } = harness();
        transport.person = ALICE;
        const captured = {
            object_id: id(1),
            decision_kind: "NAMING",
            summary: "User stated: Call the host heron.",
            rationale: JSON.stringify({ source: "memory_capture", message: "msg-77" }),
            source_id: "memory_capture",
        };
        kernel.seedDecision(captured);
        kernel.scopeIds.set(id(1), aliceScopeId(ctx.directory));
        kernel.seedDecision({ object_id: id(2), decision_kind: "NAMING", summary: "By meaning." });
        kernel.routeReply = () => fused([{ object: id(2) }]);
        const found = async (limit: number) => {
            const answer = await run({ query: "msg-77", limit });
            return answer.status === "complete" && answer.prePack.map((hit) => hit.objectId);
        };
        expect(await found(5)).toEqual([id(2), id(1)]);
        kernel.seedDecision({
            object_id: id(3),
            decision_kind: "NAMING",
            summary: "Port 77 takes each msg.",
        });
        kernel.scopeIds.set(id(3), aliceScopeId(ctx.directory));
        // Hers of the message is the newest again.
        kernel.seedDecision(captured);
        expect(await found(1)).toEqual([id(3)]);
    });

    const BUSY = { state: { kind: "unavailable", reason: "store_busy" } };
    const NOT_ALL_READ =
        "Memory: not all memories were read, so one that is kept for you alone can be missing here.";
    const LEFT_OUT =
        "Memory: some memories that are kept for you alone are left out here, since their state could not be read or changed meanwhile.";

    /** Alice's session, in which the daemon ranks one memory of the project, "Shared words.", and `hers` are labeled ones of her own, from 1 on. */
    function alicesSearch(hers: string[]) {
        const { kernel, transport, run } = harness();
        transport.person = ALICE;
        const note = { decision_kind: "NAMING", labeled: true };
        for (const [index, summary] of hers.entries()) {
            kernel.seedDecision({ ...note, object_id: id(index + 1), summary });
            kernel.scopeIds.set(id(index + 1), aliceScopeId(ctx.directory));
        }
        kernel.seedDecision({ ...note, object_id: id(0), summary: "Shared words." });
        kernel.routeReply = () => fused([{ object: id(0) }]);
        const reply = transport.call.bind(transport);
        /** Lets `answer` stand for each answer to `method`. `timeoutMs` is the time that the call had. */
        const answering = (
            method: string,
            answer: (given: object, body: object, timeoutMs?: number) => unknown,
        ) => {
            transport.call = async (args) => {
                const given = (await reply(args)) as object;
                if (args.method !== method) return given;
                return answer(given, args.body as object, args.timeoutMs);
            };
        };
        // Its clock stands still until a test moves it, so no load of the host ends a search.
        const time = { ms: 0 };
        const clock = () => time.ms;
        const scope = { sessionId: ctx.sessionID, projectRoot: ctx.directory };
        const client = new KernelClient({ transport, enabled: true, clock, ...scope });
        const search = async (query: string, limit = 5) => {
            const deadline = Deadline.start(ROUTE_SEARCH_DEADLINE_MS, clock);
            const found = await searchThroughRoute({ client, query, limit, deadline });
            if (found.kind !== "ranked") throw new Error(found.kind);
            const ids = found.results.map(({ objectId }) => objectId);
            return { ids, notes: found.notes, leftMs: deadline.remainingMs() };
        };
        return { kernel, transport, run, answering, time, search };
    }

    /** Whether the body is of a read of the stored rows, and not of one that names its rows. */
    const isScan = (body: object) => (body as { object_ids?: unknown }).object_ids == null;

    // Rejects one of hers that is marked stale, as the ranking leaves it out, or that no longer stands behind the read of its
    // row; one that is shown though nobody could say so; and an answer that hides that it leaves one out.
    it("returns of hers only what the daemon says is live and not stale, and says where it could not say so", async () => {
        const { kernel, run, answering } = alicesSearch([
            "The staging host is heron.",
            "The staging host is egret.",
            "The staging host is ibis.",
        ]);
        const query = "staging host";
        const egret = {
            object_id: id(2),
            decision_kind: "NAMING",
            summary: "The staging host is egret.",
        };
        for (const [n, disposition] of [
            [1, "stale"],
            [3, "disputed"],
        ] as const) {
            const row = kernel.objects.get(id(n));
            if (row) row.disposition = disposition;
        }
        const told = await run({ query });
        expect(told.text).not.toContain("is heron.");
        for (const shown of ["is egret.", "is ibis."]) expect(told.text).toContain(shown);
        expect(told.text).not.toContain(LEFT_OUT);
        // A stale one takes no place from the next that the question names.
        const named = await run({ query: `${id(1)} ${id(2)}`, limit: 1 });
        expect(named.status === "complete" && named.prePack.map((hit) => hit.objectId)).toEqual([
            id(2),
        ]);
        answering("kernel.chain", () => BUSY);
        const untold = await run({ query });
        expect(untold.status).toBe("complete");
        expect(untold.text).toContain("Shared words.");
        expect(untold.text).toContain(LEFT_OUT);
        expect(untold.text).not.toContain("The staging host is");
        // One whose chain the daemon could not follow, so that it can be stale, though it is served still.
        answering("kernel.chain", (given, body) => {
            const { chains } = given as { chains: object[] };
            const unresolved = { state: "unresolved" };
            const { ids } = body as { ids: string[] };
            return { ...given, chains: chains.map((c, n) => (ids[n] === id(2) ? unresolved : c)) };
        });
        const unfollowed = await run({ query });
        expect(unfollowed.text).not.toContain("is egret.");
        expect(unfollowed.text).toContain("is ibis.");
        expect(unfollowed.text).toContain(LEFT_OUT);
        // Archived, and rejected, between the scan and the question whether it stands. The chain of a rejected one says that
        // it lives, and nothing beside.
        for (const isArchived of [true, false]) {
            answering("kernel.read", (given, body) => {
                const row = kernel.objects.get(id(2));
                if (!row || !isScan(body)) return given;
                if (isArchived) row.invalidated_commit_seq = kernel.tip;
                else {
                    const rejected = { disposition: "rejected", labeled: false } as const;
                    kernel.seedDecision({ ...egret, ...rejected });
                }
                return given;
            });
            const left = await run({ query });
            expect(left.text).not.toContain("is egret.");
            expect(left.text).toContain("is ibis.");
            // A rejected one is left out as a stale one is.
            expect(left.text.includes(LEFT_OUT)).toBe(isArchived);
            kernel.seedDecision(egret);
        }
    });

    // Rejects one of hers that is shown by an answer that came behind the time for it, and a rejected approach whose time
    // ended while the daemon was asked.
    it("returns nothing of hers by a late answer, and no rejected approach that ended meanwhile", async () => {
        const late = alicesSearch(["The staging host is heron."]);
        late.answering("kernel.chain", (given) => {
            late.time.ms += ROUTE_SEARCH_DEADLINE_MS / 2;
            return given;
        });
        expect(await late.search("staging host")).toMatchObject({
            ids: [id(0)],
            notes: [LEFT_OUT],
        });
        const ending = alicesSearch([]);
        const endsAt = Date.UTC(2040, 0, 1);
        setSystemTime(endsAt - 60_000);
        ending.kernel.seedDecision({
            object_id: id(1),
            decision_kind: "REJECTED_APPROACH",
            summary: renderAntiMemoryContent({
                trigger: "staging host",
                rejectedStrategy: "Call it heron",
                rejectionReason: "Taken",
                expiresAt: endsAt,
            }),
        });
        ending.kernel.scopeIds.set(id(1), aliceScopeId(ctx.directory));
        expect((await ending.search("staging host")).ids).toEqual([id(1), id(0)]);
        ending.answering("kernel.chain", (given) => {
            setSystemTime(endsAt + 1);
            return given;
        });
        try {
            expect(await ending.search("staging host")).toMatchObject({ ids: [id(0)], notes: [] });
        } finally {
            setSystemTime();
        }
    });

    // Rejects a contest that is read ahead of hers, whose observation can be gone by the end of the search, and a note on
    // the contest of a ranked memory that hers took the place of.
    it("reads what contests a memory behind all others, and for those alone that it returns", async () => {
        const { kernel, search, run, answering } = alicesSearch(["The staging host is heron."]);
        const contest = { memory: id(9), stated_seq: 1 };
        kernel.seedDecision({
            object_id: id(0),
            decision_kind: "NAMING",
            labeled: false,
            summary: "User stated: Shared words.",
            rationale: JSON.stringify({ source: "memory_capture", contested_by: contest }),
            source_id: "memory_capture",
        });
        kernel.seedDecision({ object_id: id(9), decision_kind: "NAMING", summary: "Other words." });
        expect((await run({ query: "staging host" })).text).toContain("Other words.");
        const contesting9 = { object_id: id(9), decision_kind: "NAMING", summary: "Other words." };
        for (const isArchived of [false, true]) {
            answering("kernel.read", (given, body) => {
                if (!isScan(body)) return given;
                const row = kernel.objects.get(id(9));
                if (row && isArchived) row.invalidated_commit_seq = kernel.tip;
                // A rejected one lives on in its chain.
                else if (row) row.disposition = "rejected";
                return given;
            });
            const both = await run({ query: "staging host" });
            expect(both.text).toContain("Shared words.");
            expect(both.text).not.toContain("Other words.");
            kernel.seedDecision(contesting9);
        }
        const contesting = kernel.objects.get(id(9));
        if (contesting) contesting.invalidated_commit_seq = null;
        answering("kernel.chain", (given, body) =>
            (body as { ids: string[] }).ids.includes(id(9)) ? BUSY : given,
        );
        const unread = "could not be checked just now";
        expect((await run({ query: "staging host" })).text).toContain(unread);
        expect(await search("staging host", 1)).toMatchObject({ ids: [id(1)], notes: [] });
    });

    // Rejects a search that a named person loses to the read of her own memories, and one that says of her what the read of
    // the workspace's rows does not know.
    it("keeps the ranked memories where hers cannot be read, and says that not all memories were read", async () => {
        for (const hers of [["The staging host is heron."], []]) {
            const { kernel, run, answering } = alicesSearch(hers);
            const query = "staging host";
            expect((await run({ query })).text).not.toContain("Memory:");
            answering("kernel.read", (given, body) => (isScan(body) ? BUSY : given));
            const unread = await run({ query });
            expect(unread.status).toBe("complete");
            expect(unread.text).toContain("Shared words.");
            expect(unread.text).toContain(NOT_ALL_READ);
            kernel.routeReply = () => fused([]);
            expect((await run({ query })).text).toContain(NOT_ALL_READ);
            answering("kernel.read", (given, body) =>
                isScan(body) ? { ...given, truncated: true } : given,
            );
            const cut = await run({ query });
            expect(cut.text).toContain(NOT_ALL_READ);
            expect(cut.text.includes("is heron.")).toBe(hers.length > 0);
        }
    });

    // Rejects a read of hers ahead of the ranked rows, which then find no time left, and one that leaves no time for the
    // question whether hers still stand.
    it("reads hers in the time that the ranked memories leave, and keeps some for the question whether they stand", async () => {
        const { transport, answering, search, time } = alicesSearch(["The staging host is heron."]);
        // A page of the stored rows takes 2.6 seconds, and a call that has less ends with its time.
        answering("kernel.read", (given, body, timeoutMs = 0) => {
            if (!isScan(body)) return given;
            time.ms += Math.min(2_600, timeoutMs);
            return timeoutMs < 2_600 ? BUSY : { ...given, truncated: true };
        });
        const found = await search("staging host");
        expect(found).toMatchObject({ ids: [id(1), id(0)], notes: [NOT_ALL_READ] });
        expect(transport.calls[1]?.body).toMatchObject({ object_ids: [id(0)] });
        // What reads the newest version of an id, or a contest, comes behind hers and has as much time as they had.
        expect(found.leftMs).toBeGreaterThanOrEqual(ROUTE_SEARCH_DEADLINE_MS / 2);
    });

    // Rejects a search that keeps no more of hers than one question for the marks names, and gives up where those are stale;
    // one that is silent where a better one of hers found no room; and one that says so where each was asked about, or where
    // those without room rank behind what it returns.
    it("finds one of hers behind more stale ones than one question names, or says that it did not look at all", async () => {
        for (const [stale, lives] of [
            [129, true],
            [1_024, true],
            [1_024, false],
        ] as const) {
            const { kernel, search } = alicesSearch(Array(stale + 1).fill("The staging host."));
            for (let n = lives ? 2 : 1; n <= stale + 1; n += 1) {
                const row = kernel.objects.get(id(n));
                if (row) row.disposition = "stale";
            }
            if (!lives) kernel.objects.delete(id(1));
            // One of hers that holds fewer of the words, and is no labeled one.
            const weak = { object_id: id(5_000), decision_kind: "NAMING", summary: "A host." };
            kernel.seedDecision({ ...weak, labeled: false });
            kernel.scopeIds.set(id(5_000), aliceScopeId(ctx.directory));
            const { ids, notes } = await search("staging host", 1);
            // Of the two that stand, the weak one is the answer only where the other found no room, and the answer says so.
            expect([id(1), id(5_000)]).toContain(ids[0]);
            const isMissed = lives && ids[0] !== id(1);
            expect(notes).toEqual(isMissed ? [NOT_ALL_READ] : []);
            if (stale === 129) expect(ids).toEqual([id(1)]);
            if (!lives) expect(ids).toEqual([id(5_000)]);
        }
        const { kernel, search } = alicesSearch(Array(1_025).fill("The staging host."));
        expect(await search("staging host", 1)).toMatchObject({ ids: [id(1_025)], notes: [] });
        for (let n = 66; n <= 1_025; n += 1) {
            const row = kernel.objects.get(id(n));
            if (row) row.disposition = "stale";
        }
        expect(await search("staging host", 1)).toMatchObject({ ids: [id(65)], notes: [] });
    });

    // Rejects one of hers that is returned by the answer on an earlier question, though it was gone at the last one.
    it("asks about each of hers that it returns in the last question of all", async () => {
        const { kernel, search, transport, answering } = alicesSearch(
            Array(70).fill("The staging host."),
        );
        for (let n = 7; n <= 69; n += 1) {
            const row = kernel.objects.get(id(n));
            if (row) row.disposition = "stale";
        }
        expect((await search("staging host", 2)).ids).toEqual([id(70), id(0)]);
        const asked = transport.calls.filter(({ method }) => method === "kernel.chain");
        expect(asked.map(({ body }) => (body as { ids: string[] }).ids.length)).toEqual([64, 7]);
        let questions = 0;
        answering("kernel.chain", (given) => {
            questions += 1;
            const row = kernel.objects.get(id(70));
            if (row) row.invalidated_commit_seq = kernel.tip;
            return given;
        });
        const { ids, notes } = await search("staging host", 2);
        expect([questions, ids, notes]).toEqual([2, [id(6), id(0)], [LEFT_OUT]]);
    });

    // Rejects a search of little time that never looks for hers, since all of it is kept for the last question.
    it("looks for hers also in a search that has little time left", async () => {
        const { transport, time } = alicesSearch(["The staging host is heron."]);
        const clock = () => time.ms;
        const scope = { sessionId: ctx.sessionID, projectRoot: ctx.directory };
        const client = new KernelClient({ transport, enabled: true, clock, ...scope });
        const deadline = Deadline.start(3_000, clock);
        const found = await searchThroughRoute({
            client,
            query: "staging host",
            limit: 5,
            deadline,
        });
        expect(found.kind === "ranked" && found.results.map((hit) => hit.objectId)).toEqual([
            id(1),
            id(0),
        ]);
    });

    // Rejects the room that one group of the scan takes from another: those that only the message of capture finds hold none
    // of the question's words.
    it("finds one of hers that holds the words behind a thousand that the message of capture finds", async () => {
        const { kernel, search } = alicesSearch(["Port 77 takes each msg."]);
        for (let n = 2; n <= 1_026; n += 1) {
            kernel.seedDecision({
                object_id: id(n),
                decision_kind: "NAMING",
                summary: "User stated: Call the host heron.",
                rationale: JSON.stringify({ source: "memory_capture", message: "msg-77" }),
                source_id: "memory_capture",
            });
            kernel.scopeIds.set(id(n), aliceScopeId(ctx.directory));
        }
        expect(await search("msg-77", 1)).toMatchObject({ ids: [id(1)], notes: [] });
    });

    // Rejects an answer to a session that reads under another name by its end, and one out of the project that it left, also
    // where the summaries alone were searched.
    it("shows nothing where the session has another reader or another project by the end", async () => {
        const { transport } = alicesSearch(["The staging host is heron."]);
        let directories = 0;
        const searched = (args: object, moves: () => string) =>
            executeEidnaraSearch(
                {
                    kernelClient: ({ sessionId, projectRoot }) =>
                        new KernelClient({ transport, enabled: true, sessionId, projectRoot }),
                    resolveProjectPath: () => "git:route-project",
                    resolveSessionDirectory: async () => {
                        directories += 1;
                        return directories % 2 === 0 ? moves() : ctx.directory;
                    },
                    summaries: async () => ({
                        content: [{ type: "text", text: "[]" }],
                        isError: false,
                    }),
                },
                { query: "staging host", ...args },
                ctx,
            );
        expect((await searched({}, () => ctx.directory)).text).toContain("is heron.");
        const renamed = await searched({}, () => {
            transport.person = { ...ALICE, name: "bob" };
            return ctx.directory;
        });
        transport.person = ALICE;
        const moved = await searched({ sources: ["session"] }, () => `${ctx.directory}-other`);
        for (const { status, text } of [renamed, moved]) {
            expect(status).toBe("invalid");
            expect(text).toContain("moved to another project, or reads under another name");
        }
    });

    // Rejects hers as the answer to a search that its caller cancelled while the daemon was asked whether they stand.
    it("answers that it was cancelled where the caller cancels behind the read of hers", async () => {
        const { kernel, run, answering } = alicesSearch(["The staging host is heron."]);
        for (const ranking of [[{ object: id(0) }], []]) {
            kernel.routeReply = () => fused(ranking);
            for (const method of ["kernel.chain", "kernel.read"]) {
                const controller = new AbortController();
                answering(method, (given) => {
                    controller.abort();
                    return given;
                });
                const found = await run({ query: "staging host" }, controller.signal);
                expect(found.status).toBe("invalid");
                expect(found.text).toContain("The memory request was cancelled");
            }
        }
    });

    // Rejects a miss that is put together from the ranking of one daemon and the rows of the next.
    it("searches again where the daemon changes between an empty ranking and the read of hers", async () => {
        const { kernel, transport, run, answering } = alicesSearch([]);
        let daemon = "first";
        transport.connectionIdentity = () => daemon;
        kernel.routeReply = () => fused(daemon === "first" ? [] : [{ object: id(0) }]);
        answering("retrieval.query", (given) => {
            daemon = "second";
            return given;
        });
        expect((await run({ query: "staging host" })).text).toContain("Shared words.");
    });

    it("falls back to the labeled snapshot scan only for a disabled or unavailable route", async () => {
        for (const terminal of ["disabled", "lane_unavailable"]) {
            const { kernel, transport, run } = harness();
            kernel.seedDecision({
                object_id: id(1),
                decision_kind: "NAMING",
                summary: "memory text",
            });
            kernel.routeReply = () => ({ kind: "terminal", terminal, reason: "no_family" });
            const execution = await run({ query: "memory text" });
            expect(execution.text).toContain(
                "Memory: the fused search route is unavailable (no_family); results come from the legacy snapshot scan.",
            );
            expect(execution.text).not.toContain("ranked search is not set up");
            expect(execution.text).toContain(`id=${id(1)}`);
            expect(methods(transport)).toEqual(["retrieval.query", "kernel.read", "kernel.chain"]);
        }
        const refusals: unknown[] = [
            { kind: "terminal", terminal: "unauthorized" },
            { kind: "terminal", terminal: "deadline" },
            { kind: "terminal", terminal: "cancelled" },
            { kind: "terminal", terminal: "required_context_failure" },
            {
                ...fused([]),
                entries: [
                    {
                        occurrence_id: "occ-0",
                        position: 1,
                        lanes: { dense: { position: 1, raw: 0.5 } },
                        canonical: {
                            decision_object_id: id(1),
                            source_revision: 1,
                            visibility: "hidden",
                            causality: "unknown",
                        },
                    },
                ],
            },
            {
                ...fused([]),
                entries: [
                    {
                        occurrence_id: "occ-0",
                        position: 2,
                        lanes: { dense: { position: 1, raw: 0.5 } },
                    },
                    {
                        occurrence_id: "occ-1",
                        position: 2,
                        lanes: { dense: { position: 2, raw: 0.4 } },
                    },
                ],
            },
            {
                ...fused([]),
                entries: [
                    {
                        occurrence_id: "occ-0",
                        position: 1,
                        lanes: { sparse: { position: 1, raw: 0.5 } },
                    },
                ],
            },
            { kind: "fused", entries: "not-a-list" },
            { kind: "terminal", terminal: "made_up" },
            fused([{ object: id(1), causality: "trusted" }]),
            {
                ...fused([]),
                entries: [
                    {
                        occurrence_id: "occ-0",
                        position: 1,
                        lanes: { dense: { position: 1, raw: 0.5 } },
                        canonical: {
                            decision_object_id: id(1),
                            source_revision: 1,
                            visibility: "visible",
                        },
                    },
                ],
            },
        ];
        for (const reply of refusals) {
            const { kernel, transport, run } = harness();
            kernel.seedDecision({
                object_id: id(1),
                decision_kind: "NAMING",
                summary: "memory text",
            });
            kernel.routeReply = () => reply as Record<string, unknown>;
            const execution = await run({ query: "memory text" });
            expect(execution.status).toBe("invalid");
            expect(execution.text).not.toContain(id(1));
            expect(methods(transport)).toEqual(["retrieval.query"]);
        }
    });

    it("says that ranked search is not set up for `no_manifest` alone, ahead of the scan's result", async () => {
        const notSetUp =
            "Memory: ranked search is not set up on this installation, or the daemon has just started; this answer reads the stored rows.";
        // A search by words, one that finds nothing and one by ids, each behind the `reason` that the route gives.
        const answers = async (reason?: string) => {
            const { kernel, transport, run } = harness();
            // By the words of the question that each holds, the three stand in an order that is neither the one in
            // which they were stored nor its reverse.
            const stored = ["memory", "memory text words", "memory text"];
            stored.forEach((summary, index) => {
                kernel.seedDecision({ object_id: id(index + 1), decision_kind: "NAMING", summary });
            });
            // The fourth holds every word and is marked stale. The scan knows no mark and hands it over first, as the
            // newest of the two that hold every word; the answer has it behind the others.
            kernel.seedDecision({
                object_id: id(4),
                decision_kind: "NAMING",
                summary: "words of memory text",
                disposition: "stale",
            });
            kernel.routeReply = () => ({
                kind: "terminal",
                terminal: "lane_unavailable",
                ...(reason && { reason }),
            });
            const texts: string[] = [];
            // The ids are asked in an order of their own: the read returns its rows newest first, and neither that
            // order, nor its reverse, nor the order of the ids is the one asked.
            const ids = [id(3), id(1), id(2)].join(" ");
            for (const query of ["memory text words", "nothing here", ids]) {
                texts.push((await run({ query })).text);
            }
            const asked = ["retrieval.query", "kernel.read"];
            expect(methods(transport)).toEqual([...asked, "kernel.chain", ...asked, ...asked]);
            return texts;
        };
        const said = await answers("no_manifest");
        for (const text of said) {
            expect(text).toStartWith(`${notSetUp}\n\n`);
            expect(text).not.toMatch(/unavailable|legacy/i);
        }
        const [byWords, miss, byIds] = said.map((text) => text.slice(notSetUp.length));
        const rowsOf = (text: string) =>
            [...text.matchAll(/\n\n\[(\d)\] \[memory\] score=(\d\.\d\d) id=(\w+) /g)].map((row) =>
                row.slice(1),
            );
        // Three of the three words, then two, then one, and behind them the one that is marked stale.
        expect(byWords).toStartWith('\n\nFound 4 results for "memory text words":\n\n[1] ');
        expect(rowsOf(byWords)).toEqual([
            ["1", "1.00", id(2)],
            ["2", "0.67", id(3)],
            ["3", "0.33", id(1)],
            ["4", "1.00", id(4)],
        ]);
        expect(miss).toBe(
            `\n\nNo results found for "nothing here" in the memories of ${ctx.directory}.`,
        );
        // The rows of a search by ids stand as the ids were asked.
        expect(byIds).toStartWith(`\n\nFound 3 results for "${id(3)} ${id(1)} ${id(2)}":\n\n[1] `);
        expect(rowsOf(byIds)).toEqual([
            ["1", "1.00", id(3)],
            ["2", "1.00", id(1)],
            ["3", "1.00", id(2)],
        ]);
        // A damaged record, a refused one and a route that names no reason are not the state in which an installation
        // ships: each keeps today's sentence with its word, and the same answer behind it.
        for (const reason of ["records_malformed", "manifest_identity", undefined]) {
            const line = `Memory: the fused search route is unavailable (${reason ?? "lane_unavailable"}); results come from the legacy snapshot scan.`;
            expect(await answers(reason)).toEqual(
                [byWords, miss, byIds].map((behind) => line + behind),
            );
        }
    });

    it("renders no stale, withdrawn, or expired text that changed after ranking", async () => {
        const { kernel, run } = harness();
        kernel.seedDecision({
            object_id: id(1),
            decision_kind: "NAMING",
            summary: "Revised text.",
            source_revision: 2,
        });
        kernel.seedDecision({
            object_id: id(2),
            decision_kind: "NAMING",
            summary: "Other domain.",
            domain_id: "notes",
        });
        kernel.seedDecision({
            object_id: id(3),
            decision_kind: "REJECTED_APPROACH",
            summary: renderAntiMemoryContent({
                trigger: "cache",
                rejectedStrategy: "Use Redis",
                rejectionReason: "offline",
                saferAlternative: null,
                expiresAt: 1,
            }),
        });
        kernel.seedDecision({
            object_id: id(4),
            decision_kind: "NAMING",
            summary: "Still current.",
        });
        kernel.routeReply = () =>
            fused([
                { object: id(1), revision: 1 },
                { object: id(2) },
                { object: id(3) },
                { object: id(5) },
                { object: id(4) },
                { object: id(4), revision: 2 },
            ]);
        const execution = await run({ query: "anything" });
        if (execution.status !== "complete") throw new Error(execution.text);
        expect(execution.prePack).toEqual([]);
        expect(execution.text).not.toContain("Revised text.");
        expect(execution.text).not.toContain("Other domain.");
        expect(execution.text).not.toContain("Use Redis");
        expect(execution.text).not.toContain("Still current.");
        expect(execution.text).toContain(
            "Memory: 3 ranked memories changed or became unreadable after ranking and were not rendered.",
        );
    });

    it("gives a ranked decision of another domain no result place and no stale note", async () => {
        const { kernel, run } = harness();
        // Each memory is ranked beside the statement record that approves it and repeats its text.
        const ranked: { object: string }[] = [];
        for (const index of [1, 2, 3]) {
            kernel.seedDecision({
                object_id: id(index),
                decision_kind: "NAMING",
                summary: `User stated: fact ${index}.`,
            });
            kernel.seedDecision({
                object_id: id(index + 10),
                decision_kind: "adr_accepted",
                summary: `User stated: fact ${index}.`,
                domain_id: "user-statements",
            });
            ranked.push({ object: id(index + 10) }, { object: id(index) });
        }
        kernel.routeReply = () => fused(ranked);
        const execution = await run({ query: "fact", limit: 2 });
        if (execution.status !== "complete") throw new Error(execution.text);
        expect(execution.prePack.map((result) => result.objectId)).toEqual([id(1), id(2)]);
        expect(execution.text).not.toContain("changed or became unreadable");
        expect(execution.text).not.toContain(id(11));
    });

    it("gives a ranked decision that left the store before the read no result place", async () => {
        const { kernel, transport, run } = harness();
        // A correction retired the first memory and its statement record after the ranking, so the read returns neither row.
        kernel.seedDecision({
            object_id: id(2),
            decision_kind: "NAMING",
            summary: "User stated: fact 2.",
        });
        kernel.routeReply = () => fused([{ object: id(11) }, { object: id(1) }, { object: id(2) }]);
        const tip = kernel.tip;
        const execution = await run({ query: "fact", limit: 2 });
        if (execution.status !== "complete") throw new Error(execution.text);
        expect(execution.prePack.map((result) => result.objectId)).toEqual([id(2)]);
        expect(execution.text).toContain(
            "Memory: 2 ranked memories changed or became unreadable after ranking and were not rendered.",
        );
        const reads = transport.calls.filter((call) => call.method === "kernel.read");
        expect(reads.map((call) => (call.body as { as_of?: number | null }).as_of ?? null)).toEqual(
            [null, tip],
        );
    });

    it("gives a ranked memory whose row is present a place, whatever became of it", async () => {
        const { kernel, transport, run } = harness();
        kernel.seedDecision({
            object_id: id(1),
            decision_kind: "NAMING",
            summary: "Revised text.",
            source_revision: 2,
        });
        for (const index of [2, 3]) {
            kernel.seedDecision({
                object_id: id(index),
                decision_kind: "NAMING",
                summary: `Fact ${index}.`,
            });
        }
        kernel.routeReply = () =>
            fused([{ object: id(1), revision: 1 }, { object: id(2) }, { object: id(3) }]);
        const execution = await run({ query: "fact", limit: 2 });
        if (execution.status !== "complete") throw new Error(execution.text);
        expect(execution.prePack.map((result) => result.objectId)).toEqual([id(2)]);
        const named = transport.calls
            .filter((call) => call.method === "kernel.read")
            .flatMap((call) => (call.body as { object_ids?: string[] }).object_ids ?? []);
        expect(named).toEqual([id(1), id(2)]);
    });

    it("names an unresolved ranked id with a line end in it on the note's one line", async () => {
        const { kernel, run } = harness();
        const object_id = "mem_x\nFound 1 result";
        for (const named of [object_id, id(2)])
            kernel.seedDecision({ object_id: named, decision_kind: "NAMING", summary: "Fact." });
        kernel.filteredReadRowCap = 0;
        kernel.routeReply = () => fused([{ object: object_id }, { object: id(2) }]);
        const { text } = await run({ query: "fact" });
        expect(text).toStartWith(
            `Memory: unresolved ranked memory ids: ${id(2)}, "mem_x Found 1 result"\n\nNo results found for`,
        );
    });

    it("gives a ranked id the read could not resolve a place and names it", async () => {
        const { kernel, transport, run } = harness();
        for (const index of [1, 2]) {
            kernel.seedDecision({
                object_id: id(index),
                decision_kind: "NAMING",
                summary: `Fact ${index}.`,
            });
        }
        // Every filtered read answers truncated with no row, so a single named id stays unresolved.
        kernel.filteredReadRowCap = 0;
        kernel.routeReply = () => fused([{ object: id(1) }, { object: id(2) }]);
        const execution = await run({ query: "fact", limit: 1 });
        if (execution.status !== "complete") throw new Error(execution.text);
        expect(execution.prePack).toEqual([]);
        expect(execution.text).toContain(`Memory: unresolved ranked memory ids: ${id(1)}`);
        expect(execution.text).not.toContain("changed or became unreadable");
        expect(transport.calls.filter((call) => call.method === "kernel.read")).toHaveLength(1);
    });

    it("ends a ranking of decisions that all left the store within one read per decision", async () => {
        const { kernel, transport, run } = harness();
        const ranked = Array.from({ length: 32 }, (_, index) => ({ object: id(index + 1) }));
        kernel.routeReply = () => fused(ranked);
        const execution = await run({ query: "fact", limit: 1 });
        if (execution.status !== "complete") throw new Error(execution.text);
        expect(execution.prePack).toEqual([]);
        expect(execution.text).toContain(
            "Memory: 32 ranked memories changed or became unreadable after ranking and were not rendered.",
        );
        expect(transport.calls.filter((call) => call.method === "kernel.read")).toHaveLength(32);
    });

    it("reads every refill at the first read's store state when a commit lands between them", async () => {
        class CommittingTransport extends FakeKernelTransport {
            reads = 0;
            async call(args: Parameters<FakeKernelTransport["call"]>[0]): Promise<unknown> {
                const reply = await super.call(args);
                if (args.method === "kernel.read") {
                    this.reads += 1;
                    // Another writer commits after each read answers.
                    this.kernel.seedDecision({
                        object_id: id(90 + this.reads),
                        decision_kind: "NAMING",
                        summary: `Unrelated commit ${this.reads}.`,
                    });
                }
                return reply;
            }
        }
        const transport = new CommittingTransport(new FakeKernel());
        const { kernel, run } = harness(transport);
        const ranked: { object: string }[] = [];
        for (const index of [1, 2, 3]) {
            kernel.seedDecision({
                object_id: id(index),
                decision_kind: "NAMING",
                summary: `User stated: fact ${index}.`,
            });
            kernel.seedDecision({
                object_id: id(index + 10),
                decision_kind: "adr_accepted",
                summary: `User stated: fact ${index}.`,
                domain_id: "user-statements",
            });
            ranked.push({ object: id(index + 10) }, { object: id(index) });
        }
        kernel.routeReply = () => fused(ranked);
        const tip = kernel.tip;
        const execution = await run({ query: "fact", limit: 2 });
        if (execution.status !== "complete") throw new Error(execution.text);
        expect(execution.prePack.map((result) => result.objectId)).toEqual([id(1), id(2)]);
        const reads = transport.calls.filter((call) => call.method === "kernel.read");
        expect(reads.length).toBeGreaterThan(1);
        expect(reads.map((call) => (call.body as { as_of?: number | null }).as_of ?? null)).toEqual(
            [null, ...reads.slice(1).map(() => tip)],
        );
        expect(kernel.tip).toBeGreaterThan(tip);
    });

    it("settles for a limit that is not a whole number", async () => {
        const { kernel, transport } = harness();
        for (const index of [1, 2, 3]) {
            kernel.seedDecision({
                object_id: id(index),
                decision_kind: "NAMING",
                summary: `Fact ${index}.`,
            });
        }
        kernel.routeReply = () => fused([{ object: id(1) }, { object: id(2) }, { object: id(3) }]);
        const search = async (limit: number) => {
            const client = new KernelClient({
                transport,
                enabled: true,
                sessionId: ctx.sessionID,
                projectRoot: "git:route-project",
            });
            const before = transport.calls.filter((call) => call.method === "kernel.read").length;
            const outcome = await searchThroughRoute({ client, query: "fact", limit });
            if (outcome.kind !== "ranked") throw new Error(JSON.stringify(outcome));
            const reads =
                transport.calls.filter((call) => call.method === "kernel.read").length - before;
            return { ids: outcome.results.map((result) => result.objectId), reads };
        };
        expect(await search(0.5)).toEqual({ ids: [], reads: 0 });
        expect(await search(1.5)).toEqual({ ids: [id(1)], reads: 1 });
        expect(await search(0)).toEqual({ ids: [], reads: 0 });
        expect(await search(-1)).toEqual({ ids: [], reads: 0 });
        expect(await search(Number.NaN)).toEqual({ ids: [], reads: 0 });
        expect(await search(Number.POSITIVE_INFINITY)).toEqual({
            ids: [id(1), id(2), id(3)],
            reads: 1,
        });
    });

    it("labels a result the route validated as labeled", async () => {
        const { kernel, run } = harness();
        kernel.seedDecision({
            object_id: id(1),
            decision_kind: "NAMING",
            summary: "Disputed rule.",
            labeled: false,
        });
        kernel.seedDecision({
            object_id: id(2),
            decision_kind: "NAMING",
            summary: "Verified rule.",
            labeled: false,
        });
        kernel.routeReply = () =>
            fused([{ object: id(1) }, { object: id(2) }, { object: id(1), labeled: true }]);
        const execution = await run({ query: "rule" });
        expect(execution.text).toContain(
            `id=${id(1)} category=NAMING source=eidnara_memory match=fused lanes=dense provenance=unknown trust=[labeled]`,
        );
        expect(execution.text).toContain(
            `id=${id(2)} category=NAMING source=eidnara_memory match=fused lanes=dense provenance=unknown\n`,
        );
    });

    it("renders each result's causal class and keeps the route's order whatever the class", async () => {
        const { kernel, run } = harness();
        kernel.seedDecision({
            object_id: id(1),
            decision_kind: "NAMING",
            summary: "Unknown first.",
            labeled: false,
        });
        kernel.seedDecision({
            object_id: id(2),
            decision_kind: "NAMING",
            summary: "Observed second.",
            labeled: false,
        });
        kernel.routeReply = () =>
            fused([{ object: id(1) }, { object: id(2), causality: "direct_observation" }]);
        const execution = await run({ query: "rule" });
        const first = execution.text.indexOf(
            `id=${id(1)} category=NAMING source=eidnara_memory match=fused lanes=dense provenance=unknown\n`,
        );
        const second = execution.text.indexOf(
            `id=${id(2)} category=NAMING source=eidnara_memory match=fused lanes=dense provenance=direct_observation\n`,
        );
        expect(first).toBeGreaterThan(-1);
        expect(second).toBeGreaterThan(first);
    });

    it("treats one decision ranked under two causal classes as changed after ranking", async () => {
        const { kernel, run } = harness();
        kernel.seedDecision({ object_id: id(1), decision_kind: "NAMING", summary: "Split rule." });
        kernel.routeReply = () =>
            fused([{ object: id(1) }, { object: id(1), causality: "direct_observation" }]);
        const execution = await run({ query: "rule" });
        expect(execution.text).not.toContain("Split rule.");
        expect(execution.text).toContain("changed or became unreadable after ranking");
    });

    it("stops at the caller's abort and renders nothing withdrawn after ranking", async () => {
        const { kernel, transport, run } = harness();
        kernel.seedDecision({
            object_id: id(1),
            decision_kind: "NAMING",
            summary: "Withdrawn text.",
        });
        kernel.routeReply = () => {
            const object = kernel.objects.get(id(1));
            if (object) object.invalidated_commit_seq = kernel.tip;
            return fused([{ object: id(1) }]);
        };
        const withdrawn = await run({ query: "anything" });
        expect(withdrawn.text).not.toContain("Withdrawn text.");
        expect(withdrawn.text).toContain("1 ranked memory changed or became unreadable");

        transport.calls.length = 0;
        const controller = new AbortController();
        kernel.routeReply = () => {
            controller.abort();
            return fused([{ object: id(1) }]);
        };
        const aborted = await run({ query: "anything" }, controller.signal);
        expect(aborted.status).toBe("invalid");
        expect(methods(transport)).toEqual(["retrieval.query"]);

        transport.calls.length = 0;
        const early = await run({ query: "anything" }, controller.signal);
        expect(early.status).toBe("invalid");
        expect(transport.calls).toHaveLength(0);
    });

    it("gives hydration only what remains of the search deadline", async () => {
        const { kernel, transport, run } = harness();
        kernel.seedDecision({ object_id: id(1), decision_kind: "NAMING", summary: "Timed text." });
        kernel.routeReply = () => {
            const until = performance.now() + 40;
            while (performance.now() < until) {
                // The ranking spends 40 ms of the search's budget.
            }
            return fused([{ object: id(1) }]);
        };
        await run({ query: "anything" });
        expect(methods(transport)).toEqual(["retrieval.query", "kernel.read"]);
        expect(transport.calls[1]?.timeoutMs ?? Infinity).toBeLessThanOrEqual(
            ROUTE_SEARCH_DEADLINE_MS - 35,
        );
    });

    it("reports a degraded or truncated ranking and renders a ranked anti-memory warning", async () => {
        const { kernel, run } = harness();
        kernel.seedDecision({
            object_id: id(1),
            decision_kind: "REJECTED_APPROACH",
            summary: renderAntiMemoryContent({
                trigger: "cache backend",
                rejectedStrategy: "Use Redis",
                rejectionReason: "The project must work offline",
                saferAlternative: "Use the embedded store",
            }),
        });
        kernel.routeReply = () =>
            fused([{ object: id(1) }], {
                degraded: true,
                truncated: true,
                lanes: {
                    exact: { status: "complete" },
                    lexical: { status: "complete" },
                    dense: { status: "unavailable", reason: "lane_busy" },
                },
            });
        const execution = await run({ query: "cache" });
        expect(execution.text).toContain(
            "Memory: the fused ranking is degraded: dense unavailable (lane_busy).",
        );
        expect(execution.text).toContain(
            "Memory: the fused ranking was truncated at the route's result bound.",
        );
        expect(execution.text).toContain("[anti-memory warning]");
        expect(execution.text).toContain("Previously rejected: Use Redis.");
    });

    it("names every bound a degraded lane stopped at", async () => {
        const { kernel, run } = harness();
        kernel.seedDecision({
            object_id: id(1),
            decision_kind: "DECISION",
            summary: "offline store",
        });
        kernel.routeReply = () =>
            fused([{ object: id(1) }], {
                degraded: true,
                lanes: {
                    exact: { status: "complete" },
                    lexical: {
                        status: "incomplete",
                        reason: "common_terms",
                        also: ["rank_budget"],
                    },
                    dense: { status: "complete" },
                },
            });
        const execution = await run({ query: "offline" });
        expect(execution.text).toContain(
            "Memory: the fused ranking is degraded: lexical incomplete (common_terms, rank_budget).",
        );
    });

    it("runs a search once more when the daemon connection changed under its contest read, and refuses one whose connection changes under both passes, on the route and on the fallback", async () => {
        const observation = "Assistant reported: The client limit is 500 now.";
        for (const [fallback, replacements] of [
            [false, 1],
            [true, 1],
            [false, 2],
            [true, 2],
        ] as const) {
            class MovingTransport extends FakeKernelTransport {
                identity = 0;
                passReads = 0;
                connectionIdentity(): string {
                    return String(this.identity);
                }
                async call(args: Parameters<FakeKernelTransport["call"]>[0]): Promise<unknown> {
                    if (args.method === "retrieval.query") this.passReads = 0;
                    const reply = await super.call(args);
                    // The daemon is replaced after the contest read, the second read of a pass, in each of the first `replacements` passes.
                    if (
                        args.method === "kernel.read" &&
                        ++this.passReads === 2 &&
                        this.identity < replacements
                    )
                        this.identity += 1;
                    return reply;
                }
            }
            const transport = new MovingTransport(new FakeKernel());
            const { kernel, run } = harness(transport);
            kernel.seedDecision({
                object_id: id(2),
                decision_kind: "CONFIG_VALUES",
                summary: observation,
                source_id: "memory_capture",
            });
            kernel.seedDecision({
                object_id: id(1),
                decision_kind: "CONFIG_VALUES",
                summary: "User stated: The gateway admits at most 300 clients.",
                rationale: JSON.stringify({
                    source: "memory_capture",
                    contested_by: { memory: id(2), stated_seq: 1 },
                }),
                source_id: "memory_capture",
                labeled: false,
            });
            kernel.routeReply = () =>
                fallback ? { kind: "terminal", terminal: "disabled" } : fused([{ object: id(1) }]);
            const execution = await run({ query: fallback ? id(1) : "gateway clients" });
            const rankings = methods(transport).filter((method) => method === "retrieval.query");
            expect(rankings).toHaveLength(2);
            if (replacements === 1) {
                // The second pass ranks and reads on the connection that replaced the first.
                expect(execution.status).toBe("complete");
                expect(execution.text).toContain("500 now");
                continue;
            }
            expect(execution.status).toBe("invalid");
            expect(execution.text).toContain("the known snapshot is ahead of the store");
            expect(execution.text).not.toContain("500 now");
        }
    });

    it("reads a contesting observation at the snapshot the fallback's scan read", async () => {
        const observation = "Assistant reported: The limit is 500 now.";
        class CommittingTransport extends FakeKernelTransport {
            snapshot: number | null = null;
            async call(args: Parameters<FakeKernelTransport["call"]>[0]): Promise<unknown> {
                const reply = (await super.call(args)) as {
                    state?: { kind?: string };
                    known_as_of?: number;
                };
                // A commit lands after the scan's page is read.
                if (
                    args.method === "kernel.read" &&
                    this.snapshot === null &&
                    reply.state?.kind === "available"
                ) {
                    this.snapshot = reply.known_as_of ?? null;
                    this.kernel.seedDecision({
                        object_id: id(3),
                        decision_kind: "CONFIG_VALUES",
                        summary: "The deploy window opens at noon.",
                    });
                }
                return reply;
            }
        }
        const transport = new CommittingTransport(new FakeKernel());
        const { kernel, run } = harness(transport);
        kernel.seedDecision({
            object_id: id(2),
            decision_kind: "CONFIG_VALUES",
            summary: observation,
            source_id: "memory_capture",
        });
        kernel.seedDecision({
            object_id: id(1),
            decision_kind: "CONFIG_VALUES",
            summary: "User stated: The gateway admits at most 300 clients.",
            rationale: JSON.stringify({
                source: "memory_capture",
                contested_by: { memory: id(2), stated_seq: 1 },
            }),
            source_id: "memory_capture",
            labeled: false,
        });
        kernel.routeReply = () => ({ kind: "terminal", terminal: "disabled" });
        const execution = await run({ query: "gateway clients" });
        if (execution.status !== "complete") throw new Error(execution.text);
        expect(execution.text).toContain(`Contested by ${id(2)}: ${JSON.stringify(observation)}`);
        // The scan keeps the rows that match the query, so the observation is read by id.
        const contestRead = transport.calls.filter((call) => call.method === "kernel.read").at(-1)
            ?.body as { as_of: number | null; object_ids?: string[] };
        expect(transport.snapshot).not.toBeNull();
        expect(kernel.tip).toBeGreaterThan(transport.snapshot as number);
        expect(contestRead).toMatchObject({ as_of: transport.snapshot, object_ids: [id(2)] });
    });

    it("quotes active labeled reports but not stale or disputed ones, on the route and fallback", async () => {
        const observation = "Assistant reported: The client limit is 500 now.";
        const statement = "User stated: The gateway admits at most 300 clients.";
        const excerpt = `Contested by ${id(2)}: ${JSON.stringify(observation)}`;
        for (const fallback of [false, true]) {
            for (const disposition of ["active", "stale", "disputed"] as const) {
                const { kernel, run } = harness();
                kernel.seedDecision({
                    object_id: id(2),
                    decision_kind: "CONFIG_VALUES",
                    summary: observation,
                    source_id: "memory_capture",
                    disposition,
                });
                kernel.seedDecision({
                    object_id: id(1),
                    decision_kind: "CONFIG_VALUES",
                    summary: statement,
                    rationale: JSON.stringify({
                        source: "memory_capture",
                        contested_by: { memory: id(2), stated_seq: 1 },
                    }),
                    source_id: "memory_capture",
                    labeled: false,
                });
                kernel.routeReply = () =>
                    fallback
                        ? { kind: "terminal", terminal: "disabled" }
                        : fused([{ object: id(1) }]);
                const execution = await run({ query: "gateway clients" });
                if (execution.status !== "complete") throw new Error(execution.text);
                expect(execution.text).toContain(statement);
                expect(execution.text.includes(excerpt)).toBe(disposition === "active");
            }
        }
    });

    it("shows a finding's evidence on its own line and another category's rationale in the text, on the route and on the fallback", async () => {
        for (const fallback of [false, true]) {
            const { kernel, run } = harness();
            const seed = (n: number, decision_kind: string, rationale: string) =>
                kernel.seedDecision({
                    object_id: id(n),
                    decision_kind,
                    summary: `The nightly import stops at queue ${n}.`,
                    rationale,
                });
            seed(4, "FINDING", "cargo test -p importer fails");
            seed(3, "FINDING", "src/queue.rs:41 returns AttemptsExhausted");
            seed(2, "CONSTRAINTS", "agreed in review");
            seed(1, "PASTED_TEXT", "");
            kernel.routeReply = () =>
                fallback
                    ? { kind: "terminal", terminal: "disabled" }
                    : fused([1, 2, 3, 4].map((n) => ({ object: id(n) })));
            const { text } = await run({ query: "nightly import" });
            const shown = text
                .split("\n\n")
                .filter((block) => block.includes("[memory]"))
                .map((block) => {
                    const [header, ...body] = block.split("\n");
                    return [
                        header
                            ?.match(/ id=(\S+) category=(\S+)/)
                            ?.slice(1)
                            .join(" "),
                        ...body,
                    ];
                });
            // The fallback puts the newest of equal rank first, which is the last one seeded.
            expect(shown).toEqual([
                [`${id(1)} PASTED_TEXT`, "  The nightly import stops at queue 1."],
                [
                    `${id(2)} CONSTRAINTS`,
                    "  The nightly import stops at queue 2.",
                    "  agreed in review",
                ],
                [
                    `${id(3)} FINDING`,
                    "  The nightly import stops at queue 3.",
                    "Evidence: src/queue.rs:41 returns AttemptsExhausted",
                ],
                [
                    `${id(4)} FINDING`,
                    "  The nightly import stops at queue 4.",
                    "Evidence: cargo test -p importer fails",
                ],
            ]);
            // The plugins' own scan ranks the evidence as well: a word that it alone holds finds its finding and no other row.
            if (fallback) {
                const found = await run({ query: "AttemptsExhausted" });
                expect(found.text.match(/ id=\S+/g)).toEqual([` id=${id(3)}`]);
            }
        }
    });

    it("reads no record of capture in the evidence of a finding that came of a captured memory", async () => {
        const evidence = JSON.stringify({
            source: "memory_capture",
            session: "ses_shown",
            quote: "Ship it.",
            note: "walrus",
            lifetime: "current_work",
            changed_by: { effect: "moot", session: "s2", message: "n6" },
            contested_by: { memory: id(2), stated_seq: 1, session: "s2" },
        });
        for (const fallback of [false, true]) {
            const { kernel, run } = harness();
            kernel.seedDecision({
                object_id: id(1),
                decision_kind: "FINDING",
                summary: "User stated: The nightly import stops.",
                rationale: evidence,
                source_id: "memory_capture",
                labeled: true,
            });
            kernel.seedDecision({ object_id: id(2), decision_kind: "NAMING", summary: "Other." });
            kernel.routeReply = () =>
                fallback
                    ? { kind: "terminal", terminal: "disabled" }
                    : fused([{ object: id(1), labeled: true }]);
            // The label of a captured memory stays out of the ranking.
            if (fallback) expect((await run({ query: "user" })).text).toContain("No results found");
            // Of a record, the session id would match exactly, and a word outside its lead and quote not at all.
            for (const query of ["walrus", "ses_shown"]) {
                const execution = await run({ query });
                if (execution.status !== "complete") throw new Error(execution.text);
                const [header, ...body] = execution.text.split("\n\n").at(-1)?.split("\n") ?? [];
                expect(header).toContain(" category=FINDING ");
                expect(header).toContain(` match=${fallback ? "lexical" : "fused"}`);
                expect(header).not.toContain("lifetime=");
                expect(header).not.toContain(" source=");
                expect(body).toEqual([
                    "  User stated: The nightly import stops.",
                    `Evidence: ${evidence}`,
                ]);
                // The list of memories takes its marks from these members of the same result.
                for (const mark of ["work", "changedBy", "contestedBy"]) {
                    expect(execution.prePack[0]).not.toHaveProperty(mark);
                }
            }
        }
    });

    it("shows a finding with an empty rationale as its text with no evidence line, on the route and on the fallback", async () => {
        for (const fallback of [false, true]) {
            const { kernel, run } = harness();
            kernel.seedDecision({
                object_id: id(1),
                decision_kind: "FINDING",
                summary: "The nightly import stops.",
            });
            kernel.routeReply = () =>
                fallback ? { kind: "terminal", terminal: "disabled" } : fused([{ object: id(1) }]);
            const { text } = await run({ query: "nightly import" });
            const block = text.split("\n\n").find((part) => part.includes(` id=${id(1)} `));
            expect(block?.split("\n").slice(1)).toEqual(["  The nightly import stops."]);
        }
    });

    it("names what changed a statement a session review replaced or made moot, after its whole text, on the route and on the fallback", async () => {
        // A statement longer than the field cap keeps its change line.
        const replaced = `User stated: Cut release branches on Thursdays. ${"Keep notes. ".repeat(120)}`;
        const moot = "User stated: Keep the legacy importer running.";
        const forged = "User stated: Cut release branches on Fridays.";
        const unsigned = "User stated: Cut release branches on Mondays.";
        for (const fallback of [false, true]) {
            const { kernel, run } = harness();
            const changed = (object: number, summary: string, change: object) =>
                kernel.seedDecision({
                    object_id: id(object),
                    decision_kind: "PROJECT_RULES",
                    summary,
                    rationale: JSON.stringify({ source: "memory_capture", changed_by: change }),
                    source_id: "memory_capture",
                    labeled: true,
                });
            changed(1, replaced, {
                effect: "replaced",
                memory: id(5),
                session: "s2",
                message: "n4",
            });
            changed(2, moot, { effect: "moot", session: "s2", message: "n6" });
            // Only the closed effects, with the session and the message, make a record.
            changed(3, forged, { effect: "renamed", memory: id(5), session: "s2", message: "n4" });
            changed(4, unsigned, { effect: "replaced", memory: id(5) });
            const objects = [1, 2, 3, 4];
            kernel.routeReply = () =>
                fallback
                    ? { kind: "terminal", terminal: "disabled" }
                    : fused(objects.map((object) => ({ object: id(object), labeled: true })));
            const execution = await run({ query: "release branches importer" });
            if (execution.status !== "complete") throw new Error(execution.text);
            const lines = execution.text.split("\n");
            expect(execution.text).not.toContain(" source=");
            const changeOf = (object: number) => {
                const rest = lines.slice(
                    lines.findIndex((line) => line.includes(` id=${id(object)} `)) + 1,
                );
                const next = rest.findIndex((line) => line.includes(" id=mem_"));
                return rest
                    .slice(0, next === -1 ? undefined : next)
                    .filter((line) => line.startsWith("Changed "));
            };
            expect(changeOf(1)).toEqual([`Changed (replaced) by ${id(5)}`]);
            // The cut statement names the read of itself, and not of the memory that replaced it.
            expect(execution.text).toContain(
                `… [truncated] (eidnara_memory get ${id(1)} reads more of it)\nChanged (replaced) by ${id(5)}\n`,
            );
            expect(changeOf(2)).toEqual(["Changed (moot)"]);
            expect(changeOf(3)).toEqual([]);
            expect(changeOf(4)).toEqual([]);
            const shown = Object.fromEntries(
                execution.prePack.map((result) => [
                    result.objectId,
                    result.source === "memory" ? (result.changedBy ?? null) : null,
                ]),
            );
            expect(shown).toEqual({
                [id(1)]: { effect: "replaced", memory: id(5) },
                [id(2)]: { effect: "moot" },
                [id(3)]: null,
                [id(4)]: null,
            });
        }
    });

    it("shows no contest line for a stored contest that names a pasted block, on the route and on the fallback, and serves the block as a result of its own", async () => {
        // The daemon records no contest that names a pasted block; a row that carries one, as another writer could have stored it, is rendered as a statement nothing contests.
        const pasted =
            "From a user message: The gateway printed this:\n```\nclients admitted: 500\n```";
        const routes = [
            () => fused([{ object: id(1) }, { object: id(2) }]),
            () => ({ kind: "terminal", terminal: "disabled" }) as const,
        ];
        const contest = { memory: id(2), stated_seq: 1 };
        const oneLine = JSON.stringify({ source: "memory_capture", contested_by: contest });
        // The same record over several lines, with a line end in a string: each of its lines is shown two spaces in.
        const several = `{\r\n"source":"memory_capture",\r\n"quote":"300\u2028clients",\r\n"contested_by":${JSON.stringify(contest)}}`;
        const cases = routes.flatMap((routeReply) => [
            { routeReply, rationale: oneLine, shown: [oneLine] },
            {
                routeReply,
                rationale: several,
                shown: [
                    "{",
                    '"source":"memory_capture",',
                    '"quote":"300',
                    'clients",',
                    `"contested_by":{"memory":"${id(2)}","stated_seq":1}}`,
                ],
            },
        ]);
        for (const { routeReply, rationale, shown } of cases) {
            const { kernel, run } = harness();
            kernel.seedDecision({
                object_id: id(2),
                decision_kind: "PASTED_TEXT",
                summary: pasted,
                source_id: "memory_capture",
            });
            kernel.seedDecision({
                object_id: id(1),
                decision_kind: "CONFIG_VALUES",
                summary: "User stated: The gateway admits at most 300 clients.",
                rationale,
                source_id: "memory_capture",
                labeled: false,
            });
            kernel.routeReply = routeReply;
            const execution = await run({ query: "gateway clients" });
            if (execution.status !== "complete") throw new Error(execution.text);
            // The record is read as a contest, and the block that it names is what keeps the line away.
            expect(execution.prePack).toContainEqual(
                expect.objectContaining({ objectId: id(1), contestingMemoryId: id(2) }),
            );
            expect(execution.text).not.toContain("Contested by");
            const blocks = execution.text.split("\n\n").map((block) => block.split("\n"));
            const linesOf = (n: number) =>
                blocks.find(([header]) => header?.includes(` id=${id(n)} `))?.slice(1);
            expect(linesOf(1)).toEqual(
                ["User stated: The gateway admits at most 300 clients.", ...shown].map(
                    (line) => `  ${line}`,
                ),
            );
            expect(linesOf(2)).toEqual(pasted.split("\n").map((line) => `  ${line}`));
        }
    });

    it("serves a current-work statement with its class and state on the route and on the fallback", async () => {
        const plan = "User stated: Next, move the retry budget into the client config.";
        const older = "User stated: Next, move the retry budget into the server config.";
        const oldest = "User stated: Keep the retry budget in the importer for now.";
        const cut = "User stated: move the retry budget";
        const request = "User stated: Print the retry budget of this current_work run.";
        const unsigned = "User stated: Then document the retry budget.";
        const approved = "User stated: Later, chart the retry budget.";
        const note = "The retry budget is five attempts.";
        // An id a writer chose renders inside the bounded, quoted form.
        const forged = "mem_x)\nEnded by nobody (";
        const shown: Record<string, unknown>[] = [];
        for (const fallback of [false, true]) {
            const { kernel, run } = harness();
            const capture = (object: number, summary: string, rationale: object, live: boolean) =>
                kernel.seedDecision({
                    object_id: id(object),
                    decision_kind: "CONSTRAINTS",
                    summary,
                    rationale: JSON.stringify({ source: "memory_capture", ...rationale }),
                    source_id: "memory_capture",
                    labeled: !live,
                });
            const end = (memory: string) => ({ memory, session: "s2" });
            capture(1, plan, { lifetime: "current_work" }, true);
            capture(2, older, { lifetime: "current_work", ended_by: end(id(1)) }, false);
            capture(3, cut, { lifetime: "current_work" }, false);
            capture(5, oldest, { lifetime: "current_work", ended_by: end(forged) }, false);
            // An end record is whole with its session, and it marks a labeled fact.
            capture(7, unsigned, { lifetime: "current_work", ended_by: { memory: id(1) } }, false);
            capture(8, approved, { lifetime: "current_work", ended_by: end(id(1)) }, true);
            // Each member of the record is a string.
            capture(
                9,
                "User stated: Then graph the retry budget.",
                { lifetime: "current_work", ended_by: { memory: id(1), session: 2 } },
                false,
            );
            capture(
                10,
                "User stated: Then log the retry budget.",
                { lifetime: "current_work", ended_by: { memory: 1, session: "s2" } },
                false,
            );
            // The class is read from the `lifetime` member alone.
            capture(
                6,
                request,
                {
                    lifetime: "request",
                    quote: "Print the retry budget of this current_work run.",
                    ended_by: end(id(1)),
                },
                false,
            );
            kernel.seedDecision({
                object_id: id(4),
                decision_kind: "CONFIG_VALUES",
                summary: note,
                rationale: JSON.stringify({ lifetime: "current_work" }),
            });
            const objects = [1, 2, 3, 4, 5, 6, 7, 8, 9, 10];
            kernel.routeReply = () =>
                fallback
                    ? { kind: "terminal", terminal: "disabled" }
                    : fused(
                          objects.map((object) => ({
                              object: id(object),
                              labeled: object !== 1 && object !== 8,
                          })),
                      );
            const execution = await run({ query: "retry budget" });
            if (execution.status !== "complete") throw new Error(execution.text);
            expect(execution.prePack.map((result) => result.objectId).sort()).toEqual(
                objects.map(id),
            );
            const route = fallback ? "lexical" : "fused";
            const header = (object: number) =>
                execution.text.split("\n").find((line) => line.includes(` id=${id(object)} `));
            const tag = fallback ? ` trust=[labeled] ${LABELED_ROW_NOTE}` : " trust=[labeled]";
            for (const object of objects) expect(header(object)).toContain(` match=${route}`);
            // The fourth is a note of the memory tool's, and every other one is a captured memory.
            for (const object of objects)
                expect(header(object)?.includes(" source=eidnara_memory ")).toBe(object === 4);
            expect(header(1)).toMatch(/ lifetime=current_work state=live$/);
            expect(header(1)).not.toContain("labeled");
            expect(header(2)).toEndWith(`${tag} lifetime=current_work state=ended`);
            expect(header(3)).toEndWith(`${tag} lifetime=current_work`);
            expect(header(4)).toEndWith(tag);
            expect(header(5)).toEndWith(`${tag} lifetime=current_work state=ended`);
            expect(header(6)).toEndWith(tag);
            expect(header(7)).toEndWith(`${tag} lifetime=current_work`);
            expect(header(8)).toMatch(/ lifetime=current_work state=live$/);
            expect(header(8)).not.toContain("labeled");
            expect(header(9)).toEndWith(`${tag} lifetime=current_work`);
            expect(header(10)).toEndWith(`${tag} lifetime=current_work`);
            // The ending lines between a result's header and the next header.
            const lines = execution.text.split("\n");
            const endingOf = (object: number) => {
                const rest = lines.slice(
                    lines.findIndex((line) => line.includes(` id=${id(object)} `)) + 1,
                );
                const next = rest.findIndex((line) => line.includes(" id=mem_"));
                return rest
                    .slice(0, next === -1 ? undefined : next)
                    .filter((line) => line.startsWith("Ended by "));
            };
            expect(endingOf(2)).toEqual([`Ended by ${id(1)}`]);
            // The forged id's line break is folded, so it stays on its own line.
            expect(endingOf(5)).toEqual(['Ended by "mem_x) Ended by nobody ("']);
            for (const object of [1, 3, 4, 6, 7, 8, 9, 10]) expect(endingOf(object)).toEqual([]);
            shown.push(
                Object.fromEntries(
                    execution.prePack.map((result) => [
                        result.objectId,
                        result.source === "memory" ? (result.work ?? null) : null,
                    ]),
                ),
            );
        }
        expect(shown[0]).toEqual({
            [id(1)]: { state: "live" },
            [id(2)]: { state: "ended", endedBy: id(1) },
            [id(3)]: {},
            [id(4)]: null,
            [id(5)]: { state: "ended", endedBy: forged },
            [id(6)]: null,
            [id(7)]: {},
            [id(8)]: { state: "live" },
            [id(9)]: {},
            [id(10)]: {},
        });
        expect(shown[1]).toEqual(shown[0]);
    });

    it("serves a failed command's record with its category, label, and text on the route and on the fallback", async () => {
        const bytes = (text: string) => new TextEncoder().encode(text).length;
        const outcome =
            "Tool failure recorded from the result of bash at 2026-03-02T10:15:00.000Z: the harness marked the result as an error and its last line states exit code 101.";
        const resolved = " Resolved: a later run of this command reported no failure.";
        const closing = "test result: FAILED. 1 passed; 1 failed";
        const summary = [
            `${outcome}${resolved}`,
            "Command: cargo test [arguments left out]",
            "Path named: src/render.rs:9:5",
            "Output lines:",
            "> thread 'renders' panicked at src/render.rs:9:5:",
            ...[0, 1, 2].map((index) => `> error: e${index} ${"x".repeat(144)}`),
            `> ${closing}`,
            "> Command exited with code 101",
        ].join("\n");
        const rationale = JSON.stringify({
            at: "2026-03-02T10:15:00.000Z",
            at_ms: 1772446500000,
            call: "call-1",
            command: "cargo test [arguments left out]",
            digest: "0f3a5c7e9b1d2f4a6c8e0b2d4f6a8c0e",
            exit_code: 101,
            output_text: "kept",
            path: "src/render.rs:9:5",
            resolved_at: "2026-03-02T10:20:00.000Z",
            resolved_at_ms: 1772446800000,
            resolved_call: "call-2",
            resolved_session: "s2",
            session: "s1",
            source: "tool_failure",
            state: "resolved",
            tool: "bash",
        });
        // The daemon keeps a summary within 900 bytes, and the tool renders 1,024 bytes of a fact.
        expect(bytes(summary)).toBeGreaterThan(860);
        expect(bytes(summary)).toBeLessThanOrEqual(900);
        expect(bytes(`${summary}\n${rationale}`)).toBeGreaterThan(1024);
        for (const fallback of [false, true]) {
            const { kernel, run } = harness();
            kernel.seedDecision({
                object_id: id(1),
                decision_kind: "TOOL_FAILURE",
                summary,
                rationale,
                source_id: "tool_failure:0f3a5c7e9b1d2f4a6c8e0b2d4f6a8c0e",
                // A resolved fact takes the place of the failed one, at revision 2 or later.
                source_revision: 2,
                labeled: true,
            });
            kernel.routeReply = () =>
                fallback
                    ? { kind: "terminal", terminal: "disabled" }
                    : fused([{ object: id(1), revision: 2, labeled: true }]);
            const execution = await run({ query: "cargo test failed" });
            if (execution.status !== "complete") throw new Error(execution.text);
            expect(execution.prePack.map((result) => result.objectId)).toEqual([id(1)]);
            const lines = execution.text.split("\n");
            const header = lines.findIndex((line) => line.includes(` id=${id(1)} `));
            expect(lines[header]).toContain(" category=TOOL_FAILURE ");
            expect(lines[header]).not.toContain(" source=");
            expect(lines[header]).toContain(` match=${fallback ? "lexical" : "fused"}`);
            expect(lines[header]).toEndWith(
                ` trust=[labeled]${fallback ? ` ${LABELED_ROW_NOTE}` : ""}`,
            );
            // The first line states the outcome and the resolution, and the last kept line is whole.
            expect(lines[header + 1]).toBe(`  ${outcome}${resolved}`);
            expect(lines[header + 2]).toBe("  Command: cargo test [arguments left out]");
            // The tool renders the first 1,024 bytes of the summary, a line break, and the
            // rationale together. The fixture is ASCII, so a character is a byte.
            expect(lines.slice(header + 1).join("\n")).toBe(
                `  ${`${summary}\n${rationale}`.slice(0, 1024).replaceAll("\n", "\n  ")}`,
            );
        }
    });

    it("refuses a ranking whose daemon connection changes before hydration in both passes", async () => {
        class MovingTransport extends FakeKernelTransport {
            identity = 0;
            connectionIdentity(): string {
                return String(this.identity);
            }
        }
        const transport = new MovingTransport(new FakeKernel());
        const { kernel, run } = harness(transport);
        kernel.seedDecision({
            object_id: id(1),
            decision_kind: "NAMING",
            summary: "Old daemon text.",
        });
        kernel.routeReply = () => {
            transport.identity += 1;
            return fused([{ object: id(1) }]);
        };
        const execution = await run({ query: "anything" });
        expect(execution.status).toBe("invalid");
        expect(execution.text).not.toContain("Old daemon text.");
        expect(methods(transport)).toEqual([
            "retrieval.query",
            "kernel.read",
            "retrieval.query",
            "kernel.read",
        ]);
    });

    it("asks the route again when the daemon connection changed after the route reported itself disabled", async () => {
        class MovingTransport extends FakeKernelTransport {
            identity = "first";
            connectionIdentity(): string {
                return this.identity;
            }
        }
        const transport = new MovingTransport(new FakeKernel());
        const { kernel, run } = harness(transport);
        kernel.seedDecision({
            object_id: id(1),
            decision_kind: "NAMING",
            summary: "Live daemon text.",
        });
        const askedUnder: string[] = [];
        kernel.routeReply = () => {
            askedUnder.push(transport.identity);
            if (transport.identity === "first") {
                // The first connection reports the route disabled and is replaced before the scan reads.
                transport.identity = "second";
                return { kind: "terminal", terminal: "disabled" };
            }
            return fused([{ object: id(1) }]);
        };
        const execution = await run({ query: "anything" });
        expect(execution.status).toBe("complete");
        expect(execution.text).toContain("Live daemon text.");
        expect(askedUnder).toEqual(["first", "second"]);
        // The first pass sends no scan read: the second route query follows the first.
        expect(methods(transport).slice(0, 2)).toEqual(["retrieval.query", "retrieval.query"]);
    });

    it("hydrates a second ranking on the connection that replaced the first ranking's", async () => {
        class MovingTransport extends FakeKernelTransport {
            identity = "first";
            connectionIdentity(): string {
                return this.identity;
            }
        }
        const transport = new MovingTransport(new FakeKernel());
        const { kernel, run } = harness(transport);
        kernel.seedDecision({
            object_id: id(1),
            decision_kind: "NAMING",
            summary: "Live daemon text.",
        });
        const rankedUnder: string[] = [];
        const budgets: number[] = [];
        kernel.routeReply = (body) => {
            rankedUnder.push(transport.identity);
            budgets.push(body.remaining_ms as number);
            transport.identity = "second";
            const until = performance.now() + 40;
            while (performance.now() < until) {
                // Each ranking spends 40 ms of the search's budget.
            }
            return fused([{ object: id(1) }]);
        };
        const execution = await run({ query: "anything" });
        expect(execution.status).toBe("complete");
        expect(execution.text).toContain("Live daemon text.");
        expect(rankedUnder).toEqual(["first", "second"]);
        // The second ranking has what the first left of the one route budget.
        expect(budgets[1] ?? Infinity).toBeLessThanOrEqual(ROUTE_SEARCH_DEADLINE_MS - 35);
    });

    describe("a query that names an earlier version", () => {
        /** `id(n)` corrected by `id(n + 10)`, for each of `firsts`. */
        function revised(...firsts: number[]) {
            const opened = harness();
            const { kernel } = opened;
            const rule = { decision_kind: "NAMING", labeled: false };
            for (const n of firsts) {
                kernel.seedDecision({ ...rule, object_id: id(n), summary: `Old name ${n}.` });
                const summary = `New name ${n}.`;
                kernel.seedCorrection(id(n), { ...rule, object_id: id(n + 10), summary });
            }
            const lookups = () =>
                opened.transport.calls
                    .filter(({ method }) => method === "kernel.chain")
                    .map(({ body }) => (body as { ids: string[] }).ids);
            return { ...opened, lookups };
        }
        /** A ranking that holds each live version that the query names by its id, also one that no read serves. */
        const ranksLive = (kernel: FakeKernel) => (body: Record<string, unknown>) =>
            fused(
                String(body.query)
                    .split(" ")
                    .map((selector) => selector.replace("id:", "").replaceAll('"', ""))
                    .filter((object) => kernel.objects.get(object)?.invalidated_commit_seq === null)
                    .map((object) => ({
                        object,
                        revision: kernel.objects.get(object)?.source_revision,
                        lanes: ["exact"],
                    })),
            );
        const sentence = (n: number) =>
            `${id(n)} is an earlier version of ${id(n + 10)}; this answer is for the newest.`;

        it("makes one lookup behind the ranked route and behind the filtered read", async () => {
            for (const ranked of [true, false]) {
                const { kernel, run, lookups } = revised(1);
                if (ranked) kernel.routeReply = ranksLive(kernel);
                const found = await run({ query: id(1) });
                if (found.status !== "complete") throw new Error(found.text);
                expect(found.text).toStartWith(sentence(1));
                expect(found.text).toContain(`Found 1 result for "${id(1)}":`);
                expect(found.delivered).toMatchObject([
                    {
                        objectId: id(11),
                        content: "New name 1.",
                        matchType: ranked ? "fused" : "exact",
                    },
                ]);
                expect(lookups()).toEqual([[id(1)]]);

                await run({ query: id(11) });
                expect(lookups()).toHaveLength(1);
            }
        });

        it("asks both roads for a newest version by its id, whatever form that has", async () => {
            const newest = "reviewed decision, 7";
            for (const ranked of [true, false]) {
                const { kernel, run } = revised();
                const rule = { decision_kind: "NAMING", labeled: false };
                kernel.seedDecision({ ...rule, object_id: id(1), summary: "Old name." });
                kernel.seedCorrection(id(1), { ...rule, object_id: newest, summary: "New name." });
                if (ranked)
                    kernel.routeReply = ({ query }) =>
                        fused(
                            query === `id:${JSON.stringify(newest)}`
                                ? [{ object: newest, revision: 2, lanes: ["exact"] }]
                                : [],
                        );
                const found = await run({ query: id(1) });
                if (found.status !== "complete") throw new Error(found.text);
                expect(found.delivered.map(({ objectId }) => objectId)).toEqual([newest]);
                // The sentence writes the id as the mark command takes it.
                expect(found.text).toContain(`version of --id=${encodeURIComponent(newest)};`);
            }
        });

        it("keeps the places of the ids, and shows a newest version that is named twice once", async () => {
            const { kernel, run, lookups } = revised(1);
            kernel.seedDecision({
                object_id: id(5),
                decision_kind: "NAMING",
                summary: "Kept name.",
            });
            const third = { object_id: id(21), decision_kind: "NAMING", summary: "Third name." };
            kernel.seedCorrection(id(11), third);
            const found = await run({ query: [id(1), id(5), id(11), id(21)].join(" ") });
            if (found.status !== "complete") throw new Error(found.text);
            expect(found.delivered.map(({ objectId }) => objectId)).toEqual([id(21), id(5)]);
            for (const earlier of [id(1), id(11)])
                expect(found.text).toContain(`${earlier} is an earlier version of ${id(21)};`);
            expect(lookups()).toEqual([[id(1), id(11)]]);
        });

        it("gives a place of the limit to a newest version that is served alone, and names what it shows", async () => {
            const expired = renderAntiMemoryContent({
                trigger: "a rename",
                rejectedStrategy: "Keep both names",
                rejectionReason: "it confuses",
                expiresAt: 1_000,
            });
            for (const ranked of [true, false]) {
                const { kernel, run } = revised(1, 2, 3);
                const { decision } = kernel.objects.get(id(11)) ?? {};
                if (decision) {
                    decision.decision_kind = "REJECTED_APPROACH";
                    decision.payload.summary = expired;
                }
                if (ranked) kernel.routeReply = ranksLive(kernel);
                const found = await run({ query: [1, 2, 3].map(id).join(" "), limit: 1 });
                if (found.status !== "complete") throw new Error(found.text);
                expect(found.delivered.map(({ objectId }) => objectId)).toEqual([id(12)]);
                expect(found.text).toStartWith(sentence(2));
                for (const other of [id(11), id(13)]) expect(found.text).not.toContain(other);
            }
        });

        it("fills the places of the limit in the order asked, however the route ranks", async () => {
            const { kernel, run } = revised(1, 2, 3);
            const inOrder = ranksLive(kernel);
            kernel.routeReply = ({ query }) =>
                inOrder({ query: String(query).split(" ").reverse().join(" ") });
            const firstOf = async (...asked: number[]) => {
                const found = await run({ query: asked.map(id).join(" "), limit: 1 });
                if (found.status !== "complete") throw new Error(found.text);
                const [first] = found.delivered.map(({ objectId }) => objectId);
                return { first, saysOf1: found.text.includes(sentence(1)) };
            };
            expect(await firstOf(1, 12, 3)).toEqual({ first: id(11), saysOf1: true });
            expect(await firstOf(12, 1)).toEqual({ first: id(12), saysOf1: false });
            // When id(1) follows its newest version id(11), id(11) fills the single slot and the text still names id(1).
            expect(await firstOf(11, 1)).toEqual({ first: id(11), saysOf1: true });
        });

        it("answers as before where the limit leaves no place for a newest version", async () => {
            const { kernel, run } = revised(3);
            for (const n of [1, 2]) {
                const summary = `Kept name ${n}.`;
                kernel.seedDecision({ object_id: id(n), decision_kind: "NAMING", summary });
            }
            const inOrder = ranksLive(kernel);
            kernel.routeReply = ({ query }) =>
                inOrder({ query: String(query).split(" ").reverse().join(" ") });
            const query = (...asked: number[]) => run({ query: asked.map(id).join(" "), limit: 1 });
            const [found, live] = [await query(1, 2, 3), await query(1, 2)];
            if (found.status !== "complete" || live.status !== "complete") throw new Error();
            expect(found.delivered).toEqual(live.delivered);
            expect(found.delivered).toMatchObject([{ objectId: id(2), score: 1 }]);
        });

        it("shows no newest version that is hidden ahead of the last pass", async () => {
            const { kernel, run } = revised(1, 2);
            const hide = (n: number) => {
                const head = kernel.objects.get(id(n));
                if (head) head.sensitivity = "secret";
            };
            hide(12);
            let rankings = 0;
            kernel.routeReply = (body) => {
                rankings += 1;
                if (rankings === 3) hide(11);
                return ranksLive(kernel)(body);
            };
            const query = `${id(1)} ${id(2)}`;
            const both = await run({ query });
            expect(rankings).toBe(3);
            expect(both.text).toStartWith(`No results found for "${query}" in the memories of `);
        });

        it("answers a caller that cancels behind a pass that served every id", async () => {
            const { transport, run } = revised(1);
            const controller = new AbortController();
            const reply = transport.call.bind(transport);
            transport.call = async (args) => {
                const answer = await reply(args);
                if (args.method === "kernel.read") controller.abort();
                return answer;
            };
            const served = await run({ query: id(11) }, controller.signal);
            expect(served.text).toContain("New name 1.");
        });

        it("leaves out a warning that expires while its row is read", async () => {
            try {
                for (const ranked of [true, false]) {
                    setSystemTime(new Date("2026-03-01T12:00:00Z"));
                    const expiresAt = Date.now() + 1_000;
                    const { kernel, run } = revised();
                    kernel.seedDecision({
                        object_id: id(1),
                        decision_kind: "REJECTED_APPROACH",
                        summary: renderAntiMemoryContent({
                            trigger: "a rename",
                            rejectedStrategy: "Keep both names",
                            rejectionReason: "it confuses",
                            expiresAt,
                        }),
                    });
                    if (ranked) kernel.routeReply = ranksLive(kernel);
                    expect((await run({ query: id(1) })).text).toContain("Keep both names");
                    const reply = kernel.reply.bind(kernel);
                    kernel.reply = (call) => {
                        if (call.method === "kernel.read") setSystemTime(expiresAt);
                        return reply(call);
                    };
                    expect((await run({ query: id(1) })).text).not.toContain("Keep both names");
                }
            } finally {
                setSystemTime();
            }
        });

        it("gives the lookup and the pass behind it what the route budget has left", async () => {
            const { kernel, transport, run } = revised(1);
            const budgets: number[] = [];
            kernel.routeReply = (body) => {
                budgets.push(body.remaining_ms as number);
                const until = performance.now() + 40;
                while (performance.now() < until) {
                    // The ranking spends 40 ms of the search's budget.
                }
                return fused([]);
            };
            await run({ query: id(1) });
            const lookup = transport.calls.find(({ method }) => method === "kernel.chain");
            expect(lookup?.timeoutMs).toBeLessThanOrEqual(ROUTE_SEARCH_DEADLINE_MS - 35);
            expect(budgets).toHaveLength(2);
            expect(budgets[1]).toBeLessThanOrEqual(ROUTE_SEARCH_DEADLINE_MS - 35);
        });

        it("makes no lookup for an id whose row the pass delivered and the token budget left out of the text", async () => {
            const { kernel, run, lookups } = revised();
            const asked = Array.from({ length: 16 }, (_, n) => id(n + 30));
            const summary = "name ".repeat(400);
            for (const object_id of asked)
                kernel.seedDecision({ object_id, decision_kind: "NAMING", summary });
            const found = await run({ query: asked.join(" "), limit: 16 });
            if (found.status !== "complete") throw new Error(found.text);
            expect(found.omittedCount).toBeGreaterThan(0);
            expect(lookups()).toEqual([]);
        });

        it("answers for a lone hidden newest version as for an id that was never written", async () => {
            for (const ranked of [true, false]) {
                const { kernel, run, transport } = revised(1);
                const hidden = kernel.objects.get(id(11));
                if (hidden) hidden.sensitivity = "secret";
                if (ranked) kernel.routeReply = ranksLive(kernel);
                const asked = await run({ query: id(1) });
                expect(transport.calls.at(-1)?.body).toMatchObject({ object_ids: [id(11)] });
                const never = await run({ query: id(9) });
                expect(asked.text).toBe(never.text.replaceAll(id(9), id(1)));
            }
        });

        it("keeps a served newest version where the pass without the hidden one is refused", async () => {
            for (const ranked of [true, false]) {
                const { kernel, run } = revised(1, 2);
                const hidden = kernel.objects.get(id(12));
                if (hidden) hidden.sensitivity = "secret";
                let rankings = 0;
                kernel.routeReply = (body) => {
                    rankings += 1;
                    if (rankings === 3) return { kind: "terminal", terminal: "deadline" };
                    return ranked
                        ? ranksLive(kernel)(body)
                        : { kind: "terminal", terminal: "disabled" };
                };
                const both = await run({ query: `${id(1)} ${id(2)}` });
                expect(rankings).toBe(3);
                if (both.status !== "complete") throw new Error(both.text);
                expect(both.delivered.map(({ objectId }) => objectId)).toEqual([id(11)]);
                expect(both.text).toStartWith(sentence(1));
                expect(both.text).not.toContain(id(12));
                expect(both.text).not.toContain("after ranking");
            }
        });

        it.each([3, 4, 5])("tells a caller that cancels at reply %i so", async (endsAt) => {
            const { transport, run } = revised(1);
            const controller = new AbortController();
            const reply = transport.call.bind(transport);
            transport.call = async (args) => {
                const answer = await reply(args);
                if (transport.calls.length === endsAt) controller.abort();
                return answer;
            };
            const cancelled = await run({ query: id(1) }, controller.signal);
            expect(cancelled.status).toBe("invalid");
            expect(cancelled.text).toContain("The memory request was cancelled");
            const asked = ["retrieval.query", "kernel.read", "kernel.chain"];
            expect(methods(transport)).toEqual([...asked, ...asked].slice(0, endsAt));
        });

        it("tells nothing of a newest version that is hidden, beside one that is served", async () => {
            for (const ranked of [true, false]) {
                const { kernel, run, transport, lookups } = revised(1, 2);
                const hidden = kernel.objects.get(id(12));
                if (hidden) hidden.sensitivity = "secret";
                if (ranked) kernel.routeReply = ranksLive(kernel);
                const both = await run({ query: `${id(1)} ${id(2)}` });
                expect(both.text).toContain(sentence(1));
                expect(both.text).toContain("New name 1.");
                expect(both.text).not.toContain(id(12));
                expect(both.text).not.toContain("New name 2.");
                expect(both.text).not.toContain("after ranking");
                expect(lookups()).toEqual([[id(1), id(2)]]);
                const rankings = methods(transport).filter((sent) => sent === "retrieval.query");
                expect(rankings).toHaveLength(3);
            }
        });
    });
});
