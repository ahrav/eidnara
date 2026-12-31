import { describe, expect, it, setSystemTime } from "bun:test";
import { resolveSessionDirectory } from "../../hooks/context/session-directory";
import { KernelClient, MAX_READ_OBJECT_IDS } from "../../shared/kernel-client";
import { renderAntiMemoryContent } from "../../shared/kernel-client/anti-memory";
import { FakeKernel, FakeKernelTransport } from "../../shared/kernel-client-testing/fake-kernel";
import { estimateTokens } from "../../shared/token-estimator";
import { checkoutTree } from "../../testing/checkout-tree";
import type { KernelClientResolver } from "../eidnara-memory/types";
import {
    MAX_QUERY_BYTES,
    MAX_QUERY_TOKENS,
    MAX_RENDER_FIELD_BYTES,
    MAX_RENDERED_RESULT_TOKENS,
} from "./bounds";
import {
    createEidnaraSearchTools,
    EIDNARA_SEARCH_LIGHT_DESCRIPTION,
    executeEidnaraSearch,
} from "./tools";
import type { EidnaraSearchToolDeps } from "./types";

const toolContext = (sessionID = "ses-search") =>
    ({ sessionID, directory: "/tmp/eidnara-search" }) as never;

const OBJECT_A = `mem_${"a".repeat(32)}`;
const OBJECT_B = `mem_${"b".repeat(32)}`;
const LEGACY_NOTE =
    "Memory: the daemon's ranking is off for this session (disabled): either no ranking route is installed, or the daemon reads memory as off here; results come from the legacy snapshot scan, which reads no memory where memory is off.";

/** A kernel client over an in-memory fake; `transport.calls` records every daemon round trip. */
function kernelHarness(
    kernel = new FakeKernel(),
    enabled = true,
): {
    kernel: FakeKernel;
    transport: FakeKernelTransport;
    kernelClient: KernelClientResolver;
    deps: EidnaraSearchToolDeps;
} {
    const transport = new FakeKernelTransport(kernel);
    const kernelClient: KernelClientResolver = ({ sessionId, projectRoot }) =>
        new KernelClient({ transport, enabled, sessionId, projectRoot });
    return {
        kernel,
        transport,
        kernelClient,
        deps: { kernelClient, resolveProjectPath: () => "git:repo-project" },
    };
}

/** The `kernel.read` calls, without the route ranking that precedes the snapshot fallback. */
function kernelReads(harness: { transport: FakeKernelTransport }) {
    return harness.transport.calls.filter((call) => call.method === "kernel.read");
}

function seed(kernel: FakeKernel, object_id: string, summary: string, kind = "ARCHITECTURE"): void {
    kernel.seedDecision({ object_id, decision_kind: kind, summary });
}

/** Seeds `count` memories whose summaries all contain `text`; ids sort in seed order. */
function seedMany(kernel: FakeKernel, count: number, text: (index: number) => string): void {
    for (let index = 0; index < count; index += 1) {
        kernel.seedDecision({
            object_id: `mem_${String(index).padStart(32, "0")}`,
            decision_kind: "ARCHITECTURE",
            summary: text(index),
        });
    }
}

describe("the root that a search of the memories goes by", () => {
    const UNAVAILABLE = `${LEGACY_NOTE}\n\n`;

    it("a miss of the search names the root it searched, and with two roots both stand ahead of a hit and a miss", async () => {
        const tree = checkoutTree();
        const harness = kernelHarness();
        const roots: string[] = [];
        const deps: EidnaraSearchToolDeps = {
            ...harness.deps,
            kernelClient: (scope) => {
                roots.push(scope.projectRoot);
                return harness.kernelClient(scope);
            },
        };
        seed(harness.kernel, OBJECT_A, "The staging import runs nightly.");
        const search = async (directory: string, query: string) =>
            (await executeEidnaraSearch(deps, { query }, { sessionID: "ses-search", directory }))
                .text;
        const two = [
            `Memory search and the memory tool go by the memories of ${tree.first}; this session's block, capture and list go by ${tree.below}.`,
            `An id that the agent's memory search or memory tool gives cannot be marked by /eidnara-memory-mark in this session. Start OpenCode at ${tree.first} to list and change its memories.`,
            "",
            "",
        ].join("\n");
        const miss = `${UNAVAILABLE}No results found for "unrelated" in the memories of ${tree.first}.`;
        const hit = `${UNAVAILABLE}Found 1 result for "staging import":`;
        try {
            expect(await search(tree.first, "unrelated")).toBe(miss);
            expect(await search(tree.first, "staging import")).toStartWith(hit);
            expect(await search(tree.below, "unrelated")).toBe(`${two}${miss}`);
            expect(await search(tree.below, "staging import")).toStartWith(`${two}${hit}`);
            expect(roots).toEqual(Array(4).fill(tree.first));
            // The directory is the one that the session is held to, and not that of the tool's call.
            const pinned = { ...deps, resolveSessionDirectory: async () => tree.below };
            const context = { sessionID: "ses-search", directory: tree.plain };
            const held = await executeEidnaraSearch(pinned, { query: "unrelated" }, context);
            expect(held.text).toBe(`${two}${miss}`);
        } finally {
            tree.remove();
        }
    });

    it("a full answer below the root holds behind the two lines what the one at the root holds", async () => {
        const tree = checkoutTree();
        const summaries = [900, 500, 1].map((words, index) => ({
            source: "history_segment_body",
            title: `Part ${index}`,
            snippet: "import ".repeat(words),
        }));
        const omitted: number[] = [];
        try {
            // Varying rule length tests that the two-line prefix preserves the root results even when the token budget forces omissions.
            for (let words = 50; words < 70; words += 1) {
                const { deps, kernel } = kernelHarness();
                seedMany(kernel, 32, (n) => `Rule ${n} ${"staging import ".repeat(words)}`);
                const searchAt = async (directory: string, found: object[]) => {
                    const content = [{ type: "text", text: JSON.stringify(found) }];
                    const execution = await executeEidnaraSearch(
                        { ...deps, summaries: async () => ({ content }) },
                        { query: "staging import", limit: 32 },
                        { sessionID: "ses-search", directory },
                    );
                    if (execution.status !== "complete") throw new Error(execution.text);
                    expect(execution.tokenCount).toBe(estimateTokens(execution.text));
                    return execution;
                };
                for (const found of [[], summaries]) {
                    const root = await searchAt(tree.first, found);
                    const below = await searchAt(tree.below, found);
                    const lead = below.text.length - root.text.length;
                    expect(below.text.slice(lead)).toBe(root.text);
                    expect(below.text.slice(0, lead)).toStartWith("Memory search and the memory");
                    expect(below.delivered).toEqual(root.delivered);
                    expect(below.omittedCount).toBe(root.omittedCount);
                    omitted.push(root.omittedCount);
                }
            }
            expect(Math.min(...omitted)).toBeGreaterThan(0);
        } finally {
            tree.remove();
        }
    });
});

describe("createEidnaraSearchTools", () => {
    it("routes a pinned session independently of the tool context directory", async () => {
        const harness = kernelHarness();
        seed(harness.kernel, OBJECT_A, "Pinned search route.");
        const routedRoots: string[] = [];
        const identityDirectories: string[] = [];
        const pinnedRoot = "/tmp/eidnara-search-pinned";
        const sessionDirectories = new Map([["ses-search", pinnedRoot]]);
        let metadataReads = 0;
        const tools = createEidnaraSearchTools({
            kernelClient: (route) => {
                routedRoots.push(route.projectRoot);
                return harness.kernelClient(route);
            },
            resolveProjectPath: (directory) => {
                identityDirectories.push(directory);
                return "git:repo-project";
            },
            resolveSessionDirectory: (sessionId, fallbackDirectory) =>
                resolveSessionDirectory(
                    {
                        client: {
                            session: {
                                get: async () => {
                                    metadataReads += 1;
                                    throw new Error("session metadata unavailable");
                                },
                            },
                        } as never,
                        directory: pinnedRoot,
                        sessionDirectoryBySession: sessionDirectories,
                    },
                    sessionId,
                    fallbackDirectory,
                ),
        });

        const result = await tools.eidnara_search.execute({ query: "pinned search" }, {
            sessionID: "ses-search",
            directory: "/tmp/divergent-tool-context",
        } as never);

        expect(result).toContain(`id=${OBJECT_A}`);
        expect(metadataReads).toBe(0);
        expect(sessionDirectories.get("ses-search")).toBe(pinnedRoot);
        expect(identityDirectories).toEqual([pinnedRoot]);
        expect(routedRoots).toEqual([pinnedRoot]);
    });

    it("rejects an over-byte-cap query with the native string error before any work", async () => {
        const harness = kernelHarness();
        const resolveCalls: string[] = [];
        const tools = createEidnaraSearchTools({
            kernelClient: harness.kernelClient,
            resolveProjectPath: (directory) => {
                resolveCalls.push(directory);
                return "git:repo-project";
            },
        });
        const byteResult = await tools.eidnara_search.execute(
            { query: "a".repeat(4097) },
            toolContext(),
        );
        expect(byteResult).toStartWith("Error: query is too large:");
        expect(harness.transport.calls).toHaveLength(0);
        expect(resolveCalls).toHaveLength(0);
    });

    it("uses the first 16 distinct words across snapshot pages and the final order", async () => {
        const harness = kernelHarness();
        harness.kernel.readRowCap = 1;
        seed(harness.kernel, OBJECT_B, "東京 tailword");
        seed(harness.kernel, OBJECT_A, "東京");
        const omittedOnly = `mem_${"c".repeat(32)}`;
        seed(harness.kernel, omittedOnly, "lateonly");
        const filler = Array.from({ length: 14 }, (_, index) => `term${index}`);
        const query = ["CAFÉ", "x", ...filler, "café", "東京", "東京", "tailword", "lateonly"].join(
            " ",
        );
        const result = await executeEidnaraSearch(harness.deps, { query, limit: 2 }, toolContext());
        if (result.status !== "complete") throw new Error(result.text);
        expect(result.prePack.map((entry) => [entry.objectId, entry.score])).toEqual([
            [OBJECT_A, 1 / 16],
            [OBJECT_B, 1 / 16],
        ]);
        expect(result.text).toContain(
            "searched 16 of 18 words; ask again with fewer words for the rest",
        );
        expect(result.text).not.toContain(omittedOnly);
        expect(result.text).not.toContain("older memories were not searched");
        expect(harness.transport.methods()).toEqual([
            "kernel.read",
            "kernel.read",
            "kernel.read",
            "kernel.chain",
        ]);
    });

    it("does not report omitted words when a long query repeats the same search term", async () => {
        const harness = kernelHarness();
        seed(harness.kernel, OBJECT_A, "Retry memory.");
        const tools = createEidnaraSearchTools(harness.deps);
        const query = "retry ".repeat(17).trim();
        const text = await tools.eidnara_search.execute({ query }, toolContext());
        expect(text).toContain(`id=${OBJECT_A}`);
        expect(text).not.toContain("ask again with fewer words");
        expect(harness.transport.methods()).toEqual(["kernel.read", "kernel.chain"]);
    });

    it("clamps an over-cap limit to the route's 32 results instead of rejecting", async () => {
        const harness = kernelHarness();
        seedMany(harness.kernel, 60, (index) => `Clamped probe ${index}.`);
        const tools = createEidnaraSearchTools(harness.deps);
        const result = await tools.eidnara_search.execute(
            { query: "clamped probe", limit: 10_000 },
            toolContext(),
        );
        expect(result).toContain('Found 32 results for "clamped probe":');
    });

    it("preserves an explicit empty sources list as no sources", async () => {
        const harness = kernelHarness();
        seed(harness.kernel, OBJECT_A, "This memory would appear.");
        const tools = createEidnaraSearchTools(harness.deps);

        const result = await tools.eidnara_search.execute(
            { query: "appear", sources: [] },
            toolContext(),
        );

        expect(result).toBe("No results found: no source was named, so nothing was searched.");
        expect(harness.transport.calls).toHaveLength(0);
    });

    it("rejects a non-array or unknown sources value instead of searching nothing", async () => {
        const tools = createEidnaraSearchTools(kernelHarness().deps);

        const nonArray = await tools.eidnara_search.execute(
            { query: "appear", sources: 42 as unknown as string[] },
            toolContext(),
        );
        expect(nonArray).toContain("Error: 'sources' must be an array");

        // A misspelled source silently dropped would run an empty-source search and report a misleading "No results found".
        const misspelled = await tools.eidnara_search.execute(
            { query: "appear", sources: ["memor"] as unknown as ["memory"] },
            toolContext(),
        );
        expect(misspelled).toContain('Error: unknown source: "memor"');
        expect(misspelled).toContain("Supported sources: memory, session.");
        expect(misspelled).not.toContain("No results found");
    });

    it("bounds the unknown sources echoed in the validation error", async () => {
        const tools = createEidnaraSearchTools(kernelHarness().deps);
        // Schema parsing fails on unknown names, so the raw array reaches the executor unbounded.
        const unknown = Array.from({ length: 50 }, (_, index) => `s${index}-${"x".repeat(4096)}`);

        const result = await tools.eidnara_search.execute(
            { query: "appear", sources: unknown as unknown as ["memory"] },
            toolContext(),
        );

        expect(result).toStartWith("Error: unknown sources: ");
        expect(result).toContain(", and 47 more. Supported sources: memory, session.");
        expect(result).not.toContain("s3-");
        // Three field-bounded values plus the fixed wording stay far below the raw input.
        expect(Buffer.byteLength(String(result), "utf8")).toBeLessThan(4 * 1024);
        expect(result).not.toContain("x".repeat(1025));

        // A JSON string keeps these three line ends as they are.
        const lined = ["a\u0085b", "c\u2028d", ["e\u2029f"]] as unknown as ["memory"];
        const echoed = await tools.eidnara_search.execute(
            { query: "appear", sources: lined },
            toolContext(),
        );
        expect(echoed).toBe(
            'Error: unknown sources: "a b", "c d", ["e f"]. Supported sources: memory, session.',
        );
    });

    it('finds the same memories for sources: ["memory"] as where no source is named', async () => {
        const harness = kernelHarness();
        seed(harness.kernel, OBJECT_A, "The cache must stay offline.", "CONSTRAINTS");
        const tools = createEidnaraSearchTools(harness.deps);
        const explicit = await tools.eidnara_search.execute(
            { query: "offline cache", sources: ["memory"] },
            toolContext(),
        );
        const implicit = await tools.eidnara_search.execute(
            { query: "offline cache" },
            toolContext(),
        );
        expect(explicit).toBe(implicit);
        expect(explicit).toContain(`id=${OBJECT_A}`);
    });

    it("ranks text queries over memory summaries served by the daemon", async () => {
        const harness = kernelHarness();
        seed(harness.kernel, OBJECT_A, "The cache must stay offline.", "CONSTRAINTS");
        seed(harness.kernel, OBJECT_B, "Handlers end in Handler.", "NAMING");
        const tools = createEidnaraSearchTools(harness.deps);
        const result = await tools.eidnara_search.execute(
            { query: "offline cache" },
            toolContext(),
        );
        expect(result).toContain("[1] [memory]");
        expect(result).toContain(`id=${OBJECT_A}`);
        expect(result).toContain("category=CONSTRAINTS");
        expect(result).not.toContain(`id=${OBJECT_B}`);
        const read = kernelReads(harness)[0]?.body as { surface: string; gated: boolean };
        expect(read).toMatchObject({ surface: "explicit_search", gated: true });
    });

    it("renders a rejected-approach memory as an anti-memory warning", async () => {
        const harness = kernelHarness();
        harness.kernel.seedDecision({
            object_id: OBJECT_A,
            decision_kind: "REJECTED_APPROACH",
            summary: renderAntiMemoryContent({
                trigger: "Choosing a cache backend",
                rejectedStrategy: "Use Redis",
                rejectionReason: "The project must work offline",
                saferAlternative: "Use the embedded store",
            }),
            rationale: "Redis needs a network hop.",
        });
        const tools = createEidnaraSearchTools(harness.deps);
        const result = await tools.eidnara_search.execute({ query: "redis cache" }, toolContext());
        expect(result).toContain("[1] [anti-memory warning]");
        expect(result).toContain("⚠ Previously rejected: Use Redis.");
        expect(result).toContain("Safer alternative: Use the embedded store.");
        expect(result).toContain(`(see ${OBJECT_A})`);
        expect(result).toContain("Rationale: Redis needs a network hop.");
    });

    it("notes a truncated memory read so partial hits do not read as a complete search", async () => {
        const harness = kernelHarness();
        seed(harness.kernel, OBJECT_A, "Alpha memory truncation probe.");
        harness.kernel.readTruncated = true;
        const tools = createEidnaraSearchTools(harness.deps);

        const result = await tools.eidnara_search.execute(
            { query: "truncation probe", sources: ["memory"] },
            toolContext(),
        );

        expect(result).toContain("the memory read was truncated");
        expect(result).toContain(`id=${OBJECT_A}`);
    });

    it("pages past the daemon's row cap to find the oldest memory", async () => {
        const harness = kernelHarness();
        seed(harness.kernel, OBJECT_A, "Release tags are signed with the team's hardware key.");
        seedMany(
            harness.kernel,
            250,
            (index) => `Release notes for build ${index} list the fixed issues.`,
        );
        harness.kernel.readRowCap = 100;
        const tools = createEidnaraSearchTools(harness.deps);

        const result = await tools.eidnara_search.execute(
            { query: "how are release tags signed", sources: ["memory"] },
            toolContext(),
        );

        expect(result).toContain(`[1] [memory]`);
        expect(result.split("\n").find((line) => line.startsWith("[1] "))).toContain(
            `id=${OBJECT_A}`,
        );
        expect(result).not.toContain("the memory read was truncated");
        expect(kernelReads(harness)).toHaveLength(3);
    });

    it("resolves an object-id query through the filtered read", async () => {
        const harness = kernelHarness();
        seed(harness.kernel, OBJECT_A, "Direct id hit.");
        const tools = createEidnaraSearchTools(harness.deps);
        const result = await tools.eidnara_search.execute({ query: OBJECT_A }, toolContext());
        expect(result).toContain("[1] [memory]");
        expect(result).toContain(`id=${OBJECT_A}`);
        expect(result).toContain("Direct id hit.");
        expect(result).toContain("match=exact");
        const read = kernelReads(harness)[0]?.body as {
            surface: string;
            gated: boolean;
            object_ids?: string[];
        };
        expect(read).toMatchObject({ surface: "explicit_search", gated: true });
        expect(read.object_ids).toEqual([OBJECT_A]);
        // Rows asked for by id stand in the order of the ids, so no mark is asked for.
        expect(harness.transport.methods()).not.toContain("kernel.chain");
    });

    it("resolves an object-id query whose filtered read is byte-truncated through chunked reads", async () => {
        const harness = kernelHarness();
        seed(harness.kernel, OBJECT_A, "Oldest row, dropped by the byte budget.");
        seed(harness.kernel, OBJECT_B, "Newest row.");
        harness.kernel.filteredReadRowCap = 1;
        const tools = createEidnaraSearchTools(harness.deps);
        const result = await tools.eidnara_search.execute(
            { query: `${OBJECT_A} ${OBJECT_B}` },
            toolContext(),
        );
        expect(result).toContain(`id=${OBJECT_A}`);
        expect(result).toContain("Oldest row, dropped by the byte budget.");
        expect(result).toContain(`id=${OBJECT_B}`);
        expect(result).not.toContain("unresolved");
        const idReads = kernelReads(harness).map(
            (call) => (call.body as { object_ids?: string[] }).object_ids,
        );
        expect(idReads[0]).toEqual([OBJECT_A, OBJECT_B]);
        expect(idReads.slice(1).sort()).toEqual([[OBJECT_A], [OBJECT_B]]);
    });

    it("names an object id whose single-row read stays truncated instead of dropping it silently", async () => {
        const harness = kernelHarness();
        harness.kernel.readTruncated = true;
        const tools = createEidnaraSearchTools(harness.deps);
        const result = await tools.eidnara_search.execute({ query: OBJECT_A }, toolContext());
        expect(result).toStartWith(
            `${LEGACY_NOTE}\nMemory: unresolved object id (the daemon read stayed truncated): ${OBJECT_A}`,
        );
    });

    it("rejects a comma-joined id list over the operand bound before any daemon round trip", async () => {
        const harness = kernelHarness();
        const ids = Array.from(
            { length: MAX_READ_OBJECT_IDS + 1 },
            (_, index) => `mem_${String(index).padStart(32, "0")}`,
        );
        const execution = await executeEidnaraSearch(
            harness.deps,
            { query: ids.join(","), limit: 50 },
            toolContext(),
        );
        expect(execution.status).toBe("invalid");
        expect(execution.text).toStartWith("Error: query is too complex:");
        expect(harness.transport.calls).toHaveLength(0);
    });

    it("rejects oversized prefixed ID lists before project lookup or calls", async () => {
        const harness = kernelHarness();
        const directories: string[] = [];
        const deps = {
            ...harness.deps,
            resolveProjectPath: (directory: string) => {
                directories.push(directory);
                return "git:repo-project";
            },
        };
        const query = Array.from({ length: 17 }, () => `id:${OBJECT_A}`).join(" ");
        expect(Buffer.byteLength(query, "utf8")).toBeLessThan(MAX_QUERY_BYTES);
        expect(estimateTokens(query)).toBeLessThan(MAX_QUERY_TOKENS);
        expect(await executeEidnaraSearch(deps, { query }, toolContext())).toEqual({
            status: "invalid",
            text: "Error: query is too complex: 34 search terms exceeds the 16-term maximum",
        });
        expect(directories).toHaveLength(0);
        expect(harness.transport.calls).toHaveLength(0);

        const short = `id:"${OBJECT_A}"`;
        await executeEidnaraSearch(deps, { query: short }, toolContext());
        expect(harness.transport.calls[0]).toMatchObject({
            method: "retrieval.query",
            body: { query: short },
        });
    });

    it("honors the requested limit for a multi-id query", async () => {
        const harness = kernelHarness();
        seed(harness.kernel, OBJECT_A, "First.");
        seed(harness.kernel, OBJECT_B, "Second.");
        const tools = createEidnaraSearchTools(harness.deps);
        const result = await tools.eidnara_search.execute(
            { query: `${OBJECT_A} ${OBJECT_B}`, limit: 1 },
            toolContext(),
        );
        expect(result).toContain("[1] [memory]");
        expect(result).not.toContain("[2] [memory]");
    });

    it("renders the state text when the memory source is not available", async () => {
        const harness = kernelHarness();
        // A daemon answers a busy store on every read, gated or ungated.
        harness.kernel.surfaceStates.set("explicit_search", {
            kind: "unavailable",
            reason: "store_busy",
        });
        const tools = createEidnaraSearchTools(harness.deps);
        const memoryOnly = await tools.eidnara_search.execute(
            { query: "anything", sources: ["memory"] },
            toolContext(),
        );
        expect(memoryOnly).toBe(
            "Error: Memory is unavailable because the store is busy; the next natural request re-probes.",
        );
        const implicit = await tools.eidnara_search.execute({ query: "anything" }, toolContext());
        expect(implicit).toBe(memoryOnly);
    });

    it("re-reads ungated from the canonical tip when no consumer is registered, and says so", async () => {
        const harness = kernelHarness();
        seed(harness.kernel, OBJECT_A, "The cache must stay offline.", "CONSTRAINTS");
        harness.kernel.gatedSurfaceStates.set("explicit_search", {
            kind: "unavailable",
            reason: "no_required_consumer",
        });
        const tools = createEidnaraSearchTools(harness.deps);
        const result = await tools.eidnara_search.execute(
            { query: "offline cache" },
            toolContext(),
        );
        expect(result).toContain(`id=${OBJECT_A}`);
        expect(result).toContain("Results are read from the canonical tip.");
        expect(kernelReads(harness).map((call) => (call.body as { gated: boolean }).gated)).toEqual(
            [true, false],
        );

        // An id query takes the same fallback through the chunked read.
        harness.transport.calls.length = 0;
        const byId = await tools.eidnara_search.execute({ query: OBJECT_A }, toolContext());
        expect(byId).toContain(`id=${OBJECT_A}`);
        expect(byId).toContain("Results are read from the canonical tip.");
        expect(kernelReads(harness).map((call) => (call.body as { gated: boolean }).gated)).toEqual(
            [true, false],
        );

        // Any other refusal stays an error after one read.
        harness.transport.calls.length = 0;
        harness.kernel.gatedSurfaceStates.set("explicit_search", {
            kind: "unavailable",
            reason: "store_busy",
        });
        const busy = await tools.eidnara_search.execute({ query: "anything" }, toolContext());
        expect(busy).toStartWith("Error: ");
        expect(kernelReads(harness)).toHaveLength(1);
    });

    it("renders the disabled state from a disabled kernel client", async () => {
        const harness = kernelHarness(new FakeKernel(), false);
        const tools = createEidnaraSearchTools(harness.deps);
        const result = await tools.eidnara_search.execute({ query: "anything" }, toolContext());
        expect(result).toBe(
            "Error: Memory is disabled by configuration (memory.enabled = false). The plugin read this when it was loaded. After a change of the setting, memory is back in a new session in Pi, and in OpenCode once the server is started anew.",
        );
        expect(harness.transport.calls).toHaveLength(0);
    });

    it("answers unavailable without a daemon", async () => {
        const harness = kernelHarness();
        harness.transport.fileExists = false;
        const tools = createEidnaraSearchTools(harness.deps);
        const result = await tools.eidnara_search.execute(
            { query: "anything", sources: ["memory"] },
            toolContext(),
        );
        expect(result).toBe("Error: Memory is unavailable because the daemon is not running.");
        expect(result.toLowerCase()).not.toContain("retry");
        expect(harness.transport.calls).toHaveLength(0);
    });

    it("names the memory and the session source in both the full and light descriptions", () => {
        const tools = createEidnaraSearchTools(kernelHarness().deps);
        for (const description of [
            tools.eidnara_search.description,
            EIDNARA_SEARCH_LIGHT_DESCRIPTION,
        ]) {
            expect(description).toContain("memory daemon");
            expect(description).toContain("mem_<32hex>");
            expect(description).toContain("summaries of this session");
            for (const absent of ["ctx_expand", "compacted", "commits", "notes"]) {
                expect(description).not.toContain(absent);
            }
        }
    });

    it("explains the tag it puts on a labeled result, and the writer it names, in both the full and light descriptions", async () => {
        const harness = kernelHarness();
        seed(harness.kernel, OBJECT_A, "User stated: Deploys go out on Fridays.");
        const tools = createEidnaraSearchTools(harness.deps);
        const result = await tools.eidnara_search.execute(
            { query: "deploys fridays" },
            toolContext(),
        );
        const tag = /trust=\[\w+\]/.exec(result)?.[0];
        expect(tag).toBe("trust=[labeled]");
        const writer = / category=\w+ (source=\w+) /.exec(result)?.[1];
        expect(writer).toBe("source=eidnara_memory");
        for (const description of [
            tools.eidnara_search.description,
            EIDNARA_SEARCH_LIGHT_DESCRIPTION,
        ]) {
            expect(description).toContain(`\`${tag}\``);
            expect(description).toContain(`\`${writer}\``);
            expect(description).toContain("can hold the user's own words");
            expect(description).toContain(
                " A result tagged `trust=[stale]` is a rule that was marked stale: it no longer holds, so do not follow it.",
            );
        }
    });

    it("names the read of a cut text to each agent but the context researcher, which has no memory tool", async () => {
        const harness = kernelHarness();
        seed(harness.kernel, OBJECT_A, "staging import ".repeat(200));
        const tools = createEidnaraSearchTools(harness.deps);
        for (const [agent, end] of [
            ["build", `… [truncated] (eidnara_memory get ${OBJECT_A} reads more of it)`],
            ["context-researcher", "import stag… [truncated]"],
        ] as const) {
            const context = { ...(toolContext() as object), agent } as never;
            const text = await tools.eidnara_search.execute({ query: "staging import" }, context);
            expect(text).toEndWith(end);
        }
    });
});

describe("executeEidnaraSearch", () => {
    it("answers a blank and an absent query with the same text as the tool", async () => {
        const harness = kernelHarness();
        seed(harness.kernel, OBJECT_A, "The export goes out at six.");
        const tools = createEidnaraSearchTools(harness.deps);
        const texts: string[] = [];
        for (const args of [{ query: "   " }, {}]) {
            const execution = await executeEidnaraSearch(harness.deps, args, toolContext());
            expect(execution.status).toBe("complete");
            texts.push(
                execution.text,
                String(await tools.eidnara_search.execute(args, toolContext())),
            );
        }
        expect(new Set(texts)).toEqual(
            new Set([
                `No query given: memories of this project, newest first, those known to be marked stale last.\n\n[1] [memory] score=1.00 id=${OBJECT_A} category=ARCHITECTURE source=eidnara_memory match=newest trust=[labeled] (kept for search; no line of its own in <project-memory>)\n  The export goes out at six.`,
            ]),
        );
    });

    it("keeps direct object-id lookup byte-identical between the tool and the structured helper", async () => {
        const harness = kernelHarness();
        seed(harness.kernel, OBJECT_A, "Direct id hit for the structured helper.");
        const tools = createEidnaraSearchTools(harness.deps);
        const args = { query: OBJECT_A };
        const execution = await executeEidnaraSearch(harness.deps, args, toolContext());
        expect(execution.status).toBe("complete");
        if (execution.status !== "complete") return;
        expect(execution.text).toBe(
            String(await tools.eidnara_search.execute(args, toolContext())),
        );
        expect(execution.reason).toBe("delivered");
        expect(execution.prePack).toHaveLength(1);
        expect(execution.delivered).toEqual(execution.prePack);
        expect(execution.omittedCount).toBe(0);
        expect(execution.text).toContain(`id=${OBJECT_A}`);
    });

    it("keeps a packing-omitted result in prePack but out of delivered", async () => {
        const harness = kernelHarness();
        const filler = Array.from({ length: 300 }, (_, index) =>
            ((index * 2654435761) % 36).toString(36),
        ).join(" ");
        seedMany(harness.kernel, 50, (index) => `${filler} tail-${index} big`);
        const execution = await executeEidnaraSearch(
            harness.deps,
            { query: "big", limit: 50 },
            toolContext(),
        );
        expect(execution.status).toBe("complete");
        if (execution.status !== "complete") return;
        expect(execution.reason).toBe("delivered");
        expect(execution.prePack).toHaveLength(32);
        expect(execution.delivered.length).toBeLessThan(32);
        expect(execution.delivered).toEqual(execution.prePack.slice(0, execution.delivered.length));
        expect(execution.omittedCount).toBe(32 - execution.delivered.length);
        const omitted = execution.prePack[execution.prePack.length - 1];
        expect(execution.delivered).not.toContain(omitted);
        expect(execution.text).not.toContain(`id=${omitted?.objectId}`);
    });

    it("returns an empty-results completed delivery, not a failure, for zero results", async () => {
        const execution = await executeEidnaraSearch(
            kernelHarness().deps,
            { query: "missing" },
            toolContext(),
        );
        expect(execution.status).toBe("complete");
        if (execution.status !== "complete") return;
        expect(execution.reason).toBe("empty-results");
        expect(execution.prePack).toEqual([]);
        expect(execution.delivered).toEqual([]);
        expect(execution.text).toContain("No results found");
    });

    it("counts the truncation note in tokenCount and keeps the whole text under the budget", async () => {
        const harness = kernelHarness();
        const filler = Array.from({ length: 300 }, (_, index) =>
            ((index * 2654435761) % 36).toString(36),
        ).join(" ");
        seedMany(harness.kernel, 50, (index) => `${filler} tail-${index} big`);
        harness.kernel.readTruncated = true;
        const execution = await executeEidnaraSearch(
            harness.deps,
            { query: "big", limit: 50 },
            toolContext(),
        );
        expect(execution.status).toBe("complete");
        if (execution.status !== "complete") return;
        expect(execution.text).toStartWith(`${LEGACY_NOTE}\nMemory: the memory read was truncated`);
        expect(execution.tokenCount).toBe(estimateTokens(execution.text));
        expect(execution.tokenCount).toBeLessThanOrEqual(MAX_RENDERED_RESULT_TOKENS);
    });
});

describe("eidnara_search with no query", () => {
    const id = (letter: string) => `mem_${letter.repeat(32)}`;
    const idsOf = (text: string) =>
        [...text.matchAll(/^\[\d+\] .* id=mem_(\w)\w* /gm)].map((match) => match[1]).join("");
    const LISTED =
        "No query given: memories of this project, newest first, those known to be marked stale last.";

    /** Five memories, `a` the oldest and the only unlabeled one, whose texts share no word. `b` and `e` are marked stale, `c` is a rejection and `d` a finding. */
    function fiveMemories() {
        const harness = kernelHarness();
        for (const [letter, summary, disposition] of [
            ["a", "Invoices close monthly.", "active"],
            ["b", "Tokens rotate weekly.", "stale"],
            ["c", "Parsers reject tabs.", "active"],
            ["d", "Queues drain overnight.", "active"],
            ["e", "Badges expire yearly.", "stale"],
        ] as const) {
            harness.kernel.seedDecision({
                object_id: id(letter),
                decision_kind:
                    { c: "REJECTED_APPROACH", d: "FINDING" }[letter as string] ?? "PROJECT_RULES",
                summary,
                ...(letter === "d" && { rationale: "The gauge read zero at dawn." }),
                disposition,
                labeled: letter !== "a",
            });
        }
        return harness;
    }

    // Rejects a refusal, a search that ranks by a made-up word, and a cut ahead of the order by marks.
    it("lists the newest memories up to the limit whatever they say, those marked stale last", async () => {
        const harness = fiveMemories();
        // No reader is shown a quarantined memory, the newest one too.
        harness.kernel.seedDecision({
            object_id: id("f"),
            decision_kind: "PROJECT_RULES",
            summary: "Hidden from every reader.",
            disposition: "quarantined",
        });
        // The daemon serves these two, and the search leaves them out: a rejection behind its expiry and a row of another domain.
        harness.kernel.seedDecision({
            object_id: id("g"),
            decision_kind: "REJECTED_APPROACH",
            summary: renderAntiMemoryContent({
                trigger: "Hidden trigger",
                rejectedStrategy: "Hidden strategy",
                rejectionReason: "Hidden reason",
                expiresAt: 1_700_000_000_000,
            }),
        });
        harness.kernel.seedDecision({
            object_id: id("h"),
            decision_kind: "PROJECT_RULES",
            summary: "Hidden list of files.",
            domain_id: "named-files",
        });
        const scopes: object[] = [];
        const deps: EidnaraSearchToolDeps = {
            ...harness.deps,
            kernelClient: (scope) => {
                scopes.push(scope);
                return harness.kernelClient(scope);
            },
        };
        for (const query of [{ query: " \n " }, {}]) {
            for (const [limit, order] of [
                [undefined, "dcaeb"],
                [4, "dcae"],
                [2, "dc"],
                [1, "d"],
            ] as const) {
                const args = { ...query, ...(limit === undefined ? {} : { limit }) };
                const { text } = await executeEidnaraSearch(deps, args, toolContext());
                expect(text).toStartWith(`${LISTED}\n\n[1] `);
                expect(idsOf(text)).toBe(order);
                expect(text).not.toContain("Hidden");
                // A finding shows what showed it, and a stale rule says that it is stale.
                expect(text).toContain(
                    `[1] [memory] score=1.00 id=${id("d")} category=FINDING source=eidnara_memory match=newest trust=[labeled] (kept for search; no line of its own in <project-memory>)\n  Queues drain overnight.\nEvidence: The gauge read zero at dawn.`,
                );
                if (order.includes("e"))
                    expect(text).toContain(
                        `[4] [memory] score=1.00 id=${id("e")} category=PROJECT_RULES source=eidnara_memory match=newest trust=[stale] (marked stale: it no longer holds)\n  Badges expire yearly.`,
                    );
            }
        }
        expect(scopes).toEqual(
            Array(8).fill({ sessionId: "ses-search", projectRoot: "/tmp/eidnara-search" }),
        );
        expect(kernelReads(harness)[0]?.body).toMatchObject({
            surface: "explicit_search",
            gated: true,
        });
    });

    // Rejects a listing for a query that the search cannot read, which would hide that the question was lost.
    it("refuses a query that is there and cannot be read", async () => {
        const harness = fiveMemories();
        for (const args of [
            { query: 42 },
            { query: ["tabs"] },
            { reduced: true, summary: "tabs and invoices" },
            { reduced: true, summary: JSON.stringify({ query: "tabs", sources: ["notes"] }) },
        ]) {
            expect(await executeEidnaraSearch(harness.deps, args as never, toolContext())).toEqual({
                status: "invalid",
                text: "Error: 'query' is required.",
            });
        }
        expect(harness.transport.calls).toHaveLength(0);
        // A null query is an absent one, and so is a wrapped call that names none.
        for (const args of [{ query: null }, { reduced: true, summary: "{}" }]) {
            const { text } = await executeEidnaraSearch(harness.deps, args as never, toolContext());
            expect(idsOf(text)).toBe("dcaeb");
        }
        // The marks of a wrapped call beside a query that can be read change nothing.
        const args = { query: "tabs", reduced: true, summary: "tabs and invoices" };
        expect(idsOf((await executeEidnaraSearch(harness.deps, args, toolContext())).text)).toBe(
            "c",
        );
    });

    // Rejects a search with words that fills its places with the newest rows, and a call with no query that asks the route.
    it("leaves a query with words to its words and to the ranked route", async () => {
        const harness = fiveMemories();
        const found = await executeEidnaraSearch(
            harness.deps,
            { query: "tabs invoices", limit: 4 },
            toolContext(),
        );
        // Of two rows that hold one word each, the one with no label stands first (#2329).
        expect(idsOf(found.text)).toBe("ac");
        expect(found.text).toContain('Found 2 results for "tabs invoices":');
        expect(found.text).toContain("match=lexical");
        expect(harness.transport.methods()).toEqual([
            "retrieval.query",
            "kernel.read",
            "kernel.chain",
        ]);
        harness.transport.calls.length = 0;
        await executeEidnaraSearch(harness.deps, {}, toolContext());
        expect(harness.transport.methods()).toEqual(["kernel.read", "kernel.chain"]);
    });

    // Rejects one test for "no term" that stands for "no query" too.
    it("answers a query with no term that it holds no word to search by, and lists nothing", async () => {
        const harness = kernelHarness();
        seed(harness.kernel, OBJECT_A, "漢 - . x");
        for (const [query, shown] of [
            ["漢", "漢"],
            ["x", "x"],
            ["- .", "- ."],
            ["-".repeat(MAX_RENDER_FIELD_BYTES + 1), "-".repeat(MAX_RENDER_FIELD_BYTES)],
        ] as const) {
            const { text } = await executeEidnaraSearch(harness.deps, { query }, toolContext());
            expect(text).toBe(
                `${LEGACY_NOTE}\n\nNo results: ${shown} holds no word that the search can match. Send a longer word, or no query for the project's newest memories.`,
            );
        }
        // The ranked route looks for a word of one character too. What it finds stays found, and where it finds
        // nothing the word was searched for.
        let entries: object[] = [];
        harness.kernel.routeReply = () => ({
            kind: "fused",
            degraded: false,
            truncated: false,
            lanes: {
                exact: { status: "complete" },
                lexical: { status: "complete" },
                dense: { status: "complete" },
            },
            entries,
        });
        const ranked = async () =>
            (await executeEidnaraSearch(harness.deps, { query: "漢" }, toolContext())).text;
        expect(await ranked()).toBe(
            'No results found for "漢" in the memories of /tmp/eidnara-search.',
        );
        entries = [
            {
                occurrence_id: "occ-1",
                position: 1,
                score: 0.5,
                lanes: { lexical: { position: 1, raw: 0.9 } },
                canonical: {
                    decision_object_id: OBJECT_A,
                    source_revision: 1,
                    visibility: "visible",
                    causality: "unknown",
                },
            },
        ];
        expect(await ranked()).toStartWith('Found 1 result for "漢":\n\n[1] [memory] ');
    });

    it("says of a project with no memory that none was found", async () => {
        const execution = await executeEidnaraSearch(kernelHarness().deps, {}, toolContext());
        expect(execution).toMatchObject({
            status: "complete",
            text: "No query given: no memory of this project was found among the rows read.",
            reason: "empty-results",
        });
    });

    it("reads one page and says so where older rows stand behind it", async () => {
        const harness = fiveMemories();
        harness.kernel.readRowCap = 3;
        const { text } = await executeEidnaraSearch(harness.deps, {}, toolContext());
        expect(text).toStartWith(
            `Memory: the memory read was truncated; older memories were not searched.\n\n${LISTED}\n\n`,
        );
        expect(idsOf(text)).toBe("dce");
        expect(kernelReads(harness)).toHaveLength(1);
    });

    // Rejects an answer over its budget, and one that hides what found no room.
    it("says how many memories found no room and stays in its budget", async () => {
        const harness = kernelHarness();
        seedMany(harness.kernel, 32, (index) => `Rule ${index} ${"staging import ".repeat(60)}`);
        const execution = await executeEidnaraSearch(harness.deps, { limit: 32 }, toolContext());
        if (execution.status !== "complete") throw new Error(execution.text);
        const shown = idsOf(execution.text).length;
        expect(shown).toBeGreaterThan(1);
        expect(execution.delivered).toHaveLength(shown);
        expect(execution.omittedCount).toBe(32 - shown);
        expect(execution.omittedCount).toBeGreaterThan(0);
        expect(execution.text).toStartWith(`${LISTED}\n\n[1] `);
        expect(execution.text).toContain(`(${32 - shown} results omitted`);
        expect(execution.tokenCount).toBe(estimateTokens(execution.text));
        expect(execution.tokenCount).toBeLessThanOrEqual(MAX_RENDERED_RESULT_TOKENS);
    });
});

describe("eidnara_search expiry across the legacy scan", () => {
    const START = 1_700_000_000_000;
    const QUERY = "session caching store";

    /** Moves the wall clock ten seconds forward when the scan's read returns. */
    class ClockAdvancingTransport extends FakeKernelTransport {
        override async call(args: Parameters<FakeKernelTransport["call"]>[0]): Promise<unknown> {
            const reply = await super.call(args);
            if (args.method === "kernel.read") setSystemTime(new Date(START + 10_000));
            return reply;
        }
    }

    function seedAntiMemory(kernel: FakeKernel, objectId: string, expiresAt: number): void {
        seed(
            kernel,
            objectId,
            renderAntiMemoryContent({
                trigger: QUERY,
                rejectedStrategy: "Redis",
                rejectionReason: "it creates split ownership",
                expiresAt,
            }),
            "REJECTED_APPROACH",
        );
    }

    /** Searches at `START` over the rows `seedRows` writes; `advanceClock` moves the clock past `START + 5_000` during the scan. */
    async function search(
        seedRows: (kernel: FakeKernel) => void,
        options: { advanceClock?: boolean; limit?: number } = {},
    ) {
        const kernel = new FakeKernel();
        seedRows(kernel);
        const wire = options.advanceClock
            ? new ClockAdvancingTransport(kernel)
            : new FakeKernelTransport(kernel);
        const tools = createEidnaraSearchTools({
            kernelClient: ({ sessionId, projectRoot }) =>
                new KernelClient({ transport: wire, enabled: true, sessionId, projectRoot }),
            resolveProjectPath: () => "git:repo-project",
        });
        setSystemTime(new Date(START));
        try {
            return await tools.eidnara_search.execute(
                {
                    query: QUERY,
                    sources: ["memory"],
                    ...(options.limit === undefined ? {} : { limit: options.limit }),
                },
                toolContext(),
            );
        } finally {
            setSystemTime();
        }
    }

    /** A memory, and a newer anti-memory that matches as well and so ranks ahead of it. */
    const memoryBehindAntiMemory = (expiresAt: number) => (kernel: FakeKernel) => {
        seed(kernel, OBJECT_A, "Session caching uses the embedded store.");
        seedAntiMemory(kernel, OBJECT_B, expiresAt);
    };

    it("returns an anti-memory that is live when the scan completes", async () => {
        const result = await search(memoryBehindAntiMemory(START + 5_000));
        expect(result).toContain(`id=${OBJECT_A}`);
        expect(result).toContain(`id=${OBJECT_B}`);
    });

    it("leaves out an anti-memory that expires while the scan reads", async () => {
        const result = await search(memoryBehindAntiMemory(START + 5_000), { advanceClock: true });
        expect(result).toContain(`id=${OBJECT_A}`);
        expect(result).not.toContain(`id=${OBJECT_B}`);
    });

    it("gives the single result slot to the anti-memory while it is live", async () => {
        const result = await search(memoryBehindAntiMemory(START + 5_000), { limit: 1 });
        expect(result).toContain(`id=${OBJECT_B}`);
        expect(result).not.toContain(`id=${OBJECT_A}`);
    });

    it("gives the single result slot to the live memory when the anti-memory ahead of it expires while the scan reads", async () => {
        const result = await search(memoryBehindAntiMemory(START + 5_000), {
            advanceClock: true,
            limit: 1,
        });
        expect(result).toContain(`id=${OBJECT_A}`);
        expect(result).not.toContain(`id=${OBJECT_B}`);
    });

    it("gives the single result slot to a live anti-memory over a newer one that expired before the scan", async () => {
        const twoAntiMemories = (newerExpiresAt: number) => (kernel: FakeKernel) => {
            seedAntiMemory(kernel, OBJECT_A, START + 3_600_000);
            seedAntiMemory(kernel, OBJECT_B, newerExpiresAt);
        };
        // While both are live, the newer anti-memory holds the slot.
        const bothLive = await search(twoAntiMemories(START + 5_000), { limit: 1 });
        expect(bothLive).toContain(OBJECT_B);
        expect(bothLive).not.toContain(OBJECT_A);

        const newerExpired = await search(twoAntiMemories(START - 1), { limit: 1 });
        expect(newerExpired).toContain(OBJECT_A);
        expect(newerExpired).not.toContain(OBJECT_B);
    });
});

describe("eidnara_search while a consumer it serves from lags", () => {
    it("answers from the canonical tip and says that a consumer is behind", async () => {
        const harness = kernelHarness();
        seed(harness.kernel, OBJECT_A, "The cache must stay offline.", "CONSTRAINTS");
        // A daemon answers `stale` to a gated read alone.
        harness.kernel.gatedSurfaceStates.set("explicit_search", {
            kind: "stale",
            lag_positions: 4,
            oldest_unconsumed_age_ms: 61_000,
        });
        const tools = createEidnaraSearchTools(harness.deps);
        const result = await tools.eidnara_search.execute(
            { query: "cache offline", sources: ["memory"] },
            toolContext(),
        );
        expect(result).toContain(`id=${OBJECT_A}`);
        expect(result).toContain(
            "Memory: a search consumer is behind recent changes. These results are read from the canonical tip and include them.",
        );
        expect(result).not.toContain("Error:");
        expect(kernelReads(harness).map((call) => (call.body as { gated: boolean }).gated)).toEqual(
            [true, false],
        );

        // So does a call with no query.
        harness.transport.calls.length = 0;
        const newest = await tools.eidnara_search.execute({}, toolContext());
        expect(newest).toContain(`id=${OBJECT_A}`);
        expect(newest).toContain("These results are read from the canonical tip and include them.");
        expect(kernelReads(harness).map((call) => (call.body as { gated: boolean }).gated)).toEqual(
            [true, false],
        );

        // An id query takes the same path through the chunked read.
        harness.transport.calls.length = 0;
        const byId = await tools.eidnara_search.execute({ query: OBJECT_A }, toolContext());
        expect(byId).toContain(`id=${OBJECT_A}`);
        expect(byId).toContain("These results are read from the canonical tip and include them.");
        expect(kernelReads(harness).map((call) => (call.body as { gated: boolean }).gated)).toEqual(
            [true, false],
        );
    });
});

describe("eidnara_search shows a stored pasted block whole", () => {
    // The daemon stores a pasted block of a user message (decision kind PASTED_TEXT) in at most
    // the bytes one result field shows. The field holds the stored text, a line feed, and the
    // rationale, cut at that length, so the unchanged renderer shows the block whole and closed,
    // and what it shows of the rationale follows the closing fence (host wire protocol, section
    // 7.9).
    const leadIn = "The staging import stopped again, this is what the worker printed:";
    const fence = "```";
    const closing = `\n${fence}`;
    const indented = (text: string) => `  ${text.replaceAll("\n", "\n  ")}`;

    /** A stored pasted text of exactly `bytes` bytes that ends in its closing fence. */
    function pastedSummary(bytes: number): string {
        const head = `From a user message: ${leadIn}\n${fence}\n`;
        const body = "14:02:12 loading the next batch of the import\n".repeat(40);
        const summary = `${head}${body.slice(0, bytes - head.length - closing.length)}${closing}`;
        expect(Buffer.byteLength(summary, "utf8")).toBe(bytes);
        return summary;
    }

    const rationale =
        '{"source":"memory_capture","session":"ses-1","message":"native-user-1","lifetime":"status","speaker":"other"}';

    function seedPasteAndFollower(summary: string) {
        const harness = kernelHarness();
        // The follower is the older row, so it ranks after the paste on a tie.
        seed(harness.kernel, OBJECT_B, "The staging import runs nightly at two.");
        harness.kernel.seedDecision({
            object_id: OBJECT_A,
            decision_kind: "PASTED_TEXT",
            summary,
            rationale,
            source_id: "memory_capture",
            labeled: true,
        });
        return harness;
    }

    async function search(harness: ReturnType<typeof seedPasteAndFollower>, query: string) {
        const result = await executeEidnaraSearch(harness.deps, { query }, toolContext());
        if (result.status !== "complete") throw new Error(result.text);
        return result;
    }

    it("renders a block at the field bound with its closing fence before the next result", async () => {
        const summary = pastedSummary(MAX_RENDER_FIELD_BYTES);
        const harness = seedPasteAndFollower(summary);

        const lexical = await search(harness, "staging import");
        expect(lexical.delivered.map((row) => row.objectId)).toEqual([OBJECT_A, OBJECT_B]);
        const shown = indented(summary);
        const paste = lexical.text.indexOf(shown);
        const follower = lexical.text.indexOf("[2] [memory]");
        expect(paste).toBeGreaterThan(-1);
        expect(follower).toBeGreaterThan(paste);
        // The stored text fills the field, so nothing of the rationale is shown: only the line
        // break that separates two results stands between the closing fence and the next header.
        expect(lexical.text.slice(paste + shown.length, follower).trim()).toBe("");

        const exact = await search(harness, OBJECT_A);
        expect(exact.text).toContain("match=exact");
        expect(exact.text).toEndWith(shown);
    });

    it("renders a shorter block whole and the rationale after its closing fence", async () => {
        const short = pastedSummary(400);
        const harness = seedPasteAndFollower(short);
        const lexical = await search(harness, "staging import");
        const follower = lexical.text.indexOf("[2] [memory]");
        // The whole rationale follows the closing fence on a line of its own.
        expect(lexical.text.slice(0, follower)).toContain(`${indented(short)}\n  ${rationale}\n`);
        expect((await search(harness, OBJECT_A)).text).toEndWith(
            `${indented(short)}\n  ${rationale}`,
        );

        // Two bytes below the bound the field has room for the line feed and the first byte
        // of the rationale.
        const near = pastedSummary(MAX_RENDER_FIELD_BYTES - 2);
        const exact = await search(seedPasteAndFollower(near), OBJECT_A);
        expect(exact.text).toEndWith(`${indented(near)}\n  {`);
    });

    it("cuts a stored text one byte over the field bound, which the daemon never stores", async () => {
        const summary = pastedSummary(MAX_RENDER_FIELD_BYTES + 1);
        const result = await search(seedPasteAndFollower(summary), OBJECT_A);
        expect(result.text).not.toContain(indented(summary));
        const end = `… [truncated] (eidnara_memory get ${OBJECT_A} reads more of it)`;
        const kept = summary.slice(0, MAX_RENDER_FIELD_BYTES - Buffer.byteLength(end, "utf8"));
        expect(result.text).toEndWith(`\n${indented(kept)}${end}`);
    });
});
