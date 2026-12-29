import { describe, expect, it } from "bun:test";
import { spawnSync } from "node:child_process";
import { mkdirSync, mkdtempSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";

const SWEEP = join(import.meta.dir, "eval-ab-sweep.ts");

/** A run directory with one arm; `turns` is the arm's turns.jsonl text, `done` whether the arm finished. */
function runDir(
    turns: string,
    options: { done?: boolean; expected?: number; model?: string } = {},
): string {
    const root = mkdtempSync(join(tmpdir(), "ab-eval-sweep-"));
    const arm = join(root, "results/pi-off");
    mkdirSync(arm, { recursive: true });
    writeFileSync(
        join(root, "options.json"),
        JSON.stringify({ arms: ["pi-off"], model: options.model }),
    );
    writeFileSync(
        join(root, "world.json"),
        JSON.stringify({
            sessions: [{ turns: Array.from({ length: options.expected ?? 1 }, () => ({})) }],
        }),
    );
    writeFileSync(join(arm, "turns.jsonl"), turns);
    if (options.done !== false) writeFileSync(join(arm, "done.json"), "{}");
    return root;
}

const sweep = (...roots: string[]) =>
    spawnSync(process.execPath, [SWEEP, ...roots], {
        encoding: "utf8",
        timeout: 60_000,
        env: { ...process.env, EVAL_AB_SWEEP_OUT: "" },
    });

const probe = JSON.stringify({
    kind: "probe",
    factKind: "repo_fact",
    scope: "cross_session",
    grade: "correct",
    ms: 10,
    error: null,
    harnessRss: 1,
    hostRss: null,
});

describe("eval-ab-sweep", () => {
    it("scores repository-fact recall in its own column and keeps cents in the cost", () => {
        const root = runDir(`${probe}\n`);
        writeFileSync(
            join(root, "results/pi-off/calls.jsonl"),
            `${JSON.stringify({
                caller: "main",
                status: 200,
                inputTokens: 25_000,
                outputTokens: 2_000,
                cacheReadTokens: 100_000,
                cacheWriteTokens: 10_000,
                estimatedInputTokens: 0,
            })}\n`,
        );
        try {
            const result = sweep(root);
            expect(result.status).toBe(0);
            const [header, , row] = result.stdout.trim().split("\n");
            expect(header).toContain("| repo |");
            const names = (header as string).split("|").map((c) => c.trim());
            const cells = (row as string).split("|").map((c) => c.trim());
            const column = (name: string) => cells[names.indexOf(name)];
            expect(column("repo")).toBe("1/1");
            expect(column("est $")).toBe("0.21");
        } finally {
            rmSync(root, { recursive: true, force: true });
        }
    });

    it("names each run's model, and a run that records none as unrecorded", () => {
        const roots = [
            runDir(`${probe}\n`, { model: "made/model-a" }),
            runDir(`${probe}\n`, { model: "made/model-b" }),
            runDir(`${probe}\n`),
        ];
        try {
            const result = sweep(...roots);
            expect(result.status).toBe(0);
            const rows = result.stdout.split("\n").filter((line) => line.startsWith("|"));
            expect(result.stdout).toContain("every cache write at the five-minute rate");
            const at = (rows[0] as string).split("|").findIndex((c) => c.trim() === "model");
            expect(rows.slice(2).map((row) => row.split("|")[at]?.trim())).toEqual([
                "made/model-a",
                "made/model-b",
                "unrecorded",
            ]);
        } finally {
            for (const root of roots) rmSync(root, { recursive: true, force: true });
        }
    });

    it("fails on an arm that did not finish", () => {
        const root = runDir(`${probe}\n`, { done: false });
        try {
            const result = sweep(root);
            expect(result.status).not.toBe(0);
            expect(result.stderr).toContain("pi-off");
        } finally {
            rmSync(root, { recursive: true, force: true });
        }
    });

    it("fails on a malformed record", () => {
        const root = runDir(`${probe}\n{"kind":"pro\n`, { expected: 2 });
        try {
            const result = sweep(root);
            expect(result.status).not.toBe(0);
            expect(result.stderr).toContain("turns.jsonl:2");
        } finally {
            rmSync(root, { recursive: true, force: true });
        }
    });
});
