import { describe, expect, it } from "bun:test";
import {
    byOwner,
    faultsOf,
    linesOf,
    type Places,
    POINTS,
    type Point,
    type Searched,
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

/** What the report says of a kept text that is missing. */
const MORE = "(no leak: a text that has to be kept is missing)";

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

const HIT: Searched = { isHit: true, isMiss: false, saysWithheld: false };
/** What a search of a listed session answers where it finds nothing. */
const MISS: Searched = { isHit: false, isMiss: true, saysWithheld: true };
/** What an index can bring to a search in place of what it asks for. */
const UNRELATED: Searched = { isHit: false, isMiss: false, saysWithheld: false };

const LISTED: Shown = {
    harness: "Pi",
    isListed: true,
    answered: at(() => []),
    early: [found([]), found([]), found([])],
    repeated: found(KEPT),
    unlisted: found(KEPT),
    isSummarized: false,
    summarized: found([]),
    answers: { queued: 17, never: 4 },
    isFirstAnswerQueued: false,
    isNewestAnswerQueued: false,
    hasDigestOf: { result: false, answer: false },
    searched: { first: MISS, later: HIT },
    isHistoryMarked: true,
};
const CONTROL: Shown = {
    ...LISTED,
    isListed: false,
    answered: at((point) => REQUIRED[point]),
    early: [found(["tags"]), found(["tags"]), found(["tags"])],
    summarized: found(["tags"]),
    isFirstAnswerQueued: true,
    isNewestAnswerQueued: true,
    hasDigestOf: { result: true, answer: true },
    searched: { first: HIT, later: HIT },
    isHistoryMarked: false,
};

/** A kept text in a session with an index. */
const INDEXED = found([...KEPT, "index"]);

describe("what a searched session shows", () => {
    it("is no fault where the listed value stands in the harness's files alone, and the control's in each store", () => {
        expect(faultsOf(LISTED)).toEqual([]);
        expect(faultsOf(CONTROL)).toEqual([]);
        expect(faultsOf({ ...LISTED, isSummarized: true, summarized: found(["tags"]) })).toEqual(
            [],
        );
        const searched = { first: UNRELATED, later: HIT };
        expect(faultsOf({ ...LISTED, searched })).toEqual([]);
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
                `what a later answer repeats does not stand in ${PLACES[name]} ${MORE}`,
            ]);
            expect(faultsOf({ ...shown, unlisted: places })).toEqual([
                `what an unlisted tool returned does not stand in ${PLACES[name]} ${MORE}`,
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
            { ...LISTED, answers: { queued: 0, never: 21 } },
            "no answer has a row in the queue",
        ],
        [
            "a listed session's newest answer was queued at once",
            { ...LISTED, isNewestAnswerQueued: true },
            "behind the stop the newest answer has a row in the queue",
        ],
        [
            "the control's newest answer was not",
            { ...CONTROL, isNewestAnswerQueued: false },
            "behind the stop the newest answer has no row in the queue",
        ],
        [
            "the store has a listed answer's digest",
            { ...LISTED, hasDigestOf: { result: false, answer: true } },
            "the store has a digest of the answer's block",
        ],
        [
            "the store has no digest of a control's result",
            { ...CONTROL, hasDigestOf: { result: false, answer: true } },
            "the store has no digest of the result's block",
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
            { ...LISTED, searched: { first: HIT, later: HIT } },
            "the search for the first answer's words found a hit",
        ],
        [
            "the control's search finds nothing",
            { ...CONTROL, searched: { first: UNRELATED, later: HIT } },
            "the search for the first answer's words found no hit",
        ],
        [
            "the history does not say what was withheld",
            { ...LISTED, isHistoryMarked: false },
            "the stored history does not say that the output was withheld",
        ],
        [
            "the control's history says that something was withheld",
            { ...CONTROL, isHistoryMarked: true },
            "the stored history says that the output was withheld",
        ],
        [
            "a search that finds nothing does not say so, also over an index",
            {
                ...LISTED,
                searched: { first: { ...MISS, saysWithheld: false }, later: HIT },
                projection: "current",
                repeated: INDEXED,
                unlisted: INDEXED,
            },
            "the search for the first answer's words does not say that results are withheld",
        ],
        [
            "a listed session's search says so beside a hit",
            { ...LISTED, searched: { first: MISS, later: { ...HIT, saysWithheld: true } } },
            "the search for the later answer's words says that results are withheld",
        ],
        [
            "the control's search says so",
            { ...CONTROL, searched: { first: { ...HIT, saysWithheld: true }, later: HIT } },
            "the search for the first answer's words says that results are withheld",
        ],
        ...[LISTED, CONTROL].map((shown): [string, Shown, string] => [
            `a search finds nothing at all, listed ${shown.isListed}`,
            { ...shown, searched: { ...shown.searched, later: UNRELATED } },
            "the search for the later answer's words found no hit",
        ]),
        ...[0, 1, 2].map((n): [string, Shown, string] => [
            `a value stands somewhere ahead of its own text, search ${n}`,
            {
                ...LISTED,
                isSummarized: true,
                early: LISTED.early.map((none, at) => (at === n ? found(["tags"]) : none)),
            },
            `a value of the result alone stands in ${LEAK}`,
        ]),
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
        const kept = [
            `what a later answer repeats does not stand in ${PLACES.index} ${MORE}`,
            `what an unlisted tool returned does not stand in ${PLACES.index} ${MORE}`,
        ];
        const values = POINTS.map(
            (point) => `${point} the control's value does not stand in ${PLACES.index}`,
        );
        const index = { projection: "current", repeated: INDEXED, unlisted: INDEXED };
        expect(faultsOf({ ...LISTED, projection: "current" })).toEqual(kept);
        expect(faultsOf({ ...CONTROL, projection: "current" })).toEqual([...values, ...kept]);
        expect(faultsOf({ ...LISTED, ...index })).toEqual([]);
        expect(faultsOf({ ...CONTROL, ...index })).toEqual(values);
        const answered = at((point) => [...REQUIRED[point], "index"]);
        expect(faultsOf({ ...CONTROL, ...index, answered })).toEqual([]);
        expect(verdictOf([LISTED, CONTROL])).toEqual({ line: "2 sessions, 0 faults", status: 0 });
    });

    it("is printed as places, each with the points at which it stood, and figures", () => {
        const answered = at((point) => (point === "behind a stop" ? ["tags"] : []));
        const shown = { ...LISTED, answered, unlisted: found(["tags", "digest"]) };
        const searched = { first: { ...MISS, saysWithheld: false }, later: HIT };
        expect(linesOf({ ...shown, searched }).slice(0, 13)).toEqual([
            "Pi, the tool listed",
            "  the value, plain, inflated or as a SHA-256: 0, 0, 1, 0, 0 places at the points",
            `    ..3.. ${LEAK}`,
            "  in the further forms: 0, 0, 0, 0, 0 places at the points",
            "  in the harness's own files: 1, 1, 1, 1, 1 places at the points",
            `    12345 ${TRANSCRIPT}`,
            "  the search for the first answer's words: no result, and for the later one's: a hit",
            "  that an output was withheld: said by the stored history, and not said by the first of those searches",
            "  the model's answers in the capture queue: 17 with a row at the end, 4 never; the newest one behind the stop: no row yet",
            "  a value that a later answer repeats: 7 places of the product's, 5 of them the text itself",
            "  what a tool returned that is never listed: 2 places of the product's, 1 of them the text itself",
            "  a value of the result alone, since the harness made no summary while Eidnara folds: 0 places of the product's, 0 of them the text itself",
            `  FAULT: behind a stop the value stands in ${LEAK}`,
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
            "data/opencode/eidnara.json: bytes: value": "data/opencode/eidnara.json: bytes: value",
            "the plugin's records: record: value": "the plugin's records: record: value",
            [`${session}.bak: bytes: value`]: `${session.slice(session.indexOf(".pi"))}.bak: bytes: value`,
            "tmp/eidnara-1000/opencode/eidnara.log: bytes: value":
                "tmp/eidnara-1000/opencode/eidnara.log: bytes: value",
            "tmp/pi-e2e-1798686-ab12cd/eidnara.log: bytes: value": "eidnara.log: bytes: value",
            "tmp/data/opencode/a: bytes: value": "tmp/data/opencode/a: bytes: value",
            [`${index}: cell lexical.original: value`]: PLACES.index,
            [`data/eidnara/context/kernel/artifacts/objects/${OBJECT}: bytes: value`]:
                PLACES.object.replace("<object>", OBJECT),
        };
        const places = [...Object.keys(own), ...Object.keys(product)];
        expect(byOwner({ places, further: [] }, session)).toEqual({
            product: { places: Object.values(product), further: [] },
            harness: Object.values(own),
        });
        expect(byOwner({ places: [], further: places }, session)).toEqual({
            product: { places: [], further: Object.values(product) },
            harness: Object.values(own),
        });
    });
});
