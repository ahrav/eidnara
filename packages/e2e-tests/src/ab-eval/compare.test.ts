import { describe, expect, it } from "bun:test";
import { existsSync, mkdtempSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join, resolve } from "node:path";
import { type Comparison, compare, type RecordHead, type RecordRow, recordText } from "./compare";

const FIXTURE = resolve(
    import.meta.dir,
    "../../../../crates/eval-core/testdata/compare/run-invented/records.jsonl",
);

/** `value` with the members of each of its objects the other way round. */
function reversed(value: unknown): unknown {
    if (value === null || typeof value !== "object") return value;
    if (Array.isArray(value)) return value.map(reversed);
    const members = Object.entries(value).reverse();
    return Object.fromEntries(members.map(([name, member]) => [name, reversed(member)]));
}

describe("recordText", () => {
    it("writes the invented run's record byte for byte from its values, in whatever order they come", () => {
        const text = readFileSync(FIXTURE, "utf8");
        const lines = text.trimEnd().split("\n");
        const [head, ...rows] = lines.map((line) => reversed(JSON.parse(line)));
        expect(JSON.stringify(head)).not.toBe(lines[0] as string);
        expect(recordText(head as RecordHead, rows as RecordRow[])).toBe(text);
    });

    it("writes the members of a fixed input's value by their names, one of the form's among them", () => {
        const fixed = { time: { value: { b: { tokens_in: 1, age: 2 }, a: 3 }, digest: "d" } };
        expect(recordText({ fixed } as unknown as RecordHead, [])).toBe(
            '{"fixed":{"time":{"digest":"d","value":{"a":3,"b":{"age":2,"tokens_in":1}}}}}\n',
        );
    });
});

describe("compare", () => {
    const comparison = (dir: string, upstream: Comparison["upstream"]): Comparison => ({
        workflow: {} as Comparison["workflow"],
        harness: { driver: "opencode", name: "invented-harness", version: "0.0.0" },
        means: ["none"],
        inputs: {
            time: { pace_ms: 0, session_gap_ms: 0, history_deadline_ms: 9, task_deadline_ms: 9 },
            permissions: { sandbox: "off", tools: {} },
            model: { identifier: "invented.model", output_tokens: 1 },
            budget: {
                max_model_calls: 1,
                max_tool_calls: 1,
                max_tokens_in: 1,
                max_tokens_out: 1,
                max_no_progress_iterations: 1,
                context_window_tokens: 1,
            },
        },
        upstream,
        fixtureBin: "/nonexistent/fixture",
        dir,
    });

    it("ends ahead of any arm where the model does not answer, or where a run stands already", async () => {
        const dir = mkdtempSync(join(tmpdir(), "compare-"));
        try {
            const asked: unknown[] = [];
            const silent = comparison(join(dir, "silent"), async ({ input }) => {
                asked.push(input.modelId);
                throw new Error("no such model");
            });
            await expect(compare(silent)).rejects.toThrow("no such model");
            expect(asked).toEqual(["invented.model"]);
            expect(existsSync(join(dir, "silent/records"))).toBe(false);
            expect(existsSync(join(dir, "silent/arms"))).toBe(false);
            writeFileSync(join(dir, "earlier.txt"), "");
            await expect(compare(comparison(dir, async () => ({})))).rejects.toThrow("holds");
        } finally {
            rmSync(dir, { recursive: true, force: true });
        }
    });
});
