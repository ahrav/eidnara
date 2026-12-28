/**
 * The list form of `/eidnara-memory-mark`, which OpenCode and Pi share: one page of the memories
 * stored for the project, or all that one read gives, each with the object id the command's other
 * form takes. It only reads. `memoryMarkAnswer` words the answers of that other form.
 */

import { shownFilePath, shownPlainText } from "../config/schema/eidnara";
import { EIDNARA_MEMORY_SOURCE_ID } from "../tools/eidnara-memory/execute";
import {
    type KernelMemorySearchResult,
    memoryResultFromRow,
    resolveContests,
} from "../tools/eidnara-search/kernel-memory-search";
import { earlierVersionText, newestVersions } from "./earlier-version";
import {
    isAvailable,
    isMemoryDecisionRow,
    isServedMemoryDecisionRow,
    type KernelClient,
    type KernelMemorySnapshot,
    type ReadPayload,
    type ReadRow,
    readStaleMarks,
    renderToolStateText,
    stateKey,
    unavailable,
} from "./kernel-client";
import { ANTI_MEMORY_CATEGORY } from "./kernel-client/anti-memory";
import {
    commandLine,
    formatMemoryMarkOutcome,
    MEMORY_MARK_COMMAND,
    type MemoryMarkArgs,
    type MemoryMarkOutcome,
    markableId,
} from "./memory-mark-command";
import { memoryRoots, ownProjectLines } from "./memory-project";
import type { SidebarSnapshot } from "./rpc-types";

const MEMORY_LIST_TITLE = "Eidnara Memory";
export const MEMORY_LIST_UNAVAILABLE_TITLE = `${MEMORY_LIST_TITLE}: Unavailable`;

const DAEMON_MAY_READ_OFF =
    "The daemon may read memory as off for this project. Its log names your own configuration file at its start and at each change of whether that file turns memory off, and warns of a file that it could not read whole.";
const LIST_WORD = "list";
const ALL_WORD = "--all";
/** The rows of a page in both harnesses. OpenCode's dialog on a terminal of 24 lines shows the usual ids of this many at once, and of a page of five it cuts the last. */
export const MEMORY_LIST_PAGE_ROWS = 3;
/** All reads of what contests the rows of one answer together, and the question for their marks behind them. It is as long as the client gives a single read. */
const CONTESTS_DEADLINE_MS = 10_000;
const MAX_SHOWN_TEXT_CHARS = 90;
const MAX_SHOWN_WORDS_CHARS = 60;

/** The daemon's `POSITIVE_MEMORY_CATEGORIES`: the kinds of memory a `<project-memory>` block renders. */
export const BLOCK_CATEGORIES: ReadonlySet<string> = new Set([
    "PROJECT_RULES",
    "ARCHITECTURE",
    "CONSTRAINTS",
    "CONFIG_VALUES",
    "NAMING",
    "USER_DIRECTIVES",
    "USER_PREFERENCES",
    "CONFIG_DEFAULTS",
    "ARCHITECTURE_DECISIONS",
    "ENVIRONMENT",
    "WORKFLOW_RULES",
    "KNOWN_ISSUES",
]);

export interface MemoryListRequest {
    /** Counted from 1, or every row in one answer. The answer to a page past the last one says that it is not there. */
    page: number | "all";
    /** The word that was read as a page, as it was typed: `page` loses digits of a long one. */
    asked?: string;
    /** Search terms are lowercase and unique. Each term must occur in the memory's text or id, except when `listedNewest` resolves a lone id. */
    words: string[];
}

/** The bare command, `list [<page>|<words>]` and `list --all [<words>]`; `undefined` for the command's other form. Any other word that begins with `--` is looked for. */
export function parseMemoryListArgs(raw: string): MemoryListRequest | undefined {
    const [first = "", ...rest] = raw.trim().toLowerCase().split(/\s+/);
    if (first !== "" && first !== LIST_WORD) return undefined;
    const [page = ""] = rest;
    if (rest.length === 1 && /^\d+$/.test(page)) {
        return { page: Number(page), asked: page, words: [] };
    }
    const words = [...new Set(rest)].filter((word) => word !== ALL_WORD);
    return { page: rest.includes(ALL_WORD) ? "all" : 1, words };
}

/**
 * Whether the row can enter a `<project-memory>` block. The daemon chooses, within its token budget,
 * from the rows visible on `auto_inject`, which are the unlabeled ones of normal sensitivity, and
 * takes the kinds a block renders.
 */
function entersBlock(row: ReadRow): boolean {
    return (
        !row.labeled &&
        row.object.sensitivity === "normal" &&
        BLOCK_CATEGORIES.has(row.decision?.decision_kind ?? "")
    );
}

/**
 * Which of `rows` the memory tool wrote for the search alone. A captured memory that the tool revised keeps capture's
 * lineage, so it is none of them. A row in `stale` is left out, as the ranked search leaves it out. The set is empty where
 * `readStaleMarks` got no answer, and below a checkout's root, where a session of OpenCode searches the memories of
 * the checkout and not these.
 */
function keptForSearchByTool(
    client: KernelClient,
    rows: readonly ReadRow[],
    stale: ReadonlySet<string> | undefined,
): ReadonlySet<ReadRow> {
    const written = rows.filter(
        ({ labeled, object }) =>
            labeled &&
            object.source_id === EIDNARA_MEMORY_SOURCE_ID &&
            stale?.has(object.object_id) === false,
    );
    if (written.length === 0 || memoryRoots(client.projectRoot).checkout) return new Set();
    return new Set(written);
}

/** How many of `rows` are memories that the list calls "block". One that is marked stale is labeled, so it is none of them. */
export function blockMemoryCount(rows: readonly ReadRow[]): number {
    return rows.filter((row) => isMemoryDecisionRow(row) && entersBlock(row)).length;
}

/** Whether a new session begins with memories at all. The user's own file alone can turn that off. */
export function beginsWithMemories(config: object | undefined): boolean {
    const { memory } = (config ?? {}) as { memory?: { auto_inject?: { enabled?: boolean } } };
    return memory?.auto_inject?.enabled !== false;
}

/**
 * What a status counts of the `rows` of one read: those that the explicit search serves, how many of them are marked stale, and
 * how many of the rest cannot enter a block, which is each of them where no session begins with one. The room of a block can
 * leave out more.
 */
export function countMemories(
    { rows, markedStale }: Pick<KernelMemorySnapshot, "rows" | "markedStale">,
    nowMs: number,
    begins: boolean,
): Pick<SidebarSnapshot, "memoryCount" | "memoryBySearchAlone" | "memoryMarkedStale"> {
    // An expired anti-memory stays out, as in the list and the search.
    const served = rows.filter((row) => isServedMemoryDecisionRow(row, nowMs));
    const unmarked = served.filter((row) => !markedStale?.ids.has(row.object.object_id));
    const bySearchAlone = unmarked.filter((row) => !begins || !entersBlock(row)).length;
    const memoryMarkedStale = markedStale && {
        count: served.length - unmarked.length,
        atLeast: markedStale.atLeast,
    };
    return {
        memoryCount: served.length,
        ...(bySearchAlone > 0 ? { memoryBySearchAlone: bySearchAlone } : {}),
        ...(memoryMarkedStale === undefined ? {} : { memoryMarkedStale }),
    };
}

/** What a line of the list says of a row, and all that words are looked for in beside its id. */
function listedText(row: ReadRow): string {
    const summary = row.decision?.payload.summary ?? "";
    if (row.decision?.decision_kind !== ANTI_MEMORY_CATEGORY) return summary;
    const result = memoryResultFromRow(row, 0, "exact");
    return result.source === "anti_memory"
        ? `Rejected approach: ${result.rejectedStrategy}`
        : summary;
}

/** An id is found as the list prints it and as it is stored, which is how a search result shows it. */
function holdsWords(row: ReadRow, words: readonly string[]): boolean {
    const id = row.object.object_id;
    const text = `${id} ${markableId(id)} ${listedText(row)}`.toLowerCase();
    return words.every((word) => text.includes(word));
}

/** The words of a row whose memory a later message of the user's changed. The footer explains them. */
function laterWords(result: KernelMemorySearchResult): string[] {
    if (result.source === "anti_memory") return [];
    const change = result.changedBy?.effect === "replaced" ? "replaced" : "no longer applies";
    return [
        ...(result.work?.state === "ended" ? ["ended"] : []),
        ...(result.changedBy ? [change] : []),
    ];
}

/** A row that the user marked stale says that alone: what else keeps it out of the block no longer matters. */
function listedRow(
    row: ReadRow,
    result: KernelMemorySearchResult,
    isStale: boolean,
    keptForSearch: ReadonlySet<ReadRow>,
): string {
    const outside = keptForSearch.has(row)
        ? "not in block (written with the memory tool; a search finds it)"
        : "not in block";
    const state = [entersBlock(row) ? "block" : outside];
    if (isStale) state.unshift("stale");
    else if (result.source !== "anti_memory") {
        if (result.work?.state === "live") state.push("open work");
        state.push(...laterWords(result));
        // Without an excerpt the contesting memory could not be checked.
        if (result.contestedBy) {
            state.push(result.contestedBy.excerpt === undefined ? "may be contested" : "contested");
        }
    }
    const text = listedText(row).replace(/\s+/g, " ").trim();
    const shown = shownPlainText(text, MAX_SHOWN_TEXT_CHARS);
    return `- ${markableId(row.object.object_id)}\n  ${state.join(", ")}: ${shown}`;
}

/**
 * The named memory as the list shows it; `undefined` where the list's read serves no such memory, or fails, and where two
 * daemons can have answered. It waits for `readStaleMarks`, and where that gets no answer the row stands without its word.
 */
export async function listedMemory(
    client: KernelClient,
    objectId: string,
    signal?: AbortSignal,
): Promise<string | undefined> {
    // Neither read of the user's question keeps a token: a newer one would carry the agent's tool past a change that landed after the agent's own reading.
    const quiet = { cacheTokens: false, ...(signal ? { signal } : {}) } as const;
    const connection = client.connectionIdentity();
    const read = await client.read({
        surface: "explicit_search",
        gated: false,
        objectIds: [objectId],
        ...quiet,
    });
    if (!isAvailable(read)) return undefined;
    const row = read.rows.find((candidate) => candidate.object.object_id === objectId);
    if (row === undefined || !isServedMemoryDecisionRow(row, Date.now())) return undefined;
    const result = memoryResultFromRow(row, 0, "exact");
    const stale = await readStaleMarks(client, [row], signal);
    const isStale = stale?.has(objectId) === true;
    const asOf = read.known_as_of;
    const results = isStale ? [] : [result];
    await resolveContests({ client, results, rows: read.rows, asOf, ...quiet });
    if (client.connectionIdentity() !== connection) return undefined;
    return listedRow(row, result, isStale, keptForSearchByTool(client, [row], stale));
}

/** For the id of an earlier version, the sentence that names both ids and the newest version as the list shows it; `undefined` where the list's read serves no newest version. */
async function listedNewest(
    client: KernelClient,
    objectId: string,
    signal?: AbortSignal,
): Promise<{ newestId: string; sentence: string; listed: string } | undefined> {
    const connection = client.connectionIdentity();
    const newestId = (await newestVersions(client, [objectId], { signal })).get(objectId);
    if (newestId === undefined) return undefined;
    const listed = await listedMemory(client, newestId, signal);
    if (listed === undefined || client.connectionIdentity() !== connection) return undefined;
    return { newestId, sentence: earlierVersionText(objectId, newestId), listed };
}

/**
 * The answer to a user's mark. One that was refused because its id is an earlier version's names the newest version and
 * the line that marks it: the user confirms the id that they mark, so nothing is previewed or written under it here.
 *
 * `stored` is set where the answer names a newest version: it leaves that memory's text out, for a session that is
 * exported and shared.
 */
export async function memoryMarkAnswer({
    client,
    outcome,
    args,
    signal,
}: {
    client: KernelClient;
    outcome: MemoryMarkOutcome;
    args: MemoryMarkArgs;
    signal?: AbortSignal;
}): Promise<{ text: string; stored?: string }> {
    const isUnknownId =
        outcome.kind === "refused" &&
        outcome.step === "preview" &&
        // An earlier send of the mark can have been applied, which its own answer says.
        outcome.open === undefined &&
        stateKey(outcome.state) === "invalid:not_found";
    const newest = isUnknownId ? await listedNewest(client, args.objectId, signal) : undefined;
    if (newest === undefined) return { text: formatMemoryMarkOutcome(outcome, args) };
    const { newestId, sentence, listed } = newest;
    const head = `## ${MEMORY_LIST_TITLE}: Not Applied\n\n${sentence}`;
    const line = commandLine({ ...args, objectId: newestId });
    const rest = `Nothing was written. To mark the newest version, run:\n${line}`;
    return { text: `${head}\n${listed}\n\n${rest}`, stored: `${head}\n\n${rest}` };
}

interface MemoryListInput {
    client: KernelClient;
    projectRoot: string;
    request: MemoryListRequest;
    /** Says why no message is being read for memories, when none is. */
    memoryNotice?: string;
    /** The `memory.auto_inject.enabled` that the plugin loaded; on where it is left out. */
    autoInject?: boolean;
    /** Ends the list between and inside its reads: one for a session that is gone would open its route again. */
    signal?: AbortSignal;
}

/** A page, or a sentence that says why there is none, and the heading that tells the two apart. */
export interface MemoryList {
    title: string;
    text: string;
}

function unreadList(state: Parameters<typeof renderToolStateText>[0]): MemoryList {
    const text = `${renderToolStateText(state)} (${stateKey(state)})`;
    return { title: MEMORY_LIST_UNAVAILABLE_TITLE, text };
}

function missingPage(asked: string, pages: number): string {
    const shown = shownPlainText(asked, MAX_SHOWN_WORDS_CHARS);
    const existing = pages === 1 ? "is 1 page" : `are ${pages} pages`;
    return `No page ${shown}: there ${existing}. To list the memories that hold "${shown}", put \`${ALL_WORD}\` ahead of it.`;
}

/** The answer as plain text, or the state's text for a store that cannot be read; `undefined` once cancelled. */
export async function renderMemoryList(
    input: MemoryListInput,
    isAgain = false,
): Promise<MemoryList | undefined> {
    const connection = input.client.connectionIdentity();
    const read = await input.client.read({
        surface: "explicit_search",
        gated: false,
        cacheTokens: false,
        ...(input.signal ? { signal: input.signal } : {}),
    });
    if (input.signal?.aborted) return undefined;
    if (!isAvailable(read)) return unreadList(read.state);
    const text = await renderPage(input, read);
    if (text === undefined) return undefined;
    if (input.client.connectionIdentity() === connection) return { title: MEMORY_LIST_TITLE, text };
    // Another daemon can have answered a part of the page, so it is read once more, from the one that is there now.
    return isAgain ? unreadList(unavailable("snapshot_diverged")) : renderMemoryList(input, true);
}

/**
 * The rows come ahead of what explains them, so a view that cuts the end keeps every id of a page. They are read
 * at the canonical tip, so a search index that lags does not hold them back.
 */
async function renderPage(input: MemoryListInput, read: ReadPayload): Promise<string | undefined> {
    const { client, request } = input;
    // As in `listedMemory`, the read of a contesting memory keeps no token.
    const lifetime = { cacheTokens: false, signal: input.signal } as const;
    const now = Date.now();
    const stored = read.rows.filter((row) => isServedMemoryDecisionRow(row, now));
    const project = shownFilePath(input.projectRoot);
    const words = shownPlainText(request.words.join(" "), MAX_SHOWN_WORDS_CHARS);
    const found = stored.filter((row) => holdsWords(row, request.words));
    const [word, ...more] = request.words;
    if (found.length === 0 && word !== undefined && more.length === 0) {
        const newest = await listedNewest(client, word, input.signal);
        if (input.signal?.aborted) return undefined;
        if (newest !== undefined) return `${newest.sentence}\n${newest.listed}`;
    }
    if (found.length === 0 && read.truncated) {
        // The rows read are the newest of every kind, so an older memory may exist.
        const wanted = request.words.length === 0 ? "" : ` with "${words}"`;
        return `The newest rows of ${project} hold no memory${wanted}. Older rows were not read, so there may be one.`;
    }
    if (stored.length === 0) {
        return [
            `${project} has no memory to list. A rejected memory is not listed, and files that a session named are no part of this list.`,
            // A read of a route whose memory is off gives no row of any kind.
            ...(read.rows.length > 0 ? [] : [DAEMON_MAY_READ_OFF]),
            ...(input.memoryNotice === undefined ? [] : [input.memoryNotice]),
            'To store a rule, state it as a plain sentence in a message of its own, such as "From now on always run clippy." With memory.auto_capture on and a summarizer model configured and not turned off, that model can read it after the turn, and a rule it finds is normally listed here.',
        ].join("\n");
    }
    if (found.length === 0) {
        return `No memory of ${project} has "${words}". A rejected memory is not listed, and one that a correction replaced can be missing as well.`;
    }

    // The daemon serves the newest row first, and both halves keep that order.
    const ordered = [...found.filter(entersBlock), ...found.filter((row) => !entersBlock(row))];
    const { page: wanted } = request;
    const isAll = wanted === "all";
    const page = isAll ? 1 : Math.max(1, wanted);
    const pageRows = isAll ? ordered.length : MEMORY_LIST_PAGE_ROWS;
    const pages = Math.ceil(ordered.length / pageRows);
    const shown = ordered.slice((page - 1) * pageRows, page * pageRows);
    const stale = await readStaleMarks(client, shown, input.signal);
    const listed = shown.map((row) => ({
        row,
        result: memoryResultFromRow(row, 0, "exact"),
        isStale: stale?.has(row.object.object_id) === true,
    }));
    const results = listed.filter(({ isStale }) => !isStale).map(({ result }) => result);
    const asOf = read.known_as_of;
    const deadline = client.startDeadline(CONTESTS_DEADLINE_MS);
    await resolveContests({ client, results, rows: read.rows, asOf, deadline, ...lifetime });
    if (input.signal?.aborted) return undefined;
    const keptForSearch = keptForSearchByTool(client, shown, stale);

    const { checkout } = memoryRoots(client.projectRoot);
    const searched = checkout === undefined ? ", and `eidnara_search` returns them" : "";
    const command = `/${MEMORY_MARK_COMMAND}`;
    const memories = stored.length === 1 && !read.truncated ? "memory" : "memories";
    const count = `${stored.length}${read.truncated ? "+" : ""} ${memories} of ${project}`;
    const older = read.truncated ? " Older ones were not read." : "";
    const paged = request.words.length === 0;
    const first =
        pages > 1
            ? ` The first ${MEMORY_LIST_PAGE_ROWS} are listed; add a word to narrow them, or put \`${ALL_WORD}\` ahead of the words to list them all.`
            : "";
    const position = isAll || page > pages ? "" : `, page ${page} of ${pages}`;
    const place = paged
        ? `${count}${position}.${older}`
        : `${found.length} of ${count} with "${words}".${first}${older}`;
    const contested = results.some(
        (result) => result.source === "memory" && result.contestedBy?.excerpt !== undefined,
    );
    const changed = results.some((result) => laterWords(result).length > 0);
    return [
        place,
        "",
        ...listed.map(({ row, result, isStale }) => listedRow(row, result, isStale, keptForSearch)),
        ...(page > pages ? [missingPage(request.asked ?? String(page), pages)] : []),
        "",
        ...ownProjectLines(client.projectRoot, blockMemoryCount(stored)),
        // OpenCode's `run` takes a bare number for no text and fails, and a leading zero keeps it a word.
        ...(paged && page < pages ? ["Next page:", `${command} ${LIST_WORD} 0${page + 1}`] : []),
        input.autoInject === false
            ? '"block": it can enter the block, but no session is given it now: memory.auto_inject.enabled was off when this plugin was loaded.'
            : '"block": the agent can be given it when your next session here starts, while memory.auto_inject.enabled is on.',
        `The block holds up to \`memory.injection_budget_tokens\` (4,000 tokens by default); where more rules can enter than fit, some are left out, the older ones first as a rule${searched}.`,
        ...(stale?.size
            ? ['"stale": you marked it so. To have it back, state the rule again.']
            : []),
        ...(stale === undefined ? ["Which of these are marked stale could not be read."] : []),
        ...(keptForSearch.size > 0
            ? [
                  "A memory written with the memory tool is kept for search. To have the rule in the block, state it yourself in a plain sentence (memory capture and the block must be on).",
              ]
            : []),
        ...(changed
            ? [
                  '"replaced", "no longer applies", "ended": a later message of yours set it. To take it back, state the rule again.',
              ]
            : []),
        ...(contested
            ? [
                  '"contested": another stored statement says otherwise. To settle it, mark this one stale and state again what is right.',
              ]
            : []),
        "Find one by words of its text or by its id:",
        `${command} ${LIST_WORD} WORDS`,
        "Take one out of the block. You confirm it first, and it stays listed here:",
        `${command} mark_stale ID`,
        'Hide one from every list and every search. Its text stays in the store; the README\'s section "Erasing one memory" says how to take the text out:',
        `${command} explicit_reject ID`,
    ].join("\n");
}
