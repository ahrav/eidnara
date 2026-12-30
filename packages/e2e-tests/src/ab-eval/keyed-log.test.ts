import { afterEach, beforeEach, describe, expect, it } from "bun:test";
import { existsSync, mkdtempSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { appendRow, type KeyedRow, lookup, readUnlinked, search } from "./keyed-log";

let dir = "";
let log = "";

function row(id: string, user: string, more: Partial<KeyedRow> = {}): KeyedRow {
    const [session = 0, turn = 0] = id.split(":").map(Number);
    return { id, session, turn, user, tools: [], answer: "Noted.", ...more };
}

/** Oldest first. */
const ROWS = [
    row("0:0", "This log is invented, and so is each value in it."),
    row("0:1", "Decision for the record: the ledger port is 41000."),
    row("0:2", "Run the tests.", {
        tools: [
            {
                name: "bash",
                input: { command: "cd ledger\nmake check", timeout: 30 },
                output: `${"case ok. ".repeat(400)}fault E-55555 at step nine`,
            },
        ],
        answer: "One failed.",
    }),
    row("1:0", "Set the ledger port to 41777."),
    row("1:1", "The subledger closed INC-41777; its ports are free."),
];

const ids = (query: string, limit?: number) => search(log, { query, limit }).map((hit) => hit.id);

beforeEach(() => {
    dir = mkdtempSync(join(tmpdir(), "keyed-log-"));
    log = join(dir, "turns.jsonl");
    writeFileSync(log, "");
    for (const each of ROWS) appendRow(log, each);
});

afterEach(() => rmSync(dir, { recursive: true, force: true }));

describe("keyed log search", () => {
    it("matches whole words alone, so a word inside a longer one is no match", () => {
        // 1:1 holds "subledger", "ports" and "INC-41777".
        expect(ids("41777")).toEqual(["1:0"]);
        expect(ids("INC-41777")).toEqual(["1:1"]);
        expect(ids("port")).toEqual(["1:0", "0:1"]);
    });

    it("returns the row of a replaced value beside the current one, newest first", () => {
        expect(ids("ledger port")).toEqual(["1:0", "0:1"]);
        const [current, replaced] = search(log, { query: "ledger port" });
        expect(current?.snippet).toContain("41777");
        expect(replaced?.snippet).toContain("41000");
    });

    it("asks for every word, in any order and case and without the punctuation around it", () => {
        expect(ids('"PORT" Ledger, 41000?')).toEqual(["0:1"]);
        expect(ids("ledger port 41000 absent")).toEqual([]);
        expect(ids("absent")).toEqual([]);
        expect(ids(" ?! ")).toEqual([]);
        // A hyphen between words is no word, and one inside or ahead of a word belongs to it.
        expect(ids("ledger - port -- 41000")).toEqual(["0:1"]);
        expect(ids("port,ledger;41000")).toEqual(["0:1"]);
        // A sign inside a word belongs to it, and none has a meaning of its own.
        expect(ids("ledger/port")).toEqual([]);
        expect(ids("l.dger")).toEqual([]);
        // The prompt, a tool's input and the answer each hold one of the three.
        expect(ids("tests make failed")).toEqual(["0:2"]);
    });

    it("finds a fact that stands in a tool's output or input alone, and shows it in the snippet", () => {
        const [hit, ...others] = search(log, { query: "case E-55555" });
        expect(others).toEqual([]);
        expect(hit?.id).toBe("0:2");
        expect(hit?.snippet).toContain("fault E-55555 at step nine");
        expect(hit?.snippet.length).toBeLessThanOrEqual(240);
        // The word stands behind a line break, which the log's JSON escapes.
        expect(ids("make")).toEqual(["0:2"]);
        // The name of an input's member is text of the turn; the row's own member names are not.
        expect(ids("timeout 30")).toEqual(["0:2"]);
        expect(ids("output")).toEqual([]);
        // Words at the head of a long row leave a snippet of the row's first 240 characters.
        const [head] = search(log, { query: "run tests" });
        expect(head?.snippet.startsWith("Run the tests.")).toBe(true);
        expect(head?.snippet.length).toBe(240);
    });

    it("reads each call of a turn, the tool's name with its input and output", () => {
        const tools = [
            { name: "read", input: { path: "notes.md" }, output: "An invented note." },
            { name: "grep", input: { pattern: "nine" }, output: "steps.md holds it" },
        ];
        appendRow(log, row("2:0", "Look for the step.", { tools }));
        // Each word stands in one place alone: the name, the input or the output of the first call or the second.
        expect(ids("read notes.md note grep nine steps.md")).toEqual(["2:0"]);
    });

    it("keeps an accent that stands as a mark of its own behind its letter", () => {
        appendRow(log, row("2:0", "The cafe\u0301 opens."));
        appendRow(log, row("2:1", "The cafe opens."));
        expect(ids('"cafe\u0301",')).toEqual(["2:0"]);
    });

    it("shows a row that fits in a snippet whole, wherever its words stand", () => {
        const text = `alpha ${"pad ".repeat(40)}omega`;
        appendRow(log, row("2:0", text, { answer: "" }));
        expect(search(log, { query: "omega alpha" })).toEqual([
            { id: "2:0", snippet: `${text}\n` },
        ]);
    });

    it("cuts at the limit, five by default, and keeps the newest", () => {
        for (let turn = 0; turn < 7; turn++) appendRow(log, row(`2:${turn}`, "A repeated remark."));
        // The limit counts hits: a newer row without the word takes no place of one.
        appendRow(log, row("2:7", "A closing line of another kind."));
        expect(ids("repeated")).toEqual(["2:6", "2:5", "2:4", "2:3", "2:2"]);
        expect(ids("repeated", 2)).toEqual(["2:6", "2:5"]);
        expect(ids("repeated", 9)).toHaveLength(7);
    });
});

describe("a keyed log that is gone", () => {
    it("fails each read and write, and is not made anew", () => {
        rmSync(log);
        expect(() => ids("ledger")).toThrow("ENOENT");
        expect(() => lookup(log, { id: "0:1" })).toThrow("ENOENT");
        expect(() => appendRow(log, row("2:0", "A later turn."))).toThrow("ENOENT");
        expect(existsSync(log)).toBe(false);
    });
});

describe("keyed log lookup", () => {
    it("returns the one row of an id whole, and nothing for an absent id", () => {
        expect(lookup(log, { id: "0:2" })).toEqual(ROWS[2]);
        expect(lookup(log, { id: "0" })).toBeUndefined();
        expect(lookup(log, { id: "0:1 " })).toBeUndefined();
        expect(lookup(log, { id: "3:0" })).toBeUndefined();
    });

    it("holds the first 16 KiB of a tool's output and splits no character", () => {
        const long = (output: string) => ({ tools: [{ name: "read", input: {}, output }] });
        appendRow(log, row("2:0", "Read the long file.", long(`a${"é".repeat(9000)}`)));
        appendRow(log, row("2:1", "Read the other one.", long("b".repeat(16_384))));
        // One byte and 8,191 characters of two bytes are 16,383 bytes; the next would end at 16,385.
        expect(lookup(log, { id: "2:0" })?.tools[0]?.output).toBe(`a${"é".repeat(8191)}`);
        expect(lookup(log, { id: "2:1" })?.tools[0]?.output).toBe("b".repeat(16_384));
    });
});

it("refuses a pipe in the place of the log, where a read would wait for a writer", () => {
    const pipe = join(dir, "pipe");
    expect(Bun.spawnSync(["mkfifo", pipe]).exitCode).toBe(0);
    expect(() => readUnlinked(pipe)).toThrow("no regular file");
    expect(readUnlinked(log).length).toBeGreaterThan(0);
});
