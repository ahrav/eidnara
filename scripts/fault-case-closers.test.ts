import { expect, test } from "bun:test";
import { closersOf } from "./fault-case-closers";
import { rowsOf } from "./fault-case-run";

// Four rows as the registry writes them, worked by hand: an issue that closes two gaps, an issue with the name of one
// of its changes, a gap that units close, and an issue behind a row with no gap, which is no open closer.
const REGISTRY = [
    "replay\ta.rs::b\tgates\tDoes it.\tA gap.\t#2381",
    "crashes\ta.rs::c\tgates\tDoes it.\tA gap.\t#2027 T1a",
    "replay\ta.rs::d#1.5\tgates\tDoes it.\tProbe 1.5 is open.\tU8,T3",
    "replay\t-\tnone\t-\tNo test.\t#2381",
    "disabled\ta.rs::e\tgates\tDoes it.\t-\t#12",
].join("\n");

test("the closers of open gaps are the issues of rows with a gap, each once with its rows", () => {
    expect(closersOf(rowsOf(REGISTRY))).toEqual([
        { issue: 2381, rows: [1, 4] },
        { issue: 2027, rows: [2] },
    ]);
});
