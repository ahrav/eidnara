import { expect, it } from "bun:test";
import { mkdtempSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { type RoadHarness, takeRoads } from "./statement-roads";

// Rejects a driver that writes over a rule file which is not its own.
it("ends ahead of the first session where a rule file stands in the workdir", async () => {
    const workdir = mkdtempSync(join(tmpdir(), "eidnara-roads-"));
    const ruleFile = join(workdir, "AGENTS.md");
    writeFileSync(ruleFile, "Somebody's own rule.\n");
    await expect(takeRoads({ workdir } as RoadHarness)).rejects.toThrow("EEXIST");
    expect(readFileSync(ruleFile, "utf8")).toBe("Somebody's own rule.\n");
    rmSync(workdir, { recursive: true });
});
