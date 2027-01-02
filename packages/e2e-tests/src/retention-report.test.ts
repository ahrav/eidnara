import { describe, expect, it } from "bun:test";
import {
    byOwner,
    exemptOf,
    faultsOf,
    linesOf,
    type Marker,
    type Places,
    POINTS,
    type Point,
    type Searched,
    type Shown,
    verdictOf,
} from "./retention-report";

const TRANSCRIPT = "<pi>/.pi/agent/sessions/<session>.jsonl: bytes: value";
const LEAK = "data/eidnara/context/store.db: cell tags.source_bytes: value";

/** The places in the store, the kernel and the captured objects that the names stand for. */
const PLACES = {
    object: "data/eidnara/context/kernel/artifacts/objects/<object>: bytes: value",
    own: `data/eidnara/context/kernel/artifacts/objects/ef/${"01".repeat(31)}: bytes: value`,
    ownName: `data/eidnara/context/kernel/artifacts/objects/ef/${"01".repeat(31)}: name: hex digest`,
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
    asked: "what the plugin asked a model: record: value",
} as const;
type Name = keyof typeof PLACES;

/** What the ticket asks a control session to find, and what each store then has of it, by the point. */
const captured: Name[] = ["object", "digest", "evidence", "tags", "result"];
const folds: Name[] = ["content", "p1", "p2", "folded", "identity"];
const REQUIRED: Record<Point, Name[]> = {
    "behind one turn": [...captured, "queue", "log"],
    "behind a fold": [...captured, ...folds, "queue", "log"],
    "behind a stop": [...captured, ...folds, "asked"],
    "behind a start": [...captured, ...folds, "asked"],
    "behind the searches": [...captured, ...folds, "asked"],
    "at the end": [...captured, "asked"],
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
/** A session's places of each value: those that `names` gives for a point, or else the value's own below. */
const at = (
    isListed: boolean,
    names: (point: Point, marker: Marker) => readonly Name[] | undefined = () => undefined,
): Shown["found"] => {
    const places = (point: Point): Record<Marker, readonly Name[]> => ({
        answered: isListed ? [] : REQUIRED[point],
        added: isListed ? [] : [point === "behind one turn" ? "queue" : "tags"],
        repeated: point === "behind one turn" ? [] : KEPT,
        later: point === "behind one turn" ? [] : KEPT,
        summarized: isListed ? [] : ["tags"],
        logged: point === "behind one turn" ? [] : KEPT,
    });
    const all = (point: Point) =>
        Object.fromEntries(
            Object.entries(places(point)).map(([marker, own]) => [
                marker,
                found(names(point, marker as Marker) ?? own),
            ]),
        );
    return Object.fromEntries(POINTS.map((point) => [point, all(point)])) as Shown["found"];
};

const FIRST = ["vermilion", "lantern", "compass"];
/** What an index can bring to a search in place of what it asks for. */
const UNRELATED: Searched = {
    inMemories: [],
    inSummaries: [],
    isMiss: false,
    saysWithheld: false,
    refused: 0,
};
const HIT: Searched = { ...UNRELATED, inSummaries: FIRST };
/** What a search of a listed session answers where it finds nothing. */
const MISS: Searched = { ...UNRELATED, isMiss: true, saysWithheld: true };
/** What the search for all words answers where the first answer stands nowhere, and where it stands in a summary. */
const BOTH: Searched = {
    ...UNRELATED,
    inMemories: ["listens"],
    inSummaries: ["listens", "cobalt", "kettle", "pier"],
};
const ALL: Searched = { ...BOTH, inSummaries: [...BOTH.inSummaries, ...FIRST] };
const EVERY = "the search for words of a memory, the later answer and the first one";

const LISTED: Shown = {
    harness: "Pi",
    isListed: true,
    found: at(true),
    isSummarized: false,
    answers: { queued: 17, never: 4 },
    isFirstAnswerQueued: false,
    isNewestAnswerQueued: false,
    hasDigestOf: { result: false, answer: false },
    searched: { first: MISS, every: BOTH },
    passedOver: 1,
    isHistoryMarked: true,
};
const CONTROL: Shown = {
    ...LISTED,
    isListed: false,
    found: at(false),
    isFirstAnswerQueued: true,
    isNewestAnswerQueued: true,
    hasDigestOf: { result: true, answer: true },
    searched: { first: HIT, every: ALL },
    passedOver: 0,
    isHistoryMarked: false,
};

/** The places of a session whose index has what its stores have. */
const withIndex = (isListed: boolean): Shown["found"] =>
    at(isListed, (point, marker) => {
        if (marker === "answered") return isListed ? [] : [...REQUIRED[point], "index"];
        if (point === "behind one turn") return undefined;
        if (marker === "added") return isListed ? [] : ["tags", "index"];
        return marker === "summarized" ? [] : [...KEPT, "index"];
    });

describe("what a searched session shows", () => {
    it("is no fault where the listed value stands in the harness's files alone, and the control's in each store", () => {
        expect(faultsOf(LISTED)).toEqual([]);
        expect(faultsOf(CONTROL)).toEqual([]);
        expect(faultsOf({ ...LISTED, harness: "OpenCode", isSummarized: true })).toEqual([]);
        const searched = { first: UNRELATED, every: BOTH };
        expect(faultsOf({ ...LISTED, searched })).toEqual([]);
    });

    it.each(
        POINTS.flatMap((point): [string, Point, Marker][] => [
            ["the value", point, "answered"],
            ["the first answer's own value", point, "added"],
            ...(point === "behind one turn"
                ? ([
                      ["the value that a later answer repeats", point, "repeated"],
                      ["the later answer", point, "later"],
                      ["the value of the unlisted tool", point, "logged"],
                  ] as [string, Point, Marker][])
                : []),
            ["the value of the result alone", point, "summarized"],
        ]),
    )("is a fault where a listed session has %s %s", (what, point, marker) => {
        for (const name of ["tags", "result"] as const) {
            const places = at(true, (other, own) =>
                other === point && own === marker ? [name] : undefined,
            );
            expect(faultsOf({ ...LISTED, isSummarized: true, found: places })).toEqual([
                `${point} ${what} stands in ${PLACES[name]}`,
            ]);
        }
    });

    it.each(
        POINTS.flatMap((point) => REQUIRED[point].map((name): [Point, Name] => [point, name])),
    )("is a fault where the control's search %s misses the place %s", (point, name) => {
        const places = at(false, (other, marker) =>
            other === point && marker === "answered"
                ? REQUIRED[other].filter((place) => place !== name)
                : undefined,
        );
        expect(faultsOf({ ...CONTROL, found: places })).toEqual([
            `${point} the control's value does not stand in ${PLACES[name]}`,
        ]);
    });

    it.each(
        POINTS.map((point) => [point]),
    )("is a fault where the control lacks the answer's own value %s", (point) => {
        const places = at(false, (other, marker) =>
            other === point && marker === "added" ? [] : undefined,
        );
        const place = PLACES[point === "behind one turn" ? "queue" : "tags"];
        expect(faultsOf({ ...CONTROL, found: places })).toEqual([
            `${point} the control lacks the first answer's own value in ${place}`,
        ]);
    });

    it.each(
        KEPT.map((name) => [name]),
    )("is a fault where a kept text is not in the place %s", (name) => {
        for (const [marker, what] of [
            ["later", "the later answer"],
            ["logged", "the value of the unlisted tool"],
        ] as const)
            for (const shown of [LISTED, CONTROL]) {
                const places = at(shown.isListed, (point, own) =>
                    point === "behind a stop" && (own === marker || own === "repeated")
                        ? KEPT.filter((place) => place !== name)
                        : undefined,
                );
                expect(faultsOf({ ...shown, found: places })).toEqual([
                    `${what} does not stand in ${PLACES[name]} ${MORE}`,
                ]);
            }
    });

    it("is a fault where the repeated value stands in a listed session without the later answer", () => {
        const without = (isListed: boolean, bare: Name) =>
            at(isListed, (point, marker) => {
                if (point !== "behind a start") return undefined;
                return marker === "repeated"
                    ? ["content", bare]
                    : marker === "later"
                      ? ["content"]
                      : undefined;
            });
        for (const bare of ["tags", "object", "digest", "result"] as const) {
            const place = PLACES[bare].replace("<object>", OBJECT);
            expect(faultsOf({ ...LISTED, found: without(true, bare) })).toEqual([
                `behind a start the value that a later answer repeats stands without that answer in ${place}`,
            ]);
            // A control session keeps the result and the first answer, which hold it too.
            expect(faultsOf({ ...CONTROL, found: without(false, bare) })).toEqual([]);
        }
        // A store's pages can cut the later answer in two, and its cells show it whole.
        expect(faultsOf({ ...LISTED, found: without(true, "log") })).toEqual([]);
    });

    it("is a fault where the control has no source of the harness's own summary, which the result's own is not", () => {
        for (const [harness, names, faults] of [
            ["OpenCode", ["object", "own", "ownName"], []],
            ["OpenCode", ["object", "digest"], ["no source"]],
            ["OpenCode", ["object", "own"], ["no source"]],
            ["Pi", ["object", "tags"], []],
        ] as const) {
            const places = at(false, (point, marker) => {
                if (marker !== "summarized") return undefined;
                return point === "at the end" ? names : ["object", "digest"];
            });
            const shown = faultsOf({ ...CONTROL, harness, isSummarized: true, found: places });
            expect(shown).toEqual(
                faults.map(
                    (what) => `at the end the control has ${what} of the harness's own summary`,
                ),
            );
        }
    });

    it("is a fault where the harness's own files hold no value", () => {
        for (const shown of [LISTED, CONTROL]) {
            const stopped = shown.found["behind a stop"];
            const answered = { ...stopped.answered, harness: [] };
            const places = { ...shown.found, "behind a stop": { ...stopped, answered } };
            expect(faultsOf({ ...shown, found: places })).toEqual([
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
            "OpenCode made no summary of its own",
            { ...LISTED, harness: "OpenCode" },
            "the harness made no summary of its own",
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
            { ...LISTED, searched: { first: HIT, every: BOTH } },
            "the search for the first answer's words found a word of the first answer",
        ],
        [
            "the search for all words finds one of a listed tool's in a memory",
            {
                ...LISTED,
                searched: { first: MISS, every: { ...BOTH, inMemories: ["listens", "compass"] } },
            },
            `${EVERY} found a word of the first answer`,
        ],
        [
            "the control's search finds nothing",
            { ...CONTROL, searched: { first: UNRELATED, every: ALL } },
            "the search for the first answer's words found no word of the first answer",
        ],
        [
            "the control's search for all words finds none of the first answer",
            { ...CONTROL, searched: { first: HIT, every: BOTH } },
            `${EVERY} found no word of the first answer`,
        ],
        [
            "source capture read no result of the listed tool",
            { ...LISTED, passedOver: 0 },
            "behind one turn source capture had passed over 0 results of a listed tool",
        ],
        [
            "source capture passed over a control's result",
            { ...CONTROL, passedOver: 2 },
            "behind one turn source capture had passed over 2 results of a listed tool",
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
                searched: { first: { ...MISS, saysWithheld: false }, every: BOTH },
                projection: "current",
                found: withIndex(true),
            },
            "the search for the first answer's words does not say that results are withheld",
        ],
        [
            "a listed session's search says so beside a hit",
            { ...LISTED, searched: { first: MISS, every: { ...BOTH, saysWithheld: true } } },
            `${EVERY} says that results are withheld`,
        ],
        [
            "the control's search says so",
            { ...CONTROL, searched: { first: { ...HIT, saysWithheld: true }, every: ALL } },
            "the search for the first answer's words says that results are withheld",
        ],
        ...[LISTED, CONTROL].flatMap(({ searched, ...shown }): [string, Shown, string][] => {
            const { every } = searched;
            const without = (part: Partial<Searched>) => ({
                ...shown,
                searched: { ...searched, every: { ...every, ...part } },
            });
            // The word of the memory stands in a summary too, and that of the later answer could in a memory.
            const inSummaries = every.inSummaries.filter((word) => word !== "kettle");
            return [
                [
                    `no memory was read, listed ${shown.isListed}`,
                    without({ inMemories: [] }),
                    `${EVERY} does not show that it read the memories`,
                ],
                [
                    `no summary was read, listed ${shown.isListed}`,
                    without({ inMemories: ["listens", "kettle"], inSummaries }),
                    `${EVERY} does not show that it read the summaries`,
                ],
            ];
        }),
    ])("is a fault where %s", (_what, shown, fault) => {
        expect(faultsOf(shown)).toEqual([fault]);
        expect(linesOf(shown)).toContain(`  FAULT: ${fault}`);
        expect(verdictOf([LISTED, shown])).toEqual({ line: "2 sessions, 1 faults", status: 1 });
    });

    it("is a fault where the index does not hold what each session keeps", () => {
        const kept = [
            `the later answer does not stand in ${PLACES.index} ${MORE}`,
            `the value of the unlisted tool does not stand in ${PLACES.index} ${MORE}`,
        ];
        const values = POINTS.flatMap((point) => [
            `${point} the control's value does not stand in ${PLACES.index}`,
            ...(point === "behind one turn"
                ? []
                : [`${point} the control lacks the first answer's own value in ${PLACES.index}`]),
        ]);
        const projection = "current";
        expect(faultsOf({ ...LISTED, projection })).toEqual(kept);
        expect(faultsOf({ ...CONTROL, projection })).toEqual([...values, ...kept]);
        expect(faultsOf({ ...LISTED, projection, found: withIndex(true) })).toEqual([]);
        expect(faultsOf({ ...CONTROL, projection, found: withIndex(false) })).toEqual([]);
        expect(verdictOf([LISTED, CONTROL])).toEqual({ line: "2 sessions, 0 faults", status: 0 });
    });

    it("is printed as places, each with the points at which it stood, and figures", () => {
        const places = at(true, (point, marker) => {
            if (point !== "behind a stop") return undefined;
            return marker === "answered"
                ? ["tags"]
                : marker === "logged"
                  ? ["tags", "digest"]
                  : undefined;
        });
        const searched = { first: { ...MISS, saysWithheld: false, refused: 2 }, every: BOTH };
        expect(linesOf({ ...LISTED, found: places, searched }).slice(0, 16)).toEqual([
            "Pi, the tool listed",
            "  the value, plain, inflated or as a SHA-256: 0, 0, 1, 0, 0, 0 places at the points",
            `    ..3... ${LEAK}`,
            "  in the further forms: 0, 0, 0, 0, 0, 0 places at the points",
            "  in the harness's own files: 1, 1, 1, 1, 1, 1 places at the points",
            `    123456 ${TRANSCRIPT}`,
            "  the first answer's own value: 0, 0, 0, 0, 0, 0 places of the product's at the points",
            `  ${EVERY}: 1 words in its memories, 4 in its summaries`,
            "  the search for the first answer's words: no result, asked again 2 times",
            "  that an output was withheld: said by the stored history, and not said by the second of those searches",
            "  results of a listed tool that source capture had read and passed over by the first point: 1",
            "  the model's answers in the capture queue: 17 with a row at the end, 4 never; the newest one behind the stop: no row yet",
            "  the later answer, whole: 7 places of the product's, 5 of them the text itself",
            "  what a tool returned that is never listed: 2 places of the product's, 1 of them the text itself",
            "  a value of the result alone, since the harness made no summary while Eidnara folds: 0 places of the product's, 0 of them the text itself",
            `  FAULT: behind a stop the value stands in ${LEAK}`,
        ]);
    });
});

describe("the harness's own files", () => {
    const session = "tmp/pi-e2e-1798686-ab12cd/.pi/agent/sessions/--work--/2026_01.jsonl";

    it("are told from the product's, whose names are near, and from another harness's", () => {
        const own = {
            Pi: [session, "tmp/pi-bash-1f.log"],
            OpenCode: [
                "data/opencode/opencode.db",
                "data/opencode/opencode.db-wal",
                "data/opencode/log/opencode.log",
                "data/opencode/tool-output/tool_1f",
            ],
        };
        const product = [
            `${session}.bak`,
            `${session}: bytes: value`,
            "tmp/pi-e2e-1798686-ab12cd/data/opencode/opencode.db",
            "tmp/pi-bash-1f.log: a",
            "data/opencode/opencode.db: cell part.data: value",
            "data/opencode/eidnara.json",
            "data/opencode/log/eidnara.log",
            "data/opencode-x/a",
            "tmp/eidnara.log",
        ];
        for (const [harness, other] of [
            ["Pi", "OpenCode"],
            ["OpenCode", "Pi"],
        ] as const) {
            const isExempt = exemptOf(harness, harness === "Pi" ? session : undefined);
            expect(own[harness].filter((path) => !isExempt(path))).toEqual([]);
            expect([...product, ...own[other]].filter(isExempt)).toEqual([]);
        }
    });

    it("lose what each run names anew", () => {
        const index = `data/search-families/${"0f".repeat(32)}/search/search.sqlite`;
        const places = [
            `${index}: cell lexical.original: value`,
            "tmp/pi-e2e-1-a/eidnara.log: bytes: value",
        ];
        const shown = [PLACES.index, "<pi>/eidnara.log: bytes: value"];
        expect(byOwner({ places, further: places, exempt: [`${session}: bytes: value`] })).toEqual({
            product: { places: shown, further: shown },
            harness: [TRANSCRIPT],
        });
    });
});
