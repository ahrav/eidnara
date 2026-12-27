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

describe.if(process.platform !== "win32")("setup without a terminal", () => {
    const ownHomes = [process.env.HOME, process.env.XDG_CONFIG_HOME] as const;
    // Each entry is the call's kind and then what it was given: a note carries its title behind its text.
    const screen: unknown[][] = [];
    const titled = (argv: string[]) => [
        "intro",
        argv.includes("--dry-run") ? "Eidnara setup (dry run)" : "Eidnara setup",
    ];
    let home = "";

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

    it.each([
        "--harness opencode",
        "--harness opencode --dry-run",
        "--harness pi",
        "--harness pi --dry-run",
        "--dry-run",
        "",
    ])("setup_without_a_terminal_stops_ahead_of_every_question: eidnara setup %s", async (line) => {
        const argv = line.split(" ").filter(Boolean);
        let ends: number | Error = 0;
        const part = async () => {
            if (typeof ends !== "number") throw ends;
            return ends;
        };
        const openCode = spyOn(openCodeSetup, "runSetup").mockImplementation(part);
        const pi = spyOn(piSetup, "runSetup").mockImplementation(part);
        const piAlone = [adapters.getAdapter("pi")];
        const both = [adapters.getAdapter("opencode"), ...piAlone];
        const installed = spyOn(adapters, "getInstalledAdapters");
        const choice = spyOn(prompts, "selectOne").mockResolvedValue("pi");

        // The loaders prefer `XDG_CONFIG_HOME` over `HOME`, and an existing `eidnara.json` over a new `eidnara.jsonc`.
        // The file holds a model, which the message shows in no form, and an old date, which a write would move.
        const configHome = join(home, "config");
        const chosen = join(configHome, "eidnara", "eidnara.json");
        const kept = '{ "history_summarizer": { "model": "a-provider/a-model" } }';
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
        // The stop reads no file, so it says on a condition that the user's own switch outweighs the model.
        const unlessOff =
            " Where history_summarizer.disable is true in that file, " +
            "the summarizer stays off until you take that key out or set it to false.";
        // OpenCode reads the file too, whatever harness the run is for, so the message says what OpenCode needs.
        const forOpenCode =
            " OpenCode reads the same Eidnara config, and where its own compaction is on, " +
            "Eidnara stays off in OpenCode with a summarizer in that config: " +
            "for OpenCode, run `eidnara setup --harness opencode` in a terminal.";
        // With no absolute home there is no file to name. The message gives that cause in the words of both setups.
        const noHome =
            "No user configuration directory: " +
            "set HOME (or XDG_CONFIG_HOME) to an absolute path so eidnara.jsonc has a location.";
        const unset = shownFilePath(join(home, ".config", "eidnara", "eidnara.jsonc"));
        expect(shownFilePath(home)).toContain("/eidnara-\\n-setup-");
        // With no flag the selection asks where several are installed or none, and names the one where it finds one.
        const forms: [string | undefined, string | undefined, string, HarnessAdapter[]][] = [
            [home, undefined, `${acts}${unset}.${unlessOff}${forOpenCode}`, both],
            [home, configHome, `${acts}${shownFilePath(chosen)}.${unlessOff}${forOpenCode}`, []],
            [undefined, undefined, noHome, piAlone],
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
        for (const spy of [openCode, pi, choice]) expect(spy).not.toHaveBeenCalled();
        expect(readdirSync(home, { recursive: true })).toEqual(files);
        expect(readFileSync(chosen, "utf8")).toBe(kept);
        expect(statSync(chosen).mtime).toEqual(written);

        // The control: in a terminal the same command line asks for the harness where none is named, runs its part
        // and shows what the starting head showed, whichever way the part ends.
        installed.mockReturnValue(both);
        const named = argv.includes("--harness");
        const [called, other] = argv.includes("opencode") ? [openCode, pi] : [pi, openCode];
        const dryRun = argv.includes("--dry-run");
        const given: unknown[] = called === pi ? [{ dryRun }] : [dryRun];
        const [step, ...next] =
            called === pi
                ? [
                      "Configuring Pi (@eidnara/pi)…",
                      "Restart your Pi session so the extension registers.",
                      "Verify with: eidnara doctor --harness pi",
                  ]
                : [
                      "Configuring OpenCode (@eidnara/opencode)…",
                      "Restart OpenCode, including a server that `opencode attach` clients use, so the plugin loads.",
                      "Verify with: eidnara doctor",
                  ];
        const done = dryRun
            ? [["outro", "Dry run done — no changes were made."]]
            : [
                  ["note", next.join("\n"), "Next steps"],
                  ["outro", "Done."],
              ];
        const failed = ["outro", "Setup finished with warnings — see above."];
        const cancelled = new prompts.PromptCancelledError();
        const inTerminal = () =>
            withStdinTTY(true, () => runSetup(argv)).catch((thrown: unknown) => thrown);
        // How the part ends, what setup answers, and what it shows behind its title and the part's line.
        const runs: [number | Error, unknown, unknown[][]][] = [
            [0, 0, done],
            [1, 1, [failed]],
            [new Error("the part's own words"), 1, [["error", "the part's own words"], failed]],
            // The entry answers a cancellation with status 0.
            [cancelled, cancelled, [["outro", "Setup cancelled — nothing further was changed."]]],
        ];
        for (const [end, answer, shown] of runs) {
            ends = end;
            screen.length = 0;
            expect(await inTerminal()).toBe(answer);
            expect(screen).toEqual([titled(argv), ["step", step], ...shown]);
        }
        expect(called.mock.calls as unknown[][]).toEqual(runs.map(() => given));
        expect(other).not.toHaveBeenCalled();
        expect(choice).toHaveBeenCalledTimes(named ? 0 : runs.length);
        if (named) return;

        // A cancelled choice of the harness leaves as a cancellation too, and no part runs behind it.
        choice.mockRejectedValueOnce(cancelled);
        screen.length = 0;
        expect(await inTerminal()).toBe(cancelled);
        expect(screen).toEqual([titled(argv)]);

        // The selection's other two roads: it takes the one harness it finds, and it asks where it finds none.
        const roads: [HarnessAdapter[], unknown[]][] = [
            [piAlone, ["info", "Detected Pi — using it for setup."]],
            [[], ["warn", "No supported harness was detected on PATH (opencode, pi)."]],
        ];
        ends = 0;
        for (const [found, says] of roads) {
            installed.mockReturnValue(found);
            screen.length = 0;
            expect(await inTerminal()).toBe(0);
            expect(screen).toEqual([titled(argv), says, ["step", step], ...done]);
        }
        expect(called).toHaveBeenCalledTimes(runs.length + roads.length);
        const amongSeveral = "Multiple harnesses detected — which one to setup?";
        expect(choice.mock.calls.map(([question]) => question)).toEqual([
            ...runs.map(() => amongSeveral),
            amongSeveral,
            "Which harness do you want to setup?",
        ]);
    });

    it.each<[string, [string, string][]]>([
        [
            "--harness --dryrun",
            [
                ["error", "Unknown option: --dryrun"],
                ["message", "Supported options: --dry-run, --harness <opencode|pi>"],
            ],
        ],
        ["--harness", [["error", "Missing value for --harness (expected opencode or pi)"]]],
        ["--harness omp", [["error", "Invalid --harness value: omp (expected opencode or pi)"]]],
        // The flag need not stand first for the selection to refuse its value ahead of the stop.
        [
            "--dry-run --harness omp",
            [["error", "Invalid --harness value: omp (expected opencode or pi)"]],
        ],
    ])("refuses %s in its own words", async (line, said) => {
        const argv = line.split(" ");
        expect(await withStdinTTY(undefined, () => runSetup(argv))).toBe(1);
        expect(screen).toEqual([
            titled(argv),
            ...said,
            ["outro", "Setup stopped — correct the command arguments and try again."],
        ]);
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
