// Outside seat h583 (explore, fields), 1 January 2027: what the memory tool answers to a rejected approach whose
// `expiresAt` has already passed when it is stored. It stands on the seat's own branch, and no ticket lands it.
import { describe, expect, test } from "bun:test";
import { isAvailable, isServedMemoryDecisionRow, KernelClient } from "../../shared/kernel-client";
import { FakeKernel, FakeKernelTransport } from "../../shared/kernel-client-testing/fake-kernel";
import { EIDNARA_MEMORY_ACTOR, executeEidnaraMemory } from "./execute";
import type { EidnaraMemoryAction, EidnaraMemoryArgs } from "./types";

const SESSION = "ses-h583";
const ANTI_MEMORY = {
    trigger: "the zeta suite hangs",
    rejectedStrategy: "raise its timeout",
    rejectionReason: "the hang is a lost wake-up, and a longer wait hides it",
};

function harness() {
    const kernel = new FakeKernel();
    const transport = new FakeKernelTransport(kernel);
    const client = new KernelClient({
        transport,
        enabled: true,
        sessionId: SESSION,
        projectRoot: "/tmp/h583",
    });
    const call = (action: EidnaraMemoryAction, args: EidnaraMemoryArgs, toolCallId: string) =>
        executeEidnaraMemory({
            client,
            args: { ...args, action },
            action,
            identity: { sessionId: SESSION, toolCallId },
            actor: EIDNARA_MEMORY_ACTOR,
            disputeAdmitted: false,
        });
    /** The stored row of `objectId` as the explicit search's read answers it. */
    const stored = async (objectId: string) => {
        const read = await client.read({
            surface: "explicit_search",
            gated: false,
            objectIds: [objectId],
        });
        if (!isAvailable(read)) throw new Error("the read is not available");
        return read.rows.find((row) => row.object.object_id === objectId);
    };
    return { kernel, call, stored };
}

/** 1 June 2027, as a count of seconds: the unit that a model or a script most often has at hand. */
const IN_SECONDS = Date.UTC(2027, 5, 1) / 1_000;

describe("h583: a rejected approach that is stored already expired", () => {
    for (const [name, expiresAt] of [
        ["an expiry given in seconds", IN_SECONDS],
        ["an expiry a minute in the past", Date.now() - 60_000],
        ["an expiry of 1", 1],
    ] as const) {
        test(`${name} is refused, or its answer says that no list and no search will show it`, async () => {
            const { kernel, call, stored } = harness();
            const answer = await call(
                "create",
                { category: "REJECTED_APPROACH", antiMemory: { ...ANTI_MEMORY, expiresAt } },
                "call-1",
            ).catch(String);
            const objectId = answer.startsWith("{")
                ? ((JSON.parse(answer) as { objectId?: string }).objectId ?? "")
                : "";
            const row = objectId === "" ? undefined : await stored(objectId);
            const summary = row?.decision?.payload.summary ?? "";
            const served = row ? isServedMemoryDecisionRow(row, Date.now()) : undefined;
            const read =
                objectId === ""
                    ? "(not asked: nothing was stored)"
                    : await call("get", { objectIds: [objectId] }, "call-2").catch(String);
            console.log(
                `H583 ${name}: expiresAt=${expiresAt}\n  create answered: ${answer}\n  rows that stand in the store: ${kernel.liveRows().length}\n  stored last line: ${summary.split("\n").at(-1)}\n  served by list, search and counters now: ${served}\n  get answered: ${read}`,
            );
            // What the seat holds for right: nothing is stored, or the answer to the create tells the agent.
            expect(
                row === undefined || /expir|already|past|will not|no list|no search/i.test(answer),
            ).toBe(true);
        });
    }

    test("control: an expiry left out is stored 90 days out and served", async () => {
        const { call, stored } = harness();
        const answer = await call(
            "create",
            { category: "REJECTED_APPROACH", antiMemory: ANTI_MEMORY },
            "call-1",
        );
        const row = await stored((JSON.parse(answer) as { objectId: string }).objectId);
        const summary = row?.decision?.payload.summary ?? "";
        console.log(
            `H583 control: create answered: ${answer}\n  stored last line: ${summary.split("\n").at(-1)}`,
        );
        expect(row && isServedMemoryDecisionRow(row, Date.now())).toBe(true);
    });
});

describe("h583: what a revise does to the time that an approach has left", () => {
    test("a revise with no expiresAt starts the 90 days anew from the day of the revise", async () => {
        const { setSystemTime } = await import("bun:test");
        try {
            setSystemTime(new Date("2027-01-01T12:00:00Z"));
            const { call, stored } = harness();
            const created = JSON.parse(
                await call(
                    "create",
                    { category: "REJECTED_APPROACH", antiMemory: ANTI_MEMORY },
                    "call-1",
                ),
            ) as { objectId: string };
            const first = (await stored(created.objectId))?.decision?.payload.summary
                .split("\n")
                .at(-1);
            // 59 days on, with 31 of the 90 left.
            setSystemTime(new Date("2027-03-01T12:00:00Z"));
            const answer = await call(
                "revise",
                {
                    objectId: created.objectId,
                    category: "REJECTED_APPROACH",
                    antiMemory: { ...ANTI_MEMORY, rejectionReason: "the hang is a lost wake-up" },
                    reason: "shorter words",
                },
                "call-2",
            ).catch(String);
            const revised = answer.startsWith("{")
                ? (JSON.parse(answer) as { objectId?: string }).objectId
                : undefined;
            const second = revised
                ? (await stored(revised))?.decision?.payload.summary.split("\n").at(-1)
                : undefined;
            const day = 24 * 60 * 60 * 1_000;
            const at = (line: string | undefined) => Number(line?.replace("Expires at: ", ""));
            console.log(
                `H583 revise: created 2027-01-01 with "${first}" (${new Date(at(first)).toISOString()}); revised 2027-03-01, answered ${answer.slice(0, 160)}; the successor holds "${second}" (${Number.isFinite(at(second)) ? new Date(at(second)).toISOString() : "none"}); days added: ${(at(second) - at(first)) / day}`,
            );
            expect(first).toMatch(/^Expires at: \d+$/);
        } finally {
            setSystemTime();
        }
    });
});

describe("h583: what the tool can still do with an approach once its time has run out", () => {
    test("get, revise and archive of an expired approach, by what each answers", async () => {
        const { setSystemTime } = await import("bun:test");
        try {
            const answers: string[] = [];
            // Each act meets an approach of its own that nothing touched since it expired.
            for (const act of ["get", "revise", "archive", "create again"] as const) {
                setSystemTime(new Date("2027-01-01T12:00:00Z"));
                const { kernel, call } = harness();
                const created = JSON.parse(
                    await call(
                        "create",
                        { category: "REJECTED_APPROACH", antiMemory: ANTI_MEMORY },
                        "call-1",
                    ),
                ) as { objectId: string };
                // 91 days on: a day past the 90.
                setSystemTime(new Date("2027-04-02T12:00:00Z"));
                const args: Record<typeof act, [EidnaraMemoryAction, EidnaraMemoryArgs]> = {
                    get: ["get", { objectIds: [created.objectId] }],
                    revise: [
                        "revise",
                        {
                            objectId: created.objectId,
                            category: "REJECTED_APPROACH",
                            antiMemory: { ...ANTI_MEMORY, rejectionReason: "still a lost wake-up" },
                        },
                    ],
                    archive: [
                        "archive",
                        { objectId: created.objectId, reason: "its time ran out" },
                    ],
                    "create again": [
                        "create",
                        { category: "REJECTED_APPROACH", antiMemory: ANTI_MEMORY },
                    ],
                };
                const answer = await call(args[act][0], args[act][1], "call-2").catch(String);
                answers.push(
                    `H583 expired, ${act}: answered ${answer.slice(0, 330)}; rows that stand in the store: ${kernel.liveRows().length}`,
                );
            }
            console.log(answers.join("\n"));
            expect(answers[0]).toContain("missingObjectIds");
        } finally {
            setSystemTime();
        }
    });
});
