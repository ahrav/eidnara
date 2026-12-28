import { afterEach, beforeEach, describe, expect, it, mock, spyOn } from "bun:test";
import {
    mkdirSync,
    mkdtempSync,
    readdirSync,
    readFileSync,
    rmSync,
    statSync,
    utimesSync,
    writeFileSync,
} from "node:fs";
import { tmpdir } from "node:os";
import { dirname, join } from "node:path";
import { shownFilePath } from "@eidnara/opencode/config/schema/eidnara";
import * as adapters from "../adapters";
import type { HarnessAdapter } from "../adapters/types";
import { dispatchCli } from "../dispatch";
import * as prompts from "../lib/prompts";
import { runSetup, unknownSetupArguments } from "./setup";
import * as openCodeSetup from "./setup-opencode";
import * as piSetup from "./setup-pi";

describe("setup argument validation", () => {
    it("accepts the supported flags and the harness value", () => {
        expect(unknownSetupArguments([])).toEqual([]);
        expect(unknownSetupArguments(["--dry-run"])).toEqual([]);
        expect(unknownSetupArguments(["--harness", "pi", "--dry-run"])).toEqual([]);
    });

    it("reports misspelled or unsupported flags instead of ignoring them", () => {
        expect(unknownSetupArguments(["--dryrun"])).toEqual(["--dryrun"]);
        expect(unknownSetupArguments(["--dry-run=true"])).toEqual(["--dry-run=true"]);
        expect(unknownSetupArguments(["--harness=pi"])).toEqual(["--harness=pi"]);
        expect(unknownSetupArguments(["--harness", "pi", "extra"])).toEqual(["extra"]);
    });

    it("reports a repeated --harness instead of silently using the first", () => {
        expect(unknownSetupArguments(["--harness", "pi", "--harness", "opencode"])).toEqual([
            "--harness opencode (repeated)",
        ]);
        expect(unknownSetupArguments(["--harness", "pi", "--harness"])).toEqual([
            "--harness (repeated)",
        ]);
    });

    it("leaves a flag-shaped harness value for the harness parser to reject", () => {
        expect(unknownSetupArguments(["--harness", "--dry-run"])).toEqual([]);
        expect(unknownSetupArguments(["--harness"])).toEqual([]);
    });
});

/**
 * Runs `body` with standard input that is, or is not, a terminal, and puts the test runner's own streams back.
 * Standard output and standard error are the other way round each time, as in `eidnara setup < /dev/null` typed at a
 * terminal and in `eidnara setup 2>&1 | tee log`: setup looks at its input alone, whatever the test runner writes to.
 */
async function withStdinTTY<T>(isTTY: true | undefined, body: () => Promise<T>): Promise<T> {
    const streams = [
        [process.stdin, isTTY],
        [process.stdout, isTTY ? undefined : true],
        [process.stderr, isTTY ? undefined : true],
    ] as const;
    const own = streams.map(([stream]) => Object.getOwnPropertyDescriptor(stream, "isTTY"));
    try {
        for (const [stream, value] of streams) {
            Object.defineProperty(stream, "isTTY", { value, configurable: true });
        }
        return await body();
    } finally {
        streams.forEach(([stream], index) => {
            const descriptor = own[index];
            if (descriptor === undefined) Reflect.deleteProperty(stream, "isTTY");
            else Object.defineProperty(stream, "isTTY", descriptor);
        });
    }
}

function setHomes(home: string | undefined, configHome: string | undefined): void {
    for (const [name, value] of [
        ["HOME", home],
        ["XDG_CONFIG_HOME", configHome],
    ] as const) {
        if (value === undefined) delete process.env[name];
        else process.env[name] = value;
    }
}

describe.if(process.platform !== "win32")("setup with a terminal and without one", () => {
    const ownHomes = [process.env.HOME, process.env.XDG_CONFIG_HOME] as const;
    const commandLines = [
        "--harness opencode",
        "--harness opencode --dry-run",
        "--harness pi",
        "--harness pi --dry-run",
        "--dry-run",
        "",
    ];
    const both = [adapters.getAdapter("opencode"), adapters.getAdapter("pi")];
    const cancelled = new prompts.PromptCancelledError();
    // Each entry is the call's kind and then what it was given: a note carries its title behind its text.
    const screen: unknown[][] = [];
    const titled = (argv: string[]) => [
        "intro",
        argv.includes("--dry-run") ? "Eidnara setup (dry run)" : "Eidnara setup",
    ];
    // In a terminal: the line ahead of a harness's part, and what stands behind a part that went well.
    const steps = {
        opencode: "Configuring OpenCode (@eidnara/opencode)…",
        pi: "Configuring Pi (@eidnara/pi)…",
    };
    const nextSteps = {
        opencode:
            "Restart OpenCode, including a server that `opencode attach` clients use, so the plugin loads.\n" +
            "Verify with: eidnara doctor",
        pi:
            "Restart your Pi session so the extension registers.\n" +
            "Verify with: eidnara doctor --harness pi",
    };
    const done = (kind: "opencode" | "pi", argv: string[]) =>
        argv.includes("--dry-run")
            ? [["outro", "Dry run done — no changes were made."]]
            : [
                  ["note", nextSteps[kind], "Next steps"],
                  ["outro", "Done."],
              ];
    let home = "";

    /** Replaces both harness parts, the look for installed harnesses and the question for one. */
    const replaced = () => ({
        parts: {
            opencode: spyOn(openCodeSetup, "runSetup").mockResolvedValue(0),
            pi: spyOn(piSetup, "runSetup").mockResolvedValue(0),
        },
        installed: spyOn(adapters, "getInstalledAdapters").mockReturnValue(both),
        choice: spyOn(prompts, "selectOne").mockResolvedValue("pi"),
    });
    /** Runs the command from its entry, which answers a cancellation with status 0. */
    const inTerminal = (argv: string[]) =>
        withStdinTTY(true, () => dispatchCli(["setup", ...argv]));

    beforeEach(() => {
        // The message shows a line feed in the path by its escape.
        home = mkdtempSync(join(tmpdir(), "eidnara-\n-setup-"));
        screen.length = 0;
        const shows =
            (kind: string) =>
            (...given: unknown[]) => {
                screen.push([kind, ...given]);
            };
        for (const kind of ["info", "success", "warn", "error", "message", "step"] as const) {
            spyOn(prompts.log, kind).mockImplementation(shows(kind));
        }
        for (const kind of ["intro", "note", "outro"] as const) {
            spyOn(prompts, kind).mockImplementation(shows(kind));
        }
    });

    afterEach(() => {
        mock.restore();
        setHomes(...ownHomes);
        rmSync(home, { recursive: true, force: true });
    });

    it.each(
        commandLines,
    )("setup_without_a_terminal_stops_ahead_of_every_question: eidnara setup %s", async (line) => {
        const argv = line.split(" ").filter(Boolean);
        const { parts, installed, choice } = replaced();

        // The loaders prefer `XDG_CONFIG_HOME` over `HOME`, and an existing `eidnara.json` over a new `eidnara.jsonc`.
        // The file holds a model, which the message shows in no form, the switch that outweighs it, and an old date,
        // which a write would move.
        const configHome = join(home, "config");
        const chosen = join(configHome, "eidnara", "eidnara.json");
        const kept = '{ "history_summarizer": { "model": "a-provider/a-model", "disable": true } }';
        const written = new Date("2020-02-02T00:00:00Z");
        mkdirSync(dirname(chosen), { recursive: true });
        writeFileSync(chosen, kept);
        utimesSync(chosen, written, written);
        const files = readdirSync(home, { recursive: true });

        const said =
            "Setup did not run: it asks its questions in a terminal, and standard input is none. " +
            "Nothing was asked, written or registered. ";
        const acts =
            "Run it in a terminal. " +
            "To set the summarizer model without one, write history_summarizer.model into ";
        // The stop reads no file, so what a file can hold against the model is said on conditions, also of no file.
        const unlessOff =
            " Where history_summarizer.module_model names a model there, that one goes ahead, with its own fallbacks: " +
            "take it out. " +
            "Where history_summarizer.disable is true in that file, no summarizer model in it is used " +
            "until you take that key out or set it to false. " +
            "With memory capture on, messages that waited for a model can go to it as well. " +
            "Restart OpenCode or Pi after the change.";
        // OpenCode reads the file too, whatever harness the run is for, so the message says what OpenCode needs.
        const forOpenCode =
            " OpenCode reads the same Eidnara config, and where its own compaction is on, " +
            "Eidnara stays off in OpenCode with a summarizer in that config: " +
            "for OpenCode, run `eidnara setup --harness opencode` in a terminal.";
        // With no absolute home there is no file to name, and the message gives that cause.
        const noHome =
            "No user configuration directory: " +
            "set HOME (or XDG_CONFIG_HOME) to an absolute path so eidnara.jsonc has a location.";
        const unset = shownFilePath(join(home, ".config", "eidnara", "eidnara.jsonc"));
        expect(shownFilePath(home)).toContain("/eidnara-\\n-setup-");
        // With no flag the selection asks where several are installed or none, and names the one where it finds one.
        const forms: [string | undefined, string | undefined, string, HarnessAdapter[]][] = [
            [home, undefined, `${acts}${unset}.${unlessOff}${forOpenCode}`, both],
            [home, configHome, `${acts}${shownFilePath(chosen)}.${unlessOff}${forOpenCode}`, []],
            [undefined, undefined, noHome, [adapters.getAdapter("pi")]],
            ["home", "config", noHome, both],
        ];
        for (const [atHome, atConfigHome, next, found] of forms) {
            setHomes(atHome, atConfigHome);
            installed.mockReturnValue(found);
            screen.length = 0;
            expect(await withStdinTTY(undefined, () => runSetup(argv))).toBe(1);
            expect(screen).toEqual([
                titled(argv),
                ["message", `${said}${next}`],
                ["outro", "Setup stopped."],
            ]);
        }
        // The next test is the control: with the same replacements it sees the calls that this one rules out.
        for (const spy of [parts.opencode, parts.pi, choice]) expect(spy).not.toHaveBeenCalled();
        expect(readdirSync(home, { recursive: true })).toEqual(files);
        expect(readFileSync(chosen, "utf8")).toBe(kept);
        expect(statSync(chosen).mtime).toEqual(written);
    });

    it.each(
        commandLines,
    )("setup_in_a_terminal_runs_one_part_and_shows_how_it_ends: eidnara setup %s", async (line) => {
        const argv = line.split(" ").filter(Boolean);
        const { parts, installed, choice } = replaced();
        const [kind, other] = argv.includes("opencode")
            ? (["opencode", "pi"] as const)
            : (["pi", "opencode"] as const);
        const named = argv.includes("--harness");
        // A harness that is named goes ahead of what is installed: both at first, and then the other one alone.
        if (named)
            installed.mockReturnValueOnce(both).mockReturnValue([adapters.getAdapter(other)]);
        const dryRun = argv.includes("--dry-run");
        const given: unknown[] = kind === "pi" ? [{ dryRun }] : [dryRun];
        const failed = ["outro", "Setup finished with warnings — see above."];
        // How the part ends, the status, and what setup shows behind its title and the part's line.
        const runs: [number | Error, number, unknown[][]][] = [
            [0, 0, done(kind, argv)],
            [1, 1, [failed]],
            [new Error("the part's own words"), 1, [["error", "the part's own words"], failed]],
            [cancelled, 0, [["outro", "Setup cancelled — nothing further was changed."]]],
        ];
        for (const [end, status, shown] of runs) {
            if (typeof end === "number") parts[kind].mockResolvedValueOnce(end);
            else parts[kind].mockRejectedValueOnce(end);
            screen.length = 0;
            expect(await inTerminal(argv)).toBe(status);
            expect(screen).toEqual([titled(argv), ["step", steps[kind]], ...shown]);
        }
        expect(parts[kind].mock.calls as unknown[][]).toEqual(runs.map(() => given));
        expect(parts[other]).not.toHaveBeenCalled();
        expect(choice).toHaveBeenCalledTimes(named ? 0 : runs.length);
    });

    it.each([
        "--dry-run",
        "",
    ])("setup_in_a_terminal_sets_up_the_harness_that_is_picked_or_found: eidnara setup %s", async (line) => {
        const argv = line.split(" ").filter(Boolean);
        const { parts, installed, choice } = replaced();
        const amongSeveral = [
            { label: "OpenCode", value: "opencode" },
            { label: "Pi", value: "pi" },
        ];
        const withPackages = [
            { label: "OpenCode", value: "opencode", hint: "@eidnara/opencode" },
            { label: "Pi", value: "pi", hint: "@eidnara/pi" },
        ];
        for (const [kind, name, other] of [
            ["opencode", "OpenCode", "pi"],
            ["pi", "Pi", "opencode"],
        ] as const) {
            // What is installed, the question that is asked with its options, and what setup says ahead of it.
            const roads: [HarnessAdapter[], unknown[][], unknown[][]][] = [
                [both, [["Multiple harnesses detected — which one to setup?", amongSeveral]], []],
                [
                    [],
                    [["Which harness do you want to setup?", withPackages]],
                    [["warn", "No supported harness was detected on PATH (opencode, pi)."]],
                ],
                [
                    [adapters.getAdapter(kind)],
                    [],
                    [["info", `Detected ${name} — using it for setup.`]],
                ],
            ];
            // The user goes by the name that the question shows.
            choice.mockImplementation(async (_question, options) =>
                String(options.find(({ label }) => label === name)?.value),
            );
            for (const [found, questions, says] of roads) {
                installed.mockReturnValue(found);
                for (const spy of [choice, parts.opencode, parts.pi]) spy.mockClear();
                screen.length = 0;
                const status = await inTerminal(argv);
                // The options come first: with a wrong label the pick finds no harness, and the status alone would not say why.
                expect(choice.mock.calls as unknown[][]).toEqual(questions);
                expect(screen).toEqual([
                    titled(argv),
                    ...says,
                    ["step", steps[kind]],
                    ...done(kind, argv),
                ]);
                expect(status).toBe(0);
                expect(parts[kind]).toHaveBeenCalledTimes(1);
                expect(parts[other]).not.toHaveBeenCalled();
            }
        }
    });

    it.each([
        "--dry-run",
        "",
    ])("setup_in_a_terminal_runs_no_part_behind_a_cancelled_choice: eidnara setup %s", async (line) => {
        const argv = line.split(" ").filter(Boolean);
        const { parts, choice } = replaced();
        choice.mockRejectedValueOnce(cancelled);
        expect(await inTerminal(argv)).toBe(0);
        expect(screen).toEqual([titled(argv)]);
        for (const spy of [parts.opencode, parts.pi]) expect(spy).not.toHaveBeenCalled();
    });

    const misspelled: [string, string][] = [
        ["error", "Unknown option: --dryrun"],
        ["message", "Supported options: --dry-run, --harness <opencode|pi>"],
    ];
    it.each<[string, [string, string][]]>([
        ["--dryrun", misspelled],
        ["--harness --dryrun", misspelled],
        ["--harness", [["error", "Missing value for --harness (expected opencode or pi)"]]],
        ["--harness omp", [["error", "Invalid --harness value: omp (expected opencode or pi)"]]],
        // The flag need not stand first for the selection to refuse its value ahead of the stop.
        [
            "--dry-run --harness omp",
            [["error", "Invalid --harness value: omp (expected opencode or pi)"]],
        ],
    ])("refuses %s in its own words, in a terminal and without one", async (line, said) => {
        const argv = line.split(" ");
        replaced();
        for (const isTTY of [undefined, true] as const) {
            screen.length = 0;
            expect(await withStdinTTY(isTTY, () => runSetup(argv))).toBe(1);
            expect(screen).toEqual([
                titled(argv),
                ...said,
                ["outro", "Setup stopped — correct the command arguments and try again."],
            ]);
        }
    });
});

describe("setup for a harness Eidnara does not know", () => {
    it("names the harnesses it knows and sets nothing up", async () => {
        const errors: string[] = [];
        const error = spyOn(prompts.log, "error").mockImplementation((message: string) => {
            errors.push(message);
        });
        const openCode = spyOn(openCodeSetup, "runSetup").mockResolvedValue(0);
        const pi = spyOn(piSetup, "runSetup").mockResolvedValue(0);
        try {
            expect(await withStdinTTY(undefined, () => runSetup(["--harness", "omp"]))).toBe(1);
            expect(errors).toEqual(["Invalid --harness value: omp (expected opencode or pi)"]);
            expect(openCode).not.toHaveBeenCalled();
            expect(pi).not.toHaveBeenCalled();
        } finally {
            for (const spy of [error, openCode, pi]) spy.mockRestore();
        }
    });
});
