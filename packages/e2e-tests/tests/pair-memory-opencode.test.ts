import { describe, expect, it } from "bun:test";
import { mkdtempSync, readFileSync, realpathSync, rmSync } from "node:fs";
import { tmpdir } from "node:os";
import { join, resolve } from "node:path";
import type { PairSummary } from "../scripts/pair-memory";
import { RustTestHarness } from "../src/rust-harness";

const prereqs = RustTestHarness.detectPrereqs();

describe.skipIf(!prereqs.ok)("two open OpenCode sessions of one project", () => {
    it("gives the open session nothing of a rule behind its archive, its erase and the delete of the project's memory", async () => {
        const dir = realpathSync(mkdtempSync(join(tmpdir(), "pair-")));
        const path = resolve(import.meta.dir, "../scripts/pair-memory.ts");
        const options = ["--pair", "oc-oc", "--play", "taken-back", "--out", dir];
        const script = Bun.spawn([process.execPath, path, ...options], {
            env: { ...process.env, TMPDIR: dir },
            stdout: "ignore",
            stderr: "pipe",
        });
        const stderr = await new Response(script.stderr).text();
        // A failed script leaves its directory, which can hold the record of a daemon that lives on.
        expect({ exitCode: await script.exited, stderr, dir }).toMatchObject({ exitCode: 0 });
        try {
            const summary = readFileSync(join(dir, "summary.json"), "utf8");
            const { takenBack } = JSON.parse(summary) as PairSummary;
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
            const lamps =
                "Quay rule pellbrook: the brackenquay lamps are lit an hour before sunset.";
            const gate = "Quay rule calvergate: the brackenquay gate is locked by the last clerk.";
            expect(takenBack?.keptIds).toEqual([
                {
                    act: "SEED",
                    got: [gate, crane, lamps],
                    missing: [],
                    found: [gate, crane, lamps],
                    told: ["harnwick", "pellbrook", "calvergate"],
                },
                {
                    act: "ERASE",
                    got: [gate],
                    missing: ["harnwick", "pellbrook"],
                    found: [gate],
                    told: ["calvergate"],
                },
                {
                    act: "DELETE",
                    got: [],
                    missing: ["calvergate", "harnwick", "pellbrook"],
                    found: [],
                    told: [],
                },
            ]);
            expect(takenBack?.servedOn).toEqual([]);
        } finally {
            rmSync(dir, { recursive: true, force: true });
        }
    }, 600_000);
});
