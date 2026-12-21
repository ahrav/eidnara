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

/** An option that holds its value after `=`, or a negated switch, which take no next argument. */
const HOLDS_VALUE = /^(--.+=|--no-.|-[^-]=.)/;

/** A one-hyphen group of letters, whose last letter takes the next argument. */
const LETTERS = /^-[A-Za-z]+$/;

/**
 * An option named `_`, alone, dotted or holding a value, or `--no-_` with no value, which the parser
 * writes among its positional arguments; `--no-_=x` is an option named `no-_`.
 */
const UNDERSCORE = /^--?_([.=]|$)|^--no-_(\.[^=]*)?$/;

/** What the parser does not take as the value of a one-hyphen option, beside a negative number. */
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
 *   value;
 * - an option named `_` ends the search with no word;
 * - an option that holds its value after `=` (`--log-level=INFO`, `-m=x`) or is a negated
 *   switch (`--no-replay`) takes no value;
 * - any other one-hyphen group of two or more characters that is not letters alone (`-m5`,
 *   `-mfoo/bar`, `-m=`), which the parser reads character by character, ends the search with no
 *   word, so the process's messages stay offered;
 * - a switch, and a one-hyphen group whose last letter is a switch (`-h`, `-v`), take only `true`
 *   or `false`;
 * - an option of two hyphens takes the next argument where it is positional; one of one hyphen
 *   takes it where it is a negative number or no `-x` or `--x`, so also a lone `-`, a lone `--`
 *   or a run of hyphens.
 */
export function openCodeCommandWord(args: readonly string[]): string | undefined {
    for (let index = 0; index < args.length; index++) {
        const arg = args[index] ?? "";
        if (arg === "--") return undefined;
        if (arg === "-" || positional(arg) || HYPHENS.test(arg)) return arg;
        if (UNDERSCORE.test(arg)) return undefined;
        if (HOLDS_VALUE.test(arg)) continue;
        const short = !arg.startsWith("--");
        if (short && arg.length > 2 && !LETTERS.test(arg)) return undefined;
        const next = args[index + 1];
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
