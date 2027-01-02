/**
 * The list form of `/eidnara-memory-mark`, which OpenCode and Pi share: one page of the memories
 * stored for the project, or all that one read gives, each with the object id the command's other
 * forms take. It only reads.
 * `readListedMemory` reads one memory by its id for a mark and for `show`, and `memoryMarkAnswer` words the answers of a mark.
 */

import { shownFilePath, shownPlainText, shownSentence } from "../config/schema/eidnara";
import { EIDNARA_MEMORY_SOURCE_ID } from "../tools/eidnara-memory/execute";
import {
    captureRecordOf,
    contestMemoryId,
    isPlainContestId,
    type KernelMemorySearchResult,
    type MemoryChange,
    memoryResultFromRow,
    resolveContests,
    typedStatementSeq,
} from "../tools/eidnara-search/kernel-memory-search";
import { earlierVersionText, newestVersions } from "./earlier-version";
import type { Deadline } from "./host-client";
import {
    isAvailable,
    isMemoryDecisionRow,
    isServedMemoryDecisionRow,
    type KernelClient,
    type KernelMemorySnapshot,
    type MemoryState,
    type ReadPayload,
    type ReadResult,
    type ReadRow,
    readStaleMarks,
    renderToolStateText,
    stateKey,
    unavailable,
} from "./kernel-client";
import { ANTI_MEMORY_CATEGORY } from "./kernel-client/anti-memory";
import {
    captureRefusalText,
    noticeBeside,
    saysCaptureOff,
    waitingMessagesText,
} from "./memory-capture";
import {
    commandLine,
    formatMemoryMarkOutcome,
    MEMORY_MARK_COMMAND,
    type MemoryMarkArgs,
    type MemoryMarkOutcome,
    markableId,
} from "./memory-mark-command";
import { folderNotice, memoryRoots, ownProjectLines } from "./memory-project";
import { keptFor, MAX_SHOWN_WORDS_CHARS, shownPersonName } from "./named-person";
import type { SidebarSnapshot } from "./rpc-types";

export const MEMORY_LIST_TITLE = "Eidnara Memory";
export const MEMORY_LIST_UNAVAILABLE_TITLE = `${MEMORY_LIST_TITLE}: Unavailable`;

const DAEMON_MAY_READ_OFF =
    "The daemon may read memory, or capture alone, as off for this project. That goes by the configuration that the daemon read for this project, which can be another than the one this session loaded. The project's operator may have archived it as well.";
/** Why a row that the memory tool wrote for the search is not in the block. */
const KEPT_FOR_SEARCH = "written with the memory tool; a search finds it";
/** The same for one that is kept for a person: no ranked search returns it, and one that reads the stored rows can. */
const KEPT_FOR_ONE =
    "written with the memory tool; the list and get show it, a ranked search does not";
/** Of a row that the memory tool wrote, why it is not in the block and what shows it. */
export const toolNoteWords = (row: ReadRow): string =>
    keptFor(row) === "person" ? KEPT_FOR_ONE : KEPT_FOR_SEARCH;
/** What follows "it can enter the block" where the plugin loaded `memory.auto_inject.enabled` as off. */
export const BLOCK_OFF =
    ", but no session is given it now: memory.auto_inject.enabled was off when this plugin was loaded.";
const BLOCK_OFF_LEGEND = `"block": it can enter the block${BLOCK_OFF}`;
const BLOCK_LEGEND =
    '"block": the agent can be given it when your next session here starts, while memory.auto_inject.enabled is on.';
const MARKS_UNREAD = "Which of these are marked stale or disputed could not be read.";
const LIST_WORD = "list";
const ALL_WORD = "--all";
/**
 * The rows of a page in both harnesses. OpenCode's dialog on a terminal of 24 lines shows the usual ids of this many at
 * once where nothing contests a row, and of a page of five it cuts the last. Under the line with a person's name the
 * third id comes with a scroll.
 */
export const MEMORY_LIST_PAGE_ROWS = 3;
/** All that is asked about the marks of the rows of one answer: which are stale, what contests them, and the marks of that. It is as long as the client gives a single read. */
const MARKS_DEADLINE_MS = 10_000;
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
    /** Counted from 1, or every row in one answer. The answer to a page past the last one says that it is not there. */
    page: number | "all";
    /** The word that was read as a page, as it was typed: `page` loses digits of a long one. */
    asked?: string;
    /** Search terms are lowercase and unique. Each term must occur in the memory's text or id, except when `listedNewest` resolves a lone id. */
    words: string[];
}

/** The bare command, `list [<page>|<words>]` and `list --all [<words>]`; `undefined` for the command's other forms. Any other word that begins with `--` is looked for. */
export function parseMemoryListArgs(raw: string): MemoryListRequest | undefined {
    const [first = "", ...rest] = raw.trim().split(/\s+/);
    if (first !== "" && first.toLowerCase() !== LIST_WORD) return undefined;
    const [page = ""] = rest;
    if (rest.length === 1 && /^\d+$/.test(page)) {
        return { page: Number(page), asked: page, words: [] };
    }
    const words = rest.filter((word) => word !== ALL_WORD).map((word) => word.toLowerCase());
    return { page: rest.includes(ALL_WORD) ? "all" : 1, words: [...new Set(words)] };
}

/**
 * Whether the row can enter a `<project-memory>` block. The daemon chooses, within its token budget,
 * from the rows visible on `auto_inject`, which are the unlabeled ones of normal sensitivity, and
 * takes the kinds a block renders.
 */
export function entersBlock(row: ReadRow): boolean {
    return (
        !row.labeled &&
        row.object.sensitivity === "normal" &&
        BLOCK_CATEGORIES.has(row.decision?.decision_kind ?? "")
    );
}

/** Whether the agent's search goes by the memories that are listed here. Below a checkout's root, where a session of OpenCode can start, it goes by the checkout. */
function isSearched(client: KernelClient): boolean {
    return memoryRoots(client.projectRoot).checkout === undefined;
}

/**
 * Which of `rows` the memory tool wrote and keeps out of the block, for the project's search or for one person. A
 * captured memory that the tool revised keeps capture's lineage, so it is none of them. A row in `stale` is left out,
 * as the ranked search leaves it out. The set is empty where `readStaleMarks` got no answer, and where the search
 * does not go by the listed memories.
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
    if (written.length === 0 || !isSearched(client)) return new Set();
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

/** The memories that the daemon found no room for in the block, and the snapshot that it fitted. */
interface BlockRoom {
    asOf: number;
    leftOut: ReadonlySet<string>;
}

/** What the list says of a row's place. The daemon names those that are `withoutRoom`. */
function placeOf(row: ReadRow, withoutRoom?: ReadonlySet<string>): string {
    if (!entersBlock(row)) return "not in block";
    return withoutRoom?.has(row.object.object_id) ? "no room in block" : "block";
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

/** An id is found as it is stored, as the list prints it, and as a search result shows it. */
function holdsWords(row: ReadRow, words: readonly string[]): boolean {
    const id = row.object.object_id;
    const text = `${id} ${markableId(id)} ${contestMemoryId(id)} ${listedText(row)}`.toLowerCase();
    return words.every((word) => text.includes(word));
}

const OWNER_WORDS = { person: "yours", project: "the project's" } as const;

/** What a `moot` record names replaced nothing, so that id is not printed. A caller can have written the record, so a replacing memory's id that is not plain is left out. */
function changedState({ effect, memory }: MemoryChange): string {
    if (effect === "moot") return "no longer applies";
    return memory !== undefined && isPlainContestId(memory)
        ? `replaced by ${markableId(memory)}`
        : "replaced";
}

/** The words of a row whose memory a later message of the user's changed. The footer explains them. */
function laterWords(result: KernelMemorySearchResult): string[] {
    if (result.source === "anti_memory") return [];
    return [
        ...(result.work?.state === "ended" ? ["ended"] : []),
        ...(result.changedBy ? [changedState(result.changedBy)] : []),
    ];
}

function laterLines(results: readonly KernelMemorySearchResult[], isNamed: boolean): string[] {
    if (!results.some((result) => laterWords(result).length > 0)) return [];
    return [
        `"replaced", "no longer applies", "ended": a later message ${isNamed ? "" : "of yours "}set it. To take it back, state the rule again.`,
    ];
}

/** How long the questions for the rules behind the late statements of one page may hold back rows that are read already. */
const LATER_RULE_DEADLINE_MS = 2_000;

/**
 * The id, as the list prints it, of the rule that stands where `row` is a statement that memory read late: one that the
 * user typed before that rule. The record names the rule as it was then, so its newest version is asked for where that
 * one is gone. A rule that this session's read does not serve is none, and so is one that is marked stale or disputed,
 * was replaced or ended, has no record of capture's, or was itself typed before another.
 */
async function laterRuleOf(
    client: KernelClient,
    row: ReadRow,
    rows: readonly ReadRow[],
    deadline: Deadline,
    signal: AbortSignal | undefined,
): Promise<string | undefined> {
    const named = row.labeled ? captureRecordOf(row)?.typed_before : undefined;
    if (typeof named !== "string" || !isPlainContestId(named)) return undefined;
    const served = async (id: string) =>
        rows.find(({ object }) => object.object_id === id) ??
        (await readMemoryRow(client, id, signal, { deadlineMs: deadline.remainingMs() })).row;
    let rule = await served(named);
    if (rule === undefined) {
        const asked = { signal, deadlineMs: deadline.remainingMs() };
        const newest = (await newestVersions(client, [named], asked)).get(named);
        rule = newest === undefined ? undefined : await served(newest);
    }
    if (rule === undefined || !isServedMemoryDecisionRow(rule, Date.now())) return undefined;
    const id = rule.object.object_id;
    const disputed = new Set<string>();
    const stale = await readStaleMarks(client, [rule], signal, deadline.remainingMs(), disputed);
    const result = memoryResultFromRow(rule, 0, "exact");
    const record = captureRecordOf(rule);
    const stands =
        stale?.has(id) === false &&
        !disputed.has(id) &&
        result.source === "memory" &&
        result.changedBy === undefined &&
        result.work?.state !== "ended" &&
        record !== undefined &&
        record.typed_before === undefined;
    return stands ? markableId(id) : undefined;
}

/** A row that the user marked stale says that alone: what else keeps it out of the block no longer matters. One that is disputed says so ahead of the rest. */
function listedRow(
    row: ReadRow,
    result: KernelMemorySearchResult,
    isStale: boolean,
    isDisputed: boolean,
    keptForSearch: ReadonlySet<ReadRow>,
    withoutRoom: ReadonlySet<string> | undefined,
    laterRule: string | undefined,
    /** Whether the session names a person, whose list says whom each row is kept for. */
    isNamed: boolean,
): string {
    const place = placeOf(row, withoutRoom);
    const state = [keptForSearch.has(row) ? `${place} (${toolNoteWords(row)})` : place];
    const owner = isNamed ? keptFor(row) : undefined;
    if (owner !== undefined) state.push(OWNER_WORDS[owner]);
    if (isDisputed) state.unshift("disputed");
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
    const shown = shownSentence(text, MAX_SHOWN_TEXT_CHARS);
    const late =
        laterRule === undefined
            ? ""
            : `\n  kept for search: typed before the rule ${laterRule} that stands`;
    return `- ${markableId(row.object.object_id)}\n  ${state.join(", ")}: ${shown}${late}`;
}

/** What the list says of a row: `listed` and, under a contested one, a line that names the statement that contests it. */
function withContest({ listed, result }: Pick<ListedMemory, "listed" | "result">): string {
    const line = contestLine(result);
    return line === undefined ? listed : `${listed}\n${line}`;
}

/** That line, where the contest was checked: the row then reads `contested`. */
function contestLine(result: KernelMemorySearchResult): string | undefined {
    const contest = result.source === "memory" ? result.contestedBy : undefined;
    if (contest?.excerpt === undefined) return undefined;
    // The excerpt is a JSON string, cut at 240 code points. Its quotation marks and the ellipsis of the cut are no neighbours that a joiner could join.
    const text = (JSON.parse(contest.excerpt) as string).replace(/["\\]/g, "\\$&");
    const [words, end] = contest.isCut ? [text.slice(0, -1), "…"] : [text, ""];
    const quote = `"${shownSentence(words, Number.POSITIVE_INFINITY)}${end}"`;
    return `  contested by ${markableId(contest.memory)}: ${quote}`;
}

function contestLegend(shown: readonly KernelMemorySearchResult[]): string[] {
    if (shown.every((result) => contestLine(result) === undefined)) return [];
    return [
        '"contested": another stored statement says otherwise; the row names it. To settle it, reject that statement, or mark this one stale and state again what is right. Where that statement is the agent\'s report of a project file such as AGENTS.md, your rule and the file disagree: if the file is wrong, change it and reject the report.',
    ];
}

/** A memory that the list's read serves, and its lines in the list. `show` words a contest itself, so `listed` holds no line for it. */
export interface ListedMemory {
    row: ReadRow;
    result: KernelMemorySearchResult;
    isStale: boolean;
    /** Whether the daemon holds it as disputed. Its answer does not say who disputes it (host wire protocol, section 7.12). */
    isDisputed: boolean;
    /** Whether the question for the marks got no answer. */
    unread: boolean;
    /** Whether {@link toolNoteWords} is said of it, a row of the memory tool. A statement read late is none. */
    keptForSearch: boolean;
    /** The id, as the list prints it, of the rule that stands where memory read this statement late. */
    laterRule: string | undefined;
    /** Whether `listed` goes by a fit of the block at the row's own snapshot. */
    isRoomTold: boolean;
    listed: string;
}

/** The named memory by one read of its id, as the list reads: `row` is absent where that read serves no such memory, or fails. */
export async function readMemoryRow(
    client: KernelClient,
    objectId: string,
    signal?: AbortSignal,
    /**
     * `now` is the time that a row's expiry is held against. `asOf` is the commit to read at, and the tip where it is left
     * out. A store whose tip is behind that commit is read at its tip: `read.known_as_of` says which.
     */
    {
        deadlineMs,
        now = Date.now(),
        asOf,
    }: { deadlineMs?: number; now?: number; asOf?: number } = {},
): Promise<{ read: ReadResult; row?: ReadRow }> {
    // No read of the user's question keeps a token: a newer one would carry the agent's tool past a change that landed after the agent's own reading.
    const quiet = { cacheTokens: false, signal, deadlineMs } as const;
    const read = await client.read({
        surface: "explicit_search",
        gated: false,
        objectIds: [objectId],
        ...(asOf === undefined ? {} : { asOf }),
        ...quiet,
    });
    if (!isAvailable(read)) return { read };
    const row = read.rows.find((candidate) => candidate.object.object_id === objectId);
    return row && isServedMemoryDecisionRow(row, now) ? { read, row } : { read };
}

/**
 * The named memory as the list shows it, but for the line that `withContest` adds, and its row. `memory` is absent where there is no row, which `state` tells from a
 * read that failed, and where two daemons can have answered. It waits for `readStaleMarks`, and where that gets no answer
 * the row stands without its word.
 */
export async function readListedMemory(
    client: KernelClient,
    objectId: string,
    signal?: AbortSignal,
    room?: BlockRoom,
): Promise<{ state: MemoryState; memory?: ListedMemory }> {
    const connection = client.connectionIdentity();
    const { read, row } = await readMemoryRow(client, objectId, signal);
    const { state } = read;
    if (!isAvailable(read) || row === undefined) return { state };
    const result = memoryResultFromRow(row, 0, "exact");
    const disputed = new Set<string>();
    const stale = await readStaleMarks(client, [row], signal, undefined, disputed);
    const isStale = stale?.has(objectId) === true;
    const asOf = read.known_as_of;
    const results = isStale ? [] : [result];
    const lifetime = { cacheTokens: false, signal } as const;
    await resolveContests({ client, results, rows: read.rows, asOf, ...lifetime });
    // Without the marks the row can be one that the user marked stale, which says that alone.
    const deadline = client.startDeadline(LATER_RULE_DEADLINE_MS);
    const isCurrent = stale?.has(objectId) === false;
    const laterRule = isCurrent
        ? await laterRuleOf(client, row, read.rows, deadline, signal)
        : undefined;
    if (client.connectionIdentity() !== connection) return { state };
    const kept = keptForSearchByTool(client, [row], stale);
    // Of another snapshot the fit can say what is not so of this row.
    const withoutRoom = room?.asOf === asOf ? room.leftOut : undefined;
    const listed = listedRow(
        row,
        result,
        isStale,
        disputed.has(objectId),
        kept,
        withoutRoom,
        laterRule,
        client.person() !== undefined,
    );
    const isRoomTold = withoutRoom !== undefined;
    const marks = {
        isStale,
        isDisputed: disputed.has(objectId),
        unread: stale === undefined,
        isRoomTold,
        laterRule,
    };
    return { state, memory: { row, result, ...marks, keptForSearch: kept.has(row), listed } };
}

/**
 * What a mark says of a memory that is kept for the project, in a session that names a person: the mark holds for each
 * session of the project. `undefined` for any other memory, for one that the read does not serve, and in a session that
 * names nobody, which sends no request. It is read ahead of the mark, since one that is taken out is served no more. The
 * list leaves out a memory that has expired, and a mark still changes it, so its expiry is not asked about.
 */
export async function projectMemoryReach(
    client: KernelClient,
    objectId: string,
    signal?: AbortSignal,
): Promise<string | undefined> {
    if (client.person() === undefined) return undefined;
    const { row } = await readMemoryRow(client.forUserList(), objectId, signal, { now: 0 });
    // The read can have opened the route anew, under the name of now.
    const person = client.person();
    if (row === undefined || person === undefined || keptFor(row) !== "project") return undefined;
    return `This memory is kept for the project and not under the name "${shownPersonName(person)}": a mark on it holds for every session of this project, whatever name it has.`;
}

/** The memory that a mark's question names, as a page of the list writes it, if its read serves it, with no word on the block's room, which it does not ask. */
export async function listedMemory(
    client: KernelClient,
    objectId: string,
    signal?: AbortSignal,
): Promise<string | undefined> {
    const { memory } = await readListedMemory(client.forUserList(), objectId, signal);
    return memory && withContest(memory);
}

/** For the id of an earlier version, the sentence that names both ids and the newest version as `readListedMemory` has it; `undefined` where the list's read serves no newest version. */
export async function listedNewest(
    client: KernelClient,
    objectId: string,
    signal?: AbortSignal,
    room?: BlockRoom,
): Promise<(ListedMemory & { newestId: string; sentence: string }) | undefined> {
    const connection = client.connectionIdentity();
    const newestId = (await newestVersions(client, [objectId], { signal })).get(objectId);
    if (newestId === undefined) return undefined;
    const { memory } = await readListedMemory(client, newestId, signal, room);
    if (memory === undefined || client.connectionIdentity() !== connection) return undefined;
    return { ...memory, newestId, sentence: earlierVersionText(objectId, newestId) };
}

/**
 * Whether a person's typed statement, `newest`, replaced the memory `objectId`. Where capture wrote the statement anew,
 * that id can be the statement's own, so a read as of the commit ahead of the statement has to serve the memory. It
 * serves no id from further back in the chain. Without its answer nothing is known to be replaced. `undefined` where the
 * store's tip lies behind the commit of `newest`, as that of a store that was put back does until it has grown again.
 */
async function isReplaced(
    client: KernelClient,
    objectId: string,
    newest: ReadRow,
    signal?: AbortSignal,
): Promise<boolean | undefined> {
    const seq = typedStatementSeq(newest);
    if (seq === undefined) return false;
    if (seq === newest.object.created_commit_seq) return true;
    const { read, row } = await readMemoryRow(client, objectId, signal, { now: 0, asOf: seq - 1 });
    if (!isAvailable(read)) return false;
    if (read.tip < newest.object.created_commit_seq) return undefined;
    return read.known_as_of === seq - 1 && row !== undefined;
}

/**
 * The answer to a user's mark. One that was refused because its id is an earlier version's names the newest version and
 * the line that marks it: the user confirms the id that they mark, so nothing is previewed or written under it here.
 * Where that version is known to be a person's later statement, the answer says that the old id needs no mark, since the
 * line would take that statement out.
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
    const reader = client.connectionIdentity();
    const newest = isUnknownId ? await listedNewest(client, args.objectId, signal) : undefined;
    const replaced = newest && (await isReplaced(client, args.objectId, newest.row, signal));
    // A row that one reader or store served is not shown behind the answer of another.
    if (newest === undefined || replaced === undefined || client.connectionIdentity() !== reader)
        return { text: formatMemoryMarkOutcome(outcome, args) };
    const { newestId } = newest;
    const [sentence, purpose] = replaced
        ? [
              `${args.objectId} was replaced by a later statement, ${markableId(newestId)}. No new session is given the old one, so it needs no mark.`,
              "take the later statement out as well",
          ]
        : [newest.sentence, "mark the newest version"];
    const listed = withContest(newest);
    const head = `## ${MEMORY_LIST_TITLE}: Not Applied\n\n${sentence}`;
    const line = commandLine({ ...args, objectId: newestId });
    const rest = `Nothing was written. To ${purpose}, run:\n${line}`;
    return { text: `${head}\n${listed}\n\n${rest}`, stored: `${head}\n\n${rest}` };
}

interface MemoryListInput {
    client: KernelClient;
    projectRoot: string;
    /** The session's directory. Where it lies below a checkout's root, the list says ahead of all else whose memory it is. */
    directory?: string;
    request: MemoryListRequest;
    /** Says why no message is being read for memories, when none is. */
    memoryNotice?: string;
    /** Whether this process hands in what is said in the session, as its status has it. */
    offersCapture?: boolean;
    /**
     * Reads `session.status` on the session's route, for how many messages wait. Only an empty list asks, and a read that
     * fails says nothing. The caller bounds its time, ends it with `signal` and sends no `looks`, which can write.
     */
    readStatus?: () => Promise<unknown>;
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

/** The answer to words that no memory of the project has. */
export function noMemoryText(projectRoot: string, words: string): string {
    return `No memory of ${shownFilePath(projectRoot)} has "${shownPlainText(words, MAX_SHOWN_WORDS_CHARS)}". A rejected memory is not listed, and one that a correction replaced can be missing as well.`;
}

export function unreadList(state: Parameters<typeof renderToolStateText>[0]): MemoryList {
    const text = `${renderToolStateText(state)} (${stateKey(state)})`;
    return { title: MEMORY_LIST_UNAVAILABLE_TITLE, text };
}

function missingPage(asked: string, pages: number): string {
    const existing = pages === 1 ? "is 1 page" : `are ${pages} pages`;
    return `No page ${asked}: there ${existing}. To list the memories that hold "${asked}", add \`${ALL_WORD}\` to it.`;
}

/** The first line where the plugin reads memory as off. `count` is the number of rows that stand behind it. */
function memoryOffLine(cause: string, count: number): string {
    const memories = count === 1 ? "memory listed here is" : "memories listed here are";
    const given = count === 0 ? "" : ` The ${count} ${memories} given to no session.`;
    return `Memory is off for this project: ${cause}.${given}`;
}

/** The answer as plain text, or the state's text for a store that cannot be read; `undefined` once cancelled. */
export async function renderMemoryList(
    { client, ...asked }: MemoryListInput,
    isAgain = false,
): Promise<MemoryList | undefined> {
    const cause = client.memoryOffCause;
    // The session's status is no call of the list there, and capture, which it tells of, is off as well.
    const readStatus = cause === undefined ? asked.readStatus : undefined;
    const input = { ...asked, readStatus, client: client.forUserList() };
    const connection = input.client.connectionIdentity();
    const read = await input.client.read({
        surface: "explicit_search",
        gated: false,
        cacheTokens: false,
        // The daemon goes by the files as they are now, which can have changed since the plugin loaded them.
        blockRoom: true,
        ...(input.signal ? { signal: input.signal } : {}),
    });
    if (input.signal?.aborted) return undefined;
    if (!isAvailable(read)) return unreadList(read.state);
    const page = await renderPage(input, read);
    if (page === undefined) return undefined;
    const { text: body, shown } = typeof page === "string" ? { text: page, shown: 0 } : page;
    const folder = input.directory && folderNotice(input.directory, input.projectRoot);
    const said = folder ? `${folder}\n${body}` : body;
    const text = cause === undefined ? said : `${memoryOffLine(cause, shown)}\n${said}`;
    if (input.client.connectionIdentity() === connection) return { title: MEMORY_LIST_TITLE, text };
    // Another daemon can have answered a part of the page, so it is read once more, from the one that is there now.
    return isAgain ? unreadList(unavailable("snapshot_diverged")) : renderMemoryList(input, true);
}

/**
 * The rows come ahead of what explains them, so a view that cuts the end keeps every id of a page. They are read
 * at the canonical tip, so a search index that lags does not hold them back. A page that lists rows says how
 * many it `shown`, for the line that stands ahead of it where memory is off; a text alone lists none there.
 */
async function renderPage(
    input: MemoryListInput,
    read: ReadPayload,
): Promise<string | { text: string; shown: number } | undefined> {
    const { client, request } = input;
    const isOff = client.memoryOffCause !== undefined;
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
    const leftOut = read.block_left_out;
    const withoutRoom = new Set(leftOut);
    // The ranked search shows a memory that is kept for a person to nobody.
    const searched = isSearched(client) && name === undefined;
    const findsNoRoom = (row: ReadRow) => placeOf(row, withoutRoom) === "no room in block";
    // What explains the room of the rows that are shown.
    const roomLines = (rows: readonly ReadRow[], isTold = leftOut !== undefined) => [
        ...(!isTold && !isOff && rows.some(entersBlock)
            ? ["Whether each of these finds room in the block cannot be told now."]
            : []),
        // Where memory is off nothing that is stated again is stored, so the legend goes with its advice. The row keeps its word.
        ...(isTold && !isOff && rows.some(findsNoRoom)
            ? [
                  `"no room in block": it can enter the block and finds no room there, so your next session here starts without it${searched ? " and the agent has to search for it" : ""}. Open work has a quarter of the block at most. To make room, mark one stale that you no longer need, or set a larger memory.injection_budget_tokens, 20000 at most, in your own configuration file. ` +
                      (name === undefined
                          ? "To shorten a long rule, mark it stale first and then state it in fewer words: what memory still holds is not stored a second time."
                          : "To shorten a long rule of yours, mark it stale first and then state it in fewer words: what memory still holds under your name is not stored a second time. A rule of the project that you mark stale leaves the block of every session, and what you state then is kept under the name of the session that captures it, or for the project where it has none."),
              ]
            : []),
    ];
    // Under a page that counts whose each memory is, the name stands with the counts.
    const reader = name === undefined ? [] : [`This session reads as "${name}".`];
    const wayBack =
        name === undefined
            ? "To have it back, state the rule again."
            : "To have it back, state the rule again in a session that is captured: it is then kept under that session's name, or for the project where it has none.";
    const disputedWord = '"disputed": the daemon holds it as disputed.';
    const [word, ...more] = request.words;
    if (found.length === 0 && word !== undefined && more.length === 0) {
        const room = leftOut && { asOf: read.known_as_of, leftOut: withoutRoom };
        const newest = await listedNewest(client, word, input.signal, room);
        if (input.signal?.aborted) return undefined;
        if (newest !== undefined)
            return [
                newest.sentence,
                withContest(newest),
                ...roomLines([newest.row], newest.isRoomTold),
                // Where nothing that is typed is captured, a rule stated again is not stored.
                ...(newest.isDisputed
                    ? [input.offersCapture === false ? disputedWord : `${disputedWord} ${wayBack}`]
                    : []),
                ...(newest.unread ? [MARKS_UNREAD] : []),
                ...(newest.isStale ? [] : laterLines([newest.result], name !== undefined)),
                ...contestLegend([newest.result]),
            ].join("\n");
    }
    if (found.length === 0 && read.truncated) {
        // The rows read are the newest of every kind, so an older memory may exist.
        const wanted = request.words.length === 0 ? "" : ` with "${words}"`;
        return [
            `The newest rows of ${project} hold no memory${wanted}. Older rows were not read, so there may be one.`,
            ...reader,
        ].join("\n");
    }
    if (stored.length === 0) {
        const status = await input.readStatus?.().catch(() => undefined);
        const waiting = waitingMessagesText(status);
        const notice = noticeBeside(status, input.memoryNotice);
        if (input.signal?.aborted) return undefined;
        // A read of a route whose memory is off gives no row of any kind, as an empty store does, and stands at no snapshot
        // and tells no room. So does a store with nothing in it yet where the block is off, of which this says nothing. The
        // status goes over a route of its own, which can have been opened under another word.
        // The first holds but for the user's own list of a plugin that reads memory as off too, which the daemon answers with the stored rows.
        const isRouteOff =
            read.known_as_of === 0 && leftOut === undefined && input.autoInject !== false;
        // A status without a look says `off`, `refused` or nothing, so the list speaks of it where it says the first, or where there is none.
        const mayBeOff = isRouteOff || status === undefined || saysCaptureOff(status);
        const first =
            waiting === undefined
                ? "has no memory to list."
                : `has no memory to list yet: ${waiting}. /eidnara-status says why.`;
        return [
            `${project} ${first} A rejected memory is not listed, and files that a session named are no part of this list. Rules in your harness's rule file, such as AGENTS.md, are not memories and are not listed here.`,
            // Not in the list of a plugin that reads memory as off too, whose first line names the file.
            ...(!isOff && mayBeOff && read.rows.length === 0 ? [DAEMON_MAY_READ_OFF] : []),
            ...(notice === undefined ? [] : [notice]),
            // A rule that is stated in a refused session is not queued, so it is told that in the place of how to store one.
            captureRefusalText(status, input.offersCapture === true) ??
                'To store a rule, state it as a plain sentence in a message of its own, such as "From now on always run clippy." With memory.auto_capture on and a summarizer model configured and not turned off, that model can read it after the turn, and a rule it finds is normally listed here.',
            ...reader,
        ].join("\n");
    }
    if (found.length === 0)
        return [noMemoryText(input.projectRoot, request.words.join(" ")), ...reader].join("\n");

    // The daemon serves the newest row first, and each part keeps that order.
    const ordered = ["block", "no room in block", "not in block"].flatMap((place) =>
        found.filter((row) => placeOf(row, withoutRoom) === place),
    );
    const { page: wanted } = request;
    const isAll = wanted === "all";
    const page = isAll ? 1 : Math.max(1, wanted);
    const pageRows = isAll ? ordered.length : MEMORY_LIST_PAGE_ROWS;
    const pages = Math.ceil(ordered.length / pageRows);
    const shown = ordered.slice((page - 1) * pageRows, page * pageRows);
    const forMarks = client.startDeadline(MARKS_DEADLINE_MS);
    const disputed = new Set<string>();
    const stale = await readStaleMarks(client, shown, input.signal, undefined, disputed);
    // The answers on a part of the rows say nothing where the rest is not known.
    if (stale === undefined) disputed.clear();
    const listed = shown.map((row) => ({
        row,
        result: memoryResultFromRow(row, 0, "exact"),
        isStale: stale?.has(row.object.object_id) === true,
    }));
    const results = listed.filter(({ isStale }) => !isStale).map(({ result }) => result);
    const asOf = read.known_as_of;
    const contests = { client, results, rows: read.rows, asOf, deadline: forMarks };
    await resolveContests({ ...contests, ...lifetime });
    if (input.signal?.aborted) return undefined;
    const laterRules = new Map<ReadRow, string | undefined>();
    const deadline = client.startDeadline(LATER_RULE_DEADLINE_MS);
    for (const { row } of listed) {
        if (stale?.has(row.object.object_id) !== false) continue;
        laterRules.set(row, await laterRuleOf(client, row, read.rows, deadline, input.signal));
        if (input.signal?.aborted) return undefined;
    }
    const keptForSearch = keptForSearchByTool(client, shown, stale);

    const kept = (owner: ReturnType<typeof keptFor>) =>
        found.filter((row) => keptFor(row) === owner).length;
    const command = `/${MEMORY_MARK_COMMAND}`;
    const memories = stored.length === 1 && !read.truncated ? "memory" : "memories";
    const total = `${stored.length}${read.truncated ? "+" : ""}`;
    const count = `${total} ${memories} of ${project}`;
    const older = read.truncated ? " Older ones were not read." : "";
    const left = stored.filter(findsNoRoom).length;
    const some = stored.length > 1 ? `${left} of the ${total}` : "It";
    const room = left > 0 ? ` ${some} ${left === 1 ? "finds" : "find"} no room in the block.` : "";
    const paged = request.words.length === 0;
    const first =
        pages > 1
            ? ` The first ${MEMORY_LIST_PAGE_ROWS} are listed; add a word to narrow them, or add \`${ALL_WORD}\` to the words to list them all.`
            : "";
    const position = isAll || page > pages ? "" : `, page ${page} of ${pages}`;
    const place = paged
        ? `${count}${position}.${room}${older}`
        : `${found.length} of ${count} with "${words}".${first}${room}${older}`;
    const text = [
        place,
        ...(name === undefined
            ? []
            : [
                  `This session reads as "${name}": ${kept("person")} of them are kept under that name, ${kept("project")} for the project.`,
              ]),
        "",
        ...listed.map(({ row, result, isStale }) =>
            withContest({
                listed: listedRow(
                    row,
                    result,
                    isStale,
                    disputed.has(row.object.object_id),
                    keptForSearch,
                    withoutRoom,
                    laterRules.get(row),
                    name !== undefined,
                ),
                result,
            }),
        ),
        ...(page > pages ? [missingPage(request.asked ?? String(page), pages)] : []),
        "",
        ...ownProjectLines(client.projectRoot, isOff ? 0 : blockMemoryCount(stored)),
        // OpenCode's `run` takes a bare number behind `--` for no text and fails, and a leading zero keeps it a word.
        ...(paged && page < pages ? ["Next page:", `${command} ${LIST_WORD} 0${page + 1}`] : []),
        // Where memory is off no session is given one, which the list's first line says.
        ...(isOff ? [] : [input.autoInject === false ? BLOCK_OFF_LEGEND : BLOCK_LEGEND]),
        // The legend for "no room in block" names the setting too, so where it stands the budget is said once.
        ...(isOff || shown.some(findsNoRoom)
            ? []
            : [
                  `The block holds up to \`memory.injection_budget_tokens\` (4,000 tokens by default); where more rules can enter than fit, some are left out, the older ones first as a rule${searched ? ", and `eidnara_search` returns them" : ""}.`,
              ]),
        ...roomLines(shown),
        ...(name === undefined
            ? []
            : [
                  `"yours": kept under the name "${name}", for the sessions of this project that name it. A mark changes it for them alone.`,
                  '"the project\'s": kept for every session of this project, whatever name it has. A mark changes it for all of them.',
              ]),
        ...(stale?.size
            ? [
                  `"stale": ${name === undefined ? "you marked it so" : "it was marked so"}. ${wayBack}`,
              ]
            : []),
        ...(disputed.size > 0 ? [`${disputedWord} ${wayBack}`] : []),
        ...(stale === undefined ? [MARKS_UNREAD] : []),
        ...(keptForSearch.size > 0
            ? [
                  `A memory written with the memory tool is ${name === undefined ? "kept for search" : "not in the block"}. To have the rule in the block, state it yourself in a plain sentence (memory capture and the block must be on).`,
              ]
            : []),
        // Where memory is off nothing that is stated again is stored.
        ...(isOff ? [] : laterLines(results, name !== undefined)),
        ...contestLegend(results),
        "Find one by words of its text or by its id:",
        `${command} ${LIST_WORD} WORDS`,
        "Take one out of the block. You confirm it first, and it stays listed here:",
        `${command} mark_stale ID`,
        'Hide one from every list and every search. Its text stays in the store; the README\'s section "Erasing one memory" says how to take the text out:',
        `${command} explicit_reject ID`,
    ].join("\n");
    return { text, shown: shown.length };
}
