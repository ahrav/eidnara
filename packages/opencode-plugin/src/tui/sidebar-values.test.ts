import { describe, expect, test } from "bun:test";
import { createLiveSessionState } from "../hooks/context/live-session-state";
import { buildSidebarSnapshot } from "../plugin/rpc-handlers";
import { KernelClient, readSearchMemorySnapshot } from "../shared/kernel-client";
import { FakeKernel, FakeKernelTransport } from "../shared/kernel-client-testing/fake-kernel";
import { NO_KEY } from "../shared/moved-address";
import { formatMemoryStatus, type SidebarSnapshot } from "../shared/rpc-types";
import { memoryRootRows, sidebarValues, summarizerState } from "./sidebar-values";

const snapshot = (moduleStatus: Record<string, unknown>) =>
    buildSidebarSnapshot(
        "ses-sidebar-values",
        process.cwd(),
        undefined,
        { state: { kind: "available" }, rows: [], knownAsOf: null },
        undefined,
        moduleStatus,
    );

describe("the sidebar's values", () => {
    test("say that nothing is known without an answer, and a zero only where one was counted", () => {
        expect(Object.values(sidebarValues(null))).toEqual(Array(4).fill("unknown"));
        expect(sidebarValues(snapshot({}))).toEqual({
            summarizer: "idle",
            segments: "0",
            memories: "0",
            status: "C:0 Q:0",
        });
    });

    test("count the memories only where a read did", () => {
        const counted = { ...snapshot({}), memoryCount: 4 };
        for (const [memoryState, memories] of [
            [null, "unknown"],
            ["", "unknown"],
            ["available", "4"],
            ["stale", "4 (stale)"],
            ["unavailable:no_required_consumer", "4 (unavailable:no_required_consumer)"],
            ["unavailable:daemon_absent", "unavailable:daemon_absent"],
            ["disabled", "disabled"],
        ] as const) {
            expect(sidebarValues({ ...counted, memoryState }).memories).toBe(memories);
        }
        for (const [memoryBySearchAlone, memories] of [
            [undefined, "4"],
            [1, "4, 1 by search alone"],
            [4, "4 by search alone"],
        ] as const) {
            const some = { ...counted, memoryBySearchAlone, memoryState: "available" };
            expect(sidebarValues(some).memories).toBe(memories);
        }
        const some = { ...counted, memoryBySearchAlone: 3, memoryTruncated: true };
        expect(sidebarValues({ ...some, memoryState: "stale" }).memories).toBe(
            "4+, 3+ by search alone (stale)",
        );
        expect(sidebarValues({ ...some, memoryState: "disabled" }).memories).toBe("disabled");
        const cut = { ...counted, memoryTruncated: true };
        const stale = { ...cut, memoryState: "stale" };
        expect(sidebarValues(stale).memories).toBe("4+ (stale)");
        expect(sidebarValues(cut).memories).toBe("4+");
    });

    test("say of which root the count is, and of which one the block where that is another", () => {
        const read = snapshot({});
        const count = { label: "Count of", root: "…/repo" };
        const block = { label: "Block of", root: "…/repo/api" };
        const one = { ...read, memoryRoot: count.root, blockRoot: undefined };
        expect(memoryRootRows(null)).toEqual([]);
        expect(memoryRootRows({ ...one, memoryRoot: undefined })).toEqual([]);
        expect(memoryRootRows(one)).toEqual([count]);
        expect(memoryRootRows({ ...one, blockRoot: block.root })).toEqual([count, block]);
    });

    test("name a summary that the daemon makes behind a turn", () => {
        const firing = { clock: "daemon_wall_ms", fired_at_ms: Date.now() - 1_000 };
        const status = { history_segment_count: 3, pending_drop_count: 2 };
        const running = { ...status, history_summarizer: { recent_firings: [firing] } };
        expect(sidebarValues(snapshot(running))).toMatchObject({
            summarizer: "comparting ⟳",
            status: "C:3 Q:2",
        });
    });

    test("say that the last try to summarize failed, but not while the next one runs", () => {
        const model_failures = [{ model: "openai/gpt-6", cause: "refused" }];
        const summarizer = (recent_firings: unknown[]) =>
            sidebarValues(snapshot({ history_summarizer: { model_failures, recent_firings } }))
                .summarizer;
        expect(summarizer([])).toBe("last try failed");
        const firing = { clock: "daemon_wall_ms", fired_at_ms: Date.now() - 1_000 };
        expect(summarizer([firing])).toBe("comparting ⟳");
    });

    test("say that there are no summaries where the daemon asks no model, tried or not", () => {
        const live = createLiveSessionState();
        live.unservedAddresses = () => ({ anthropic: NO_KEY });
        const untried = buildSidebarSnapshot(
            "ses-sidebar-keyless",
            process.cwd(),
            live,
            undefined,
            undefined,
            {},
        );
        expect(summarizerState(untried)).toEqual({ label: "no summaries", warns: true });
        expect(untried.summarizerNotice?.short).toContain("no key for anthropic");
    });

    test("raise no alarm where the last try to summarize gave way to a newer request", () => {
        const gaveWay = snapshot({ history_summarizer: { gave_way: true } });
        expect(gaveWay.summarizerNotice?.text).toContain("gave way to a newer request");
        expect(summarizerState(gaveWay)).toEqual({ label: "idle", warns: false });
    });

    test("leave open what the summarizer does in a remembered answer, whatever the last try gave", () => {
        const model_failures = [{ model: "openai/gpt-6", cause: "refused" }];
        const failed = snapshot({
            history_segment_count: 3,
            history_summarizer: { model_failures },
        });
        expect(summarizerState(failed)).toEqual({ label: "last try failed", warns: true });
        const remembered = { ...failed, history_summarizerRunning: undefined };
        expect(summarizerState(remembered)).toEqual({ label: "unknown", warns: false });
        expect(sidebarValues(remembered)).toMatchObject({ summarizer: "unknown", segments: "3" });
    });
});

describe("the_status_counts_stale_rules_apart", () => {
    test("in the one function behind the dialog of Pi, that of OpenCode and its sidebar", () => {
        const two = { count: 2, atLeast: false };
        const none = { count: 0, atLeast: false };
        for (const [counted, words] of [
            [{ memoryMarkedStale: two }, "4 (2 marked stale)"],
            [
                { memoryBySearchAlone: 1, memoryMarkedStale: two },
                "4, 1 by search alone (2 marked stale)",
            ],
            [{ memoryMarkedStale: none }, "4"],
            [{ memoryBySearchAlone: 1, memoryMarkedStale: none }, "4, 1 by search alone"],
            [
                {
                    memoryCount: 300,
                    memoryBySearchAlone: 288,
                    memoryMarkedStale: { count: 12, atLeast: true },
                },
                "300, 288 by search alone (at least 12 marked stale)",
            ],
            [
                {
                    memoryCount: 300,
                    memoryBySearchAlone: 300,
                    memoryMarkedStale: { count: 0, atLeast: true },
                },
                "300 by search alone (at least 0 marked stale)",
            ],
            [
                { memoryBySearchAlone: 2, memoryMarkedStale: null },
                "4, 2 by search alone (marked stale unknown)",
            ],
            // The rows that a truncated read leaves out can be stale too.
            [
                { memoryBySearchAlone: 1, memoryTruncated: true, memoryMarkedStale: two },
                "4+, 1+ by search alone (at least 2 marked stale)",
            ],
            [{ memoryTruncated: true, memoryMarkedStale: none }, "4+"],
        ] as const) {
            const of = (memoryState: string) =>
                formatMemoryStatus({ memoryCount: 4, ...counted, memoryState });
            expect(of("available")).toBe(words);
            // The projector's own word, that it lags, stays behind the user's.
            expect(of("stale")).toBe(`${words} (stale)`);
            expect(of("unavailable:daemon_absent")).toBe("unavailable:daemon_absent");
        }
    });

    /** The sidebar's words for `labeled` rows, of which those that `isStale` names, from the oldest on, are stale. */
    async function read(
        labeled: number,
        isStale: (n: number) => boolean,
        chain?: (ids: string[]) => unknown,
    ) {
        const kernel = new FakeKernel();
        const transport = new FakeKernelTransport(kernel);
        const seed = (object_id: string, more: object) =>
            kernel.seedDecision({
                object_id,
                decision_kind: "PROJECT_RULES",
                summary: "Use tabs.",
                ...more,
            });
        for (const n of [1, 2]) seed(`mem_block_${n}`, { labeled: false });
        // Labeled, and no memory: nobody asks about it.
        seed("mem_notes", { domain_id: "notes" });
        for (let n = 0; n < labeled; n += 1)
            seed(`mem_${n}`, { disposition: isStale(n) ? "stale" : "active" });
        const asked: string[][] = [];
        const budgets: (number | undefined)[] = [];
        const call = transport.call.bind(transport);
        transport.call = async (args) => {
            if (args.method !== "kernel.chain") return call(args);
            const { ids } = args.body as { ids: string[] };
            asked.push(ids);
            budgets.push(args.timeoutMs);
            await Bun.sleep(2);
            return chain?.(ids) ?? call(args);
        };
        const scope = { sessionId: "ses-stale", projectRoot: "/repo/project" };
        const client = new KernelClient({ transport, enabled: true, ...scope });
        const memory = await readSearchMemorySnapshot(client);
        const shown = buildSidebarSnapshot(scope.sessionId, process.cwd(), undefined, memory);
        // As it reaches the terminal.
        const sent = JSON.parse(JSON.stringify(shown)) as SidebarSnapshot;
        return { memories: sidebarValues(sent).memories, asked, budgets };
    }

    test("from what the daemon says of the labeled memories, 64 to a call and the newest 256 at most", async () => {
        expect(await read(0, () => true)).toMatchObject({ memories: "2", asked: [] });
        const few = await read(3, (n) => n < 2);
        expect(few).toMatchObject({
            memories: "5, 1 by search alone (2 marked stale)",
            asked: [["mem_2", "mem_1", "mem_0"]],
        });
        for (const [labeled, sizes] of [
            [64, [64]],
            [200, [64, 64, 64, 8]],
            [256, [64, 64, 64, 64]],
        ] as const) {
            const { memories, asked } = await read(labeled, (n) => n === 0);
            expect(asked.map((ids) => ids.length)).toEqual([...sizes]);
            expect(memories).toBe(
                `${labeled + 2}, ${labeled - 1} by search alone (1 marked stale)`,
            );
        }
        // Of 300, three of the 44 oldest are stale as well, and nobody asks about those.
        const many = await read(300, (n) => n < 3 || (n >= 44 && n < 56));
        expect(many.asked.map((ids) => ids.length)).toEqual([64, 64, 64, 64]);
        expect(many.asked.flat()).toEqual(
            Array.from({ length: 256 }, (_, at) => `mem_${299 - at}`),
        );
        // They go out in turn on one budget, since the terminal waits five seconds for a status.
        const [first = 0, ...rest] = many.budgets.map((budget) => budget ?? Number.NaN);
        expect(first).toBeLessThanOrEqual(2_000);
        for (const [at, budget] of rest.entries())
            expect(budget).toBeLessThan(([first, ...rest][at] as number) - 1);
        expect(many.memories).toBe("302, 288 by search alone (at least 12 marked stale)");
    });

    test("and says that it is unknown where one of the calls fails", async () => {
        const failed = { state: { kind: "unavailable", reason: "store_busy" } };
        const isLast = (ids: string[]) => ids.includes("mem_0");
        const { memories } = await read(
            100,
            (n) => n > 90,
            (ids) => (isLast(ids) ? failed : undefined),
        );
        expect(memories).toBe("102, 100 by search alone (marked stale unknown)");
    });
});
