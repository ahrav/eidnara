/**
 * The list form of `/eidnara-memory-mark`, which OpenCode and Pi share: one page of the memories
 * stored for the project, each with the object id the command's other form takes. It only reads.
 */

import { shownFilePath, shownPlainText } from "../config/schema/eidnara";
import {
    type KernelMemorySearchResult,
    memoryResultFromRow,
    resolveContests,
} from "../tools/eidnara-search/kernel-memory-search";
import {
    isAvailable,
    isServedMemoryDecisionRow,
    type KernelClient,
    type ReadPayload,
    type ReadRow,
    renderToolStateText,
    stateKey,
} from "./kernel-client";
import { ANTI_MEMORY_CATEGORY } from "./kernel-client/anti-memory";
import { MEMORY_MARK_COMMAND, markableId } from "./memory-mark-command";

const MEMORY_LIST_TITLE = "Eidnara Memory";
export const MEMORY_LIST_UNAVAILABLE_TITLE = `${MEMORY_LIST_TITLE}: Unavailable`;

const LIST_WORD = "list";
const PAGE_ROWS = 5;
const MAX_SHOWN_TEXT_CHARS = 90;
const MAX_SHOWN_WORDS_CHARS = 60;
const MAX_SHOWN_NAME_CHARS = 60;

/**
 * The term behind the project's in the scope id of a row that one principal alone reads (`docs/host-wire-protocol.md`,
 * Section 7.2). A route is served such rows for its own principal alone, beside the rows of the project.
 */
const PRINCIPAL_TERM = ":principal:";

/** Whether the row is kept for the session's name alone, and not for every session of the project. */
function keptUnderName(row: ReadRow): boolean {
    return row.scope_id?.includes(PRINCIPAL_TERM) === true;
}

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
    /** In lower case and each once; a listed memory holds every one of them in its text or its id. */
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

function listedRow(row: ReadRow, result: KernelMemorySearchResult, named: boolean): string {
    const state = [entersBlock(row) ? "block" : "not in block"];
    if (named) state.push(keptUnderName(row) ? "yours" : "the project's");
    if (result.source !== "anti_memory") {
        if (result.work?.state === "live") state.push("open work");
        if (result.work?.state === "ended") state.push("ended");
        if (result.changedBy) {
            state.push(result.changedBy.effect === "replaced" ? "replaced" : "no longer applies");
        }
        // Without an excerpt the contesting memory could not be read, so it may be gone.
        if (result.contestedBy) {
            state.push(result.contestedBy.excerpt === undefined ? "may be contested" : "contested");
        }
    }
    const text = listedText(row).replace(/\s+/g, " ").trim();
    const shown = shownPlainText(text, MAX_SHOWN_TEXT_CHARS);
    return `- ${markableId(row.object.object_id)}\n  ${state.join(", ")}: ${shown}`;
}

/**
 * What a mark says of a memory that is kept for the project, in a session that names a person: the mark holds for
 * every session of the project, and the list's line on `the project's` rows says the same. `undefined` for a memory
 * kept under the name, for one that the read does not serve, and in a session under no name, which asks nothing.
 */
export async function projectMemoryReach(input: {
    client: KernelClient;
    objectId: string;
    principal: string | undefined;
    signal?: AbortSignal;
}): Promise<string | undefined> {
    if (input.principal === undefined) return undefined;
    const read = await input.client.read({
        surface: "explicit_search",
        gated: false,
        cacheTokens: false,
        ...(input.signal ? { signal: input.signal } : {}),
    });
    if (!isAvailable(read)) return undefined;
    const row = read.rows.find((candidate) => candidate.object.object_id === input.objectId);
    if (row === undefined || keptUnderName(row)) return undefined;
    const name = shownPlainText(input.principal, MAX_SHOWN_NAME_CHARS);
    return `This memory is kept for the project and not under the name "${name}": a mark on it holds for every session of this project, whatever name it has.`;
}

interface MemoryListInput {
    client: KernelClient;
    projectRoot: string;
    request: MemoryListRequest;
    /** Says why no message is being read for memories, when none is. */
    memoryNotice?: string;
    /** The name that the session's routes carry, where the user configuration names one: the list then says whose each row is. */
    principal?: string;
    pageRows?: number;
    /** Ends the list between and inside its reads: one for a session that is gone would open its route again. */
    signal?: AbortSignal;
}

/** A page, or a sentence that says why there is none, and the heading that tells the two apart. */
export interface MemoryList {
    title: string;
    text: string;
}

/** The page as plain text, or one sentence for a store that cannot be read; `undefined` once cancelled. */
export async function renderMemoryList(input: MemoryListInput): Promise<MemoryList | undefined> {
    const read = await input.client.read({
        surface: "explicit_search",
        gated: false,
        cacheTokens: false,
        ...(input.signal ? { signal: input.signal } : {}),
    });
    if (input.signal?.aborted) return undefined;
    if (!isAvailable(read)) {
        const text = `${renderToolStateText(read.state)} (${stateKey(read.state)})`;
        return { title: MEMORY_LIST_UNAVAILABLE_TITLE, text };
    }
    const text = await renderPage(input, read);
    return text === undefined ? undefined : { title: MEMORY_LIST_TITLE, text };
}

/**
 * The rows come ahead of what explains them, so a view that cuts the end keeps every id. They are read
 * at the canonical tip, so a search index that lags does not hold them back.
 */
async function renderPage(input: MemoryListInput, read: ReadPayload): Promise<string | undefined> {
    const { client, request, pageRows = PAGE_ROWS } = input;
    const lifetime = input.signal ? { signal: input.signal } : {};
    const now = Date.now();
    const stored = read.rows.filter((row) => isServedMemoryDecisionRow(row, now));
    const project = shownFilePath(input.projectRoot);
    const words = shownPlainText(request.words.join(" "), MAX_SHOWN_WORDS_CHARS);
    const found = stored.filter((row) => holdsWords(row, request.words));
    if (found.length === 0 && read.truncated) {
        // The rows read are the newest of every kind, so an older memory may exist.
        const wanted = request.words.length === 0 ? "" : ` with "${words}"`;
        return `The newest rows of ${project} hold no memory${wanted}. Older rows were not read, so there may be one.`;
    }
    if (stored.length === 0) {
        return [
            `${project} has no memory to list. A rejected memory is not listed.`,
            ...(input.memoryNotice === undefined ? [] : [input.memoryNotice]),
            'To store a rule, state it as a plain sentence in a message of its own, such as "From now on always run clippy." With memory.auto_capture on and a summarizer model configured, that model can read it after the turn, and a rule it finds is normally listed here.',
        ].join("\n");
    }
    if (found.length === 0) {
        return `No memory of ${project} has "${words}". A rejected memory is not listed.`;
    }

    // The daemon serves the newest row first, and both halves keep that order.
    const ordered = [...found.filter(entersBlock), ...found.filter((row) => !entersBlock(row))];
    const pages = Math.max(1, Math.ceil(ordered.length / pageRows));
    const page = Math.min(Math.max(1, request.page), pages);
    const shown = ordered.slice((page - 1) * pageRows, page * pageRows);
    const results = shown.map((row) => memoryResultFromRow(row, 0, "exact"));
    const asOf = read.known_as_of;
    await resolveContests({ client, results, rows: read.rows, asOf, ...lifetime });
    if (input.signal?.aborted) return undefined;

    const command = `/${MEMORY_MARK_COMMAND}`;
    const memories = stored.length === 1 && !read.truncated ? "memory" : "memories";
    const count = `${stored.length}${read.truncated ? "+" : ""} ${memories} of ${project}`;
    const older = read.truncated ? " Older ones were not read." : "";
    const paged = request.words.length === 0;
    const first = pages > 1 ? ` The first ${pageRows} are listed; add a word to narrow them.` : "";
    const place = paged
        ? `${count}, page ${page} of ${pages}.${older}`
        : `${found.length} of ${count} with "${words}".${first}${older}`;
    const contested = results.some((result) => result.source === "memory" && result.contestedBy);
    const named = input.principal !== undefined;
    const name = shownPlainText(input.principal ?? "", MAX_SHOWN_NAME_CHARS);
    const mine = stored.filter(keptUnderName).length;
    return [
        place,
        ...(named
            ? [
                  `This session reads as "${name}": ${mine} of them are kept under that name, ${stored.length - mine} for the project.`,
              ]
            : []),
        "",
        ...shown.map((row, index) =>
            listedRow(row, results[index] as KernelMemorySearchResult, named),
        ),
        "",
        ...(paged && page < pages ? ["Next page:", `${command} ${LIST_WORD} ${page + 1}`] : []),
        '"block": the agent can be given it when your next session here starts, while memory.auto_inject.enabled is on.',
        ...(named
            ? [
                  `"yours": kept under the name "${name}", for the sessions of this project that name it. A mark changes it for them alone.`,
                  '"the project\'s": kept for every session of this project, whatever name it has. A mark changes it for all of them.',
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
