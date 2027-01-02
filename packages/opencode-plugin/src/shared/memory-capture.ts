import { createHash } from "node:crypto";
import { existsSync } from "node:fs";
import { basename } from "node:path";
import { inspectPluginConfig, sessionConfigRoot, unknownUserKeyRefusal } from "../config";
import { resolveEidnaraUserConfigPath } from "../config/config-paths";
import {
    type ConfigAdmission,
    emptyChainCause,
    namesModel,
    SUMMARIZER_DISABLED,
    SUMMARIZER_DISABLED_NOTICE,
} from "../config/fold-authority";
import type { LoadedOffSources } from "../config/project-security";
import { shownFilePath } from "../config/schema/eidnara";
import { physicalIdentityPath } from "../features/context/project-identity";
import type { KernelClientConfig } from "../hooks/context/kernel-transport";
import type { RustModeModuleClient } from "../hooks/context/transform-session-client";
import { type AskedModelsConfig, activeReviewer } from "./asked-models";
import { BoundedSessionMap } from "./bounded-session-map";
import { type CaptureQueue, shownMoment, triedMessagesText } from "./capture-queue";
import { parseDaemonFoldAuthority } from "./fold-authority-status";
import { caughtField } from "./guarded-read";
import { getHarness } from "./harness";
import { isHostCallError } from "./host-client/errors";
import { memoryOffCause } from "./kernel-client/state";
import { MEMORY_MARK_COMMAND, markableId } from "./memory-mark-command";
import { fitNotice, type NoticePart, wholeNotice } from "./notice-limit";
import { CHOOSE_MODEL_ANSWER } from "./setup-answers";
import { waitsForUser } from "./summarizer-failure";
import { hasPluginMarker, removeInjectedBlocks } from "./system-directive";
import { noteName, typedElsewhere, UNREAD } from "./typed-roots";
import { HOST_SDK_READ_TIMEOUT_MS, withTimeout } from "./with-timeout";

export interface CaptureMessage {
    id: string;
    role: "user" | "assistant";
    text: string;
    // What was split once is split no more: it would get another id and lose the text beside it.
    lead?: never;
    tail?: never;
    /**
     * When the message was said, by its harness, in epoch milliseconds. The daemon passes over what was said
     * before the last change of the user's own file and, once it has seen capture off, what was said
     * before capture was on again and a message that names no time. Of a session that was deleted it passes over what was
     * said ahead of the delete.
     */
    created_at_ms?: number;
    /** The id of the user message that an answer answers, which the daemon is not sent. */
    answers?: string;
}

/** A message as it goes to the daemon. One with a side is a fragment, and the sides are the message's text
 * directly before and directly behind it. */
type OfferedMessage = Omit<CaptureMessage, "lead" | "tail"> & { lead?: string; tail?: string };

const CHUNK_BYTES = 16 * 1024;
/** How much of a message goes with a fragment on each side of it: more than the longest credential the
 * daemon's scan reports and what a rule reads around one. */
const CONTEXT_BYTES = 64 * 1024;
const BATCH_BYTES = 64 * 1024;
const BATCH_MESSAGES = 32;
const ACK_CACHE_ENTRIES = 8192;

/** Whether each character of `text` is one that the daemon's `trim` or JavaScript's takes. U+0085
 * is the daemon's alone, which refuses a text that its own `trim` empties; U+FEFF is JavaScript's. */
const blank = (text: string) => !/[^\s\u0085]/.test(text);

/** The start of a character at `at`, else the nearest one before it, or behind it for `step` 1. */
function characterStart(bytes: Buffer, at: number, step: -1 | 1): number {
    let start = at;
    while (((bytes[start] ?? 0) & 0xc0) === 0x80) start += step;
    return start;
}

/** Whether `text` holds the same characters as UTF-8, which a lone surrogate does not. */
function isWellFormed(text: string): boolean {
    return Buffer.from(text, "utf8").toString("utf8") === text;
}

/** Whether the daemon takes `id` as a message's: nonempty, short and with no control character. */
function isWireId(id: string): boolean {
    return id !== "" && Buffer.byteLength(id) <= 256 && !/\p{Cc}/u.test(id) && isWellFormed(id);
}

/** Splits at UTF-8 boundaries without dropping oversized messages. A fragment's
 * identity includes the native message id and byte offset, never model output. The text around a
 * fragment goes with it, so the daemon sees a credential that the cut runs through, and stores no
 * piece of it. A message whose id the daemon would refuse goes out as fragments too, since one such
 * id refuses its whole batch. */
export function* captureFragments(said: CaptureMessage): Generator<OfferedMessage> {
    const { answers: _, ...message } = said;
    if (blank(message.text)) return;
    const bytes = Buffer.from(message.text, "utf8");
    if (bytes.length <= CHUNK_BYTES && isWireId(message.id)) {
        // A lone surrogate leaves as U+FFFD, as it does from the split path.
        yield { ...message, text: bytes.toString("utf8") };
        return;
    }
    // Ill-formed ids are read as UTF-16, where two of them differ.
    const source = createHash("sha256")
        .update(Buffer.from(message.id, isWellFormed(message.id) ? "utf8" : "utf16le"))
        .digest("hex");
    for (let start = 0; start < bytes.length; ) {
        const end = characterStart(bytes, Math.min(start + CHUNK_BYTES, bytes.length), -1);
        const text = bytes.subarray(start, end).toString("utf8");
        if (!blank(text)) {
            const from = characterStart(bytes, Math.max(start - CONTEXT_BYTES, 0), 1);
            const to = characterStart(bytes, Math.min(end + CONTEXT_BYTES, bytes.length), -1);
            const lead = bytes.subarray(from, start).toString("utf8");
            const tail = bytes.subarray(end, to).toString("utf8");
            yield {
                ...message,
                id: `${source}:${start}`,
                text,
                ...(lead ? { lead } : {}),
                ...(tail ? { tail } : {}),
            };
        }
        start = end;
    }
}

function record(value: unknown): Record<string, unknown> | undefined {
    return value !== null && typeof value === "object" && !Array.isArray(value)
        ? (value as Record<string, unknown>)
        : undefined;
}

/** Source messages older than this are not offered for capture. */
export const CAPTURE_MAX_AGE_MS = 48 * 60 * 60 * 1000;

/**
 * The name of the record an adapter writes into its harness's store for a message whose stored
 * text it does not offer as the user's: a Pi custom entry's type, an OpenCode text part's metadata key.
 */
export const TYPED_RECORD = "eidnara-typed";

/**
 * The key, in the `metadata` of an OpenCode text part, of the time at which the user typed a prompt
 * that the plugin sent as a message later. OpenCode hands a command over once its own preparation and
 * the hooks of earlier plugins are over, and that is the time the plugin has. The daemon reads it too.
 */
export const TYPED_AT = "eidnara-typed-at";

/** The earliest of the times known, `undefined` where none is. A transcript can give more than a call takes arguments. */
function earliest(times: Iterable<number | undefined>): number | undefined {
    let first: number | undefined;
    for (const time of times) {
        if (time !== undefined && (first === undefined || time < first)) first = time;
    }
    return first;
}

/** A record's typed text: a nonempty string, else `null`, which offers nothing for its message. */
function typedText(value: unknown): string | null {
    return typeof value === "string" && value.trim() ? value : null;
}

/**
 * What the user typed for a Pi entry, `null` for nothing. `at` is when Pi took the input, or the command where
 * `/eidnara-aug` sent it, in epoch milliseconds. It is absent where the plugin does not know the entry's input, and where
 * the message is offered as stored and its own stamp is at most a second later.
 */
export interface PiTyped {
    text: string | null;
    at?: number;
    /** The project root in which Pi took the input. */
    root?: string;
}

/** The data of a Pi record: the user entry it belongs to, its typed text, none for nothing, and its `at`. */
export type PiTypedRecordData = { entry: string; text?: string; at?: number };

export function piTypedRecordData(
    entry: string,
    text: string | null,
    at?: number,
): PiTypedRecordData {
    return { entry, ...(text === null ? {} : { text }), ...(at === undefined ? {} : { at }) };
}

/** A Pi record's user entry and what was typed for it, `undefined` for an entry that is no record. */
export function piTypedRecord(value: unknown): (PiTyped & { entry: string }) | undefined {
    const custom = record(value);
    if (custom?.type !== "custom" || custom.customType !== TYPED_RECORD) return undefined;
    const data = record(custom.data);
    return typeof data?.entry === "string"
        ? { entry: data.entry, text: typedText(data.text), at: wireTime(data.at) }
        : undefined;
}

/** What the Pi records say was typed, in entry order, by the id of the user entry they belong to. */
function piTypedRecords(entries: Iterable<unknown>): Map<string, PiTyped[]> {
    const records = new Map<string, PiTyped[]>();
    for (const value of entries) {
        const typed = piTypedRecord(value);
        if (!typed) continue;
        const named = records.get(typed.entry);
        if (named) named.push(typed);
        else records.set(typed.entry, [typed]);
    }
    return records;
}

/**
 * What a Pi user entry offers as what the user typed, the one rule of the checkpoint and of the
 * transform's row: the text `paired` with the entry in this process, else the text of the latest
 * of the records that name it, `recorded` in branch order, that is not `stored`, else `stored`.
 * A record can take an entry out of the user's words and none puts the whole entry back: a record
 * that holds the stored text hides no other. A later record that holds a start of the stored text
 * offers that start. For `paired` and a record a string offers and `null` offers
 * nothing; `paired` is `undefined` where there is no pairing. The result `null` offers nothing.
 * Its `at` is the earliest that any of them names, whichever of them gives the text.
 */
export function piUserOffer(
    stored: string,
    paired: PiTyped | undefined,
    recorded: readonly PiTyped[],
): PiTyped {
    const latest = [...recorded].reverse().find((typed) => typed.text !== stored);
    const { text } = paired ?? latest ?? { text: stored };
    return { text, at: earliest([paired?.at, ...recorded.map((typed) => typed.at)]) };
}

/**
 * A command's name whose end can label the value behind it for the daemon's scan for secrets (`crates/secret-scanner`):
 * `=` or `:` at its end, a word behind one of them, as in `Authorization: Basic`, in its last word an option, which
 * the scan begins at any `-` with no ASCII letter, digit or `_` ahead of it, or the label `Authorization:Bearer` or
 * `Authorization:Basic` in letters of either case, which two rules of the scan read with no white space at the colon.
 * The scan folds case by Unicode, which adds one form to the label: a long s (U+017F) for the `s` of `Basic`.
 */
const LABELS_A_VALUE =
    /(?:^|\W)-\S*$|[=:]$|[=:]\s+\S+$|\bauthorization\s*:\s*(?:bearer|ba[s\u017f]ic)$/i;

/**
 * Words that the scan can read otherwise with a command's name ahead of them: they hold an option, as those of `curl` and
 * `mysql` do, open with `=` or `:`, or hold a mark that sets a value apart ahead of eight characters or more, since a rule
 * takes a service's name some words ahead of such a mark. Three rules take the name of Vault, Airtable or Facebook with no
 * mark, and each of their tokens holds 24 letters, digits, `_` or `-` in a row.
 */
const CAN_NEED_THE_NAME = /(?:^|\s)-|^\s*[=:]|[=:>|,][\s"'`=:>|]{0,8}\S{8}|[\w-]{24}/;

/** What is offered of the line of the known command `name` with `words` behind it: the whole line where the words alone
 * could leave a value unmasked that the scan masks in the line. */
function offeredBehind(name: string, words: string, line: string): string {
    const isWhole = LABELS_A_VALUE.test(name) || CAN_NEED_THE_NAME.test(words);
    return isWhole && words.trim() ? line : words;
}

/**
 * What counts as typed in an input line of Pi's: the words behind the name where the line names a prompt template or a
 * skill of `commands`, Pi's own list, `null` where no word stands there, and else the line. It reads the name as Pi
 * 1.10.0 does, a skill's up to the first space and a template's up to the first white space, so it finds none that Pi does
 * not run. The words of a skill go without the blanks at their ends, as Pi hands them on.
 */
export function piTypedWords(
    line: string,
    commands: Iterable<{ name: string; source: string }>,
): string | null {
    const [, skill, args = ""] = /^\/([^ ]+)(?: ([\s\S]*))?$/.exec(line) ?? [];
    const [, template, rest = ""] = /^\/(\S+)(?:\s+([\s\S]*))?$/.exec(line) ?? [];
    for (const { name, source } of commands) {
        if (source === "skill" && name === skill)
            return typedText(offeredBehind(name, args.trim(), line));
        if (source === "prompt" && name === template)
            return typedText(offeredBehind(name, rest, line));
    }
    return line;
}

/** Absent flags enable capture; only an explicit `false` disables it. */
export function memoryAutoCaptureEnabled(config: {
    memory?: { enabled?: boolean; auto_promote?: boolean; auto_capture?: boolean };
}): boolean {
    const memory = config.memory;
    return (
        memory?.enabled !== false &&
        memory?.auto_promote !== false &&
        memory?.auto_capture !== false
    );
}

/**
 * Why capture is off, or `undefined` while it is on, by the same answer as {@link memoryAutoCaptureEnabled}: the switch that
 * says no, with each file in which the load read a written `false`. A no of the load to `memory.auto_capture` that no file
 * wrote stands for a value that is no boolean; the load does not tell the two apart for `memory.auto_promote`. It is asked
 * only while `memory.enabled` is on, which it does not name.
 */
export function captureOffCause(
    config: LoadedOffSources & Parameters<typeof memoryAutoCaptureEnabled>[0],
): string | undefined {
    if (memoryAutoCaptureEnabled(config)) return undefined;
    if (config.memory?.auto_capture !== false)
        return "memory.auto_promote is set to a value other than true";
    const files = config.captureOffSources?.filter(({ unread }) => !unread);
    if (!files?.length) return "memory.auto_capture holds a value that is neither true nor false";
    return memoryOffCause(files, "memory.auto_capture");
}

const EXTRACTION_WAITS = "Memory extraction waits for a summarizer model.";
/** When the store can drop a queued text that no model has read: past seven days (`CAPTURE_UNPREPARED_MAX_AGE_MS`) once its
 * queue, that of its project, harness and principal, has been asked for work for an hour, and past thirty
 * (`CAPTURE_UNASKED_MAX_AGE_MS`) in any case. */
const WAITING_CAN_BE_DROPPED =
    "can be dropped once it has waited more than seven days and you have worked in its project with its harness for an hour, and once it has waited more than 30 days in any case";
export const WAITING_MESSAGES_EXPIRE = `A message that waits ${WAITING_CAN_BE_DROPPED}; memories already saved are unaffected.`;

/** For a footer, which has one line and cuts what is longer, the command at its end first. */
export const MEMORY_EXTRACTION_WAITS_STATUS = "Memory waits for a model: run eidnara setup";
/**
 * What the user does beside taking `disable` out of `block`, the `history_summarizer` of the user's file: without a model
 * in it nothing reads what is said once the key is out, either.
 */
const andAModel = (block: unknown): string =>
    namesModel(block) ? "" : " and name a summarizer model";
/**
 * What becomes of messages while the `disable` of `block` is true and capture is on. `isShort` is for a notice that comes by
 * itself, where the whole rule finds no room.
 */
export function messagesWaitWhileOff(block: unknown, isShort = false): string {
    const drop = isShort
        ? "it can be dropped after seven days, or 30 where nobody works"
        : `a message ${WAITING_CAN_BE_DROPPED}`;
    return `What you say still waits and is read once you take the key out${andAModel(block)}; ${drop}. To keep none of it, set memory.auto_capture to false.`;
}
/** The same line where the user has turned the summarizer off. */
export const MEMORY_EXTRACTION_OFF_STATUS = `${SUMMARIZER_DISABLED}: no memory is taken from new messages`;

const SETTINGS_REFUSED = "Eidnara's settings are refused";
/**
 * The same two where a settings file is refused. The loader gives no chain for it then, also where it names one. They say
 * nothing of a model: the daemon reads the file by itself, and can ask the one that it names.
 */
export const SETTINGS_REFUSED_STATUS = `${SETTINGS_REFUSED}: run eidnara doctor`;
export const SETTINGS_REFUSED_NOTICE = `${SETTINGS_REFUSED} as they stand. \`eidnara doctor\` names the file and the reason. Put it right and start again.`;

export const MEMORY_EXTRACTION_WAITS_NOTICE = `${EXTRACTION_WAITS} Run \`eidnara setup\` and answer \`${CHOOSE_MODEL_ANSWER}\`. Restart for a new session. ${WAITING_MESSAGES_EXPIRE}`;

/** Behind a count of what waits: the queue holds each part of a long message as a source of its own. */
export function countsParts(count: number): string {
    return count === 1 ? " It can be a part of a longer one." : " A long one counts as several.";
}

/** The seven days of `WAITING_CAN_BE_DROPPED`, for the queue that a status counts. */
const WAITING_HERE_CAN_BE_DROPPED =
    "One that has waited more than seven days can be dropped once you have worked in this project with this harness for an hour.";

/** Why a session gets its own messages alone: the daemon cannot tell which key the others were typed under. */
const OTHER_KEY = "shows a key that Eidnara's daemon was started without";

/** What `member` of a `session.status` counts, and the words for a count of the route's own queue; `undefined` where none waits. */
function waitingIn(
    status: unknown,
    member: "waiting_messages" | "waiting_under_no_name" = "waiting_messages",
) {
    const {
        count,
        oldest_at_ms: oldest,
        in_other_sessions: others,
    } = record(record(status)?.[member]) ?? {};
    if (typeof count !== "number" || count < 1 || typeof oldest !== "number") return undefined;
    const since = shownMoment(oldest);
    const text = `${count} ${count === 1 ? "message waits" : "messages wait"} to be read for memory, the oldest since ${since}`;
    return { count, since, others, text };
}

/** Whether the `capture` of a `session.status` says that it takes nothing of the session. */
export function saysCaptureOff(status: unknown): boolean {
    return record(status)?.capture === "off";
}

/** How many messages wait for a model and since when, for the start of a sentence; `undefined` also while capture is off. */
export function waitingMessagesText(status: unknown): string | undefined {
    return saysCaptureOff(status) ? undefined : waitingIn(status)?.text;
}

/**
 * What a status says while capture is off where the project's file alone turned it off, as the plugin's own load read it:
 * what is said then can be read once the line is gone. `undefined` beside a no in the user's own file, and for a file that
 * gave no object and so holds no such line. With `isStored` the file goes by its name alone, as in
 * {@link storedMemoryOffNotice}.
 */
export function projectCaptureOffText(
    { memoryOffSources = [], captureOffSources = [], isOffByUser }: LoadedOffSources,
    isStored = false,
): string | undefined {
    const [no] = [...memoryOffSources, ...captureOffSources];
    if (isOffByUser || no?.tier !== "project" || no.unread) return undefined;
    const what = memoryOffSources.length > 0 ? "Memory" : "Automatic capture";
    const file = isStored ? basename(no.shownPath) : no.shownPath;
    return `${what} is off for this project (${file}). What you say here can still be read into memory later, once that line is taken out of the file; a no in your own file keeps it out.`;
}

/**
 * Whether the no to capture that `config`, the load of `directory`, holds still stands for a session, whose directory is
 * `named` as OpenCode gave it. A load that said yes adds no no. A no stands until a new start, one in a wrong form too,
 * but where a `false` at the project's `memory.auto_capture` alone was the load's: that one stands for as long as the
 * files say no, which are read at each call. It stands as well for a session of another project or of none that is named,
 * for one whose text goes to the daemon under the `route` of another folder, where a file gives no object or holds an
 * unknown key, and where the read fails. A file that the loader reads and refuses for the folds alone, as one behind a
 * link, counts by what it says: a new start takes it so on purpose, and the daemon judges it by its own read.
 */
export function captureNoStands(
    config: Parameters<typeof memoryAutoCaptureEnabled>[0] & LoadedOffSources,
    directory: string,
    named: string | undefined,
    route = named,
): boolean {
    if (memoryAutoCaptureEnabled(config)) return false;
    const { memory, captureOffSources, isOffByUser } = config;
    const isOtherNo = isOffByUser || memory?.enabled === false || memory?.auto_promote === false;
    // A no in a wrong form names no file.
    if (isOtherNo || captureOffSources === undefined || named === undefined) return true;
    // A read of the session that failed leaves its text on the launch's route, and a later one can name another folder.
    const isRouted = physicalIdentityPath(route ?? named) === physicalIdentityPath(named);
    const root = sessionConfigRoot(directory);
    if (!isRouted || sessionConfigRoot(named) !== root) return true;
    try {
        const now = inspectPluginConfig(root).config;
        return now.isOffByUser === true || !memoryAutoCaptureEnabled(now);
    } catch {
        return true;
    }
}

/**
 * What a status says of memory, then what waits under no name, then by `queue` how many messages of every project rest
 * behind failed tries, unless capture is off here, and last what capture gave up on. Where messages wait: how many and
 * since when, by `waiting_messages` of `session.status`, how many of them this session does not get, and then `notice` or,
 * where none is handed in, when the store can drop one. Where none waits: `notice` alone. `undefined` where none of these
 * is.
 * While capture is off, by `capture`, it says so and neither `notice` nor that rule stands, also where nothing waits: the
 * user has no other place to see it. Its words then are `projectOff`, of {@link projectCaptureOffText}, where there is one,
 * and behind them that the session is still summarized, by {@link isStillSummarized} and not where it `isUnsummarized`: a
 * subagent's, and one for which its harness knows that no summary can come.
 * This session gives nothing to a model for it then, so a model that is missing does not matter. What the store of sources
 * and the reviews do goes by switches of their own, of which this says nothing.
 * With `offers` at `false` this process hands in nothing of what the user says in the session. The text then begins with
 * that where `capture` is `"on"`, `"refused"` or `"unanswered"`, with the same word on summaries behind it, and `notice`
 * does not stand. A caller leaves `offers` out where it says nothing of that, as for a subagent's session. What
 * {@link noticeBeside} takes out does not stand either.
 */
export function memoryStatusText(
    status: unknown,
    notice: string | undefined,
    projectOff?: string,
    offers?: boolean,
    isUnsummarized?: boolean,
    queue?: CaptureQueue,
): string | undefined {
    const capture = record(status)?.capture;
    const isSummarized = !isUnsummarized && isStillSummarized(status);
    // The sentence of the daemon's own off, and behind it what waits and what is lost.
    if (offers === false && (capture === "on" || capture === "refused" || capture === "unanswered"))
        return `${waitingStatusText({ capture: "off" }, undefined, undefined, isSummarized)} ${memoryStatusText(status, undefined) ?? ""}`.trimEnd();
    const lost = givenUpIn(status);
    const loss = lost && wholeNotice(givenUpParts(lost, undefined, true));
    const texts = [
        waitingStatusText(status, noticeBeside(status, notice), projectOff, isSummarized),
        waitingUnderNoNameText(status),
        saysCaptureOff(status) ? undefined : triedMessagesText(queue)?.status,
        loss,
    ];
    return texts.filter((text) => text !== undefined).join(" ") || undefined;
}

/**
 * `status` for {@link memoryStatusText} where the daemon was asked under a folder that OpenCode did not name for the
 * session: what waits under no name there can be another project's, so nothing is said of it.
 */
export function statusOfRoot(status: object | undefined, isRootKnown: boolean): object | undefined {
    return isRootKnown ? status : { ...status, waiting_under_no_name: undefined };
}

/** What a session of a named person is told of `waiting_under_no_name`: no session of the name reads these. */
function waitingUnderNoNameText(status: unknown): string | undefined {
    const waits = waitingIn(status, "waiting_under_no_name");
    if (waits === undefined) return undefined;
    const { count, since } = waits;
    const [messages, are, wait, oldest, them] =
        count === 1
            ? ["message from a session", "is", "waits", "", "it"]
            : ["messages from sessions", "are", "wait", "the oldest ", "them"];
    const what = `${count} ${messages} here with no name set ("principal" in your eidnara.jsonc)`;
    const way = `take the name out, restart and open a session here; what comes of ${them} is kept for the project.`;
    if (saysCaptureOff(status))
        return `${what} ${are} still stored for memory, ${oldest}since ${since}.${countsParts(count)} No session reads ${them} while capture is off. To have ${them} read, turn capture on (or have the project's memory restored, if its operator archived it), ${way}`;
    return `${what} still ${wait} to be read for memory, ${oldest}since ${since}.${countsParts(count)} A session with a name does not read ${them}. To have ${them} read, ${way}`;
}

/**
 * `notice`, the word on a model that does not read what waits, as it stands beside `status`. That of a summarizer that the
 * user turned off says that what is said still waits, which is untrue where the session is refused, so its cause stands
 * alone there, with when a message of another session can be dropped.
 */
export function noticeBeside(status: unknown, notice: string | undefined): string | undefined {
    const isRefused = record(status)?.capture === "refused";
    if (!isRefused || !notice?.startsWith(SUMMARIZER_DISABLED_NOTICE)) return notice;
    return `${SUMMARIZER_DISABLED_NOTICE} ${WAITING_MESSAGES_EXPIRE}`;
}

/** Behind the sentence on capture that is off, which is no word on the history. */
const STILL_SUMMARIZED =
    "A long session is still summarized by the summarizer model where summaries are on, and what you type is still kept with its history.";

/**
 * Whether nothing in this `session.status` keeps the daemon from a next summary. Eidnara folds the session, and no change
 * to the harness's own compaction waits, which comes of a user's no or of no model; no stall is noted, Pi has a model of
 * the chain, and nothing at the last try waits for the user. A stall is noted once a summary is due, so a no of the user's
 * shows here later than it holds.
 */
function isStillSummarized(status: unknown): boolean {
    const { summary, refused_models: refused } = record(status) ?? {};
    const { applied, pending, stalled } = parseDaemonFoldAuthority(summary);
    const isStopped = stalled || record(refused)?.summarizer_stopped === true;
    const isFailing = waitsForUser(status);
    return applied === "eidnara" && pending?.target !== "native" && !isStopped && !isFailing;
}

function waitingStatusText(
    status: unknown,
    notice: string | undefined,
    projectOff?: string,
    isSummarized?: boolean,
): string | undefined {
    const isOff = saysCaptureOff(status);
    const own =
        projectOff ??
        "Automatic capture is off: it takes nothing from what you say in this session now.";
    const off = isSummarized ? `${own} ${STILL_SUMMARIZED}` : own;
    const waits = waitingIn(status);
    if (waits === undefined) return isOff ? off : notice;
    const { count, since, others } = waits;
    const elsewhere =
        typeof others === "number" && others > 0
            ? ` ${others} of ${count} ${others === 1 ? "waits for its" : "wait for their"} own session, since this one ${OTHER_KEY}.`
            : "";
    if (isOff) {
        const [messages, them] = count === 1 ? ["message is", "it"] : ["messages are", "them"];
        return `${off} ${count} earlier ${messages} still stored for it, the oldest since ${since}.${countsParts(count)}${elsewhere} This session gives ${them} to no model for it while it is off. To drop ${them}, run: /${MEMORY_MARK_COMMAND} drop-waiting`;
    }
    const waiting = `${waits.text}.${countsParts(count)}${elsewhere}`;
    return `${waiting} ${notice ?? WAITING_HERE_CAN_BE_DROPPED}`;
}

/** What the harness offers to a user whose session is refused for memory. */
const refusedSessionRemedy = () =>
    getHarness() === "pi" ? "fork this session" : "start a new session";

/** For whom Eidnara took what was said in a refused session: the daemon does not say which of these it is. */
const TAKEN_FOR_ANOTHER =
    "for another folder, or under another name than the one it has now, or under none";

/** What a status says of capture that is refused for the session, `offers` as in {@link captureStatusText}. */
export function captureRefusalText(status: unknown, offers: boolean): string | undefined {
    if (!offers || record(status)?.capture !== "refused") return undefined;
    return `Capture is refused for this session: Eidnara took what was said in it earlier ${TAKEN_FOR_ANOTHER}. So its messages are not queued for new memory. To save memory here, ${refusedSessionRemedy()}.`;
}

/**
 * What a status says of capture that is on, that is refused for the session, or of which nobody could tell: `capture` of
 * `session.status`. `offers` is whether this process hands in what is said in the session, which it does not for a
 * subagent, nor while a no of its load stands. `undefined` where one of the two says nothing, and where capture is off,
 * which {@link memoryStatusText} tells. Capture that is on says whom it keeps things for where the session `isUnnamed`: its
 * route names nobody, and no {@link newNameLine} stands beside this, which says so too and can name one by now.
 */
export function captureStatusText(
    status: unknown,
    offers: boolean,
    isUnnamed: boolean,
): string | undefined {
    if (!offers) return undefined;
    const capture = record(status)?.capture;
    if (capture === "on")
        return `Capture is on: Eidnara takes in what you say in this session for memory.${isUnnamed ? " No name is in force, so it is kept for the project, and any session of the project can be given it." : ""}`;
    if (capture === "unanswered")
        return "Eidnara cannot tell now whether capture is on, since your settings file gave no answer in time.";
    return captureRefusalText(status, offers);
}

/** The notice of a line that was passed over since no listing names its command. Of the line it holds the name alone.
 * An earlier process can have read the line, and nothing tells this one. */
export function unlistedCommandNotice(name: string): string {
    return `A line you typed behind /${name} may not have been read for memory: that command is no longer listed. Type the rule as a message of its own to keep it.`;
}

/** What the status says of the `count` messages passed over so. */
export function unreadCommandLinesText(count: number | undefined): string | undefined {
    if (!count) return undefined;
    return count === 1
        ? "1 typed line was passed over: its command is no longer listed."
        : `${count} typed lines were passed over: their commands are no longer listed.`;
}

const DAY_MS = 24 * 60 * 60 * 1000;
/** Three days are left then, and a weekend alone is no reason to speak. */
const UNREAD_DAYS_BEFORE_NOTICE = 4;
/** `/reload` of Pi evaluates this module anew, and each directory of OpenCode has its own instance of the plugin. */
const UNREAD_NOTICE_SHOWN = Symbol.for("eidnara.unread-notice-shown");
const FAILED_EXTRACTION_NOTICE_SHOWN = Symbol.for("eidnara.failed-extraction-notice-shown");

/** Whether the user could see a notice. */
type Shown = boolean | Promise<boolean>;

/** Gives `show` the notice until it has answered once in this process that the user could see it. Where that takes a
 * while, no other pass tells it meanwhile. */
function showOnce(latch: symbol, notice: string, show: (notice: string) => Shown): void {
    const shown = globalThis as Record<symbol, unknown>;
    if (shown[latch] === true) return;
    const settle = (isShown: boolean) => {
        shown[latch] = isShown;
    };
    const isShown = show(notice);
    settle(isShown !== false);
    if (typeof isShown !== "boolean") void isShown.then(settle, () => settle(false));
}

/** The part of the user's settings that says whether a model reads what is said, and which. */
interface SummarizerConfig {
    history_summarizer?: unknown;
}

/**
 * Text that waits and that no model has read. `model` is the one that gave no answer; without it none is configured,
 * or the user has turned the summarizer off in `config`.
 */
export interface UnreadText {
    oldestAtMs: number;
    model?: string;
    config?: SummarizerConfig;
}

/**
 * Tells the user, once in a process, when what no model has read since `oldestAtMs` can be dropped. `show` answers
 * whether the user could see it.
 */
export function noticeUnreadText(
    { oldestAtMs, model, config = {} }: UnreadText,
    show: (notice: string) => Shown,
): void {
    const days = Math.floor((Date.now() - oldestAtMs) / DAY_MS);
    if (days < UNREAD_DAYS_BEFORE_NOTICE) return;
    const isTurnedOff = isSummarizerTurnedOff(config);
    // One message alone can be without an answer, where the provider refuses it each time, while all others are read.
    const none = isTurnedOff ? SUMMARIZER_DISABLED : "no model is set for that";
    const why =
        model === undefined
            ? `Eidnara cannot make memories of what you say yet, because ${none}.`
            : `Eidnara gets no answer from ${model} about what it should make memories of.`;
    const way = isTurnedOff
        ? `To have them, take history_summarizer.disable out of it${andAModel(config.history_summarizer)}.`
        : `To have them, run \`eidnara setup\` and answer \`${CHOOSE_MODEL_ANSWER}\`.`;
    const ways =
        model === undefined
            ? `If you want no memories, set memory.auto_capture to false in eidnara.jsonc. ${way}`
            : `Check your key or sign-in for that model, and that its account has credit left. For another one, run \`eidnara setup\` and answer \`${CHOOSE_MODEL_ANSWER}\`.`;
    const notice = `${why} The oldest message has waited ${days} days. Eidnara can drop one after more than seven days once you have worked in its project with its harness for an hour, and after 30 in any case. ${ways}`;
    showOnce(UNREAD_NOTICE_SHOWN, notice, show);
}

/** Tells the user, once in a process, why an extraction failed. It names no project, no model and no message. */
export function noticeFailedExtraction(
    { code, isKeyRefused }: NativeCaptureError,
    show: (notice: string) => Shown,
): void {
    let cause = "the model's provider gave no answer";
    if (isKeyRefused) cause = "the provider refused the key";
    if (code === "model_failed" || code === "output_limit") cause = "the model failed on a message";
    const notice = `Eidnara could not read your last messages for memory: ${cause}. What still waits is tried again. \`/eidnara-status\` says how many.`;
    showOnce(FAILED_EXTRACTION_NOTICE_SHOWN, notice, show);
}

/**
 * For a footer and a status, where the plugin's own load reads memory as off. A footer cuts what is longer than its line,
 * so the key and the file come first. It promises nothing for later: a session resumed with memory on again offers its
 * messages of the last 48 hours.
 */
export function memoryOffNotice(config: KernelClientConfig): string | undefined {
    return config.memory?.enabled === false
        ? `Memory is off (${memoryOffCause(config.memoryOffSources)}), and nothing you say in this session is stored as a memory while it is off.`
        : undefined;
}

/** `memoryOffNotice` for a text that Pi's session or the log keeps: each file by its name, with no directory. */
export function storedMemoryOffNotice(config: KernelClientConfig): string | undefined {
    const memoryOffSources = config.memoryOffSources?.map((source) => ({
        ...source,
        shownPath: basename(source.shownPath),
    }));
    return memoryOffNotice({ ...config, memoryOffSources });
}

/**
 * What a load logs where it leaves `eidnara_memory` out: the user's own file holds a written `false`. With a project's no,
 * or a file that could not be read, there is none, and the tool stays and says why it refuses.
 */
export function memoryToolLeftOut({ memoryOffSources }: LoadedOffSources): string | undefined {
    const file = memoryOffSources?.find(({ tier, unread }) => tier === "user" && !unread);
    return (
        file &&
        `memory is off in your own file ${basename(file.shownPath)}: eidnara_memory is not offered`
    );
}

/** Whether memory is off since a settings file could not be read, and not by a switch that somebody wrote. */
export function isMemoryOffUnread(config: KernelClientConfig): boolean {
    return config.memoryOffSources?.some(({ unread }) => unread) === true;
}

/**
 * Whether the project's file that an instance of `directory` loaded counts for a session that OpenCode has in `named`. A
 * terminal can open a session of another project, and one whose directory could not be read is taken for such a one.
 */
export function isOfLoadedProject(named: string | undefined, directory: string): boolean {
    return named !== undefined && sessionConfigRoot(named) === sessionConfigRoot(directory);
}

/**
 * `memoryOffNotice` by the files that count for a session: the user's own for each, the project's where it `isOfProject`.
 * One of them that could not be read makes it `unread`, also beside a `false`; else it is `written`. It is empty where
 * none of them holds a `false` and each could be read. With `isStored` each file goes by its name alone.
 */
export function sessionMemoryOff(
    config: KernelClientConfig,
    isOfProject: boolean,
    isStored = false,
): { unread?: string; written?: string } {
    const memoryOffSources = config.memoryOffSources?.filter(
        ({ tier }) => isOfProject || tier === "user",
    );
    if (!memoryOffSources?.length) return {};
    const notice = isStored ? storedMemoryOffNotice : memoryOffNotice;
    const said = notice({ ...config, memoryOffSources });
    return isMemoryOffUnread({ memoryOffSources }) ? { unread: said } : { written: said };
}

/**
 * The memory-off sentence of a status, which gives way where {@link memoryStatusText} says `projectOff` of the same
 * answer: that names the file too, and also what its no leaves open for later.
 */
export function memoryOffBeside(
    status: unknown,
    memoryOff: string | undefined,
    projectOff: string | undefined,
): string | undefined {
    return projectOff !== undefined && saysCaptureOff(status) ? undefined : memoryOff;
}

/**
 * Memory extraction requires a summarizer model even when auto-capture is enabled. `admission` is the loader's word on the
 * files that `config` came from: of a refused one the user is told that, and not to choose a model.
 */
export function memoryExtractionNotice(
    config: {
        memory?: { enabled?: boolean; auto_promote?: boolean; auto_capture?: boolean };
        history_summarizer?: unknown;
    },
    admission: ConfigAdmission,
): string | undefined {
    const cause = emptyChainCause(config.history_summarizer);
    if (cause === undefined || !memoryAutoCaptureEnabled(config)) return undefined;
    if (admission.status === "unresolved") return SETTINGS_REFUSED_NOTICE;
    return isSummarizerTurnedOff(config)
        ? `${SUMMARIZER_DISABLED_NOTICE} ${messagesWaitWhileOff(config.history_summarizer)}`
        : MEMORY_EXTRACTION_WAITS_NOTICE;
}

/** {@link memoryExtractionNotice} for a session that the plugin runs in `directory`, where the load's no may stand no longer. */
export function currentExtractionNotice(
    config: Parameters<typeof memoryExtractionNotice>[0] & LoadedOffSources,
    admission: ConfigAdmission,
    directory: string,
): string | undefined {
    const notice = memoryExtractionNotice({ ...config, memory: undefined }, admission);
    // The files are read only where there is something to say.
    return notice && !captureNoStands(config, directory, directory) ? notice : undefined;
}

/** The line of a footer in the place of {@link memoryExtractionNotice}. */
export function memoryExtractionStatus(
    ...[config, admission]: Parameters<typeof memoryExtractionNotice>
): string | undefined {
    if (memoryExtractionNotice(config, admission) === undefined) return undefined;
    if (admission.status === "unresolved") return SETTINGS_REFUSED_STATUS;
    return isSummarizerTurnedOff(config)
        ? MEMORY_EXTRACTION_OFF_STATUS
        : MEMORY_EXTRACTION_WAITS_STATUS;
}

export function isSummarizerTurnedOff(config: SummarizerConfig): boolean {
    return emptyChainCause(config.history_summarizer) === SUMMARIZER_DISABLED;
}

export interface CaptureSourceOptions {
    /** Epoch milliseconds; messages created before this are skipped. Undated messages stay. */
    notBefore?: number;
}

export interface PiCaptureSourceOptions extends CaptureSourceOptions {
    /**
     * What this process paired with a user entry, `undefined` where it paired nothing. Its text
     * outranks that of a record among the entries read.
     */
    typed?: (entryId: string) => PiTyped | undefined;
    /** The user entry ahead of the entries read, which an answer at their start answers. */
    asked?: string;
}

/** `undefined` means the age is unknown, which never excludes a message. */
function createdAtMs(value: unknown): number | undefined {
    if (typeof value === "number") return Number.isFinite(value) ? value : undefined;
    if (typeof value === "string") {
        const parsed = Date.parse(value);
        return Number.isNaN(parsed) ? undefined : parsed;
    }
    return undefined;
}

function tooOld(createdAt: number | undefined, notBefore: number | undefined): boolean {
    return createdAt !== undefined && notBefore !== undefined && createdAt < notBefore;
}

/** `value` where it is a time that the wire takes: a safe integer from 0. */
function wireTime(value: unknown): number | undefined {
    return Number.isSafeInteger(value) && (value as number) >= 0 ? (value as number) : undefined;
}

/**
 * The wire's time of a message, which its harness created at `createdAt`: the time at which the user
 * typed it, where the plugin knows an earlier one. The daemon refuses a request with any but a safe
 * integer from 0.
 */
function saidAt(
    createdAt: number | undefined,
    typedAt?: number,
): Pick<CaptureMessage, "created_at_ms"> {
    const said = earliest([wireTime(createdAt), typedAt]);
    return said === undefined ? {} : { created_at_ms: said };
}

/** The text of a Pi message's text blocks, joined by newlines as the daemon's capture joins them. */
export function piMessageText(message: { content?: unknown }): string {
    return typeof message.content === "string"
        ? message.content
        : Array.isArray(message.content)
          ? message.content
                .flatMap((part: unknown) => {
                    const block = record(part);
                    return block?.type === "text" && typeof block.text === "string"
                        ? [block.text]
                        : [];
                })
                .join("\n")
          : "";
}

/**
 * Native text only: no tool results, reasoning, synthetic summaries, or failed responses. A user
 * entry offers what counts as typed, as Pi's `input` event gave it ({@link piTypedWords}) or, for a message
 * `/eidnara-aug` sent, the prompt given to the command: the pairing `typed` kept in this
 * process, else the latest record among `entries` that names the entry with another text than the
 * stored one ({@link piUserOffer}), else the stored text.
 */
export function* piCaptureMessages(
    entries: Iterable<unknown>,
    options: PiCaptureSourceOptions = {},
): Generator<CaptureMessage> {
    const read = [...entries];
    const records = piTypedRecords(read);
    let asked = options.asked;
    for (const value of read) {
        const entry = record(value);
        const message = record(entry?.message);
        if (entry?.type !== "message" || typeof entry.id !== "string" || !message) continue;
        if (message.role !== "user" && message.role !== "assistant") continue;
        if (message.role === "user") asked = entry.id;
        if (
            message.role === "assistant" &&
            (message.stopReason === "error" || message.stopReason === "aborted")
        )
            continue;
        if (
            tooOld(
                createdAtMs(entry.timestamp) ?? createdAtMs(message.timestamp),
                options.notBefore,
            )
        )
            continue;
        const stored = piMessageText(message);
        const { text, at }: PiTyped =
            message.role === "user"
                ? piUserOffer(stored, options.typed?.(entry.id), records.get(entry.id) ?? [])
                : { text: stored };
        // The message's own time ahead of its entry's: the entry of an answer is written at its end.
        const said = saidAt(createdAtMs(message.timestamp) ?? createdAtMs(entry.timestamp), at);
        const answers = message.role === "assistant" && asked ? { answers: asked } : {};
        if (text?.trim()) yield { id: entry.id, role: message.role, text, ...said, ...answers };
    }
}

/** OpenCode records creation time under `time.created`, `time_created`, or `timeCreated`. */
function openCodeCreatedAtMs(info: Record<string, unknown>): number | undefined {
    return (
        createdAtMs(record(info.time)?.created) ??
        createdAtMs(info.time_created) ??
        createdAtMs(info.timeCreated)
    );
}

/**
 * Complete OpenCode conversation records; ignored/synthetic text is not source evidence. Each
 * message offers its own text ({@link openCodeOwnMessages}); a completed `question` part of an
 * assistant message then offers what the user typed as its answers, whether that message ended,
 * failed or still runs, by the time of the answer.
 */
export function* openCodeCaptureMessages(
    messages: Iterable<unknown>,
    options: OpenCodeCaptureOptions & {
        /** The session captured; a message's own `sessionID` where absent. */
        sessionId?: string;
    } = {},
): Generator<CaptureMessage> {
    for (const value of messages) {
        const message = record(value);
        const info = record(message?.info);
        if (!info || typeof info.id !== "string" || !Array.isArray(message?.parts)) continue;
        if (info.role !== "user" && info.role !== "assistant") continue;
        if (info.summary === true) continue;
        yield* openCodeOwnMessages(info.id, info.role, info, message.parts, options);
        if (info.role !== "assistant") continue;
        const sessionId = options.sessionId ?? info.sessionID;
        for (const part of message.parts)
            if (record(part)?.messageID === info.id)
                yield* openCodeQuestionAnswers(part, sessionId, options);
    }
}

type OpenCodeCaptureOptions = CaptureSourceOptions & {
    commands?: ReadonlySet<string>;
    /** Hears a message's id and its command's name, up to the first white space or control character of the line, and
     * no name where no word stands behind it. */
    unknown?: (id: string, name: string | undefined) => void;
    /** Whether the host serves an editor, which attaches files and selections as text parts. */
    editor?: boolean;
};

/**
 * What a message itself offers. A user message offers what each of its text parts' marks says, as
 * `typedMark` reads them: the words the user typed behind a command's name in place of its body,
 * once for the message, or nothing; a message with no mark that counts offers its stored text, less what
 * `userWords` leaves out. Behind it comes the comment of each of its line-comment parts, which a
 * message that nobody typed, or of a command not in `commands`, keeps back too. `unknown` hears the id
 * of each message that offers nothing only for a line of such a command, which a later listing may name.
 */
function* openCodeOwnMessages(
    id: string,
    role: CaptureMessage["role"],
    info: Record<string, unknown>,
    stored: readonly unknown[],
    options: OpenCodeCaptureOptions,
): Generator<CaptureMessage> {
    if (info.error !== undefined) return;
    if (role === "assistant" && typeof record(info.time)?.completed !== "number") return;
    const createdAt = openCodeCreatedAtMs(info);
    if (tooOld(createdAt, options.notBefore)) return;
    const parts = stored.flatMap((part) => {
        const block = sourceTextPart(part);
        return block ? [block] : [];
    });
    const typedAt =
        role === "user"
            ? earliest(parts.map((part) => wireTime(record(part.metadata)?.[TYPED_AT])))
            : undefined;
    const said = saidAt(createdAt, typedAt);
    const marks =
        role === "user"
            ? parts.map((part) =>
                  typedMark(record(part.metadata)?.[TYPED_RECORD], options.commands),
              )
            : [];
    // One part's `false`, or line of an unknown command, offers nothing, whatever the other
    // parts hold; only the second may offer the typed words once a listing names the command.
    if (marks.includes(false)) return;
    const unlisted = marks.find((mark) => typeof mark === "object");
    if (unlisted) {
        options.unknown?.(id, unlisted.name);
        return;
    }
    // The words behind the command's name stand for the whole message, so its body is not read.
    const typed = marks.find((mark): mark is string => typeof mark === "string");
    const words = () =>
        role === "user"
            ? parts.flatMap((part) => userWords(part, options.editor === true))
            : parts.map((part) => part.text);
    const text = typed ?? words().join("\n");
    const answers =
        role === "assistant" && typeof info.parentID === "string" ? { answers: info.parentID } : {};
    if (text.trim()) yield { id, role, text, ...said, ...answers };
    if (role !== "user") return;
    for (const value of stored) {
        const part = record(value);
        const comment = lineComment(part);
        if (!part || comment === undefined || blank(comment) || hasPluginMarker(part)) continue;
        const partId = part.id;
        if (typeof partId !== "string") continue;
        yield { id: `opencode-line-comment#${partKey(partId)}`, role, text: comment, ...said };
    }
}

/** A part's id as a capture id holds it: itself where it is plain, else its SHA-256. */
function partKey(id: string): string {
    return /^[A-Za-z0-9_-]{1,128}$/.test(id) ? id : createHash("sha256").update(id).digest("hex");
}

/**
 * The user's comment, where a part is an app's comment on a line: a text part that is not ignored
 * and holds the comment as a string under `metadata.opencodeComment.comment`. The app posts it
 * synthetic, with a sentence of its own around the comment as the part's text.
 */
function lineComment(value: unknown): string | undefined {
    const part = record(value);
    if (part?.type !== "text" || (part.ignored !== undefined && part.ignored !== false))
        return undefined;
    const comment = record(record(part.metadata)?.opencodeComment)?.comment;
    return typeof comment === "string" ? comment : undefined;
}

/** Each question's text and its options' labels; `undefined` for a value of another shape. */
function askedQuestions(value: unknown): { question: string; labels: Set<string> }[] | undefined {
    if (!Array.isArray(value)) return undefined;
    const asked: { question: string; labels: Set<string> }[] = [];
    for (const item of value) {
        const entry = record(item);
        if (typeof entry?.question !== "string" || !Array.isArray(entry.options)) return undefined;
        const labels = entry.options.map((option: unknown) => record(option)?.label);
        if (!labels.every((label): label is string => typeof label === "string")) return undefined;
        asked.push({ question: entry.question, labels: new Set(labels) });
    }
    return asked;
}

function isAnswerList(value: unknown): value is string[][] {
    return (
        Array.isArray(value) &&
        value.every(
            (given) => Array.isArray(given) && given.every((text) => typeof text === "string"),
        )
    );
}

/** The sentence OpenCode 1.19 and 2.5 hand the agent for the answers to its `question` tool. */
function questionOutput(asked: readonly { question: string }[], answers: string[][]): string {
    const pairs = asked.map(({ question }, index) => {
        const given = answers[index] ?? [];
        return `"${question}"="${given.length > 0 ? given.join(", ") : "Unanswered"}"`;
    });
    return `User has answered your questions: ${pairs.join(", ")}. You can now continue with the user's answers in mind.`;
}

/**
 * What the user typed in answer to OpenCode's `question` tool, one message per typed answer and
 * none for a chosen option, whose words are the agent's. The part has to be the tool's completed
 * call in `sessionId`, with one list of answers per question and the output OpenCode writes for
 * exactly those: a part that a plugin changed, or whose output the host cut, offers nothing.
 */
export function openCodeQuestionAnswers(
    value: unknown,
    sessionId: unknown,
    options: CaptureSourceOptions = {},
): CaptureMessage[] {
    const part = record(value);
    const state = record(part?.state);
    if (part?.type !== "tool" || part.tool !== "question") return [];
    if (state?.status !== "completed") return [];
    if (typeof part.sessionID !== "string" || part.sessionID !== sessionId) return [];
    if (typeof part.id !== "string" || typeof part.messageID !== "string") return [];
    if (typeof part.callID !== "string") return [];
    const end = record(state.time)?.end;
    if (typeof end !== "number" || !Number.isSafeInteger(end) || end < 0) return [];
    if (tooOld(end, options.notBefore)) return [];
    const asked = askedQuestions(record(state.input)?.questions);
    const answers = record(state.metadata)?.answers;
    if (!asked || !isAnswerList(answers) || answers.length !== asked.length) return [];
    if (state.output !== questionOutput(asked, answers)) return [];
    const key = partKey(part.id);
    const typed: CaptureMessage[] = [];
    answers.forEach((given, question) => {
        given.forEach((text, answer) => {
            if (asked[question]?.labels.has(text) || blank(text)) return;
            const id = `opencode-question-answer#${key}#${question}#${answer}`;
            typed.push({ id, role: "user", text, ...saidAt(end) });
        });
    });
    return typed;
}

/**
 * The first line OpenCode 1.19 writes over a file or selection an editor attached, alone on its line
 * in brackets: the absolute path, with an optional line number, or the URI. Two of its shapes are
 * left to the user's words, since typed text has them too: a path that holds `] `, and a URI with
 * white space, a capital in its scheme or a scheme of one letter.
 */
const EDITOR_ATTACHMENT = /^\[(?:(?:\/|[A-Za-z]:[\\/])(?:(?!\] )[^\n])*|[a-z][a-z0-9+.-]+:\S+)\]\n/;

/** The key of the record on a part that an editor attached, whose value is `true` ({@link markEditorAttachments}). */
const ATTACHMENT_RECORD = "eidnara-attachment";

/**
 * Records on each part of a message in which an editor attached a file or a selection that nobody typed it. A process
 * that reads the session later, such as a terminal, is not told that an editor sent the message.
 */
export function markEditorAttachments(parts: Iterable<unknown>): void {
    for (const value of parts) {
        const part = sourceTextPart(value);
        if (part && EDITOR_ATTACHMENT.test(part.text))
            part.metadata = { ...record(part.metadata), [ATTACHMENT_RECORD]: true };
    }
}

/**
 * The user's words in a text part of their message, as far as marks and shapes tell: nothing of a
 * part a plugin marked as its own or of a file or selection an editor attached, and the rest without
 * the blocks plugins put into it. OpenCode says of no part who wrote it, so plain text that a plugin
 * adds counts as the user's.
 */
function userWords(part: Record<string, unknown> & { text: string }, editor: boolean): string[] {
    const isAttached =
        record(part.metadata)?.[ATTACHMENT_RECORD] === true ||
        (editor && EDITOR_ATTACHMENT.test(part.text));
    if (hasPluginMarker(part) || isAttached) return [];
    const text = removeInjectedBlocks(part.text);
    return text === "" && part.text !== "" ? [] : [text];
}

/**
 * Where an attachment begins in the arguments of an editor's command. OpenCode 1.19 joins the text
 * parts of an editor's message that opens with a slash and makes each run of white space one space,
 * so the attachment's first line ends there at a space, or with the text. The bounds keep the
 * search short in a long text; no path that a system opens is longer.
 */
const EDITOR_ATTACHMENT_IN_ARGUMENTS =
    /\[(?:(?:\/|[A-Za-z]:[\\/]).{0,4200}?|[a-z][a-z0-9+.-]+:\S{1,4200}?)\](?: |$)/;

/**
 * The part of an editor's command arguments that the user typed: what stands ahead of the first
 * attachment. Nothing tells what they typed behind one from its text, so that goes with it.
 */
function withoutAttachments(args: string): string {
    const start = args.search(EDITOR_ATTACHMENT_IN_ARGUMENTS);
    return start < 0 ? args : args.slice(0, start).trimEnd();
}

/** A text part of the message's own: neither synthetic nor ignored, and no line comment. */
function sourceTextPart(value: unknown): (Record<string, unknown> & { text: string }) | undefined {
    const part = record(value);
    // A flag that is present and not `false` marks the part, whatever its type.
    return part?.type === "text" &&
        (part.ignored === undefined || part.ignored === false) &&
        (part.synthetic === undefined || part.synthetic === false) &&
        lineComment(part) === undefined &&
        typeof part.text === "string"
        ? (part as Record<string, unknown> & { text: string })
        : undefined;
}

/**
 * The shape of a command's typed line, which both readers of the mark test: a slash and then a
 * character that is no white space as JavaScript's `\s` reads it.
 */
const COMMAND_LINE = /^\/\S/;

/**
 * What a part's mark says. The server takes a posted part's metadata as it stands, so a mark
 * counts only where it is `false`, which says nobody typed the message, or a command line:
 * - of the line of a known command, `/<name>` and, after a space, its arguments, the arguments are
 *   the typed text ({@link offeredBehind}), empty where there are none;
 * - `false` is `false`, and a line of that shape that names no known command (one this instance
 *   may not know) gives its name up to the first white space or control character, `undefined`
 *   where no word stands behind white space, so a bare name that holds white space reads as a
 *   name with words; each offers nothing for the message;
 * - any other value is `undefined`, which leaves the part's stored text offered.
 */
function typedMark(
    value: unknown,
    commands: ReadonlySet<string> | undefined,
): string | false | { name: string | undefined } | undefined {
    if (value === false) return false;
    if (typeof value !== "string") return undefined;
    // OpenCode names a command in a subdirectory with a slash, so the line is matched by its name.
    let words: string | undefined;
    for (const name of commands ?? []) {
        if (value !== `/${name}` && !value.startsWith(`/${name} `)) continue;
        const behind = offeredBehind(name, value.slice(name.length + 2), value);
        // Where two known names fit, the longer rest leaves every word that can have been typed.
        if (words === undefined || behind.length > words.length) words = behind;
    }
    if (words !== undefined || !COMMAND_LINE.test(value)) return words;
    return { name: /\s\S/.test(value) ? /^\/([^\s\p{Cc}]*)/u.exec(value)?.[1] : undefined };
}

/**
 * Marks each text part of a command the user typed with the typed line, `/<name>` and, where they
 * are not blank, a space and the arguments; synthetic and ignored parts stay unmarked. The line of a
 * name that is empty or led by white space fails the readers' shape: the daemon would read it as
 * no record and admit the body as the user's, and a process whose listing lacks the name would
 * offer the body, so such a command's parts are marked not typed. OpenCode stores a part's
 * metadata with the part and hands it to no model.
 *
 * With `editor` the line leaves out what an editor attached, which OpenCode hands over inside the
 * arguments.
 *
 * A command that runs in a subagent has one `subtask` part, which takes no metadata. Where no text
 * part took the mark beside it, the arguments are not blank and the line has the readers' shape,
 * the arguments are returned: no later read of the message offers them.
 */
export function markOpenCodeCommandParts(
    command: string,
    args: string | undefined,
    parts: readonly unknown[],
    editor = false,
): string | undefined {
    const words = editor ? withoutAttachments(args ?? "") : args;
    const typed = words?.trim() ? ` ${words}` : "";
    const line = `/${command}${typed}`;
    const marked = markOpenCodeParts(COMMAND_LINE.test(line) ? line : false, parts);
    const subtask = parts.some((part) => record(part)?.type === "subtask");
    if (!COMMAND_LINE.test(line) || !subtask || !words?.trim() || marked) return undefined;
    return offeredBehind(command, words, line);
}

/**
 * The metadata of the message that `/eidnara-aug` sends in an editor: its typed line as the mark,
 * where the prompt holds an attachment, else `undefined`, which leaves the whole prompt offered.
 */
export function editorPromptMark(prompt: string): Record<string, unknown> | undefined {
    const typed = withoutAttachments(prompt);
    return typed === prompt ? undefined : { [TYPED_RECORD]: `/eidnara-aug ${typed}`.trimEnd() };
}

/**
 * Marks each text part of a message nobody typed with `false`, over a command's line; synthetic
 * and ignored parts stay unmarked.
 */
export function markOpenCodeUntypedParts(parts: Iterable<unknown>): void {
    markOpenCodeParts(false, parts);
}

/** Whether a part took the mark. */
function markOpenCodeParts(mark: string | false, parts: Iterable<unknown>): boolean {
    let marked = false;
    for (const value of parts) {
        const part = sourceTextPart(value);
        if (!part) continue;
        part.metadata = { ...record(part.metadata), [TYPED_RECORD]: mark };
        marked = true;
    }
    return marked;
}

/** The id of the last message whose text can no longer change: a user message, or an
 * assistant message that completed or failed. An in-progress message never advances it. */
export function openCodeLastFinalMessageId(messages: Iterable<unknown>): string | undefined {
    let last: string | undefined;
    for (const value of messages) {
        const info = record(record(value)?.info);
        if (!info || typeof info.id !== "string") continue;
        if (
            info.role === "user" ||
            info.error !== undefined ||
            typeof record(info.time)?.completed === "number"
        )
            last = info.id;
    }
    return last;
}

/** The messages of `tail` after the one with id `since`, or from the one with id `from` on where that
 * comes first. A tail that is not exactly `limit` long is the whole transcript. `undefined` means that
 * one of them fell off a full tail, so the caller must read the whole transcript. */
export function openCodeMessagesSince(
    tail: unknown[],
    since: string,
    limit: number,
    from?: string,
): unknown[] | undefined {
    const indexOf = (id: string) =>
        tail.findIndex((value) => record(record(value)?.info)?.id === id);
    const next = indexOf(since) + 1;
    const again = from === undefined ? next : indexOf(from);
    if (tail.length === limit && (next === 0 || again < 0)) return undefined;
    return tail.slice(again < 0 ? next : Math.min(next, again));
}

function stateOf(response: unknown): string | undefined {
    return response !== null &&
        typeof response === "object" &&
        "state" in response &&
        typeof response.state === "string"
        ? response.state
        : undefined;
}

export interface NativeCaptureWork {
    model: string;
    system: string;
    prompt: string;
    maxOutputTokens: number;
    maxOutputBytes: number;
    maxDurationMs: number;
}

/**
 * What the harness says a call took, in the four counts of the wire's `usage`: `input` without the two
 * cache counts, `output` with the model's reasoning. The daemon counts the call for the project with them.
 */
interface NativeCaptureUsage {
    input: number;
    output: number;
    cache_read: number;
    cache_write: number;
}

export type NativeCaptureExecutor = (
    work: NativeCaptureWork,
    signal: AbortSignal,
    /** Hears what the harness says the call took, also one whose answer was cut. The pump hands it to the daemon with
     * the submit. */
    reportUsage?: (usage: NativeCaptureUsage) => void,
) => Promise<{ model: string; text: string }>;

/**
 * Only these content-free failures cross back into daemon state or UI logs. The daemon counts an extraction's
 * `model_failed` and `output_limit` as failures of the model, which can end the typed turn's extraction, and
 * the other two as none. Where a call fails, the pump reports an abort by its caller as `cancelled`, whatever the
 * executor threw. Else it reports an error of any other class, and its own time limit, as `provider_unavailable`.
 */
export class NativeCaptureError extends Error {
    constructor(
        readonly code: "provider_unavailable" | "model_failed" | "output_limit" | "cancelled",
        /** What stands in the way and the user can change, for their screen alone: our words and the model of the lease. */
        readonly obstacle?: string,
        /** Of `provider_unavailable`: the provider refused the key. The notice alone goes by it. */
        readonly isKeyRefused = false,
    ) {
        super(`Native memory capture: ${code}`);
    }
}

const LEASE_PATTERN = /^[a-f0-9]{32}$/;

/** Harness ceilings; the daemon may lower any bound but never raise one past these. */
const MAX_OUTPUT_TOKENS = 8192;
const MAX_OUTPUT_BYTES = 128 * 1024;
const MAX_DURATION_MS = 90_000;

function boundedInteger(value: unknown, ceiling: number): value is number {
    return (
        typeof value === "number" && Number.isSafeInteger(value) && value > 0 && value <= ceiling
    );
}

/** The lease of a malformed work response, when its shape alone is valid. */
function leaseOf(response: unknown): string | undefined {
    const lease = record(response)?.lease;
    return typeof lease === "string" && LEASE_PATTERN.test(lease) ? lease : undefined;
}

function nativeWork(response: unknown): { lease: string; work: NativeCaptureWork } {
    const value = record(response);
    if (
        !value ||
        typeof value.lease !== "string" ||
        !LEASE_PATTERN.test(value.lease) ||
        typeof value.model !== "string" ||
        !value.model.includes("/") ||
        value.model.length > 512 ||
        typeof value.system !== "string" ||
        Buffer.byteLength(value.system) > 32 * 1024 ||
        typeof value.prompt !== "string" ||
        Buffer.byteLength(value.prompt) > 240 * 1024 ||
        !boundedInteger(value.max_output_tokens, MAX_OUTPUT_TOKENS) ||
        !boundedInteger(value.max_output_bytes, MAX_OUTPUT_BYTES) ||
        !boundedInteger(value.max_duration_ms, MAX_DURATION_MS)
    ) {
        throw new Error("Invalid native capture work response");
    }
    return {
        lease: value.lease,
        work: {
            model: value.model,
            system: value.system,
            prompt: value.prompt,
            maxOutputTokens: value.max_output_tokens,
            maxOutputBytes: value.max_output_bytes,
            maxDurationMs: value.max_duration_ms,
        },
    };
}

/** What the user is told where capture came on again behind a no. The daemon cannot say whose doing that was: the file can
 * have been edited, by the user or by another, it can be gone, or one of the other name can stand before it. */
export function captureCameOnNotice(connectionFile: string | undefined): string {
    const own = connectionFile === undefined ? resolveEidnaraUserConfigPath() : undefined;
    const file =
        own === undefined
            ? "the configuration file of the daemon that `host.connection_file` names"
            : `your configuration file (most likely ${shownFilePath(own)})`;
    const why =
        own === undefined || existsSync(own)
            ? `${file} turns it off no longer`
            : `${file} is not there, and without one it is on`;
    return (
        `Eidnara takes what you say into memory again. It was off, and ${why}. ` +
        // The review of single memories can read from another store what was said meanwhile.
        "Capture passes over what you said while it was off. " +
        "If you want it off, set memory.auto_capture to false in that file."
    );
}

/** What a process was started with, as far as the notice of an unread file goes by it. */
type UserFileConfig = Pick<AskedModelsConfig, "host" | "history_summarizer" | "memory_reviewer">;

/** What the user is told of a configuration file that the daemon cannot read. It is the daemon's own file, which another
 * user's can be where the settings name a daemon by its `connectionFile`. A key that nobody knows is named, by this
 * process's own look at the file where its own daemon reads it. The review is named where one was on as this process was
 * started, since the file as it stands may give no answer. */
function unreadConfigurationNotice(config: UserFileConfig): string {
    const connectionFile = config.host?.connection_file;
    const reviews = connectionFile === undefined && activeReviewer(config) !== undefined;
    const rests = reviews
        ? "takes nothing of what you say into memory, makes no new summary and reviews no memory"
        : "takes nothing of what you say into memory and makes no new summary";
    // The review of single memories can read from another store what was said meanwhile.
    const later = reviews
        ? "Capture passes over what you say until then, also once the file is right."
        : "What you say until then is not read later either.";
    const refusal = connectionFile === undefined ? unknownUserKeyRefusal() : undefined;
    if (refusal !== undefined) return `${refusal} Until then Eidnara ${rests}. ${later}`;
    const [file, doctor] =
        connectionFile === undefined
            ? [
                  `your configuration file (most likely ${likelyUserFile()})`,
                  "`eidnara doctor` says what is wrong with the file. A daemon started with another " +
                      "`XDG_CONFIG_HOME` or `HOME` reads it there.",
              ]
            : [
                  "the configuration file of the daemon that `host.connection_file` names",
                  "To see what is wrong with the file, run `eidnara doctor` with the `XDG_CONFIG_HOME` and `HOME` of " +
                      "that daemon.",
              ];
    return (
        `Eidnara cannot read ${file} or does not know a key in it, so it ${rests} until that file is right. ` +
        `${later} ${doctor}`
    );
}

/** The daemon's answer names no file. This process looks where its own daemon does, unless the two were started with
 * other bases. */
export function likelyUserFile(): string {
    const own = resolveEidnaraUserConfigPath();
    return own === undefined ? "$XDG_CONFIG_HOME/eidnara/eidnara.jsonc" : shownFilePath(own);
}

/** The states behind which the daemon has read the file. `pending` can come ahead of the question, and `disabled` from
 * a session that was opened with capture off or a file that did not answer in time. */
const FILE_WAS_READ = new Set(["accepted", "ready", "work"]);

/** `client` for the calls of capture, which gives `show` what the daemon's answers say of the user's switch.
 *
 * - The daemon cannot read the file. It answers `disabled` then as behind the user's own no, and `unread` tells the two
 *   apart. The notice comes once, and once more where the file was read in between.
 * - Capture came on again behind a no, at `came_on_ms`. The daemon says so to each harness until one of them has told its
 *   user, which this client says then.
 *
 * A notice that `show` fails on, or answers `false` for since nobody was shown it, comes again with the next answer, and
 * `isFirst` is false then. A `show` that takes its time asks `holds` first, and only then for the words: the file can be
 * mended meanwhile, or be broken in another place, and capture can be off again, and nobody is to take the words for what
 * is so now. No call waits for it. */
export function tellingOfTheSwitch(
    client: Pick<RustModeModuleClient, "call">,
    config: UserFileConfig,
    show: (
        notice: () => string,
        isFirst: boolean,
        holds: () => boolean,
    ) => boolean | Promise<boolean>,
): Pick<RustModeModuleClient, "call"> {
    let stretch: { isTold: boolean } | undefined;
    let cameOn: { isTold: boolean; atMs: number } | undefined;
    /** Whether capture is off, by the latest answer that says so or that it came on. The others say nothing of it. */
    let isOff = false;
    const tell = async (
        told: { isTold: boolean },
        notice: () => string,
        isFirst: boolean,
        holds: () => boolean,
    ) => {
        told.isTold = true;
        try {
            told.isTold = await show(notice, isFirst, holds);
        } catch {
            // An interface that is gone stops no capture.
            told.isTold = false;
        }
        return told.isTold;
    };
    const tellCameOn = async (
        { sessionId, projectRoot }: Parameters<typeof client.call>[0],
        atMs: number,
    ) => {
        const isFirst = cameOn?.atMs !== atMs;
        if (isFirst) cameOn = { isTold: false, atMs };
        const told = cameOn;
        if (told === undefined || told.isTold) return;
        const holds = () => cameOn === told && !isOff;
        const notice = () => captureCameOnNotice(config.host?.connection_file);
        if (!(await tell(told, notice, isFirst, holds))) return;
        const method = "memory.capture";
        const body = { method, session_id: sessionId, project_root: projectRoot, told_ms: atMs };
        try {
            await client.call({ sessionId, projectRoot, method, body });
        } catch {
            // The next harness tells it once more then.
        }
    };
    return {
        call: async (request) => {
            const answer = await client.call(request);
            const cameOnMs = record(answer)?.came_on_ms;
            if (stateOf(answer) === "disabled") isOff = true;
            else if (typeof cameOnMs === "number") isOff = false;
            if (typeof cameOnMs === "number") void tellCameOn(request, cameOnMs);
            if (record(answer)?.unread !== true) {
                if (FILE_WAS_READ.has(stateOf(answer) ?? "")) stretch = undefined;
            } else if (!stretch?.isTold) {
                const isFirst = stretch === undefined;
                stretch ??= { isTold: false };
                const told = stretch;
                const holds = () => stretch === told;
                void tell(told, () => unreadConfigurationNotice(config), isFirst, holds);
            }
            return answer;
        },
    };
}

/** Bounds one flush to a fixed number of work items, readings and extraction batches alike; the
 * next flush resumes the rest. A window holds at most 32 sources, and a source's statement
 * reading and its change reading are each issued at most twice, so a flush that starts a full
 * window reaches its extraction. */
const FLUSH_MAX_WORK_ITEMS = 160;
/** An executor bounds its model call by `maxDurationMs`; the private session and instance
 * cleanup that follows a produced answer is bounded separately and must not discard it. */
const EXECUTOR_CLEANUP_GRACE_MS = 30_000;

/**
 * `"pending"` means the daemon retains work for a later flush: a `pending` or
 * `stale` reply, or the batch bound reached with work still flowing.
 * Only `store_failed`, `unavailable`, and malformed replies reject.
 */
export type MemoryCaptureFlushResult = "ready" | "disabled" | "pending";

function flushOutcome(state: string | undefined): MemoryCaptureFlushResult | "work" | "failed" {
    switch (state) {
        case "ready":
        case "disabled":
        case "work":
            return state;
        case "pending":
        case "stale":
            return "pending";
        default:
            return "failed";
    }
}

/**
 * What the daemon gave up, by an answer of it. The count takes a part of a long message for one. `unopened` of them waited
 * for their own session, which the daemon did not see ask for them. It does not see each one, so nothing is said of what
 * the user opened. `elsewhere` others still waited after more than thirty days, in another project or harness or in one that
 * the user was away from. A daemon that gives no times leaves them out.
 */
export interface GivenUp {
    count: number;
    unopened?: number;
    elsewhere?: number;
    firstAtMs?: number;
    lastAtMs?: number;
}

/** `given_up` of `answer` and what stands beside it, `undefined` without a count. */
export function givenUpIn(answer: unknown): GivenUp | undefined {
    const members = record(answer);
    const count = members?.given_up;
    if (!boundedInteger(count, Number.MAX_SAFE_INTEGER)) return undefined;
    const part = (value: unknown) => (boundedInteger(value, count) ? value : 0);
    return {
        count,
        unopened: part(members?.given_up_unopened),
        elsewhere: part(members?.given_up_elsewhere),
        firstAtMs: wireTime(members?.given_up_first_at_ms),
        lastAtMs: wireTime(members?.given_up_last_at_ms),
    };
}

/** The days of a loss, behind its count. */
function lossDays({ firstAtMs, lastAtMs }: GivenUp): string {
    if (firstAtMs === undefined || lastAtMs === undefined) return "";
    const [first, last] = [firstAtMs, lastAtMs].map((at) =>
        new Date(at).toLocaleDateString(undefined, { dateStyle: "medium" }),
    );
    return first === last ? ` on ${last}` : ` between ${first} and ${last}`;
}

/** What the user is told of a loss. It names no path, since the notice can reach any terminal. Where the user's file names a
 * model and some waited neither for their session nor elsewhere, its key is the first thing to check. That can be the wrong
 * step, since no answer of the daemon says why it gave one of these up. None reads anything where the user's `config` has
 * none. A status says that by itself, so `isStatus` leaves out what helps. A cut takes neither the count with its days nor
 * the step. */
function givenUpParts(loss: GivenUp, config?: SummarizerConfig, isStatus = false): NoticePart[] {
    const { count, unopened = 0, elsewhere = 0 } = loss;
    const cause = config && emptyChainCause(config.history_summarizer);
    const reader =
        cause === SUMMARIZER_DISABLED
            ? `No model reads them, because ${SUMMARIZER_DISABLED} in your eidnara.jsonc. Take that key out${andAModel(config?.history_summarizer)}, and what you say next is read.`
            : cause !== undefined
              ? "Run `eidnara setup` to choose the model that reads them."
              : "Check the key or sign-in of the summarizer model, and that its account has credit; for another model, run `eidnara setup`.";
    const parts: [text: string, rank: number, isSaid?: boolean][] = [
        [
            `Eidnara gave up on ${count} ${count === 1 ? "message or part of a long one" : "messages or parts of long ones"}${lossDays(loss)}: ` +
                "saving memories from them failed nine times, or they waited for more than seven days.",
            0,
        ],
        [
            `${unopened} of ${count} waited for ${unopened === 1 ? "its" : "their"} own session, since another one that asked ${OTHER_KEY}.`,
            3,
            unopened > 0,
        ],
        [`${elsewhere} of ${count} still waited after more than thirty days.`, 2, elsewhere > 0],
        [
            "What is due is read once you open its project in its harness, under the same `principal` or none, or behind a message.",
            4,
            elsewhere > 0 && cause === undefined && !isStatus,
        ],
        ["Capture saved no memory from them.", 1],
        [reader, 0, (cause !== undefined || count > unopened + elsewhere) && !isStatus],
    ];
    return parts.flatMap(([text, rank, isSaid = true]) => (isSaid ? [{ text, rank }] : []));
}

/** All of it, for the log. */
export const givenUpNotice = (...given: Parameters<typeof givenUpParts>): string =>
    wholeNotice(givenUpParts(...given));

/** The same as a notice that comes by itself. */
export const givenUpToast = (...given: Parameters<typeof givenUpParts>): string =>
    fitNotice(givenUpParts(...given));

/** By a symbol, for the reason of {@link UNREAD_NOTICE_SHOWN}. */
const LAST_LOSS_TOLD = Symbol.for("eidnara.last-loss-told");

/** Notes that a terminal of this process was shown `loss`, so that the daemon's second word on it is not shown there. */
export function noteLossTold(loss: GivenUp): void {
    (globalThis as Record<symbol, unknown>)[LAST_LOSS_TOLD] = loss;
}

function isLossTold({ count, lastAtMs }: GivenUp): boolean {
    const told = (globalThis as Record<symbol, unknown>)[LAST_LOSS_TOLD] as GivenUp | undefined;
    return lastAtMs !== undefined && told?.count === count && told.lastAtMs === lastAtMs;
}

/** The most memories the daemon names in one member of an answer. */
const MAX_NAMED_MEMORIES = 64;

/** The memories a `ready` or `pending` answer names in `member`, each once. In `rejected_repeats` the user of the
 * calling session stated the rule of a rejected or quarantined one again, and the daemon kept the repeat out. */
function namedMemories(response: unknown, member: string, form = /^mem_[0-9a-f]{32}$/): string[] {
    const ids = record(response)?.[member];
    if (!Array.isArray(ids)) return [];
    const memories = ids.filter((id) => typeof id === "string" && form.test(id));
    return [...new Set<string>(memories)].slice(0, MAX_NAMED_MEMORIES);
}

/** What the user is told of a correction: `notice` in the session where they made it, and `elsewhere` where only another
 * session's terminal can show it, so it names no memory. */
export type CorrectionNotice = { notice: string; elsewhere: string };

/** By the member of the answer: how the notice opens for one memory and for several, and what is said elsewhere. */
const CORRECTIONS = {
    replaced: [
        "Memory replaced this rule with what you said:",
        "Memory replaced these rules with what you said:",
        "Memory replaced a rule with what you said in another session. Eidnara's log names it.",
    ],
    not_replaced: [
        "Memory kept what you said for search and did not replace this rule, which still stands; a correction in a plain sentence of its own can replace it:",
        "Memory kept what you said for search and did not replace these rules, which still stand; a correction in a plain sentence of its own can replace one:",
        "Memory kept what you said in another session for search and did not replace a rule. Eidnara's log names it.",
    ],
} as const;

/** What `response` tells of corrections, empty where it tells of none. It is one notice, since a toast covers the one
 * before it. Each id has a line to itself, to be copied as a word. */
export function correctionNotice(response: unknown): CorrectionNotice {
    const told = Object.entries(CORRECTIONS).flatMap(([member, [one, several, elsewhere]]) => {
        // A person can correct a memory of another writer, which chose its id. It stands as a command takes it.
        const memories = namedMemories(response, member, /^\P{Cs}+$/u).map(markableId);
        const notice = [memories.length === 1 ? one : several, ...memories].join("\n");
        return memories.length === 0 ? [] : [{ notice, elsewhere }];
    });
    return {
        notice: told.map(({ notice }) => notice).join("\n"),
        elsewhere: told.map(({ elsewhere }) => elsewhere).join(" "),
    };
}

/** How the sentence that was kept out starts, by the rejected memory it repeats. It is the user's own text, so no log holds it. */
export type RepeatStarts = ReadonlyMap<string, string>;

/** At most 80 characters in one line. No control character but a tab reaches a terminal, and no embedding, override or
 * isolate of the text's direction: the cut can have taken its end, and the rest of the notice would read in that order. */
const REPEAT_START = /^(?:\t|[^\p{Cc}\p{Cs}\p{Zl}\p{Zp}\u202A-\u202E\u2066-\u2069]){1,80}$/u;

/** The starts that an answer gives for `memories`, those it names. */
function repeatStarts(response: unknown, memories: readonly string[]): RepeatStarts {
    const starts = record(record(response)?.rejected_repeat_starts) ?? {};
    const read = new Map<string, string>();
    for (const id of memories) {
        const start = starts[id];
        if (typeof start === "string" && REPEAT_START.test(start)) read.set(id, start);
    }
    return read;
}

/** What the user is told, in the session where they stated them, of the rules kept out. The command and each id have a
 * line to themselves, since the command takes a word whole, a comma behind an id included. Without `starts` it is the
 * text for a log. */
export function rejectedRepeatNotice(
    memories: readonly string[],
    starts: RepeatStarts = new Map(),
): string {
    const mark = `/${MEMORY_MARK_COMMAND} mark_stale`;
    const quoted = (id: string, before: string) =>
        starts.has(id) ? `${before}"${starts.get(id)}…"` : "";
    return memories.length === 1
        ? [
              `You took this rule out of memory before, so it stays out${quoted(memories[0], ": ")}. To bring it back, try this and then state it again:`,
              `${mark} ${memories[0]}`,
          ].join("\n")
        : [
              "You took these rules out of memory before, so they stay out. To bring one back, try this with its id in place of ID and then state it again:",
              `${mark} ID`,
              ...memories.map((id) => id + quoted(id, "\n  ")),
          ].join("\n");
}

/** Native auth/model execution stays in the harness. Only bounded proposals, a failure's code and the counts that the
 * executor reported go back to the daemon; its confirmed receipts, not model success, finish capture.
 * An aborted `signal` stops before the next batch and cancels the batch in flight.
 * `onGivenUp` gets each loss that an answer carries, but for one that this process has shown: the
 * daemon names each to two calls that a user sees. `onRepeats` receives the rejected
 * memories the session's user stated again, where the last answer has any, and `onCorrection` what became of a
 * correction. Each hears
 * whether the call was unattended: the daemon tells the next one that is not of the same. */
export async function flushMemoryCapture(
    client: Pick<RustModeModuleClient, "call">,
    input: MemoryCaptureScope,
    execute: NativeCaptureExecutor,
    signal?: AbortSignal,
    onUnread?: (unread: UnreadText, isUnattended: boolean) => void,
    onGivenUp?: (loss: GivenUp, isUnattended: boolean) => void,
    onRepeats?: (memories: string[], isUnattended: boolean, starts: RepeatStarts) => void,
    onCorrection?: (told: CorrectionNotice, isUnattended: boolean) => void,
): Promise<MemoryCaptureFlushResult> {
    // A toast of OpenCode covers the one before it, so what is lost is told alone, and what waits by a later pass.
    let hasToldOfLoss = false;
    const call = async (
        method: "memory.capture.next" | "memory.capture.submit",
        extra: Record<string, unknown> = {},
    ): Promise<Answered> => {
        // Behind a close the screen is gone, or goes before the answer comes.
        const isUnattended = input.isUnattended?.() === true || signal?.aborted === true;
        const answer: unknown = await client.call({
            sessionId: input.sessionId,
            projectRoot: input.projectRoot,
            method,
            timeoutMs: 30_000,
            body: {
                method,
                session_id: input.sessionId,
                project_root: input.projectRoot,
                ...(isUnattended ? { unattended: true } : {}),
                ...extra,
            },
        });
        const loss = givenUpIn(answer);
        if (loss !== undefined && (isUnattended || !isLossTold(loss))) {
            hasToldOfLoss = true;
            onGivenUp?.(loss, isUnattended);
        }
        return { answer, isUnattended };
    };
    const unfinished = () =>
        new Error("Memory capture has unfinished work; durable facts are not yet confirmed saved.");
    const tellUnread = (answered: Answered | undefined, model?: string) => {
        const oldest = record(answered?.answer)?.oldest_unread_at_ms;
        if (answered !== undefined && typeof oldest === "number" && !hasToldOfLoss)
            onUnread?.({ oldestAtMs: oldest, model }, answered.isUnattended);
    };
    // Losing this notification leaves an expiring lease, not a successful capture. The result is
    // the daemon's answer, or `undefined` when the notification was lost.
    const release = (lease: string, code: NativeCaptureError["code"], usage?: NativeCaptureUsage) =>
        withTimeout(
            call("memory.capture.submit", { lease, error: code, usage }),
            HOST_SDK_READ_TIMEOUT_MS,
            "capture failure notification timed out",
        ).catch(() => undefined);
    for (let batch = 0; batch < FLUSH_MAX_WORK_ITEMS; batch++) {
        if (signal?.aborted) return "pending";
        const answered = await call("memory.capture.next", { model: input.model });
        const response = answered.answer;
        tellUnread(answered);
        const state = stateOf(response);
        const outcome = flushOutcome(state);
        if (outcome === "failed") throw unfinished();
        if (outcome !== "work") {
            // `stale` counts as `pending` for the drain and names no memories.
            const names = state === "ready" || state === "pending";
            if (!names || signal?.aborted) return outcome;
            const repeats = namedMemories(response, "rejected_repeats");
            if (repeats.length > 0)
                onRepeats?.(repeats, answered.isUnattended, repeatStarts(response, repeats));
            const told = correctionNotice(response);
            if (told.notice) onCorrection?.(told, answered.isUnattended);
            return outcome;
        }
        let lease: string;
        let work: NativeCaptureWork;
        try {
            ({ lease, work } = nativeWork(response));
        } catch (error) {
            // The daemon reserved this lease; without a release it stays held until expiry.
            const reserved = leaseOf(response);
            if (reserved !== undefined) await release(reserved, "cancelled");
            throw error;
        }
        // A close that landed while `next` was in flight must not start model work.
        if (signal?.aborted) {
            await release(lease, "cancelled");
            throw new NativeCaptureError("cancelled");
        }
        const controller = new AbortController();
        const cancel = () => controller.abort();
        signal?.addEventListener("abort", cancel, { once: true });
        let result: { model: string; text: string };
        let usage: NativeCaptureUsage | undefined;
        try {
            result = await withTimeout(
                execute(work, controller.signal, (said) => {
                    usage = said;
                }),
                work.maxDurationMs + EXECUTOR_CLEANUP_GRACE_MS,
                "native capture timed out",
            );
            if (result.model !== work.model || typeof result.text !== "string")
                throw new NativeCaptureError("model_failed");
            if (Buffer.byteLength(result.text) > work.maxOutputBytes)
                throw new NativeCaptureError("output_limit");
        } catch (error) {
            controller.abort();
            // A close outranks whatever the interrupted executor reported.
            const failure = signal?.aborted
                ? new NativeCaptureError("cancelled")
                : error instanceof NativeCaptureError
                  ? error
                  : new NativeCaptureError("provider_unavailable");
            const settled = await release(lease, failure.code, usage);
            // The daemon answers `processed` to the failure of a reading it settled: the reading
            // adds nothing to the message's extraction, which follows once the batch's other
            // readings are done, so the drain goes on.
            if (stateOf(settled?.answer) === "processed" && !signal?.aborted) continue;
            tellUnread(settled, work.model);
            throw failure;
        } finally {
            signal?.removeEventListener("abort", cancel);
        }
        const submitted = await call("memory.capture.submit", {
            lease,
            model: result.model,
            output: result.text,
            usage,
        });
        const receipt = stateOf(submitted.answer);
        if (receipt === "processed") continue;
        if (receipt === "disabled") return "disabled";
        if (receipt === "pending" || receipt === "stale") return "pending";
        throw unfinished();
    }
    return "pending";
}

export interface MemoryCaptureScope {
    sessionId: string;
    projectRoot: string;
    model?: string;
    /** Whether nobody sees a notice of this process, asked at each call. What the daemon tells it then waits on for a
     * terminal. */
    isUnattended?: () => boolean;
    /** The session has only been opened, and nothing of it was handed in ahead of this drain. */
    isOpening?: boolean;
    /** Whether the drain has lost its ground while it waited behind another, as where the session was deleted. */
    isOver?: () => boolean;
}

/** The daemon's answer to one call of a drain. */
interface Answered {
    answer: unknown;
    isUnattended: boolean;
}

export interface MemoryCaptureDrainHooks {
    /** Receives every settled pass, including quiet `"pending"` outcomes. */
    onSettled(scope: MemoryCaptureScope, result: MemoryCaptureFlushResult): void;
    /** Receives only failures thrown by `flushMemoryCapture`, and whether the same pass has called `onGivenUp`. */
    onFailed(scope: MemoryCaptureScope, error: unknown, isLossTold: boolean): void;
    /** Receives the text that waits without a model to read it, ahead of `onFailed` where a model gave no answer. */
    onUnread?(scope: MemoryCaptureScope, unread: UnreadText, isUnattended: boolean): void;
    /** Receives what the daemon gave up, of any project, while the pass still runs, also during a close. Whoever shows it to
     * a user calls {@link noteLossTold}. */
    onGivenUp(scope: MemoryCaptureScope, loss: GivenUp, isUnattended: boolean): void;
    /** Receives the rejected memories whose rules the user of `scope.sessionId` stated again, and how the repeats start. */
    onRepeats?(
        scope: MemoryCaptureScope,
        memories: string[],
        isUnattended: boolean,
        starts: RepeatStarts,
    ): void;
    /** Receives what became of the corrections that the user of `scope.sessionId` made. */
    onCorrection?(scope: MemoryCaptureScope, told: CorrectionNotice, isUnattended: boolean): void;
}

export interface MemoryCaptureDrain {
    /** Starts a drain for `scope.projectRoot`. Behind one that runs it marks one rerun, or one for each session that has
     * only been opened. */
    schedule(scope: MemoryCaptureScope): void;
    /** Settles once the running drain and its queued reruns finish; `undefined` when idle. */
    pending(projectRoot: string): Promise<void> | undefined;
    /** Settles once every project is idle, including drains scheduled while waiting. */
    settle(): Promise<void>;
    /** Cancels the batch in flight, refuses later schedules, and settles once every drain has
     * stopped. Of a drain that a close interrupted no hook hears but `onGivenUp`. */
    close(): Promise<void>;
}

/** One drain per project root runs at a time; a rerun uses the latest scope of a turn, and the openings come behind it. A
 * drain never rejects. */
export function createMemoryCaptureDrain(
    client: Pick<RustModeModuleClient, "call">,
    execute: NativeCaptureExecutor,
    hooks: MemoryCaptureDrainHooks,
): MemoryCaptureDrain {
    interface Running {
        done: Promise<void>;
        rerun?: MemoryCaptureScope;
        /** By session: some text goes to its own session alone, and a turn's failure is told, unlike an opening's. */
        openings: Map<string, MemoryCaptureScope>;
    }
    const running = new Map<string, Running>();
    const closing = new AbortController();
    function guarded(report: () => void): void {
        try {
            report();
        } catch {
            // A failing hook must not stop the queued rerun.
        }
    }
    function notify(report: () => void): void {
        if (!closing.signal.aborted) guarded(report);
    }
    /** The next pass, which serves the opening of its own session as well. */
    function take(entry: Running): MemoryCaptureScope | undefined {
        // An opening of its session then answers for itself.
        if (entry.rerun?.isOver?.()) entry.rerun = undefined;
        const next = entry.rerun ?? entry.openings.values().next().value;
        entry.rerun = undefined;
        if (next) entry.openings.delete(next.sessionId);
        return next?.isOver?.() ? take(entry) : next;
    }
    async function drain(entry: Running, first: MemoryCaptureScope): Promise<void> {
        let scope = first;
        try {
            for (;;) {
                let result: MemoryCaptureFlushResult | undefined;
                let isLossTold = false;
                try {
                    result = await flushMemoryCapture(
                        client,
                        scope,
                        execute,
                        closing.signal,
                        (...unread) => notify(() => hooks.onUnread?.(scope, ...unread)),
                        (...givenUp) => {
                            isLossTold = true;
                            guarded(() => hooks.onGivenUp(scope, ...givenUp));
                        },
                        (...repeats) => notify(() => hooks.onRepeats?.(scope, ...repeats)),
                        (...told) => notify(() => hooks.onCorrection?.(scope, ...told)),
                    );
                } catch (error) {
                    notify(() => hooks.onFailed(scope, error, isLossTold));
                }
                if (result !== undefined) notify(() => hooks.onSettled(scope, result));
                const next = take(entry);
                if (!next) return;
                scope = next;
            }
        } finally {
            running.delete(first.projectRoot);
        }
    }
    return {
        schedule(scope) {
            if (closing.signal.aborted) return;
            const current = running.get(scope.projectRoot);
            if (current) {
                if (scope.isOpening) current.openings.set(scope.sessionId, scope);
                else current.rerun = scope;
                return;
            }
            const entry: Running = { done: Promise.resolve(), openings: new Map() };
            running.set(scope.projectRoot, entry);
            entry.done = drain(entry, scope);
        },
        pending(projectRoot) {
            return running.get(projectRoot)?.done;
        },
        async settle() {
            while (running.size > 0)
                await Promise.all([...running.values()].map((entry) => entry.done));
        },
        async close() {
            closing.abort();
            await this.settle();
        },
    };
}

/** What became of a checkpoint's batches, for a caller that keeps no copy to offer again. */
export interface CaptureOffer {
    /** The client holds a batch that may have left it. */
    handed: boolean;
    /** The daemon took text of a batch, or may have: a lost answer proves neither. */
    maybeStored: boolean;
}

/** Whether a refusal proves that the daemon queued none of the batch. `store_failed` does not: the
 * daemon answers it with an empty list as well where it cannot say what it had queued. */
function refusedWhole(state: string | undefined, response: unknown): boolean {
    const accepted = (response as { accepted?: unknown } | null)?.accepted;
    return (
        (state === "queue_full" || state === "project_mismatch") &&
        Array.isArray(accepted) &&
        accepted.length === 0
    );
}

/** Whether `error` refuses a session whose earlier sources the store keeps for another project or under another name.
 * A later checkpoint of that session meets the same answer while the store keeps them, unless capture passes over each of
 * its messages. */
export function refusesForeignSession(error: unknown): boolean {
    return error instanceof Error && caughtField(error, "code") === "project_mismatch";
}

/** What the user is told of such a session. The queue alone refuses it. The files that the user named are still kept for
 * the folder, and so are the messages and the failed commands with source capture on, where the route names nobody. */
export function foreignSessionNotice(): string {
    return `Eidnara took what was said in this session earlier ${TAKEN_FOR_ANOTHER}. So its messages are not queued for new memory here. Eidnara can still keep other records of the session for this folder. To save memory here, ${refusedSessionRemedy()}.`;
}

/** What a terminal is told that does not show the session. */
export const FOREIGN_SESSION_ELSEWHERE_NOTICE =
    "Another session goes on where Eidnara took what was said in it earlier for another folder, or under another name or none, so its messages are not queued for new memory. To save memory there, start a new session there.";

/** What the user is told where the daemon refuses what was typed under the root `from` of a session that goes on under
 * another. It can have taken a part, and can refuse for the name too. A terminal that does not show the session is told of
 * `session`. */
const typedElsewhereNotice = (from: string, session: string): string => {
    const path = shownFilePath(from, Number.POSITIVE_INFINITY);
    return `Not all that you typed in ${path} is in that project's memory: Eidnara took ${session} ${TAKEN_FOR_ANOTHER}, before it had stored it. Type it in ${path} in a new session if it should hold.`;
};

/** The cache saves repeat uploads only. Daemon receipts, not this cache, own
 * durability and replay. Failures leave entries unacknowledged for next time.
 * `"disabled"` means the daemon wrote nothing of the batch it answers, whatever it took of an earlier
 * one; callers must not treat the input as offered.
 * `"stopped"` means `stop()` answered true before a batch: the session was deleted or capture
 * closed mid-checkpoint, and the remaining batches were never sent. It also means that the session waits for its pass.
 * A `project_mismatch` ends no checkpoint. Where rows of this project under another name, or none, hold the
 * session, the daemon records each message that it refuses, so the later batches are sent too; where rows of
 * another project alone do, it records nothing, and the answer does not tell the two apart. The refusal is
 * thrown behind the last batch. Where one of those is stopped, meets `disabled` or fails otherwise, that is
 * the outcome.
 * What is noted as typed under another root goes to that one and never to `projectRoot`, and so does an answer to it. It goes
 * once a pass is `served` under `projectRoot`, since the daemon can give a session to the first root that it hears of it from,
 * and ahead of what was typed here, since that can have it refused there. So what holds such a message waits for the pass, and
 * an offer has `earlier` hand in what stands ahead of it until such messages have gone. What `isLast` waits for nothing: with
 * no pass it goes alone. Where the daemon refuses the earlier words as another project's, the rest goes on, and `tell` gets a
 * notice for the session's terminal and one for the others, again where it answers `false` since none was shown. Another
 * failure ends the checkpoint, which is to come again. A message whose note cannot be read is held back, and the checkpoint
 * fails for it once the rest stands.
 */
export function createMemoryCaptureCheckpoint(
    client: Pick<RustModeModuleClient, "call">,
    tell?: (sessionId: string, notice: string, inOthers: string) => unknown,
) {
    const acknowledged = new Map<string, string>();
    const handIn = async (input: {
        sessionId: string;
        projectRoot: string;
        model?: string;
        messages: Iterable<CaptureMessage>;
        /** Consulted before every daemon call; a multi-batch checkpoint must not outlive its session. */
        stop?: () => boolean;
        /** Ends a call that waits in the client, and the wait for the answer of one that was sent. */
        signal?: AbortSignal;
        offer?: CaptureOffer;
    }): Promise<"accepted" | "disabled" | "stopped"> => {
        let disabled = false;
        let stopped = false;
        let mismatch: Error | undefined;
        const prefix = `${input.projectRoot}\0${input.sessionId}\0`;
        let batch: OfferedMessage[] = [];
        let batchKeys: Array<[string, string]> = [];
        let bytes = 0;
        async function send(): Promise<void> {
            if (batch.length === 0) return;
            if (input.stop?.()) {
                stopped = true;
                batch = [];
                batchKeys = [];
                bytes = 0;
                return;
            }
            const { offer, signal } = input;
            if (offer) offer.handed = true;
            let response: unknown;
            try {
                response = await client.call({
                    sessionId: input.sessionId,
                    projectRoot: input.projectRoot,
                    method: "memory.capture",
                    body: {
                        method: "memory.capture",
                        session_id: input.sessionId,
                        project_root: input.projectRoot,
                        model: input.model,
                        messages: batch,
                    },
                    ...(signal ? { signal } : {}),
                });
            } catch (error) {
                // The client throws the signal's own reason only for a call it has not sent.
                const unsent =
                    (signal?.aborted === true && error === signal.reason) ||
                    (isHostCallError(error) && caughtField(error, "kind") === "not_sent");
                if (offer && unsent) offer.handed = false;
                else if (offer) offer.maybeStored = true;
                throw error;
            }
            const state = stateOf(response);
            // The daemon may be disabled while this hook's config still permits capture; it wrote
            // nothing, so nothing is acknowledged and nothing failed.
            if (state === "disabled") {
                disabled = true;
                batch = [];
                batchKeys = [];
                bytes = 0;
                return;
            }
            if (offer && !refusedWhole(state, response)) offer.maybeStored = true;
            if (state !== "accepted") {
                const code =
                    state === "queue_full" ||
                    state === "store_failed" ||
                    state === "project_mismatch"
                        ? state
                        : "invalid_response";
                const refusal = new Error(`Memory capture checkpoint not accepted (${code})`);
                Object.assign(refusal, { code });
                if (code !== "project_mismatch") throw refusal;
                mismatch = refusal;
                // What was refused is not acknowledged.
                batchKeys = [];
            }
            for (const [key, digest] of batchKeys) {
                acknowledged.set(key, digest);
                if (acknowledged.size > ACK_CACHE_ENTRIES) {
                    const oldest = acknowledged.keys().next().value;
                    if (oldest !== undefined) acknowledged.delete(oldest);
                }
            }
            batch = [];
            batchKeys = [];
            bytes = 0;
        }
        for (const message of input.messages) {
            for (const fragment of captureFragments(message)) {
                const { text, lead = "", tail = "" } = fragment;
                const key = `${prefix}${fragment.id}`;
                const digest = createHash("sha256")
                    .update(fragment.role)
                    .update("\0")
                    .update(JSON.stringify([text, lead, tail]))
                    .digest("hex");
                if (acknowledged.get(key) === digest) continue;
                const size = Buffer.byteLength(text) + Buffer.byteLength(lead + tail);
                if (batch.length >= BATCH_MESSAGES || bytes + size > BATCH_BYTES) await send();
                // The daemon's `disabled` is terminal for this checkpoint; later batches would repeat it.
                if (disabled) return "disabled";
                if (stopped) return "stopped";
                batch.push(fragment);
                batchKeys.push([key, digest]);
                bytes += size;
            }
        }
        await send();
        if (disabled) return "disabled";
        if (stopped) return "stopped";
        if (mismatch) throw mismatch;
        return "accepted";
    };
    const servedAt = new BoundedSessionMap<string>(1_000);
    /** The sessions whose earlier messages have gone, each with the root under which it goes on. */
    const clearedAt = new BoundedSessionMap<string>(1_000);
    const waiting = new Set<string>();
    /** The roots whose projects refused a session's words, by session, each with whether its user was told. */
    const refusals = new Map<string, Map<string, boolean>>();
    type Input = Parameters<typeof handIn>[0] & {
        isLast?: boolean;
        earlier?: () => Promise<unknown>;
    };
    const handInByRoot = async (input: Input): ReturnType<typeof handIn> => {
        const { sessionId, projectRoot, isLast, earlier } = input;
        const elsewhere = typedElsewhere(sessionId, projectRoot);
        if (elsewhere.size === 0) return handIn(input);
        const parts = new Map<string, CaptureMessage[]>();
        for (const message of input.messages) {
            const name = noteName(sessionId, message.answers ?? message.id);
            const root = elsewhere.get(name) ?? projectRoot;
            if (!parts.get(root)?.push(message)) parts.set(root, [message]);
        }
        const isUnread = parts.delete(UNREAD);
        const others = [...parts.keys()].filter((root) => root !== projectRoot);
        const isServed = servedAt.peek(sessionId) === projectRoot;
        const isCleared = () => clearedAt.peek(sessionId) === projectRoot;
        if (earlier && isServed && !isCleared()) await earlier();
        const mayGo = earlier ? isCleared() : isServed || others.length === 0;
        if (!isLast && !mayGo) {
            waiting.add(sessionId);
            return "stopped";
        }
        const refused = refusals.get(sessionId) ?? new Map<string, boolean>();
        refusals.set(sessionId, refused);
        let failure: unknown;
        for (const root of isServed ? [...others, projectRoot] : [projectRoot]) {
            const isOwn = root === projectRoot;
            const messages = parts.get(root) ?? [];
            const part = { ...input, projectRoot: root, messages };
            const outcome = await handIn(part).catch((error) => {
                const isRefusal = refusesForeignSession(error);
                // Nobody offers behind the last hand-in what is typed here, so that does not wait for another project.
                if (isOwn || (!isRefusal && !isLast)) throw error;
                if (!isRefusal) failure = error;
                // The model's answer alone is nothing that the user can type again.
                else if (messages.some(({ role }) => role === "user"))
                    refused.set(root, refused.get(root) ?? false);
            });
            // A project whose own file says no keeps nothing of what was typed in it, and the rest goes on.
            if (outcome === "stopped" || (isOwn && outcome === "disabled")) return outcome;
        }
        if (!earlier && !isLast && isServed) clearedAt.set(sessionId, projectRoot);
        for (const [from, isTold] of refused) {
            const here = typedElsewhereNotice(from, "this session");
            const inOthers = typedElsewhereNotice(from, "that session");
            if (!isTold) refused.set(from, tell?.(sessionId, here, inOthers) !== false);
        }
        // The last words of a session that had no pass: a later process has the earlier ones.
        if (!isServed && others.length > 0) return "stopped";
        if (failure) throw failure;
        if (isUnread) throw new Error("the note of where a message was typed cannot be read");
        return "accepted";
    };
    /** Says that a pass of the session was applied, and answers whether something of it has waited for that, or can have:
     * a process that goes on with a session need not have offered anything of it yet. */
    const served = (sessionId: string, projectRoot: string): boolean => {
        const isFirst = servedAt.peek(sessionId) !== projectRoot;
        servedAt.set(sessionId, projectRoot);
        try {
            return (
                waiting.delete(sessionId) ||
                (isFirst && typedElsewhere(sessionId, projectRoot).size > 0)
            );
        } catch {
            return true;
        }
    };
    return Object.assign(handInByRoot, { served });
}
