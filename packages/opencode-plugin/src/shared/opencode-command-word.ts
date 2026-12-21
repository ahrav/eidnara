/**
 * The switches OpenCode 1.19.6 declares for every command, in the spelling its parser accepts: a
 * switch takes only a literal `true` or `false` as its value.
 */
const SWITCHES = new Set([
    "--print-logs",
    "--printLogs",
    "--pure",
    "--help",
    "--h",
    "-h",
    "--version",
    "--v",
    "-v",
]);

const NEGATIVE = /^-([0-9]+(\.[0-9]+)?|\.[0-9]+)$/;

/** Three or more hyphens, alone or before `=`, which the parser reads as a positional argument. */
const HYPHENS = /^---+(=|$)/;

/**
 * An option that holds its value after `=`, a one-hyphen dotted key (`-a.b=c`) among them, or a
 * negated switch, which take no next argument.
 */
const HOLDS_VALUE = /^(--.+=|--no-.|-[^-]=.|-.\..+=)/;

/** A number as the parser reads one behind a letter of a one-hyphen group. */
const NUMBER = /^-?\d+(\.\d*)?(e-?\d+)?$/;

/**
 * Where a one-hyphen group of three or more characters holds a value of its own, as the parser
 * reads the group character by character: behind a letter that stands before a number to the
 * group's end (`-m5`), or behind a character that stands before one that is no letter, digit or
 * `_` and not the group's last (`-f/tmp/log`, `-ab=x`). The group's length where it holds none:
 * its last character then takes the next argument, unless it is a hyphen (`-c-`).
 */
function valueStart(arg: string): number {
    for (let at = 1; at < arg.length - 1; at++) {
        const rest = arg.slice(at + 1);
        if (rest === "-") break;
        if (/[A-Za-z]/.test(arg[at] ?? "") && NUMBER.test(rest)) return at + 1;
        if (at < arg.length - 2 && /\W/.test(arg[at + 1] ?? "")) return at + 1;
    }
    return arg.length;
}

/**
 * An option named `_`, alone, dotted or holding a value, or `--no-_` with no value, which the parser
 * writes among its positional arguments; `--no-_=x` is an option named `no-_`.
 */
const UNDERSCORE = /^--?_([.=]|$)|^--no-_(\.[^=]*)?$/;

/**
 * What the parser does not take as the value of a one-hyphen option; a negative number, which
 * has this shape, it takes all the same.
 */
const OPTION_AFTER_SHORT = /^(-|--)[^-]/;

/** An argument the parser reads as no option: one with no leading hyphen, or a negative number. */
function positional(arg: string): boolean {
    return !arg.startsWith("-") || NEGATIVE.test(arg);
}

/**
 * The command word of an OpenCode process, as its parser (yargs-parser 22.0.0) finds it in the
 * arguments behind the executable's entries (`process.argv.slice(2)`):
 * - a lone `--` that is no option's value ends the search with no word;
 * - the word is the first positional argument, lone `-` or run of hyphens that is no option's
 *   value, passing over each `completion`, the word OpenCode's command line (yargs 18.0.0)
 *   passes over when it looks for the command;
 * - an option named `_` ends the search with no word;
 * - an option that holds its value after `=` (`--log-level=INFO`, `-m=x`) or is a negated
 *   switch (`--no-replay`) takes no value;
 * - a one-hyphen dotted key (`-a.b`) takes the next argument where it begins with no hyphen;
 * - any other one-hyphen group of three or more characters that holds a value of its own
 *   (`-m5`, `-f/tmp/log`), as `valueStart` finds it, or ends in a hyphen (`-c-`), takes no value
 *   either; one with `_` among its options ends the search with no word, so the process's
 *   messages stay offered;
 * - a switch, and a one-hyphen group whose last letter is a switch (`-h`, `-v`), take only `true`
 *   or `false`;
 * - an option of two hyphens takes the next argument where it is positional; one of one hyphen,
 *   or the last character of a one-hyphen group, takes it where it is a negative number or no
 *   `-x` or `--x`, so also a lone `-`, a lone `--` or a run of hyphens.
 */
export function openCodeCommandWord(args: readonly string[]): string | undefined {
    for (let index = 0; index < args.length; index++) {
        const arg = args[index] ?? "";
        if (arg === "--") return undefined;
        if (arg === "completion") continue;
        if (arg === "-" || positional(arg) || HYPHENS.test(arg)) return arg;
        if (UNDERSCORE.test(arg)) return undefined;
        if (HOLDS_VALUE.test(arg)) continue;
        const short = !arg.startsWith("--");
        const next = args[index + 1];
        if (short && /^-.\../.test(arg)) {
            if (next !== undefined && !next.startsWith("-")) index++;
            continue;
        }
        if (short && arg.length > 2) {
            const value = valueStart(arg);
            if (arg.slice(1, value).includes("_")) return undefined;
            if (value < arg.length || arg.endsWith("-")) continue;
        }
        if (next === undefined) continue;
        const value = SWITCHES.has(short ? `-${arg.at(-1)}` : arg)
            ? next === "true" || next === "false"
            : short
              ? NEGATIVE.test(next) || !OPTION_AFTER_SHORT.test(next)
              : positional(next);
        if (value) index++;
    }
    return undefined;
}
