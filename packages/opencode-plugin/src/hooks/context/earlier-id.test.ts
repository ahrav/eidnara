import { describe, expect, test } from "bun:test";
import { createCommandLifetimes } from "../../shared/command-lifetimes";
import { HostCallError } from "../../shared/host-client/errors";
import { KernelClient } from "../../shared/kernel-client";
import type { FakeKernelTransport } from "../../shared/kernel-client-testing/fake-kernel";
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
    revisedOnce,
    SENTENCE,
    STATED,
    sentBehind,
    TYPED,
} from "../../testing/earlier-id-table";
import { createEidnaraMemoryTools } from "../../tools/eidnara-memory/tools";
import { createEidnaraSearchTools } from "../../tools/eidnara-search/tools";
import { createEidnaraCommandHandler } from "./command-handler";

const clientOver =
    (transport: FakeKernelTransport) => (scope: { sessionId: string; projectRoot: string }) =>
        new KernelClient({ transport, enabled: true, ...scope });

/** What OpenCode runs for `/eidnara-memory-mark` in the session that `lifetimes` can end. */
function commandOver(transport: FakeKernelTransport, lifetimes = createCommandLifetimes()) {
    const handler = createEidnaraCommandHandler({
        moduleClient: { call: async () => ({ ok: true }) },
        isSubagentSession: () => false,
        showToast: () => undefined,
        researcherOffText: "",
        kernelClient: clientOver(transport),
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
        const answer = await doorsOf(transport).command(`${event} ${EARLIER}${evidence} --yes`);
        expect(commitsSent(transport)).toEqual([true]);
        expect(transport.kernel.receipts.size).toBe(0);
        expect(answer).toContain(`\n${REPLACED}\n`);
        // OpenCode prints the form of a line with a flag for a shell behind it.
        expect(`${answer}\n`).toContain(
            `\n${AS_WELL}\n/eidnara-memory-mark ${event} ${NEWEST}${evidence}\n`,
        );
    });

    const KEPT = `\nNothing was written. To mark the newest version, run:\n/eidnara-memory-mark mark_stale ${NEWEST}`;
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
        expect(answer).toEndWith(KEPT);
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
        expect(answer).toEndWith(KEPT);
    });

    const LAST = `mem_${"4".repeat(32)}`;
    /** The rule was corrected at the third commit of its store, and `last` took the correction's place at the fourth. */
    function correctedAndThen(last: ReturnType<typeof captured>) {
        const transport = revisedOnce(TYPED);
        const kind = { decision_kind: "PROJECT_RULES", labeled: false, summary: STATED };
        transport.kernel.seedCorrection(NEWEST, { ...kind, ...last, object_id: LAST });
        return transport;
    }
    const wasReplaced = (answer: string, asked: string) => {
        expect(answer).toContain(`\n${REPLACED.replace(NEWEST, LAST).replace(EARLIER, asked)}\n`);
        expect(answer).toEndWith(`\n${AS_WELL}\n/eidnara-memory-mark mark_stale ${LAST}`);
    };
    const keptItsWords = (answer: string, asked: string) => {
        expect(answer).toContain(`\n${asked} is an earlier version of ${LAST};`);
        expect(answer).toEndWith(KEPT.replace(NEWEST, LAST));
    };

    // Rejects a client that asks for the row ahead of the newest statement alone, where the first rule stands no more.
    test("each earlier id of a rule that was corrected twice was replaced", async () => {
        const doors = doorsOf(correctedAndThen(captured("User stated: Run clippy last.")));
        for (const asked of [EARLIER, NEWEST])
            wasReplaced(await doors.command(`mark_stale ${asked}`), asked);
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
        expect(commitsSent(transport)).toEqual([true, true]);
    });

    // Rejects an answer that takes the rule for replaced where the read as of the commit ahead of the correction
    // was not answered by the store that answered ahead of it.
    test.each([
        [
            "fails",
            () => {
                throw new HostCallError("terminal", "the read went", "internal");
            },
        ],
        [
            "meets a store that was put back to a time when the rule stood",
            () => ({ state: { kind: "unavailable", reason: "snapshot_diverged" } }),
        ],
        ["is answered under another connection", undefined],
    ])("a mark keeps its words where that read %s", async (_kind, answered) => {
        const transport = correctedAndThen(captured(STATED, { stated_seq: 3 }));
        const { kernel } = transport;
        const reply = kernel.reply.bind(kernel);
        kernel.reply = (call) => {
            if (typeof (call.body as { as_of?: unknown }).as_of !== "number") return reply(call);
            const rule = kernel.objects.get(EARLIER);
            if (rule) rule.invalidated_commit_seq = null;
            if (answered) return answered();
            Object.assign(transport, { connectionIdentity: () => "another" });
            return reply(call);
        };
        const answer = await doorsOf(transport).command(`mark_stale ${EARLIER}`);
        keptItsWords(answer, EARLIER);
    });

    test.each([
        1, 2, 3,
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
        const asked = ["kernel.commit", "kernel.chain", "kernel.read"];
        expect(transport.methods()).toEqual(asked.slice(0, endsAt));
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
        object_id: `mem_${"4".repeat(32)}`,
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
