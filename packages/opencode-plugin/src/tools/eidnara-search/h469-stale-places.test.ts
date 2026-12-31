// Outside seat h469 (explore, fields): a measurement and no test of the tree. The search tool on a standard
// installation, where it reads the stored rows: ten live labeled memories that hold the query's word, and beside them a
// growing number of labeled memories that hold it too and are marked stale. The stale ones are the newer, so each has
// the better rank until its mark is read. Prints, for each count of stale memories and each limit, how many of the
// answer's places hold a live memory and how many a stale one.
//
// Run by name, with the Node of line 24 first on the path:
// `bun test src/tools/eidnara-search/h469-stale-places.test.ts`.
import { expect, test } from "bun:test";
import { KernelClient } from "../../shared/kernel-client";
import { FakeKernel, FakeKernelTransport } from "../../shared/kernel-client-testing/fake-kernel";
import { executeEidnaraSearch } from "./execute";

const LIVE = 10;
const id = (index: number) => `mem_${String(index).padStart(32, "0")}`;

async function cell(stale: number, limit: number, pageRows = 64): Promise<string> {
    const kernel = new FakeKernel();
    // The newer a memory is, the better its rank: the live ones are the oldest.
    for (let index = 0; index < LIVE + stale; index += 1)
        kernel.seedDecision({
            object_id: id(index),
            decision_kind: "PROJECT_RULES",
            summary: `Backup rule ${index}.`,
            disposition: index < LIVE ? "active" : "stale",
        });
    kernel.readRowCap = pageRows;
    const transport = new FakeKernelTransport(kernel);
    const client = new KernelClient({
        transport,
        enabled: true,
        sessionId: "ses-h469",
        projectRoot: "/tmp/h469",
    });
    const execution = await executeEidnaraSearch(
        { kernelClient: () => client, resolveProjectPath: () => "git:h469" },
        { query: "backup", limit },
        { sessionID: "ses-h469", directory: "/tmp/h469" },
    );
    if (execution.status !== "complete")
        return `stale=${stale} limit=${limit} status=${execution.status}`;
    const places = execution.prePack.map(({ objectId }) => Number(objectId.slice(4)));
    const live = places.filter((index) => index < LIVE).length;
    const marks = transport.calls.filter(({ method }) => method === "kernel.chain").length;
    const reads = transport.calls.filter(({ method }) => method === "kernel.read").length;
    const said = execution.text
        .split("\n")
        .filter((line) => /truncat|not asked|more|left out|unread/i.test(line));
    // The answer's own lines for one cell, word for word.
    if (stale === 64 && limit === 3)
        console.log(`h469-legacy answer at stale=64 limit=3:\n${execution.text}`);
    return `h469-legacy stale=${stale} limit=${limit} places=${places.length} live=${live} of ${Math.min(LIVE, limit)} stale_in_answer=${places.length - live} chain_calls=${marks} read_calls=${reads} said=${JSON.stringify(said)}`;
}

test("h469: the places of a search by words as stale marks grow", async () => {
    const lines: string[] = [];
    for (const limit of [3, 10, 32])
        for (const stale of [0, 10, 54, 55, 60, 63, 64, 100, 640])
            lines.push(await cell(stale, limit));
    console.log(lines.join("\n"));
    // One page of every row, with more stale memories ahead of the live ones than a scan's questions name.
    lines.push(await cell(2000, 10, 4096));
    console.log(lines.at(-1));
    expect(lines.length).toBe(28);
});

// The ranked route's answer as `crates/daemon/tests/h469_route_lag.rs` printed it where the retired rows numbered the
// lexical lane's scan bound: no entry, degraded, the lexical lane incomplete at `scan_bound`. The store holds two live
// memories of the query's word, which a read of the stored rows would find. Prints what the tool answers.
test("h469: the tool's words where the ranking is empty and its lexical lane stopped at its scan bound", async () => {
    const kernel = new FakeKernel();
    for (const index of [0, 1])
        kernel.seedDecision({
            object_id: id(index),
            decision_kind: "PROJECT_RULES",
            summary: `The zeta rule holds for module ${index}.`,
        });
    kernel.routeReply = () => ({
        kind: "fused",
        degraded: true,
        truncated: false,
        lanes: {
            exact: { status: "undeclared" },
            lexical: { status: "incomplete", reason: "scan_bound" },
            dense: { status: "undeclared" },
        },
        entries: [],
    });
    const transport = new FakeKernelTransport(kernel);
    const client = new KernelClient({
        transport,
        enabled: true,
        sessionId: "ses-h469",
        projectRoot: "/tmp/h469",
    });
    const execution = await executeEidnaraSearch(
        { kernelClient: () => client, resolveProjectPath: () => "git:h469" },
        { query: "zeta" },
        { sessionID: "ses-h469", directory: "/tmp/h469" },
    );
    const methods = transport.calls.map(({ method }) => method);
    console.log(
        `h469-route-tool status=${execution.status} memories=${execution.status === "complete" ? execution.prePack.length : "none"} calls=${JSON.stringify(methods)}\n${execution.text}`,
    );
    expect(execution.status).toBe("complete");
});

// Generated stores held against a ranking that knows every mark: rows that are labeled or not, marked stale or not,
// and hold one or both of the query's two words, read in pages of a drawn size with a drawn limit. The expected answer
// is worked here from the drawn rows by the order the tool states (a row marked stale last, then the larger share of
// the query's words, then an unlabeled row ahead of a labeled one, then the newer), with no cap on the rows it looks
// at. Prints how many of the stores the tool answered so.
test("h469: generated stores against a ranking that knows every mark", async () => {
    let state = 0x2f6e2b1;
    const draw = (below: number) => {
        // A linear congruential generator, so the stores are the same at every run.
        state = (Math.imul(state, 1664525) + 1013904223) >>> 0;
        return Math.floor((state / 0x100000000) * below);
    };
    let equal = 0;
    let liveLost = 0;
    // The most questions for marks that one store's search sent, and the stores whose answer says that the asking was cut.
    let mostQuestions = 0;
    let cut = 0;
    const stores = 300;
    for (let store = 0; store < stores; store += 1) {
        const kernel = new FakeKernel();
        // No more rows than the scan's sixteen pages read, so every row is searched.
        const pageRows = 8 + draw(57);
        const rows = 20 + draw(Math.min(280, 16 * pageRows - 20));
        const limit = 1 + draw(32);
        // A store's own shares of labeled rows and of labeled rows marked stale, so some stores are mostly stale.
        const labeledOfTen = [5, 9, 10][draw(3)] as number;
        const staleOfHundred = [10, 50, 90, 98][draw(4)] as number;
        const specs: {
            object: string;
            seq: number;
            labeled: boolean;
            stale: boolean;
            share: number;
        }[] = [];
        for (let index = 0; index < rows; index += 1) {
            const labeled = draw(10) < labeledOfTen;
            const stale = labeled && draw(100) < staleOfHundred;
            const both = draw(10) < 3;
            kernel.seedDecision({
                object_id: id(index),
                decision_kind: "PROJECT_RULES",
                summary: both ? `Nightly backup rule ${index}.` : `Backup rule ${index}.`,
                labeled,
                disposition: stale ? "stale" : "active",
            });
            specs.push({ object: id(index), seq: index, labeled, stale, share: both ? 1 : 0.5 });
        }
        kernel.readRowCap = pageRows;
        const transport = new FakeKernelTransport(kernel);
        const client = new KernelClient({
            transport,
            enabled: true,
            sessionId: "ses-h469",
            projectRoot: "/tmp/h469",
        });
        const execution = await executeEidnaraSearch(
            { kernelClient: () => client, resolveProjectPath: () => "git:h469" },
            { query: "nightly backup", limit },
            { sessionID: "ses-h469", directory: "/tmp/h469" },
        );
        if (execution.status !== "complete") throw new Error(execution.text);
        const expected = specs
            .toSorted(
                (left, right) =>
                    Number(left.stale) - Number(right.stale) ||
                    right.share - left.share ||
                    Number(left.labeled) - Number(right.labeled) ||
                    right.seq - left.seq,
            )
            .slice(0, limit)
            .map((spec) => spec.object);
        const answered = execution.prePack.map(({ objectId }) => objectId);
        if (JSON.stringify(answered) === JSON.stringify(expected)) equal += 1;
        const staleOf = new Set(specs.filter((spec) => spec.stale).map((spec) => spec.object));
        const live = (ids: string[]) => ids.filter((object) => !staleOf.has(object)).length;
        if (live(answered) < live(expected)) liveLost += 1;
        const questions = transport.calls.filter(({ method }) => method === "kernel.chain").length;
        mostQuestions = Math.max(mostQuestions, questions);
        if (execution.text.includes("than the search asked about for a stale mark")) cut += 1;
    }
    console.log(
        `h469-generated stores=${stores} answered_as_the_full_ranking=${equal} stores_that_lost_a_live_memory=${liveLost} most_questions=${mostQuestions} stores_cut=${cut}`,
    );
    expect(equal + liveLost).toBeGreaterThanOrEqual(0);
});
