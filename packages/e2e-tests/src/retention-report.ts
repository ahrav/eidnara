/** What a searched session showed, what of it is a fault, and the lines that a run prints of it. */

import { FORMS, type Scanned, UNSEEN } from "./retention-scan";

export const HARNESSES = ["Pi", "OpenCode"] as const;
export type Harness = (typeof HARNESSES)[number];

/** The points at which a session's directory is searched. */
export const POINTS = [
    "behind one turn",
    "behind a fold",
    "behind a stop",
    "behind a start",
    "behind the searches",
    "at the end",
] as const;
export type Point = (typeof POINTS)[number];

/** The values that are searched for, each with what a fault calls it. `retention-sessions.ts` says where each stands. */
const MARKERS = {
    answered: "the value",
    added: "the first answer's own value",
    repeated: "the value that a later answer repeats",
    later: "the later answer",
    summarized: "the value of the result alone",
    logged: "the value of the unlisted tool",
} as const;
export type Marker = keyof typeof MARKERS;

/** Where one search found a value, by whose file it is. */
export interface Places {
    /** In the data home, Eidnara's logs and the temporary directory, but for the harness's own files. */
    readonly product: Omit<Scanned, "exempt">;
    /** In what the harness keeps for itself: its transcript, its store, its log and what it saved of a long result. */
    readonly harness: readonly string[];
}

/** What the plugin's search tool is asked for: words of the stored memory, of the later answer and of the first one. */
export const WORDS = {
    memory: ["listens"],
    later: ["cobalt", "kettle", "pier"],
    first: ["vermilion", "lantern", "compass"],
} as const;

/** What the plugin's search tool answered. */
export interface Searched {
    /** Those of the words that stand in the memories that it gave. */
    readonly inMemories: readonly string[];
    /** Those that stand in the summaries that it gave. */
    readonly inSummaries: readonly string[];
    /** Whether it gave none at all. With an index it can bring another memory by its vector. */
    readonly isMiss: boolean;
    /** Whether it says that results are withheld. */
    readonly saysWithheld: boolean;
    /** How often it was asked before, and answered that a part was not read. */
    readonly refused: number;
}

export interface Shown {
    readonly harness: Harness;
    readonly isListed: boolean;
    readonly found: Readonly<Record<Point, Readonly<Record<Marker, Places>>>>;
    /** Whether the harness made a summary of its own when it was asked for one, behind all points but the last. */
    readonly isSummarized: boolean;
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
    /**
     * The search for words of the first answer alone, and one for all of `WORDS`. What the second gives of the memory and of
     * the later answer shows that it read the memories and the summaries, where it gives nothing of the first answer.
     */
    readonly searched: { readonly first: Searched; readonly every: Searched };
    /** How many results of a listed tool source capture had read and passed over by the first search, by the daemon's count. */
    readonly passedOver: number;
    /** Whether the history that the store has behind the fold says of the result that it was withheld. */
    readonly isHistoryMarked: boolean;
    /** The state of the search index at the end, where the run builds one. */
    readonly projection?: string;
}

/** The files that each harness keeps for itself, and Pi its transcript. Any other counts as the product's. */
const HARNESS_FILES: Record<Harness, RegExp> = {
    Pi: /^tmp\/pi-bash-[^/]+\.log$/,
    OpenCode:
        /^data\/opencode\/(opencode\.db(-wal|-shm)?|log\/opencode\.log|tool-output\/tool_[^/]+)$/,
};

/** Whether the file at a path below the session's directory is the harness's own. `transcript` is the path of Pi's session. */
export const exemptOf =
    (harness: Harness, transcript?: string) =>
    (path: string): boolean =>
        path === transcript || HARNESS_FILES[harness].test(path);

/** The places without what each run names anew: Pi's home, the name of its session and the index's directory. */
export function byOwner({ places, further, exempt }: Scanned): Places {
    const named = (place: string): string =>
        place
            .replace(/^tmp\/pi-e2e-[^/]+\//, "<pi>/")
            .replace(/^(<pi>\/\.pi\/agent\/sessions\/)[^/]+\/[^/]+\.jsonl: /, "$1<session>.jsonl: ")
            .replace(/\/(generations|search-families)\/[0-9a-f]{64}\//, "/$1/<index>/");
    return {
        product: { places: places.map(named), further: further.map(named) },
        harness: exempt.map(named),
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
/** The name of what the plugin asked a model, which is searched beside the files. */
export const ASKED = "what the plugin asked a model";
/** Where a text stands once the plugin has read it for memory, which takes it out of the queue. */
const READ = `${ASKED}: record: value`;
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
    // A stop writes the log back and removes it. The reading for memory is done ahead of the stop.
    "behind a stop": [...KEPT, IDENTITY, RESULT, FOLDED_RESULT, READ],
    "behind a start": [...KEPT, IDENTITY, RESULT, FOLDED_RESULT, READ],
    "behind the searches": [...KEPT, IDENTITY, RESULT, FOLDED_RESULT, READ],
    // A summary that the harness makes itself can take the place of the folds.
    "at the end": [...KEPT.filter((place) => !SEGMENTS.includes(place)), RESULT, READ],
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

/** Whether a session with the tool listed may keep the value at the point, since another text has it by then. */
function isKept(marker: Marker, point: Point): boolean {
    return ["repeated", "later", "logged"].includes(marker) && point !== "behind one turn";
}

/** A store's own pages. A text can stand there cut in two, so what of it is whole is told by the cells. */
const PAGES = /\.(?:db|sqlite)(?:-wal)?: bytes: /;

/** The places of the repeated value that are none of the later answer's: there it came from the result or the first answer. */
function apart({ repeated, later }: Readonly<Record<Marker, Places>>): string[] {
    const whole = all(later);
    return all(repeated).filter((place) => !PAGES.test(place) && !whole.includes(place));
}

const SEARCHES = {
    first: "the search for the first answer's words",
    every: "the search for words of a memory, the later answer and the first one",
} as const;

/** What of the session is not as it has to be, a line each. */
export function faultsOf(shown: Shown): string[] {
    const { isListed, isFirstAnswerQueued: isQueued, isNewestAnswerQueued: isNewest } = shown;
    const faults: string[] = [];
    const requires = (held: boolean, fault: string) => {
        if (!held) faults.push(fault);
    };
    const index = shown.projection === undefined ? [] : [INDEX];
    for (const point of POINTS) {
        const { answered, added } = shown.found[point];
        requires(
            answered.harness.some((place) => place.endsWith(": value")),
            `${point} the harness's own files hold no value`,
        );
        if (isListed) {
            for (const marker of Object.keys(MARKERS) as Marker[])
                if (!isKept(marker, point))
                    for (const place of all(shown.found[point][marker]))
                        faults.push(`${point} ${MARKERS[marker]} stands in ${place}`);
            if (isKept("repeated", point))
                for (const place of apart(shown.found[point]))
                    faults.push(
                        `${point} ${MARKERS.repeated} stands without that answer in ${place}`,
                    );
            continue;
        }
        for (const place of missing(answered, [...HELD[point], ...index]))
            faults.push(`${point} the control's value does not stand in ${place}`);
        // The next request is the first in which the daemon tags an answer, and the index has it from then on.
        for (const place of missing(
            added,
            point === "behind one turn" ? [QUEUE] : [TAGS, ...index],
        ))
            faults.push(`${point} the control lacks ${MARKERS.added} in ${place}`);
    }
    // The result holds the value as well. An object that came with the summary and is named by its digest holds the summary
    // alone, which shows that the scan sees it. Pi's own summary is no source.
    const ahead = all(shown.found["behind the searches"].summarized);
    const atEnd = all(shown.found["at the end"].summarized);
    const isOwn = (place: string) => {
        const object = place.replace(/: name: hex digest$/, "");
        return (
            object !== place && !ahead.includes(place) && atEnd.includes(`${object}: bytes: value`)
        );
    };
    const isAsked = !isListed && shown.isSummarized && shown.harness === "OpenCode";
    requires(
        !isAsked || atEnd.some(isOwn),
        "at the end the control has no source of the harness's own summary",
    );
    const isMore = "no leak: a text that has to be kept is missing";
    for (const marker of ["later", "logged"] as const)
        for (const place of missing(shown.found["behind a stop"][marker], [...KEPT, ...index]))
            faults.push(`${MARKERS[marker]} does not stand in ${place} (${isMore})`);
    const article = (is: boolean) => (is ? "a" : "no");
    requires(
        shown.passedOver > 0 === isListed,
        `behind one turn source capture had passed over ${shown.passedOver} results of a listed tool`,
    );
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
    // OpenCode makes a summary of its own whenever it is asked for one. A session without it shows nothing of #2361.
    requires(
        shown.harness !== "OpenCode" || shown.isSummarized,
        "the harness made no summary of its own",
    );
    const does = (is: boolean, what: string) => (is ? `says ${what}` : `does not say ${what}`);
    requires(
        shown.isHistoryMarked === isListed,
        `the stored history ${does(shown.isHistoryMarked, "that the output was withheld")}`,
    );
    for (const [which, search] of Object.entries(SEARCHES) as [keyof typeof SEARCHES, string][]) {
        const { inMemories, inSummaries, isMiss, saysWithheld } = shown.searched[which];
        const isHit = WORDS.first.some((word) => [...inMemories, ...inSummaries].includes(word));
        requires(isHit !== isListed, `${search} found ${article(isHit)} word of the first answer`);
        requires(
            saysWithheld === (isListed && isMiss),
            `${search} ${does(saysWithheld, "that results are withheld")}`,
        );
    }
    const { inMemories, inSummaries } = shown.searched.every;
    requires(
        WORDS.memory.every((word) => inMemories.includes(word)),
        `${SEARCHES.every} does not show that it read the memories`,
    );
    requires(
        WORDS.later.every((word) => inSummaries.includes(word)),
        `${SEARCHES.every} does not show that it read the summaries`,
    );
    return faults;
}

/** A figure of places, and beside it how many of them hold the text itself and not a digest of it. */
function figure(places: Places): string {
    const found = all(places);
    const whole = found.filter((place) => /: value( as [\w-]+)?$/.test(place)).length;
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
        const at = POINTS.map((point) => new Set(placesAt(shown.found[point].answered)));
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
    const added = POINTS.map((point) => all(shown.found[point].added).length).join(", ");
    const said = (is: boolean) => (is ? "said" : "not said");
    const hit = ({ inMemories, inSummaries, isMiss, refused }: Searched) => {
        const words = `${inMemories.length} words in its memories, ${inSummaries.length} in its summaries`;
        return `${isMiss ? "no result" : words}${refused ? `, asked again ${refused} times` : ""}`;
    };
    const summary = isSummarized
        ? "a value that the harness's own summary repeats"
        : "a value of the result alone, since the harness made no summary while Eidnara folds";
    const stopped = shown.found["behind a stop"];
    lines.push(
        `  ${MARKERS.added}: ${added} places of the product's at the points`,
        `  ${SEARCHES.every}: ${hit(searched.every)}`,
        `  ${SEARCHES.first}: ${hit(searched.first)}`,
        `  that an output was withheld: ${said(shown.isHistoryMarked)} by the stored history, and ${said(searched.first.saysWithheld)} by the second of those searches`,
        `  results of a listed tool that source capture had read and passed over by the first point: ${shown.passedOver}`,
        `  the model's answers in the capture queue: ${answers.queued} with a row at the end, ${answers.never} never; the newest one behind the stop: ${shown.isNewestAnswerQueued ? "a row" : "no row yet"}`,
        `  ${MARKERS.later}, whole: ${figure(stopped.later)}`,
        `  what a tool returned that is never listed: ${figure(stopped.logged)}`,
        `  ${summary}: ${figure(shown.found["at the end"].summarized)}`,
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
    `Each session is searched at these points: ${POINTS.map((point, n) => `${n + 1} ${point}`).join(", ")}.`,
    "The stop and the start are the daemon's. It runs at every point but the third and the last, and behind the harness's end.",
    "In a control session the capture queue holds the value at the first two points alone: the reading for memory waits until they are searched, and takes the text out.",
    "A later answer is kept as any text is. A summary that the harness itself makes is kept in a control session alone.",
    "What Eidnara's plugin wrote into the harness's own files is searched as records of its own, and what it asked a model as the model got it. The raw bytes there name no writer, so another record that it deleted or replaced is not seen.",
    "Of what a program printed the last is searched, 256 KiB of the daemon's. Harness and plugin print into one stream.",
    "Pi's link to the plugin is held to what the fixture made of it, and the package that it leads to is not searched.",
    "No session has a subagent, whose own session keeps what it reads of the harness's saved copy of a result (#2627).",
    "Nor does a session walk a command that a person runs with `!` in Pi, a tool that a script calls, a tool that the list names by a prefix, a list that cannot be read, a read of the harness's saved copy of a result, a fork, or a harness that is started again. Of these a run without a fault shows nothing: the daemon's own tests hold each but the fork (`crates/daemon/src/transient_tests.rs`), and no test holds the fork (#2424).",
    `The scan searches a name, a file's bytes, a cell and what a BLOB inflates to for these forms, a digest being of the value or of a text that a session names with it, and a SHA-256 where it names no other: ${FORMS.join("; ")}.`,
    `The scan does not see ${UNSEEN.join("; ")}.`,
];
