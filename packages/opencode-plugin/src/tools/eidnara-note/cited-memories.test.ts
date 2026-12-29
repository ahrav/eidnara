import { describe, expect, test } from "bun:test";
import { KernelClient } from "../../shared/kernel-client";
import { FakeKernel, FakeKernelTransport } from "../../shared/kernel-client-testing/fake-kernel";
import { CITED_MEMORIES_HEAD, citedMemoryLines } from "./cited-memories";

const id = (letter: string) => `mem_${letter.repeat(32)}`;

function harness() {
    const kernel = new FakeKernel();
    const transport = new FakeKernelTransport(kernel);
    const client = new KernelClient({
        transport,
        enabled: true,
        sessionId: "ses-notes",
        projectRoot: "/tmp/notes",
    });
    return { kernel, transport, client };
}

describe("citedMemoryLines", () => {
    // A read that gives the notes as written lets a rule that the user took out, replaced or marked stale stand in a
    // note as the rule; a read that warns of every cited id warns of a rule that stands.
    test("names each cited memory that is gone, replaced or marked, and no memory that stands as cited", async () => {
        const { kernel, client } = harness();
        const seed = (letter: string, disposition: "active" | "stale" = "active") =>
            kernel.seedDecision({
                object_id: id(letter),
                decision_kind: "PROJECT_RULES",
                summary: `Rule ${letter}.`,
                disposition,
            });
        seed("a");
        seed("b", "stale");
        seed("c");
        kernel.seedCorrection(id("c"), {
            object_id: id("d"),
            decision_kind: "PROJECT_RULES",
            summary: "Rule c, said again.",
        });
        const notes = [
            "## Session Notes",
            "",
            `- **#1**: keep to ${id("a")} and to ${id("b")}`,
            `- **#2**: ${id("c")} holds; ${id("e")} too; and ${id("a")} once more`,
        ].join("\n");

        // `e` was never written, `c` was corrected into `d`, `b` is marked stale, and `a` stands.
        expect(await citedMemoryLines(client, notes, "ses-notes")).toBe(
            [
                "",
                "",
                CITED_MEMORIES_HEAD,
                `- ${id("b")}: marked stale.`,
                `- ${id("c")}: replaced; its newest version is ${id("d")}.`,
                `- ${id("e")}: no longer served.`,
            ].join("\n"),
        );
    });

    test("says nothing, and asks the daemon nothing, of notes that cite no memory or only memories that stand", async () => {
        const { kernel, transport, client } = harness();
        kernel.seedDecision({ object_id: id("a"), decision_kind: "PROJECT_RULES", summary: "A." });
        expect(
            await citedMemoryLines(client, "- **#1**: call Ada about the roof", "ses-notes"),
        ).toBe("");
        expect(transport.methods()).toEqual([]);
        expect(await citedMemoryLines(client, `- **#2**: keep to ${id("a")}`, "ses-notes")).toBe(
            "",
        );
    });
});
