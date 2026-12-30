import { describe, expect, it } from "bun:test";
import { runTakenBack, type Word } from "../scripts/pair-memory";
import { RustTestHarness } from "../src/rust-harness";

const prereqs = RustTestHarness.detectPrereqs();

describe.skipIf(!prereqs.ok)("two open OpenCode sessions of one project", () => {
    it("gives the open session nothing of a rule behind its archive, its erase and the delete of the project's memory", async () => {
        const takenBack = await runTakenBack("oc-oc");
        expect(takenBack?.blocks).toEqual([
            {
                act: "ARCHIVE",
                before: ["harnwick", "pellbrook", "calvergate"],
                next: ["pellbrook", "calvergate"],
                turns: 1,
            },
            {
                act: "ERASE",
                before: ["pellbrook", "calvergate"],
                next: ["calvergate"],
                turns: 1,
            },
            { act: "DELETE", before: ["calvergate"], next: [], turns: 1 },
        ]);

        const crane =
            "Quay rule harnwick: the brackenquay crane is greased on the first day of a month.";
        const lamps = "Quay rule pellbrook: the brackenquay lamps are lit an hour before sunset.";
        const gate = "Quay rule calvergate: the brackenquay gate is locked by the last clerk.";
        const answers = (act: string, texts: string[], missing: Word[], words: Word[]) => ({
            act,
            got: texts,
            missing,
            found: texts,
            told: { get: words, search: words },
        });
        expect(takenBack?.keptIds).toEqual([
            answers("SEED", [gate, crane, lamps], [], ["harnwick", "pellbrook", "calvergate"]),
            answers("ARCHIVE", [gate, lamps], ["harnwick"], ["pellbrook", "calvergate"]),
            answers("ERASE", [gate], ["harnwick", "pellbrook"], ["calvergate"]),
            answers("DELETE", [], ["calvergate", "harnwick", "pellbrook"], []),
        ]);
        expect(takenBack?.servedOn).toEqual([]);
    }, 600_000);
});
