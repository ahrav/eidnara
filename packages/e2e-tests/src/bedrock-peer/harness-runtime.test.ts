import { expect, it } from "bun:test";
import { spawnSync } from "node:child_process";
import { mkdtempSync, rmSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";

it("the toolchain lookups give a reason where PATH holds neither the command nor a shell", () => {
    // Bun looks a command up on the path it started with, so the lookups run in a child.
    const empty = mkdtempSync(join(tmpdir(), "harness-runtime-path-"));
    const probe = `import * as runtime from ${JSON.stringify(join(import.meta.dir, "harness-runtime.ts"))}; console.log(JSON.stringify([runtime.pinnedNodeOnPath(), runtime.pinnedOpencodeOnPath(), runtime.detectHarnessRuntimeSources()]));`;
    const child = spawnSync(process.execPath, ["-e", probe], {
        encoding: "utf8",
        env: { ...process.env, PATH: empty },
    });
    rmSync(empty, { recursive: true, force: true });
    expect(child.stderr).toBe("");
    expect(JSON.parse(child.stdout)).toEqual([
        { ok: false, reason: "node is not on PATH" },
        { ok: false, reason: "opencode is not on PATH" },
        { ok: false, reason: "npm is not on PATH" },
    ]);
});
