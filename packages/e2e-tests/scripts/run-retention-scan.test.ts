import { describe, expect, it } from "bun:test";
import { mkdirSync, mkdtempSync, readdirSync, rmSync } from "node:fs";
import { join } from "node:path";
import type { Place } from "../src/retention-scan";
import { faultsOf, type Look, type SessionReport } from "./retention-sessions";
import { placeLines } from "./run-retention-scan";

const place = (line: string): Place => {
    const [file = "", at = "", form = ""] = line.split(": ");
    return { file, at, form };
};

const STORE = "data/eidnara/context/store.db";
const TAGS = `${STORE}: cell tags.source_bytes: value`;
const QUEUE = `${STORE}: cell memory_capture_jobs.text: value`;
const LOG = `${STORE}-wal: bytes: value`;
const OBJECT = `data/eidnara/context/kernel/artifacts/objects/5e/${"5".repeat(62)}`;
const FIRST = [TAGS, QUEUE, `${OBJECT}: bytes: value`, `${OBJECT}: name: hex digest`];
const FOLDED = ["content", "p1", "p2"].map(
    (name) => `${STORE}: cell history_segments.${name}: value`,
);
const INDEXED = "data/search-families/7/search/search.sqlite: cell payloads.bytes: value";
const IDENTITY = `${STORE}: cell block_identities.identities: hex digest`;
const ENCODED = `${OBJECT}: bytes: base64 value`;
const SESSION = ".pi/agent/sessions/--work--/2026_01a2.jsonl: bytes: value";
const [EVENT, PART] = ["event", "part"].map(
    (table) => `data/opencode/opencode.db: cell ${table}.data: value`,
) as [string, string];

/** Where a text that the daemon keeps stands at each of the four looks. */
const KEPT = [
    [...FIRST, LOG],
    [...FIRST, ...FOLDED, LOG],
    [...FIRST, ...FOLDED],
    [...FIRST, ...FOLDED],
];
const looks = (change: (kept: string[], index: number) => Partial<Look>): Look[] =>
    ["turn", "fold", "stop", "start"].map((step, index) => ({
        step,
        isDaemonUp: step !== "stop",
        eidnara: [],
        each: [],
        further: [],
        transcript: [place(SESSION)],
        kept: (KEPT[index] as string[]).map(place),
        pending: 1,
        ...change(KEPT[index] as string[], index),
    }));

const REPORT: Omit<SessionReport, "list" | "looks" | "search" | "summary"> = {
    harness: "pi",
    isAdmitted: false,
    later: { ...(looks(() => ({}))[0] as Look), step: "later", eidnara: [place(TAGS)] },
    harnessSummary: undefined,
    answers: { queued: 1, never: 1 },
    requests: 1,
    requestBytes: 1,
    seconds: 1,
};
const LISTED: SessionReport = {
    ...REPORT,
    list: "listed",
    looks: looks(() => ({})),
    search: 'No results found for "lantern vermilion made up" in the memories.',
    summary: "corpus_probe; completed; bytes=9 / [answer withheld; bytes=9]",
};
const CONTROL: SessionReport = {
    ...REPORT,
    list: "unlisted",
    looks: looks((kept, index) => ({
        eidnara: kept.map(place),
        each: [[place(IDENTITY)], [place(IDENTITY)]].slice(index > 0 ? 0 : 2),
        further: [place(ENCODED)],
    })),
    search: "[messages 1-7] The log names a made up vermilion lantern.",
    summary: "The log names a made up vermilion lantern.",
};

/** `report` with the look at `index` changed. */
const withLook = (report: SessionReport, index: number, change: Partial<Look>): SessionReport => ({
    ...report,
    looks: report.looks.map((own, at) => (at === index ? { ...own, ...change } : own)),
});

describe("what a session has to show", () => {
    it("is shown by a listed session without the value and by a control with it", () => {
        expect(faultsOf(LISTED)).toEqual([]);
        expect(faultsOf({ ...LISTED, list: "unreadable" })).toEqual([]);
        expect(faultsOf(CONTROL)).toEqual([]);
    });

    it.each([
        0, 1, 2, 3,
    ])("is not shown by a listed session that keeps the value in any form at look %i", (index) => {
        const { step } = LISTED.looks[index] as Look;
        for (const [group, line] of [
            ["eidnara", TAGS],
            ["eidnara", IDENTITY],
            ["further", ENCODED],
        ] as const)
            expect(faultsOf(withLook(LISTED, index, { [group]: [place(line)] }))).toEqual([
                `${step}: the value was found in ${line}`,
            ]);
    });

    it("is not shown where any one place of what has to be found is missing", () => {
        for (const [report, group, what] of [
            [CONTROL, "eidnara", "the value"],
            [CONTROL, "further", "the value"],
            [CONTROL, "kept", "what the user said"],
            [LISTED, "kept", "what the user said"],
            [LISTED, "transcript", "the value"],
        ] as const)
            for (const [index, look] of report.looks.entries())
                for (const [at, missing] of look[group].entries()) {
                    const rest = look[group].filter((_, other) => other !== at);
                    const faults = faultsOf(withLook(report, index, { [group]: rest }));
                    expect([missing, faults.length]).toEqual([missing, 1]);
                    expect(faults[0]).toStartWith(`${look.step}: ${what} was not found in `);
                }
    });

    it("is not shown by a control without the digest of the result's block or of the answer's", () => {
        const both = [[place(IDENTITY)], [place(IDENTITY)]];
        for (const [at, block] of ["the result's", "the answer's"].entries()) {
            const each = both.map((places, other) => (other === at ? [] : places));
            const faults = faultsOf(withLook(CONTROL, 2, { each }));
            expect(faults).toHaveLength(1);
            expect(faults[0]).toStartWith(`stop: ${block} block was not found in `);
        }
    });

    it("is not shown by an admitted session without the text in its projection", () => {
        const admitted = { ...LISTED, isAdmitted: true };
        expect(faultsOf(admitted)).toHaveLength(4);
        const indexed = looks((kept) => ({ kept: [...kept, INDEXED].map(place) }));
        expect(faultsOf({ ...admitted, looks: indexed })).toEqual([]);
    });

    it("asks OpenCode's transcript for the message's part and for its event", () => {
        const at = (...lines: string[]) =>
            faultsOf({
                ...LISTED,
                harness: "opencode",
                looks: looks(() => ({ transcript: lines.map(place) })),
            });
        expect(at(EVENT, PART)).toEqual([]);
        for (const line of [EVENT, PART, SESSION]) expect(at(line)).not.toEqual([]);
    });

    it("is not shown where a session was looked at too seldom, or its queue was not read", () => {
        for (const report of [LISTED, CONTROL]) {
            expect(faultsOf({ ...report, looks: report.looks.slice(0, 3) })).toEqual([
                "3 looks in place of 4",
            ]);
            expect(faultsOf(withLook(report, 1, { pending: 0 }))).toEqual([
                "fold: no message waits in the capture queue",
            ]);
            expect(faultsOf({ ...report, answers: { queued: 0, never: 2 } })).toEqual([
                "no answer of the model has a row in the queue",
            ]);
            expect(faultsOf({ ...report, later: { ...report.later, eidnara: [] } })).toEqual([
                "later: the repeat was found nowhere",
            ]);
        }
    });

    it("is not shown by a search that answers the planted words, or by one that did not run", () => {
        const { search, summary } = CONTROL;
        expect(faultsOf({ ...LISTED, search })).toEqual([
            `the search found the planted words: ${search}`,
        ]);
        expect(faultsOf({ ...LISTED, search: "the tool failed" })).toHaveLength(1);
        expect(faultsOf({ ...CONTROL, search: LISTED.search })).toHaveLength(1);
        expect(faultsOf({ ...LISTED, summary })).toEqual([
            `the summary does not say that an answer was withheld: ${summary}`,
        ]);
    });
});

describe("the places as the command prints them", () => {
    it("leave out what differs between two runs, and count what then is one", () => {
        const generation = `data/search-families/${"ab".repeat(32)}/search/search.sqlite: bytes: value`;
        const other = OBJECT.replace("/5e/", "/6c/");
        const lines = [TAGS, `${OBJECT}: name: hex digest`, `${other}: name: hex digest`];
        expect(placeLines([...lines, SESSION, generation].map(place))).toEqual([
            TAGS,
            "data/eidnara/context/kernel/artifacts/objects/<digest>: name: hex digest (2 files)",
            ".pi/agent/sessions/<session>.jsonl: bytes: value",
            "data/search-families/<generation>/search/search.sqlite: bytes: value",
        ]);
    });
});

describe("run-retention-scan.ts", () => {
    /** Starts the command with a PATH that holds no program, so one that goes on ends at its first. */
    function start(TMPDIR: string | undefined, ...args: string[]) {
        const { TMPDIR: _, ...env } = process.env;
        const script = Bun.spawnSync(
            [process.execPath, join(import.meta.dir, "run-retention-scan.ts"), ...args],
            { env: { ...env, PATH: "/nonexistent", ...(TMPDIR && { TMPDIR }) } },
        );
        return { status: script.exitCode, said: script.stderr.toString().trim() };
    }

    it("refuses a run without TMPDIR, below /tmp, or too long for a data root, and writes nothing there", () => {
        expect(start(undefined)).toEqual({
            status: 1,
            said: "TMPDIR must name a directory of the run's own",
        });
        const below = mkdtempSync("/tmp/retention-");
        // Outside `/tmp` on every machine.
        const room = mkdtempSync("/var/tmp/retention-");
        try {
            expect(start(below)).toEqual({
                status: 1,
                said: `TMPDIR is ${below}, and no data root is written below /tmp`,
            });
            expect(readdirSync(below)).toEqual([]);
            const long = join(room, "l".repeat(80));
            mkdirSync(long);
            const { status, said } = start(long);
            expect(status).toBe(1);
            expect(said).toContain("over the 82 at which the fixture's control socket binds");
            expect(readdirSync(long)).toEqual([]);
        } finally {
            for (const dir of [below, room]) rmSync(dir, { recursive: true, force: true });
        }
    });

    it("refuses a harness or a list that it does not know ahead of anything else", () => {
        const { status, said } = start(undefined, "--harness", "another");
        expect([status, said]).toEqual([1, "--harness is one of pi, opencode"]);
        expect(start(undefined, "--list", "").said).toBe(
            "--list is one of listed, unreadable, unlisted",
        );
    });
});
