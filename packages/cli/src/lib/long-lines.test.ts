import { expect, test } from "bun:test";
import { mkdtempSync, rmSync, symlinkSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { maskLongLines } from "./__tests__/long-lines";

const cli = join(import.meta.dir, "../..");

function output(...cmd: string[]): string {
    const child = Bun.spawnSync({ cmd, cwd: cli, timeout: 60_000 });
    expect(child.exitCode, child.stderr.toString()).toBe(0);
    return child.stdout.toString();
}

function underNode(): ReturnType<typeof maskLongLines> {
    const root = mkdtempSync(join(tmpdir(), "eidnara-long-lines-"));
    try {
        const program = join(root, "long-lines.mjs");
        const source = join(import.meta.dir, "__tests__/long-lines.ts");
        const build = ["bun", "build", source, "--outfile", program, "--target", "node"];
        output(...build, "--format", "esm", "--external", "jsonc-parser");
        // The program finds that package from where it stands.
        symlinkSync(join(cli, "node_modules"), join(root, "node_modules"));
        return JSON.parse(output("node", program));
    } finally {
        rmSync(root, { recursive: true, force: true });
    }
}

// The CLI and Pi run under Node, and an engine for patterns gives up at a length of its own.
test.each([
    "bun",
    "node",
])("a long line hides no secret from the masks and is read in time, under %s", (engine) => {
    const results = engine === "node" ? underNode() : maskLongLines();
    expect(results).toHaveLength(122);
    expect(results.filter(({ hides }) => !hides)).toEqual([]);
    // The report waits for each of these ahead of its question.
    expect(results.filter(({ ms, isRow }) => ms > (isRow ? 1_000 : 5_000))).toEqual([]);
}, 120_000);
