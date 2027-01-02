/**
 * The show form of `/eidnara-memory-mark`, which OpenCode and Pi share: what the row of one memory holds of its source,
 * whether it can enter the block, and what replaced it. It reads as the list reads one id, and once more for the later
 * memory of a rule that no longer applies or ended. Of an earlier version it reads that version as well, as it stood
 * ahead of the commit that replaced it. It writes nothing.
 */

import { shownPlainText } from "../config/schema/eidnara";
import { EIDNARA_MEMORY_SOURCE_ID } from "../tools/eidnara-memory/execute";
import {
    CAPTURE_LABEL,
    captureRecordOf,
    contestMemoryId,
    isCaptureRow,
    type MemorySearchResult,
} from "../tools/eidnara-search/kernel-memory-search";
import { isAvailable, type KernelClient, type ReadRow, unavailable } from "./kernel-client";
import {
    BLOCK_CATEGORIES,
    BLOCK_OFF,
    entersBlock,
    type ListedMemory,
    listedNewest,
    MEMORY_LIST_TITLE,
    type MemoryList,
    noMemoryText,
    readListedMemory,
    readMemoryRow,
    toolNoteWords,
    unreadList,
} from "./memory-list";
import { commandLine, markableId } from "./memory-mark-command";

const NOT_RECORDED = "not recorded";
const MARKS_UNREAD = "Whether it is marked stale or disputed could not be read.";
const SPEAKER = new Map<unknown, string>(
    Object.entries({ user: "the user", other: "not the user" }),
);

/**
 * The session and the message of what a host of the portable contract handed in, a line end between them: two digests
 * (`internal_session` and `handed_in` in `crates/portable-gateway/src`, which change with it). The session alone does
 * not tell, since Pi takes any session id that it is given. The ids of its messages are its own.
 */
const HOST_IDS = /^gw-[0-9a-f]{64}\npart-[0-9a-f]{64}$/;
const BY_HOST =
    "  handed in by a host on the portable contract: no file of Pi or of OpenCode has it, and the host's own names for the session and the message are not kept";

/** A writer other than the plugins chooses its ids, and the user names one here. */
const ANY_ID = /^/;

/** What the Kernel stores in the place of an erased text, with no rationale (`docs/host-wire-protocol.md`, section 7.16). */
const ERASED = "[redacted:operator]";

/** The two shapes of a mask that stands for a secret: a copy of `REDACTION_TOKEN_MARKERS` in `crates/context-core/src/redaction.rs`, to be changed with it. */
const MASK = /<REDACTED:|_REDACTED>/;
/** Nothing, or blanks that hold a line end. */
const LINE_END = /^(?:$|[\p{White_Space}\uFEFF]*\n)/u;

/** A text without the blanks at its edges: the daemon's `str::trim` takes U+0085, and JavaScript's `trim`, by which the memory tool stores a text, U+FEFF. */
function trimmed(text: string): string {
    return /[^\p{White_Space}\uFEFF](?:.*[^\p{White_Space}\uFEFF])?/su.exec(text)?.[0] ?? "";
}

/** Whether a memory's text is another than capture stores for the quotation of its record: one of its labels, the quotation, and behind a line end any lines, where it puts those of a failure. A session review and the memory tool trim the text alone, and the text and the record are masked apart, so neither difference tells of a rewrite. */
function isRewritten(text: string, quote: unknown): boolean {
    if (typeof quote !== "string" || MASK.test(text) || MASK.test(quote)) return false;
    if (!CAPTURE_LABEL.test(text)) return true;
    const said = trimmed(text.replace(CAPTURE_LABEL, ""));
    const own = trimmed(quote);
    return !said.startsWith(own) || !LINE_END.test(said.slice(own.length));
}

/** A writer's text on one line, whole. */
function whole(text: string): string {
    return shownPlainText(text, Number.POSITIVE_INFINITY);
}

/** A quotation of a writer's text, character for character: as a JSON string it stays inside its marks. */
function quoted(text: string): string {
    return whole(JSON.stringify(text));
}

/** Whether capture took the row's sentence from what a host handed in. */
function isByHost(row: ReadRow): boolean {
    const { session, message } = captureRecordOf(row) ?? {};
    return HOST_IDS.test(`${session}\n${message}`);
}

/**
 * Where the time is that an answer on `rows` does not say. Of a row that is not capture's nothing tells whether a
 * session wrote it or a gateway.
 */
function timeLine(rows: readonly ReadRow[]): string {
    const others = rows.filter((row) => !isByHost(row));
    if (others.length === 0) return "This answer says no time.";
    const isCaptured = others.some(isCaptureRow);
    const lead = isCaptured ? "" : "where a session of Pi or of OpenCode wrote it, ";
    return `This answer says no time; ${lead}the harness has it: Pi in the session's file, OpenCode in \`opencode export\`.`;
}

function sourceLines(row: ReadRow): string[] {
    const line = captureRecordOf(row);
    if (line === undefined) {
        const lineage = row.object.source_id;
        // A captured memory whose line is another writer's keeps capture's lineage, and naming that would say nothing.
        return [
            isCaptureRow(row)
                ? "The stored line of this captured memory is not capture's record, so it names no source. An agent that revised the memory can have written a reason of its own there."
                : lineage === EIDNARA_MEMORY_SOURCE_ID
                  ? "No source is kept: the memory tool or a gateway wrote this memory."
                  : `\`show\` reads the source of a captured memory alone; this one was written under the lineage ${whole(lineage)}.`,
        ];
    }
    const named = (value: unknown) =>
        typeof value === "string" && value !== "" ? whole(value) : NOT_RECORDED;
    const text = row.decision?.payload.summary ?? "";
    // On a memory of the assistant's message the member can stand and means nothing (host wire protocol, section 7.9).
    const speaker = text.startsWith("Assistant reported: ")
        ? "the assistant (by capture's label)"
        : (SPEAKER.get(line.speaker) ?? NOT_RECORDED);
    // An agent can keep or drop the label that tells a report apart, and a row of an earlier build can hold one that an agent wrote, so the quotation of a rewritten text has no speaker either.
    const opening = isRewritten(text, line.quote)
        ? [
              "This text is not the one that capture stored: it was written later, and this answer cannot say by whom.",
              "Rewritten from, as capture recorded it:",
          ]
        : ["Source, as the stored line names it:", `  who spoke: ${speaker}`];
    return [
        ...opening,
        `  session: ${named(line.session)}`,
        `  message: ${named(line.message)}`,
        typeof line.quote === "string"
            ? `  quoted sentence: ${quoted(line.quote)}`
            : `  ${row.decision?.decision_kind === "PASTED_TEXT" ? "no quoted sentence (a pasted block)" : `quoted sentence: ${NOT_RECORDED}`}`,
        ...(line.recorded_by === undefined ? [] : ["  recorded by a session review"]),
        ...(isByHost(row) ? [BY_HOST] : []),
    ];
}

/** Whether the row can enter the block, or the first reason that it gives why not. A contest is none: it alone takes no rule out of the block. */
async function blockSentence(
    client: KernelClient,
    { row, result, isStale, isDisputed, keptForSearch, laterRule }: ListedMemory,
    signal: AbortSignal | undefined,
    autoInject: boolean | undefined,
): Promise<string> {
    if (entersBlock(row)) return `It can enter the block${autoInject === false ? BLOCK_OFF : "."}`;
    const { changedBy, work }: Pick<MemorySearchResult, "changedBy" | "work"> =
        result.source === "memory" ? result : {};
    const cannot = "It cannot enter the block:";
    // In a session that names a person another one can have marked a memory of the project.
    const marked = client.person() ? "it was marked stale" : "you marked it stale";
    if (isStale && changedBy?.effect !== "replaced") return `${cannot} ${marked}.`;
    if (changedBy || work?.state === "ended") {
        const id = changedBy ? changedBy.memory : work?.endedBy;
        // A caller can write any text in the id's place, so it is printed where it is plain by the rule of the agent's search.
        const later = id !== undefined && contestMemoryId(id) === id ? id : undefined;
        if (changedBy?.effect === "replaced") {
            const lead = isStale ? `${marked}, and it was ` : "";
            return `${cannot} ${lead}replaced${later === undefined ? "" : ` by ${markableId(later)}`}.`;
        }
        const state = `${cannot} ${changedBy ? "no longer applies" : "ended"}.`;
        if (later === undefined) return state;
        const { row: stated } = await readMemoryRow(client, later, signal);
        const quote = stated && captureRecordOf(stated)?.quote;
        const text = typeof quote === "string" ? quote : stated?.decision?.payload.summary;
        const sentence = text === undefined ? "." : `: ${quoted(text)}`;
        return `${state} The later memory is ${markableId(later)}${sentence}`;
    }
    const kind = row.decision?.decision_kind ?? "";
    if (!BLOCK_CATEGORIES.has(kind)) {
        return `${cannot} the block takes no memory of the kind ${whole(kind)}.`;
    }
    if (row.object.sensitivity !== "normal") {
        return `${cannot} its sensitivity is ${row.object.sensitivity}, and the block takes normal alone.`;
    }
    // The answer on the marks does not say who disputes it: a session review marks what it replaces so, and the row says that.
    if (isDisputed) return `${cannot} the daemon holds it as disputed.`;
    if (keptForSearch) return `${cannot} ${toolNoteWords(row)}.`;
    if (laterRule !== undefined)
        return `${cannot} it was typed before the rule ${laterRule} that stands.`;
    return 'It is not approved for the block; the row does not say why. See the bullet "What stays out of the block" in the README.';
}

function contestLines({ result }: ListedMemory): string[] {
    const contest = result.source === "memory" ? result.contestedBy : undefined;
    if (contest === undefined) return [];
    const id = whole(contestMemoryId(contest.memory));
    return contest.excerpt === undefined
        ? [`It may be contested by ${id}, which could not be checked.`]
        : [`Contested by ${id}: ${whole(contest.excerpt)}`];
}

/**
 * What the replaced memory `objectId` said, ahead of `newest`, the version that stands for it now. Where no read serves
 * that one it says nothing: an archive or a mark hid the whole memory. One that a correction named beside another has
 * no later version, and is told alone.
 */
async function earlierLines(
    client: KernelClient,
    objectId: string,
    newest: (ListedMemory & { newestId: string }) | undefined,
    signal: AbortSignal | undefined,
): Promise<{ rows: ReadRow[]; lines: string[] } | undefined> {
    const answer = await client.replacement(objectId, { signal });
    const replaced = isAvailable(answer) ? answer.replaced : undefined;
    if (replaced === undefined || (newest === undefined && !replaced.isLast)) return undefined;
    const before = { now: 0, asOf: replaced.seq - 1 };
    const { row } = await readMemoryRow(client, objectId, signal, before);
    const text = row?.decision?.payload.summary;
    if (row === undefined || text === undefined) return undefined;
    // Capture writes a statement anew in its own words, as where it records a contest, and no rule is lost then.
    const isSame = newest?.row.decision?.payload.summary === text;
    const back = [
        isSame
            ? "The newest version has the same words."
            : "To have it back, state the rule again.",
    ];
    if (!isSame && newest?.isStale === false && !newest.unread)
        back.push(
            "To take out the newest version, which replaced it, run:",
            commandLine({ event: "mark_stale", objectId: newest.newestId, confirmed: false }),
        );
    const named = `${markableId(objectId)}, ${newest ? "the earlier version" : "which a correction replaced"}`;
    const isErased = text === ERASED && row.decision?.payload.rationale === "";
    // Of an erased version no place has anything to look up.
    const rows = isErased ? [] : [row];
    const said = isErased
        ? [`${named}. Its text was erased.`]
        : [`${named}: ${quoted(text)}`, ...sourceLines(row), ...back];
    if (newest === undefined) return { rows, lines: said };
    const both = `${objectId} is an earlier version of ${markableId(newest.newestId)}; this answer has both.`;
    return { rows, lines: [both, "", ...said, "", "The newest version:"] };
}

/** The answer as plain text, or the list's own where its read serves no such memory; `undefined` once cancelled. `autoInject` is the `memory.auto_inject.enabled` that the plugin loaded. */
export async function renderMemoryShow(
    client: KernelClient,
    projectRoot: string,
    objectId: string,
    signal?: AbortSignal,
    autoInject?: boolean,
    isAgain = false,
): Promise<MemoryList | undefined> {
    const connection = client.connectionIdentity();
    const { state, memory: named } = await readListedMemory(client, objectId, signal);
    if (state.kind !== "available") return signal?.aborted ? undefined : unreadList(state);
    const newest = named
        ? undefined
        : await listedNewest(client, objectId, signal, undefined, ANY_ID);
    const earlier = named ? undefined : await earlierLines(client, objectId, newest, signal);
    const memory = named ?? newest;
    const block = memory && (await blockSentence(client, memory, signal, autoInject));
    if (signal?.aborted) return undefined;
    // Another daemon can have answered a part of it, so it is read once more, as a page of the list is.
    if (client.connectionIdentity() !== connection) {
        if (isAgain) return unreadList(unavailable("snapshot_diverged"));
        return renderMemoryShow(client, projectRoot, objectId, signal, autoInject, true);
    }
    const lines = memory
        ? [
              ...(earlier?.lines ?? (newest ? [newest.sentence] : [])),
              memory.listed,
              "",
              ...sourceLines(memory.row),
              "",
              block,
              ...(memory.unread ? [MARKS_UNREAD] : []),
              ...contestLines(memory),
              timeLine([...(earlier?.rows ?? []), memory.row]),
          ]
        : (earlier?.lines ?? [noMemoryText(projectRoot, markableId(objectId))]);
    return { title: MEMORY_LIST_TITLE, text: lines.join("\n") };
}
