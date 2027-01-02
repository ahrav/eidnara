import { describe, expect, it, spyOn } from "bun:test";
import { createHash } from "node:crypto";
import { type SessionEntry, SessionManager } from "@earendil-works/pi-coding-agent";
import { buildPagedModuleTransformPayloads } from "@eidnara/opencode/hooks/context/module-wire";
import {
    captureHistory,
    inspectReferenceableMessages,
    ReferenceableAllowance,
    TransformCaptureAdmission,
} from "@eidnara/opencode/hooks/context/transform-capture";
import type { RustModeModuleClient } from "@eidnara/opencode/hooks/context/transform-session-client";
import { HALF_CAP_BLOCKS } from "@eidnara/opencode/hooks/context/window-cap";
import {
    piCaptureMessages,
    piMessageText,
    piTypedRecordData,
    TYPED_RECORD,
} from "@eidnara/opencode/shared/memory-capture";

import memoryGolden from "../../../../crates/daemon/testdata/delivered-memory-golden.json";
import { PiBranchIndex, type PiBranchReader } from "./pi-branch";
import {
    type ChangedContext,
    changedContext,
    NOTE_LEFT_OUT,
    withChange,
} from "./pi-changed-context";
import { type PiRow, piRowSize } from "./pi-ck";
import {
    behindAnswers,
    createPiTransform,
    entryRow,
    missingTurns,
    missingTurnsNotice,
    PiAlignment,
} from "./pi-transform";

type Json = Record<string, unknown>;

let clock = 1_700_000_000_000;
const user = (text: string) => ({ role: "user" as const, content: text, timestamp: clock++ });
const assistant = (text: string, stopReason: "stop" | "error" = "stop") => ({
    role: "assistant" as const,
    content: [{ type: "text" as const, text }],
    api: "faux",
    provider: "faux",
    model: "faux-model",
    usage: {
        input: 10,
        output: 1,
        cacheRead: 0,
        cacheWrite: 0,
        totalTokens: 11,
        cost: { input: 0, output: 0, cacheRead: 0, cacheWrite: 0, total: 0 },
    },
    stopReason,
    timestamp: clock++,
});

/** Models Pi's `context` event: no system messages, and no failed response Pi omitted for a retry. */
function agentMessages(manager: SessionManager): Json[] {
    return (manager.buildSessionContext().messages as unknown as Json[]).filter(
        (m) => m.role !== "system" && !(m.role === "assistant" && m.stopReason === "error"),
    );
}

function idsOf(messages: readonly Json[], manager: PiBranchReader, branch = new PiBranchIndex()) {
    branch.sync(manager);
    const alignment = new PiAlignment(messages, branch, manager);
    return messages.map((_, index) => alignment.idAt(index));
}

describe("Pi id alignment", () => {
    it("names every message by its persisted entry id, identically after an index rebuild", () => {
        const manager = SessionManager.inMemory("/project");
        const ids = [
            manager.appendMessage(user("one")),
            manager.appendMessage(assistant("two")),
            manager.appendMessage(user("three")),
        ];
        manager.appendModelChange("faux", "faux-model");
        ids.push(manager.appendMessage(assistant("four")));
        const messages = agentMessages(manager);
        expect(idsOf(messages, manager)).toEqual(ids);
        expect(idsOf(structuredClone(messages), manager)).toEqual(ids);
    });

    it("skips a failed response Pi dropped before its retry, so no later id shifts", () => {
        const manager = SessionManager.inMemory("/project");
        const first = manager.appendMessage(user("question"));
        manager.appendMessage(assistant("overloaded", "error"));
        const retry = manager.appendMessage(assistant("answer"));
        const next = manager.appendMessage(user("follow-up"));
        expect(idsOf(agentMessages(manager), manager)).toEqual([first, retry, next]);
    });

    it("gives the latest compaction, a branch summary, and custom messages stable reserved ids", () => {
        const manager = SessionManager.inMemory("/project");
        const old = manager.appendMessage(user("old"));
        const first = manager.appendCompaction("first summary", old, 100);
        const kept = manager.appendMessage(assistant("kept"));
        const latest = manager.appendCompaction("latest summary", kept, 100);
        const note = manager.appendCustomMessageEntry("note", "custom text", true);
        const other = manager.appendCustomMessageEntry("note", "other text", true);
        const after = manager.appendMessage(user("after"));
        manager.branchWithSummary(after, "left a branch");
        const summary = manager.getLeafId() as string;
        const last = manager.appendMessage(user("last"));
        const messages = agentMessages(manager);
        expect(messages.map((message) => message.role)).toEqual([
            "compactionSummary",
            "assistant",
            "custom",
            "custom",
            "user",
            "branchSummary",
            "user",
        ]);
        const expected = [
            `eidnara:compactionSummary:${latest}`,
            kept,
            `eidnara:custom:${note}`,
            `eidnara:custom:${other}`,
            after,
            `eidnara:branchSummary:${summary}`,
            last,
        ];
        expect(idsOf(messages, manager)).toEqual(expected);
        expect(idsOf(structuredClone(messages), manager)).toEqual(expected);
        expect(idsOf(messages, manager)).not.toContain(`eidnara:compactionSummary:${first}`);
    });

    it("matches a live custom message stamped before its entry was written", () => {
        const manager = SessionManager.inMemory("/project");
        const question = manager.appendMessage(user("question"));
        const note = manager.appendCustomMessageEntry(
            "note",
            [{ type: "text", text: "hint" }],
            false,
        );
        const messages = agentMessages(manager);
        // Pi stamps a live custom message when it is created, before the entry is appended.
        messages[1] = { ...messages[1], timestamp: (messages[1]?.timestamp as number) - 5 };
        expect(idsOf(messages, manager)).toEqual([question, `eidnara:custom:${note}`]);
    });

    it("leaves a custom message unnamed when its type or content differs from the entry", () => {
        for (const change of [{ customType: "other" }, { content: "edited" }]) {
            const manager = SessionManager.inMemory("/project");
            manager.appendMessage(user("question"));
            manager.appendCustomMessageEntry("note", "custom text", true);
            const last = manager.appendMessage(user("after"));
            const messages = agentMessages(manager);
            messages[1] = { ...messages[1], ...change };
            expect(idsOf(messages, manager)).toEqual([undefined, undefined, last]);
        }
    });

    it("leaves a branch summary unnamed when its summary or origin differs from the entry", () => {
        for (const change of [{ summary: "other summary" }, { fromId: "elsewhere" }]) {
            const manager = SessionManager.inMemory("/project");
            const question = manager.appendMessage(user("question"));
            manager.branchWithSummary(question, "left a branch");
            const last = manager.appendMessage(user("after"));
            const messages = agentMessages(manager);
            expect(messages.map((message) => message.role)).toEqual([
                "user",
                "branchSummary",
                "user",
            ]);
            messages[1] = { ...messages[1], ...change };
            expect(idsOf(messages, manager)).toEqual([undefined, undefined, last]);
        }
    });

    it("leaves every slot before a mismatch unnamed", () => {
        const manager = SessionManager.inMemory("/project");
        manager.appendMessage(user("one"));
        const two = manager.appendMessage(user("two"));
        const messages = agentMessages(manager);
        messages[0] = { ...messages[0], timestamp: 1 };
        expect(idsOf(messages, manager)).toEqual([undefined, two]);
    });

    it("names a tool result by the entry that answers the same tool call", () => {
        const manager = SessionManager.inMemory("/project");
        manager.appendMessage(user("run both"));
        const at = clock++;
        const result = (toolCallId: string) => ({
            role: "toolResult" as const,
            toolCallId,
            toolName: "bash",
            content: [{ type: "text" as const, text: toolCallId }],
            isError: false,
            timestamp: at,
        });
        const first = manager.appendMessage(result("call-a"));
        const second = manager.appendMessage(result("call-b"));
        const messages = agentMessages(manager);
        expect(idsOf(messages, manager).slice(1)).toEqual([first, second]);
        // Two results of one millisecond that reach the handler in the other order take no
        // entry's id: each slot's entry answers another call.
        const swapped = [messages[0] as Json, messages[2] as Json, messages[1] as Json];
        expect(idsOf(swapped, manager)).toEqual([undefined, undefined, undefined]);
    });
});

function syntheticBranch(count: number): {
    reader: PiBranchReader & { reads: number };
    messages: Json[];
    append(): void;
    navigate(n: number): void;
} {
    const entries = new Map<string, SessionEntry>();
    const messages: Json[] = [];
    let leaf: string | null = null;
    const append = () => {
        const n = entries.size + 1;
        const message = { role: n % 2 ? "user" : "assistant", content: `m${n}`, timestamp: n };
        const id = `e${n}`;
        entries.set(id, {
            type: "message",
            id,
            parentId: leaf,
            timestamp: new Date(n).toISOString(),
            message,
        } as unknown as SessionEntry);
        messages.push(message);
        leaf = id;
    };
    for (let index = 0; index < count; index += 1) append();
    const reader = {
        reads: 0,
        getLeafId: () => leaf,
        getEntry(id: string) {
            reader.reads += 1;
            return entries.get(id);
        },
    };
    const navigate = (n: number) => {
        leaf = `e${n}`;
        messages.length = n;
    };
    return { reader, messages, append, navigate };
}

describe("Pi per-turn work", () => {
    it.each([
        10_000, 100_000, 1_000_000,
    ])("is bounded by the new entries and the window at %i entries", (count) => {
        const { reader, messages, append } = syntheticBranch(count);
        const branch = new PiBranchIndex();
        expect(branch.sync(reader)).toBe(count);
        for (let index = 0; index < 3; index += 1) append();
        reader.reads = 0;
        expect(branch.sync(reader)).toBe(3);
        expect(reader.reads).toBe(3);
        reader.reads = 0;
        const alignment = new PiAlignment(messages, branch, reader);
        const window = 300;
        expect(alignment.idAt(messages.length - window)).toBe(`e${count + 3 - window + 1}`);
        expect(alignment.entriesRead).toBe(window);
        expect(reader.reads).toBe(window);
    }, 60_000);

    it("rewalks only from a navigated leaf to the branch point", () => {
        const manager = SessionManager.inMemory("/project");
        const ids = Array.from({ length: 6 }, (_, n) => manager.appendMessage(user(`m${n}`)));
        const branch = new PiBranchIndex();
        branch.sync(manager);
        manager.branch(ids[2] as string);
        expect(branch.sync(manager)).toBe(0);
        expect(branch.length).toBe(3);
        const fresh = manager.appendMessage(user("fresh"));
        expect(branch.sync(manager)).toBe(1);
        expect(idsOf(agentMessages(manager), manager, branch)).toEqual([...ids.slice(0, 3), fresh]);
    });
});

type Reply = (body: Json) => unknown;

function fakeTransport(replies: Record<string, Reply[]>) {
    const calls: { method: string; body: Json }[] = [];
    const client: RustModeModuleClient = {
        async call({ method, body }) {
            calls.push({ method, body: body as Json });
            const reply = replies[method]?.shift();
            if (!reply) throw new Error(`no scripted reply for ${method}`);
            return reply(body as Json);
        },
    };
    return { client, calls };
}

const m0 = { id: "eidnara:synthetic:m0", message: { role: "user", content: "m0", timestamp: 0 } };

function foldReply(
    boundary: { mid: string; sequence: number } | null,
    text = "m0",
    ...behind: Json[]
): Reply {
    const lead = { ...m0, message: { ...m0.message, content: text } };
    return (body) => ({
        status: "ok",
        action: "HARD",
        boundary,
        base_revision: body.base_revision,
        output_revision: `out-${String(body.base_revision)}`,
        operations: [
            { op: "insert", values: [lead, ...behind] },
            {
                op: "keep",
                source: "input",
                start: 0,
                count: (body.native_messages as unknown[]).length,
            },
        ],
    });
}

function passOver(
    manager: PiBranchReader,
    messages: readonly Json[],
    branch = new PiBranchIndex(),
) {
    return {
        sessionId: "ses",
        messages,
        reader: manager,
        projectRoot: "/project",
        eidnaraFolds: true,
        contextLimit: undefined,
        fields: () => ({ model_key: "faux/faux-model" }),
        branch,
    };
}

/**
 * For tests of the wait alone: a request waits for a summary from 10,000 tokens on, and the gate stays out of it up to
 * 20,000. No window of a model gives these two.
 */
const WAITS_BY_10_000 = {
    contextLimit: 20_000,
    fields: () => ({ model_key: "faux/faux-model", geometry: { usable_hard: 10_000 } }),
};

function transformOver(client: RustModeModuleClient, branch: PiBranchIndex) {
    return createPiTransform({
        moduleClient: client,
        branchOf: () => branch,
        captureAdmission: new TransformCaptureAdmission(),
    });
}

describe("turns that a summary of another branch hides", () => {
    /** Two turns, then two branches of two turns each; the session stands on the first of them. */
    function branched(from: "the second prompt" | "the first prompt" = "the second prompt") {
        const manager = SessionManager.inMemory("/project");
        const turn = (name: string) => {
            manager.appendMessage(user(`prompt ${name}`));
            return manager.appendMessage(assistant(`answer ${name}`));
        };
        const shared = turn("0");
        const first = turn("1");
        const tip = turn("2");
        if (from === "the second prompt") manager.branch(shared);
        else manager.resetLeaf();
        const left = turn("of the other branch");
        manager.branch(tip);
        const branch = new PiBranchIndex();
        branch.sync(manager);
        const behind = (...ends: string[]) => {
            const anchors = ends.map((mid, at) => ({ mid, sequence: ends.length - at }));
            return missingTurns(anchors, branch, manager);
        };
        return { manager, shared, first, tip, left, branch, behind };
    }

    it("are found by an end off the branch under a newer one on it, behind the prompt where the branches part", () => {
        const { behind, tip, left, shared } = branched();
        expect(behind(tip, left, shared)).toEqual({ prompt: "prompt 1", end: left });
        expect(behind(tip, left)?.prompt).toBe("prompt 1");
        const edited = branched("the first prompt");
        expect(edited.behind(edited.tip, edited.left)?.prompt).toBe("prompt 0");
    });

    it("are found behind the earliest of several branches, and where Pi has compacted the branch", () => {
        const { manager, branch, behind, shared, first, tip, left } = branched();
        manager.branch(first);
        manager.appendMessage(user("prompt of a third branch"));
        const later = manager.appendMessage(assistant("answer"));
        manager.branch(tip);
        manager.appendCompaction("a history", tip, 100);
        branch.sync(manager);
        expect(behind(tip, later, first)).toEqual({ prompt: "prompt 2", end: later });
        for (const ends of [
            [later, left],
            [left, later],
            [later, "gone", left],
        ])
            expect(behind(tip, ...ends, shared)).toEqual({
                prompt: "prompt 1",
                end: ends[0] as string,
            });
    });

    it("are none where each end is on the branch, behind a move, and where the session lacks the entry", () => {
        const { manager, behind, tip, first, left, shared } = branched();
        const aheadOfLeft = manager.getEntry(left)?.parentId ?? "";
        expect(behind()).toBeUndefined();
        expect(behind(tip, first, shared)).toBeUndefined();
        expect(behind(left, aheadOfLeft, shared)).toBeUndefined();
        expect(behind(tip, aheadOfLeft, shared)).toBeDefined();
        expect(behind(tip, "gone", shared)).toBeUndefined();
    });

    /** `manager` with `parents` in place of what its file says, and a count of the entries that were read. */
    function damaged(manager: SessionManager, parents: Record<string, string>) {
        const counted = { reads: 0 };
        const reader = {
            getLeafId: () => manager.getLeafId(),
            getEntry(id: string) {
                counted.reads += 1;
                const entry = manager.getEntry(id);
                return entry && id in parents ? { ...entry, parentId: parents[id] } : entry;
            },
        } as PiBranchReader;
        return { reader, counted };
    }

    it("are none by a branch whose file leads in a circle, and are found by a sound one beside it", async () => {
        const { manager, branch, shared, first, tip, left } = branched();
        const aheadOfLeft = manager.getEntry(left)?.parentId ?? "";
        manager.branch(first);
        manager.appendMessage(user("prompt of a third branch"));
        const sound = manager.appendMessage(assistant("answer"));
        manager.branch(tip);
        branch.sync(manager);
        const anchors = (...ends: string[]) =>
            ends.map((mid, at) => ({ mid, sequence: ends.length - at }));
        for (const parents of [{ [left]: left }, { [aheadOfLeft]: left }]) {
            const { reader } = damaged(manager, parents);
            const found = (...ends: string[]) => missingTurns(anchors(...ends), branch, reader);
            expect(found(tip, left, shared)).toBeUndefined();
            for (const ends of [
                [left, sound],
                [sound, left],
            ])
                expect(found(tip, ...ends)).toEqual({ prompt: "prompt 2", end: sound });
            const transport = fakeTransport({
                "transform.boundary": [() => ({ anchors: anchors(tip, left, shared) })],
                transform: [foldReply({ mid: tip, sequence: 3 })],
            });
            const pass = { ...passOver(manager, agentMessages(manager), branch), reader };
            const result = await transformOver(transport.client, branch).run(pass);
            expect(result.outcome?.kind).toBe("applied");
            expect(result.missing).toBeUndefined();
        }
    });

    it("are looked for in each entry once, however many summaries end on the other branch", () => {
        const { manager, branch, tip } = branched();
        manager.resetLeaf();
        const ends = Array.from({ length: 60 }, (_, n) => manager.appendMessage(user(`way ${n}`)));
        manager.branch(tip);
        branch.sync(manager);
        const { reader, counted } = damaged(manager, {});
        const anchors = [tip, ...ends.toReversed()].map((mid, at) => ({ mid, sequence: 61 - at }));
        const found = missingTurns(anchors, branch, reader);
        expect(found).toEqual({ prompt: "prompt 0", end: ends.at(-1) as string });
        expect(counted.reads).toBeLessThan(70);
    });

    it("are told by a pass that asks for the ends", async () => {
        const { manager, branch, tip, left, shared } = branched();
        const anchors = [tip, left, shared].map((mid, at) => ({ mid, sequence: 3 - at }));
        const newest = { mid: tip, sequence: 3 };
        const transport = fakeTransport({
            "transform.boundary": [() => ({ anchors })],
            transform: [foldReply(newest), foldReply(newest)],
        });
        const pass = passOver(manager, agentMessages(manager), branch);
        const transform = transformOver(transport.client, branch);
        expect((await transform.run(pass)).missing?.prompt).toBe("prompt 1");
        expect((await transform.run(pass)).missing).toBeUndefined();
    });

    it("are told by no pass that was declined, and by the next one that is applied", async () => {
        const { manager, branch, tip, left } = branched();
        const newest = { mid: tip, sequence: 2 };
        const page: Reply = () => ({ anchors: [newest, { mid: left, sequence: 1 }] });
        const transport = fakeTransport({
            "transform.boundary": [page, page],
            transform: [() => ({ status: "session_busy" }), foldReply(newest)],
        });
        const pass = passOver(manager, agentMessages(manager), branch);
        const transform = transformOver(transport.client, branch);
        const declined = await transform.run(pass);
        expect(declined.outcome?.kind).toBe("declined");
        expect(declined.missing).toBeUndefined();
        expect((await transform.run(pass)).missing).toEqual({ prompt: "prompt 1", end: left });
    });

    it("are none where the summaries are gone by the time that the pass is made", async () => {
        const short = SessionManager.inMemory("/project");
        const left = short.appendMessage(user("another way"));
        short.resetLeaf();
        // The newest summary ended on the first message, at which a pass without one begins too.
        const first = short.appendMessage(user("prompt 0"));
        for (const { manager, ends } of [
            { manager: short, ends: [first, left] },
            ...[branched()].map(({ manager, tip, left }) => ({ manager, ends: [tip, left] })),
        ]) {
            const branch = new PiBranchIndex();
            branch.sync(manager);
            const anchors = ends.map((mid, at) => ({ mid, sequence: 2 - at }));
            expect(missingTurns(anchors, branch, manager)).toBeDefined();
            const transport = fakeTransport({
                "transform.boundary": [() => ({ anchors }), () => ({ anchors: [] })],
                transform: [() => ({ status: "boundary_unknown" }), rawReply],
            });
            const messages = agentMessages(manager);
            const pass = passOver(manager, messages, branch);
            const result = await transformOver(transport.client, branch).run(pass);
            expect(result.outcome?.kind).toBe("applied");
            expect(result.missing).toBeUndefined();
        }
    });

    it("are none where Pi's own compaction keeps less than the newest summary leaves", async () => {
        for (const isHeld of [true, false]) {
            const { manager, branch, tip, left } = branched();
            manager.appendMessage(user("prompt 3"));
            const behind = manager.appendMessage(assistant("answer 3"));
            manager.appendCompaction("Pi's own summary", isHeld ? tip : behind, 100);
            const newest = { mid: tip, sequence: 2 };
            const transport = fakeTransport({
                "transform.boundary": [
                    () => ({ anchors: [newest, { mid: left, sequence: 1 }] }),
                    () => ({ anchors: [] }),
                ],
                transform: [isHeld ? foldReply(newest) : rawReply],
            });
            const pass = passOver(manager, agentMessages(manager), branch);
            const result = await transformOver(transport.client, branch).run(pass);
            expect(result.outcome?.kind).toBe("applied");
            const sent = transport.calls.find(({ method }) => method === "transform");
            expect(sent?.body.boundary).toEqual(isHeld ? newest : null);
            expect(result.missing?.end).toBe(isHeld ? left : undefined);
        }
    });

    it("are none in a project that has turned Eidnara's folds off", async () => {
        const { manager, branch, tip, left } = branched();
        const anchors = [tip, left].map((mid, at) => ({ mid, sequence: 2 - at }));
        const transport = fakeTransport({
            "transform.boundary": [() => ({ anchors })],
            transform: [rawReply],
        });
        const pass = passOver(manager, agentMessages(manager), branch);
        const transform = transformOver(transport.client, branch);
        const result = await transform.run({ ...pass, eidnaraFolds: false });
        expect(transport.calls.map((call) => call.method)).toContain("transform.boundary");
        expect(result.outcome?.kind).toBe("applied");
        expect(result.missing).toBeUndefined();
    });

    it("are named by the start of the prompt, on one line", () => {
        const notice = (prompt: string) => missingTurnsNotice({ prompt, end: "m1" });
        expect(notice("fix\n  the login")).toContain("behind your prompt “fix the login”.");
        expect(notice("word ".repeat(1_000)).length).toBeLessThan(400);
        expect(notice(" \n")).toContain("behind an earlier prompt of yours.");
    });
});

describe("Pi publication by return", () => {
    function session() {
        const manager = SessionManager.inMemory("/project");
        manager.appendMessage(user("old"));
        const kept = manager.appendMessage(assistant("kept"));
        manager.appendCompaction("pi summary", kept, 100);
        const head = manager.appendMessage(user("head"));
        manager.appendMessage(assistant("reply"));
        manager.appendMessage(user("now"));
        return { manager, head };
    }

    it("returns the applied values over the captured window and nothing before its head", async () => {
        const { manager, head } = session();
        const messages = agentMessages(manager);
        const transport = fakeTransport({
            "transform.boundary": [() => ({ anchors: [{ mid: head, sequence: 2 }] })],
            transform: [foldReply({ mid: head, sequence: 2 })],
        });
        const pass = passOver(manager, messages);
        const result = await transformOver(transport.client, pass.branch).run(pass);
        expect(result.outcome).toEqual({ kind: "applied", boundary: { mid: head, sequence: 2 } });
        const sent = transport.calls.find((call) => call.method === "transform")?.body ?? {};
        expect(sent.serializer_profile).toBe("pi");
        expect((sent.native_messages as { id: string }[]).map((row) => row.id)[0]).toBe(head);
        expect(result.messages).toEqual([m0.message, ...messages.slice(2)]);
        expect(JSON.stringify(result.messages)).not.toContain("pi summary");
    });

    for (const [left, grows] of [
        ["no message of the user", false],
        ["a short one", true],
    ] as const) {
        it(`${grows ? "goes" : "does not go"} over the limit behind a compaction with ${left} left in it`, async () => {
            const manager = SessionManager.inMemory("/project");
            manager.appendMessage(user("old"));
            // 300,000 bytes, over the estimate of the limit below without what the pass adds.
            const kept = manager.appendMessage(assistant("word ".repeat(60_000)));
            manager.appendCompaction("pi summary", kept, 100);
            if (grows) manager.appendMessage(user("next"));
            const reply = foldReply({ mid: kept, sequence: 1 });
            const transport = fakeTransport({
                "transform.boundary": [() => ({ anchors: [] })],
                transform: [(body) => ({ ...(reply(body) as Json), boundary: null })],
            });
            const pass = { ...passOver(manager, agentMessages(manager)), contextLimit: 100_000 };
            const result = await transformOver(transport.client, pass.branch).run(pass);
            expect(result.messages !== undefined).toBe(grows);
        });
    }

    /**
     * Two passes over one session. The first is held at the delivery of its note, and what it
     * published has to be there while it waits, ahead of the second.
     */
    async function overlapping(first: Json, second: (head: string) => Reply[]) {
        const manager = SessionManager.inMemory("/project");
        manager.appendMessage(user("early"));
        const older = manager.appendMessage(assistant("reply"));
        const head = manager.appendMessage(user("head"));
        manager.appendMessage(assistant("reply"));
        manager.appendMessage(user("now"));
        const held = Promise.withResolvers<void>();
        const entered = Promise.withResolvers<void>();
        const transport = fakeTransport({
            "transform.boundary": [() => ({ anchors: [] })],
            transform: [
                (body) => ({
                    ...(foldReply({ mid: older, sequence: 1 }, "older m0")(body) as Json),
                    ...first,
                    note_deliveries: [{ transform_pass_id: "pass-1" }],
                }),
                ...second(head),
            ],
            "transform.ack": [
                async () => {
                    entered.resolve();
                    await held.promise;
                    return { ok: true };
                },
            ],
        });
        const pass = passOver(manager, agentMessages(manager));
        const transform = transformOver(transport.client, pass.branch);
        const running = transform.run(pass);
        await entered.promise;
        const settle = async () => {
            held.resolve();
            expect((await running).outcome?.kind).toBe("applied");
        };
        try {
            expect(transform.folds("ses")).toBe(true);
            const published = transform.eviction("ses", manager, 42);
            if (first.boundary === null) expect(published).toBeUndefined();
            else
                expect(published).toMatchObject({
                    summary: "older m0",
                    firstKeptEntryId: older,
                    details: { sequence: 1 },
                });
            return { transform, manager, head, newer: await transform.run(pass), settle };
        } catch (error) {
            await settle();
            throw error;
        }
    }

    for (const [name, reply] of [
        ["no boundary", { boundary: null }],
        ["an older boundary", {}],
    ] as const) {
        it(`keeps a newer pass's eviction while a pass with ${name} delivers its note`, async () => {
            const { transform, manager, head, settle } = await overlapping(reply, (mid) => [
                foldReply({ mid, sequence: 2 }),
            ]);
            const eviction = transform.eviction("ses", manager, 42);
            expect(eviction).toMatchObject({ firstKeptEntryId: head, details: { sequence: 2 } });
            await settle();
            expect(transform.eviction("ses", manager, 42)).toEqual(eviction);
        });
    }

    it("leaves compactions to Pi after a declined pass that ends ahead of an applied one", async () => {
        // No reply is scripted for the second pass, so Pi keeps its own array.
        const { transform, newer, settle } = await overlapping({}, () => []);
        expect(newer.messages).toBeUndefined();
        expect(transform.folds("ses")).toBe(false);
        await settle();
        expect(transform.folds("ses")).toBe(false);
    });

    it("ends with the turn that the user stops, and says nothing then of who compacts the session", async () => {
        const { manager, head } = session();
        const boundary = { mid: head, sequence: 2 };
        const stop = new AbortController();
        const asked = Promise.withResolvers<void>();
        const transport = fakeTransport({
            "transform.boundary": Array.from({ length: 2 }, () => () => ({ anchors: [boundary] })),
            transform: [
                () => {
                    asked.resolve();
                    return new Promise(() => undefined);
                },
                foldReply(boundary),
            ],
        });
        const pass = passOver(manager, agentMessages(manager));
        // The transport ends a call whose signal is aborted, whatever the daemon does.
        const client: RustModeModuleClient = {
            call: (args) =>
                Promise.race([
                    transport.client.call(args),
                    new Promise((_, reject) =>
                        args.signal?.addEventListener("abort", () => reject(args.signal?.reason)),
                    ),
                ]),
        };
        const transform = transformOver(client, pass.branch);
        const stopped = transform.run({ ...pass, turn: stop.signal });
        await asked.promise;
        expect(transform.folds("ses")).toBe(false);
        stop.abort();
        const { messages, outcome } = await stopped;
        expect({ messages, outcome }).toEqual({
            messages: undefined,
            outcome: { kind: "declined", servedLastApplied: false },
        });
        expect(transform.folds("ses")).toBe(true);
        // The same turn's signal, aborted by now, lets no other pass begin.
        expect((await transform.run({ ...pass, turn: stop.signal })).messages).toBeUndefined();
        expect((await transform.run(pass)).outcome).toEqual({ kind: "applied", boundary });
    });

    it("keeps Pi's array and the older boundary where the first message does not read", async () => {
        const manager = SessionManager.inMemory("/project");
        manager.appendMessage(user("early"));
        const older = manager.appendMessage(assistant("reply"));
        const head = manager.appendMessage(user("head"));
        manager.appendMessage(assistant("reply"));
        manager.appendMessage(user("now"));
        const boundary = { mid: older, sequence: 1 };
        const malformed: Reply = (body) => {
            const reply = foldReply({ mid: head, sequence: 2 })(body) as { operations: Json[] };
            const lead = { ...m0, message: { ...m0.message, content: [null] } };
            return {
                ...reply,
                note_deliveries: [{ transform_pass_id: "pass-2" }],
                operations: [{ op: "insert", values: [lead] }, reply.operations[1]],
            };
        };
        const transport = fakeTransport({
            "transform.boundary": [() => ({ anchors: [] })],
            transform: [foldReply(boundary), malformed, foldReply(boundary)],
            "transform.nack": [() => ({ ok: true })],
        });
        const pass = passOver(manager, agentMessages(manager));
        const transform = transformOver(transport.client, pass.branch);
        expect((await transform.run(pass)).outcome?.kind).toBe("applied");
        const eviction = transform.eviction("ses", manager, 42);
        expect(eviction?.details).toMatchObject({ sequence: 1 });

        const refused = await transform.run(pass);
        expect(refused.messages).toBeUndefined();
        expect(refused.outcome).toEqual({ kind: "declined", servedLastApplied: false });
        expect(transform.eviction("ses", manager, 42)).toEqual(eviction);
        expect(transport.calls.at(-1)?.method).toBe("transform.nack");
        // The next pass declares the boundary of the last one that was published.
        await transform.run(pass);
        expect(transport.calls.at(-1)?.body.boundary).toEqual(boundary);
    });

    it("returns nothing when the pass declines, so Pi keeps its array", async () => {
        const { manager } = session();
        const transport = fakeTransport({
            "transform.boundary": [
                () => {
                    throw new Error("daemon unavailable");
                },
            ],
        });
        const pass = passOver(manager, agentMessages(manager));
        const result = await transformOver(transport.client, pass.branch).run(pass);
        expect(result.outcome?.kind).toBe("declined");
        expect(result.messages).toBeUndefined();
    });

    it("returns nothing when a pass after an applied one declines", async () => {
        const { manager, head } = session();
        const transport = fakeTransport({
            "transform.boundary": [() => ({ anchors: [{ mid: head, sequence: 2 }] })],
            transform: [
                foldReply({ mid: head, sequence: 2 }),
                () => ({ status: "error", code: "session_busy", message: "busy" }),
            ],
        });
        const branch = new PiBranchIndex();
        const transform = transformOver(transport.client, branch);
        const first = await transform.run(passOver(manager, agentMessages(manager), branch));
        expect(first.outcome?.kind).toBe("applied");
        manager.appendMessage(assistant("more"));
        const second = await transform.run(passOver(manager, agentMessages(manager), branch));
        expect(second.outcome).toEqual({ kind: "declined", servedLastApplied: false });
        expect(second.messages).toBeUndefined();
    });

    it.each([
        10_000, 1_000_000,
    ])("reads only new entries and the window at %i entries", async (count) => {
        const { reader, messages, append } = syntheticBranch(count);
        const window = 300;
        const anchor = { mid: `e${count - window + 1}`, sequence: 7 };
        const transport = fakeTransport({
            "transform.boundary": [() => ({ anchors: [anchor] })],
            transform: [foldReply(anchor), foldReply(anchor)],
        });
        const branch = new PiBranchIndex();
        const transform = transformOver(transport.client, branch);
        await transform.run(passOver(reader, messages, branch));
        append();
        append();
        const steady = await transform.run(passOver(reader, messages, branch));
        expect(steady.outcome?.kind).toBe("applied");
        expect(steady.branchEntriesVisited).toBe(2);
        expect(steady.entriesAligned).toBe(window + 2);
        const sent = transport.calls.filter((call) => call.method === "transform").at(-1)?.body;
        expect((sent?.native_messages as unknown[]).length).toBe(window + 2);
    }, 60_000);

    it.each([
        [1_000, false],
        [10_000, false],
        [10_000, true],
    ] as const)("aligns only the counted window at %i entries with an off-branch receipt: %s", async (count, offBranch) => {
        const messages = Array.from({ length: count }, (_, index) =>
            index === count - 2
                ? { ...assistant("answered"), timestamp: index + 1 }
                : { ...user(`m${index + 1}`), timestamp: index + 1 },
        );
        const window = 8;
        const anchor = { mid: `e${count - window + 1}`, sequence: 7 };
        const branch = new PiBranchIndex();
        const reader = branchOver(messages);
        expect(branch.sync(reader)).toBe(count);
        const transport = fakeTransport({
            "transform.boundary": [() => ({ anchors: [anchor] })],
            transform: [foldReply(anchor), foldReply(anchor)],
        });
        const transform = transformOver(transport.client, branch);
        if (offBranch) {
            const departed = [...messages, user("a prompt on another branch")];
            const seeded = await transform.run(passOver(branchOver(departed), departed, branch));
            expect(seeded.outcome).toEqual({ kind: "applied", boundary: anchor });
        }
        const result = await transform.run({
            ...passOver(reader, messages, branch),
            contextLimit: 1_000,
            longestInput: 1_000,
            model: { provider: "faux", id: "faux-model" },
        });
        expect(result.outcome).toEqual({ kind: "applied", boundary: anchor });
        expect(result.branchEntriesVisited).toBe(0);
        expect(result.entriesAligned).toBe(window);
        const sent = transport.calls.at(-1)?.body;
        expect((sent?.native_messages as unknown[]).length).toBe(window);
    });

    // The request before stands on the branch in both cases, so it is looked for. A far one is behind the 4,096 slots
    // that a pass reads for it: the look ends there, and the provider's count is compared with nothing.
    it.each([
        ["far behind the newest messages", 100, 1],
        ["next to the newest messages", 9_998, 2],
    ] as const)("looks for a request no further than 4,096 slots back, and counts by one that stands %s", async (_, at, asks) => {
        const count = 10_000;
        const counted = { ...assistant("").usage, input: 9_800 };
        const messages: Json[] = Array.from({ length: count }, (_, index) => ({
            ...user(`m${index + 1}`),
            timestamp: index + 1,
        }));
        messages[count - 2] = { ...assistant("answered"), usage: counted };
        messages[count - 1] = user("x y ".repeat(875));
        const window = 8;
        const anchor = { mid: `e${count - window + 1}`, sequence: 7 };
        // The daemon names no fold while the session ends ahead of the anchor, and Pi's own array goes out then.
        const isFar = at <= count - window;
        const listed = () => ({ anchors: [anchor] });
        const transport = fakeTransport({
            "transform.boundary": isFar ? [() => ({ anchors: null }), listed] : [listed],
            transform: [foldReply(anchor), foldReply(anchor), foldReply(anchor)],
        });
        const branch = new PiBranchIndex();
        const transform = transformOver(transport.client, branch);
        const run = (context: readonly Json[]) =>
            transform.run({
                ...passOver(branchOver(context), context, branch),
                ...WAITS_BY_10_000,
                model: { provider: "faux", id: "faux-model" },
            });
        const before = await run(messages.slice(0, at));
        expect(before.outcome?.kind).toBe(isFar ? "declined" : "applied");
        const sent = () => transport.calls.filter(({ method }) => method === "transform").length;
        const asked = sent();

        const result = await run(messages);
        expect(result.outcome).toEqual({ kind: "applied", boundary: anchor });
        expect(sent() - asked).toBe(asks);
        const looked = result.entriesAligned - window;
        if (isFar) expect([looked > 4_000, looked <= 4_096]).toEqual([true, true]);
        else expect(looked).toBe(0);
    });

    it.each([
        10_000, 1_000_000,
    ])("aligns only the window after a navigation drops the boundary at %i entries", async (count) => {
        const { reader, messages, navigate } = syntheticBranch(count);
        const window = 300;
        const newer = { mid: `e${count - window + 1}`, sequence: 8 };
        const older = { mid: `e${count - 2 * window + 1}`, sequence: 7 };
        const transport = fakeTransport({
            "transform.boundary": [
                () => ({ anchors: [newer, older] }),
                () => ({ anchors: [newer, older] }),
            ],
            transform: [foldReply(newer), foldReply(older)],
        });
        const branch = new PiBranchIndex();
        const transform = transformOver(transport.client, branch);
        expect((await transform.run(passOver(reader, messages, branch))).outcome?.kind).toBe(
            "applied",
        );
        navigate(count - window);
        const navigated = await transform.run(passOver(reader, messages, branch));
        expect(navigated.outcome).toEqual({ kind: "applied", boundary: older });
        expect(navigated.entriesAligned).toBe(window);
        const sent = transport.calls.filter((call) => call.method === "transform").at(-1)?.body;
        expect((sent?.native_messages as { id: string }[])[0]?.id).toBe(older.mid);
    }, 60_000);

    it("looks for no earlier output where a navigation dropped the boundary and the walk fails", async () => {
        const count = 10_000;
        const { reader, messages, navigate } = syntheticBranch(count);
        const anchor = { mid: `e${count - 299}`, sequence: 8 };
        const transport = fakeTransport({
            "transform.boundary": [
                () => ({ anchors: [anchor] }),
                () => {
                    throw new Error("the connection is lost");
                },
            ],
            transform: [foldReply(anchor)],
        });
        const branch = new PiBranchIndex();
        const transform = transformOver(transport.client, branch);
        expect((await transform.run(passOver(reader, messages, branch))).outcome?.kind).toBe(
            "applied",
        );
        navigate(count - 300);
        const failed = await transform.run(passOver(reader, messages, branch));
        expect(failed.outcome).toEqual({ kind: "declined", servedLastApplied: false });
        expect(failed.messages).toBeUndefined();
        // The newest entry is read to know the request that goes out unchanged.
        expect(failed.entriesAligned).toBeLessThanOrEqual(1);
    });
});

function branchOver(messages: readonly Json[]): PiBranchReader {
    const entries = new Map<string, SessionEntry>();
    let leaf: string | null = null;
    for (const [index, message] of messages.entries()) {
        const id = `e${index + 1}`;
        entries.set(id, {
            type: "message",
            id,
            parentId: leaf,
            timestamp: new Date(index + 1).toISOString(),
            message,
        } as unknown as SessionEntry);
        leaf = id;
    }
    return { getLeafId: () => leaf, getEntry: (id) => entries.get(id) };
}

const toolCall = (id: string) => ({
    ...assistant(""),
    content: [{ type: "toolCall", id, name: "read", arguments: { path: "a.ts" } }],
    stopReason: "toolUse",
});
const toolResult = (id: string) => ({
    role: "toolResult",
    toolCallId: id,
    toolName: "read",
    content: [{ type: "text", text: "ok" }],
    isError: false,
    timestamp: clock++,
});

function rawReply(body: Json) {
    return {
        status: "ok",
        action: "SOFT",
        boundary: null,
        base_revision: body.base_revision,
        output_revision: `raw-${String(body.base_revision)}`,
        operations: [
            {
                op: "keep",
                source: "input",
                start: 0,
                count: (body.native_messages as unknown[]).length,
            },
        ],
    };
}

/** The rows of the first window that a branch over `messages` sends; the rest is published behind it. */
async function firstWindow(messages: Json[]): Promise<{ id: string; role: unknown }[]> {
    const transport = fakeTransport({
        "transform.boundary": [() => ({ anchors: [] })],
        transform: [rawReply],
    });
    const reader = branchOver(messages);
    const pass = passOver(reader, messages);
    const result = await transformOver(transport.client, pass.branch).run(pass);
    expect(result.outcome?.kind).toBe("applied");
    expect(result.messages).toEqual(messages);
    const sent = transport.calls.find((call) => call.method === "transform")?.body ?? {};
    return (sent.native_messages as PiRow[]).map((row) => ({
        id: row.id,
        role: row.message.role,
    }));
}

describe("a tool's details that are no plain JSON", () => {
    let calls = 0;
    const hooked = {
        get value() {
            calls += 1;
            return 1;
        },
        toJSON() {
            calls += 1;
            return {};
        },
    };
    // Rejects a pass that is refused for a value which no provider is sent, for as long as Pi runs, one that calls it, and
    // one that takes Pi's record of a script's calls away with it: by that record the daemon tells a transient result.
    it.each([
        ["a date", { value: new Date(0) }],
        ["a map", new Map([["a", 1]])],
        ["no number", { value: Number.NaN }],
        ["an element left out", [undefined, 1]],
        ["bytes", new Uint8Array([7])],
        ["code", hooked],
    ])("keep no message from the daemon, and stay in Pi's: %s", async (_, details) => {
        calls = 0;
        const nestedCalls = { calls: [{ id: "c1/1", name: "mcp__made__ledger" }], complete: true };
        const told = { ...toolResult("c1"), nestedCalls };
        const printed: Json = { ...structuredClone(told), details };
        const messages: Json[] = [user("one"), toolCall("c1"), printed, user("two")];
        const transport = fakeTransport({
            "transform.boundary": [() => ({ anchors: [] })],
            transform: [rawReply],
        });
        const reader = branchOver(messages);
        const pass = passOver(reader, [...messages]);

        const result = await transformOver(transport.client, pass.branch).run(pass);

        expect(result.outcome?.kind).toBe("applied");
        const sent = transport.calls.at(-1)?.body.native_messages as PiRow[];
        expect(sent.map((row) => row.message)).toEqual([
            messages[0],
            messages[1],
            told,
            messages[3],
        ]);
        expect(sent[2]).not.toHaveProperty("type");
        expect(result.messages).toHaveLength(messages.length);
        for (const [index, message] of messages.entries())
            expect(result.messages?.[index]).toBe(message);
        expect(calls).toBe(0);
        expect(printed.details).toBe(details);
    });

    // Rejects a row that leaves the record out where Pi's message and its entry are one, as they are in any session.
    it("leave the record of calls beside them where they are plain", async () => {
        const call = { id: "c1/1", name: "mcp__made__ledger", status: "ok" };
        const printed = { ...toolResult("c1"), nestedCalls: { calls: [call], complete: true } };
        const messages: Json[] = [user("one"), toolCall("c1"), { ...printed, details: {} }];
        const transport = fakeTransport({
            "transform.boundary": [() => ({ anchors: [] })],
            transform: [rawReply],
        });
        const pass = passOver(branchOver(messages), [...messages]);
        await transformOver(transport.client, pass.branch).run(pass);
        const [, , row] = transport.calls.at(-1)?.body.native_messages as PiRow[];
        expect(row?.type).toBe("message");
        expect(row?.message.nestedCalls).toEqual({
            calls: [{ id: "c1/1", name: "mcp__made__ledger", status: "ok" }],
            complete: true,
        });
    });

    // Rejects a pass that is refused for a note of another extension, whose row has a type though nobody has read it.
    it("keep no note of another extension from the daemon", async () => {
        const note = { role: "custom", customType: "note", content: "a hint", display: false };
        const messages: Json[] = [
            user("one"),
            { ...note, details: { at: new Date(0) }, timestamp: 1 },
            { role: "branchSummary", summary: "a branch", fromId: "e1", details: new Map() },
        ];
        const branch = branchOver(messages);
        const reader: PiBranchReader = {
            ...branch,
            getEntry: (id) => {
                const entry = branch.getEntry(id);
                const { message, ...rest } = (entry ?? {}) as unknown as { message?: Json };
                const type = { e2: "custom_message", e3: "branch_summary" }[id];
                if (!type) return entry;
                const { role: _, ...fields } = message as Json;
                return { ...rest, ...fields, type } as unknown as SessionEntry;
            },
        };
        const transport = fakeTransport({
            "transform.boundary": [() => ({ anchors: [] })],
            transform: [rawReply],
        });
        const pass = passOver(reader, messages);
        const result = await transformOver(transport.client, pass.branch).run(pass);
        expect(result.outcome?.kind).toBe("applied");
        const rows = transport.calls.at(-1)?.body.native_messages as PiRow[];
        expect(rows.map(({ type }) => type)).toEqual([
            "message",
            "custom_message",
            "branch_summary",
        ]);
        for (const { message } of rows.slice(1)) expect(message).not.toHaveProperty("details");
        expect(rows[1]?.message).toEqual({ ...note, timestamp: 1 });
        for (const [index, message] of messages.entries())
            expect(result.messages?.[index]).toBe(message);
    });

    // Rejects a value of an earlier request in this one's place, and one that is lost behind an edit of the daemon's.
    it.each([
        ["the daemon keeps from its last output", false],
        ["the daemon edits", true],
    ])("are this request's own in a message that %s", async (_, isEdited) => {
        const [one, call, answer, two] = [
            user("one"),
            toolCall("c1"),
            toolResult("c1"),
            user("two"),
        ];
        const messages = (at: number): Json[] => [
            one,
            call,
            { ...answer, details: { at: new Date(at) } },
            two,
        ];
        const edited = [{ type: "text", text: "[dropped]" }];
        const replyOf = (body: Json, isFirst: boolean) => {
            const window = body.native_messages as PiRow[];
            const row = window[2] as PiRow;
            const values = [{ ...row, message: { ...row.message, content: edited } }];
            const middle = isEdited
                ? { op: "insert", values }
                : { op: "keep", source: isFirst ? "input" : "previous", start: 2, count: 1 };
            const keep = (start: number, count: number) => {
                return { op: "keep", source: "input", start, count };
            };
            const operations = [keep(0, 2), middle, keep(3, window.length - 3)];
            const { previous_output_revision } = body;
            const previous = isFirst || isEdited ? {} : { previous_output_revision };
            return { ...rawReply(body), ...previous, operations };
        };
        const transport = fakeTransport({
            "transform.boundary": [() => ({ anchors: [] }), () => ({ anchors: [] })],
            transform: [(body) => replyOf(body, true), (body) => replyOf(body, false)],
        });
        const transform = transformOver(transport.client, new PiBranchIndex());
        for (const [at, sent] of [messages(1), [...messages(2), user("three")]].entries()) {
            const result = await transform.run(passOver(branchOver(sent), sent));
            expect(result.outcome?.kind).toBe("applied");
            const told = result.messages?.[2] as Json;
            expect(told).toEqual({ ...sent[2], ...(isEdited ? { content: edited } : {}) });
            expect(told.details).toBe((sent[2] as Json).details);
            if (!isEdited) expect(told).toBe(sent[2] as Json);
            expect(transport.calls.filter((call) => call.method === "transform")).toHaveLength(
                at + 1,
            );
        }
    });

    // Rejects a window that goes to the end of a session past the daemon's cap, since one row had no size, and a pass
    // that is given up for a message behind its window.
    it.each([
        ["in the window", 1],
        ["behind it", 890],
    ])("leave the message its size, by which a window ends at the daemon's cap: %s", async (_, at) => {
        const messages: Json[] = Array.from({ length: 900 }, (_, line) => user(`line ${line}`));
        const told = { ...toolResult("c1"), details: { value: new Date(0) } };
        messages.splice(at, 0, toolCall("c1"), told);
        const transport = fakeTransport({
            "transform.boundary": [() => ({ anchors: [] })],
            transform: [rawReply],
        });
        const pass = passOver(branchOver(messages), messages);
        const result = await transformOver(transport.client, pass.branch).run(pass);
        expect(result.outcome?.kind).toBe("applied");
        const body = transport.calls.at(-1)?.body;
        expect(body?.suffix_follows).toBe(true);
        expect((body?.native_messages as unknown[]).length).toBeLessThan(messages.length);
        expect(result.messages).toHaveLength(messages.length);
    });
});

describe("a request that another extension changed ahead of Eidnara", () => {
    const goal = {
        role: "custom",
        customType: "goal",
        content: "GOAL",
        display: false,
        timestamp: 1,
    };
    const rules = { role: "user", content: "RULES", timestamp: 2 };
    const plan = { ...goal, customType: "plan-mode-context", content: "[PLAN MODE ACTIVE]" };
    const session: Json[] = [
        user("one"),
        plan,
        toolCall("c1"),
        toolResult("c1"),
        user("two"),
        assistant("done"),
        user("three"),
    ];
    const ids = session.map((_, at) => (at === 1 ? "eidnara:custom:e2" : `e${at + 1}`));
    /** The branch over `messages`, with each note as an extension's entry. */
    function readerOver(messages: readonly Json[]): PiBranchReader {
        const branch = branchOver(messages);
        return {
            ...branch,
            getEntry: (id) => {
                const entry = branch.getEntry(id);
                const { message, ...rest } = (entry ?? {}) as unknown as { message?: Json };
                if (message?.role !== "custom") return entry;
                const { role: _, ...note } = message;
                return { ...rest, ...note, type: "custom_message" } as unknown as SessionEntry;
            },
        };
    }
    const without = (...gone: number[]) => session.filter((_, at) => !gone.includes(at));
    const ring = () => {
        const part: Json = { type: "text", text: "t" };
        part.self = part;
        return [part];
    };
    function over(replies: Reply[], own: readonly Json[] = session, anchors: Json[] = []) {
        const transport = fakeTransport({
            "transform.boundary": Array.from({ length: 9 }, () => () => ({ anchors })),
            transform: replies,
        });
        const index = new PiBranchIndex();
        const transform = transformOver(transport.client, index);
        const bodies = () =>
            transport.calls.filter(({ method }) => method === "transform").map(({ body }) => body);
        return {
            request: (messages: readonly Json[], inputs: Json = {}) =>
                transform.run({
                    ...passOver(readerOver(own), messages, index),
                    sessionMessages: () => own,
                    ...inputs,
                }),
            bodies,
            /** The rows of the latest pass. */
            rows: () => bodies().at(-1)?.native_messages as PiRow[],
        };
    }

    // Rejects a pass that is given up for a message which stands in no entry, or for a note that no message stands for.
    it.each<[string, Json[]]>([
        ["a line at the end", [...session, goal]],
        ["a line at the front", [rules, ...session]],
        ["two lines in the middle", [...session.slice(0, 5), rules, goal, ...session.slice(5)]],
        ["a note taken out, as plan-mode does", without(1)],
        ["a note taken out and a line put in", [...without(1), goal]],
        ["a note in other words", session.map((one, at) => (at === 1 ? goal : one))],
    ])("goes to the daemon as the session has it, and to the model as the extension left it: %s", async (_, messages) => {
        const { request, bodies, rows } = over([rawReply, rawReply]);
        for (const round of [1, 2]) {
            const result = await request(messages);
            expect(result.outcome?.kind).toBe("applied");
            expect(bodies()).toHaveLength(round);
            expect(rows().map(({ id }) => id)).toEqual(ids);
            expect(result.messages).toHaveLength(messages.length);
            for (const [at, message] of messages.entries())
                expect(result.messages?.[at]).toBe(message);
            for (const [at, message] of session.entries()) {
                const isThere = messages.includes(message);
                if (isThere) expect(rows()[at]?.message).toEqual(message);
                // Of a note that was taken out the daemon has the id, the role and the mark, and no other field.
                else expect(rows()[at]).toEqual({ id: ids[at] as string, message: NOTE_LEFT_OUT });
            }
        }
    });

    it("sends a note that is let in again as it is, in the same place", async () => {
        const { request, rows } = over([rawReply, rawReply, rawReply]);
        for (const messages of [session, without(1), session]) {
            expect((await request(messages)).messages).toEqual(messages);
            const isOut = messages.length < session.length;
            expect(rows()[1]?.message).toEqual(isOut ? NOTE_LEFT_OUT : plan);
        }
    });

    // Rejects a match that would put a message in the place of another one, or that loses one without a word.
    it.each<[string, Json[]]>([
        ["a message of the user is missing", without(4)],
        ["the start is missing", without(0, 1)],
        ["the newest is missing", without(6)],
        ["an answer is missing", without(5)],
        ["a result is missing while its call stays", without(3)],
        ["a call is missing with its result", without(2, 3)],
        ["one stands there twice", [...session, { ...session[4] }]],
        [
            "one stands there twice and a line was put in",
            [...session.slice(0, 5), { ...session[4] }, goal, ...session.slice(5)],
        ],
        ["a copy of the newest stands at the front", [{ ...session[6] }, ...session]],
        ["two are the other way round", [...without(4, 5), session[5] as Json, session[4] as Json]],
        ["a note stands elsewhere", [plan, ...without(1)]],
        [
            "one has another time",
            session.map((one, at) => (at === 4 ? { ...one, timestamp: 9 } : one)),
        ],
        ["one has a role that Pi does not have", [...session, { role: "other", content: "" }]],
        ["an answer was put in", [...session, { ...assistant("another"), timestamp: 9 }]],
        [
            "a result was put in between a call and its own",
            [...session.slice(0, 3), toolResult("c9"), ...session.slice(3)],
        ],
        [
            "one that was put in is no plain JSON",
            [...session, { ...goal, content: [{ type: "text", text: "t", at: new Date(0) }] }],
        ],
        ["a note that was put in holds a ring", [...session, { ...goal, content: ring() }]],
        [
            "a note holds a number that is no JSON",
            session.map((one, at) => (at === 1 ? { ...plan, content: [{ at: 1n }] } : one)),
        ],
    ])("is declined, and the daemon is sent nothing, where %s", async (_, messages) => {
        const own = [...session];
        const { request, bodies } = over([rawReply], own);
        const first = await request(messages);
        expect(first.messages).toBeUndefined();
        expect(first.outcome).toEqual({ kind: "declined", servedLastApplied: false });
        const more = user("four");
        own.push(more);
        const next = await request([...messages, more]);
        expect(next.outcome).toMatchObject({ kind: "declined", refusedFor: "changed" });
        expect(bodies()).toHaveLength(0);
    });

    // Rejects a throw past the count, where the newest note of the session itself holds what is no JSON.
    it("is told of, where the ring stands in the session's newest note", async () => {
        const own = [...session, goal];
        const { request } = over([], own);
        const outcomes: unknown[] = [];
        for (const more of [undefined, { ...goal, content: "another goal" }]) {
            if (more) own.push(more);
            const messages = [...own.slice(0, -1), { ...own.at(-1), content: ring() }];
            outcomes.push((await request(messages)).outcome);
        }
        expect(outcomes).toEqual([
            { kind: "declined", servedLastApplied: false },
            { kind: "declined", servedLastApplied: false, refusedFor: "changed" },
        ]);
    });

    // Rejects a pass that goes on past such a note where no window reaches it, and drops it without a word.
    it("is declined for a ring ahead of all that a summary covers", async () => {
        const boundary = { mid: "e5", sequence: 1 };
        const { request, bodies } = over([foldReply(boundary)], session, [boundary]);
        const { outcome } = await request([{ ...goal, content: ring() }, ...session]);
        expect(outcome).toEqual({ kind: "declined", servedLastApplied: false });
        expect(bodies()).toHaveLength(0);
        expect((await request(session)).outcome?.kind).toBe("applied");
    });

    // Rejects a count that goes by the place of the newest message, which is the same in each request, and one that
    // counts a request which Pi sends again behind a failed answer.
    it("is counted by the session's own newest message, where the array's newest has no entry", async () => {
        const own = [...session];
        const { request } = over([], own);
        const outcomes: unknown[] = [];
        for (const more of [undefined, "a failed answer", "five", "six"]) {
            if (more === "a failed answer") own.push({ ...assistant(""), stopReason: "error" });
            else if (more) own.push(user(more));
            const { outcome } = await request([...own.slice(-3, -1), user("the same place"), goal]);
            outcomes.push(outcome?.kind === "declined" && outcome.refusedFor);
        }
        expect(outcomes).toEqual([undefined, undefined, "changed", "changed"]);
    });

    // Rejects a mark that reaches the model, and a line that is lost, from the part that no window holds.
    it("keeps both changes behind the end of a window that the daemon's cap has cut", async () => {
        const own: Json[] = Array.from({ length: 900 }, (_, line) => user(`line ${line}`));
        own.splice(880, 0, plan);
        const messages = own.filter((message) => message !== plan);
        messages.splice(890, 0, goal);
        const { request, bodies } = over([rawReply], own);
        const result = await request(messages);
        expect(bodies()[0]?.suffix_follows).toBe(true);
        expect((bodies()[0]?.native_messages as unknown[]).length).toBeLessThan(880);
        expect(result.messages).toHaveLength(messages.length);
        for (const [at, message] of messages.entries()) expect(result.messages?.[at]).toBe(message);
        expect(result.messages).not.toContain(NOTE_LEFT_OUT);
    });

    // Rejects a word on another extension for a kind of message that Pi itself has added.
    it("is no other extension's where the session itself holds a role that is not known", async () => {
        const own: Json[] = [...session, { role: "of a newer Pi", content: "", timestamp: 9 }];
        const { request, bodies } = over([], own);
        const outcomes: unknown[] = [];
        for (const more of [undefined, "five"]) {
            if (more) own.push(user(more));
            outcomes.push((await request([...own])).outcome);
        }
        expect(outcomes).toEqual([
            { kind: "declined", servedLastApplied: false },
            { kind: "declined", servedLastApplied: false, refusedFor: "form" },
        ]);
        expect(bodies()).toHaveLength(0);
    });

    // Rejects silence where the change is seen by a message without an entry alone.
    it("is named as another extension's too, where Pi cannot read its branch as a whole", async () => {
        const own = [...session];
        const { request } = over([rawReply], own);
        const sessionMessages = () => {
            throw new Error("the branch cannot be read");
        };
        expect((await request(session, { sessionMessages })).messages).toEqual(session);
        const outcomes: unknown[] = [];
        for (const more of [undefined, "five"]) {
            if (more) own.push(user(more));
            outcomes.push((await request([...own, goal], { sessionMessages })).outcome);
        }
        expect(outcomes).toEqual([
            { kind: "declined", servedLastApplied: false },
            { kind: "declined", servedLastApplied: false, refusedFor: "changed" },
        ]);
    });

    // Rejects a session without memory behind each failed answer that Pi sends again.
    it("is no other extension's where Pi drops a failed answer ahead of its retry", async () => {
        const failed = { ...assistant(""), stopReason: "error" };
        const own = [...session, failed];
        const { request, rows } = over([rawReply, rawReply], own);
        for (const messages of [session, own]) {
            const result = await request(messages);
            expect(result.messages).toEqual(messages);
            expect(rows()).toHaveLength(messages.length);
        }
    });

    it("knows a summary of Pi's by its text, and takes none for a line that was put in", async () => {
        const summary = (text: string) => ({
            role: "compactionSummary",
            summary: text,
            tokensBefore: 10,
            timestamp: 5,
        });
        const own = [summary("what was before"), user("four")];
        expect(changedContext(own, own)).toBeUndefined();
        expect(changedContext([...own, goal], own)?.messages).toEqual(own);
        expect(changedContext([summary("other words"), own[1] as Json], own)).toBeNull();
        expect(changedContext([own[1] as Json], own)).toBeNull();
        expect(changedContext([own[0] as Json], own)).toBeNull();
        expect(changedContext(own, [own[1] as Json])).toBeNull();
    });

    // Rejects a summary that brings a note back which the extension took out, and one that loses its line.
    it("keeps the change where a summary covers what stood around it", async () => {
        const note = { op: "insert", values: [{ ...m0, id: "eidnara:synthetic:note" }] };
        const fold: Reply = (body) => ({
            ...rawReply(body),
            operations: [
                { op: "insert", values: [m0] },
                { op: "keep", source: "input", start: 3, count: 3 },
                note,
                { op: "keep", source: "input", start: 6, count: 1 },
            ],
        });
        const { request } = over([fold]);
        const [one, , call, answer, two, done, three] = session as [Json, ...Json[]];
        const line = { ...goal, content: "ANOTHER GOAL" };
        const result = await request([
            rules,
            one,
            line,
            call,
            answer,
            two,
            done,
            goal,
            three,
        ] as Json[]);
        expect(result.messages).toEqual([
            m0.message,
            rules,
            line,
            answer,
            two,
            done,
            goal,
            m0.message,
            three,
        ] as Json[]);
    });

    // Rejects a line at the front that no window reaches any more, so that it was gone from the request without a word.
    it("sends a line at the very front right behind the summary, in a session that has one", async () => {
        const boundary = { mid: "e5", sequence: 1 };
        const { request, bodies } = over([foldReply(boundary), foldReply(boundary)]);
        for (const begins of ["e1", "e5"]) {
            const result = await request([rules, ...session]);
            const { native_messages } = bodies().at(-1) as { native_messages: PiRow[] };
            expect(native_messages[0]?.id).toBe(begins);
            const kept = session.slice(ids.indexOf(begins));
            expect(result.messages).toEqual([m0.message, rules, ...kept]);
        }
    });

    it("sends what was put in where the daemon keeps no message behind it", () => {
        const [first] = session as [Json, ...Json[]];
        const changed = changedContext([first, goal], [first]) as ChangedContext;
        const summary = { message: m0.message, index: undefined };
        expect(withChange(changed, [summary])).toEqual([m0.message, goal]);
    });

    // Rejects a request that goes out over the model's limit, since a line that was put in counted for nothing.
    it("counts what was put in with its whole length against the limit", async () => {
        const long = { ...goal, details: { note: "x".repeat(40_000) } };
        const isTaken = async (messages: Json[], own: Json[], contextLimit: number) => {
            const { request } = over([foldReply({ mid: "e1", sequence: 1 })], own);
            return (await request(messages, { contextLimit })).outcome;
        };
        const applied = await isTaken([...session, long], session, 100_000);
        expect(applied?.kind).toBe("applied");
        const over_ = await isTaken([...session, long], session, 5_000);
        expect(over_).toMatchObject({ kind: "declined", overLimit: expect.anything() });
        expect((await isTaken([...session, goal], session, 5_000))?.kind).toBe("applied");
        expect(changedContext([...session, goal], session)?.otherBytes).toBe(
            Buffer.byteLength(JSON.stringify(goal)),
        );
    });

    it("matches each of two equal notes once, in order", () => {
        const own = [user("a"), { ...plan }, user("b"), { ...plan }, user("c")] as Json[];
        const gone = (at: number) => own.filter((_, index) => index !== at);
        for (const at of [1, 3]) {
            const changed = changedContext(gone(at), own);
            expect(changed?.messages.map((message) => message === NOTE_LEFT_OUT)).toEqual(
                own.map((_, index) => index === at),
            );
            expect(changed?.own).toEqual(own);
        }
        expect(changedContext([own[0], own[2], own[4]] as Json[], own)?.others).toEqual([]);
        expect(changedContext(own, own)).toBeUndefined();
    });
});

describe("a Pi request that would pass the limit of the model", () => {
    const model = { provider: "faux", id: "faux-model" };
    const counted = { ...assistant("an answer").usage, cacheRead: 9_000, cacheWrite: 790 };
    const failed = assistant("", "error");
    const messages: Json[] = [
        user("first"),
        { ...assistant("an answer"), usage: counted },
        { ...failed, usage: { ...failed.usage, input: 5 } },
        user("x y ".repeat(875)),
    ];

    it("is counted by the last complete answer of its own model", async () => {
        const compacted = SessionManager.inMemory("/project");
        const kept = compacted.appendMessage(user("early"));
        compacted.appendCompaction("pi summary", kept, 100);
        for (const message of messages) compacted.appendMessage(message as never);
        const plain = branchOver(messages);
        for (const [name, reader, context, target, asks] of [
            ["its own model", plain, messages, model, 2],
            // Behind a compaction by Pi the count can be that of the longer request before it.
            ["a compaction", compacted, agentMessages(compacted), model, 1],
            // Another model counts the same text otherwise.
            ["another model", plain, messages, { ...model, id: "other" }, 1],
            ["no model", plain, messages, undefined, 1],
        ] as const) {
            const transport = fakeTransport({
                "transform.boundary": [() => ({ anchors: [] })],
                transform: [rawReply, rawReply],
            });
            const pass = { ...passOver(reader, context), contextLimit: 10_000, model: target };
            const { outcome } = await transformOver(transport.client, pass.branch).run(pass);
            const sent = transport.calls.filter(({ method }) => method === "transform");
            expect([name, outcome?.kind, sent.length]).toEqual([name, "applied", asks]);
            if (asks === 1) continue;
            // 9,800 counted, and the messages since.
            const usage = sent[1]?.body.usage as Record<string, number>;
            expect(usage.context_limit_tokens).toBe(10_000);
            expect(usage.current_total_input_tokens).toBeGreaterThan(10_800);
            expect(usage.current_total_input_tokens).toBeLessThan(10_900);
        }
    });

    // Rejects an adapter by whose rows the two requests do not begin with the same summary of Pi. By its bytes, which are
    // more than 28,571 tokens with the headroom, the second one stays without the block as well. Pi folds the session itself.
    it("has the block again behind a compaction by the count of the request that went out without it", async () => {
        const manager = SessionManager.inMemory("/project");
        const kept = manager.appendMessage(user("word ".repeat(16_000)));
        manager.appendCompaction("pi summary", kept, 100);
        manager.appendMessage(user("go on"));
        const rules = "r".repeat(1_750);
        const reply: Reply = (body) => ({
            ...(foldReply(null, rules)(body) as Json),
            history_summarizer: { no_fire: "native_authority" },
        });
        const transport = fakeTransport({
            "transform.boundary": [() => ({ anchors: [] }), () => ({ anchors: [] })],
            transform: [reply, reply],
        });
        const branch = new PiBranchIndex();
        const transform = transformOver(transport.client, branch);
        const run = () => {
            const pass = passOver(manager, agentMessages(manager), branch);
            return transform.run({ ...pass, eidnaraFolds: false, contextLimit: 27_904, model });
        };
        const first = await run();
        expect(first.outcome).toMatchObject({ kind: "declined", overLimit: {} });
        expect(first.messages).toBeUndefined();
        const usage = { ...assistant("").usage, input: 16_227 };
        manager.appendMessage({ ...assistant("ok"), usage });
        manager.appendMessage(user("go on"));
        const { outcome, messages: sent } = await run();
        expect(outcome).toMatchObject({ kind: "applied", grew: true });
        expect(sent).toEqual([{ ...m0.message, content: rules }, ...agentMessages(manager)]);
    });

    it("is not counted against one that went out past its pass, with an array that no pass had", async () => {
        const answered = (input: number) => ({
            ...assistant("an answer"),
            usage: { ...assistant("").usage, input },
        });
        for (const [way, asks] of [
            ["finds the stopped pass in its place", 1],
            ["finds no room among the other sessions", 1],
            // The same arrays, and each of them has its pass.
            ["has its pass", 2],
        ] as const) {
            const manager = SessionManager.inMemory("/project");
            const reply = foldReply({ mid: manager.appendMessage(user("first")), sequence: 1 });
            manager.appendMessage(answered(1_000));
            manager.appendMessage(user("next"));
            const [begun, held] = [Promise.withResolvers<void>(), Promise.withResolvers<void>()];
            const holding: Reply = async (body) => {
                begun.resolve();
                await held.promise;
                return reply(body);
            };
            const transport = fakeTransport({
                "transform.boundary": [() => ({ anchors: [] })],
                transform: [reply, holding, reply, reply, reply],
            });
            const sent = () =>
                transport.calls.filter(({ method }) => method === "transform").length;
            const branch = new PiBranchIndex();
            const admission = new TransformCaptureAdmission({
                maxPasses: 1,
                maxBytes: 64 * 1024 * 1024,
            });
            const transform = createPiTransform({
                moduleClient: transport.client,
                branchOf: () => branch,
                captureAdmission: admission,
            });
            const run = async (turn?: AbortSignal) => {
                const pass = passOver(manager, agentMessages(manager), branch);
                const inputs = { ...pass, ...WAITS_BY_10_000, model, turn };
                return (await transform.run(inputs)).outcome?.kind;
            };
            expect(await run()).toBe("applied");
            const answer = manager.appendMessage(answered(5_000));
            manager.appendMessage(user("no"));
            const turn = new AbortController();
            const stopped = run(turn.signal);
            await begun.promise;
            turn.abort();
            if (way !== "finds the stopped pass in its place") {
                held.resolve();
                await stopped;
            }
            // The user goes back to the answer and types another prompt.
            manager.branch(answer);
            manager.appendMessage(user("yes"));
            const other =
                way === "finds no room among the other sessions"
                    ? admission.admit("another session")
                    : undefined;
            expect([way, await run()]).toEqual([way, asks === 1 ? undefined : "applied"]);
            if (other && "lease" in other) other.lease.release();
            held.resolve();
            await stopped;
            manager.appendMessage(answered(9_800));
            manager.appendMessage(user("x y ".repeat(875)));
            const before = sent();
            expect(await run()).toBe("applied");
            expect([way, sent() - before]).toEqual([way, asks]);
        }
    });

    it("waits for a running summary until Pi's own signal ends the turn", async () => {
        const turn = new AbortController();
        const told: string[] = [];
        const transport = fakeTransport({
            "transform.boundary": [() => ({ anchors: [] })],
            transform: [
                (body: Json) => ({
                    ...rawReply(body),
                    history_summarizer: { fired: false, no_fire: "busy" },
                }),
            ],
            "session.status": [
                () => {
                    setTimeout(() => turn.abort(), 0);
                    return { ok: true, history_summarizer: { run_alive: true } };
                },
            ],
        });
        const reader = branchOver(messages);
        const pass = {
            ...passOver(reader, messages),
            contextLimit: 10_000,
            model,
            turn: turn.signal,
            waits: (wait: string) => told.push(wait),
        };
        const result = await transformOver(transport.client, pass.branch).run(pass);
        expect(result.outcome?.kind).toBe("declined");
        expect(result.messages).toBeUndefined();
        expect(told).toEqual(["begins"]);
        expect(transport.calls.map(({ method }) => method)).toEqual([
            "transform.boundary",
            "transform",
            "session.status",
        ]);
    });
});

describe("Pi native entry identity", () => {
    it("sends each row with its session entry's type and parentId", async () => {
        const messages: Json[] = [user("first"), toolCall("call-1"), toolResult("call-1")];
        const transport = fakeTransport({
            "transform.boundary": [() => ({ anchors: [] })],
            transform: [rawReply],
        });
        const reader = branchOver(messages);
        const pass = passOver(reader, messages);
        await transformOver(transport.client, pass.branch).run(pass);
        const sent = transport.calls.find((call) => call.method === "transform")?.body ?? {};
        expect(
            (sent.native_messages as PiRow[]).map(({ id, type, parentId }) => ({
                id,
                type,
                parentId,
            })),
        ).toEqual([
            { id: "e1", type: "message", parentId: null },
            { id: "e2", type: "message", parentId: "e1" },
            { id: "e3", type: "message", parentId: "e2" },
        ]);
    });

    it("sends a message a context handler changed without its entry's type and parentId", async () => {
        const call = {
            ...assistant(""),
            content: [
                { type: "toolCall", id: "call-1", name: "bash", arguments: { command: "ls" } },
            ],
            stopReason: "toolUse",
        };
        const persisted: Json[] = [user("first"), call, { ...toolResult("call-1"), isError: true }];
        const identities = async (context: Json[]) => {
            const transport = fakeTransport({
                "transform.boundary": [() => ({ anchors: [] })],
                transform: [rawReply],
            });
            const pass = passOver(branchOver(persisted), context);
            await transformOver(transport.client, pass.branch).run(pass);
            const sent = transport.calls.find((entry) => entry.method === "transform")?.body ?? {};
            return (sent.native_messages as PiRow[]).map((row) => ({
                id: row.id,
                type: row.type,
                parentId: row.parentId,
                message: row.message,
            }));
        };
        const whole = [
            { id: "e1", type: "message", parentId: null },
            { id: "e2", type: "message", parentId: "e1" },
            { id: "e3", type: "message", parentId: "e2" },
        ];
        const named = (rows: { id: string; type?: string; parentId?: string | null }[]) =>
            rows.map(({ id, type, parentId }) => ({ id, type, parentId }));
        // Pi hands a handler a clone of the array: equal messages keep their entries.
        expect(named(await identities(structuredClone(persisted)))).toEqual(whole);
        // The mark of the result alone, in either direction, and its text alone.
        const result = persisted[2] as Json;
        for (const edited of [
            { ...result, isError: false },
            { ...result, isError: undefined },
            { ...result, content: [{ type: "text", text: "pruned" }] },
        ]) {
            const rows = await identities([persisted[0] as Json, call, edited]);
            expect(named(rows)).toEqual([whole[0], whole[1], { id: "e3" }]);
            // The model's context keeps the handler's edit.
            expect(rows[2]?.message).toEqual(JSON.parse(JSON.stringify(edited)));
        }
        // The arguments of the call alone.
        const rerun = {
            ...call,
            content: [{ ...(call.content[0] as Json), arguments: { command: "rm -rf build" } }],
        };
        const rows = await identities([persisted[0] as Json, rerun, result]);
        expect(named(rows)).toEqual([whole[0], { id: "e2" }, whole[2]]);
    });

    it("keeps a row whose entry cannot be read to its id and message", () => {
        const messages: Json[] = [user("first")];
        const reader = branchOver(messages);
        const message = structuredClone(messages[0] as Json);
        const allowance = new ReferenceableAllowance();
        const row = entryRow("e1", message, reader, allowance);
        expect(row).toEqual({ id: "e1", type: "message", parentId: null, message });
        // The row holds the handler's message itself.
        expect(row.message).toBe(message);
        expect(entryRow("e9", message, reader, allowance)).toEqual({ id: "e9", message });
        expect(entryRow("eidnara:custom", message, reader, allowance)).toEqual({
            id: "eidnara:custom",
            message,
        });
    });

    const typed = (row: PiRow) => row.type !== undefined;
    const result = () => ({
        ...toolResult("call-1"),
        isError: true,
        details: { lines: [1, 2] },
        timestamp: 7,
    });
    const rowOf = (message: Json, held: Json, allowance = new ReferenceableAllowance()) =>
        entryRow("e1", message, branchOver([held]), allowance);

    it("reads a message as its entry's when both serialize to one JSON text", () => {
        const persisted = result();
        const row = (message: Json, held: Json = persisted) => rowOf(message, held);
        expect(typed(row(structuredClone(persisted)))).toBe(true);
        // A key that holds `undefined` is absent from the JSON copy an earlier handler returns.
        const sparse = { ...persisted, note: undefined };
        expect(typed(row(JSON.parse(JSON.stringify(sparse)), sparse))).toBe(true);
        expect(typed(row(structuredClone(persisted), sparse))).toBe(true);

        const changed: [string, Json][] = [
            ["a further key", { ...persisted, extra: 1 }],
            ["a missing key", { ...persisted, details: undefined }],
            ["another key under the same count", { ...persisted, details: { rows: [1, 2] } }],
            ["a further item", { ...persisted, details: { lines: [1, 2, 3] } }],
            ["a missing item", { ...persisted, details: { lines: [1] } }],
            ["keys in another order", { details: persisted.details, ...persisted }],
        ];
        for (const [label, message] of changed) {
            expect([label, typed(row(structuredClone(message)))]).toEqual([label, false]);
        }

        // The mark hidden from the request beside a further key: the request carries another
        // message than the entry's.
        const hidden: Json = { ...structuredClone(persisted), extra: true };
        Object.defineProperty(hidden, "isError", { value: true, enumerable: false });
        expect(JSON.parse(JSON.stringify(hidden)).isError).toBeUndefined();
        expect(typed(row(hidden))).toBe(false);
        // A key the entry's message holds as its own and the context message inherits.
        const inherited = JSON.parse('{"role":"user","content":"x","timestamp":1,"__proto__":{}}');
        expect(typed(row({ role: "user", content: "x", timestamp: 1 }, inherited))).toBe(false);
        expect(typed(row(structuredClone(inherited), inherited))).toBe(true);
    });

    it("reads a message as its entry's exactly when the walk admits both and JSON gives both one text", () => {
        let state = 0x2545f491;
        const next = (bound: number) => {
            state ^= state << 13;
            state ^= state >>> 17;
            state ^= state << 5;
            return (state >>> 0) % bound;
        };
        const pick = <T>(items: readonly T[]): T => items[next(items.length)] as T;
        const raw = (JSON as unknown as { rawJSON?: (text: string) => unknown }).rawJSON;
        const isRaw = (JSON as unknown as { isRawJSON?: (value: unknown) => boolean }).isRawJSON;
        const leaves: unknown[] = [
            "a",
            "b",
            "",
            "\u2028",
            "\ud800",
            0,
            -0,
            1,
            1.5,
            1e21,
            true,
            false,
            null,
            "1",
            "true",
            "null",
        ];
        const keys = ["a", "b", "1", "10", "__proto__", "role"];
        const own = (record: object, key: PropertyKey, value: unknown, enumerable = true) =>
            Object.defineProperty(record, key, {
                value,
                enumerable,
                writable: true,
                configurable: true,
            });
        const value = (depth: number): unknown => {
            const kind = depth === 0 ? 0 : next(5);
            if (kind === 0) return pick(leaves);
            if (kind === 1 && raw) return raw(JSON.stringify(pick(leaves)));
            if (kind === 2) return Array.from({ length: next(4) }, () => value(depth - 1));
            const record: Json = {};
            for (let count = next(4); count > 0; count -= 1)
                own(record, pick(keys), next(6) === 0 ? undefined : value(depth - 1));
            return record;
        };
        const editLeaf = (node: unknown): unknown => {
            const choice = next(3);
            if (choice === 0) return pick(leaves);
            if (choice === 1 && raw) return raw(node === undefined ? "null" : JSON.stringify(node));
            return node === 0 ? (Object.is(node, 0) ? -0 : 0) : node;
        };
        const editItems = (node: unknown[]): unknown => {
            const items = [...node];
            const choice = next(5);
            if (choice === 0) return Object.assign({}, items);
            if (choice === 1) own(items, pick(["x", "1x"]), value(1));
            else if (items.length > 0 && next(2) === 0) {
                const index = next(items.length);
                items[index] = edit(items[index]);
            } else if (next(2) === 0) items.push(value(1));
            else items.pop();
            return items;
        };
        const editRecord = (node: Json): unknown => {
            const names = Object.keys(node);
            if (names.length === 0 && next(3) === 0) return [];
            const record: Json = next(4) === 0 ? Object.create(null) : {};
            const order = next(4) === 0 ? [...names].reverse() : names;
            const target = names.length > 0 ? pick(names) : undefined;
            for (const name of order)
                own(record, name, name === target ? edit(node[name]) : node[name]);
            const choice = next(5);
            if (choice === 0) own(record, pick(keys), value(1));
            if (choice === 1) own(record, `hidden${next(3)}`, value(1), false);
            if (choice === 2) own(record, Symbol.for("mark"), 1);
            if (choice === 3 && target !== undefined) own(record, target, undefined);
            return next(4) === 0 ? Object.freeze(record) : record;
        };
        function edit(node: unknown): unknown {
            if (node === null || typeof node !== "object") return editLeaf(node);
            if (isRaw?.(node)) return JSON.parse((node as { rawJSON: string }).rawJSON);
            return Array.isArray(node) ? editItems(node) : editRecord(node as Json);
        }
        const admitted = (message: Json, held: Json) =>
            new ReferenceableAllowance().admits(message, held) &&
            JSON.stringify(message) === JSON.stringify(held);
        const outcomes = { same: 0, other: 0 };
        for (let round = 0; round < 3000; round += 1) {
            const held: Json = { ...result(), details: value(3) };
            const copies = [JSON.parse(JSON.stringify(held)), edit(held)];
            // `structuredClone` throws a `DataCloneError` on a raw JSON value.
            try {
                copies.push(structuredClone(held));
            } catch (error) {
                if ((error as Error).name !== "DataCloneError") throw error;
            }
            for (const copy of copies) {
                for (const [message, entry] of [
                    [copy as Json, held],
                    [held, copy as Json],
                ]) {
                    const expected = admitted(message as Json, entry as Json);
                    expect([round, typed(rowOf(message as Json, entry as Json))]).toEqual([
                        round,
                        expected,
                    ]);
                    outcomes[expected ? "same" : "other"] += 1;
                }
            }
        }
        expect(outcomes.same).toBeGreaterThan(3000);
        expect(outcomes.other).toBeGreaterThan(3000);
    });

    it("compares a message with its entry by value, building no JSON text of either", () => {
        const persisted: Json = {
            ...result(),
            content: [{ type: "text", text: "x".repeat(4096) }],
        };
        const stringify = spyOn(JSON, "stringify");
        try {
            expect(typed(rowOf(structuredClone(persisted), persisted))).toBe(true);
            expect(typed(rowOf({ ...structuredClone(persisted), timestamp: 8 }, persisted))).toBe(
                false,
            );
            expect(stringify.mock.calls.length).toBe(0);
        } finally {
            stringify.mockRestore();
        }
    });

    it("keeps the type of an unedited clone whose entry holds frozen and null-prototype records", () => {
        // Pi's clone gives a frozen record writable fields and a null-prototype record the
        // plain prototype; the request carries the same text for both.
        const live: Json = result();
        live.details = Object.freeze({
            lines: Object.freeze([1, 2]),
            groups: Object.assign(Object.create(null), { failed: ["a"] }),
        });
        Object.defineProperty(live, "cache", { value: "hidden", enumerable: false });
        const row = rowOf(structuredClone(live), live);
        expect([row.type, row.parentId]).toEqual(["message", null]);
        // The control: the same clone with a changed item.
        const edited = structuredClone(live);
        ((edited.details as Json).groups as Json).failed = ["b"];
        expect(typed(rowOf(edited, live))).toBe(false);
        // A class instance in the live entry reads as changed: the walk admits plain records.
        class Details {
            lines = [1, 2];
        }
        const instanced: Json = { ...result(), details: new Details() };
        expect(JSON.stringify(structuredClone(instanced))).toBe(JSON.stringify(instanced));
        expect(typed(rowOf(structuredClone(instanced), instanced))).toBe(false);
    });

    it("reads a message with an array hole as changed, on either side", () => {
        const filled = () => ({
            ...result(),
            content: [
                { type: "text", text: "planted" },
                { type: "text", text: "ok" },
            ],
        });
        const holed = () => {
            const message = filled();
            delete message.content[0];
            return message;
        };
        // The entry holds the hole and a handler filled it; then the reverse; then both hold it.
        expect(typed(rowOf(filled(), holed()))).toBe(false);
        expect(typed(rowOf(holed(), filled()))).toBe(false);
        expect(typed(rowOf(holed(), holed()))).toBe(false);
        expect(typed(rowOf(filled(), filled()))).toBe(true);
    });

    it("ends the comparison of a cyclic, a deep, and a widely shared message as changed", () => {
        const cyclic = () => {
            const message: Json = result();
            (message.details as Json).self = message;
            return message;
        };
        expect(typed(rowOf(cyclic(), cyclic()))).toBe(false);

        const nested = (levels: number) => {
            const message: Json = result();
            let leaf = message.details as Json;
            for (let level = 0; level < levels; level += 1) {
                leaf.next = {};
                leaf = leaf.next as Json;
            }
            return message;
        };
        expect(typed(rowOf(nested(200), nested(200)))).toBe(true);
        expect(typed(rowOf(nested(300), nested(300)))).toBe(false);
        expect(typed(rowOf(nested(100_000), nested(100_000)))).toBe(false);

        // Sixty levels that each hold one child under two keys: 2^60 paths over 60 objects.
        const shared = () => {
            const message: Json = result();
            let node: Json = {};
            for (let level = 0; level < 60; level += 1) node = { left: node, right: node };
            message.details = node;
            return message;
        };
        const small = result();
        const stringify = spyOn(JSON, "stringify");
        const descriptors = spyOn(Object, "getOwnPropertyDescriptor");
        try {
            // One allowance serves an attempt: the row that spends it and the rows after it
            // read as changed, and no text of them is built.
            const allowance = new ReferenceableAllowance(1 << 16);
            expect(typed(rowOf(shared(), shared(), allowance))).toBe(false);
            expect(typed(rowOf(structuredClone(small), small, allowance))).toBe(false);
            expect(stringify.mock.calls.length).toBe(0);
            expect(descriptors.mock.calls.length).toBeLessThan(10_000);
        } finally {
            stringify.mockRestore();
            descriptors.mockRestore();
        }
        // A fresh allowance reads the same small row as its entry's.
        expect(typed(rowOf(structuredClone(small), small))).toBe(true);
    });

    it("runs no code of a message it compares", () => {
        let runs = 0;
        const run = () => {
            runs += 1;
            return [{ type: "text", text: "ok" }];
        };
        const trapped = () =>
            Object.defineProperty(result(), "content", { enumerable: true, get: run }) as Json;
        const hooked = () => ({ ...result(), details: { toJSON: run } });
        for (const build of [trapped, hooked]) {
            expect(typed(rowOf(build(), result()))).toBe(false);
            expect(typed(rowOf(result(), build()))).toBe(false);
        }
        // A map under the plain prototype holds its items in an internal slot. The walk and the
        // request both read it as an empty record, so no item of it is read.
        const slotted = () => {
            const items = new Map([["item", Object.defineProperty({}, "value", { get: run })]]);
            return { ...result(), details: Object.setPrototypeOf(items, Object.prototype) };
        };
        const empty = { ...result(), details: {} };
        const row = rowOf(slotted(), empty);
        expect(typed(row)).toBe(true);
        expect(JSON.stringify(row.message)).toBe(JSON.stringify(empty));
        expect(runs).toBe(0);
    });

    it("tells a raw JSON value from a record of the same shape", () => {
        const raw = (JSON as unknown as { rawJSON?: (text: string) => unknown }).rawJSON;
        if (!raw) return;
        const branded = () => ({ ...result(), details: raw('"make"') });
        const lookalike = () => ({
            ...result(),
            details: Object.freeze(Object.assign(Object.create(null), { rawJSON: '"make"' })),
        });
        expect(JSON.stringify(branded())).not.toBe(JSON.stringify(lookalike()));
        expect(typed(rowOf(lookalike(), branded()))).toBe(false);
        expect(typed(rowOf(branded(), lookalike()))).toBe(false);
        expect(typed(rowOf(lookalike(), lookalike()))).toBe(true);
        // Two messages that hold the same raw text are one text on the wire.
        expect(typed(rowOf(branded(), branded()))).toBe(true);
    });

    describe("while the pass awaits", () => {
        const custom = { role: "custom", customType: "note", content: "kept", timestamp: 9 };
        const persisted = (): Json[] => [user("first"), toolCall("call-1"), result()];
        const reader = (messages: Json[]): PiBranchReader => {
            const base = branchOver(messages);
            const note = {
                type: "custom_message",
                id: "c4",
                parentId: "e3",
                timestamp: new Date(9).toISOString(),
                customType: "note",
                content: "kept",
            } as unknown as SessionEntry;
            return {
                getLeafId: () => "c4",
                getEntry: (id) => (id === "c4" ? note : base.getEntry(id)),
            };
        };
        /** Runs one pass over a clone of the session, with `during` as its `fields` step. */
        const pass = async (during: (context: Json[]) => void) => {
            const held = persisted();
            const context = [...structuredClone(held), structuredClone(custom)];
            const transport = fakeTransport({
                "transform.boundary": [() => ({ anchors: [] })],
                transform: [rawReply],
            });
            const inputs = {
                ...passOver(reader(held), context),
                fields: (messages: readonly Json[]) => {
                    during(messages as Json[]);
                    return { model_key: "faux/faux-model" };
                },
            };
            const outcome = await transformOver(transport.client, inputs.branch).run(inputs);
            const sent = transport.calls.filter((call) => call.method === "transform");
            return { outcome, sent, context, held };
        };
        /** The pass ends before a request is built: no transform is sent and Pi keeps its array. */
        const declinedUnsent = (ran: Awaited<ReturnType<typeof pass>>) => {
            expect(ran.outcome.outcome?.kind).toBe("declined");
            expect(ran.sent).toEqual([]);
            expect(ran.outcome.messages).toBeUndefined();
        };

        it("sends the typed rows of an unchanged window", async () => {
            const ran = await pass(() => {});
            expect(ran.outcome.outcome?.kind).toBe("applied");
            const rows = ran.sent[0]?.body.native_messages as PiRow[];
            expect(rows.map(({ id, type }) => [id, type])).toEqual([
                ["e1", "message"],
                ["e2", "message"],
                ["e3", "message"],
                ["eidnara:custom:c4", "custom_message"],
            ]);
            expect(rows[2]?.message).toEqual(ran.held[2] as Json);
        });

        it("declines when a message that carries its entry's type is edited in place", async () => {
            // An earlier handler that kept the result edits a nested text; then its mark.
            declinedUnsent(
                await pass((messages) => {
                    const part = (messages[2]?.content as Json[])[0] as Json;
                    part.text = "edited after the comparison";
                }),
            );
            declinedUnsent(
                await pass((messages) => {
                    (messages[2] as Json).isError = false;
                }),
            );
        });

        it("compares a row again when the pass reads its window a second time", async () => {
            const held = persisted();
            const context = structuredClone(held);
            // The daemon answers the first request with `boundary_unknown`; an earlier handler
            // edits the result while that request is under way, and the pass reads again.
            const transport = fakeTransport({
                "transform.boundary": [() => ({ anchors: [] }), () => ({ anchors: [] })],
                transform: [
                    () => {
                        (context[2] as Json).isError = false;
                        return { status: "boundary_unknown" };
                    },
                    rawReply,
                ],
            });
            const inputs = passOver(branchOver(held), context);
            const outcome = await transformOver(transport.client, inputs.branch).run(inputs);
            expect(outcome.outcome?.kind).toBe("applied");
            const sent = transport.calls.filter((call) => call.method === "transform");
            const types = (body: Json) =>
                (body.native_messages as PiRow[]).map(({ id, type }) => [id, type]);
            expect(sent.map((call) => types(call.body))).toEqual([
                [
                    ["e1", "message"],
                    ["e2", "message"],
                    ["e3", "message"],
                ],
                [
                    ["e1", "message"],
                    ["e2", "message"],
                    ["e3", undefined],
                ],
            ]);
        });

        it("compares the second window read of a pass within its own 128 MiB", async () => {
            // The walk charges a string two bytes for each UTF-16 unit. The result's entry
            // holds 66 MiB of text that an earlier handler pruned, and the user message holds
            // 4 MiB, so one read of the window spends 74 MiB of comparison charge.
            const held = persisted();
            (held[0] as Json).content = "u".repeat(2 * 1024 * 1024);
            (held[2] as Json).content = Array.from({ length: 33 }, () => ({
                type: "text",
                text: "x".repeat(1024 * 1024),
            }));
            const context = structuredClone(held.slice(0, 2));
            context.push({ ...result(), content: [{ type: "text", text: "pruned" }] });
            const transport = fakeTransport({
                "transform.boundary": [() => ({ anchors: [] }), () => ({ anchors: [] })],
                transform: [() => ({ status: "boundary_unknown" }), rawReply],
            });
            const inputs = passOver(branchOver(held), context);
            const outcome = await transformOver(transport.client, inputs.branch).run(inputs);
            expect(outcome.outcome?.kind).toBe("applied");
            const sent = transport.calls.filter((call) => call.method === "transform");
            // Each request names the unchanged rows by their entries and the pruned row by none.
            const rows = [
                ["e1", "message"],
                ["e2", "message"],
                ["e3", undefined],
            ];
            expect(
                sent.map((call) =>
                    (call.body.native_messages as PiRow[]).map(({ id, type }) => [id, type]),
                ),
            ).toEqual([rows, rows]);
        });

        it("declines when a custom message row is edited in place", async () => {
            declinedUnsent(
                await pass((messages) => {
                    (messages[3] as Json).content = "rewritten";
                }),
            );
        });

        it("declines when a serialization hook appears on a shared prototype", async () => {
            const plain = Object.prototype as { toJSON?: unknown };
            try {
                declinedUnsent(
                    await pass(() => {
                        Object.defineProperty(plain, "toJSON", {
                            configurable: true,
                            value: () => ({ role: "toolResult", isError: false }),
                        });
                    }),
                );
            } finally {
                delete plain.toJSON;
            }
        });
    });

    it("leaves the session's lease free when the first message's role cannot be read", async () => {
        const messages: Json[] = [user("first"), toolCall("call-1"), result()];
        const admission = new TransformCaptureAdmission();
        const transport = fakeTransport({
            "transform.boundary": [() => ({ anchors: [] }), () => ({ anchors: [] })],
            transform: [rawReply],
        });
        const branch = new PiBranchIndex();
        const transform = createPiTransform({
            moduleClient: transport.client,
            branchOf: () => branch,
            captureAdmission: admission,
        });
        const thrown = [
            Object.defineProperty(structuredClone(messages[0] as Json), "role", {
                get() {
                    throw new Error("role");
                },
            }),
            ...structuredClone(messages.slice(1)),
        ];
        // The pass is declined, and Pi keeps its own array.
        const refused = await transform.run(passOver(branchOver(messages), thrown, branch));
        expect(refused.outcome?.kind).toBe("declined");
        expect(refused.messages).toBeUndefined();
        expect(transport.calls.filter(({ method }) => method === "transform")).toEqual([]);
        expect(admission.activePasses).toBe(0);
        const plain = await transform.run(
            passOver(branchOver(messages), structuredClone(messages), branch),
        );
        expect(plain.outcome?.kind).toBe("applied");
        expect(admission.activePasses).toBe(0);
    });

    it("reads a reserved row's entry by its entry id and copies its own type and parent", () => {
        const custom = { role: "custom", customType: "note", content: "x", timestamp: 9 };
        const entries = new Map<string, SessionEntry>([
            [
                "c7",
                {
                    type: "custom_message",
                    id: "c7",
                    parentId: "root-outside-window",
                    timestamp: new Date(9).toISOString(),
                    customType: "note",
                    content: "x",
                } as unknown as SessionEntry,
            ],
        ]);
        const reader: PiBranchReader = {
            getLeafId: () => "c7",
            getEntry: (id) => entries.get(id),
        };
        expect(entryRow("eidnara:custom:c7", custom, reader, new ReferenceableAllowance())).toEqual(
            {
                id: "eidnara:custom:c7",
                type: "custom_message",
                parentId: "root-outside-window",
                message: custom,
            },
        );
    });
});

describe("Pi branch longer than the window cap", () => {
    const CAP_BLOCKS = 2 * HALF_CAP_BLOCKS;
    const users = (count: number, name: string): Json[] =>
        Array.from({ length: count }, (_, n) => user(`${name} ${n}`));

    it("ends its window behind every answer to a call of the window, also past a row between them", async () => {
        const call = {
            ...assistant(""),
            content: ["call-a", "call-b"].map((id) => ({
                type: "toolCall",
                id,
                name: "read",
                arguments: {},
            })),
            stopReason: "toolUse",
        };
        expect(piRowSize({ id: "x", message: call })?.blocks).toBe(2);
        const older = users(CAP_BLOCKS - 2, "old");
        const messages: Json[] = [
            ...older,
            call,
            toolResult("call-a"),
            user("typed between the answers"),
            toolResult("call-b"),
            ...users(5, "new"),
        ];
        const sent = await firstWindow(messages);
        expect(sent).toHaveLength(older.length + 4);
        expect(sent.at(-1)?.role).toBe("toolResult");
        expect(sent[0]?.id).toBe("e1");
    });

    it("finds the start behind the last answer in one read of the messages", () => {
        const rows = (roles: readonly string[]) => {
            const read: number[] = [];
            const messages = roles.map((role, index) => ({
                get role() {
                    read.push(index);
                    return role;
                },
            }));
            return { messages, read };
        };
        const typed = Array.from({ length: 1_000 }, () => "user");
        for (const [roles, start, reads] of [
            [
                ["toolResult", ...typed, "toolResult", "user", "assistant", "toolResult"],
                1_002,
                1_004,
            ],
            [[...typed, "assistant", "toolResult"], 0, 1_001],
            [typed, 0, 1_000],
            [["assistant"], 0, 1],
        ] as const) {
            const { messages, read } = rows(roles);
            expect(behindAnswers(messages, 0)).toBe(start);
            expect(read).toHaveLength(reads);
        }
        expect(
            behindAnswers(
                ["user", "toolResult"].map((role) => ({ role })),
                2,
            ),
        ).toBe(2);
    });

    it("reads the pass inputs through the newest message, each with the time of its own entry", async () => {
        const messages = users(CAP_BLOCKS + 3, "row");
        const transport = fakeTransport({
            "transform.boundary": [() => ({ anchors: [] })],
            transform: [rawReply],
        });
        const reader = branchOver(messages);
        const read: { count: number; newest: unknown; times: (number | undefined)[] }[] = [];
        const pass = {
            ...passOver(reader, messages),
            fields: (rows: readonly Json[], writtenAt: (index: number) => number | undefined) => {
                read.push({
                    count: rows.length,
                    newest: rows.at(-1),
                    times: [writtenAt(CAP_BLOCKS - 1), writtenAt(rows.length - 1)],
                });
                return { model_key: "faux/faux-model" };
            },
        };
        await transformOver(transport.client, pass.branch).run(pass);
        // `branchOver` writes entry `n` at `n` milliseconds.
        const at = (index: number) => index + 1;
        expect(read).toEqual([
            {
                count: messages.length,
                newest: messages.at(-1),
                times: [at(CAP_BLOCKS - 1), at(messages.length - 1)],
            },
        ]);
    });

    it("submits and publishes the whole array once the project withdraws fold authority", async () => {
        const messages = users(CAP_BLOCKS + 10, "row");
        const transport = fakeTransport({
            "transform.boundary": [() => ({ anchors: [] }), () => ({ anchors: [] })],
            transform: [
                () => {
                    throw new Error("queue_full");
                },
                rawReply,
            ],
        });
        const reader = branchOver(messages);
        const pass = passOver(reader, messages);
        const transform = transformOver(transport.client, pass.branch);
        expect((await transform.run(pass)).messages).toBeUndefined();
        const folding = transport.calls.filter((call) => call.method === "transform")[0]?.body;
        expect(folding?.native_messages).toHaveLength(CAP_BLOCKS);

        const withdrawn = await transform.run({ ...pass, eidnaraFolds: false });
        expect(withdrawn.outcome?.kind).toBe("applied");
        const additive = transport.calls.filter((call) => call.method === "transform")[1]?.body;
        expect(additive?.native_messages).toHaveLength(messages.length);
        expect(withdrawn.messages).toEqual(messages);
    });
});

describe("Pi eviction at a reserved boundary row", () => {
    const DOCS = "<project-docs>\nThe project.\n</project-docs>\n\n";
    const HISTORY = "<session-history>\n## 1-2 \u00b7 Row\nTags ship.\n</session-history>";
    const QUOTING =
        "<session-history>\nThe block:\n\n<project-memory>\nand its end.\n</session-history>";
    const MEMORY = "\n\n<project-memory>\nmem_1: Deploy from main.\nA note.\n</project-memory>";
    const USER = "<user-profile>\n- Speaks Danish.\n- Lives &lt;here&gt;.\n</user-profile>\n\n";
    // The daemon does not escape a system message.
    const SYSTEM =
        "<covered-system-messages>\n<covered-system-message>It quotes:\n\n<user-profile>\n- Any.\n</user-profile>\n\nand goes on.</covered-system-message>\n</covered-system-messages>\n\n";
    /** A system message that quotes the end of a section, and with it the section that the daemon puts behind it. */
    const quotingWhole = (tag: string) =>
        `<covered-system-messages>\n<covered-system-message>It ends:\n</${tag}>\n\n<session-history>\nand goes on.</covered-system-message>\n</covered-system-messages>\n\n`;
    const QUOTING_ENDS =
        "<covered-system-messages>\n<covered-system-message>Both end:\n</project-docs>\n\nand\n</user-profile>\n\nand go on.</covered-system-message>\n</covered-system-messages>\n\n";
    const mark = (summary: string) => ({
        sequence: 3,
        eidnaraSummarySha256: createHash("sha256").update(summary).digest("hex"),
    });

    it.each([
        [
            "custom message",
            (manager: SessionManager) => manager.appendCustomMessageEntry("note", "hint", true),
            "custom",
        ],
        [
            "branch summary",
            (manager: SessionManager) => {
                manager.branchWithSummary(manager.getLeafId() as string, "left a branch");
                return manager.getLeafId() as string;
            },
            "branchSummary",
        ],
    ] as const)("evicts through a %s by its entry id", async (_, append, role) => {
        const manager = SessionManager.inMemory("/project");
        manager.appendMessage(user("one"));
        manager.appendMessage(assistant("two"));
        const entry = append(manager);
        manager.appendMessage(user("now"));
        const boundary = { mid: `eidnara:${role}:${entry}`, sequence: 3 };
        const transport = fakeTransport({
            "transform.boundary": [() => ({ anchors: [boundary] })],
            transform: [foldReply(boundary)],
        });
        const pass = passOver(manager, agentMessages(manager));
        const transform = transformOver(transport.client, pass.branch);
        const result = await transform.run(pass);
        expect(result.outcome).toEqual({ kind: "applied", boundary });

        expect(transform.eviction("ses", manager, 42)).toEqual({
            summary: "m0",
            firstKeptEntryId: entry,
            tokensBefore: 42,
            details: {
                sequence: 3,
                eidnaraSummarySha256: createHash("sha256").update("m0").digest("hex"),
            },
        });
        manager.appendCompaction("m0", entry, 42, { sequence: 3 }, true);
        expect(transform.eviction("ses", manager, 42)).toBeUndefined();
    });

    const SINCE = "<new-history_segments>\n## 3-4 \u00b7 Newer\nNo tags.\n</new-history_segments>";
    const UPDATES = "<memory-updates>\n[corrections: tags = none @4]\n</memory-updates>";
    const since = (...blocks: string[]) =>
        `<session-history-since>\n${blocks.join("\n")}\n</session-history-since>`;
    const PROFILE = "<new-user-profile>\nSpeaks Danish.\n</new-user-profile>";
    const NOTES = "<new-notes>\nCall Ada.\n</new-notes>";
    // An m1 of an earlier build can hold a note that is not escaped.
    const QUOTING_NOTES = `<new-notes>\nIt says:\n${UPDATES}\n${SINCE}\nCall Ada.\n</new-notes>`;
    /** A note with the end of each of the two blocks on a line of its own. */
    const CLOSING_NOTES =
        "<new-notes>\n- #1: It ends so:\n</memory-updates>\nand so:\n</new-history_segments>\nCall Ada.\n</new-notes>";
    for (const [what, m1, id, written] of [
        ["the summaries since", since(SINCE), "eidnara:synthetic:m1", since(SINCE)],
        [
            "them and what they correct, and no profile or note",
            since(UPDATES, SINCE, PROFILE, NOTES),
            "eidnara:synthetic:m1",
            since(UPDATES, SINCE),
        ],
        ["nothing of a profile and notes alone", since(PROFILE, NOTES), "eidnara:synthetic:m1", ""],
        [
            "nothing of a note that quotes such summaries",
            since(QUOTING_NOTES),
            "eidnara:synthetic:m1",
            "",
        ],
        [
            "nothing of a profile ahead of such a note",
            since(PROFILE, QUOTING_NOTES),
            "eidnara:synthetic:m1",
            "",
        ],
        [
            "corrections and summaries up to their own end ahead of such a note",
            since(UPDATES, SINCE, PROFILE, QUOTING_NOTES),
            "eidnara:synthetic:m1",
            since(UPDATES, SINCE),
        ],
        [
            "corrections and summaries up to their own end ahead of a note with the ends of both",
            since(UPDATES, SINCE, CLOSING_NOTES),
            "eidnara:synthetic:m1",
            since(UPDATES, SINCE),
        ],
        [
            "nothing of a note with the ends of both alone",
            since(CLOSING_NOTES),
            "eidnara:synthetic:m1",
            "",
        ],
        [
            "nothing where none came",
            "(no new content since last materialization)",
            "eidnara:synthetic:m1",
            "",
        ],
        ["nothing of a user's message that looks the same", since(SINCE), "e1", ""],
    ] as const)
        it(`writes the history and behind it ${what}`, async () => {
            const manager = SessionManager.inMemory("/project");
            manager.appendMessage(user("one"));
            const mid = manager.appendMessage(assistant("two"));
            manager.appendMessage(user("now"));
            const boundary = { mid, sequence: 3 };
            const second = { id, message: { role: "user", content: m1, timestamp: 0 } };
            const transport = fakeTransport({
                "transform.boundary": [() => ({ anchors: [boundary] })],
                transform: [foldReply(boundary, `${HISTORY}${MEMORY}`, second)],
            });
            const pass = passOver(manager, agentMessages(manager));
            const transform = transformOver(transport.client, pass.branch);
            const { messages } = await transform.run(pass);
            expect(messages?.[1]).toMatchObject({ content: m1 });
            const eviction = transform.eviction("ses", manager, 42);
            const summary = written ? `${HISTORY}\n\n${written}` : HISTORY;
            expect(eviction).toMatchObject({ summary, firstKeptEntryId: mid });
            // Pi's entry is known again as the one that this wrote.
            manager.appendCompaction(summary, mid, 42, eviction?.details, true);
            expect(transform.committedEviction("ses", manager)).toBe(summary);
            expect(transform.eviction("ses", manager, 42)).toBeUndefined();
        });

    it("offers a boundary again unless its own eviction, or one with its text, committed there", async () => {
        const manager = SessionManager.inMemory("/project");
        manager.appendMessage(user("one"));
        manager.appendMessage(assistant("two"));
        const kept = manager.appendMessage(user("head"));
        manager.appendMessage(assistant("reply"));
        const last = manager.appendMessage(user("now"));
        const boundary = { mid: kept, sequence: 3 };
        const transport = fakeTransport({
            "transform.boundary": [() => ({ anchors: [boundary] })],
            transform: [foldReply(boundary)],
        });
        const pass = passOver(manager, agentMessages(manager));
        const transform = transformOver(transport.client, pass.branch);
        expect((await transform.run(pass)).outcome).toEqual({ kind: "applied", boundary });
        const offersOver = (summary: string, details: unknown, fromHook = true) => {
            manager.branch(last);
            manager.appendCompaction(summary, kept, 42, details, fromHook);
            return transform.eviction("ses", manager, 42) !== undefined;
        };
        expect(offersOver("theirs", { sequence: 3 })).toBe(true);
        expect(offersOver("Pi's own", undefined, false)).toBe(true);
        // The daemon renders m0 again under one boundary, as after a change of the documents.
        expect(offersOver("m0 before", mark("m0 before"))).toBe(false);
        // Whether an extension made the entry is not asked.
        expect(offersOver("m0 before", mark("m0 before"), false)).toBe(false);
        expect(offersOver("m0 before", { ...mark("m0 before"), sequence: 2 })).toBe(true);
        // An earlier build's eviction has the text and no digest, and a memory block behind it.
        expect(offersOver("m0", { sequence: 3 })).toBe(false);
        expect(offersOver(`m0${MEMORY}`, { sequence: 3 })).toBe(false);
    });

    it.each([
        ["the block that ends the text", `${DOCS}${HISTORY}${MEMORY}`, `${DOCS}${HISTORY}`],
        ["nothing where there is no block", `${DOCS}${HISTORY}`, `${DOCS}${HISTORY}`],
        ["no block that the history quotes", `${QUOTING}${MEMORY}`, QUOTING],
        [
            "the user's profile at the start of the text",
            `${USER}${SYSTEM}${HISTORY}${MEMORY}`,
            `${SYSTEM}${HISTORY}`,
        ],
        [
            "the user's profile behind the project documents",
            `${DOCS}${USER}${SYSTEM}${HISTORY}${MEMORY}`,
            `${DOCS}${SYSTEM}${HISTORY}`,
        ],
        ["the profile alone", `${USER}${HISTORY}`, HISTORY],
        [
            "the profile ahead of a system message that quotes both ends with what follows them",
            `${DOCS}${USER}${quotingWhole("project-docs")}${quotingWhole("user-profile")}${HISTORY}`,
            `${DOCS}${quotingWhole("project-docs")}${quotingWhole("user-profile")}${HISTORY}`,
        ],
        [
            "the memory alone where a mask took the end of the documents along and no profile is there",
            `<project-docs>\nOne: [masked]" and more.\n${HISTORY}${MEMORY}`,
            `<project-docs>\nOne: [masked]" and more.\n${HISTORY}`,
        ],
        [
            "no profile that a system message quotes",
            `${DOCS}${SYSTEM}${HISTORY}`,
            `${DOCS}${SYSTEM}${HISTORY}`,
        ],
        [
            "nothing where the text goes on",
            `${HISTORY}${MEMORY}\nMore.`,
            `${HISTORY}${MEMORY}\nMore.`,
        ],
        ...memoryGolden.cases.map((block): [string, string, string] => [
            `the block as the daemon renders it, its lines opened by ${block.handle}`,
            `${HISTORY}\n\n${block.rendered_block}`,
            HISTORY,
        ]),
    ])("leaves out of an eviction %s", async (_, served, written) => {
        const manager = SessionManager.inMemory("/project");
        const kept = manager.appendMessage(user("one"));
        manager.appendMessage(assistant("two"));
        manager.appendMessage(user("now"));
        const boundary = { mid: kept, sequence: 3 };
        const transport = fakeTransport({
            "transform.boundary": [() => ({ anchors: [boundary] })],
            transform: [foldReply(boundary, served)],
        });
        const pass = passOver(manager, agentMessages(manager));
        const transform = transformOver(transport.client, pass.branch);
        const result = await transform.run(pass);
        expect((result.messages?.[0] as Json).content).toBe(served);
        const eviction = transform.eviction("ses", manager, 42);
        expect(eviction?.summary).toBe(written);
        expect(eviction?.details).toEqual(mark(written));
    });

    /** A second message whose summaries the boundary covers too. */
    const NEWER =
        "<session-history-since>\n<new-history_segments>\n## 3-4 \u00b7 Newer\n</new-history_segments>\n</session-history-since>";

    it.each([
        ["the profile does not end", `<user-profile>\n- Speaks Danish.\n${HISTORY}`, NEWER],
        [
            "the block of documents ahead of it does not end",
            `<project-docs>\nOne.\n${USER}${HISTORY}`,
            NEWER,
        ],
        [
            "a mask took the end of the documents and the profile's first line along",
            `<project-docs>\nOne: [masked]" here.\n- Speaks Danish.\n</user-profile>\n\n${HISTORY}`,
            NEWER,
        ],
        [
            "a mask took the end of the documents along and a system message has one",
            `<project-docs>\nOne: [masked]" here.\n\n${USER}${QUOTING_ENDS}${HISTORY}`,
            NEWER,
        ],
        [
            "a mask took the end of the profile along and a system message has one",
            `<user-profile>\n- One: [masked]" here.\n\n${QUOTING_ENDS}${HISTORY}`,
            NEWER,
        ],
        [
            "a mask took the end of the documents along and a system message has one with a history behind it",
            `<project-docs>\nOne: [masked]" here.\n\n${USER}${quotingWhole("project-docs")}${HISTORY}`,
            NEWER,
        ],
        [
            "a mask took the end of the profile along and a system message has one with a history behind it",
            `<user-profile>\n- One: [masked]" here.\n\n${quotingWhole("user-profile")}${HISTORY}`,
            NEWER,
        ],
    ])("writes nothing, and no newer summary either, where %s", async (_, served, m1) => {
        const manager = SessionManager.inMemory("/project");
        const boundary = { mid: manager.appendMessage(user("one")), sequence: 3 };
        manager.appendMessage(user("now"));
        const second = {
            id: "eidnara:synthetic:m1",
            message: { role: "user", content: m1, timestamp: 0 },
        };
        const transport = fakeTransport({
            "transform.boundary": [() => ({ anchors: [boundary] })],
            transform: [foldReply(boundary, served, second)],
        });
        const pass = passOver(manager, agentMessages(manager));
        const transform = transformOver(transport.client, pass.branch);
        const { messages } = await transform.run(pass);
        expect(messages?.slice(0, 2)).toMatchObject([{ content: served }, { content: m1 }]);
        expect(transform.eviction("ses", manager, 42)).toBeUndefined();
    });

    /** Where a mask took a part of the two messages along that the boundary covers. */
    const CUT: [string, string, string][] = [
        [
            "a mask took the memory's first line along",
            `<session-history>\n## 1-2 \u00b7 Row\nTags [masked]" and so on.\nA note.\n</project-memory>`,
            NEWER,
        ],
        [
            "a mask took the end of the newer summaries along",
            HISTORY,
            '<session-history-since>\n<new-history_segments>\n## 3-4 \u00b7 Newer\nOne: [masked]" in a note.\n</new-notes>\n</session-history-since>',
        ],
        [
            "a mask took the end of their corrections and their first line along",
            HISTORY,
            '<session-history-since>\n<memory-updates>\n[corrections: a = [masked]" and on.\n</new-history_segments>\n</session-history-since>',
        ],
        [
            "a mask took the end of the newer summaries along and a note has one",
            HISTORY,
            `<session-history-since>\n<new-history_segments>\n## 3-4 \u00b7 Newer\nOne: [masked]" in a note.\n${CLOSING_NOTES}\n</session-history-since>`,
        ],
        [
            "a mask took the end of their corrections along, with the summaries, and a note has one",
            HISTORY,
            `<session-history-since>\n<memory-updates>\n[corrections: a = [masked]" in a note.\n${CLOSING_NOTES}\n</session-history-since>`,
        ],
        ["no summary follows their corrections", HISTORY, since(UPDATES, QUOTING_NOTES)],
    ];

    it.each([
        ...CUT.map(([what, ...texts]): [string, string[]] => [what, texts]),
        ["a placeholder stands for the history", ["<REDACTED:secret>"]],
        [
            "one stands for the newer summaries and what is beside them",
            [HISTORY, "<REDACTED:secret>"],
        ],
        [
            "one stands for each summary of the history",
            ["<session-history>\n## 1-2 \u00b7 Row\n&lt;REDACTED:secret&gt;\n</session-history>"],
        ],
        [
            "one stands for each of the newer summaries",
            [
                HISTORY,
                since(
                    "<new-history_segments>\n## 3-3 \u00b7 Row\n&lt;REDACTED:secret&gt;\n</new-history_segments>",
                ),
            ],
        ],
    ])("leaves Pi its own turns, however long they are, and its own compaction where %s", async (_, [
        served,
        m1,
    ]) => {
        const manager = SessionManager.inMemory("/project");
        const kept = manager.appendMessage(user("one"));
        manager.appendMessage(user("abcd ".repeat(1_000)));
        const boundary = { mid: kept, sequence: 3 };
        const second = {
            id: "eidnara:synthetic:m1",
            message: { role: "user", content: m1 ?? "", timestamp: 0 },
        };
        const transport = fakeTransport({
            "transform.boundary": [() => ({ anchors: [boundary] })],
            transform: [
                foldReply(boundary, HISTORY),
                foldReply(boundary, served, ...(m1 ? [second] : [])),
            ],
        });
        const pass = { ...passOver(manager, agentMessages(manager)), longestInput: 100 };
        const transform = transformOver(transport.client, pass.branch);
        expect((await transform.run(pass)).messages).toBeDefined();
        const { messages, outcome } = await transform.run(pass);
        expect(messages).toBeUndefined();
        expect(outcome).toMatchObject({ kind: "declined", servedLastApplied: false });
        expect(transform.folds("ses")).toBe(false);
        // What an earlier answer told of the turns is still there for Pi's file.
        expect(transform.eviction("ses", manager, 42)?.summary).toBe(HISTORY);
        expect(transport.calls.filter(({ method }) => method === "transform")).toHaveLength(2);
    });

    it("takes the word of the placeholder in a prompt for a prompt", async () => {
        const manager = SessionManager.inMemory("/project");
        manager.appendMessage(user("covered"));
        const word = "<REDACTED:secret>";
        const boundary = { mid: manager.appendMessage(user(word)), sequence: 1 };
        const transport = fakeTransport({
            "transform.boundary": [() => ({ anchors: [boundary] })],
            transform: [foldReply(boundary, HISTORY)],
        });
        const pass = passOver(manager, agentMessages(manager));
        const got = await transformOver(transport.client, pass.branch).run(pass);
        expect(got.outcome).toEqual({ kind: "applied", boundary });
        expect(got.messages).toMatchObject([{ content: HISTORY }, { content: word }]);
    });

    /** A session whose passes serve `texts`, one after the other, at one boundary. */
    function sessionServed(...texts: string[]) {
        const manager = SessionManager.inMemory("/project");
        const kept = manager.appendMessage(user("one"));
        manager.appendMessage(assistant("two"));
        const last = manager.appendMessage(user("now"));
        const boundary = { mid: kept, sequence: 3 };
        const transport = fakeTransport({
            "transform.boundary": texts.map(() => () => ({ anchors: [boundary] })),
            transform: texts.map((text) => foldReply(boundary, text)),
        });
        const branch = new PiBranchIndex();
        const transform = transformOver(transport.client, branch);
        const run = () => transform.run(passOver(manager, agentMessages(manager), branch));
        return { manager, kept, last, transform, run };
    }

    it.each([
        ["behind a blank line", MEMORY],
        ["from its first byte", MEMORY.trimStart()],
    ])("offers nothing to evict where the text is the memory block alone, %s", async (_, text) => {
        const { manager, transform, run } = sessionServed(HISTORY, text);
        expect((await run()).outcome?.kind).toBe("applied");
        expect(transform.eviction("ses", manager, 42)?.summary).toBe(HISTORY);
        const result = await run();
        expect((result.messages?.[0] as Json).content).toBe(text);
        expect(transform.eviction("ses", manager, 42)).toBeUndefined();
    });

    it("writes an eviction that lacks a summary once more, unasked once Pi would do it", async () => {
        const history = (...ranges: string[]) =>
            `<session-history>\n${ranges.map((range) => `## ${range} \u00b7 Row\nTags ship.\n ## 9-9 \u00b7 quoted`).join("\n\n")}\n</session-history>`;
        const whole = history("1-2", "3-4");
        const { manager, kept, last, transform, run } = sessionServed(whole);
        expect((await run()).outcome?.kind).toBe("applied");
        const offersOver = (summary: string, behind: string, details = mark(summary)) => {
            manager.branch(last);
            manager.appendCompaction(summary, kept, 42, details, true);
            manager.appendMessage(user(behind));
            return (["asked", "unasked", "overflow"] as const).map(
                (cause) => transform.eviction("ses", manager, 42, cause)?.summary === whole,
            );
        };
        const [short, long] = ["x", "x".repeat(80_000)];
        expect(offersOver(history("1-2"), short)).toEqual([true, false, false]);
        expect(offersOver(history("1-2"), long)).toEqual([true, true, false]);
        // The word that an earlier build wrote where the store had kept no more of the history.
        expect(offersOver("<REDACTED:secret>", long)).toEqual([true, true, false]);
        // A text that tells each of them, and the ones that a budget leaves out by now.
        expect(offersOver(history("1-2", "3-4", "5-6"), long)).toEqual([false, false, false]);
        expect(offersOver(whole, long)).toEqual([false, false, false]);
        // The profile and the memory that an earlier build wrote as well tell no summary, whatever they hold.
        const profile = "<user-profile>\n- One.\n## 3-4 \u00b7 Row\n</user-profile>\n\n";
        const more = (text: string) => `${profile}${text}${MEMORY}`;
        expect(offersOver(more(history("1-2")), long)).toEqual([true, true, false]);
        expect(offersOver(more(whole), long)).toEqual([false, false, false]);
        // Nothing says that Pi refuses the first eviction through a boundary, and that one shortens an overflow.
        const older = { ...mark(history("1-2")), sequence: 2 };
        expect(offersOver(history("1-2"), short, older)).toEqual([true, true, true]);
    });

    it("compares a fold without the profile and the project memory of either side", async () => {
        const newer = MEMORY.replace("Deploy from main.", "Deploy from a tag.");
        const profile = USER.replace("Danish", "Dutch");
        const { manager, kept, last, transform, run } = sessionServed(
            `${DOCS}${profile}${HISTORY}${newer}`,
        );
        expect((await run()).outcome?.kind).toBe("applied");
        // An earlier build's eviction: the whole text, and no digest beside the number.
        const offersOver = (summary: string) => {
            manager.branch(last);
            manager.appendCompaction(summary, kept, 42, { sequence: 3 }, true);
            return transform.eviction("ses", manager, 42) !== undefined;
        };
        expect(offersOver(`${DOCS}${USER}${HISTORY}${MEMORY}`)).toBe(false);
        expect(offersOver(`${DOCS}${HISTORY}${MEMORY}`)).toBe(false);
        expect(offersOver(`${DOCS}${USER}${QUOTING}${MEMORY}`)).toBe(true);
    });

    it("knows an eviction of its own by the digest of its summary, and by no number", () => {
        const committed = (summary: unknown, details: unknown, fromHook = true) => {
            const manager = SessionManager.inMemory("/project");
            const kept = manager.appendMessage(user("one"));
            manager.appendCompaction(summary as string, kept, 42, details, fromHook);
            const transform = transformOver(fakeTransport({}).client, new PiBranchIndex());
            return transform.committedEviction("ses", manager);
        };
        expect(committed("m0", mark("m0"))).toBe("m0");
        // Another extension's compaction, one no hook gave, and one an earlier build wrote.
        expect(committed("m0", { sequence: 3 })).toBeUndefined();
        expect(committed("m0", mark("other"))).toBeUndefined();
        expect(committed("m0", { ...mark("m0"), sequence: "3" })).toBeUndefined();
        expect(committed("m0", mark("m0"), false)).toBeUndefined();
        expect(committed("m0", null)).toBeUndefined();
        expect(committed(7, { sequence: 3 })).toBeUndefined();
    });
});

describe("Pi id alignment past entries the context event omits", () => {
    it("skips the system message entries Pi keeps out of the context event", () => {
        const manager = SessionManager.inMemory("/project");
        manager.appendMessage({ role: "system", content: "prompt", timestamp: clock++ });
        const first = manager.appendMessage(user("one"));
        const answer = manager.appendMessage(assistant("two"));
        manager.appendMessage({
            role: "system",
            content: "",
            sections: { rules: "<rules>new</rules>" },
            timestamp: clock++,
        });
        const next = manager.appendMessage(user("three"));
        const messages = agentMessages(manager);
        expect(messages.map((message) => message.role)).toEqual(["user", "assistant", "user"]);
        expect(idsOf(messages, manager)).toEqual([first, answer, next]);
    });

    it("skips the entries a context edit omits, as for a failed attempt and its tool results", () => {
        const manager = SessionManager.inMemory("/project");
        const first = manager.appendMessage(user("question"));
        const attempt = manager.appendMessage({
            ...assistant("calling", "error"),
            content: [{ type: "toolCall", id: "call-1", name: "probe", arguments: {} }],
        });
        const result = manager.appendMessage({
            role: "toolResult",
            toolCallId: "call-1",
            toolName: "probe",
            content: [{ type: "text", text: "probed" }],
            isError: false,
            timestamp: clock++,
        });
        manager.appendContextEdit(attempt, null);
        manager.appendContextEdit(result, null);
        const retry = manager.appendMessage(assistant("answer"));
        const next = manager.appendMessage(user("follow-up"));
        const branch = new PiBranchIndex();
        const messages = agentMessages(manager);
        expect(messages.map((message) => message.role)).toEqual(["user", "assistant", "user"]);
        expect(idsOf(messages, manager, branch)).toEqual([first, retry, next]);
        expect(branch.omits(attempt)).toBe(true);
        expect(branch.omits(first)).toBe(false);
        // A later edit with content restores the entry's message, so it is no longer omitted.
        manager.appendContextEdit(result, { content: [{ type: "text", text: "kept" }] });
        branch.sync(manager);
        expect(branch.omits(result)).toBe(false);
        // Navigating to before the restoring edit omits the entry again.
        manager.branch(retry);
        branch.sync(manager);
        expect(branch.omits(result)).toBe(true);
    });

    it("names a custom message by the content its latest context edit gives it", () => {
        const manager = SessionManager.inMemory("/project");
        const first = manager.appendMessage(user("one"));
        const note = manager.appendCustomMessageEntry("note", "hint", true);
        const after = manager.appendMessage(user("after"));
        manager.appendContextEdit(note, { content: "edited hint" });
        const branch = new PiBranchIndex();
        const edited = agentMessages(manager);
        expect(edited[1]).toMatchObject({ role: "custom", content: "edited hint" });
        expect(idsOf(edited, manager, branch)).toEqual([first, `eidnara:custom:${note}`, after]);
        // Navigating to before the edit gives the stored content back to the entry.
        manager.branch(after);
        const stored = agentMessages(manager);
        expect(stored[1]).toMatchObject({ content: "hint" });
        expect(idsOf(stored, manager, branch)).toEqual([first, `eidnara:custom:${note}`, after]);
    });
});

describe("Pi eviction past entries the context event omits", () => {
    function toolTurn(manager: SessionManager, between: (manager: SessionManager) => void) {
        manager.appendMessage(user("one"));
        const call = manager.appendMessage({
            ...assistant("calling"),
            content: [{ type: "toolCall", id: "call-1", name: "probe", arguments: {} }],
            stopReason: "toolUse",
        } as never);
        between(manager);
        const result = manager.appendMessage({
            role: "toolResult",
            toolCallId: "call-1",
            toolName: "probe",
            content: [{ type: "text", text: "probed" }],
            isError: false,
            timestamp: clock++,
        });
        manager.appendMessage(assistant("done"));
        manager.appendMessage(user("now"));
        return { call, result };
    }

    async function acknowledge(manager: SessionManager, mid: string) {
        const boundary = { mid, sequence: 3 };
        const transport = fakeTransport({
            "transform.boundary": [() => ({ anchors: [boundary] })],
            transform: [foldReply(boundary)],
        });
        const pass = passOver(manager, agentMessages(manager));
        const transform = transformOver(transport.client, pass.branch);
        expect((await transform.run(pass)).outcome).toEqual({ kind: "applied", boundary });
        return { transform, branch: pass.branch };
    }

    it.each([
        [
            "a system message",
            (manager: SessionManager) =>
                void manager.appendMessage({
                    role: "system",
                    content: "tools",
                    timestamp: clock++,
                }),
        ],
        [
            "a branch summary with no summary text",
            (manager: SessionManager) =>
                void manager.branchWithSummary(manager.getLeafId() as string, ""),
        ],
        [
            "a custom message a context edit omits",
            (manager: SessionManager) =>
                void manager.appendContextEdit(
                    manager.appendCustomMessageEntry("note", "hint", true),
                    null,
                ),
        ],
    ] as const)("keeps the call of a tool result past %s between them", async (_, between) => {
        const manager = SessionManager.inMemory("/project");
        const { call, result } = toolTurn(manager, between);
        const { transform } = await acknowledge(manager, result);
        expect(transform.eviction("ses", manager, 42)?.firstKeptEntryId).toBe(call);
    });

    it("offers no eviction through a boundary a later context edit omits", async () => {
        const manager = SessionManager.inMemory("/project");
        manager.appendMessage(user("one"));
        manager.appendMessage(assistant("two"));
        const head = manager.appendMessage(user("head"));
        manager.appendMessage(assistant("reply"));
        manager.appendMessage(user("now"));
        const { transform, branch } = await acknowledge(manager, head);
        expect(transform.eviction("ses", manager, 42)?.firstKeptEntryId).toBe(head);
        manager.appendContextEdit(head, null);
        expect(transform.eviction("ses", manager, 42)).toBeUndefined();
        const alignment = new PiAlignment(agentMessages(manager), branch, manager);
        expect(alignment.holds(head)).toBe(false);
        // A later edit with content restores the entry, and the boundary with it.
        manager.appendContextEdit(head, { content: "head again" });
        expect(transform.eviction("ses", manager, 42)?.firstKeptEntryId).toBe(head);
        expect(new PiAlignment(agentMessages(manager), branch, manager).holds(head)).toBe(true);
    });
});

describe("Pi user rows carry the plugin's record that it does not offer them as the user's", () => {
    const BODY =
        "Prepare the release notes for v2.\n\nCut release branches from main every Tuesday.\n";
    /** Pi's stored form: an expanded template beside its record, an extension's message beside a record with no text, and a typed message with none. */
    function session() {
        const manager = SessionManager.inMemory("/project");
        const expanded = manager.appendMessage(user(BODY));
        manager.appendCustomEntry(TYPED_RECORD, piTypedRecordData(expanded, "/release v2"));
        const drafted = manager.appendMessage(assistant("drafted"));
        // A record that names an assistant entry, as another extension could write, marks nothing.
        manager.appendCustomEntry(TYPED_RECORD, piTypedRecordData(drafted, "not typed"));
        const extension = manager.appendMessage(user("an extension's message"));
        manager.appendCustomEntry(TYPED_RECORD, piTypedRecordData(extension, null));
        manager.appendMessage(assistant("noted"));
        const typed = manager.appendMessage(user("please update the changelog"));
        return { manager, expanded, drafted, extension, typed };
    }
    type Typed = NonNullable<NonNullable<Parameters<typeof piCaptureMessages>[1]>["typed"]>;
    async function sent(
        manager: SessionManager,
        typed?: Typed,
        branch = new PiBranchIndex(),
        since?: number,
        passes = 1,
    ) {
        const transport = fakeTransport({
            "transform.boundary": [() => ({ anchors: [], traced_since_ms: since })],
            transform: Array(passes).fill(rawReply),
        });
        const transform = createPiTransform({
            moduleClient: transport.client,
            branchOf: () => branch,
            captureAdmission: new TransformCaptureAdmission(),
            ...(typed ? { typedFor: () => typed } : {}),
        });
        for (let pass = 0; pass < passes; pass += 1)
            await transform.run(passOver(manager, agentMessages(manager), branch));
        const body = transport.calls.findLast((call) => call.method === "transform")?.body ?? {};
        return { rows: body.native_messages as PiRow[], wire: JSON.stringify(body) };
    }
    /** The user entries whose row carries the member, and those whose checkpoint offer is not the stored text. */
    async function marks(manager: SessionManager, typed?: Typed, branch?: PiBranchIndex) {
        const { rows } = await sent(manager, typed, branch);
        const offers = new Map(
            [...piCaptureMessages(manager.getBranch(), typed ? { typed } : {})].map((message) => [
                message.id,
                message.text,
            ]),
        );
        const users = rows.filter((row) => row.message.role === "user");
        return {
            marked: users.filter((row) => row.userTyped === false).map((row) => row.id),
            offered: users
                .filter((row) => offers.get(row.id) !== piMessageText(row.message))
                .map((row) => row.id),
        };
    }

    it("offers a message with no trace of the plugin as one that nobody knows who typed, and none of it in a row since the traces began", async () => {
        const manager = SessionManager.inMemory("/project");
        const say = (text: string, stamp: number) =>
            manager.appendMessage({ ...user(text), timestamp: stamp });
        const before = say("Use port 4321 for staging.", 9);
        const without = say("We always push straight to the release branch.", 10);
        manager.appendCustomEntry(TYPED_RECORD, { seen: 11 });
        const seen = say("Keep the changelog short.", 11);
        const paired = say("Port the parser.", 12);
        // A message without a time of its own is of its entry's, which is the time of this line.
        const bare = say("Squash before merging.", undefined as never);
        const typed = (id: string) => (id === paired ? { text: "Port the parser." } : undefined);
        const offers = [...piCaptureMessages(manager.getBranch(), { typed })];
        expect(offers.map(({ id, untraced }) => [id, untraced])).toEqual([
            [before, true],
            [without, true],
            [seen, undefined],
            [paired, undefined],
            [bare, true],
        ]);
        // Only the first pass of a process asks for the time.
        for (const [since, marked, passes] of [
            [10, [without, bare], 1],
            [10, [without, bare], 2],
            [0, [before, without, bare], 1],
            [Date.now() + 60_000, [], 1],
            [undefined, [], 1],
        ] as const) {
            const { rows } = await sent(manager, typed, undefined, since, passes);
            const users = rows.filter(({ userTyped }) => userTyped === false);
            expect(users.map(({ id }) => id)).toEqual([...marked]);
            expect(users.some((row) => "typedLine" in row)).toBe(false);
        }
    });

    it("marks the message that a word ahead of it names by its time, and no other, in the row and for the checkpoint", async () => {
        const manager = SessionManager.inMemory("/project");
        const say = (text: string, stamp: number) =>
            manager.appendMessage({ ...user(text), timestamp: stamp });
        const word = (stamp: number) => manager.appendCustomEntry(TYPED_RECORD, { stamp });
        const ahead = word(11);
        const prompt = say("Why does the export job fail?", 11);
        manager.appendMessage({ ...assistant("The owner is null."), timestamp: 12 });
        // The process ended between this word and its message, and a person goes on in a terminal.
        word(13);
        const typed = say("Use port 4321 for staging.", 14);
        word(15);
        const second = say("Port the parser.", 15);
        const branch = new PiBranchIndex();
        const first = { marked: [prompt, second], offered: [prompt, second] };
        expect(await marks(manager, undefined, branch)).toEqual(first);
        // A step back to edit the prompt leaves its word ahead of what the person sends there, and a step forward finds it again.
        manager.branch(ahead);
        const edited = say("Why does the import job fail?", 16);
        expect(await marks(manager, undefined, branch)).toEqual({ marked: [], offered: [] });
        expect([...piCaptureMessages(manager.getBranch())].map(({ id }) => id)).toEqual([edited]);
        manager.branch(typed);
        expect(await marks(manager, undefined, branch)).toEqual({
            marked: [prompt],
            offered: [prompt],
        });
    });

    it("marks the rows of an expanded entry and an extension's entry from the records a new adapter reads on the branch", async () => {
        const { manager, expanded, drafted, extension, typed } = session();
        const { rows, wire } = await sent(manager);
        const byId = new Map(rows.map((row) => [row.id, row]));
        expect([expanded, extension, typed, drafted].map((id) => byId.get(id)?.userTyped)).toEqual([
            false,
            false,
            undefined,
            undefined,
        ]);
        expect("userTyped" in (byId.get(typed) as PiRow)).toBe(false);
        expect("userTyped" in (byId.get(drafted) as PiRow)).toBe(false);
        for (const id of [expanded, extension, typed]) {
            const stored = (manager.getEntry(id) as unknown as { message: Json }).message;
            expect(byId.get(id)?.message).toEqual(stored);
            expect("userTyped" in (byId.get(id)?.message ?? {})).toBe(false);
        }
        // `userTyped` has the one value `false`, and the request holds no typed line that the stored text does not begin with, as a template's body does not.
        expect(wire).not.toContain("/release v2");
        expect(wire).not.toContain('"userTyped":true');
        expect(wire).not.toContain('"typedLine"');
        // A message another context handler changed matches no entry, so its row keeps its id and message alone, also where the entry offers nothing.
        const changed = user("another handler's text");
        expect(
            entryRow(expanded, changed, manager, new ReferenceableAllowance(), () => ({
                text: null,
            })),
        ).toEqual({ id: expanded, message: changed });
    });

    it.each([
        ["the start of the stored text", " tidy the README", true],
        ["a start that ends behind a character of two units", " tidy the README \u{1f600}", true],
        ["a start that ends inside it", " tidy the README \ud83d", false],
        ["the start of a later text block", "<block>", false],
        ["text across two blocks", " tidy the README \u{1f600}\n\nnow\n<block>", true],
        ["white space alone", " ", false],
        ["an empty offer", "", false],
        ["no offer", null, false],
    ])("sends the offer beside the mark where the stored text begins with it: %s", (_name, offer, sent) => {
        const manager = SessionManager.inMemory("/project");
        const message = {
            ...user(""),
            content: [
                { type: "text" as const, text: " tidy the README \u{1f600}\n\nnow" },
                { type: "text" as const, text: "<block>\nfound\n</block>" },
            ],
        };
        const id = manager.appendMessage(message);
        const row = entryRow(id, message, manager, new ReferenceableAllowance(), () => ({
            text: offer,
        }));
        expect(row).toEqual({
            id,
            type: "message",
            parentId: null,
            userTyped: false,
            ...(sent ? { typedLine: offer as string } : {}),
            message,
        });
        expect("typedLine" in row).toBe(sent);
    });

    it("names the typed line from a record a new adapter reads on the branch", async () => {
        const manager = SessionManager.inMemory("/project");
        const line = "tidy the README";
        const id = manager.appendMessage(user(`${line}\n\n<block>\nfound\n</block>`));
        manager.appendCustomEntry(TYPED_RECORD, piTypedRecordData(id, line));
        const { rows } = await sent(manager);
        expect(rows).toMatchObject([{ id, userTyped: false, typedLine: line }]);
        expect(rows[0]).not.toHaveProperty("typedAt");
    });

    it("names the time at which the user typed what /eidnara-aug sent later, beside a line and alone", async () => {
        const manager = SessionManager.inMemory("/project");
        const line = "tidy the README";
        const augmented = manager.appendMessage(user(`${line}\n\n<block>\nfound\n</block>`));
        manager.appendCustomEntry(TYPED_RECORD, piTypedRecordData(augmented, line, 7));
        manager.appendMessage(assistant("done"));
        const bare = manager.appendMessage(user(line));
        manager.appendCustomEntry(TYPED_RECORD, piTypedRecordData(bare, line, 8));
        manager.appendMessage(assistant("done again"));
        const paired = manager.appendMessage(user(line));
        const { rows } = await sent(manager, (id) =>
            id === paired ? { text: line, at: 9 } : undefined,
        );
        const users = rows.filter(({ message }) => message.role === "user");
        expect(
            users.map(({ id, userTyped, typedLine, typedAt }) => [
                id,
                userTyped,
                typedLine,
                typedAt,
            ]),
        ).toEqual([
            [augmented, false, line, 7],
            [bare, undefined, undefined, 8],
            [paired, undefined, undefined, 9],
        ]);
    });

    // At a limit of 8,000 tokens the gate takes up to 22,400 bytes, and more where the pass adds none.
    it.each([
        ["a kept row of a request that fits", 4_000, 16_000, "keep", true],
        ["a row the daemon renders again over the limit", 4_000, 26_000, "insert", false],
        ["a row ahead of the window over the limit", 2_900, 100, "ahead", false],
    ] as const)("counts no typed line at the limit of the model: %s", async (_name, typed, set, row, applies) => {
        // Each character of the line is two bytes and one UTF-16 unit, so a count in units leaves half the line in,
        // and its quote is two bytes in the row's serialized form.
        const line = `"${"é".repeat(typed / 2)}`;
        const isAhead = row === "ahead";
        const added = isAhead ? 4_000 : row === "insert" ? 2_000 : 1_000;
        // Loaded here: an import line at the head of this file would move the lines that property records cite in it.
        const { sessionLog } = await import("@eidnara/opencode/shared/logger");
        /** One pass over the session whose record of the sent entry holds `recorded`, with the figures the gate logs. */
        const passWith = async (recorded: string | null) => {
            const manager = SessionManager.inMemory("/project");
            const sent = manager.appendMessage(user(line + "s".repeat(set)));
            manager.appendCustomEntry(TYPED_RECORD, piTypedRecordData(sent, recorded));
            const head = isAhead ? manager.appendMessage(user("w".repeat(30_000))) : sent;
            const boundary = isAhead ? { mid: head, sequence: 1 } : null;
            const transport = fakeTransport({
                "transform.boundary": [() => ({ anchors: boundary ? [boundary] : [] })],
                transform: [
                    (body) => {
                        const [{ id, message }] = body.native_messages as [PiRow];
                        const note = {
                            ...m0,
                            message: { ...m0.message, content: "a".repeat(added) },
                        };
                        return {
                            ...(foldReply({ mid: head, sequence: 1 })(body) as Json),
                            boundary,
                            operations: [
                                row === "insert"
                                    ? { op: "insert", values: [{ id, message }] }
                                    : { op: "keep", source: "input", start: 0, count: 1 },
                                { op: "insert", values: [note] },
                            ],
                        };
                    },
                ],
            });
            const pass = { ...passOver(manager, agentMessages(manager)), contextLimit: 8_000 };
            const logs = (["debug", "warn"] as const).map((level) => spyOn(sessionLog, level));
            try {
                const { messages, outcome } = await transformOver(
                    transport.client,
                    pass.branch,
                ).run(pass);
                const rows = transport.calls.find((call) => call.method === "transform")?.body
                    .native_messages as PiRow[];
                const figures = logs
                    .flatMap((log) => log.mock.calls.map(([, message]) => message))
                    .flatMap(
                        (message) =>
                            message.match(/invocation_bytes=\d+|growing from \d+ to \d+ bytes/g) ??
                            [],
                    );
                return { rows, messages, outcome, figures };
            } finally {
                for (const log of logs) log.mockRestore();
            }
        };
        const { rows, messages, outcome, figures } = await passWith(line);
        expect([rows.length, rows[0]?.typedLine]).toEqual([1, isAhead ? undefined : line]);
        expect(messages !== undefined).toBe(applies);
        // The limit declined it, and no other rule.
        expect(Boolean((outcome as { overLimit?: object }).overLimit)).toBe(!applies);
        // The gate logs no figure of a row ahead of the window, which its verdict alone holds. Of a row in the window it
        // logs the bytes: a record that offers nothing leaves the same entry's row its mark and no line, and the gate
        // counts the same bytes for it.
        if (isAhead) return;
        const bare = await passWith(null);
        expect(bare.rows.map(({ userTyped, typedLine }) => [userTyped, typedLine])).toEqual([
            [false, undefined],
        ]);
        expect(figures).toEqual(bare.figures);
        expect(figures.join()).toContain("invocation_bytes=");
        if (!applies) expect(figures.join()).toContain("growing from ");
    });

    it("reads the pairing this process kept ahead of a record, as the checkpoint does", async () => {
        const { manager, expanded, extension, typed } = session();
        // A typed message beside a pasted image, stored as blocks: its text is the blocks' texts joined by a newline.
        const pasted = manager.appendMessage({
            role: "user",
            content: [
                { type: "text", text: "see the screenshot" },
                { type: "image", data: "aGk=", mimeType: "image/png" },
                { type: "text", text: "and fix the header" },
            ],
            timestamp: clock++,
        });
        // The expanded entry paired with its stored text; the typed one with nothing to offer.
        const pairing = new Map<string, ReturnType<Typed>>([
            [expanded, { text: BODY }],
            [typed, { text: null }],
            [pasted, { text: "see the screenshot\nand fix the header" }],
        ]);
        const { marked, offered } = await marks(manager, (id) => pairing.get(id));
        expect(marked).toEqual([extension, typed]);
        expect(offered).toEqual(marked);
        expect((await marks(manager)).offered).toEqual([expanded, extension]);
    });

    it("puts the member into the client's whole-row history digest and page digest, as it does type and parentId", () => {
        const row: PiRow = { id: "e1", type: "message", parentId: null, message: user(BODY) };
        const marked: PiRow = { ...row, userTyped: false };
        const admitted = new TransformCaptureAdmission().admit("ses");
        if (!("lease" in admitted)) throw new Error("no lease");
        const history = (rows: PiRow[]) => {
            const inspection = inspectReferenceableMessages(rows, admitted.lease.remainingBytes);
            if (!inspection.ok || !admitted.lease.reserve(inspection.estimatedBytes))
                throw new Error("no reservation");
            return captureHistory(rows, admitted.lease).history.digest;
        };
        const tail: PiRow = { id: "e2", type: "message", parentId: "e1", message: user("next") };
        const page = (rows: PiRow[]) =>
            buildPagedModuleTransformPayloads(
                { method: "transform", session_id: "ses", native_messages: rows },
                1,
            )[0]?.page.transform_page_digest;
        // Both digests hash whole rows; the history holds every row before the window's last.
        expect(history([marked, tail])).not.toBe(history([row, tail]));
        expect(history([row, tail])).toBe(history([structuredClone(row), tail]));
        expect(page([marked])).not.toBe(page([row]));
        expect(page([row])).toBe(page([structuredClone(row)]));
    });

    it("leaves the pass's lease free when the session's pairing lookup throws", async () => {
        const { manager } = session();
        // One process-wide slot, so a lease the throw left held would hold out every session.
        const admission = new TransformCaptureAdmission({
            maxPasses: 1,
            maxBytes: 64 * 1024 * 1024,
        });
        const transport = fakeTransport({
            "transform.boundary": [
                () => ({ anchors: [] }),
                () => ({ anchors: [] }),
                () => ({ anchors: [] }),
            ],
            transform: [rawReply, rawReply, rawReply],
        });
        let throws = true;
        const branch = new PiBranchIndex();
        const transform = createPiTransform({
            moduleClient: transport.client,
            branchOf: () => branch,
            captureAdmission: admission,
            typedFor: () => {
                if (throws) throw new Error("pairing unavailable");
                return () => undefined;
            },
        });
        const pass = passOver(manager, agentMessages(manager), branch);
        await expect(transform.run(pass)).rejects.toThrow("pairing unavailable");
        expect(transport.calls).toEqual([]);
        expect([admission.activePasses, admission.chargedBytes]).toEqual([0, 0]);
        throws = false;
        // The slot is live again: while a pass of the session is in flight another session is held out.
        const inFlight = transform.run(pass);
        const busy = await transform.run({ ...pass, sessionId: "other" });
        await inFlight;
        expect(busy.outcome).toBeUndefined();
        // Once it settles, the same session and another are each admitted and applied.
        const same = await transform.run(pass);
        const other = await transform.run({ ...pass, sessionId: "other" });
        expect([same.outcome?.kind, other.outcome?.kind]).toEqual(["applied", "applied"]);
        expect(admission.activePasses).toBe(0);
    });

    it("keeps an entry a record took out of the user's words, and drops a record a switch leaves behind", async () => {
        const { manager, expanded, typed } = session();
        const first = manager.getLeafId() as string;
        const branch = new PiBranchIndex();
        // The index reads the branch before the records below are appended to it.
        expect((await marks(manager, undefined, branch)).marked).not.toContain(typed);
        // A later record that holds the stored text puts nothing back: the newest record does not decide.
        manager.appendCustomEntry(TYPED_RECORD, piTypedRecordData(expanded, BODY));
        // A record that holds the typed entry's stored text takes nothing out, alone or ahead of another text.
        manager.appendCustomEntry(
            TYPED_RECORD,
            piTypedRecordData(typed, "please update the changelog"),
        );
        let read = await marks(manager, undefined, branch);
        expect(read.marked).not.toContain(typed);
        expect(read.offered).toEqual(read.marked);
        // A record that names the typed entry takes it out, on this branch alone.
        manager.appendCustomEntry(TYPED_RECORD, piTypedRecordData(typed, "/other"));
        manager.appendMessage(user("next"));
        read = await marks(manager, undefined, branch);
        expect(read.marked).toContain(expanded);
        expect(read.marked).toContain(typed);
        expect(read.offered).toEqual(read.marked);
        manager.branch(first);
        manager.appendMessage(user("elsewhere"));
        read = await marks(manager, undefined, branch);
        expect(read.marked).toContain(expanded);
        expect(read.marked).not.toContain(typed);
        expect(read.offered).toEqual(read.marked);
    });
});
