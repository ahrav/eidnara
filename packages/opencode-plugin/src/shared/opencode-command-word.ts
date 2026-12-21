/**
 * The switches OpenCode 1.19.6 declares for every command, in the spelling its parser accepts: a
 * switch takes only a literal `true` or `false` as its value.
 */
const SWITCHES = new Set([
    "--print-logs",
    "--printLogs",
    "--pure",
    "--help",
    "-h",
    "--version",
    "-v",
]);

const NEGATIVE = /^-([0-9]+(\.[0-9]+)?|\.[0-9]+)$/;

/** An argument the parser reads as no option: one with no leading hyphen, or a negative number. */
function positional(arg: string): boolean {
    return !arg.startsWith("-") || NEGATIVE.test(arg);
}

/**
 * The command word of an OpenCode process, as its parser (yargs-parser 22.0.0) finds it in the
 * arguments behind the executable's entries (`process.argv.slice(2)`):
 * - a lone `--` that is no option's value ends the search with no word;
 * - the word is the first positional argument or lone `-` that is no option's value;
 * - an option that holds `=` or begins with `--no-` takes no value;
 * - a one-hyphen option with a value attached (`-m5`, `-mfake/m`), whose value the parser finds
 *   inside it, ends the search with no word, so the process's messages stay offered as stored;
 * - a switch takes only `true` or `false`;
 * - any other option takes the next argument where it is positional, and an option of one hyphen
 *   also takes a lone `-` or a lone `--`.
 */
export function openCodeCommandWord(args: readonly string[]): string | undefined {
    for (let index = 0; index < args.length; index++) {
        const arg = args[index] ?? "";
        if (arg === "--") return undefined;
        if (arg === "-" || positional(arg)) return arg;
        if (arg.includes("=") || arg.startsWith("--no-")) continue;
        if (!arg.startsWith("--") && arg.length > 2 && !/^-[A-Za-z]+$/.test(arg)) return undefined;
        const next = args[index + 1];
        if (next === undefined) continue;
        const value = SWITCHES.has(arg)
            ? next === "true" || next === "false"
            : positional(next) || (!arg.startsWith("--") && (next === "-" || next === "--"));
        if (value) index++;
    }
    return undefined;
}
