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

/** What the plugin's search tool answered. */
export interface Searched {
    /** Whether a memory or a summary that it gave holds one of the words. */
    readonly isHit: boolean;
    /** Whether it gave none at all. With an index it can bring another memory by its vector. */
    readonly isMiss: boolean;
    /** Whether it says that results are withheld. */
    readonly saysWithheld: boolean;
}

export interface Shown {
    readonly harness: Harness;
    readonly isListed: boolean;
    readonly answered: Readonly<Record<Point, Places>>;
    /**
     * The places of the two values below while no text but the result and the first answer held them: of the one behind one
     * turn, and of the other there and right ahead of the harness's own summary.
     */
    readonly early: readonly Places[];
    /** The places of the value that a later answer repeats, behind the stop. */
    readonly repeated: Places;
    /** The places of what a tool that is never listed returned, behind the stop. */
    readonly unlisted: Places;
    /** Whether the harness made a summary of its own when it was asked for one. */
    readonly isSummarized: boolean;
    /** The places, at the end, of a value that stands in the result and in the harness's own summary. */
    readonly summarized: Places;
    /** The model's answers by whether the capture queue has a row of each at the end. One that only calls a tool is none. */
    readonly answers: { readonly queued: number; readonly never: number };
    readonly isFirstAnswerQueued: boolean;
    /**
     * Whether the newest answer has a row behind the stop. Where the list names a tool, an answer is queued late, with the pass
     * of the next request, and none was sent. An answer that waits for one when the daemon stops can stay without a row.
     */
    readonly isNewestAnswerQueued: boolean;
    /** Whether the store has the digest of the block of the result, and of that of the first answer, behind the start. */
    readonly hasDigestOf: { readonly result: boolean; readonly answer: boolean };
    /** The searches for words of the first answer and of the later one. */
    readonly searched: { readonly first: Searched; readonly later: Searched };
    /** Whether the history that the store has behind the fold says of the result that it was withheld. */
    readonly isHistoryMarked: boolean;
    /** The state of the search index at the end, where the run builds one. */
    readonly projection?: string;
}

const TRANSCRIPT = ".pi/agent/sessions/<session>.jsonl";
/** The files that the harness keeps for itself. Any other counts as the product's, also one that stands beside these. */
const HARNESS_FILES = [
    /^data\/opencode\/opencode\.db(-wal|-shm)?: /,
    /^data\/opencode\/(log|tool-output)\/[^/]+: /,
    /^tmp\/pi-bash-[^/]+\.log: /,
];
const isHarnessFile = (place: string): boolean =>
    place.startsWith(`${TRANSCRIPT}: `) || HARNESS_FILES.some((file) => file.test(place));

/**
 * Tells the harness's own files from all others, which count as the product's. `transcript` is the path of Pi's session.
 * The places lose what each run names anew: that path, Pi's home, and the index's directory.
 */
export function byOwner(scanned: Scanned, transcript?: string): Places {
    const named = (place: string): string =>
        (transcript && place.startsWith(`${transcript}: `)
            ? `${TRANSCRIPT}${place.slice(transcript.length)}`
            : place
        )
            .replace(/^tmp\/pi-e2e-[^/]+\//, "")
            .replace(/\/(generations|search-families)\/[0-9a-f]{64}\//, "/$1/<index>/");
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
    const { isListed, isFirstAnswerQueued: isQueued, isNewestAnswerQueued: isNewest } = shown;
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
    const isMore = "no leak: a text that has to be kept is missing";
    for (const place of missing(shown.repeated, [...KEPT, ...index]))
        faults.push(`what a later answer repeats does not stand in ${place} (${isMore})`);
    for (const place of missing(shown.unlisted, [...KEPT, ...index]))
        faults.push(`what an unlisted tool returned does not stand in ${place} (${isMore})`);
    if (isListed)
        for (const found of [...shown.early, ...(shown.isSummarized ? [] : [shown.summarized])])
            for (const place of all(found))
                faults.push(`a value of the result alone stands in ${place}`);
    const article = (is: boolean) => (is ? "a" : "no");
    requires(isQueued !== isListed, `the first answer has ${article(isQueued)} row in the queue`);
    for (const block of ["result", "answer"] as const) {
        const has = shown.hasDigestOf[block];
        requires(has !== isListed, `the store has ${article(has)} digest of the ${block}'s block`);
    }
    requires(
        isNewest !== isListed,
        `behind the stop the newest answer has ${article(isNewest)} row in the queue`,
    );
    requires(shown.answers.queued > 0, "no answer has a row in the queue");
    const does = (is: boolean, what: string) => (is ? `says ${what}` : `does not say ${what}`);
    requires(
        shown.isHistoryMarked === isListed,
        `the stored history ${does(shown.isHistoryMarked, "that the output was withheld")}`,
    );
    for (const answer of ["first", "later"] as const) {
        const { isHit, isMiss, saysWithheld } = shown.searched[answer];
        const search = `the search for the ${answer} answer's words`;
        requires(
            isHit === (answer === "later" || !isListed),
            `${search} found ${article(isHit)} hit`,
        );
        requires(
            saysWithheld === (isListed && isMiss),
            `${search} ${does(saysWithheld, "that results are withheld")}`,
        );
    }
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
    const { answers, searched, isListed, isSummarized, projection } = shown;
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
    const said = (is: boolean) => (is ? "said" : "not said");
    const hit = ({ isHit, isMiss }: Searched) =>
        isHit ? "a hit" : isMiss ? "no result" : "no hit among its results";
    const summary = isSummarized
        ? "a value that the harness's own summary repeats"
        : "a value of the result alone, since the harness made no summary while Eidnara folds";
    lines.push(
        `  the search for the first answer's words: ${hit(searched.first)}, and for the later one's: ${hit(searched.later)}`,
        `  that an output was withheld: ${said(shown.isHistoryMarked)} by the stored history, and ${said(searched.first.saysWithheld)} by the first of those searches`,
        `  the model's answers in the capture queue: ${answers.queued} with a row at the end, ${answers.never} never; the newest one behind the stop: ${shown.isNewestAnswerQueued ? "a row" : "no row yet"}`,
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
    "What Eidnara's plugin wrote into the harness's own files is searched as records of its own. The raw bytes there name no writer.",
    "Pi's link to the plugin is held to what the fixture made of it, and the package that it leads to is not searched.",
    "No session has a subagent, whose own session keeps what it reads of the harness's saved copy of a result (#2627).",
    `The scan does not see ${UNSEEN.join("; ")}.`,
];
