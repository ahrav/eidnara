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

function handleCancel(value: unknown): void {
    if (isCancel(value)) cancelPrompt();
}

/** Long enough for the event loop to read what the terminal holds. */
const DROP_MS = 10;

/**
 * Drops the keys that were typed before a question stands, as while setup waits for a harness to answer: the terminal
 * holds them, and the question would take them for its answer. Ctrl-C among them still ends the command. Input that is no
 * terminal is left as it is.
 */
async function dropKeysTypedAhead(input: Readable = process.stdin): Promise<void> {
    const isOwn = input === process.stdin;
    if (isOwn && !process.stdin.isTTY) return;
    let isCancelled = false;
    const drop = (keys: Buffer | string): void => {
        isCancelled ||= keys.includes("\u0003");
    };
    // Without the raw mode the terminal gives a letter only behind an Enter.
    if (isOwn) process.stdin.setRawMode(true);
    input.on("data", drop);
    // A question or a spinner that is over has paused the input, and a listener alone does not start it again.
    input.resume();
    await new Promise((resolve) => setTimeout(resolve, DROP_MS));
    input.off("data", drop);
    input.pause();
    if (isOwn) process.stdin.setRawMode(false);
    if (isCancelled) cancelPrompt();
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

export function spinner(): PromptSpinner {
    const s = clackSpinner();
    return {
        start(message?: string) {
            s.start(message);
        },
        stop(message?: string) {
            s.stop(message);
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
    #waiting: NodeJS.Timeout | undefined;

    override emit: ConfirmPrompt["emit"] = (event, ...data) => {
        // Another choice, an answer and a break end the wait, so that no Enter comes to a later question.
        if (event === "confirm" || event === "cursor" || event === "finalize")
            clearTimeout(this.#waiting);
        if (event !== "confirm") return super.emit(event, ...data);
        this.value = data[0] === true;
        const enter = { sequence: "\r", name: "return", ctrl: false, meta: false, shift: false };
        this.#waiting = setTimeout(() => this.input.emit("keypress", "\r", enter), LETTER_MS);
    };
}

export async function confirm(
    message: string,
    defaultYes = true,
    terminal: { input?: Readable; output?: Writable } = {},
): Promise<boolean> {
    await dropKeysTypedAhead(terminal.input);
    const bar = `${styleText("gray", S_BAR)}  `;
    const result = await new YesOrNo({
        ...terminal,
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
    }).prompt();
    handleCancel(result);
    return result as boolean;
}

export async function text(
    message: string,
    options: {
        placeholder?: string;
        initialValue?: string;
        validate?: (value: string) => string | undefined;
    } = {},
): Promise<string> {
    await dropKeysTypedAhead();
    const result = await clackText({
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
    });
    handleCancel(result);
    return result as string;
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
    await dropKeysTypedAhead();
    const result = await clackSelect<string>({
        message,
        options: options.map(toClackOption) as ClackOptionsArray,
    });
    handleCancel(result);
    return result as string;
}

export async function selectMany(
    message: string,
    options: SelectOption[],
    initial?: string[],
): Promise<string[]> {
    await dropKeysTypedAhead();
    const result = await clackMultiselect<string>({
        message,
        options: options.map(toClackOption) as ClackOptionsArray,
        required: false,
        initialValues: initial,
    });
    handleCancel(result);
    return result as string[];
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
    terminal: { input?: Readable; output?: Writable } = {},
): Promise<string> {
    const { initialValue } = opts;
    const listed = initialValue === undefined ? [NONE, ...options] : options;
    await dropKeysTypedAhead(terminal.input);
    const result = await clackAutocomplete<string>({
        ...terminal,
        message,
        options: listed.map(toClackOption) as ClackOptionsArray,
        placeholder: opts.placeholder,
        maxItems: opts.maxItems ?? 10,
        initialValue,
        filter: (search, option) => matchesSearch(search, option as SelectOption),
        validate: (value) => {
            // The prompt has no value where no line is left to choose.
            if (value === undefined) return "No line of the list has that. Change what you typed.";
            return value === NONE.value
                ? "Nothing is chosen yet. Type a word to search for, or move to a line."
                : undefined;
        },
    });
    handleCancel(result);
    return result as string;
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
