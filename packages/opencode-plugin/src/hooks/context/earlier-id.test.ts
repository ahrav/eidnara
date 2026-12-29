import { describe, expect, test } from "bun:test";
import { createCommandLifetimes } from "../../shared/command-lifetimes";
import { HostCallError } from "../../shared/host-client/errors";
import { KernelClient } from "../../shared/kernel-client";
import type { FakeKernelTransport } from "../../shared/kernel-client-testing/fake-kernel";
import { answerOf, expectSentinel } from "../../testing/command-answer";
import {
    answersAndSent,
    answersFor,
    awayDaemon,
    commitsSent,
    type Doors,
    EARLIER,
    EARLIER_ID_ROWS,
    NEWEST,
    PROJECT,
    REVIEWED,
    revisedOnce,
    SENTENCE,
    sentBehind,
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

    test.each([
        1, 2, 3,
    ])("OpenCode: a session that ends in reply %i is asked for nothing more, and gets no answer", async (endsAt) => {
        const lifetimes = createCommandLifetimes();
        const transport = revisedOnce();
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
