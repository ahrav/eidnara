import { describe, expect, test } from "bun:test";
import { readFileSync } from "node:fs";
import { join } from "node:path";
import { isAvailable, KernelClient } from "./kernel-client";
import { renderAntiMemoryContent } from "./kernel-client/anti-memory";
import { FakeKernel, FakeKernelTransport } from "./kernel-client-testing/fake-kernel";
import { MEMORY_EXTRACTION_WAITS_NOTICE } from "./memory-capture";
import {
    BLOCK_CATEGORIES,
    parseMemoryListArgs,
    projectMemoryReach,
    renderMemoryList,
} from "./memory-list";
import { parseMemoryMarkArgs } from "./memory-mark-command";

const PROJECT = "/repo/project";

const id = (n: number) => `mem_${n.toString(16).padStart(32, "0")}`;

type ListInput = Parameters<typeof renderMemoryList>[0];

function harness(enabled = true) {
    const kernel = new FakeKernel();
    const transport = new FakeKernelTransport(kernel);
    const client = new KernelClient({
        transport,
        enabled,
        sessionId: "ses-list",
        projectRoot: PROJECT,
    });
    /** A row memory capture wrote; `labeled: false` is one the daemon may put in the block. */
    const capture = (n: number, summary: string, labeled: boolean, rationale: object = {}) =>
        kernel.seedDecision({
            object_id: id(n),
            decision_kind: "PROJECT_RULES",
            summary,
            labeled,
            rationale: JSON.stringify({ source: "memory_capture", session: "s1", ...rationale }),
            source_id: "memory_capture",
        });
    const answer = async (args = "", memoryNotice?: string, more: Partial<ListInput> = {}) => {
        const request = parseMemoryListArgs(args);
        if (!request) throw new Error(`not a list: ${args}`);
        const input = { client, projectRoot: PROJECT, request, memoryNotice, ...more };
        return renderMemoryList(input);
    };
    const list = async (...asked: Parameters<typeof answer>) =>
        (await answer(...asked))?.text ?? "cancelled";
    return { kernel, transport, client, capture, answer, list };
}

/**
 * The `entity` term of the principal `alice`, as the worked example of `docs/host-wire-protocol.md` gives it. The
 * daemon serves a row that alice alone reads under the project's scope id with this term behind it.
 */
const ALICE_TERM = "principal:87e9eb5ef64cbb861e3b6fdc4ccbc203a68960f1c4335dc2bbbed534c7a63fc5";

/** The client of a route that names alice: `hers` are served under her scope, every other row under the project's. */
function asAlice(client: KernelClient, hers: readonly string[]): KernelClient {
    const named: KernelClient = Object.create(client);
    named.read = async (...args) => {
        const read = await client.read(...args);
        if (!isAvailable(read)) return read;
        const rows = read.rows.map((row) =>
            hers.includes(row.object.object_id)
                ? { ...row, scope_id: `${row.scope_id}:${ALICE_TERM}` }
                : row,
        );
        return { ...read, rows };
    };
    return named;
}

/** The listed ids, in order. */
const ids = (page: string) => [...page.matchAll(/^- (\S+)$/gm)].map((match) => match[1]);

describe("parseMemoryListArgs", () => {
    test("reads the bare command, a page and words, and leaves the mark form alone", () => {
        expect(parseMemoryListArgs("  ")).toEqual({ page: 1, words: [] });
        expect(parseMemoryListArgs("list")).toEqual({ page: 1, words: [] });
        expect(parseMemoryListArgs("list 3")).toEqual({ page: 3, words: [] });
        expect(parseMemoryListArgs("List Tabs 3")).toEqual({ page: 1, words: ["tabs", "3"] });
        // A page is one number alone, and a word said twice is looked for once.
        expect(parseMemoryListArgs("list 2 2")).toEqual({ page: 1, words: ["2"] });
        expect(parseMemoryListArgs("list Tabs in tabs")).toEqual({
            page: 1,
            words: ["tabs", "in"],
        });
        expect(parseMemoryListArgs("mark_stale mem_1")).toBeUndefined();
        expect(parseMemoryListArgs("lists")).toBeUndefined();
    });
});

describe("projectMemoryReach", () => {
    // A mark that named no reach, or named one for her own memory as well, would pass every test of the mark's answers.
    test("names the reach of a mark on the project's memory, for a session that names a person alone", async () => {
        const h = harness();
        h.capture(1, "User stated: Pin the toolchain to version seven.", false);
        h.capture(2, "User stated: Indent with tabs.", false);
        const client = asAlice(h.client, [id(2)]);
        const asked = (objectId: string, principal: string | undefined) =>
            projectMemoryReach({ client, objectId, principal });

        expect(await asked(id(1), "alice")).toBe(
            'This memory is kept for the project and not under the name "alice": a mark on it holds for every session of this project, whatever name it has.',
        );
        expect(await asked(id(2), "alice")).toBeUndefined();
        // A memory that the read does not serve, as behind a rejection, has no line.
        expect(await asked(id(9), "alice")).toBeUndefined();
        // A session under no name asks the daemon nothing.
        const before = h.transport.calls.length;
        expect(await asked(id(1), undefined)).toBeUndefined();
        expect(h.transport.calls.length).toBe(before);
    });
});

describe("renderMemoryList", () => {
    test("lists what can enter the block first, newest first, each with its id and state", async () => {
        const h = harness();
        h.capture(1, "User stated: Always run clippy.", false);
        h.capture(2, "User stated: Port the billing tests.", false, { lifetime: "current_work" });
        h.capture(3, "User stated: Fix the importer.", true, {
            lifetime: "current_work",
            ended_by: { memory: id(1), session: "s2" },
        });
        h.capture(4, "User stated: Cut releases on Thursdays.", true, {
            changed_by: { effect: "replaced", session: "s2", message: "m2" },
        });

        expect(await h.list()).toBe(
            [
                "4 memories of /repo/project, page 1 of 1.",
                "",
                `- ${id(2)}`,
                "  block, open work: User stated: Port the billing tests.",
                `- ${id(1)}`,
                "  block: User stated: Always run clippy.",
                `- ${id(4)}`,
                "  not in block, replaced: User stated: Cut releases on Thursdays.",
                `- ${id(3)}`,
                "  not in block, ended: User stated: Fix the importer.",
                "",
                '"block": the agent can be given it when your next session here starts, while memory.auto_inject.enabled is on.',
                "Find one by words of its text or by its id:",
                "/eidnara-memory-mark list WORDS",
                "Take one out of the block. You confirm it first, and it stays listed here:",
                "/eidnara-memory-mark mark_stale ID",
            ].join("\n"),
        );
    });

    // A list that printed every row alike, or called the project's row hers, would pass every test above: a person
    // who names herself could not tell which rows a mark of hers changes for everybody.
    test("says whose each row is in a session that names its person, and how many are kept under the name", async () => {
        const h = harness();
        h.capture(1, "User stated: Pin the toolchain to version seven.", false);
        h.capture(2, "User stated: Indent with tabs.", false);
        h.capture(3, "Deploy on Fridays only.", true);
        h.capture(4, "User stated: Wrap lines at 80 columns.", false);
        const client = asAlice(h.client, [id(2), id(4)]);

        expect(await h.list("", undefined, { client, principal: "alice" })).toBe(
            [
                "4 memories of /repo/project, page 1 of 1.",
                'This session reads as "alice": 2 of them are kept under that name, 2 for the project.',
                "",
                `- ${id(4)}`,
                "  block, yours: User stated: Wrap lines at 80 columns.",
                `- ${id(2)}`,
                "  block, yours: User stated: Indent with tabs.",
                `- ${id(1)}`,
                "  block, the project's: User stated: Pin the toolchain to version seven.",
                `- ${id(3)}`,
                "  not in block, the project's: Deploy on Fridays only.",
                "",
                '"block": the agent can be given it when your next session here starts, while memory.auto_inject.enabled is on.',
                '"yours": kept under the name "alice", for the sessions of this project that name it. A mark changes it for them alone.',
                '"the project\'s": kept for every session of this project, whatever name it has. A mark changes it for all of them.',
                "Find one by words of its text or by its id:",
                "/eidnara-memory-mark list WORDS",
                "Take one out of the block. You confirm it first, and it stays listed here:",
                "/eidnara-memory-mark mark_stale ID",
            ].join("\n"),
        );
        // The count is of all that is stored for her, and a page of words keeps the marks.
        expect(await h.list("list tabs", undefined, { client, principal: "alice" })).toContain(
            `- ${id(2)}\n  block, yours: User stated: Indent with tabs.`,
        );
        // A session under no name is given the project's rows alone, and its list says nothing of names.
        const plain = await h.list();
        expect(plain).not.toContain("yours");
        expect(plain).not.toContain("This session reads as");
    });

    test("counts as block kinds the ones the daemon renders, and says so on their lines", async () => {
        const rust = readFileSync(
            join(import.meta.dir, "../../../../crates/daemon/src/memory_render.rs"),
            "utf8",
        );
        const list = rust.match(
            /const POSITIVE_MEMORY_CATEGORIES: \[&str; (\d+)\] = \[([^\]]*)\];/,
        );
        if (!list) throw new Error("POSITIVE_MEMORY_CATEGORIES not found in memory_render.rs");
        const kinds = [...(list[2] ?? "").matchAll(/"([A-Z_]+)"/g)].map((match) => match[1] ?? "");
        expect(kinds).toHaveLength(Number(list[1]));
        expect([...BLOCK_CATEGORIES].sort()).toEqual(kinds.sort());
        const h = harness();
        for (const [n, decision_kind] of [...kinds, "PASTED_TEXT"].entries())
            h.kernel.seedDecision({
                object_id: id(n),
                decision_kind,
                summary: `Of ${decision_kind}.`,
                labeled: false,
            });
        const page = await h.list("", undefined, { pageRows: kinds.length + 1 });
        for (const kind of kinds) expect(page).toContain(`  block: Of ${kind}.`);
        expect(page).toContain("  not in block: Of PASTED_TEXT.");
        // It is the newest and unlabeled, and still stands behind every row that can enter the block.
        expect(ids(page)).toEqual([...[...kinds.keys()].reverse(), kinds.length].map(id));
    });

    test("keeps a visible normal row of a kind the block does not render out of its rows", async () => {
        const h = harness();
        h.kernel.seedDecision({
            object_id: id(1),
            decision_kind: "PASTED_TEXT",
            summary: "From a user message: The build fails.",
            labeled: false,
        });
        expect(await h.list()).toContain("  not in block: From a user message: The build fails.");
    });

    test("keeps sensitive rows and rejected approaches out of the block's rows", async () => {
        const h = harness();
        h.kernel.seedDecision({
            object_id: id(1),
            decision_kind: "PROJECT_RULES",
            summary: "Sensitive.",
            labeled: false,
            sensitivity: "sensitive",
        });
        h.kernel.seedDecision({
            object_id: id(2),
            decision_kind: "REJECTED_APPROACH",
            summary: renderAntiMemoryContent({
                trigger: "a slow build",
                rejectedStrategy: "Vendor the toolchain",
                rejectionReason: "it drifts",
            }),
            labeled: false,
        });
        const page = await h.list();
        expect(page).toContain("  not in block: Sensitive.");
        expect(page).toContain("  not in block: Rejected approach: Vendor the toolchain");
    });

    test("marks a contested statement only while the observation is served", async () => {
        const h = harness();
        h.capture(1, "Assistant reported: The limit is 500.", true);
        h.capture(2, "User stated: The limit is 300.", false, {
            contested_by: { memory: id(1), stated_seq: 1 },
        });
        h.capture(3, "User stated: The port is 80.", false, {
            contested_by: { memory: id(9), stated_seq: 1 },
        });
        const page = await h.list();
        expect(page).toContain("  block, contested: User stated: The limit is 300.");
        expect(page).toContain("  block: User stated: The port is 80.");
        const way = '\n"contested": another stored statement says otherwise. To settle it,';
        expect(page).toContain(way);
        expect(await h.list("list port")).not.toContain('"contested"');
    });

    for (const [what, unread] of [
        ["reads the observation of its own snapshot", false],
        ["says that a statement may be contested when the observation cannot be read", true],
    ] as const) {
        test(`a page that leaves out what contests a statement ${what}`, async () => {
            const h = harness();
            h.capture(1, "Assistant reported: The limit is 500.", true);
            h.capture(2, "User stated: The limit is 300.", false, {
                contested_by: { memory: id(1), stated_seq: 1 },
            });
            h.kernel.readRowCap = 1;
            const asked: Array<[ids: unknown, asOf: unknown]> = [];
            const call = h.transport.call.bind(h.transport);
            h.transport.call = async (request) => {
                const body = request.body as { object_ids?: string[]; as_of?: number | null };
                asked.push([body.object_ids, body.as_of ?? null]);
                if (unread && body.object_ids)
                    return { state: { kind: "unavailable", reason: "store_unavailable" } };
                const reply = await call(request);
                // Another session writes between the two reads.
                if (!body.object_ids) h.capture(3, "User stated: Use tabs.", false);
                return reply;
            };
            const snapshot = h.kernel.tip;
            const label = unread ? "may be contested" : "contested";
            expect((await h.list()).split("\n")).toContain(
                `  block, ${label}: User stated: The limit is 300.`,
            );
            expect(asked).toEqual([
                [undefined, null],
                [[id(1)], snapshot],
            ]);
        });
    }

    test("pages by five in the order of their commits, names the next page, and shows the last for one past it", async () => {
        const h = harness();
        // Ids say nothing of the order: the newest of these twelve is 5. One commit stores 2 and 9, which meet
        // at the end of the first page, and then the lesser id comes first.
        const committed = [3, 11, 7, 1, 12, 4, 2, 9, 10, 6, 8, 5];
        for (const n of committed) h.capture(n, `User stated: Rule ${n}.`, false);
        const [two, nine] = [2, 9].map((n) => h.kernel.objects.get(id(n)));
        if (two && nine) nine.created_commit_seq = two.created_commit_seq;
        const newest = [5, 8, 6, 10, 2, 9, 4, 12, 1, 7, 11, 3].map(id);
        const first = await h.list();
        expect(first).toContain("12 memories of /repo/project, page 1 of 3.\n");
        expect(first).toContain("\nNext page:\n/eidnara-memory-mark list 2\n");
        expect(ids(first)).toEqual(newest.slice(0, 5));
        expect(ids(await h.list("list 2"))).toEqual(newest.slice(5, 10));
        const last = await h.list("list 99");
        expect(last).toContain("page 3 of 3.\n");
        expect(last).not.toContain("Next page");
        expect(ids(last)).toEqual(newest.slice(10));
        expect(ids(await h.list("list 0"))).toEqual(ids(first));
    });

    test("finds rows by every word of their text or by id, and not by the rationale", async () => {
        const h = harness();
        // Ids say nothing of the order, and a newer row has none of the words.
        const committed = [4, 1, 6, 3, 2, 5];
        for (const n of committed) h.capture(n, `User stated: Use tabs (${n}).`, false);
        h.capture(7, "User stated: Use spaces in YAML.", false);

        const yaml = await h.list("list use yaml");
        expect(yaml).toContain('1 of 7 memories of /repo/project with "use yaml".\n');
        expect(ids(yaml)).toEqual([id(7)]);
        expect(ids(await h.list(`list ${id(3)}`))).toEqual([id(3)]);
        const tabs = await h.list("list tabs");
        expect(ids(tabs)).toEqual([5, 2, 3, 6, 1].map(id));
        expect(tabs).toContain(
            '6 of 7 memories of /repo/project with "tabs". The first 5 are listed; add a word to narrow them.',
        );
        // Every capture row's rationale holds "session" and "memory_capture".
        for (const word of ["session", "memory_capture"]) {
            expect(await h.list(`list ${word}`)).toBe(
                `No memory of /repo/project has "${word}". A rejected memory is not listed.`,
            );
        }
    });

    test("looks for words in what a rejected approach's line shows, and not in its stored field names", async () => {
        const h = harness();
        h.kernel.seedDecision({
            object_id: id(1),
            decision_kind: "REJECTED_APPROACH",
            summary: renderAntiMemoryContent({
                trigger: "a slow build",
                rejectedStrategy: "Vendor the toolchain",
                rejectionReason: "it drifts",
            }),
        });
        expect(ids(await h.list("list vendor"))).toEqual([id(1)]);
        for (const word of ["trigger", "reason", "drifts"])
            expect(await h.list(`list ${word}`)).toStartWith("No memory of ");
    });

    test("lists every id in a form the mark form takes back", async () => {
        const h = harness();
        const stored = ["my rule", "-dash", "42", "id:x", "mem_1"];
        for (const object_id of stored)
            h.kernel.seedDecision({ object_id, decision_kind: "PROJECT_RULES", summary: "Rule." });
        const listed = ids(await h.list());
        expect(listed).toHaveLength(stored.length);
        const taken = listed.map((word) => parseMemoryMarkArgs(`mark_stale ${word}`));
        expect(taken.map((parsed) => parsed.ok && parsed.args.objectId).sort()).toEqual(
            stored.sort(),
        );
        for (const word of listed) expect(ids(await h.list(`list ${word}`))).toEqual([word]);
    });

    test("finds an id as it is stored and as it is listed, and pages for a number that stands alone", async () => {
        const h = harness();
        const seed = (object_id: string, summary: string) =>
            h.kernel.seedDecision({ object_id, decision_kind: "PROJECT_RULES", summary });
        for (const object_id of ["café", "id:rule", "42"]) seed(object_id, "Always run clippy.");
        for (let n = 1; n <= 5; n += 1) seed(`mem_${n}`, "Use tabs.");
        for (const [word, listed] of [
            ["café", "--id=caf%C3%A9"],
            ["--id=caf%C3%A9", "--id=caf%C3%A9"],
            ["id:rule", "id:rule"],
            ["--id=42", "--id=42"],
            ["42 clippy", "--id=42"],
        ] as const)
            expect(ids(await h.list(`list ${word}`))).toEqual([listed]);
        expect(await h.list("list 42")).toContain("page 2 of 2.\n");
    });

    test("does not list a store whose reply holds an id with half of a surrogate pair", async () => {
        const h = harness();
        h.capture(1, "User stated: Always run clippy.", false);
        h.kernel.seedDecision({
            object_id: "a\ud83db",
            decision_kind: "PROJECT_RULES",
            summary: "Rule.",
        });
        expect(await h.list()).toContain("(invalid:unrecognized_state)");
    });

    test("asks the daemon nothing more once its signal ends, between two reads and inside one", async () => {
        const h = harness();
        h.capture(1, "Assistant reported: The limit is 500.", true);
        h.capture(2, "Assistant reported: The port is 80.", true);
        const contest = (n: number) => ({ contested_by: { memory: id(n), stated_seq: 1 } });
        h.capture(3, "User stated: The limit is 300.", false, contest(1));
        h.capture(4, "User stated: The port is 90.", false, contest(2));
        h.kernel.readRowCap = 2;
        // Two contesting memories do not fit in one reply, so each is asked for by itself.
        h.kernel.filteredReadRowCap = 1;
        const reply = h.transport.call.bind(h.transport);
        /** The reads of a list whose signal ends while the read of this number is answered. */
        const reads = async (endsAt: number) => {
            const lifetime = new AbortController();
            const before = h.transport.calls.length;
            h.transport.call = async (args) => {
                const answer = await reply(args);
                if (h.transport.calls.length - before === endsAt) lifetime.abort();
                return answer;
            };
            const page = await h.list("", undefined, { signal: lifetime.signal });
            return [page.split("\n")[0], h.transport.calls.length - before];
        };
        expect(await reads(1)).toEqual(["cancelled", 1]);
        expect(await reads(2)).toEqual(["cancelled", 2]);
        expect(await reads(0)).toEqual([expect.stringContaining("2+ memories of "), 4]);
    });

    test("shows a long text of several lines as one short line", async () => {
        const h = harness();
        const text = `User stated: First line.\n\nSecond\u001b[31m line. ${"word ".repeat(80)}`;
        h.capture(1, text, false);
        const row = (await h.list()).split("\n").find((line) => line.startsWith("  block")) ?? "";
        expect(row).toStartWith("  block: User stated: First line. Second\\u001b[31m line. word");
        expect(row).toEndWith("…");
        expect(row.length).toBeLessThanOrEqual("  block: ".length + 91);
    });

    test("tells the user of an empty project what to do next", async () => {
        const h = harness();
        expect(await h.list("", MEMORY_EXTRACTION_WAITS_NOTICE)).toStartWith(
            `/repo/project has no memory to list. A rejected memory is not listed.\n${MEMORY_EXTRACTION_WAITS_NOTICE}\nTo store a rule, state it as a plain sentence`,
        );
        expect(await h.list()).toStartWith(
            "/repo/project has no memory to list. A rejected memory is not listed.\nTo store a rule, state it as a plain sentence",
        );
    });

    test("does not call a project empty when a cut read holds rows of other kinds alone", async () => {
        const h = harness();
        h.capture(1, "User stated: Always run clippy.", false);
        h.kernel.seedDecision({
            object_id: "adr_1",
            decision_kind: "adr_accepted",
            summary: "Approved by the user.",
            domain_id: "decisions",
        });
        h.kernel.readRowCap = 1;
        expect(await h.list("", MEMORY_EXTRACTION_WAITS_NOTICE)).toBe(
            "The newest rows of /repo/project hold no memory. Older rows were not read, so there may be one.",
        );
        expect(await h.list("list clippy")).toBe(
            'The newest rows of /repo/project hold no memory with "clippy". Older rows were not read, so there may be one.',
        );
    });

    test("says that older memories were not read when the daemon cut the read", async () => {
        const h = harness();
        h.capture(1, "User stated: Always run clippy.", false);
        h.kernel.readTruncated = true;
        expect(await h.list()).toContain(
            "1+ memories of /repo/project, page 1 of 1. Older ones were not read.",
        );
        expect(await h.list("list tabs")).toBe(
            'The newest rows of /repo/project hold no memory with "tabs". Older rows were not read, so there may be one.',
        );
    });

    test("answers with the state when memory is off or the daemon is away", async () => {
        const off = harness(false);
        off.capture(1, "User stated: Always run clippy.", false);
        const title = "Eidnara Memory: Unavailable";
        expect(await off.answer()).toEqual({
            title,
            text: "Memory is disabled by configuration (memory.enabled = false). (disabled)",
        });
        const away = harness();
        away.transport.fileExists = false;
        expect(await away.answer()).toEqual({
            title,
            text: "Memory is unavailable because the daemon is not running. (unavailable:daemon_absent)",
        });
        // An empty list was read, so its heading says nothing of a failure.
        expect((await harness().answer())?.title).toBe("Eidnara Memory");
    });

    test("lists the stored rows while the search index lags", async () => {
        const h = harness();
        h.capture(1, "User stated: Always run clippy.", false);
        h.kernel.gatedSurfaceStates.set("explicit_search", {
            kind: "stale",
            lag_positions: 4,
            oldest_unconsumed_age_ms: 61_000,
        });
        expect(ids(await h.list())).toEqual([id(1)]);
    });
});
