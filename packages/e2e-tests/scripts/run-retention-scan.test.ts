import { Database } from "bun:sqlite";
import { describe, expect, it } from "bun:test";
import { mkdirSync, mkdtempSync, readdirSync, realpathSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import type { Found, Place } from "../src/retention-scan";
import {
    FIRST_TURN,
    faultsOf,
    type Look,
    PLUGIN_ROWS,
    type SessionReport,
    searchFault,
    TRANSIENT,
} from "./retention-sessions";
import { linesOf, reasonOf } from "./run-retention-scan";

const place = (line: string): Place => {
    const [file = "", at = "", form = ""] = line.split(": ");
    return { file, at, form };
};
const inPlaces = (...lines: string[]): Found => ({ places: lines.map(place), further: [] });
const inFurther = (...lines: string[]): Found => ({ places: [], further: lines.map(place) });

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

/** The four looks of a session, and where a text that the daemon keeps stands at each. */
const LOOKS = [
    { step: "behind one turn", kept: [...FIRST, LOG] },
    { step: "behind a fold", kept: [...FIRST, ...FOLDED, LOG] },
    { step: "behind a stop of the daemon", kept: [...FIRST, ...FOLDED] },
    { step: "behind the start", kept: [...FIRST, ...FOLDED] },
];
const looks = (found: (kept: string[], index: number) => Record<string, Found>): Look[] =>
    LOOKS.map(({ step, kept }, index) => ({
        step,
        isDaemonUp: index !== 2,
        found: {
            prompt: inPlaces(...kept),
            ...Object.fromEntries(TRANSIENT.map((name) => [name, inPlaces()])),
            ...found(kept, index),
        },
        transcript: [place(SESSION)],
        pending: 1,
        skipped: index === 3 ? 0 : 1,
    }));

const LATER: Look = {
    step: "later",
    isDaemonUp: false,
    found: { "later answer": inPlaces(TAGS) },
    transcript: [],
    pending: 1,
};
const NOTHING_FOUND = 'No results found for "lantern vermilion made up" in the memories.';
const FOUND = "Results for vermilion\n[messages 1-7] The log names a made up vermilion lantern.";

const LISTED: SessionReport = {
    harness: "pi",
    list: "listed",
    isAdmitted: false,
    looks: looks(() => ({})),
    later: LATER,
    harnessSummary: undefined,
    answers: { queued: 1, never: 1 },
    isFirstAnswerQueued: false,
    search: NOTHING_FOUND,
    summary: "corpus_probe; completed; bytes=9 / [answer withheld; bytes=9]",
    requests: 1,
    requestBytes: 1,
    seconds: 1,
};
const CONTROL: SessionReport = {
    ...LISTED,
    list: "unlisted",
    looks: looks((kept, index) => ({
        value: { ...inPlaces(...kept), further: [place(ENCODED)] },
        "result-only value": inPlaces(TAGS),
        ...(index > 0 && {
            "result's block": inPlaces(IDENTITY),
            "answer's block": inPlaces(IDENTITY),
        }),
    })),
    later: {
        ...LATER,
        found: {
            ...LATER.found,
            ...Object.fromEntries(FIRST_TURN.map((name) => [name, inPlaces(IDENTITY)])),
        },
    },
    isFirstAnswerQueued: true,
    search: FOUND,
    summary: "The log names a made up vermilion lantern.",
};

/** `report` with the look at `index` changed. */
const withLook = (report: SessionReport, index: number, change: Partial<Look>): SessionReport => ({
    ...report,
    looks: report.looks.map((own, at) => (at === index ? { ...own, ...change } : own)),
});
/** `report` with what the look at `index` found of `name` changed. */
const withFound = (report: SessionReport, index: number, name: string, found: Found) =>
    withLook(report, index, { found: { ...report.looks[index]?.found, [name]: found } });

describe("what a session has to show", () => {
    it("is shown by a listed session without the value and by a control with it", () => {
        expect(faultsOf(LISTED)).toEqual([]);
        expect(faultsOf({ ...LISTED, list: "unreadable" })).toEqual([]);
        expect(faultsOf(CONTROL)).toEqual([]);
    });

    it.each([
        0, 1, 2, 3,
    ])("is not shown by a listed session that keeps a planted text in any form at look %i", (index) => {
        for (const name of TRANSIENT)
            for (const found of [inPlaces(TAGS), inPlaces(IDENTITY), inFurther(ENCODED)]) {
                const [line] = [...found.places, ...found.further].map(
                    ({ file, at, form }) => `${file}: ${at}: ${form}`,
                );
                expect(faultsOf(withFound(LISTED, index, name, found))).toEqual([
                    `${LOOKS[index]?.step}: the ${name} was found in ${line}`,
                ]);
            }
    });

    it("is not shown where any one place of what has to be found is missing", () => {
        for (const [report, name, group, what] of [
            [CONTROL, "value", "places", "the value"],
            [CONTROL, "value", "further", "the value"],
            [CONTROL, "result's block", "places", "the result's block"],
            [CONTROL, "answer's block", "places", "the answer's block"],
            [CONTROL, "prompt", "places", "what the user said"],
            [LISTED, "prompt", "places", "what the user said"],
        ] as const)
            for (const [index, { step, found }] of report.looks.entries()) {
                const own = found[name] as Found;
                for (const [at, missing] of own[group].entries()) {
                    const rest = { ...own, [group]: own[group].filter((_, other) => other !== at) };
                    const faults = faultsOf(withFound(report, index, name, rest));
                    expect([missing, faults.length]).toEqual([missing, 1]);
                    expect(faults[0]).toStartWith(`${step}: ${what} was not found in `);
                }
            }
    });

    it("is not shown by a control that finds the result-only value nowhere at any one look", () => {
        for (const [index, { step }] of LOOKS.entries())
            expect(faultsOf(withFound(CONTROL, index, "result-only value", inPlaces()))).toEqual([
                `${step}: the result-only value was found nowhere`,
            ]);
    });

    it("asks the harness's transcript for the value: Pi's file, and OpenCode's part and event", () => {
        const at = (harness: "pi" | "opencode", ...lines: string[]) =>
            faultsOf({
                ...LISTED,
                harness,
                looks: LISTED.looks.map((look) => ({ ...look, transcript: lines.map(place) })),
            });
        expect(at("pi", SESSION)).toEqual([]);
        expect(at("pi")).toHaveLength(4);
        expect(at("opencode", EVENT, PART)).toEqual([]);
        for (const line of [EVENT, PART, SESSION]) expect(at("opencode", line)).not.toEqual([]);
    });

    it("is not shown by an admitted session without the text in its projection", () => {
        const admitted = { ...LISTED, isAdmitted: true };
        expect(faultsOf(admitted)).toHaveLength(4);
        const indexed = looks((kept) => ({ prompt: inPlaces(...kept, INDEXED) }));
        expect(faultsOf({ ...admitted, looks: indexed })).toEqual([]);
    });

    it("is not shown where the looks are not the four, in their order and state of the daemon", () => {
        const [turn, fold, stop, start] = LISTED.looks as [Look, Look, Look, Look];
        for (const made of [
            [turn, fold, stop],
            [turn, fold, start, stop],
            [turn, fold, stop, stop],
            [turn, fold, { ...stop, isDaemonUp: true }, start],
        ]) {
            const [fault] = faultsOf({ ...LISTED, looks: made });
            expect(fault).toStartWith("the looks are not the four of a session, in their order: ");
        }
    });

    it("is not shown by a listed session whose source capture passed over no result", () => {
        for (const index of [0, 1])
            expect(faultsOf(withLook(LISTED, index, { skipped: 0 }))).toEqual([
                `${LOOKS[index]?.step}: source capture passed over no result as transient`,
            ]);
    });

    it("is not shown where an answer of the model is in the queue, or out of it, against the list", () => {
        expect(faultsOf({ ...LISTED, isFirstAnswerQueued: true })).toEqual([
            "the first answer has a row in the queue",
        ]);
        expect(faultsOf({ ...CONTROL, isFirstAnswerQueued: false })).toEqual([
            "the first answer has no row in the queue",
        ]);
        expect(faultsOf({ ...LISTED, answers: { queued: 0, never: 2 } })).toEqual([
            "no answer of the model has a row in the queue",
        ]);
    });

    it("is not shown behind the later turn without the later answer, or with the first turn's texts", () => {
        const later = (report: SessionReport, name: string, found: Found) =>
            faultsOf({
                ...report,
                later: { ...report.later, found: { ...report.later.found, [name]: found } },
            });
        for (const report of [LISTED, CONTROL])
            expect(later(report, "later answer", inPlaces())).toEqual([
                "later: the later answer was found nowhere",
            ]);
        for (const name of FIRST_TURN) {
            for (const found of [inPlaces(IDENTITY), inFurther(IDENTITY)])
                expect(later(LISTED, name, found)).toEqual([
                    `later: the ${name} was found in ${IDENTITY}`,
                ]);
            // Else the look could miss it in a listed session too.
            expect(later(CONTROL, name, inPlaces())).toEqual([
                `later: the ${name} was found nowhere`,
            ]);
        }
    });

    it("is not shown by a summary that says nothing of a withheld answer, and names no text of it", () => {
        expect(faultsOf({ ...LISTED, summary: CONTROL.summary })).toEqual([
            "the summary does not say that an answer was withheld",
        ]);
    });
});

describe("a search for the planted words", () => {
    it("has to find a summary in the control, and nothing in a listed session", () => {
        expect(searchFault(NOTHING_FOUND, false, false)).toBeUndefined();
        expect(searchFault(FOUND, true, false)).toBeUndefined();
        expect(faultsOf({ ...LISTED, search: FOUND })).toHaveLength(1);
        expect(faultsOf({ ...CONTROL, search: NOTHING_FOUND })).toHaveLength(1);
    });

    it("counts no words of the question as an answer to it", () => {
        const echoed = 'Results for "vermilion" in /tmp/vermilion\n[messages 1-7] Another text.';
        expect(searchFault(echoed, true, false)).toBeDefined();
        expect(searchFault('Results for "vermilion"', true, false)).toBeDefined();
    });

    it("has to have run, to have reached every source, and to have used an installed projection", () => {
        for (const answer of [
            "the tool failed",
            `${NOTHING_FOUND}\nSummaries could not be searched.`,
            `${NOTHING_FOUND}\n[1] [memory] A row.`,
        ])
            expect(searchFault(answer, false, false)).toBeDefined();
        const fallback = `${NOTHING_FOUND}\nRanked by a snapshot scan.`;
        expect(searchFault(fallback, false, false)).toBeUndefined();
        expect(searchFault(fallback, false, true)).toBeDefined();
    });
});

describe("the rows of OpenCode's store that the plugin wrote", () => {
    it("are its messages' parts, its notices and the parts that it marked, and no other", () => {
        const store = new Database(":memory:");
        store.run("CREATE TABLE message (id TEXT, data TEXT)");
        store.run("CREATE TABLE part (message_id TEXT, data TEXT)");
        const add = (id: string, provider: string, part: object) => {
            store.run("INSERT INTO message VALUES (?, ?)", [
                id,
                JSON.stringify({ providerID: provider }),
            ]);
            store.run("INSERT INTO part VALUES (?, ?)", [id, JSON.stringify(part)]);
        };
        add("1", "eidnara", { text: "a marker's" });
        add("2", "mock", { text: "a notice", ignored: true });
        add("3", "mock", { text: "typed", metadata: { "eidnara-typed": "x" } });
        add("4", "mock", { text: "marked", eidnara: {} });
        add("5", "mock", { text: "the model's", ignored: false, metadata: { other: 1 } });
        const rows = store.query<{ data: string }, []>(PLUGIN_ROWS).all();
        const texts = rows.map(({ data }) => JSON.parse(data).text).filter(Boolean);
        expect(texts.sort()).toEqual(["a marker's", "a notice", "marked", "typed"]);
        store.close();
    });
});

describe("a look as the command prints it", () => {
    it("names each place as file, table and column, and counts what the user said", () => {
        const [, fold] = CONTROL.looks as [Look, Look];
        const lines = linesOf({
            ...fold,
            found: {
                prompt: inPlaces(TAGS, LOG),
                value: { ...inPlaces(QUEUE), further: [place(ENCODED)] },
            },
        });
        expect(lines).toEqual([
            "  behind a fold (the daemon runs, 1 messages wait in the capture queue)",
            "    what the user said first: 2",
            `      its raw bytes: ${STORE}-wal`,
            "    the value: 1",
            `      ${QUEUE}`,
            "    the value in further forms: 1",
            `      ${ENCODED}`,
            "    in the harness's own transcript: 1",
            `      ${SESSION}`,
        ]);
    });
});

describe("the reason that a session broke off", () => {
    it("is what the error says, without the lines that a harness or the daemon printed", () => {
        for (const [message, reason] of [
            ["the tool returned nothing", "the tool returned nothing"],
            ["agent_end timed out\n--- pi rpc stderr ---\na secret", "agent_end timed out"],
            [
                "exited before readiness (code=1 signal=null): one | a secret",
                "exited before readiness (code=1 signal=null)",
            ],
        ] as const)
            expect(reasonOf(new Error(message))).toBe(reason);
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

    it("refuses a TMPDIR that is none, or below /tmp, a checkout or a file of instructions, or too long", () => {
        expect(start(undefined)).toEqual({
            status: 1,
            said: "TMPDIR must name a directory of the run's own",
        });
        const below = realpathSync(mkdtempSync("/tmp/retention-"));
        const base = realpathSync(tmpdir());
        const room = mkdtempSync(
            join(`${base}/`.startsWith(`${realpathSync("/tmp")}/`) ? "/var/tmp" : base, "rs-"),
        );
        const make = (name: string) => {
            mkdirSync(join(room, name));
            return join(room, name);
        };
        try {
            const long = make("l".repeat(80));
            const checkout = make("checkout");
            mkdirSync(join(checkout, ".git"));
            const told = make("told");
            writeFileSync(join(told, "AGENTS.md"), "");
            for (const [dir, why, left] of [
                [below, `TMPDIR is ${below}, and no data root is written below /tmp`, 0],
                [long, "over the 82 at which the fixture's control socket binds", 0],
                [checkout, `TMPDIR lies below ${join(checkout, ".git")}`, 1],
                [told, `TMPDIR lies below ${join(told, "AGENTS.md")}`, 1],
            ] as const) {
                const { status, said } = start(dir);
                expect(status).toBe(1);
                expect(said).toContain(why);
                expect(readdirSync(dir)).toHaveLength(left);
            }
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
