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
