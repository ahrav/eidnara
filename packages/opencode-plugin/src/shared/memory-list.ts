/**
 * The list form of `/eidnara-memory-mark`, which OpenCode and Pi share: one page of the memories
 * stored for the project, each with the object id the command's other form takes. It only reads.
 * `memoryMarkAnswer` words the answers of that other form.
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
import { MAX_SHOWN_WORDS_CHARS, shownPersonName } from "./named-person";
import type { SidebarSnapshot } from "./rpc-types";

const MEMORY_LIST_TITLE = "Eidnara Memory";
export const MEMORY_LIST_UNAVAILABLE_TITLE = `${MEMORY_LIST_TITLE}: Unavailable`;

const DAEMON_MAY_READ_OFF =
    "The daemon may read memory as off for this project. Its log names your own configuration file at its start and at each change of whether that file turns memory off, and warns of a file that it could not read whole.";
const LIST_WORD = "list";
/** The rows of a page in both harnesses. OpenCode's dialog on a terminal of 24 lines shows the usual ids of this many at once, and of a page of five it cuts the last. */
export const MEMORY_LIST_PAGE_ROWS = 3;
const MAX_SHOWN_TEXT_CHARS = 90;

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
    /** Counted from 1. A page past the last one shows the last. */
    page: number;
    /** Search terms are lowercase and unique. Each term must occur in the memory's text or id, except when `listedNewest` resolves a lone id. */
    words: string[];
}

/** The bare command and `list [<page>|<words>]`; `undefined` for the command's other form. */
export function parseMemoryListArgs(raw: string): MemoryListRequest | undefined {
    const [first = "", ...rest] = raw.trim().toLowerCase().split(/\s+/);
    if (first !== "" && first !== LIST_WORD) return undefined;
    const [page = ""] = rest;
    if (rest.length === 1 && /^\d+$/.test(page)) return { page: Number(page), words: [] };
    return { page: 1, words: [...new Set(rest)] };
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

const OWNER_WORDS = { person: "yours", project: "the project's" } as const;

/**
 * Whom the row is kept for, by the form of its `scope_id`: the project, or the one person whose name the session's route
 * names, since the daemon serves no other person's. `undefined` for a row without a scope and for any other form.
 */
function keptFor(row: ReadRow): keyof typeof OWNER_WORDS | undefined {
    const scope = /^project:[0-9a-f]{64}(:principal:[0-9a-f]{64})?$/.exec(row.scope_id ?? "");
    if (scope === null) return undefined;
    return scope[1] === undefined ? "project" : "person";
}

/** A row that the user marked stale says that alone: what else keeps it out of the block no longer matters. */
function listedRow(
    row: ReadRow,
    result: KernelMemorySearchResult,
    isStale: boolean,
    keptForSearch: ReadonlySet<ReadRow>,
    /** Whether the session names a person, whose list says whom each row is kept for. */
    isNamed: boolean,
): string {
    const outside = keptForSearch.has(row)
        ? "not in block (written with the memory tool; a search finds it)"
        : "not in block";
    const state = [entersBlock(row) ? "block" : outside];
    const owner = isNamed ? keptFor(row) : undefined;
    if (owner !== undefined) state.push(OWNER_WORDS[owner]);
    if (isStale) state.unshift("stale");
    else if (result.source !== "anti_memory") {
        if (result.work?.state === "live") state.push("open work");
        if (result.work?.state === "ended") state.push("ended");
        if (result.changedBy) {
            state.push(result.changedBy.effect === "replaced" ? "replaced" : "no longer applies");
        }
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
 * The row of one memory that the user names, and the read that served it. It keeps no token: a newer one would carry the
 * agent's tool past a change that landed after the agent's own reading.
 */
async function readNamed(
    client: KernelClient,
    objectId: string,
    signal: AbortSignal | undefined,
): Promise<{ read: ReadPayload; row: ReadRow } | undefined> {
    const read = await client.read({
        surface: "explicit_search",
        gated: false,
        objectIds: [objectId],
        cacheTokens: false,
        ...(signal ? { signal } : {}),
    });
    if (!isAvailable(read)) return undefined;
    const row = read.rows.find((candidate) => candidate.object.object_id === objectId);
    return row && { read, row };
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
    const connection = client.connectionIdentity();
    const named = await readNamed(client, objectId, signal);
    if (named === undefined || !isServedMemoryDecisionRow(named.row, Date.now())) return undefined;
    const { read, row } = named;
    const isNamed = client.person() !== undefined;
    // As `readNamed`, the read of a contesting memory keeps no token.
    const quiet = { cacheTokens: false, ...(signal ? { signal } : {}) } as const;
    const result = memoryResultFromRow(row, 0, "exact");
    const stale = await readStaleMarks(client, [row], signal);
    const isStale = stale?.has(objectId) === true;
    const asOf = read.known_as_of;
    const results = isStale ? [] : [result];
    await resolveContests({ client, results, rows: read.rows, asOf, ...quiet });
    if (client.connectionIdentity() !== connection) return undefined;
    const keptForSearch = keptForSearchByTool(client, [row], stale);
    return listedRow(row, result, isStale, keptForSearch, isNamed);
}

/**
 * What a mark says of a memory that is kept for the project, in a session that names a person: the mark holds for each
 * session of the project. `undefined` for any other memory, for one that the read does not serve, and in a session that
 * names nobody, which sends no request. It is read ahead of the mark, since one that is taken out is served no more.
 */
export async function projectMemoryReach(
    client: KernelClient,
    objectId: string,
    signal?: AbortSignal,
): Promise<string | undefined> {
    if (client.person() === undefined) return undefined;
    const named = await readNamed(client, objectId, signal);
    // The read can have opened the route anew, under the name of now.
    const person = client.person();
    if (named === undefined || person === undefined || keptFor(named.row) !== "project")
        return undefined;
    return `This memory is kept for the project and not under the name "${shownPersonName(person)}": a mark on it holds for every session of this project, whatever name it has.`;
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
    reach,
    signal,
}: {
    client: KernelClient;
    outcome: MemoryMarkOutcome;
    args: MemoryMarkArgs;
    /** What {@link projectMemoryReach} read ahead of the mark. */
    reach: string | undefined;
    signal?: AbortSignal;
}): Promise<{ text: string; stored?: string }> {
    const isUnknownId =
        outcome.kind === "refused" &&
        outcome.step === "preview" &&
        // An earlier send of the mark can have been applied, which its own answer says.
        outcome.open === undefined &&
        stateKey(outcome.state) === "invalid:not_found";
    const newest = isUnknownId ? await listedNewest(client, args.objectId, signal) : undefined;
    if (newest === undefined) return { text: formatMemoryMarkOutcome(outcome, args, reach) };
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

/** The page as plain text, or the state's text for a store that cannot be read; `undefined` once cancelled. */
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
 * The rows come ahead of what explains them, so a view that cuts the end keeps every id. They are read
 * at the canonical tip, so a search index that lags does not hold them back.
 */
async function renderPage(input: MemoryListInput, read: ReadPayload): Promise<string | undefined> {
    const { client, request } = input;
    // As in `listedMemory`, the read of a contesting memory keeps no token.
    const lifetime = { cacheTokens: false, signal: input.signal } as const;
    // The person of the route that the rows were read on: a later question can open another.
    const person = client.person();
    const name = person && shownPersonName(person);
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
    const pages = Math.max(1, Math.ceil(ordered.length / MEMORY_LIST_PAGE_ROWS));
    const page = Math.min(Math.max(1, request.page), pages);
    const end = page * MEMORY_LIST_PAGE_ROWS;
    const shown = ordered.slice(end - MEMORY_LIST_PAGE_ROWS, end);
    const stale = await readStaleMarks(client, shown, input.signal);
    const listed = shown.map((row) => ({
        row,
        result: memoryResultFromRow(row, 0, "exact"),
        isStale: stale?.has(row.object.object_id) === true,
    }));
    const results = listed.filter(({ isStale }) => !isStale).map(({ result }) => result);
    const asOf = read.known_as_of;
    await resolveContests({ client, results, rows: read.rows, asOf, ...lifetime });
    if (input.signal?.aborted) return undefined;
    const keptForSearch = keptForSearchByTool(client, shown, stale);

    const kept = (owner: ReturnType<typeof keptFor>) =>
        found.filter((row) => keptFor(row) === owner).length;
    const command = `/${MEMORY_MARK_COMMAND}`;
    const memories = stored.length === 1 && !read.truncated ? "memory" : "memories";
    const count = `${stored.length}${read.truncated ? "+" : ""} ${memories} of ${project}`;
    const older = read.truncated ? " Older ones were not read." : "";
    const paged = request.words.length === 0;
    const first =
        pages > 1
            ? ` The first ${MEMORY_LIST_PAGE_ROWS} are listed; add a word to narrow them.`
            : "";
    const place = paged
        ? `${count}, page ${page} of ${pages}.${older}`
        : `${found.length} of ${count} with "${words}".${first}${older}`;
    const contested = results.some(
        (result) => result.source === "memory" && result.contestedBy?.excerpt !== undefined,
    );
    return [
        place,
        ...(name === undefined
            ? []
            : [
                  `This session reads as "${name}": ${kept("person")} of them are kept under that name, ${kept("project")} for the project.`,
              ]),
        "",
        ...listed.map(({ row, result, isStale }) =>
            listedRow(row, result, isStale, keptForSearch, name !== undefined),
        ),
        "",
        ...ownProjectLines(client.projectRoot, blockMemoryCount(stored)),
        ...(paged && page < pages ? ["Next page:", `${command} ${LIST_WORD} ${page + 1}`] : []),
        input.autoInject === false
            ? '"block": it can enter the block, but no session is given it now: memory.auto_inject.enabled was off when this plugin was loaded.'
            : '"block": the agent can be given it when your next session here starts, while memory.auto_inject.enabled is on.',
        ...(name === undefined
            ? []
            : [
                  `"yours": kept under the name "${name}", for the sessions of this project that name it. A mark changes it for them alone.`,
                  '"the project\'s": kept for every session of this project, whatever name it has. A mark changes it for all of them.',
              ]),
        ...(stale?.size
            ? [
                  name === undefined
                      ? '"stale": you marked it so. To have it back, state the rule again.'
                      : `"stale": it was marked so. To have it back, state the rule again: it is then kept under the name "${name}".`,
              ]
            : []),
        ...(stale === undefined ? ["Which of these are marked stale could not be read."] : []),
        ...(keptForSearch.size > 0
            ? [
                  "A memory written with the memory tool is kept for search. To have the rule in the block, state it yourself in a plain sentence (memory capture and the block must be on).",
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
    ].join("\n");
}
