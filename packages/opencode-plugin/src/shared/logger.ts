import * as fs from "node:fs";
import * as path from "node:path";
import { getEidnaraLogPath, getEidnaraTempRoot, getOlderLogPath } from "./data-path";
import { CLIP_READS, cutAt } from "./error-message";
import { checkedFields, errorFields, type LogFactKind } from "./log-facts";
import { markUnderKey, redactSecretText } from "./redaction";
import { writeAllSync } from "./write-all";

const isTestEnv = process.env.NODE_ENV === "test";

let buffer: string[] = [];
let flushTimer: ReturnType<typeof setTimeout> | null = null;
export const FLUSH_INTERVAL_MS = 500;
const BUFFER_SIZE_LIMIT = 50;
const MAX_FIELD_CHARS = 2048;
/**
 * A managed log that has reached this size is set aside, in the place of the one before it, so a harness keeps two of
 * them for each data home that a launch named, and nothing takes away those of a data home that is gone. A log at a
 * path that the caller chose is set aside only where it stands below the per-user root. A temporary directory can be
 * memory. By a pass's lines of some 1.4 KB that is about twenty thousand passes.
 */
export const MAX_LOG_BYTES = 16 * 1024 * 1024;

function isControlChar(code: number): boolean {
    return code <= 0x08 || (code >= 0x0b && code <= 0x1f) || code === 0x7f;
}

/**
 * Log text carries provider error bodies and model output, which are untrusted.
 * Newlines and control characters would forge or corrupt entries in the newline-delimited file.
 *
 * The secrets of each field are masked here, for every caller. That comes first: some are known by the line
 * that they stand on, and some by their end. Of a very long field the beginning alone is read.
 */
function sanitizeField(value: string): string {
    const read = cutAt(value, CLIP_READS);
    return flatten(redactSecretText(read), read !== value);
}

/** `masked` in one line and no longer than a field, with a sign where text is left out. */
function flatten(masked: string, isCut = false): string {
    let flat = "";
    for (const char of masked) {
        const code = char.charCodeAt(0);
        if (code === 0x0a || code === 0x0d || code === 0x09) {
            flat += " ";
        } else if (!isControlChar(code)) {
            flat += char;
        }
        if (flat.length >= MAX_FIELD_CHARS) return `${flat}…`;
    }
    return isCut ? `${flat}…` : flat;
}

/**
 * `data` as JSON. Each text in it is masked ahead of the quotes that JSON puts around it, and into it a backslash ahead of
 * each: behind them the masks would end a value at the first quote in it. What stands under the name of a secret goes
 * whole. All these texts together are read as far as one field.
 */
function maskedJson(data: unknown): string | undefined {
    let left = CLIP_READS;
    const masked = (text: string): string => {
        const read = cutAt(text, left);
        left -= read.length;
        return `${redactSecretText(read)}${read === text ? "" : "…"}`;
    };
    return JSON.stringify(data, (name, value: unknown) => {
        const mark = name === "" ? undefined : markUnderKey(name, value);
        if (mark !== undefined) return mark;
        if (typeof value === "string") return masked(value);
        if (value === null || typeof value !== "object" || Array.isArray(value)) return value;
        const members = Object.entries(value);
        const names = members.map(([member]) => masked(member));
        // A copy would hide a circle from JSON, so there is one only where a name has a secret in it.
        if (members.every(([member], at) => member === names[at])) return value;
        return Object.fromEntries(members.map(([, inner], at) => [names[at], inner]));
    });
}

export interface LoggerDiagnostics {
    swallowedWriteCount: number;
    lastErrorMessage: string | null;
    lastErrorTime: string | null;
}

let swallowedWriteCount = 0;
let lastErrorMessage: string | null = null;
let lastErrorTime: string | null = null;

function recordSwallowedWrite(error: unknown): void {
    swallowedWriteCount++;
    recordError(error);
}

function recordError(error: unknown): void {
    try {
        lastErrorMessage = error instanceof Error ? error.message : String(error);
        lastErrorTime = new Date().toISOString();
    } catch {
        // Diagnostics must not make the logger throw either.
    }
}

const PRIVATE_DIR_MODE = 0o700;
const PRIVATE_FILE_MODE = 0o600;
const GROUP_OTHER_BITS = 0o077;

/**
 * Only directories inside the per-user root have their modes enforced; a
 * caller-chosen `EIDNARA_LOG_PATH` directory keeps whatever mode its owner set.
 */
function managedDirChain(dir: string): string[] | null {
    const root = path.resolve(getEidnaraTempRoot());
    const relative = path.relative(root, path.resolve(dir));
    if (relative === ".." || relative.startsWith(`..${path.sep}`) || path.isAbsolute(relative))
        return null;
    const chain = [root];
    let current = root;
    for (const segment of relative.split(path.sep)) {
        if (segment === "") continue;
        current = path.join(current, segment);
        chain.push(current);
    }
    return chain;
}

/**
 * Reject directories owned by another user because their owner can replace
 * entries with symlinks.
 */
function assertPrivateDir(dir: string): void {
    const stat = fs.lstatSync(dir);
    if (stat.isSymbolicLink() || !stat.isDirectory()) {
        throw new Error(`log directory is not a plain directory: ${dir}`);
    }
    // Ownership and mode bits are POSIX concepts; process.getuid is absent on Windows.
    const uid = process.getuid?.();
    if (uid === undefined) return;
    if (stat.uid !== uid) {
        throw new Error(`log directory is owned by another user: ${dir}`);
    }
    if ((stat.mode & GROUP_OTHER_BITS) !== 0) {
        fs.chmodSync(dir, PRIVATE_DIR_MODE);
    }
}

function ensureLogDir(dir: string): boolean {
    const chain = managedDirChain(dir);
    if (chain === null) {
        fs.mkdirSync(dir, { recursive: true });
        return false;
    }
    // Each directory is made behind the check of the one above it, so nothing is made below one that fails it.
    for (const owned of chain) {
        fs.mkdirSync(owned, { recursive: true, mode: PRIVATE_DIR_MODE });
        assertPrivateDir(owned);
    }
    return true;
}

/**
 * `O_NOFOLLOW` makes a symlink at the log path fail the open instead of
 * redirecting the append; the requested create mode grants access only to the owner.
 * `O_NONBLOCK` turns a FIFO with no reader into `ENXIO` instead of a hang, and
 * the descriptor is rejected unless it names a regular file.
 *
 * A managed log that is full is set aside first. One at a path that the caller chose keeps growing:
 * whoever named it reads it whole or has a way of their own to cut it.
 */
function appendPrivate(logFile: string, data: string, managed: boolean, isFresh = false): void {
    const { O_WRONLY, O_APPEND, O_CREAT, O_NOFOLLOW, O_NONBLOCK } = fs.constants;
    const flags = O_WRONLY | O_APPEND | O_CREAT | (O_NOFOLLOW ?? 0) | (O_NONBLOCK ?? 0);
    const fd = fs.openSync(logFile, flags, PRIVATE_FILE_MODE);
    try {
        const stat = fs.fstatSync(fd);
        if (!stat.isFile()) {
            throw new Error(`log path is not a regular file: ${logFile}`);
        }
        // The create mode does not apply to existing files, so managed logs are tightened here.
        if (managed && (stat.mode & GROUP_OTHER_BITS) !== 0) {
            fs.fchmodSync(fd, PRIVATE_FILE_MODE);
        }
        if (!managed || isFresh || stat.size < MAX_LOG_BYTES) {
            writeAllSync(fd, data);
            return;
        }
    } finally {
        fs.closeSync(fd);
    }
    setAside(logFile);
    appendPrivate(logFile, data, managed, true);
}

/**
 * Two processes of one harness can both find the log full. The size is read again right ahead of the
 * rename, so the second one mostly meets the new log and leaves it. Between these two calls it can still
 * come too late: then the new log's few lines take the place of the older ones, and those are lost.
 * Where the log cannot be moved the lines go on into it, since a full log is better than none.
 */
function setAside(logFile: string): void {
    try {
        if (fs.lstatSync(logFile).size < MAX_LOG_BYTES) return;
        fs.renameSync(logFile, getOlderLogPath(logFile));
    } catch (error) {
        // No line is lost by it, so none is counted.
        recordError(error);
    }
}

function flush(): void {
    if (flushTimer) {
        clearTimeout(flushTimer);
        flushTimer = null;
    }
    if (buffer.length === 0) return;
    const data = buffer.join("");
    buffer = [];
    try {
        const logFile = getEidnaraLogPath();
        const managed = ensureLogDir(path.dirname(logFile));
        appendPrivate(logFile, data, managed);
    } catch (error) {
        recordSwallowedWrite(error);
    }
}

function scheduleFlush(): void {
    if (flushTimer) return;
    flushTimer = setTimeout(() => {
        flushTimer = null;
        flush();
    }, FLUSH_INTERVAL_MS);
    // An active timer keeps the process alive until `FLUSH_INTERVAL_MS` elapses;
    // the `exit` handler below flushes whatever is buffered.
    flushTimer.unref?.();
}

/** An error, its causes and the errors that it stands for go this deep into a line, and as many of the latter. */
const MAX_ERROR_LINKS = 3;

/**
 * The words of `error` with what a stack leaves out: its code where the words do not have it, the errors
 * that an `AggregateError` stands for, and behind `<-` its cause in the same form.
 */
function errorText(error: Error, depth = 1): string {
    const { code, errors, cause } = error as { code?: unknown; errors?: unknown; cause?: unknown };
    let text = error.message;
    if (typeof code === "string" && !text.includes(code)) text += ` (${code})`;
    if (depth > MAX_ERROR_LINKS) return text;
    const inner = (link: unknown) =>
        link instanceof Error ? errorText(link, depth + 1) : String(link);
    if (error instanceof AggregateError && Array.isArray(errors)) {
        const more = errors.length - MAX_ERROR_LINKS;
        const shown = errors.slice(0, MAX_ERROR_LINKS).map(inner);
        text += ` [${[...shown, ...(more > 0 ? [`${more} more`] : [])].join("; ")}]`;
    }
    if (cause !== undefined && cause !== null) {
        const behind = inner(cause);
        if (!text.includes(behind)) text += ` <- ${behind}`;
    }
    return text;
}

/** An error whose members cannot be read keeps its message, which is the most of what it says. */
function safeErrorText(error: Error): string {
    try {
        return errorText(error);
    } catch {
        return error.message;
    }
}

/**
 * `JSON.stringify` throws on a bigint, a cycle, or a throwing `toJSON`.
 * Those cases yield a marker so `message` is still recorded.
 * Every branch is masked and flattened because the data may carry untrusted text.
 */
function serializeData(data: unknown): string {
    if (data === undefined) return "";
    if (data instanceof Error) {
        return ` ${sanitizeField(safeErrorText(data))}${data.stack ? ` | ${sanitizeField(data.stack)}` : ""}`;
    }
    try {
        // `JSON.stringify` returns `undefined` for a function or symbol; `flatten` needs a string.
        return ` ${flatten(maskedJson(data) ?? "undefined")}`;
    } catch (error) {
        const reason = error instanceof Error ? error.message : String(error);
        return ` [unserializable data: ${sanitizeField(reason)}]`;
    }
}

/** Ordered levels for EIDNARA_LOG_LEVEL; `off` admits no new entries. */
export const LogLevel = Object.freeze({ debug: 0, info: 1, warn: 2, error: 3, off: 4 } as const);
export type LogLevel = (typeof LogLevel)[keyof typeof LogLevel];

function writeLog(
    level: Exclude<LogLevel, typeof LogLevel.off>,
    message: string,
    data?: unknown,
    sessionId?: string,
): void {
    if (isTestEnv) return;
    try {
        // Read per call, like EIDNARA_LOG_PATH. Unknown values use debug to preserve full diagnostics.
        const configured = process.env.EIDNARA_LOG_LEVEL;
        const minimum =
            configured !== undefined && Object.hasOwn(LogLevel, configured)
                ? LogLevel[configured as keyof typeof LogLevel]
                : LogLevel.debug;
        if (level < minimum) return;
        const tag = sessionId === undefined ? "" : `[eidnara][${sessionId}] `;
        const timestamp = new Date().toISOString();
        buffer.push(`[${timestamp}] ${sanitizeField(`${tag}${message}`)}${serializeData(data)}\n`);
        // The text of an error is for the reader of the log alone. Its class and its codes go on a line of their own,
        // which a public report can repeat.
        if (data instanceof Error) {
            const fields = checkedFields("error", errorFields(data));
            buffer.push(
                `[${timestamp}] ${sanitizeField(`${tag}fact error`)}${serializeData(fields)}\n`,
            );
        }
        if (buffer.length >= BUFFER_SIZE_LIMIT) {
            flush();
        } else {
            scheduleFlush();
        }
    } catch {
        // Logging must never throw.
    }
}

/** Untagged calls use info regardless of message wording; no level prefix is added. */
export function log(message: string, data?: unknown): void {
    writeLog(LogLevel.info, message, data);
}

log.debug = (message: string, data?: unknown): void => writeLog(LogLevel.debug, message, data);
log.info = (message: string, data?: unknown): void => writeLog(LogLevel.info, message, data);
log.warn = (message: string, data?: unknown): void => writeLog(LogLevel.warn, message, data);
log.error = (message: string, data?: unknown): void => writeLog(LogLevel.error, message, data);

export function sessionLog(sessionId: string, message: string, data?: unknown): void {
    writeLog(LogLevel.info, message, data, sessionId);
}

sessionLog.debug = (sessionId: string, message: string, data?: unknown): void =>
    writeLog(LogLevel.debug, message, data, sessionId);
sessionLog.info = (sessionId: string, message: string, data?: unknown): void =>
    writeLog(LogLevel.info, message, data, sessionId);
sessionLog.warn = (sessionId: string, message: string, data?: unknown): void =>
    writeLog(LogLevel.warn, message, data, sessionId);
sessionLog.error = (sessionId: string, message: string, data?: unknown): void =>
    writeLog(LogLevel.error, message, data, sessionId);

/** Writes a line that a public report can repeat, of `sessionId` or of the whole process: see `LOG_FACTS`. */
export function logFact(
    kind: LogFactKind,
    fields: Readonly<Record<string, unknown>>,
    sessionId?: string,
): void {
    // Read once the level lets the line in, and where a throw is caught.
    const data = { toJSON: () => checkedFields(kind, fields) };
    writeLog(LogLevel.info, `fact ${kind}`, data, sessionId);
}

export function getLoggerDiagnostics(): LoggerDiagnostics {
    return {
        swallowedWriteCount,
        lastErrorMessage,
        lastErrorTime,
    };
}

/** Flush admitted entries even when EIDNARA_LOG_LEVEL is off; failed batches still count. */
export function flushLogger(): void {
    flush();
}

// Flush remaining buffer on process exit
if (!isTestEnv) {
    process.on("exit", flush);
}
