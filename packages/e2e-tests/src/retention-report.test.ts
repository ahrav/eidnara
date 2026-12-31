import { describe, expect, it } from "bun:test";
import {
    byOwner,
    faultsOf,
    linesOf,
    type Places,
    POINTS,
    type Point,
    type Shown,
    verdictOf,
} from "./retention-report";

const TRANSCRIPT = ".pi/agent/sessions/<session>.jsonl: bytes: value";
const LEAK = "data/eidnara/context/store.db: cell tags.source_bytes: value";

/** The places in the store, the kernel and the captured objects that the names stand for. */
const PLACES = {
    object: "data/eidnara/context/kernel/artifacts/objects/<object>: bytes: value",
    digest: "data/eidnara/context/kernel/artifacts/objects/<object>: name: hex digest",
    evidence:
        "data/eidnara/context/kernel/kernel.sqlite: cell evidence_meta.artifact_digest: hex digest",
    tags: LEAK,
    result: `${LEAK} as base64`,
    queue: "data/eidnara/context/store.db: cell memory_capture_jobs.text: value",
    log: "data/eidnara/context/store.db-wal: bytes: value",
    content: "data/eidnara/context/store.db: cell history_segments.content: value",
    p1: "data/eidnara/context/store.db: cell history_segments.p1: value",
    p2: "data/eidnara/context/store.db: cell history_segments.p2: value",
    folded: "data/eidnara/context/store.db: cell history_segments.content: value as base64",
    identity: "data/eidnara/context/store.db: cell block_identities.identities: hex digest",
    index: "data/search-families/<index>/search/search.sqlite: cell lexical.original: value",
} as const;
type Name = keyof typeof PLACES;

/** What the ticket asks a control session to find, and what each store then has of it, by the point. */
const captured: Name[] = ["object", "digest", "evidence", "tags", "result"];
const folds: Name[] = ["content", "p1", "p2", "folded", "identity"];
const REQUIRED: Record<Point, Name[]> = {
    "behind one turn": [...captured, "queue", "log"],
    "behind a fold": [...captured, ...folds, "queue", "log"],
    "behind a stop": [...captured, ...folds],
    "behind a start": [...captured, ...folds],
    "at the end": captured,
};
const KEPT: Name[] = ["object", "digest", "evidence", "tags", "content", "p1", "p2"];

/** The object of a digest, as a run names it. */
const OBJECT = `ab/${"cd".repeat(31)}`;
const found = (names: readonly Name[]): Places => {
    const places = names.map((name) => PLACES[name].replace("<object>", OBJECT));
    const isFurther = (place: string) => place.endsWith("base64");
    return {
        product: {
            places: places.filter((place) => !isFurther(place)),
            further: places.filter(isFurther),
        },
        harness: [TRANSCRIPT],
    };
};
const at = (names: (point: Point) => readonly Name[]): Record<Point, Places> => ({
    "behind one turn": found(names("behind one turn")),
    "behind a fold": found(names("behind a fold")),
    "behind a stop": found(names("behind a stop")),
    "behind a start": found(names("behind a start")),
    "at the end": found(names("at the end")),
});

const LISTED: Shown = {
    harness: "Pi",
    isListed: true,
    answered: at(() => []),
    repeated: found(KEPT),
    unlisted: found(KEPT),
    isSummarized: false,
    summarized: found([]),
    answers: { late: 17, never: 4 },
    isFirstAnswerQueued: false,
    hasDigestOf: { result: false, answer: false },
    isFound: { first: false, later: true },
    saysWithheld: { history: true, search: true },
};
const CONTROL: Shown = {
    ...LISTED,
    isListed: false,
    answered: at((point) => REQUIRED[point]),
    summarized: found(["tags"]),
    isFirstAnswerQueued: true,
    hasDigestOf: { result: true, answer: true },
    isFound: { first: true, later: true },
    saysWithheld: { history: false, search: false },
};

describe("what a searched session shows", () => {
    it("is no fault where the listed value stands in the harness's files alone, and the control's in each store", () => {
        expect(faultsOf(LISTED)).toEqual([]);
        expect(faultsOf(CONTROL)).toEqual([]);
        expect(faultsOf({ ...LISTED, isSummarized: true, summarized: found(["tags"]) })).toEqual(
            [],
        );
    });

    it.each(
        POINTS.map((point) => [point]),
    )("is a fault where a listed value stands %s", (point) => {
        for (const name of ["tags", "result"] as const) {
            const answered = at((other) => (other === point ? [name] : []));
            const fault = `${point} the value stands in ${PLACES[name]}`;
            expect(faultsOf({ ...LISTED, answered })).toEqual([fault]);
        }
    });

    it.each(
        POINTS.flatMap((point) => REQUIRED[point].map((name): [Point, Name] => [point, name])),
    )("is a fault where the control's search %s misses the place %s", (point, name) => {
        const answered = at((other) =>
            REQUIRED[other].filter((place) => other !== point || place !== name),
        );
        expect(faultsOf({ ...CONTROL, answered })).toEqual([
            `${point} the control's value does not stand in ${PLACES[name]}`,
        ]);
    });

    it.each(
        KEPT.map((name) => [name]),
    )("is a fault where a kept text is not in the place %s", (name) => {
        const places = found(KEPT.filter((place) => place !== name));
        for (const shown of [LISTED, CONTROL]) {
            expect(faultsOf({ ...shown, repeated: places })).toEqual([
                `what a later answer repeats does not stand in ${PLACES[name]}`,
            ]);
            expect(faultsOf({ ...shown, unlisted: places })).toEqual([
                `what an unlisted tool returned does not stand in ${PLACES[name]}`,
            ]);
        }
    });

    it("is a fault where the harness's own files hold no value", () => {
        for (const shown of [LISTED, CONTROL]) {
            const place = { ...shown.answered["behind a stop"], harness: [] };
            const answered = { ...shown.answered, "behind a stop": place };
            expect(faultsOf({ ...shown, answered })).toEqual([
                "behind a stop the harness's own files hold no value",
            ]);
        }
    });

    it.each<[string, Shown, string]>([
        [
            "a listed tool's answer was queued",
            { ...LISTED, isFirstAnswerQueued: true },
            "the first answer has a row in the queue",
        ],
        [
            "the control's answer was not queued",
            { ...CONTROL, isFirstAnswerQueued: false },
            "the first answer has no row in the queue",
        ],
        [
            "no answer was queued",
            { ...LISTED, answers: { late: 0, never: 21 } },
            "no answer has a row in the queue",
        ],
        [
            "the store has a listed block's digest",
            { ...LISTED, hasDigestOf: { result: true, answer: false } },
            "the store has a digest of the result's block",
        ],
        [
            "the store has no digest of a control's block",
            { ...CONTROL, hasDigestOf: { result: true, answer: false } },
            "the store has no digest of the answer's block",
        ],
        [
            "a search finds a listed tool's words",
            { ...LISTED, isFound: { first: true, later: true } },
            "the search for the first answer's words found a hit",
        ],
        [
            "the control's search finds nothing",
            { ...CONTROL, isFound: { first: false, later: true } },
            "the search for the first answer's words found no hit",
        ],
        [
            "the history does not say what was withheld",
            { ...LISTED, saysWithheld: { history: false, search: true } },
            "the history does not say that the output was withheld",
        ],
        [
            "a search that finds nothing does not say so",
            { ...LISTED, saysWithheld: { history: true, search: false } },
            "the search does not say that results are withheld",
        ],
        [
            "the control's history says that something was withheld",
            { ...CONTROL, saysWithheld: { history: true, search: false } },
            "the history says that the output was withheld",
        ],
        [
            "a search finds nothing at all",
            { ...LISTED, isFound: { first: false, later: false } },
            "the search for the later answer's words found no hit",
        ],
        [
            "the result's own value stands somewhere with no summary of the harness's",
            { ...LISTED, summarized: found(["tags"]) },
            `a value of the result alone stands in ${LEAK}`,
        ],
    ])("is a fault where %s", (_what, shown, fault) => {
        expect(faultsOf(shown)).toEqual([fault]);
        expect(linesOf(shown)).toContain(`  FAULT: ${fault}`);
        expect(verdictOf([LISTED, shown])).toEqual({ line: "2 sessions, 1 faults", status: 1 });
    });

    it("is a fault where the index does not hold what each session keeps", () => {
        const kept = found([...KEPT, "index"]);
        for (const [shown, faults] of [
            [LISTED, 2],
            [CONTROL, 2 + POINTS.length],
        ] as const) {
            expect(faultsOf({ ...shown, projection: "current" })).toHaveLength(faults);
            const withIndex = { ...shown, projection: "current", repeated: kept, unlisted: kept };
            expect(faultsOf(withIndex)).toHaveLength(faults - 2);
        }
        const answered = at((point) => [...REQUIRED[point], "index"]);
        const control = { ...CONTROL, projection: "current", repeated: kept, unlisted: kept };
        expect(faultsOf({ ...control, answered })).toEqual([]);
        expect(verdictOf([LISTED, CONTROL])).toEqual({ line: "2 sessions, 0 faults", status: 0 });
    });

    it("is printed as places, each with the points at which it stood, and figures", () => {
        const answered = at((point) => (point === "behind a stop" ? ["tags"] : []));
        expect(linesOf({ ...LISTED, answered }).slice(0, 7)).toEqual([
            "Pi, the tool listed",
            "  the value, plain, inflated or as a SHA-256: 0, 0, 1, 0, 0 places at the points",
            `    ..3.. ${LEAK}`,
            "  in the further forms: 0, 0, 0, 0, 0 places at the points",
            "  in the harness's own files: 1, 1, 1, 1, 1 places at the points",
            `    12345 ${TRANSCRIPT}`,
            "  the search for the first answer's words: no hit, and for the later one's: a hit",
        ]);
    });
});

describe("the harness's own files", () => {
    const session = "tmp/pi-e2e-1798686-ab12cd/.pi/agent/sessions/--work--/2026_01.jsonl";
    const index = `data/search-families/${"0f".repeat(32)}/search/search.sqlite`;

    it("are told from the product's, whose names are near", () => {
        const own = {
            "data/opencode/opencode.db: cell part.data: value":
                "data/opencode/opencode.db: cell part.data: value",
            "data/opencode/log/2026.log: bytes: value": "data/opencode/log/2026.log: bytes: value",
            "tmp/pi-bash-1f.log: bytes: value": "tmp/pi-bash-1f.log: bytes: value",
            [`${session}: bytes: value`]: TRANSCRIPT,
        };
        const product = {
            "data/opencode-x/a: bytes: value": "data/opencode-x/a: bytes: value",
            "tmp/eidnara-1000/opencode/eidnara.log: bytes: value":
                "tmp/eidnara-1000/opencode/eidnara.log: bytes: value",
            "tmp/pi-e2e-1798686-ab12cd/eidnara.log: bytes: value": "eidnara.log: bytes: value",
            "tmp/data/opencode/a: bytes: value": "tmp/data/opencode/a: bytes: value",
            [`${index}: cell lexical.original: value`]: PLACES.index,
            [`data/eidnara/context/kernel/artifacts/objects/${OBJECT}: bytes: value`]:
                PLACES.object.replace("<object>", OBJECT),
        };
        const places = [...Object.keys(own), ...Object.keys(product)];
        expect(byOwner({ places, further: [] })).toEqual({
            product: { places: Object.values(product), further: [] },
            harness: Object.values(own),
        });
        expect(byOwner({ places: [], further: places })).toEqual({
            product: { places: [], further: Object.values(product) },
            harness: Object.values(own),
        });
    });
});
