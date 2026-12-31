import { describe, expect, test } from "bun:test";
import { createCommandLifetimes } from "../../shared/command-lifetimes";
import { HostCallError } from "../../shared/host-client/errors";
import { KernelClient } from "../../shared/kernel-client";
import { TokenCache } from "../../shared/kernel-client/token";
import type { FakeKernelTransport } from "../../shared/kernel-client-testing/fake-kernel";
import { checkoutTree } from "../../testing/checkout-tree";
import { answerOf, expectSentinel } from "../../testing/command-answer";
import {
    AS_WELL,
    answersAndSent,
    answersFor,
    awayDaemon,
    captured,
    commitsSent,
    type Doors,
    EARLIER,
    EARLIER_ID_ROWS,
    MARKS,
    NEWEST,
    PROJECT,
    REPLACED,
    REVIEWED,
    replacedBy,
    revisedOnce,
    SENTENCE,
    STATED,
    sentBehind,
    TYPED,
} from "../../testing/earlier-id-table";
import { ALICE } from "../../testing/named-person";
import { createEidnaraMemoryTools } from "../../tools/eidnara-memory/tools";
import { createEidnaraSearchTools } from "../../tools/eidnara-search/tools";
import { createEidnaraCommandHandler } from "./command-handler";

const clientOver =
    (transport: FakeKernelTransport, tokens = new TokenCache()) =>
    (scope: { sessionId: string; projectRoot: string }) =>
        new KernelClient({ transport, tokens, enabled: true, ...scope });

/** What OpenCode runs for `/eidnara-memory-mark` in the session that `lifetimes` can end. */
function commandOver(
    transport: FakeKernelTransport,
    lifetimes = createCommandLifetimes(),
    tokens = new TokenCache(),
) {
    const handler = createEidnaraCommandHandler({
        moduleClient: { call: async () => ({ ok: true }) },
        isSubagentSession: () => false,
        showToast: () => undefined,
        researcherOffText: "",
        kernelClient: clientOver(transport, tokens),
        namedProjectRoot: async () => PROJECT,
        lifetimes,
    });
    return (words: string) =>
        handler["command.execute.before"](
            { command: "eidnara-memory-mark", sessionID: "ses-doors", arguments: words },
            { parts: [{ type: "text", text: "" }] },
            {},
        );
}

function doorsOf(transport: FakeKernelTransport): Doors {
    const run = commandOver(transport);
    const kernelClient = clientOver(transport);
    const deps = { kernelClient, resolveProjectPath: () => "git:project" };
    const tools = { ...createEidnaraSearchTools(deps), ...createEidnaraMemoryTools(deps) };
    const call = async (name: string, args: Record<string, unknown>) => {
        const context = { sessionID: "ses-doors", directory: PROJECT, callID: "call" };
        return String(await tools[name]?.execute(args as never, context as never));
    };
    return {
        command: (words) => answerOf(run(words)),
        search: (query) => call("eidnara_search", { query }),
        get: (...objectIds) => call("eidnara_memory", { action: "get", objectIds }),
    };
}

describe("an_earlier_id_at_each_door", () => {
    test.each(
        EARLIER_ID_ROWS,
    )("OpenCode: %s", async (_kind, open, answers, sent, asked = EARLIER) => {
        const transport = open();
        const row = await answersAndSent(doorsOf(transport), transport, asked);
        expect(row.answers).toEqual(answers);
        expect(row.sent).toMatchObject(sent);
    });

    test("a daemon that is away is asked for no other version", async () => {
        const transport = awayDaemon();
        await answersFor(doorsOf(transport), EARLIER);
        expect(transport.calls.length).toBeGreaterThan(0);
        expect(sentBehind(transport.calls).lookups).toBe(0);
    });

    test.each([
        NEWEST,
        REVIEWED,
    ])("a door whose read serves the id asks for no other version: %s", async (served) => {
        const transport = revisedOnce({ object_id: served });
        const answers = await answersFor(doorsOf(transport), served);
        for (const answer of Object.values(answers)) {
            expect(answer).toContain("Run clippy with --locked.");
            expect(answer).not.toContain("earlier version");
        }
        expect(sentBehind(transport.calls).lookups).toBe(0);
    });
});

describe("a_mark_under_an_earlier_id_writes_nothing", () => {
    const evidence = "--evidence ev:1";
    test.each([
        ["mark_stale", ""],
        ["mark_stale", " --yes"],
        ["mark_disputed", ` ${evidence} --yes`],
    ])("OpenCode: %s ID%s", async (event, flags) => {
        const transport = revisedOnce();
        const answer = await doorsOf(transport).command(`${event} ${EARLIER}${flags}`);
        expect(commitsSent(transport)).toEqual([true]);
        expect(transport.kernel.receipts.size).toBe(0);
        expect(answer).toContain(SENTENCE);
        const line = `${event} ${NEWEST}${flags.includes(evidence) ? ` ${evidence}` : ""}`;
        expect(answer.split("\n")).toContain(`/eidnara-memory-mark ${line}`);
    });

    // Rejects a mark that is passed on to the newest id, and a command that is not offered as an act of its own.
    test.each(
        MARKS,
    )("OpenCode: %s ID%s, whose rule a typed statement replaced", async (event, evidence) => {
        const transport = revisedOnce(TYPED);
        const doors = doorsOf(transport);
        const line = `${event} ${EARLIER}${evidence} --yes`;
        const answer = await doors.command(line);
        // However often it is sent.
        expect(await doors.command(line)).toBe(answer);
        expect(commitsSent(transport)).toEqual([true, true]);
        expect(transport.kernel.receipts.size).toBe(0);
        expect(answer).toContain(`\n${REPLACED}\n`);
        // OpenCode prints the form of a line with a flag for a shell behind it.
        expect(`${answer}\n`).toContain(
            `\n${AS_WELL}\n/eidnara-memory-mark ${event} ${NEWEST}${evidence}\n`,
        );
    });

    const LAST = `mem_${"4".repeat(32)}`;
    const kept = (newest: string) =>
        `\nNothing was written. To mark the newest version, run:\n/eidnara-memory-mark mark_stale ${newest}`;
    const other = { memory: `mem_${"5".repeat(32)}`, session: "s2" };
    // Rejects one text for every head.
    test.each([
        ["a report", captured("Assistant reported: Run clippy with --locked.")],
        ["a relayed text", captured("Relayed text: Run clippy with --locked.")],
        ["a note of the agent's that opens as a statement does", { summary: STATED }],
        [
            "a captured memory that the agent revised for a reason of its own",
            { ...TYPED, rationale: "It reads better." },
        ],
        [
            "a captured memory that the agent revised with no reason, which keeps the record",
            { ...TYPED, labeled: true },
        ],
    ])("a mark keeps its words where the newest version is %s", async (_kind, head) => {
        const answer = await doorsOf(revisedOnce(head)).command(`mark_stale ${EARLIER}`);
        expect(answer).toContain(`\n${SENTENCE}\n`);
        expect(answer).toEndWith(kept(NEWEST));
    });

    // Capture writes a statement anew in the same words, under another id, where it records one of these. The rule was the
    // second commit of its store. Rejects the words of a replaced rule for one that still stands.
    test.each([
        ["contested", { contested_by: { ...other, stated_seq: 2 } }, false],
        ["no longer contested", { stated_seq: 2 }, false],
        ["ended", { ended_by: other }, true],
        ["found moot", { changed_by: { effect: "moot", message: "m2", ...other } }, true],
    ])("a mark keeps its words where the same statement is %s", async (_kind, more, labeled) => {
        const transport = revisedOnce({ ...captured(STATED, more), labeled }, EARLIER, STATED);
        const answer = await doorsOf(transport).command(`mark_stale ${EARLIER}`);
        expect(answer).toContain(`\n${SENTENCE}\n`);
        expect(answer).toEndWith(kept(NEWEST));
    });

    const wasReplaced = (answer: string, asked: string, last = LAST) => {
        expect(answer).toContain(`\n${replacedBy(asked, last)}\n`);
        expect(answer).toEndWith(`\n${AS_WELL}\n/eidnara-memory-mark mark_stale ${last}`);
    };
    const keptItsWords = (answer: string, asked: string, last = LAST) => {
        expect(answer).toContain(`\n${asked} is an earlier version of ${last};`);
        expect(answer).toEndWith(kept(last));
    };
    const correction = { decision_kind: "PROJECT_RULES", labeled: false, summary: STATED };
    /** The rule was corrected at the third commit of its store, and `last` took the correction's place at the fourth. */
    function correctedAndThen(last: ReturnType<typeof captured>) {
        const transport = revisedOnce(TYPED);
        transport.kernel.seedCorrection(NEWEST, { ...correction, ...last, object_id: LAST });
        return transport;
    }
    /** The commits, by their number, that the reads of an earlier version asked for. */
    const readsAsOf = ({ calls }: FakeKernelTransport) =>
        calls
            .map(({ body }) => body as { as_of?: number | null; object_ids?: string[] })
            .filter(({ object_ids: [id] = [] }) => id === EARLIER || id === NEWEST)
            .map(({ as_of }) => as_of)
            .filter((commit) => typeof commit === "number");

    // Rejects a client that asks for the row ahead of the newest statement alone, where the first rule stands no more.
    test("each earlier id of a rule that was corrected twice was replaced, and no read of an earlier commit says so", async () => {
        const transport = correctedAndThen(captured("User stated: Run clippy last."));
        const doors = doorsOf(transport);
        for (const asked of [EARLIER, NEWEST])
            wasReplaced(await doors.command(`mark_stale ${asked}`), asked);
        expect(readsAsOf(transport)).toEqual([]);
    });

    // Rejects a client that goes by the newest row alone, whose command takes the correction out.
    test.each([
        ["contested", { contested_by: { ...other, stated_seq: 3 } }],
        ["no longer contested", { stated_seq: 3 }],
    ])("a rule whose correction is %s was replaced, and the correction was not", async (_kind, more) => {
        const transport = correctedAndThen(captured(STATED, more));
        const doors = doorsOf(transport);
        wasReplaced(await doors.command(`mark_stale ${EARLIER}`), EARLIER);
        keptItsWords(await doors.command(`mark_stale ${NEWEST}`), NEWEST);
        expect(readsAsOf(transport)).toEqual([2, 2]);
        expect(commitsSent(transport)).toEqual([true, true]);
    });

    test("where the second correction is no longer contested, the first one was replaced, and of the rule ahead of it that is not known", async () => {
        const transport = correctedAndThen(captured("User stated: Run clippy last."));
        const last = `mem_${"6".repeat(32)}`;
        const record = captured("User stated: Run clippy last.", { stated_seq: 4 });
        transport.kernel.seedCorrection(LAST, { ...correction, ...record, object_id: last });
        const doors = doorsOf(transport);
        wasReplaced(await doors.command(`mark_stale ${NEWEST}`), NEWEST, last);
        keptItsWords(await doors.command(`mark_stale ${EARLIER}`), EARLIER, last);
    });

    // Rejects a record's number that is sent unread, which can drop the tokens of the agent's own reads, and one that is left out for the row's own.
    test.each([
        ["a contest with no commit", { contested_by: other }],
        ["a contest whose commit is text", { contested_by: { ...other, stated_seq: "3" } }],
        ["a contest that is no object", { contested_by: "mem_5" }],
        ["a commit that is text", { stated_seq: "3" }],
        ["commit 0", { stated_seq: 0 }],
        ["the row's own commit", { stated_seq: 4 }],
        ["a commit past the store's tip", { stated_seq: 40 }],
        [
            "a contest at a commit past the store's tip",
            { contested_by: { ...other, stated_seq: 40 } },
        ],
    ])("a mark keeps its words, and reads no earlier commit, where the newest record holds %s", async (_kind, more) => {
        const transport = correctedAndThen(captured(STATED, more));
        // What the agent's own read of another memory keeps for its next write.
        const tokens = new TokenCache();
        const token = { object_id: `mem_${"6".repeat(32)}`, known_as_of: 4 };
        tokens.rememberTokens(PROJECT, [token], 4);
        const run = commandOver(transport, undefined, tokens);
        keptItsWords(await answerOf(run(`mark_stale ${EARLIER}`)), EARLIER);
        expect(readsAsOf(transport)).toEqual([]);
        expect(tokens.get(PROJECT, token.object_id)).toEqual(token);
    });

    test("a record whose members are null is that of a correction as it was first stored", async () => {
        const transport = correctedAndThen(
            captured(STATED, { contested_by: null, stated_seq: null }),
        );
        wasReplaced(await doorsOf(transport).command(`mark_stale ${EARLIER}`), EARLIER);
    });

    /** The answer to a mark on the old rule where `answered` takes the place of the read as of the commit ahead of the correction. */
    async function markedWhere(
        answered: (transport: FakeKernelTransport, page: object) => unknown,
    ): Promise<string> {
        const transport = correctedAndThen(captured(STATED, { stated_seq: 3 }));
        const { kernel } = transport;
        const reply = kernel.reply.bind(kernel);
        kernel.reply = (call) =>
            (call.body as { as_of?: unknown }).as_of === 2
                ? answered(transport, reply(call) as object)
                : reply(call);
        return doorsOf(transport).command(`mark_stale ${EARLIER}`);
    }

    // Rejects an answer that takes the rule for replaced where nothing says so.
    test.each<[string, (transport: FakeKernelTransport) => unknown]>([
        [
            "fails",
            () => {
                throw new HostCallError("terminal", "the read went", "internal");
            },
        ],
        [
            "is answered at the tip, where the rule stands again",
            ({ kernel }) => {
                const rule = kernel.objects.get(EARLIER);
                if (rule) rule.invalidated_commit_seq = null;
                return { state: { kind: "unavailable", reason: "snapshot_diverged" } };
            },
        ],
    ])("a mark keeps its words where that read %s", async (_kind, answered) => {
        keptItsWords(await markedWhere(answered), EARLIER);
    });

    // Rejects a row that is shown to another reader than the one it was served to, or behind a store that has lost it.
    test.each<[string, (transport: FakeKernelTransport, page: object) => unknown]>([
        [
            "another daemon",
            (transport, page) => {
                Object.assign(transport, { connectionIdentity: () => "another" });
                return page;
            },
        ],
        [
            "a route of another name",
            (transport, page) => {
                transport.person = ALICE;
                return page;
            },
        ],
        [
            "another daemon, by an error",
            (transport) => {
                Object.assign(transport, { connectionIdentity: () => "another" });
                throw new HostCallError("terminal", "the read went", "internal");
            },
        ],
        [
            "a store that was put back to the commit ahead of the newest version",
            (_transport, page) => ({ ...page, tip: 3 }),
        ],
        [
            "a store that was put back behind that commit",
            ({ kernel }) => {
                kernel.objects.delete(LAST);
                kernel.tip = 1;
                return { state: { kind: "unavailable", reason: "snapshot_diverged" } };
            },
        ],
    ])("a mark is refused as one on an unknown id where that read is answered by %s", async (_kind, answered) => {
        const answer = await markedWhere(answered);
        expect(answer).toStartWith("Eidnara Memory: Preview Refused\n\n");
        expect(answer).toEndWith("(invalid:not_found)");
        for (const shown of [LAST, "clippy"]) expect(answer).not.toContain(shown);
    });

    test.each([
        1, 2, 3, 4,
    ])("OpenCode: a session that ends in reply %i is asked for nothing more, and gets no answer", async (endsAt) => {
        const lifetimes = createCommandLifetimes();
        // Its answer would take a fourth request, which reads the rule as of an earlier commit.
        const transport = revisedOnce(captured(STATED, { stated_seq: 2 }));
        const reply = transport.call.bind(transport);
        transport.call = async (args) => {
            const answer = await reply(args);
            if (transport.calls.length === endsAt) lifetimes.end("ses-doors");
            return answer;
        };
        const run = commandOver(transport, lifetimes);
        await expectSentinel(run(`mark_stale ${EARLIER}`), "eidnara-memory-mark");
        const asked = ["kernel.commit", "kernel.chain", "kernel.read", "kernel.read"];
        expect(transport.methods()).toEqual(asked.slice(0, endsAt));
        expect(readsAsOf(transport)).toEqual(endsAt === 4 ? [1] : []);
    });

    test("a dispute whose evidence is unknown is refused as it is, and calls no memory its own earlier version", async () => {
        const transport = revisedOnce();
        // The daemon answers an unknown evidence id with the word that it has for an unknown memory.
        transport.kernel.nextCommitState = { kind: "invalid", reason: "not_found" };
        const words = `mark_disputed ${NEWEST} ${evidence}`;
        expect(await doorsOf(transport).command(words)).toStartWith(
            "Eidnara Memory: Preview Refused\n\nThe named object does not exist,",
        );
    });

    test("a mark that is refused for another reason looks for no newest version", async () => {
        const transport = revisedOnce();
        transport.kernel.nextCommitState = { kind: "invalid", reason: "invalid_input" };
        const answer = await doorsOf(transport).command(`mark_stale ${EARLIER}`);
        expect(answer).toStartWith("Eidnara Memory: Preview Refused\n\n");
        expect(answer).toEndWith("(invalid:invalid_input)");
        expect(sentBehind(transport.calls).lookups).toBe(0);
    });

    const THIRD = {
        object_id: LAST,
        decision_kind: "PROJECT_RULES",
        summary: "Run clippy last.",
    };

    test("a mark that a correction overtakes behind its preview is refused at the commit, and looks for no newest version", async () => {
        const transport = revisedOnce();
        const { kernel } = transport;
        kernel.beforeCommit = () => {
            kernel.beforeCommit = null;
            kernel.seedCorrection(NEWEST, THIRD);
        };
        const answer = await doorsOf(transport).command(`mark_stale ${NEWEST} --yes`);
        expect(commitsSent(transport)).toEqual([true, false]);
        expect(answer).toStartWith("Eidnara Memory: Commit Refused\n\n");
        expect(answer).toEndWith("(invalid:not_found)");
        expect(sentBehind(transport.calls).lookups).toBe(0);
        expect(kernel.receipts.size).toBe(0);
    });

    test.each([
        "",
        " --yes",
    ])("OpenCode: a mark that was applied before the correction, given again: ID%s", async (flag) => {
        const transport = revisedOnce();
        const { calls, kernel } = transport;
        const doors = doorsOf(transport);
        await doors.command(`mark_stale ${NEWEST} --yes`);
        kernel.seedCorrection(NEWEST, THIRD);
        const [receipts, sent] = [kernel.receipts.size, calls.length];
        const answer = await doors.command(`mark_stale ${NEWEST}${flag}`);
        expect(answer).toContain(`${NEWEST} is an earlier version of ${THIRD.object_id};`);
        expect(answer).toContain(`\n/eidnara-memory-mark mark_stale ${THIRD.object_id}`);
        const commits = calls.slice(sent).filter(({ method }) => method === "kernel.commit");
        const operations = [{ op: "disposition", object_id: NEWEST, event: "mark_stale" }];
        const replaysReceipt = { preview: true, operations };
        const judgesAgain = { preview: true, operations };
        expect(commits.map(({ body }) => body)).toMatchObject([replaysReceipt, judgesAgain]);
        expect(kernel.receipts.size).toBe(receipts);
    });

    test("a mark whose first send was lost says so, and does not say that nothing was written", async () => {
        const transport = revisedOnce();
        const { kernel } = transport;
        const doors = doorsOf(transport);
        const reply = kernel.reply.bind(kernel);
        kernel.reply = (call) => {
            if (call.method !== "kernel.commit" || (call.body as { preview?: true }).preview)
                return reply(call);
            throw new HostCallError("outcome_unknown", "deadline", "request_deadline");
        };
        await doors.command(`mark_stale ${NEWEST} --yes`);
        kernel.reply = reply;
        kernel.seedCorrection(NEWEST, THIRD);
        const answer = await doors.command(`mark_stale ${NEWEST} --yes`);
        expect(answer).toStartWith("Eidnara Memory: Outcome Unknown\n\n");
        expect(answer).toContain(`\n/eidnara-memory-mark list ${NEWEST}\n`);
        expect(answer).not.toContain("Nothing was written");
    });
});

// Seat h429's finding: a person copies an id with what the line around it holds. The product's own sentences put a
// period, a semicolon or quotes behind an id, and a host's task prints its key inside the quotes of a JSON line.
describe("an_id_copied_with_the_marks_of_its_line", () => {
    /** The newest version's row as the list prints it, as the table's `TYPED_ANSWERS` holds it. */
    const ROW = `- ${NEWEST}\n  block: ${STATED}`;
    const COPIES: [string, (id: string) => string][] = [
        ["the quotes of a JSON line", (id) => `"${id}"`],
        ["the comma of a JSON line", (id) => `${id},`],
        ["the period of the sentence that names it", (id) => `${id}.`],
        ["the semicolon of the sentence that names it", (id) => `${id};`],
        ["backquotes", (id) => `\`${id}\``],
        ["capitals", (id) => id.toUpperCase()],
    ];

    // Rejects a door that answers such a word as an id of no memory, and one that writes under an id nobody typed.
    test.each(
        COPIES,
    )("OpenCode: with %s, each door answers for the memory and writes nothing", async (_marks, copy) => {
        const transport = revisedOnce(TYPED);
        const { command } = doorsOf(transport);
        for (const door of ["list", "show", "mark_stale"]) {
            const answer = await command(`${door} ${copy(NEWEST)}`);
            expect(answer).toContain(ROW);
            expect(answer).not.toContain("A rejected memory is not listed");
            expect(answer).not.toContain("invalid:not_found");
        }
        const answer = await command(`mark_stale ${copy(NEWEST)} --yes`);
        expect(answer.split("\n")).toContain(`/eidnara-memory-mark mark_stale ${NEWEST}`);
        expect(commitsSent(transport).every((isPreview) => isPreview)).toBe(true);
        expect(transport.kernel.receipts.size).toBe(0);
    });

    test("OpenCode: a word that holds an earlier id answers for the newest version", async () => {
        const { command } = doorsOf(revisedOnce(TYPED));
        for (const door of ["list", "show"]) {
            const answer = await command(`${door} ${EARLIER}.`);
            expect(answer).toContain(SENTENCE);
            expect(answer).toContain(ROW);
        }
    });

    // Rejects a door that takes a part of a longer word, or the first of two ids, for the id that was meant.
    test.each([
        `${NEWEST}0`,
        `x${NEWEST}`,
        `${NEWEST},${EARLIER}`,
        `"mem_${"0".repeat(32)}"`,
    ])("OpenCode: %s names no memory", async (word) => {
        const { command } = doorsOf(revisedOnce(TYPED));
        const answer = await command(`show ${word}`);
        expect(answer).toContain(`No memory of ${PROJECT} has "`);
        expect(answer).not.toContain(ROW);
    });
});

// Seat h429's finding: an id of the checkout's memory, asked in an OpenCode session that was started below the
// checkout's root, was answered as the id of no memory, with no word of the checkout that holds it.
describe("the_doors_of_a_session_below_a_checkouts_root", () => {
    const commandAt = (directory: string) => {
        const handler = createEidnaraCommandHandler({
            moduleClient: { call: async () => ({ ok: true }) },
            isSubagentSession: () => false,
            showToast: () => undefined,
            researcherOffText: "",
            kernelClient: clientOver(revisedOnce(TYPED)),
            namedProjectRoot: async () => directory,
            lifetimes: createCommandLifetimes(),
        });
        return (words: string) =>
            answerOf(
                handler["command.execute.before"](
                    { command: "eidnara-memory-mark", sessionID: "ses-doors", arguments: words },
                    { parts: [{ type: "text", text: "" }] },
                    {},
                ),
            );
    };

    // Rejects doors that say what the status and the search say of the two roots nowhere, and ones that say it at a root.
    test("OpenCode: the list, show and a mark name the checkout that they do not go by, and say nothing at its root", async () => {
        const tree = checkoutTree();
        try {
            const below = commandAt(tree.below);
            // The sentence that the status and the search have for these two roots (`memory-project.test.ts`).
            const sentence = `Start OpenCode at ${tree.first} to list and change its memories.`;
            for (const words of [
                "list",
                `list ${NEWEST}`,
                `show ${NEWEST}`,
                `mark_stale ${NEWEST}`,
            ])
                expect(await below(words)).toContain(sentence);
            const atRoot = commandAt(tree.first);
            for (const words of ["list", `show ${NEWEST}`, `mark_stale ${NEWEST}`])
                expect(await atRoot(words)).not.toContain("Start OpenCode at");
        } finally {
            tree.remove();
        }
    });
});
