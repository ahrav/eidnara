import { describe, expect, test } from "bun:test";
import { createLiveSessionState } from "../hooks/context/live-session-state";
import { buildSidebarSnapshot } from "../plugin/rpc-handlers";
import { NO_KEY } from "../shared/moved-address";
import { UPDATED_SENTENCE } from "../testing/updated-package";
import { memoryRootRows, offRow, sidebarValues, summarizerState } from "./sidebar-values";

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

    test("give way to one row where the session has to be opened again, and there alone", () => {
        expect(offRow(UPDATED_SENTENCE)).toBe("Eidnara is off: close and open this harness again");
        for (const answer of [null, snapshot({}), "another text"])
            expect(offRow(answer)).toBeUndefined();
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
