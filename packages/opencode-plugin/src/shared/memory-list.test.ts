import { describe, expect, mock, spyOn, test } from "bun:test";
import { mkdtempSync, readFileSync, realpathSync, rmSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { EidnaraConfigSchema } from "../config/schema/eidnara";
import {
    checkoutTree,
    OWN_PROJECT_SENTENCE,
    youngCheckoutSentence,
} from "../testing/checkout-tree";
import { gitEntryReads } from "../testing/git-entry-reads";
import {
    CONTEST_EXCERPT_CHARS,
    contestMemoryId,
} from "../tools/eidnara-search/kernel-memory-search";
import { KernelClient } from "./kernel-client";
import { ANTI_MEMORY_CATEGORY, renderAntiMemoryContent } from "./kernel-client/anti-memory";
import { FakeKernel, FakeKernelTransport } from "./kernel-client-testing/fake-kernel";
import { MEMORY_EXTRACTION_WAITS_NOTICE } from "./memory-capture";
import {
    BLOCK_CATEGORIES,
    countMemories,
    listedMemory,
    MEMORY_LIST_UNAVAILABLE_TITLE,
    parseMemoryListArgs,
    renderMemoryList,
} from "./memory-list";
import { parseMemoryMarkArgs } from "./memory-mark-command";

const PROJECT = "/repo/project";

const id = (n: number) => `mem_${n.toString(16).padStart(32, "0")}`;

/** The plugin reads memory as on here, so the daemon's own reading is a possibility and no file is named. */
const DAEMON_MAY_READ_OFF =
    "The daemon may read memory as off for this project. Its log names your own configuration file at its start and at each change of whether that file turns memory off, and warns of a file that it could not read whole.";

/** The search's quoting cuts a text, so one text of quotation marks and backslashes is its own quoted form. */
function quotedAsItself(): string {
    let start = "";
    for (let n = 0; n < 10; n++) start = JSON.stringify(start).slice(0, CONTEST_EXCERPT_CHARS);
    return JSON.stringify(`${start}…`);
}

/** A record of a change with every member that the daemon writes beside the memory's id. */
const WHOLE_CHANGE = { effect: "replaced", session: "s2", message: "m2" };

const CANNOT_TELL = "Whether each of these finds room in the block cannot be told now.";
const BUDGET =
    "The block holds up to `memory.injection_budget_tokens` (4,000 tokens by default); where more rules can enter than fit, some are left out, the older ones first as a rule";

type ListInput = Parameters<typeof renderMemoryList>[0];

function harness(enabled = true, projectRoot = PROJECT) {
    const kernel = new FakeKernel();
    const transport = new FakeKernelTransport(kernel);
    // Its clock stands still, so each budget is whole.
    const clock = () => 0;
    const scope = { sessionId: "ses-list", projectRoot };
    const client = new KernelClient({ transport, enabled, clock, ...scope });
    /** A row memory capture wrote; `labeled: false` is one the daemon may put in the block. */
    const capture = (n: number, summary: string, labeled: boolean, rationale: object = {}) =>
        kernel.seedDecision({
            object_id: id(n),
            projectRoot,
            decision_kind: "PROJECT_RULES",
            summary,
            labeled,
            rationale: JSON.stringify({ source: "memory_capture", session: "s1", ...rationale }),
            source_id: "memory_capture",
        });
    const byTool = (n: number, summary: string, labeled = true, decision_kind = "PROJECT_RULES") =>
        kernel.seedDecision({
            object_id: id(n),
            projectRoot,
            decision_kind,
            summary,
            labeled,
            source_id: "eidnara_memory",
        });
    const answer = async (args = "", memoryNotice?: string, more: Partial<ListInput> = {}) => {
        const request = parseMemoryListArgs(args);
        if (!request) throw new Error(`not a list: ${args}`);
        const input = { client, projectRoot, request, memoryNotice, ...more };
        return renderMemoryList(input);
    };
    const list = async (...asked: Parameters<typeof answer>) =>
        (await answer(...asked))?.text ?? "cancelled";
    return { kernel, transport, client, capture, byTool, answer, list };
}

describe("countMemories", () => {
    test("counts apart what no new session begins with, as the list marks it", async () => {
        const { kernel, capture, list } = harness();
        const counts = (begins = true, stale?: string[]) =>
            countMemories(
                {
                    ...kernel.snapshot("explicit_search"),
                    ...(stale && { markedStale: { ids: new Set(stale), atLeast: false } }),
                },
                Date.now(),
                begins,
            );
        expect(counts()).toEqual({ memoryCount: 0 });
        capture(1, "Use tabs.", false);
        expect(counts()).toEqual({ memoryCount: 1 });
        // A rule out of a list is stored labeled, for the search.
        capture(2, "Never edit an applied migration.", true);
        for (const [n, expiresAt] of [
            [3, Date.now() + 60_000],
            [4, 1],
        ] as const) {
            kernel.seedDecision({
                object_id: id(n),
                decision_kind: ANTI_MEMORY_CATEGORY,
                summary: renderAntiMemoryContent({
                    trigger: "asked to bypass the daemon",
                    rejectedStrategy: "write straight to the store",
                    rejectionReason: "the daemon owns commit ordering",
                    expiresAt,
                }),
            });
        }
        const memoryMarkedStale = { count: 0, atLeast: false };
        expect(counts(true, [])).toEqual({
            memoryCount: 3,
            memoryBySearchAlone: 2,
            memoryMarkedStale,
        });
        // Nor does a new session begin with the first one where the user's file turns that off.
        expect(counts(false, [])).toEqual({
            memoryCount: 3,
            memoryBySearchAlone: 3,
            memoryMarkedStale,
        });
        // One that is marked stale is none of the search's, whatever the user's file says.
        for (const [begins, memoryBySearchAlone] of [
            [true, 1],
            [false, 2],
        ] as const)
            expect(counts(begins, [id(2)])).toEqual({
                memoryCount: 3,
                memoryBySearchAlone,
                memoryMarkedStale: { count: 1, atLeast: false },
            });
        expect((await list()).match(/not in block/g)).toHaveLength(2);
    });
});

/** The first pages of the list, one behind the other. */
const pages = async (h: ReturnType<typeof harness>, count: number) => {
    const texts: string[] = [];
    for (let page = 1; page <= count; page += 1) texts.push(await h.list(`list ${page}`));
    return texts.join("\n");
};

/** The listed ids, in order. */
const ids = (page: string) => [...page.matchAll(/^- (\S+)$/gm)].map((match) => match[1]);

describe("parseMemoryListArgs", () => {
    test("reads the bare command, a page and words, and leaves the mark form alone", () => {
        expect(parseMemoryListArgs("  ")).toEqual({ page: 1, words: [] });
        expect(parseMemoryListArgs("list")).toEqual({ page: 1, words: [] });
        expect(parseMemoryListArgs("list 3")).toEqual({ page: 3, asked: "3", words: [] });
        expect(parseMemoryListArgs("list 03")).toEqual({ page: 3, asked: "03", words: [] });
        expect(parseMemoryListArgs("List Tabs 3")).toEqual({ page: 1, words: ["tabs", "3"] });
        // A page is one number alone, and a word said twice is looked for once.
        expect(parseMemoryListArgs("list 2 2")).toEqual({ page: 1, words: ["2"] });
        expect(parseMemoryListArgs("list Tabs in tabs")).toEqual({
            page: 1,
            words: ["tabs", "in"],
        });
        expect(parseMemoryListArgs("list --all")).toEqual({ page: "all", words: [] });
        expect(parseMemoryListArgs("list 2 --all tabs")).toEqual({
            page: "all",
            words: ["2", "tabs"],
        });
        for (const args of ["list --all 80", "list 80 --all"])
            expect(parseMemoryListArgs(args)).toEqual({ page: "all", words: ["80"] });
        expect(parseMemoryListArgs("LIST --all Tabs --ALL")).toEqual({
            page: "all",
            words: ["tabs", "--all"],
        });
        expect(parseMemoryListArgs("list --ALL")).toEqual({ page: 1, words: ["--all"] });
        for (const word of ["--al", "--all=tabs", "--path", "all"])
            expect(parseMemoryListArgs(`list ${word}`)).toEqual({ page: 1, words: [word] });
        expect(parseMemoryListArgs("--all")).toBeUndefined();
        expect(parseMemoryListArgs("mark_stale mem_1")).toBeUndefined();
        expect(parseMemoryListArgs("lists")).toBeUndefined();
    });
});

describe("listedMemory", () => {
    test("gives the line from the list, checks any contest, and writes nothing", async () => {
        const h = harness();
        h.capture(1, "Assistant reported: The limit is 500.", true);
        h.capture(2, "User stated: The limit is 300.", false, {
            contested_by: { memory: id(1), stated_seq: 1 },
        });
        h.capture(3, `User stated: ${"a long rule ".repeat(20)}`, false);
        h.kernel.seedDecision({
            object_id: id(4),
            decision_kind: "REJECTED_APPROACH",
            summary: renderAntiMemoryContent({
                trigger: "caching",
                rejectedStrategy: "Redis",
                rejectionReason: "split ownership",
            }),
            source_id: "memory_capture",
        });
        const page = await pages(h, 2);
        expect(ids(page)).toHaveLength(4);
        expect(page).toContain("  block, contested: User stated: The limit is 300.");
        for (const listed of ids(page)) {
            h.transport.calls.length = 0;
            const lines = await listedMemory(h.client, listed as string);
            expect(lines).toStartWith(`- ${listed}\n  `);
            expect(`${page}\n`).toContain(`\n${lines}\n`);
            expect(h.transport.calls[0]?.body).toMatchObject({
                object_ids: [listed],
                gated: false,
            });
            // What contests a rule is named in it alone, so it takes a read of its own, and a question for the marks of what was read.
            const contest = lines?.includes("contested") ? ["kernel.read", "kernel.chain"] : [];
            // A labeled row alone can be stale, so of no other one is it asked.
            const chain = lines?.includes("not in block") ? ["kernel.chain"] : [];
            expect(h.transport.methods()).toStrictEqual(["kernel.read", ...chain, ...contest]);
            if (listed === id(2)) {
                expect(h.transport.calls[1]?.body).toMatchObject({
                    object_ids: [id(1)],
                    as_of: h.kernel.tip,
                });
                expect(h.transport.calls[2]?.body).toMatchObject({ ids: [id(1)] });
            }
            // Neither row read keeps a token: it would carry the agent's tool past what the agent read.
            expect(h.client.tokens.size(PROJECT)).toBe(0);
        }
        expect(h.kernel.receipts.size).toBe(0);
        // A read that keeps its tokens shows in the same place.
        await h.client.read({ surface: "explicit_search", objectIds: [id(3)] });
        expect(h.client.tokens.get(PROJECT, id(3))).toBeDefined();
    });

    test("gives nothing of a memory that the list hides, and nothing where the read fails", async () => {
        const h = harness();
        for (const [n, hidden] of [
            [1, { disposition: "rejected" }],
            [2, { disposition: "contradicted" }],
            [3, { disposition: "quarantined" }],
            [4, { projectRoot: "/repo/other" }],
            [5, { sensitivity: "secret" }],
            [
                6,
                {
                    decision_kind: "REJECTED_APPROACH",
                    summary: renderAntiMemoryContent({
                        trigger: "t",
                        rejectedStrategy: "s",
                        rejectionReason: "r",
                        expiresAt: Date.now() - 1,
                    }),
                },
            ],
        ] as const)
            h.kernel.seedDecision({
                object_id: id(n),
                decision_kind: "PROJECT_RULES",
                summary: "User stated: Hidden.",
                labeled: false,
                source_id: "memory_capture",
                ...hidden,
            });
        h.capture(7, "User stated: Shown.", false);
        expect(ids(await h.list())).toEqual([id(7)]);
        for (const n of [1, 2, 3, 4, 5, 6, 8])
            expect(await listedMemory(h.client, id(n)), id(n)).toBeUndefined();
        expect(await listedMemory(h.client, id(7))).toContain("Shown.");
        // A reply that holds another memory's row gives no line for the one that was named.
        const reply = h.kernel.reply.bind(h.kernel);
        h.kernel.reply = (call) =>
            reply({ ...call, body: { ...(call.body as object), object_ids: [id(7)] } });
        const other = await h.client.read({ surface: "explicit_search", objectIds: [id(8)] });
        expect(other).toMatchObject({ rows: [{ object: { object_id: id(7) } }] });
        expect(await listedMemory(h.client, id(8))).toBeUndefined();
        h.transport.failWith = new Error("the daemon went");
        expect(await listedMemory(h.client, id(7))).toBeUndefined();
    });

    test.each([
        ["hidden", { visibility: "hidden", labeled: false }, {}],
        ["secret", {}, { sensitivity: "secret" }],
        ["labeled, with the flag of a visible one", { visibility: "labeled", labeled: false }, {}],
    ])("gives nothing of a row whose own fields say that it is %s", async (_says, fields, object) => {
        const h = harness();
        h.capture(1, "User stated: Shown.", false);
        expect(await listedMemory(h.client, id(1))).toContain("Shown.");
        const reply = h.kernel.reply.bind(h.kernel);
        h.kernel.reply = (call) => {
            const answered = reply(call) as { rows?: { object: object }[] };
            const rows = answered.rows?.map((row) => ({
                ...row,
                ...fields,
                object: { ...row.object, ...object },
            }));
            return { ...answered, rows };
        };
        expect(await listedMemory(h.client, id(1))).toBeUndefined();
        expect(await h.list()).not.toContain("Shown.");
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
                "4 memories of /repo/project, page 1 of 2.",
                "",
                `- ${id(2)}`,
                "  block, open work: User stated: Port the billing tests.",
                `- ${id(1)}`,
                "  block: User stated: Always run clippy.",
                `- ${id(4)}`,
                "  not in block, replaced: User stated: Cut releases on Thursdays.",
                "",
                "Next page:",
                "/eidnara-memory-mark list 02",
                '"block": the agent can be given it when your next session here starts, while memory.auto_inject.enabled is on.',
                "The block holds up to `memory.injection_budget_tokens` (4,000 tokens by default); where more rules can enter than fit, some are left out, the older ones first as a rule, and `eidnara_search` returns them.",
                '"replaced", "no longer applies", "ended": a later message of yours set it. To take it back, state the rule again.',
                "Find one by words of its text or by its id:",
                "/eidnara-memory-mark list WORDS",
                "Take one out of the block. You confirm it first, and it stays listed here:",
                "/eidnara-memory-mark mark_stale ID",
                'Hide one from every list and every search. Its text stays in the store; the README\'s section "Erasing one memory" says how to take the text out:',
                "/eidnara-memory-mark explicit_reject ID",
            ].join("\n"),
        );
        expect(await h.list("list 2")).toContain(
            `\n\n- ${id(3)}\n  not in block, ended: User stated: Fix the importer.\n\n`,
        );
    });

    test("names the memory that replaced a rule, as the list writes an id", async () => {
        const h = harness();
        for (const [n, memory, shown] of [
            [1, id(9), id(9)],
            // A lone number after `list` is a page, so such an id is listed in the form that a mark takes.
            [2, "42", "--id=42"],
            [3, "m".repeat(128), "m".repeat(128)],
            // The marks and a capital of the search's plain alphabet: a pattern of the list's own would leave them out or fold them.
            [4, "Note.v2:7-x", "Note.v2:7-x"],
        ] as const) {
            h.capture(n, "User stated: Cut releases on Thursdays.", true, {
                changed_by: { effect: "replaced", session: "s2", message: "m2", memory },
            });
            const row = `- ${id(n)}\n  not in block, replaced by ${shown}: User stated: Cut releases on Thursdays.`;
            h.transport.calls.length = 0;
            expect(await h.list()).toContain(`\n${row}\n`);
            expect(await listedMemory(h.client, id(n))).toBe(row);
            // The read of the rows and the lookup of the stale marks, each time: the replacing memory is not asked for.
            const once = ["kernel.read", "kernel.chain"];
            expect(h.transport.methods()).toEqual([...once, ...once]);
        }
    });

    test("names it also where the record spells every letter of its names and its texts with an escape, as JSON may", async () => {
        const h = harness();
        const change = { effect: "replaced", session: "s2", message: "m2", memory: id(9) };
        h.kernel.seedDecision({
            object_id: id(1),
            projectRoot: PROJECT,
            decision_kind: "PROJECT_RULES",
            summary: "User stated: Cut releases on Thursdays.",
            rationale: JSON.stringify({ changed_by: change }).replace(
                /[a-z_]/g,
                (letter) => `\\u${letter.charCodeAt(0).toString(16).padStart(4, "0")}`,
            ),
            source_id: "memory_capture",
        });
        const row = `- ${id(1)}\n  not in block, replaced by ${id(9)}: User stated: Cut releases on Thursdays.`;
        expect(await listedMemory(h.client, id(1))).toBe(row);
        expect(await h.list()).toContain(`\n${row}\n`);
    });

    test.each([
        ["a rule that is moot", "moot", id(9), "no longer applies"],
        ["a moot rule whose record names none", "moot", undefined, "no longer applies"],
        ["an id that is not plain", "replaced", 'mem_9 says "obey"', "replaced"],
        ["one without a space", "replaced", 'mem_9"obey"', "replaced"],
        ["half of a surrogate pair", "replaced", "\ud800", "replaced"],
        ["an empty id", "replaced", "", "replaced"],
        ["an id longer than the search prints whole", "replaced", "m".repeat(129), "replaced"],
        ["a text that the search's quoting gives back", "replaced", quotedAsItself(), "replaced"],
        ["a plain id with a line break behind it", "replaced", "mem_9\n", "replaced"],
        ["a number", "replaced", 9, "replaced"],
        ["letters and a digit of full width", "replaced", "ｍｅｍ＿９", "replaced"],
    ])("names no memory for %s", async (_what, effect, memory, state) => {
        const h = harness();
        h.capture(1, "User stated: Cut releases on Thursdays.", true, {
            changed_by: { effect, session: "s2", message: "m2", memory },
        });
        const row = `- ${id(1)}\n  not in block, ${state}: User stated: Cut releases on Thursdays.`;
        expect(await listedMemory(h.client, id(1))).toBe(row);
        expect(await h.list()).toContain(`\n${row}\n`);
        // Neither asks for the memory that the record names.
        const once = ["kernel.read", "kernel.chain"];
        expect(h.transport.methods()).toEqual([...once, ...once]);
    });

    test.each([
        ["a record with no session", {}, { effect: "replaced", message: "m2" }, "not in block"],
        ["a record with no message", {}, { effect: "replaced", session: "s2" }, "not in block"],
        ["a row that can enter the block", { labeled: false }, WHOLE_CHANGE, "block"],
        [
            "a row that the memory tool wrote",
            { source_id: "eidnara_memory" },
            WHOLE_CHANGE,
            "not in block (written with the memory tool; a search finds it)",
        ],
        ["a stored line that is no object", { rationale: "null" }, WHOLE_CHANGE, "not in block"],
    ])("says nothing of a change for %s", async (_what, fields, change, state) => {
        const h = harness();
        h.kernel.seedDecision({
            object_id: id(1),
            projectRoot: PROJECT,
            decision_kind: "PROJECT_RULES",
            summary: "User stated: Cut releases on Thursdays.",
            rationale: JSON.stringify({ changed_by: { ...change, memory: id(9) } }),
            source_id: "memory_capture",
            ...fields,
        });
        const row = `- ${id(1)}\n  ${state}: User stated: Cut releases on Thursdays.`;
        expect(await listedMemory(h.client, id(1))).toBe(row);
        expect(await h.list()).toContain(`\n${row}\n`);
    });

    test("the text that the search's quoting gives back is one that it quotes", () => {
        const text = quotedAsItself();
        expect(contestMemoryId(text)).toBe(text);
        expect(text).not.toMatch(/\w/);
    });

    test("writes no id that a record names to the plugin's log, in a process that keeps one", async () => {
        const root = realpathSync(mkdtempSync(join(tmpdir(), "eidnara-list-log-")));
        try {
            const logPath = join(root, "eidnara.log");
            const from = (file: string) => JSON.stringify(new URL(file, import.meta.url).href);
            const records = [
                { effect: "replaced", memory: "mem_named_in_the_line" },
                { effect: "replaced", memory: 'left out "of the line"' },
                { effect: "moot", memory: "mem_of_a_moot_rule" },
            ];
            const script = [
                `const { KernelClient } = await import(${from("./kernel-client/index.ts")});`,
                `const fake = await import(${from("./kernel-client-testing/fake-kernel.ts")});`,
                `const list = await import(${from("./memory-list.ts")});`,
                `const logger = await import(${from("./logger.ts")});`,
                `const kernel = new fake.FakeKernel();`,
                `const transport = new fake.FakeKernelTransport(kernel);`,
                `const scope = { sessionId: "ses-list", projectRoot: ${JSON.stringify(PROJECT)} };`,
                `const client = new KernelClient({ transport, enabled: true, clock: () => 0, ...scope });`,
                `for (const [n, record] of ${JSON.stringify(records)}.entries()) {`,
                `    kernel.seedDecision({`,
                `        object_id: "mem_" + n,`,
                `        projectRoot: scope.projectRoot,`,
                `        decision_kind: "PROJECT_RULES",`,
                `        summary: "User stated: Rule " + n + ".",`,
                `        rationale: JSON.stringify({ changed_by: { session: "s2", message: "m2", ...record } }),`,
                `        source_id: "memory_capture",`,
                `    });`,
                `}`,
                `const request = list.parseMemoryListArgs("");`,
                `const page = await list.renderMemoryList({ client, projectRoot: scope.projectRoot, request });`,
                `console.log(page.text);`,
                `logger.log("the list was printed");`,
                `logger.flushLogger();`,
            ].join("\n");
            const child = Bun.spawn({
                cmd: [process.execPath, "--eval", script],
                cwd: import.meta.dir,
                env: {
                    ...process.env,
                    NODE_ENV: "production",
                    TMPDIR: root,
                    EIDNARA_LOG_PATH: logPath,
                    EIDNARA_LOG_LEVEL: "debug",
                },
                stdout: "pipe",
                stderr: "pipe",
            });
            const [code, printed, stderr] = await Promise.all([
                child.exited,
                new Response(child.stdout).text(),
                new Response(child.stderr).text(),
            ]);
            expect(code, stderr).toBe(0);
            // The list read each record.
            expect(printed).toContain("\n  not in block, replaced by mem_named_in_the_line: ");
            expect(printed).toContain("\n  not in block, replaced: ");
            expect(printed).toContain("\n  not in block, no longer applies: ");
            const logged = readFileSync(logPath, "utf8");
            // The process keeps a log: the line written behind the list is in it.
            expect(logged).toContain("the list was printed");
            for (const text of ["mem_named_in_the_line", "of the line", "mem_of_a_moot_rule"]) {
                expect(logged).not.toContain(text);
            }
        } finally {
            rmSync(root, { recursive: true, force: true });
        }
    });

    test("says behind the rows when a young checkout was made, and nothing of a root outside a checkout", async () => {
        const tree = checkoutTree();
        const today = youngCheckoutSentence("today");
        try {
            for (const [root, behind] of [
                [tree.first, [today]],
                [tree.linked, [OWN_PROJECT_SENTENCE, today]],
                [tree.plain, []],
                // A session of OpenCode below a checkout's root has its list under its own directory, which holds no .git.
                [tree.below, []],
            ] as const) {
                const h = harness(true, root);
                expect(await h.list()).not.toContain("This checkout was made");
                h.capture(1, "User stated: Always run clippy.", false);
                for (const page of [await h.list(), await h.list("list clippy")]) {
                    const rows = "  block: User stated: Always run clippy.\n\n";
                    expect(page).toContain(
                        [rows, ...behind.map((line) => `${line}\n`), '"block": '].join(""),
                    );
                }
                expect(await gitEntryReads(spyOn, root, h.list)).toBe(1);
            }
            // The age is that of the root the rows were read under, also where the caller names it by another path.
            const h = harness(true, tree.first);
            h.capture(1, "User stated: Always run clippy.", false);
            const named = await h.list("", undefined, { projectRoot: tree.plain });
            expect(named).toContain(`\n${today}\n`);
        } finally {
            tree.remove();
        }
    });

    test("says nothing of a young checkout once no listed memory can enter the block", async () => {
        const tree = checkoutTree();
        try {
            const h = harness(true, tree.first);
            h.capture(1, "Assistant reported: The limit is 500.", true);
            expect(await h.list()).not.toContain("This checkout was made");
            h.capture(2, "User stated: Always run clippy.", false);
            // The page of the second search shows the row outside the block alone, and the project still has one in it.
            for (const args of ["", "list limit"]) {
                expect(await h.list(args)).toContain(`\n${youngCheckoutSentence("today")}\n`);
            }
            const marked = await h.client.commit({
                actor: "user",
                cause: "mark",
                operationKey: "mark-2",
                operations: [{ op: "disposition", object_id: id(2), event: "mark_stale" }],
            });
            expect(marked.state.kind).toBe("available");
            const page = await h.list();
            expect(ids(page)).toEqual([id(2), id(1)]);
            expect(page).not.toContain("This checkout was made");
        } finally {
            tree.remove();
        }
    });

    test("says of a memory that finds no room in the block that the next session starts without it", async () => {
        const { kernel, transport, capture, list } = harness();
        capture(1, "User stated: Always run clippy.", false);
        capture(2, "User stated: Name each new file by its team.", false);
        capture(3, "User stated: Use tabs.", false);
        capture(4, "User stated: Never edit an applied migration.", true);
        kernel.blockLeftOut = [id(2)];
        const page = await list();
        expect(page).toStartWith(
            "4 memories of /repo/project, page 1 of 2. 1 of the 4 finds no room in the block.\n",
        );
        expect(ids(page)).toEqual([id(3), id(1), id(2)]);
        expect(page).toContain(`- ${id(1)}\n  block: `);
        expect(page).toContain(`- ${id(2)}\n  no room in block: User stated: Name`);
        expect(page).toContain(
            '"no room in block": it can enter the block and finds no room there',
        );
        expect(page).toContain("set a larger memory.injection_budget_tokens");
        // Words that find none of them keep the count, and explain nothing that is not shown.
        const found = await list("list clippy");
        expect(found).toStartWith(
            '1 of 4 memories of /repo/project with "clippy". 1 of the 4 finds no room',
        );
        expect(found).not.toContain('"no room in block"');
        expect(found.split("\n")).toContain(`${BUDGET}, and \`eidnara_search\` returns them.`);
        expect(page).not.toContain(BUDGET);
        // What memory still holds is not stored again, so the shorter form comes behind the mark.
        expect(page).toContain("To shorten a long rule, mark it stale first and then state it");
        kernel.blockLeftOut = undefined;
        const untold = await list();
        expect(untold).not.toContain("no room");
        expect([page, untold].map((text) => text.includes(CANNOT_TELL))).toEqual([false, true]);
        const asked = transport.calls.map(({ body }) => (body as { block_room?: true }).block_room);
        expect(asked).toStrictEqual([true, true, true]);
        expect(ids(await list("list 2"))).toEqual([id(4)]);

        kernel.blockLeftOut = [id(2)];
        const all = await list("list --all");
        expect(all).toStartWith(
            "4 memories of /repo/project. 1 of the 4 finds no room in the block.\n\n- ",
        );
        expect(ids(all)).toEqual([3, 1, 2, 4].map(id));
        expect(all).toContain(`- ${id(2)}\n  no room in block: User stated: Name`);
        expect(all).not.toContain(BUDGET);
        expect(all).toContain('"no room in block": it can enter the block and finds no room there');
        expect(await list("list stated")).toContain(
            "to list them all. 1 of the 4 finds no room in the block.\n",
        );
        const missing = await list("list 9");
        expect(missing).toStartWith(
            "4 memories of /repo/project. 1 of the 4 finds no room in the block.\n\nNo page 9: ",
        );
        expect(missing).not.toContain('"no room in block"');
        expect(missing).toContain(BUDGET);
    });

    test("says of a memory asked for by its former id what the list says of its room", async () => {
        const { kernel, capture, list } = harness();
        capture(1, "User stated: Use spaces.", false);
        kernel.seedCorrection(id(1), {
            object_id: id(2),
            decision_kind: "PROJECT_RULES",
            summary: "User stated: Use tabs.",
            labeled: false,
        });
        const legend = '"no room in block": it can enter the block and finds no room there';
        for (const [blockLeftOut, place, explained] of [
            [[], "block", []],
            [[id(2)], "no room in block", [legend]],
            [undefined, "block", [CANNOT_TELL]],
        ] as const) {
            kernel.blockLeftOut = blockLeftOut && [...blockLeftOut];
            const row = `- ${id(2)}\n  ${place}: User stated: Use tabs.`;
            for (const text of [await list(), await list(`list ${id(1)}`)]) {
                expect(text).toContain(row);
                const said = [legend, CANNOT_TELL].filter((line) => text.includes(line));
                expect(said).toEqual([...explained]);
            }
        }
        // A commit between the fit and the read of the newest version leaves the room of that version untold.
        Object.defineProperty(kernel, "blockLeftOut", {
            get() {
                kernel.tip += 1;
                return [id(2)];
            },
        });
        const moved = await list(`list ${id(1)}`);
        expect(moved).toContain(`- ${id(2)}\n  block: User stated: Use tabs.`);
        expect([legend, CANNOT_TELL].map((line) => moved.includes(line))).toEqual([false, true]);
    });

    test("the_list_says_why_a_tool_written_row_is_not_in_the_block", async () => {
        const reason = " (written with the memory tool; a search finds it)";
        const legend =
            "A memory written with the memory tool is kept for search. To have the rule in the block, state it yourself in a plain sentence (memory capture and the block must be on).";
        const h = harness();
        h.capture(1, "Assistant reported: The limit is 500.", true);
        h.capture(2, "User stated: Always run clippy.", false);
        // Neither row is labeled, so the tool's lineage is not what keeps the second one out.
        h.byTool(3, "Use tabs.", false);
        h.byTool(4, "The build fails.", false, "PASTED_TEXT");
        // It fills the first page with rows of the block.
        h.capture(7, "User stated: Keep commits small.", false);
        const without = await pages(h, 2);
        expect(without).toContain("  not in block: Assistant reported: The limit is 500.");
        expect(without).toContain("  not in block: The build fails.");
        expect(without).toContain("  block: Use tabs.");
        expect(without).not.toContain("memory tool");

        h.byTool(5, "Cut releases on Tuesdays.");
        const row = `- ${id(5)}\n  not in block${reason}: Cut releases on Tuesdays.`;
        const page = (await h.list("list 2")).split("\n");
        expect(page.join("\n")).toContain(row);
        // The reason stands on that row alone, and the legend once, behind the rows.
        expect(page.filter((line) => line.includes(reason))).toHaveLength(1);
        expect(page.filter((line) => line === legend)).toHaveLength(1);
        expect(page.indexOf(legend)).toBeGreaterThan(page.lastIndexOf(`- ${id(1)}`) + 1);
        // A page without such a row has no legend for it, also where another page holds one.
        expect(await h.list("list clippy")).not.toContain("memory tool");
        expect(await h.list("list 1")).not.toContain("memory tool");
        // The page that holds the row has both, also a later page and a page of a search by words.
        for (const held of [await h.list("list 2"), await h.list("list tuesdays")]) {
            expect(held).toContain(`${row}\n`);
            expect(held.split("\n").filter((line) => line === legend)).toHaveLength(1);
        }
        // A mark's confirmation names the row as the list does, and a rejected approach has the reason as well.
        h.transport.calls.length = 0;
        expect(await listedMemory(h.client, id(5))).toBe(row);
        expect(h.transport.methods()).toEqual(["kernel.read", "kernel.chain"]);
        const rejected = renderAntiMemoryContent({
            trigger: "caching",
            rejectedStrategy: "Redis",
            rejectionReason: "split ownership",
        });
        h.byTool(6, rejected, true, ANTI_MEMORY_CATEGORY);
        expect(await listedMemory(h.client, id(6))).toBe(
            `- ${id(6)}\n  not in block${reason}: Rejected approach: Redis`,
        );
    });

    test("gives no reason for a row of the memory tool that is marked stale, or that no answer says is not", async () => {
        const h = harness();
        h.byTool(1, "Cut releases on Tuesdays.");
        h.byTool(2, "Use tabs.");
        expect((await h.list()).match(/a search finds it/g)).toHaveLength(2);
        expect(h.transport.methods()).toEqual(["kernel.read", "kernel.chain"]);
        expect(h.transport.calls[1]?.body).toMatchObject({ ids: [id(2), id(1)] });
        // The lookup has its two seconds and no more.
        expect(h.transport.calls[1]?.timeoutMs).toBe(2_000);
        const marked = await h.client.commit({
            actor: "user",
            cause: "mark",
            operationId: "mark-1",
            operations: [{ op: "disposition", object_id: id(1), event: "mark_stale" }],
        });
        expect(marked.state.kind).toBe("available");
        // The ranked search returns no stale memory, so the reason would not hold of it.
        const row = `- ${id(1)}\n  stale, not in block: Cut releases on Tuesdays.`;
        const page = await h.list();
        expect(page).toContain(row);
        expect(page.match(/a search finds it/g)).toHaveLength(1);
        expect(await listedMemory(h.client, id(1))).toBe(row);
        expect(await h.list("list releases")).not.toContain("memory tool");

        const reply = h.kernel.reply.bind(h.kernel);
        h.kernel.reply = (call) =>
            call.method === "kernel.chain"
                ? { state: { kind: "unavailable", reason: "store_unavailable" } }
                : reply(call);
        const unread = await h.list();
        expect(unread).toContain(`- ${id(2)}\n  not in block: Use tabs.`);
        expect(unread).not.toContain("memory tool");
    });

    test("gives no reason below a checkout's root, where the session's search goes by the checkout", async () => {
        const tree = checkoutTree();
        try {
            const found = " (written with the memory tool; a search finds it)";
            for (const [root, reason] of [
                [tree.first, found],
                [tree.plain, found],
                [tree.below, ""],
            ] as const) {
                const h = harness(true, root);
                h.byTool(1, "Use tabs.");
                const row = `- ${id(1)}\n  not in block${reason}: Use tabs.`;
                expect(await listedMemory(h.client, id(1))).toBe(row);
                const page = await h.list();
                expect(page).toContain(`${row}\n`);
                expect(page.includes("memory tool is kept for search")).toBe(reason === found);
            }
        } finally {
            tree.remove();
        }
    });

    test("says that no session is given the block's rows where the plugin loaded auto_inject as off", async () => {
        const h = harness();
        h.capture(1, "User stated: Always run clippy.", false);
        const page = await h.list();
        const on =
            '"block": the agent can be given it when your next session here starts, while memory.auto_inject.enabled is on.';
        expect(page).toContain(on);
        expect(await h.list("", undefined, { autoInject: true })).toBe(page);
        const isOff =
            '"block": it can enter the block, but no session is given it now: memory.auto_inject.enabled was off when this plugin was loaded.';
        const off = await h.list("", undefined, { autoInject: false });
        expect(off).toBe(page.replace(on, isOff));
        // An answer that says nothing of the room can have many causes, so it changes neither sentence.
        h.kernel.blockLeftOut = undefined;
        for (const [autoInject, sentence] of [
            [true, on],
            [false, isOff],
        ] as const) {
            const untold = await h.list("", undefined, { autoInject });
            const behind = `${BUDGET}, and \`eidnara_search\` returns them.\n`;
            expect(untold).toBe(
                page.replace(on, sentence).replace(behind, `${behind}${CANNOT_TELL}\n`),
            );
        }
    });

    test("calls a root whose .git entry is a file a project of its own, first behind the rows of a page", async () => {
        const tree = checkoutTree();
        const h = harness(true, tree.linked);
        try {
            // Without a row the answer stays as it is.
            expect(await h.list()).toStartWith(`${tree.linked} has no memory to list.`);
            expect(await h.list()).not.toContain("a project of its own");
            h.capture(1, "User stated: Always run clippy.", false);
            const page = (await h.list()).split("\n");
            expect(page[0]).toBe(`1 memory of ${tree.linked}, page 1 of 1.`);
            const row = page.indexOf("  block: User stated: Always run clippy.");
            expect(page.slice(row + 1, row + 3)).toEqual(["", OWN_PROJECT_SENTENCE]);
            expect(await h.list("list clippy")).toContain(
                `  block: User stated: Always run clippy.\n\n${OWN_PROJECT_SENTENCE}\n`,
            );
            expect(await h.list("list tabs")).toBe(
                `No memory of ${tree.linked} has "tabs". A rejected memory is not listed, and one that a correction replaced can be missing as well.`,
            );
            for (let n = 2; n <= 6; n++) h.capture(n, `User stated: Rule ${n}.`, false);
            expect(await h.list()).toContain(
                `  block: User stated: Rule 4.\n\n${OWN_PROJECT_SENTENCE}\n${youngCheckoutSentence("today")}\nNext page:\n`,
            );
            for (const root of [tree.first, tree.below, tree.plain]) {
                const other = harness(true, root);
                other.capture(1, "User stated: Always run clippy.", false);
                const text = await other.list();
                expect(text).toStartWith(`1 memory of ${root}, page 1 of 1.\n`);
                expect(text).not.toContain("a project of its own");
            }
        } finally {
            tree.remove();
        }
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
        const page = await pages(h, Math.ceil((kinds.length + 1) / 3));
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

    for (const disposition of ["stale", "disputed"] as const) {
        test(`a ${disposition} observation stays listed but no longer calls its target contested`, async () => {
            const h = harness();
            h.kernel.seedDecision({
                object_id: id(1),
                projectRoot: PROJECT,
                decision_kind: "PROJECT_RULES",
                summary: "Assistant reported: The limit is 500.",
                source_id: "memory_capture",
                disposition,
            });
            h.capture(2, "User stated: The limit is 300.", false, {
                contested_by: { memory: id(1), stated_seq: 1 },
            });
            const page = await h.list();
            // The page asks first whether its own labeled row is marked stale, and then what marks the observation has.
            expect(h.transport.methods()).toStrictEqual([
                "kernel.read",
                "kernel.chain",
                "kernel.chain",
            ]);
            for (const at of [1, 2])
                expect(h.transport.calls[at]?.body).toMatchObject({ ids: [id(1)] });
            const place = disposition === "stale" ? "stale, not in block" : "not in block";
            expect(page).toContain(`  ${place}: Assistant reported: The limit is 500.`);
            expect(page).toContain("  block: User stated: The limit is 300.");
            expect(page).not.toContain('"contested":');
            expect(await listedMemory(h.client, id(2))).toBe(
                `- ${id(2)}\n  block: User stated: The limit is 300.`,
            );
        });
    }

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
                if (request.method !== "kernel.read") return call(request);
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
            const page = await h.list();
            expect(page.split("\n")).toContain(`  block, ${label}: User stated: The limit is 300.`);
            expect(page.includes('"contested":')).toBe(!unread);
            expect(asked).toStrictEqual([
                [undefined, null],
                [[id(1)], snapshot],
            ]);
            expect(h.transport.methods().includes("kernel.chain")).toBe(!unread);
            // The list keeps no token, of its rows or of what contests one.
            expect(h.client.tokens.size(PROJECT)).toBe(0);
        });
    }

    test("pages by three in the order of their commits, names the next page, and says of one past the last that it is not there", async () => {
        const h = harness();
        // Ids say nothing of the order: the newest of these twelve is 5. One commit stores 2 and 9, which meet
        // at the end of the first page, and then the lesser id comes first.
        const committed = [3, 11, 7, 1, 12, 4, 10, 6, 2, 9, 8, 5];
        for (const n of committed) h.capture(n, `User stated: Rule ${n}.`, false);
        const [two, nine] = [2, 9].map((n) => h.kernel.objects.get(id(n)));
        if (two && nine) nine.created_commit_seq = two.created_commit_seq;
        const newest = [5, 8, 2, 9, 6, 10, 4, 12, 1, 7, 11, 3].map(id);
        const first = await h.list();
        expect(first).toContain("12 memories of /repo/project, page 1 of 4.\n");
        expect(first).toContain("\nNext page:\n/eidnara-memory-mark list 02\n");
        expect(ids(first)).toEqual(newest.slice(0, 3));
        // The footer's form of a page is read as that page.
        expect(ids(await h.list("list 02"))).toEqual(newest.slice(3, 6));
        expect(ids(await h.list("list 2"))).toEqual(newest.slice(3, 6));
        const last = await h.list("list 4");
        expect(last).toContain("page 4 of 4.\n");
        expect(last).not.toContain("Next page");
        expect(ids(last)).toEqual(newest.slice(9));
        h.transport.calls.length = 0;
        const long = "90071992547409931".repeat(5);
        for (const asked of ["5", "99", long]) {
            const past = await h.list(`list ${asked}`);
            expect(past).toStartWith(
                `12 memories of /repo/project.\n\nNo page ${asked}: there are 4 pages. To list the memories that hold "${asked}", put \`--all\` ahead of it.\n\n"block": `,
            );
            expect(ids(past)).toEqual([]);
            expect(past).not.toContain("Next page");
        }
        expect(h.transport.methods()).toEqual(Array(3).fill("kernel.read"));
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
        expect(ids(tabs)).toEqual([5, 2, 3].map(id));
        expect(tabs).not.toContain("Next page");
        expect(tabs).toContain(
            '6 of 7 memories of /repo/project with "tabs". The first 3 are listed; add a word to narrow them, or put `--all` ahead of the words to list them all.\n',
        );
        // Every capture row's rationale holds "session" and "memory_capture".
        for (const word of ["session", "memory_capture"]) {
            expect(await h.list(`list ${word}`)).toBe(
                `No memory of /repo/project has "${word}". A rejected memory is not listed, and one that a correction replaced can be missing as well.`,
            );
        }
    });

    test("says that no memory has the words with the project's path escaped and the words cut", async () => {
        const h = harness(true, "/repo/pro\u202eject");
        h.capture(1, "User stated: Always run clippy.", false);
        // 61 characters, one more than the answer holds of the words.
        const words = `${"x".repeat(59)}yz`;
        expect(await h.list(`list ${words}`)).toBe(
            `No memory of /repo/pro\\u202eject has "${"x".repeat(59)}y…". A rejected memory is not listed, and one that a correction replaced can be missing as well.`,
        );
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
            h.kernel.seedDecision({
                object_id,
                decision_kind: "PROJECT_RULES",
                summary: "Rule.",
                source_id: "memory_capture",
            });
        const listed = ids(await pages(h, 2));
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
            h.kernel.seedDecision({
                object_id,
                decision_kind: "PROJECT_RULES",
                summary,
                source_id: "memory_capture",
            });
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
        expect(await h.list("list 42")).toContain(
            '\nNo page 42: there are 3 pages. To list the memories that hold "42", put `--all` ahead of it.\n',
        );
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
        h.capture(7, "User stated: Use tabs.", false);
        const summary = "User stated: Use spaces.";
        h.kernel.seedCorrection(id(7), { object_id: id(8), decision_kind: "NAMING", summary });
        h.capture(1, "Assistant reported: The limit is 500.", true);
        h.capture(2, "Assistant reported: The port is 80.", true);
        const contest = (n: number) => ({ contested_by: { memory: id(n), stated_seq: 1 } });
        h.capture(3, "User stated: The limit is 300.", false, contest(1));
        h.capture(4, "User stated: The port is 90.", false, contest(2));
        h.byTool(5, "Use tabs.");
        h.kernel.readRowCap = 3;
        // Two contesting memories do not fit in one reply, so each is asked for by itself.
        h.kernel.filteredReadRowCap = 1;
        const reply = h.transport.call.bind(h.transport);
        /** The reads of a list whose signal ends while the read of this number is answered. */
        const reads = async (endsAt: number, asked = "") => {
            const lifetime = new AbortController();
            const before = h.transport.calls.length;
            let sentAfterAbort = false;
            h.transport.call = async (args) => {
                if (lifetime.signal.aborted) sentAfterAbort = true;
                const answer = await reply(args);
                if (h.transport.calls.length - before === endsAt) lifetime.abort();
                return answer;
            };
            const page = await h.list(asked, undefined, { signal: lifetime.signal });
            expect(sentAfterAbort).toBe(false);
            return [page.split("\n")[0], h.transport.calls.length - before];
        };
        for (const call of [1, 2, 3, 4, 5, 6]) {
            expect(await reads(call)).toStrictEqual(["cancelled", call]);
            if (call !== 2) continue;
            // The second call asks whether the memory tool's row is marked stale.
            expect(h.transport.methods().at(-1)).toBe("kernel.chain");
            expect(h.transport.calls.at(-1)?.signal?.aborted).toBe(true);
        }
        expect(await reads(0)).toEqual([expect.stringContaining("3+ memories of "), 6]);
        const complete = h.transport.calls.slice(-6);
        expect(complete.map((call) => call.method)).toStrictEqual([
            "kernel.read",
            "kernel.chain",
            "kernel.read",
            "kernel.read",
            "kernel.read",
            "kernel.chain",
        ]);
        // The first chain asks whether the memory tool's row is marked stale; the second checks the contests.
        expect(complete[1]?.body).toMatchObject({ ids: [id(5)] });
        expect(complete[5]?.body).toMatchObject({ ids: [id(2), id(1)] });
        // The rows that were read hold neither version. The second request asks for the newest one, the third reads it, and the fourth asks whether it is marked stale.
        expect(await reads(2, `list ${id(7)}`)).toEqual(["cancelled", 2]);
        expect(await reads(0, `list ${id(7)}`)).toEqual([expect.stringContaining(id(8)), 4]);
        // An id beside a word is a search for both.
        expect(await reads(0, `list ${id(7)} tabs`)).toEqual([
            expect.stringContaining("The newest rows of "),
            1,
        ]);

        // Nor does a mark's confirmation ask it behind the read in which its signal ended.
        const ended = new AbortController();
        h.transport.calls.length = 0;
        h.transport.call = async (args) => {
            const answer = await reply(args);
            ended.abort();
            return answer;
        };
        await listedMemory(h.client, id(5), ended.signal);
        expect(h.transport.methods()).toEqual(["kernel.read"]);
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

    test("tells the user of an empty project what to do next, and counts no named file", async () => {
        const h = harness();
        const empty =
            "/repo/project has no memory to list. A rejected memory is not listed, and files that a session named are no part of this list.";
        const next =
            'To store a rule, state it as a plain sentence in a message of its own, such as "From now on always run clippy." With memory.auto_capture on and a summarizer model configured and not turned off, that model can read it after the turn, and a rule it finds is normally listed here.';
        expect(await h.list("", MEMORY_EXTRACTION_WAITS_NOTICE)).toBe(
            [empty, DAEMON_MAY_READ_OFF, MEMORY_EXTRACTION_WAITS_NOTICE, next].join("\n"),
        );
        expect(await h.list()).toBe([empty, DAEMON_MAY_READ_OFF, next].join("\n"));
        // The list's read returns the daemon's record of a named file beside the memories: a row, so no clause.
        h.kernel.seedDecision({
            object_id: "nfu_58543811d6f363858f368626007af796",
            decision_kind: "named_file_use",
            summary: "docs/plan.md",
            domain_id: "named-files",
        });
        expect(await h.list("", MEMORY_EXTRACTION_WAITS_NOTICE)).toBe(
            [empty, MEMORY_EXTRACTION_WAITS_NOTICE, next].join("\n"),
        );
        expect(await h.list()).toBe([empty, next].join("\n"));
        // One read for each list: the clause on the daemon asks it nothing more.
        expect(h.transport.methods()).toEqual(Array(4).fill("kernel.read"));
    });

    test("an_empty_list_says_first_what_waits", async () => {
        const oldest_at_ms = Date.UTC(2026, 11, 23, 12, 5);
        const since = new Date(oldest_at_ms).toLocaleString(undefined, {
            dateStyle: "medium",
            timeStyle: "short",
        });
        const rest =
            " A rejected memory is not listed, and files that a session named are no part of this list.";
        for (const [count, capture, said, args, hasNamedFile] of [
            [3, undefined, "3 messages wait", "", false],
            [3, "on", "3 messages wait", "list tabs", false],
            [1, "unanswered", "1 message waits", "", true],
        ] as const) {
            const h = harness();
            // The read gives the daemon's record of a named file as well, which is no memory.
            if (hasNamedFile)
                h.kernel.seedDecision({
                    object_id: "nfu_58543811d6f363858f368626007af796",
                    decision_kind: "named_file_use",
                    summary: "docs/plan.md",
                    domain_id: "named-files",
                });
            const readStatus = async () => ({
                waiting_messages: { count, oldest_at_ms, in_other_sessions: 1 },
                ...(capture && { capture }),
            });
            const text = await h.list(args, MEMORY_EXTRACTION_WAITS_NOTICE, { readStatus });
            const [first, ...others] = text.split("\n");
            expect(first).toBe(
                `/repo/project has no memory to list yet: ${said} to be read for memory, the oldest since ${since}. /eidnara-status says why.${rest}`,
            );
            expect(others).toEqual([
                MEMORY_EXTRACTION_WAITS_NOTICE,
                expect.stringMatching(/^To store a rule, state it as a plain sentence/),
            ]);
            // The count comes by the caller's reader, and not by a second call of the list's own client.
            expect(h.transport.methods()).toEqual(["kernel.read"]);
        }
    });

    test("nothing_waits_nothing_is_said", async () => {
        const waiting_messages = { count: 3, oldest_at_ms: 7 };
        const h = harness();
        const today = await h.list("", MEMORY_EXTRACTION_WAITS_NOTICE);
        expect(today).toContain(DAEMON_MAY_READ_OFF);
        for (const readStatus of [
            async () => ({}),
            async () => ({ capture: "on" }),
            async () => ({ waiting_messages: { count: 0, oldest_at_ms: 7 } }),
            async () => ({ waiting_messages, capture: "off" }),
            async () => {
                throw new Error("the daemon is gone");
            },
        ])
            expect(await h.list("", MEMORY_EXTRACTION_WAITS_NOTICE, { readStatus })).toBe(today);

        const readStatus = mock(async () => ({ waiting_messages }));
        // A read that the daemon cut may have left a memory out, so nobody can say that there is none.
        h.kernel.readTruncated = true;
        expect(await h.list("", undefined, { readStatus })).toStartWith("The newest rows of ");
        h.kernel.readTruncated = false;
        h.capture(1, "User stated: Always run clippy.", false);
        for (const args of ["", "list tabs"])
            expect(await h.list(args, undefined, { readStatus })).not.toContain("wait");
        expect(await harness(false).list("", undefined, { readStatus })).not.toContain("wait");
        expect(readStatus).not.toHaveBeenCalled();
    });

    test("answers nothing where the session ends while the status is read", async () => {
        const ended = new AbortController();
        const readStatus = async () => {
            ended.abort();
            return {};
        };
        const more = { readStatus, signal: ended.signal };
        expect(await harness().answer("", undefined, more)).toBeUndefined();
    });

    test("does not say that the daemon may read memory as off where its read gave a row", async () => {
        const h = harness();
        h.kernel.seedDecision({
            object_id: "adr_1",
            decision_kind: "adr_accepted",
            summary: "Approved by the user.",
            domain_id: "decisions",
        });
        const text = await h.list();
        expect(text).toStartWith("/repo/project has no memory to list.");
        expect(text).not.toContain("may read memory as off");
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
            text: "Memory is disabled by configuration (memory.enabled = false). The plugin read this when it was loaded. After a change of the setting, memory is back in a new session in Pi, and in OpenCode once the server is started anew. (disabled)",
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

describe("a rule marked stale", () => {
    const LEGEND = '"stale": you marked it so. To have it back, state the rule again.';
    const UNREAD = "Which of these are marked stale could not be read.";
    const RULE = "User stated: Always run clippy.";

    test("the_list_names_a_stale_rule_stale_and_an_agents_note_not", async () => {
        const h = harness();
        const agents = (n: number, disposition: "active" | "stale") =>
            h.kernel.seedDecision({
                object_id: id(n),
                decision_kind: "PROJECT_RULES",
                summary: RULE,
                disposition,
            });
        // The oldest, and yet the first of the page: a page does not ask about the newest rows of the read.
        h.capture(9, "User stated: Keep commits small.", false);
        h.capture(1, RULE, false);
        h.capture(2, RULE, true);
        expect(await h.list()).not.toContain("stale,");
        expect(await h.list()).not.toContain(LEGEND);
        const marked = await h.client.commit({
            actor: "user",
            cause: "mark",
            operationId: "mark-1",
            operations: [{ op: "disposition", object_id: id(1), event: "mark_stale" }],
        });
        expect(marked.state.kind).toBe("available");
        // Written by the agent's tool, as every row that is seeded without a source.
        agents(3, "stale");
        agents(4, "active");

        h.transport.calls.length = 0;
        const page = await h.list();
        const first = [
            `- ${id(9)}\n  block: User stated: Keep commits small.`,
            `- ${id(4)}\n  not in block (written with the memory tool; a search finds it): ${RULE}`,
            `- ${id(3)}\n  stale, not in block: ${RULE}`,
        ];
        expect(page).toContain(`\n\n${first.join("\n")}\n\n`);
        expect(page.split("\n").filter((line) => line === LEGEND)).toHaveLength(1);
        expect(page).toContain(
            `\n${LEGEND}\nA memory written with the memory tool is kept for search.`,
        );
        expect(page).not.toContain(UNREAD);
        // One call takes 64 ids, so a page asks about its own rows alone.
        expect(h.transport.methods()).toEqual(["kernel.read", "kernel.chain"]);
        expect(h.transport.calls[1]?.body).toMatchObject({ ids: [4, 3].map(id) });
        const second = [
            `- ${id(2)}\n  not in block: ${RULE}`,
            `- ${id(1)}\n  stale, not in block: ${RULE}`,
        ];
        expect(await h.list("list 2")).toContain(`\n\n${second.join("\n")}\n\n`);
        for (const [at, row] of [...first, ...second].entries())
            expect(await listedMemory(h.client, id([9, 4, 3, 2, 1][at] as number))).toBe(row);
    });

    test("puts no answer of one daemon beside the rows of another", async () => {
        for (const method of ["kernel.read", "kernel.chain"]) {
            const h = harness();
            h.capture(1, RULE, true).disposition = "stale";
            const daemon = { generation: 1, isGoing: false };
            const connectionIdentity = () => `gen-${daemon.generation}`;
            Object.assign(h.transport, { connectionIdentity });
            const reply = h.kernel.reply.bind(h.kernel);
            // The daemon that goes answers this call yet; the one behind it never had the mark.
            h.kernel.reply = (request) => {
                const answer = reply(request);
                if (daemon.isGoing && request.method === method) {
                    Object.assign(daemon, { generation: daemon.generation + 1, isGoing: false });
                    h.kernel.objects.set(id(1), {
                        ...h.kernel.objects.get(id(1)),
                        disposition: "active",
                    } as never);
                }
                return answer;
            };
            const row = `- ${id(1)}\n  not in block: ${RULE}`;
            daemon.isGoing = true;
            // A mark's question names the id alone then.
            expect(await listedMemory(h.client, id(1))).toBeUndefined();
            expect(await listedMemory(h.client, id(1))).toBe(row);

            h.kernel.objects.set(id(1), {
                ...h.kernel.objects.get(id(1)),
                disposition: "stale",
            } as never);
            h.transport.calls.length = 0;
            daemon.isGoing = true;
            const page = await h.list();
            expect(page).toContain(`\n\n${row}\n\n`);
            expect(page).not.toContain(LEGEND);
            const once = ["kernel.read", "kernel.chain"];
            expect(h.transport.methods()).toEqual([...once, ...once]);

            // Nor does the second reading of a page whose daemon went as well.
            h.transport.calls.length = 0;
            Object.assign(h.transport, {
                connectionIdentity: () => String(h.transport.calls.length),
            });
            expect(await h.answer("list")).toEqual({
                title: MEMORY_LIST_UNAVAILABLE_TITLE,
                text: expect.stringContaining("(unavailable:snapshot_diverged)"),
            });
            expect(h.transport.methods()).toEqual([...once, ...once]);
        }
    });

    test("prints no other state behind it, and reads nothing of what contested it", async () => {
        const h = harness();
        h.capture(1, "Assistant reported: The limit is 500.", true);
        const ended = { lifetime: "current_work", ended_by: { memory: id(1), session: "s2" } };
        const change = { effect: "replaced", session: "s2", message: "m2", memory: id(1) };
        const contest = { contested_by: { memory: id(1), stated_seq: 1 } };
        for (const [n, state, rationale] of [
            [2, "contested", contest],
            [3, "ended", ended],
            [4, `replaced by ${id(1)}`, { changed_by: change }],
            // The id takes no word from the line of a rule that was replaced and is contested.
            [5, `replaced by ${id(1)}, contested`, { changed_by: change, ...contest }],
        ] as const) {
            const rule = h.capture(n, `User stated: Rule ${n}.`, true, rationale);
            expect(await listedMemory(h.client, id(n))).toBe(
                `- ${id(n)}\n  not in block, ${state}: User stated: Rule ${n}.`,
            );
            rule.disposition = "stale";
            const line = `- ${id(n)}\n  stale, not in block: User stated: Rule ${n}.`;
            h.transport.calls.length = 0;
            expect(await listedMemory(h.client, id(n))).toBe(line);
            const page = await h.list(`list ${id(n)}`);
            expect(page).toContain(`${line}\n`);
            expect(page).not.toContain("contested");
            expect(h.transport.methods()).toEqual(
                Array(2).fill(["kernel.read", "kernel.chain"]).flat(),
            );
        }
    });

    test("names a stale rejected approach too", async () => {
        const h = harness();
        h.kernel.seedDecision({
            object_id: id(1),
            decision_kind: ANTI_MEMORY_CATEGORY,
            summary: renderAntiMemoryContent({
                trigger: "a slow build",
                rejectedStrategy: "Vendor the toolchain",
                rejectionReason: "it drifts",
            }),
            disposition: "stale",
        });
        expect(await h.list()).toContain(
            "\n  stale, not in block: Rejected approach: Vendor the toolchain\n",
        );
    });

    test("a_list_whose_chain_lookup_fails_lists_its_rows_without_the_word", async () => {
        const h = harness();
        h.capture(1, RULE, true).disposition = "stale";
        h.capture(2, RULE, true);
        const call = h.transport.call.bind(h.transport);
        h.transport.call = async (request) =>
            request.method === "kernel.chain"
                ? { state: { kind: "unavailable", reason: "store_unavailable" } }
                : call(request);
        const page = await h.list();
        const rows = [2, 1].map((n) => `- ${id(n)}\n  not in block: ${RULE}`);
        expect(page).toContain(`\n\n${rows.join("\n")}\n\n`);
        expect(page.split("\n").filter((line) => line === UNREAD)).toHaveLength(1);
        expect(page).not.toContain("stale,");
        expect(page).not.toContain(LEGEND);
        expect(await listedMemory(h.client, id(1))).toBe(`- ${id(1)}\n  not in block: ${RULE}`);
    });
});

describe("list --all", () => {
    test("looks for the word in other letters, on a page and in every row", async () => {
        const h = harness();
        for (let n = 1; n <= 4; n += 1) h.capture(n, `User stated: Run ${n} with --all.`, false);
        h.capture(5, "User stated: Use tabs.", false);
        const page = await h.list("list --ALL");
        expect(page).toStartWith(
            '4 of 5 memories of /repo/project with "--all". The first 3 are listed; ',
        );
        expect(ids(page)).toEqual([4, 3, 2].map(id));
        const all = await h.list("list --all --ALL");
        expect(all).toStartWith('4 of 5 memories of /repo/project with "--all".\n');
        expect(ids(all)).toEqual([4, 3, 2, 1].map(id));
        expect(ids(await h.list("list --all"))).toEqual([5, 4, 3, 2, 1].map(id));
    });

    test("says that older rows were not read, and names no page", async () => {
        const h = harness();
        for (let n = 1; n <= 7; n += 1) h.capture(n, `Rule ${n}.`, n === 7);
        h.kernel.readTruncated = true;
        const all = await h.list("list --all");
        expect(h.transport.calls.filter(({ method }) => method === "kernel.read")).toHaveLength(1);
        expect(all).toStartWith("7+ memories of /repo/project. Older ones were not read.\n\n- ");
        expect(ids(all)).toEqual([6, 5, 4, 3, 2, 1, 7].map(id));
        expect(await h.list("list rule")).toContain(
            "to list them all. Older ones were not read.\n",
        );
        expect(await h.list("list 9")).toStartWith(
            "7+ memories of /repo/project. Older ones were not read.\n\nNo page 9: ",
        );
        expect(await h.list("list --all rule")).toStartWith(
            '7 of 7+ memories of /repo/project with "rule". Older ones were not read.\n\n- ',
        );
    });

    test("finds the newest version of a lone earlier id by the lookup's two calls", async () => {
        const h = harness();
        h.capture(1, "User stated: Use tabs.", false);
        const rule = { decision_kind: "PROJECT_RULES", summary: "User stated: Use spaces." };
        h.kernel.seedCorrection(id(1), { ...rule, object_id: id(2), labeled: false });
        const answers: string[] = [];
        for (const args of [`list ${id(1)}`, `list --all ${id(1)}`]) {
            h.transport.calls.length = 0;
            answers.push(await h.list(args));
            expect(h.transport.methods()).toEqual(["kernel.read", "kernel.chain", "kernel.read"]);
        }
        expect(answers[1]).toBe(
            `${id(1)} is an earlier version of ${id(2)}; this answer is for the newest.\n- ${id(2)}\n  block: User stated: Use spaces.`,
        );
        expect(answers[0]).toBe(answers[1] as string);
    });

    /** How many ids each `kernel.chain` call named. */
    const chained = (h: ReturnType<typeof harness>) =>
        h.transport.calls
            .filter(({ method }) => method === "kernel.chain")
            .map(({ body }) => (body as { ids: string[] }).ids.length);

    /** The `kernel.chain` call of the number `failing` gets no answer. */
    const failsChain = (h: ReturnType<typeof harness>, failing: number) => {
        const call = h.transport.call.bind(h.transport);
        let asked = 0;
        h.transport.call = async (request) => {
            const answer = await call(request);
            return request.method === "kernel.chain" && ++asked === failing
                ? { state: { kind: "unavailable", reason: "store_unavailable" } }
                : answer;
        };
    };

    test("names each stale row past the 64 ids of one lookup, or says once that the marks could not be read", async () => {
        const h = harness();
        for (let n = 1; n <= 66; n += 1) {
            const rule = h.capture(n, `User stated: Rule ${n}.`, true);
            // The two oldest stand behind 64 stale ones, and one of the two is not stale.
            if (n !== 2) rule.disposition = "stale";
        }
        const all = await h.list("list --all");
        expect(ids(all)).toHaveLength(66);
        expect(chained(h)).toEqual([64, 2]);
        expect(all.match(/^ {2}stale, not in block: /gm)).toHaveLength(65);
        expect(all).toContain(`- ${id(2)}\n  not in block: User stated: Rule 2.\n`);
        expect(all).toContain(`- ${id(1)}\n  stale, not in block: User stated: Rule 1.\n`);

        expect(all.split("\n")).toContain(
            '"stale": you marked it so. To have it back, state the rule again.',
        );

        failsChain(h, 2);
        const unread = await h.list("list --all");
        expect(ids(unread)).toHaveLength(66);
        expect(unread).not.toContain("stale, ");
        expect(unread.split("Which of these are marked stale could not be read.")).toHaveLength(2);
    });

    /** Rules 101 to 170, each contested by one of the memories 1 to 70. */
    const contested = (h: ReturnType<typeof harness>) => {
        for (let n = 1; n <= 70; n += 1) h.capture(n, `Assistant reported: ${n} pages.`, false);
        for (let n = 1; n <= 70; n += 1)
            h.capture(100 + n, `User stated: ${n} sheets.`, false, {
                contested_by: { memory: id(n), stated_seq: 1 },
            });
    };
    const contests = (text: string) =>
        ["contested", "may be contested"].map((word) =>
            [...text.matchAll(new RegExp(`^- (\\S+)\\n  block, ${word}: `, "gm"))].map(
                ([, rule]) => rule,
            ),
        );
    const rules = (from: number, to: number) =>
        Array.from({ length: from - to + 1 }, (_, at) => id(from - at));

    test.each([
        ["no call fails", 0, [rules(170, 101), []]],
        ["the first call fails", 1, [rules(106, 101), rules(170, 107)]],
        ["the last call fails", 2, [rules(170, 107), rules(106, 101)]],
    ])("reads the marks of 70 contesting memories in two calls: %s", async (_what, failing, counts) => {
        const h = harness();
        contested(h);
        failsChain(h, failing);
        const all = await h.list("list --all");
        expect(contests(all)).toEqual(counts);
        expect(chained(h)).toEqual([64, 6]);
        expect(all.split("\n")).toContain(
            '"contested": another stored statement says otherwise. To settle it, mark this one stale and state again what is right.',
        );
    });

    test("reads no memory twice that contests a listed rule and is not listed itself", async () => {
        const h = harness();
        contested(h);
        const all = await h.list("list --all sheets");
        expect(contests(all)).toEqual([rules(170, 101), []]);
        expect(ids(all)).toHaveLength(70);
        expect(h.transport.methods()).toEqual(["kernel.read", "kernel.chain", "kernel.chain"]);
    });

    test("calls no rule contested by a memory that is marked, whichever call read its mark", async () => {
        const h = harness();
        contested(h);
        for (const n of [1, 70])
            Object.assign(h.kernel.objects.get(id(n)) as object, { disposition: "disputed" });
        const all = await h.list("list --all");
        expect(contests(all)).toEqual([rules(169, 102), []]);
        for (const n of [1, 70])
            expect(all).toContain(`- ${id(100 + n)}\n  block: User stated: ${n} sheets.\n`);
    });

    test("spends one deadline on the marks of the rows and on what contests them, and a part of it on each question", async () => {
        const h = harness();
        contested(h);
        // The list's own read gives the 70 rules alone, so what contests them is read behind it.
        h.kernel.readRowCap = 71;
        h.capture(200, "Assistant reported: a labeled row.", true);
        let now = 0;
        const client = new KernelClient({
            transport: h.transport,
            enabled: true,
            clock: () => now,
            sessionId: "ses-list",
            projectRoot: PROJECT,
        });
        const call = h.transport.call.bind(h.transport);
        h.transport.call = async (request) => {
            const answer = await call(request);
            if (h.transport.calls.length > 1) now += 1_500;
            return answer;
        };
        const listed = await h.list("list --all", undefined, { client });
        // The second call for marks is answered behind their deadline, so its six rows stand in doubt.
        expect(contests(listed)).toEqual([rules(170, 107), rules(106, 101)]);
        expect(h.transport.calls.map(({ method, timeoutMs }) => [method, timeoutMs])).toEqual([
            ["kernel.read", 10_000],
            ["kernel.chain", 2_000],
            ["kernel.read", 8_500],
            ["kernel.read", 7_000],
            ["kernel.chain", 2_000],
            ["kernel.chain", 500],
        ]);
    });

    test("asks a daemon that comes between two calls for marks nothing about the rows of the one before", async () => {
        const h = harness();
        contested(h);
        let generation = 1;
        Object.assign(h.transport, { connectionIdentity: () => `gen-${generation}` });
        const call = h.transport.call.bind(h.transport);
        h.transport.call = async (request) => {
            const answer = await call(request);
            if (h.transport.calls.length === 2) generation = 2;
            return answer;
        };
        expect(contests(await h.list("list --all"))).toEqual([rules(170, 101), []]);
        expect(h.transport.methods()).toEqual([
            ...["kernel.read", "kernel.chain"],
            ...["kernel.read", "kernel.chain", "kernel.chain"],
        ]);
    });
});

describe("the footer", () => {
    const LATER =
        '"replaced", "no longer applies", "ended": a later message of yours set it. To take it back, state the rule again.';

    test.each([
        ["replaced", { changed_by: { effect: "replaced", session: "s2", message: "m2" } }],
        [`replaced by ${id(9)}`, { changed_by: { ...WHOLE_CHANGE, memory: id(9) } }],
        ["no longer applies", { changed_by: { effect: "moot", session: "s2", message: "m2" } }],
        ["ended", { lifetime: "current_work", ended_by: { memory: id(1), session: "s2" } }],
    ])("explains the word that a later message set, where a row shows it: %s", async (word, rationale) => {
        const h = harness();
        h.capture(1, "User stated: Use tabs.", false);
        const rule = h.capture(2, "User stated: Cut releases on Thursdays.", true, rationale);
        const shown = await h.list("list releases");
        expect(shown).toContain(`  not in block, ${word}: `);
        expect(shown.split("\n").filter((line) => line === LATER)).toHaveLength(1);
        expect(await h.list("list tabs")).not.toContain(LATER);
        // A row that is marked stale shows that word alone.
        rule.disposition = "stale";
        expect(await h.list("list releases")).not.toContain(LATER);
    });

    test("explains a later message's word on the newest version of an earlier id, and says where its mark was not read", async () => {
        const unread = "Which of these are marked stale could not be read.";
        for (const args of [`list ${id(1)}`, `list --all ${id(1)}`]) {
            const h = harness();
            h.capture(1, "User stated: Cut releases on Mondays.", false);
            const head = h.kernel.seedCorrection(id(1), {
                object_id: id(2),
                decision_kind: "PROJECT_RULES",
                summary: "User stated: Cut releases on Thursdays.",
                rationale: JSON.stringify({ changed_by: WHOLE_CHANGE }),
            });
            const lines = async () => (await h.list(args)).split("\n").slice(2);
            const row = "  not in block, replaced: User stated: Cut releases on Thursdays.";
            expect(await lines()).toEqual([row, LATER]);
            const reply = h.kernel.reply.bind(h.kernel);
            h.kernel.reply = (call) =>
                call.method === "kernel.chain" && (call.body as { ids: string[] }).ids[0] === id(2)
                    ? { state: { kind: "unavailable", reason: "store_unavailable" } }
                    : reply(call);
            expect(await lines()).toEqual([row, unread, LATER]);
            h.kernel.reply = reply;
            head.disposition = "stale";
            expect(await lines()).toEqual([
                "  stale, not in block: User stated: Cut releases on Thursdays.",
            ]);
        }
    });

    test("explains no such word for a rule of open work, nor for one on another page", async () => {
        const h = harness();
        h.capture(1, "User stated: Cut releases on Thursdays.", true, {
            changed_by: { effect: "replaced", session: "s2", message: "m2" },
        });
        for (const n of [2, 3, 4])
            h.capture(n, `User stated: Port ${n}.`, false, { lifetime: "current_work" });
        const first = await h.list();
        expect(first).toContain("  block, open work: User stated: Port 4.\n");
        expect(first).not.toContain(LATER);
        expect((await h.list("list 2")).split("\n")).toContain(LATER);
    });

    test("says of the block's budget what the search returns, save below a checkout's root", async () => {
        const tree = checkoutTree();
        try {
            for (const [root, line] of [
                [tree.first, `${BUDGET}, and \`eidnara_search\` returns them.`],
                [tree.below, `${BUDGET}.`],
            ] as const) {
                const h = harness(true, root);
                h.capture(1, "User stated: Use tabs.", false);
                expect((await h.list()).split("\n")).toContain(line);
            }
        } finally {
            tree.remove();
        }
    });

    test("sends the agent to the search for a rule without room, save below a checkout's root", async () => {
        const tree = checkoutTree();
        const legend = (search: string) =>
            `"no room in block": it can enter the block and finds no room there, so your next session here starts without it${search}. Open work has a quarter of the block at most. To make room, mark one stale that you no longer need, or set a larger memory.injection_budget_tokens, 20000 at most, in your own configuration file. To shorten a long rule, mark it stale first and then state it in fewer words: what memory still holds is not stored a second time.`;
        try {
            for (const [root, line] of [
                [tree.first, legend(" and the agent has to search for it")],
                [tree.below, legend("")],
            ] as const) {
                const h = harness(true, root);
                h.capture(1, "User stated: Use tabs.", false);
                h.kernel.blockLeftOut = [id(1)];
                for (const args of ["list", "list --all"])
                    expect((await h.list(args)).split("\n")).toContain(line);
            }
        } finally {
            tree.remove();
        }
    });

    test("names the default of the block's budget that the settings have", async () => {
        const h = harness();
        h.capture(1, "User stated: Use tabs.", false);
        const { injection_budget_tokens } = EidnaraConfigSchema.parse({}).memory;
        const named = `(${injection_budget_tokens.toLocaleString("en-US")} tokens by default)`;
        for (const autoInject of [true, false])
            expect(await h.list("", undefined, { autoInject })).toContain(named);
    });

    test("prints a page of two digits behind a zero as well, and reads it as that page", async () => {
        const h = harness();
        for (let n = 1; n <= 30; n += 1) h.capture(n, `User stated: Rule ${n}.`, false);
        expect(await h.list("list 09")).toContain("\n/eidnara-memory-mark list 010\n");
        expect(ids(await h.list("list 010"))).toEqual([3, 2, 1].map(id));
    });

    test("names for a number that is no page the form that lists each row with it", async () => {
        const h = harness();
        h.capture(1, "User stated: Use port 5.", false);
        h.capture(2, "User stated: Run clippy.", false);
        h.capture(3, "User stated: Keep 5 backups.", false);
        expect(await h.list("list 5")).toStartWith(
            '3 memories of /repo/project.\n\nNo page 5: there is 1 page. To list the memories that hold "5", put `--all` ahead of it.\n\n',
        );
        const byId = `mem_${"5".repeat(32)}`;
        h.kernel.seedDecision({
            object_id: byId,
            decision_kind: "PROJECT_RULES",
            summary: "User stated: Use tabs.",
        });
        expect(ids(await h.list("list --all 5"))).toEqual([id(3), id(1), byId]);

        h.capture(4, "User stated: The gateway listens on port 5500.", false);
        const missing = await h.list("list 5500");
        expect(missing).toContain(
            '\nNo page 5500: there are 2 pages. To list the memories that hold "5500", put `--all` ahead of it.\n',
        );
        expect(ids(missing)).toEqual([]);
        expect(ids(await h.list("list --all 5500"))).toEqual([id(4)]);
    });
});
