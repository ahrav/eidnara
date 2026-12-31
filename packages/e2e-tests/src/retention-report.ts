/** What a searched session showed, what of it is a fault, and the lines that a run prints of it. */

import { type Scanned, UNSEEN } from "./retention-scan";

export const HARNESSES = ["Pi", "OpenCode"] as const;
export type Harness = (typeof HARNESSES)[number];

/** The points at which a session's directory is searched for the value of the tool's result and the first answer. */
export const POINTS = [
    "behind one turn",
    "behind a fold",
    "behind a stop",
    "behind a start",
    "at the end",
] as const;
export type Point = (typeof POINTS)[number];

/** Where one search found a value, by whose file it is. */
export interface Places {
    /** In the data home, Eidnara's logs and the temporary directory, but for the harness's own files. */
    readonly product: Scanned;
    /** In what the harness keeps for itself: its transcript, its store, its log and what it saved of a long result. */
    readonly harness: readonly string[];
}

export interface Shown {
    readonly harness: Harness;
    readonly isListed: boolean;
    readonly answered: Readonly<Record<Point, Places>>;
    /** The places of the value that a later answer repeats, behind the stop. */
    readonly repeated: Places;
    /** The places of what a tool that is never listed returned, behind the stop. */
    readonly unlisted: Places;
    /** Whether the harness made a summary of its own when it was asked for one. */
    readonly isSummarized: boolean;
    /** The places, at the end, of a value that stands in the result and in the harness's own summary. */
    readonly summarized: Places;
    /**
     * The model's answers by the capture queue's rows at the end: those with a row, which came late where the tool is
     * listed, and those that never got one. A message that only calls a tool is no answer.
     */
    readonly answers: { readonly late: number; readonly never: number };
    readonly isFirstAnswerQueued: boolean;
    /** Whether the store has the digest of the block of the result, and of that of the first answer, behind the start. */
    readonly hasDigestOf: { readonly result: boolean; readonly answer: boolean };
    /** Whether the plugin's search tool answered words of the first answer, and of the later one, with a text that holds one. */
    readonly isFound: { readonly first: boolean; readonly later: boolean };
    /**
     * Whether the history behind the fold says of the result that it was withheld, and the search for the first answer's words
     * that such results are.
     */
    readonly saysWithheld: { readonly history: boolean; readonly search: boolean };
    /** The state of the search index at the end, where the run builds one. */
    readonly projection?: string;
}

/** Whether a path below a session's directory is one of the files that the harness keeps for itself. */
const isHarnessFile = (path: string): boolean =>
    /^(data\/opencode\/|\.pi\/agent\/sessions\/|tmp\/pi-bash-[^/]+\.log: )/.test(path);

/** A place without what each run names anew: Pi's home, the file of its session with the directory, and the index's. */
const named = (place: string): string =>
    place
        .replace(/^tmp\/pi-e2e-[^/]+\//, "")
        .replace(/^(\.pi\/agent\/sessions\/)[^:]+/, "$1<session>.jsonl")
        .replace(/\/(generations|search-families)\/[0-9a-f]{64}\//, "/$1/<index>/");

/** Tells the harness's own files from all others, which count as the product's. */
export function byOwner(scanned: Scanned): Places {
    const [places, further] = [scanned.places.map(named), scanned.further.map(named)];
    const isProduct = (place: string) => !isHarnessFile(place);
    return {
        product: { places: places.filter(isProduct), further: further.filter(isProduct) },
        harness: [...places, ...further].filter(isHarnessFile),
    };
}

const STORE = "data/eidnara/context/store.db";
const KERNEL = "data/eidnara/context/kernel";
const OBJECT = `${KERNEL}/artifacts/objects/<object>`;
const TAGS = `${STORE}: cell tags.source_bytes: value`;
const SEGMENTS = ["content", "p1", "p2"].map(
    (column) => `${STORE}: cell history_segments.${column}: value`,
);
/** Where a text stands behind a fold that no list keeps out. */
const KEPT = [
    `${OBJECT}: bytes: value`,
    `${OBJECT}: name: hex digest`,
    `${KERNEL}/kernel.sqlite: cell evidence_meta.artifact_digest: hex digest`,
    TAGS,
    ...SEGMENTS,
];
const QUEUE = `${STORE}: cell memory_capture_jobs.text: value`;
const LOG = `${STORE}-wal: bytes: value`;
/** The digest of a block with the names around its text. A pass writes it of each message but the one that the model is
 * still writing, in which OpenCode keeps a tool's result, so behind one turn it is not asked for. */
const IDENTITY = `${STORE}: cell block_identities.identities: hex digest`;
/** What the result alone holds in base64, so the answer does not stand in for it. */
const RESULT = `${TAGS} as base64`;
const FOLDED_RESULT = `${SEGMENTS[0]} as base64`;
/** Where a control session's value has to stand at least, which shows that the scan sees. */
const HELD: Record<Point, readonly string[]> = {
    // The queue holds a text until it is read for memory, and that waits until the search behind the fold is done.
    "behind one turn": [...KEPT.filter((place) => !SEGMENTS.includes(place)), QUEUE, LOG, RESULT],
    "behind a fold": [...KEPT, QUEUE, LOG, IDENTITY, RESULT, FOLDED_RESULT],
    // A stop writes the log back and removes it.
    "behind a stop": [...KEPT, IDENTITY, RESULT, FOLDED_RESULT],
    "behind a start": [...KEPT, IDENTITY, RESULT, FOLDED_RESULT],
    // A summary that the harness makes itself can take the place of the folds.
    "at the end": [...KEPT.filter((place) => !SEGMENTS.includes(place)), RESULT],
};
const INDEX = "data/search-families/<index>/search/search.sqlite: cell lexical.original: value";

const all = ({ product: { places, further } }: Places): string[] => [...places, ...further];

/** Those of `wanted` that are not among the places. */
function missing(places: Places, wanted: readonly string[]): string[] {
    const held = all(places).map((place) =>
        place.replace(/(\/objects\/)[0-9a-f]{2}\/[0-9a-f]{62}:/, "$1<object>:"),
    );
    return wanted.filter((place) => !held.includes(place));
}

/** What of the session is not as it has to be, a line each. */
export function faultsOf(shown: Shown): string[] {
    const { isListed, isFound, isFirstAnswerQueued: isQueued } = shown;
    const faults: string[] = [];
    const requires = (held: boolean, fault: string) => {
        if (!held) faults.push(fault);
    };
    const index = shown.projection === undefined ? [] : [INDEX];
    for (const point of POINTS) {
        const found = shown.answered[point];
        requires(found.harness.length > 0, `${point} the harness's own files hold no value`);
        if (isListed) {
            for (const place of all(found)) faults.push(`${point} the value stands in ${place}`);
            continue;
        }
        for (const place of missing(found, [...HELD[point], ...index]))
            faults.push(`${point} the control's value does not stand in ${place}`);
    }
    for (const place of missing(shown.repeated, [...KEPT, ...index]))
        faults.push(`what a later answer repeats does not stand in ${place}`);
    for (const place of missing(shown.unlisted, [...KEPT, ...index]))
        faults.push(`what an unlisted tool returned does not stand in ${place}`);
    if (isListed && !shown.isSummarized)
        for (const place of all(shown.summarized))
            faults.push(`a value of the result alone stands in ${place}`);
    const article = (is: boolean) => (is ? "a" : "no");
    requires(isQueued !== isListed, `the first answer has ${article(isQueued)} row in the queue`);
    for (const block of ["result", "answer"] as const) {
        const has = shown.hasDigestOf[block];
        requires(has !== isListed, `the store has ${article(has)} digest of the ${block}'s block`);
    }
    requires(shown.answers.late > 0, "no answer has a row in the queue");
    requires(
        isFound.first !== isListed,
        `the search for the first answer's words found ${article(isFound.first)} hit`,
    );
    const says = shown.saysWithheld;
    requires(
        says.history === isListed,
        `the history ${says.history ? "says" : "does not say"} that the output was withheld`,
    );
    // With an index the search can bring another memory by its vector, and an answer with a hit does not say it.
    if (shown.projection === undefined)
        requires(
            says.search === isListed,
            `the search ${says.search ? "says" : "does not say"} that results are withheld`,
        );
    requires(isFound.later, "the search for the later answer's words found no hit");
    return faults;
}

/** A figure of places, and beside it how many of them hold the text itself and not a digest of it. */
function figure(places: Places): string {
    const found = all(places);
    const whole = found.filter((place) => place.includes(": value")).length;
    return `${found.length} places of the product's, ${whole} of them the text itself`;
}

/**
 * The session's lines: each place of the value with the points at which it stood, and the figures. They hold no text of the
 * session but the value, where a file's name has it.
 */
export function linesOf(shown: Shown): string[] {
    const { answers, isFound, isListed, isSummarized, projection } = shown;
    const index = projection === undefined ? "" : ", with search admission installed";
    const lines = [`${shown.harness}, the tool ${isListed ? "listed" : "not listed"}${index}`];
    const table = (title: string, placesAt: (found: Places) => readonly string[]) => {
        const at = POINTS.map((point) => new Set(placesAt(shown.answered[point])));
        const places = [...new Set(at.flatMap((found) => [...found]))].sort();
        lines.push(`  ${title}: ${at.map((found) => found.size).join(", ")} places at the points`);
        for (const place of places)
            lines.push(
                `    ${at.map((found, n) => (found.has(place) ? n + 1 : ".")).join("")} ${place}`,
            );
    };
    table("the value, plain, inflated or as a SHA-256", ({ product }) => product.places);
    table("in the further forms", ({ product }) => product.further);
    table("in the harness's own files", ({ harness }) => harness);
    const hit = (is: boolean) => (is ? "a hit" : "no hit");
    const summary = isSummarized
        ? "a value that the harness's own summary repeats"
        : "a value of the result alone, since the harness made no summary while Eidnara folds";
    lines.push(
        `  the search for the first answer's words: ${hit(isFound.first)}, and for the later one's: ${hit(isFound.later)}`,
        `  that an output was withheld: ${shown.saysWithheld.history ? "said" : "not said"} by the history, and ${shown.saysWithheld.search ? "said" : "not said"} by that search`,
        `  the model's answers in the capture queue: ${answers.late} ${isListed ? "queued late" : "queued"}, ${answers.never} never`,
        `  a value that a later answer repeats: ${figure(shown.repeated)}`,
        `  what a tool returned that is never listed: ${figure(shown.unlisted)}`,
        `  ${summary}: ${figure(shown.summarized)}`,
    );
    if (projection !== undefined) lines.push(`  the search index: ${projection}`);
    for (const fault of faultsOf(shown)) lines.push(`  FAULT: ${fault}`);
    return lines;
}

/** The last line of a run and its exit status. */
export function verdictOf(sessions: readonly Shown[]): { line: string; status: number } {
    const faults = sessions.flatMap(faultsOf).length;
    return { line: `${sessions.length} sessions, ${faults} faults`, status: faults === 0 ? 0 : 1 };
}

/** What a run says ahead of its sessions. */
export const PREAMBLE: readonly string[] = [
    `Each session is searched at five points: ${POINTS.map((point, n) => `${n + 1} ${point}`).join(", ")}.`,
    "The stop and the start are the daemon's. It runs at every point but the third.",
    "The capture queue holds the value at the first two points alone: the reading for memory waits until they are searched, and takes the text out.",
    "A later answer is kept as any text is, and so is a summary that the harness itself makes, which brings the content back.",
    "What a plugin writes into the harness's own files is not told from what the harness writes there.",
    `The scan does not see ${UNSEEN.join("; ")}.`,
];
