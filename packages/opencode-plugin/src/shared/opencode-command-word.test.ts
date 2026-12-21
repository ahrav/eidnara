import { describe, expect, it } from "bun:test";
import { openCodeCommandWord } from "./opencode-command-word";

const OPENCODE = ["bun", "/$bunfs/root/opencode"];

/**
 * `process.argv` as a probe plugin read it at its load in real OpenCode 1.19.6 processes started
 * through the installed launcher, with the model `fake/m` of the probe's configuration; for the
 * two processes that start the terminal client, the launcher's command line.
 */
const PROCESSES: Array<[string, string[], string | undefined]> = [
    ["run", [...OPENCODE, "run", "-m", "fake/m", "Why does the export job fail?"], "run"],
    [
        "run with a prompt that reads run",
        [...OPENCODE, "run", "--print-logs", "-m", "fake/m", "hello run"],
        "run",
    ],
    [
        "run behind --print-logs --log-level INFO",
        [...OPENCODE, "--print-logs", "--log-level", "INFO", "run", "-m", "fake/m", "pl prompt"],
        "run",
    ],
    ["run behind -m MODEL", [...OPENCODE, "-m", "fake/m", "run", "mfirst prompt"], "run"],
    [
        "run behind --printLogs",
        [...OPENCODE, "--printLogs", "run", "-m", "fake/m", "camel prompt"],
        "run",
    ],
    [
        "run behind --pure false",
        [...OPENCODE, "--pure", "false", "run", "-m", "fake/m", "pure prompt"],
        "run",
    ],
    [
        "run behind --variant -1",
        [...OPENCODE, "--variant", "-1", "run", "-m", "fake/m", "variant prompt"],
        "run",
    ],
    // A one-hyphen group that holds its last letter's value: each process ran `run`, the first
    // with the file attached.
    [
        "run behind -fFILE",
        [...OPENCODE, "-f/tmp/export.log", "run", "-m", "fake/m", "fattached prompt"],
        "run",
    ],
    ["run behind -m5", [...OPENCODE, "-m5", "run", "m5 prompt"], "run"],
    [
        "run behind a dotted key",
        [...OPENCODE, "-p.secret=1", "run", "-m", "fake/m", "dotted p prompt"],
        "run",
    ],
    // OpenCode passes over the word `completion`: the process ran `run`.
    [
        "run behind completion",
        [...OPENCODE, "completion", "run", "-m", "fake/m", "completion prompt"],
        "run",
    ],
    // A one-letter option takes a lone `--` as its value: each process runs `run`, the first with
    // the message `run "cdd prompt"`.
    ["run behind -c --", [...OPENCODE, "-c", "--", "run", "cdd prompt"], "run"],
    ["run behind -m --", [...OPENCODE, "-m", "--", "run", "mdd2 prompt"], "run"],
    ["run behind -c -", [...OPENCODE, "-c", "-", "run", "-m", "fake/m", "cdash prompt"], "run"],
    ["run behind -m -", [...OPENCODE, "-m", "-", "run", "mdash prompt"], "run"],
    // Where a lone `--` is no option's value, the process starts the terminal client, whose
    // server, the worker below, is where the plugin loads; its command line reads no word either.
    ["-- run", [...OPENCODE, "--", "run", "-m", "fake/m", "dd prompt"], undefined],
    ["-m MODEL -- run", [...OPENCODE, "-m", "fake/m", "--", "run", "mdd prompt"], undefined],
    ["the terminal client's worker", ["bun", "/$bunfs/root/src/cli/tui/worker.js"], undefined],
    ["serve", [...OPENCODE, "serve", "--port", "47123", "--hostname", "127.0.0.1"], "serve"],
    [
        "--mini with --prompt",
        [...OPENCODE, "--mini", "--prompt", "mini prompt", "-m", "fake/m"],
        undefined,
    ],
];

/** Lists no process gave, most where an argument reads `run` and the command is not `run`. */
const WRITTEN: Array<[string[], string | undefined]> = [
    [["serve", "--hostname", "run"], "serve"],
    [["--log-level", "run", "serve"], "serve"],
    [["--mini", "--prompt", "run"], undefined],
    [["github", "run"], "github"],
    [["completion", "serve", "run"], "serve"],
    [["completion"], undefined],
    [["completion", "--", "run"], undefined],
    // Each `completion` is passed over, wherever it stands among the positional arguments; the
    // word in capitals is not.
    [["--pure", "completion", "completion", "run"], "run"],
    [["COMPLETION", "run"], "COMPLETION"],
    [["run", "--", "run"], "run"],
    [["--pure=false", "run"], "run"],
    [["--title=", "run"], "run"],
    [["--no-replay", "run"], "run"],
    [["-h", "true", "run"], "run"],
    [["-h", "--", "run"], undefined],
    [["--log-level", "--", "run"], undefined],
    // A switch takes `true` or `false` in lower case alone, so `TRUE` is the word, as written.
    [["--pure", "TRUE", "run"], "TRUE"],
    // A lone `-` is no two-hyphen option's value, and is the word; a leading negative number is the
    // word too.
    [["--prompt", "-", "run"], "-"],
    [["-1", "run"], "-1"],
    // What only begins like a negative number is a group of options: `-1x` is no value of `-m`,
    // and its `x` takes `run`; `-1e5` holds the value of its `e`.
    [["-m", "-1x", "run"], undefined],
    [["-1e5", "run"], "run"],
    // The parser finds the value inside a group (`5`, `/bar`, `-1.5e3`, `x`, `/x`) and takes no
    // next argument for it, nor for a group that ends in a hyphen.
    [["-m5", "github", "run"], "github"],
    [["-mfoo/bar", "github", "run"], "github"],
    [["-f/tmp/x", "serve", "run"], "serve"],
    [["-cm-1.5e3", "run"], "run"],
    [["-ab=x", "run"], "run"],
    [["-m5/x", "run"], "run"],
    [["-c-", "run"], "run"],
    // The value may be a number of several digits, stand behind an upper-case letter, or hold `_`.
    [["-p123", "run"], "run"],
    [["-A5", "run"], "run"],
    [["-f/tmp/export_rows.log", "run"], "run"],
    // A group that holds no value gives the next argument to its last character: a leading `=`
    // names an option, and a number is a value behind a letter alone.
    [["-m5x", "run", "serve"], "serve"],
    [["-=x", "run", "serve"], "serve"],
    [["-/55", "run", "serve"], "serve"],
    // A dotted one-hyphen key takes the next argument only where it begins with no hyphen, so it
    // takes no negative number; a group with `_` among its options sets the option `_`, which
    // ends the search.
    [["-f./export.log", "run", "serve"], "serve"],
    [["-a.b", "-1", "run"], "-1"],
    [["-a.b=c", "run"], "run"],
    [["-a_/x", "run"], undefined],
    // `-m.`, with nothing behind its point, is no dotted key: its last character takes a lone `-`.
    [["-m.", "-", "run"], "run"],
    // A run of three hyphens, alone or before `=`, is positional, and the value of a one-hyphen
    // option alone.
    [["---", "run", "run"], "---"],
    [["---", "--pure", "run"], "---"],
    [["---=x", "run", "serve"], "---=x"],
    [["-m", "---", "github", "run"], "github"],
    [["--log-level", "---", "run"], "---"],
    // A one-hyphen option takes a negative number, with a fraction too, and neither `--x` nor `-x`.
    [["-m", "-1", "run"], "run"],
    [["-m", "-1.5", "run"], "run"],
    [["-m", "-.5", "run"], "run"],
    [["--variant", "-.5", "run"], "run"],
    [["-m", "--log-level", "run", "serve"], "serve"],
    [["-m", "-c", "run", "serve"], "serve"],
    [["-c", "-m", "x", "run"], "run"],
    // An `=` holds the value.
    [["-m=fake/m", "run"], "run"],
    // A group of letters, and a one-hyphen option of one character, take the next argument, as the
    // parser's last character does.
    [["-cm", "--", "run"], "run"],
    [["-.", "x", "run"], "run"],
    // `--h`, `--v` and a letter group ending in `h` or `v` are the help or version switch;
    // `--no-help` or `--no-version` clears it, so the parser runs the word.
    [["-ch", "serve", "--no-help", "run"], "serve"],
    [["-cv", "serve", "--no-version", "run"], "serve"],
    [["--h", "serve", "--no-help", "run"], "serve"],
    [["--v", "serve", "--no-version", "run"], "serve"],
    // Forms the parser reads as an option that takes the next argument: the `=` of `-m=`, `--no-`
    // and `--=x` take `run`.
    [["-m=", "run", "serve"], "serve"],
    [["--no-", "run", "serve"], "serve"],
    [["--=x", "run", "serve"], "serve"],
    // An option named `_`, negated or dotted, puts its value among the parser's positional
    // arguments; the rule stops with no word.
    [["-_", "serve", "run"], undefined],
    [["--_", "serve", "run"], undefined],
    [["-_=serve", "run"], undefined],
    [["--_=serve", "run"], undefined],
    [["--no-_", "run"], undefined],
    [["--_.x", "serve", "run"], undefined],
    [["--no-_.x", "run"], undefined],
    // An option whose name only begins with `_`, and `--no-_` holding a value, are options of their own.
    [["--_x", "serve", "run"], "run"],
    [["--no-_=x", "run"], "run"],
];

describe("OpenCode command word", () => {
    it.each(PROCESSES)("reads the command of %s", (_, argv, word) => {
        expect(openCodeCommandWord(argv.slice(2))).toBe(word);
    });

    it.each(WRITTEN)("reads %j as the command %j", (args, word) => {
        expect(openCodeCommandWord(args)).toBe(word);
    });

    // The switches `opencode --help` lists as booleans for every command, in each spelling the
    // parser takes, and help or version as the last letter of a group.
    it.each([
        "--print-logs",
        "--printLogs",
        "--pure",
        "--help",
        "--h",
        "-h",
        "-ch",
        "--version",
        "--v",
        "-v",
        "-cv",
    ])("takes no word as the value of the switch %s", (option) => {
        expect(openCodeCommandWord([option, "run", "Why?"])).toBe("run");
        expect(openCodeCommandWord([option, "false", "run", "Why?"])).toBe("run");
    });
});
