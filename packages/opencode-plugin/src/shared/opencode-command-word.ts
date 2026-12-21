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

/** A negative number, which the parser reads as a value and not as an option. */
const NEGATIVE = /^-([0-9]+(\.[0-9]+)?|\.[0-9]+)$/;

/**
 * The command word of an OpenCode process, as its parser finds it in the arguments behind the
 * executable's entries (`process.argv.slice(2)`): the first argument, up to a `--`, that is
 * neither an option nor an option's value. An option takes the next argument as its value unless
 * it holds `=` or begins with `--no-`, where the next argument does not begin with a hyphen or is
 * a negative number, and behind a one-letter option also where it is a lone hyphen; a switch
 * takes only `true` or `false`. A lone `--` ends the search wherever it stands, so a reading that
 * differs from the parser's finds no word and leaves the process's messages offered as stored.
 */
export function openCodeCommandWord(args: readonly string[]): string | undefined {
    for (let index = 0; index < args.length; index++) {
        const arg = args[index] ?? "";
        if (arg === "--") return undefined;
        if (!arg.startsWith("-") || arg === "-" || NEGATIVE.test(arg)) return arg;
        if (arg.includes("=") || arg.startsWith("--no-")) continue;
        const next = args[index + 1];
        if (next === undefined || next === "--") continue;
        const value = SWITCHES.has(arg)
            ? next === "true" || next === "false"
            : !next.startsWith("-") ||
              NEGATIVE.test(next) ||
              (!arg.startsWith("--") && next === "-");
        if (value) index++;
    }
    return undefined;
}
