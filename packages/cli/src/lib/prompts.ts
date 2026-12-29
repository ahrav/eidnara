import { emitKeypressEvents, type Key } from "node:readline";
import type { Readable, Writable } from "node:stream";
import { styleText } from "node:util";
import { ConfirmPrompt, wrapTextWithPrefix } from "@clack/core";
import {
    autocomplete as clackAutocomplete,
    cancel as clackCancel,
    intro as clackIntro,
    log as clackLog,
    multiselect as clackMultiselect,
    note as clackNote,
    outro as clackOutro,
    select as clackSelect,
    spinner as clackSpinner,
    text as clackText,
    isCancel,
    S_BAR,
    S_BAR_END,
    S_RADIO_ACTIVE,
    S_RADIO_INACTIVE,
    symbol,
} from "@clack/prompts";

export interface SelectOption {
    label: string;
    value: string;
    /** The wrapper renders recommended options with ` (recommended)`. */
    recommended?: boolean;
    /** `recommended` overrides `hint`; the wrapper omits Clack's `hint` to avoid displaying the suffix twice on the active row. */
    hint?: string;
}

export interface PromptLog {
    info(message: string): void;
    success(message: string): void;
    warn(message: string): void;
    error(message: string): void;
    message(message: string): void;
    step(message: string): void;
}

export interface PromptSpinner {
    start(message?: string): void;
    stop(message?: string): void;
    message(message: string): void;
}

export interface PromptIO {
    /** `false` where standard input is no terminal, so that nobody answers a question of consent. */
    readonly interactive?: boolean;
    intro(message: string): void;
    outro(message: string): void;
    note(message: string, title?: string): void;
    log: PromptLog;
    spinner(): PromptSpinner;
    confirm(message: string, defaultYes?: boolean): Promise<boolean>;
    text(
        message: string,
        options?: {
            placeholder?: string;
            initialValue?: string;
            validate?: (value: string) => string | undefined;
        },
    ): Promise<string>;
    selectOne(message: string, options: SelectOption[]): Promise<string>;
    selectMany(message: string, options: SelectOption[], initial?: string[]): Promise<string[]>;
    /**
     * `selectAutocomplete` lets users scroll and filter options by typing and returns the selected value.
     * Enter alone takes `initialValue`. Without one it takes no option, and the question stays.
     */
    selectAutocomplete(
        message: string,
        options: SelectOption[],
        opts?: { placeholder?: string; maxItems?: number; initialValue?: string },
    ): Promise<string>;
}

export class PromptCancelledError extends Error {
    constructor(message = "Cancelled.") {
        super(message);
        this.name = "PromptCancelledError";
    }
}

export function isPromptCancelledError(error: unknown): error is PromptCancelledError {
    return error instanceof PromptCancelledError;
}

function cancelPrompt(): never {
    clackCancel("Cancelled.");
    // Prompt cancellation throws so callers can avoid later writes and close owned resources.
    throw new PromptCancelledError("Cancelled.");
}

/** Runs `then` in `ms`, and returns what takes that back. */
type After = (ms: number, then: () => void) => () => void;

const after: After = (ms, then) => {
    const timer = setTimeout(then, ms);
    return () => clearTimeout(timer);
};

/** Where a question is asked. A test gives its own streams, and a clock that it moves. */
export interface Terminal {
    input?: Readable;
    output?: Writable;
    after?: After;
}

/**
 * Whether `key` ends the command: Ctrl-C, or Ctrl-D, which says that no more input comes. Behind an Escape in one read the
 * decoder makes one key of the two and gives it no name.
 */
const endsCommand = ({ sequence = "" }: Key): boolean =>
    sequence.endsWith("\u0003") || sequence.endsWith("\u0004");

/** Long enough for the event loop to read what the terminal holds. */
const DROP_MS = 10;

/**
 * Drops the keys that were typed before a question stands, as while setup waits for a harness to answer: the terminal
 * holds them, and the question would take them for its answer. Answers with whether one of them ends the command. Input
 * that is no terminal is left as it is.
 */
async function dropKeysTypedAhead(input: Readable, wait: After): Promise<boolean> {
    const isOwn = input === process.stdin;
    if (isOwn && !process.stdin.isTTY) return false;
    let isEnded = false;
    const drop = (_text: string | undefined, key: Key): void => {
        isEnded ||= endsCommand(key);
    };
    // The keys go through the decoder that the question reads by, so that it holds no half of one afterwards.
    emitKeypressEvents(input);
    // Without the raw mode the terminal gives a letter only behind an Enter.
    if (isOwn) process.stdin.setRawMode(true);
    input.on("keypress", drop);
    // A question or a spinner that is over has paused the input, and a listener alone does not start it again.
    input.resume();
    await new Promise<void>((resolve) => wait(DROP_MS, resolve));
    // An arrow is three signs, and what was read can end within one. Any sign ends it, and NUL is no key of an answer.
    input.emit("data", Buffer.from("\0"));
    input.off("keypress", drop);
    input.pause();
    if (isOwn) process.stdin.setRawMode(false);
    return isEnded;
}

/**
 * The answer to the question that `ask` puts, once no key from before it is left. Ctrl-C, Ctrl-D and the end of the input
 * end the command: Clack knows the first alone, and by the others its question would stand with nobody to answer it.
 */
async function answerOf<T>(
    ask: (signal: AbortSignal) => Promise<T | symbol>,
    { input = process.stdin, after: wait = after }: Terminal = {},
): Promise<T> {
    if ((await dropKeysTypedAhead(input, wait)) || input.readableEnded || input.destroyed)
        cancelPrompt();
    const end = new AbortController();
    const stop = (): void => end.abort();
    let isEnded = false;
    const onKey = (_text: string | undefined, key: Key): void => {
        // One read can hold an Enter and a Ctrl-C behind it. The question is over then, and nobody else hears the second.
        if (!endsCommand(key)) return;
        isEnded = true;
        // The question ends itself by a Ctrl-C alone.
        if (key.name !== "c") stop();
    };
    const asked = ask(end.signal);
    input.on("keypress", onKey);
    input.on("end", stop);
    input.on("close", stop);
    try {
        const answer = await asked;
        if (isEnded || isCancel(answer)) cancelPrompt();
        return answer as T;
    } finally {
        input.off("keypress", onKey);
        input.off("end", stop);
        input.off("close", stop);
    }
}

export const log: PromptLog = {
    info(message) {
        clackLog.info(message);
    },
    success(message) {
        clackLog.success(message);
    },
    warn(message) {
        clackLog.warn(message);
    },
    error(message) {
        clackLog.error(message);
    },
    message(message) {
        clackLog.message(message);
    },
    step(message) {
        clackLog.step(message);
    },
};

export function intro(title: string): void {
    clackIntro(title);
}

export function outro(message: string): void {
    clackOutro(message);
}

export function note(message: string, title?: string): void {
    clackNote(message, title);
}

/** What ends a command that waits under a spinner, and the status that it ends with. */
const BREAKS = [
    ["SIGINT", 1],
    ["SIGTERM", 143],
    ["SIGHUP", 129],
] as const;

/**
 * Under a spinner Clack ends the process by itself for a Ctrl-C, with status 0, so that no caller hears of it. The command is
 * cancelled then as by a question, and its status is 1. Clack also hears the first key alone of those that arrive at once, and
 * for a signal it ends the spinner and not the command. So each of these is looked for here as well, by the keys that end
 * the command at a question.
 */
export function spinner(): PromptSpinner {
    const s = clackSpinner({ cancelMessage: "Cancelled." });
    const breaksOff = (status: number): void => {
        if (status === 0) process.exitCode = 1;
    };
    const onKey = (_text: string | undefined, key: Key): void => {
        if (endsCommand(key)) process.exit(1);
    };
    const signals = BREAKS.map(([name, status]) => [name, () => process.exit(status)] as const);
    return {
        start(message?: string) {
            process.on("exit", breaksOff);
            s.start(message);
            process.stdin.on("keypress", onKey);
            for (const [name, end] of signals) process.on(name, end);
        },
        stop(message?: string) {
            process.off("exit", breaksOff);
            process.stdin.off("keypress", onKey);
            s.stop(message);
            // One that came while the command worked without a pause is read by the event loop only once this turn is over, and
            // the turn can be behind its reads already.
            const release = () => {
                for (const [name, end] of signals) process.off(name, end);
            };
            setImmediate(() => setImmediate(release));
        },
        message(message: string) {
            s.message(message);
        },
    };
}

/** How long an Enter behind a letter still belongs to the letter. Chosen, and measured on nobody. */
const LETTER_MS = 500;

/**
 * Clack's own question takes `y` or `n` for the answer at once. Who types Enter behind the letter, as other programs want
 * it, then answers the next question unseen. Here the letter waits for that Enter, and answers without one after `LETTER_MS`.
 */
class YesOrNo extends ConfirmPrompt {
    /** The clock of the wait. */
    after: After = after;
    #letGo: (() => void) | undefined;

    override emit: ConfirmPrompt["emit"] = (event, ...data) => {
        // Another choice, an answer and a break end the wait, so that no Enter comes to a later question.
        if (["confirm", "cursor", "finalize", "cancel"].includes(event)) this.#letGo?.();
        // A line feed is an Enter, as a paste and some terminals write it. Clack takes it for an arrow.
        if (event === "cursor" && data[0] === "enter") {
            this.state = "submit";
            return;
        }
        if (event !== "confirm") return super.emit(event, ...data);
        this.value = data[0] === true;
        const enter = { sequence: "\r", name: "return", ctrl: false, meta: false, shift: false };
        this.#letGo = this.after(LETTER_MS, () => this.input.emit("keypress", "\r", enter));
    };
}

export async function confirm(
    message: string,
    defaultYes = true,
    terminal: Terminal = {},
): Promise<boolean> {
    const { input, output } = terminal;
    const bar = `${styleText("gray", S_BAR)}  `;
    const question = (signal: AbortSignal) =>
        new YesOrNo({
            input,
            output,
            signal,
            active: "Yes",
            inactive: "No",
            initialValue: defaultYes,
            render() {
                const lead = `${styleText("gray", S_BAR)}\n`;
                const asked = `${lead}${wrapTextWithPrefix(terminal.output, message, bar, `${symbol(this.state)}  `)}\n`;
                const answer = this.value ? "Yes" : "No";
                if (this.state === "submit") return `${asked}${bar}${styleText("dim", answer)}`;
                if (this.state === "cancel")
                    return `${asked}${bar}${styleText(["strikethrough", "dim"], answer)}\n${styleText("gray", S_BAR)}`;
                const choices = ["Yes", "No"].map((choice) =>
                    choice === answer
                        ? `${styleText("green", S_RADIO_ACTIVE)} ${choice}`
                        : styleText("dim", `${S_RADIO_INACTIVE} ${choice}`),
                );
                return [
                    `${asked}${styleText("cyan", S_BAR)}  ${choices.join(styleText("dim", " / "))}`,
                    styleText("cyan", S_BAR_END),
                    "",
                ].join("\n");
            },
        });
    return await answerOf<boolean>(async (signal) => {
        const asked = question(signal);
        if (terminal.after) asked.after = terminal.after;
        return (await asked.prompt()) as boolean | symbol;
    }, terminal);
}

export async function text(
    message: string,
    options: {
        placeholder?: string;
        initialValue?: string;
        validate?: (value: string) => string | undefined;
    } = {},
): Promise<string> {
    return await answerOf((signal) =>
        clackText({
            signal,
            message,
            placeholder: options.placeholder,
            initialValue: options.initialValue,
            validate: options.validate
                ? (value) => {
                      const str = typeof value === "string" ? value : "";
                      const err = options.validate?.(str);
                      return err ?? undefined;
                  }
                : undefined,
        }),
    );
}

// `Option<T>` resolves differently for primitive and object values, so the wrapper casts the structurally correct option at the Clack boundary.
type ClackOptionsArray = any;

function toClackOption(opt: SelectOption): { label: string; value: string; hint?: string } {
    // `recommended` appends a label suffix and must not set Clack's `hint`, which would display the suffix twice on the active row.
    const label = opt.recommended ? `${opt.label} (recommended)` : opt.label;
    const hint = opt.recommended ? undefined : opt.hint;
    return hint === undefined ? { label, value: opt.value } : { label, value: opt.value, hint };
}

export async function selectOne(message: string, options: SelectOption[]): Promise<string> {
    return await answerOf((signal) =>
        clackSelect<string>({
            signal,
            message,
            options: options.map(toClackOption) as ClackOptionsArray,
        }),
    );
}

export async function selectMany(
    message: string,
    options: SelectOption[],
    initial?: string[],
): Promise<string[]> {
    return await answerOf((signal) =>
        clackMultiselect<string>({
            signal,
            message,
            options: options.map(toClackOption) as ClackOptionsArray,
            required: false,
            initialValues: initial,
        }),
    );
}

/** What a list without an initial value opens on. The prompt always has some option under its cursor, and Enter takes it. */
const NONE: SelectOption = { label: "(none)", value: "" };

/**
 * Whether a line of a list is shown for what was typed. A blank around the word is no part of it, as behind a paste.
 * {@link NONE} is no line to search for: a word leaves the cursor on the first line that has it.
 */
function matchesSearch(search: string, { label, hint, value }: SelectOption): boolean {
    const word = search.trim().toLowerCase();
    if (value === NONE.value) return word === "";
    return [label, hint, value].some((text) => text?.toLowerCase().includes(word));
}

export async function selectAutocomplete(
    message: string,
    options: SelectOption[],
    opts: { placeholder?: string; maxItems?: number; initialValue?: string } = {},
    terminal: Terminal = {},
): Promise<string> {
    const { initialValue } = opts;
    const listed = initialValue === undefined ? [NONE, ...options] : options;
    const { input, output } = terminal;
    const question = (signal: AbortSignal) =>
        clackAutocomplete<string>({
            input,
            output,
            signal,
            message,
            options: listed.map(toClackOption) as ClackOptionsArray,
            placeholder: opts.placeholder,
            maxItems: opts.maxItems ?? 10,
            initialValue,
            filter: (search, option) => matchesSearch(search, option as SelectOption),
            validate: (value) => {
                // The prompt has no value where no line is left to choose.
                if (value === undefined)
                    return "No line of the list has that. Change what you typed.";
                return value === NONE.value
                    ? "Nothing is chosen yet. Type a word to search for, or move to a line."
                    : undefined;
            },
        });
    return await answerOf(question, terminal);
}

export const promptIO: PromptIO = {
    get interactive() {
        return process.stdin.isTTY === true;
    },
    intro,
    outro,
    note,
    log,
    spinner,
    confirm,
    text,
    selectOne,
    selectMany,
    selectAutocomplete,
};

export { isCancel };
