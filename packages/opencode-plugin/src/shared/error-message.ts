import { readField } from "./guarded-read";
import { redactSecretText } from "./redaction";

/** If the brand check or a field read throws, fall back to the value's string form. */
export function getErrorMessage(error: unknown): string {
    try {
        if (!(error instanceof Error)) return safeString(error);
        const message = readField(error, "message");
        return typeof message === "string" ? message : safeString(message ?? error);
    } catch {
        return safeString(error);
    }
}

export interface ErrorDescription {
    /** `error.name`, else `error.constructor.name`, else `"Error"`. */
    name: string;
    /** `error.message` when it is a string, else `""`. */
    message: string;
    /** `error.status`, else `error.statusCode`, as a string. */
    status?: string;
    code?: string;
    /** `error.cause.name`, else `error.cause.constructor.name`. */
    causeName?: string;
    /** Contains the first four non-empty lines of `error.stack`, joined by `" | "`. */
    stackHead?: string;
    /** `String(error)`, redacted and clipped to 400 characters, or `"<unstringifiable>"`. */
    stringForm: string;
    /**
     * One-line summary: `name`, then the non-empty `message`, `status`, `code`, and `cause` fields.
     * An empty `message` is replaced by `str="…"` holding `String(error)` unless `stringForm`
     * equals `name`. Each component is redacted and clipped to 200 characters.
     */
    brief: string;
}

function readConstructorName(target: object): string | undefined {
    const ctor = readField(target, "constructor");
    if (typeof ctor !== "function" && (typeof ctor !== "object" || ctor === null)) return undefined;
    return readString(readField(ctor, "name"));
}

function readString(value: unknown): string | undefined {
    if (typeof value === "string" && value.length > 0) return value;
    if (typeof value === "number") return String(value);
    return undefined;
}

/** So much of a text is redacted for an excerpt or a field of the log, and both are far shorter. */
export const CLIP_READS = 40_000;

/** `text` up to `end`, without a word that goes on behind it. */
export function cutAt(text: string, end: number): string {
    if (end >= text.length) return text;
    let at = end;
    if (!/\s/.test(text.charAt(at))) while (at > 0 && !/\s/.test(text.charAt(at - 1))) at -= 1;
    return text.slice(0, at);
}

/**
 * The first `max` characters of `value` as it reads redacted. The redaction comes ahead of the cut, and
 * a word that the cut goes through is left off. Of a very long text the beginning alone is redacted.
 */
export function clip(value: string, max: number): string {
    const read = value.length > CLIP_READS ? cutAt(value, CLIP_READS) : value;
    const redacted = redactSecretText(read);
    if (read === value && redacted.length <= max) return redacted;
    return `${cutAt(redacted, max)}…`;
}

/** If error classification throws, return a description from `stringForm` alone. */
export function describeError(error: unknown): ErrorDescription {
    const text = safeString(error);
    const stringForm = clip(text, 400);
    try {
        return describeErrorValue(error, text, stringForm);
    } catch {
        return { name: "Error", message: "", stringForm, brief: stringForm || "<empty>" };
    }
}

function describeErrorValue(error: unknown, text: string, stringForm: string): ErrorDescription {
    if (!(error instanceof Error) && !(error && typeof error === "object")) {
        return {
            name: typeof error,
            message: "",
            stringForm,
            brief: stringForm || "<empty>",
        };
    }

    const obj = error as object;
    const name = readString(readField(obj, "name")) ?? readConstructorName(obj) ?? "Error";

    const message = readString(readField(obj, "message")) ?? "";
    const status = readString(readField(obj, "status")) ?? readString(readField(obj, "statusCode"));
    const code = readString(readField(obj, "code"));

    let causeName: string | undefined;
    const cause = readField(obj, "cause");
    if (cause && typeof cause === "object") {
        causeName = readString(readField(cause, "name")) ?? readConstructorName(cause);
    }

    const stack = readString(readField(obj, "stack"));
    const stackHead = stack
        ? stack
              .split("\n")
              .slice(0, 4)
              .map((l) => l.trim())
              .filter((l) => l.length > 0)
              .join(" | ")
        : undefined;

    const briefParts: string[] = [];
    if (name) briefParts.push(clip(name, 200));
    if (message) briefParts.push(`message="${clip(message, 200)}"`);
    if (status) briefParts.push(`status=${clip(status, 200)}`);
    if (code) briefParts.push(`code=${clip(code, 200)}`);
    if (causeName) briefParts.push(`cause=${clip(causeName, 200)}`);
    if (!message && stringForm && stringForm !== name) {
        briefParts.push(`str="${clip(text, 200)}"`);
    }
    const brief = briefParts.join(" ") || stringForm;

    return {
        name,
        message,
        ...(status ? { status } : {}),
        ...(code ? { code } : {}),
        ...(causeName ? { causeName } : {}),
        ...(stackHead ? { stackHead } : {}),
        stringForm,
        brief,
    };
}

function safeString(value: unknown): string {
    try {
        return String(value);
    } catch {
        return "<unstringifiable>";
    }
}
