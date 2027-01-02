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
import { dirname, join, relative } from "node:path";
import { shownFilePath } from "@eidnara/opencode/config/schema/eidnara";
import {
    asUnsupportedMachine,
    UNSUPPORTED_MACHINE,
} from "@eidnara/opencode/testing/unsupported-machine";
import * as adapters from "../adapters";
import type { HarnessAdapter } from "../adapters/types";
import { dispatchCli, usageText } from "../dispatch";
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
 * Runs `body` with standard input, and with the two outputs, as a terminal or as none, and puts the test runner's own
 * streams back. Setup looks at its input alone: `eidnara setup < /dev/null` typed at a terminal stops, and
 * `eidnara setup 2>&1 | tee log` asks.
 */
async function withTerminals<T>(
    input: boolean,
    output: boolean,
    body: () => Promise<T>,
): Promise<T> {
    // A stream that is no terminal has no `isTTY`.
    const streams = [
        [process.stdin, input || undefined],
        [process.stdout, output || undefined],
        [process.stderr, output || undefined],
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

function setHomes(home?: string, configHome?: string, piAgentDir?: string): void {
    for (const [name, value] of [
        ["HOME", home],
        ["XDG_CONFIG_HOME", configHome],
        ["PI_CODING_AGENT_DIR", piAgentDir],
    ] as const) {
        if (value === undefined) delete process.env[name];
        else process.env[name] = value;
    }
}

describe.each([true, false])("setup with its outputs to a terminal: %p", (output) => {
    const { HOME, XDG_CONFIG_HOME, PI_CODING_AGENT_DIR } = process.env;
    const commandLines = [
        "--harness opencode",
        "--harness opencode --dry-run",
        "--harness pi",
        "--harness pi --dry-run",
        "--dry-run",
        "",
    ];
    const wordsOf = (line: string) => line.split(" ").filter(Boolean);
    const both = [adapters.getAdapter("opencode"), adapters.getAdapter("pi")];
    const cancelled = new prompts.PromptCancelledError();

    // Everything that setup shows, asks and runs, in its order: the call's kind, and then what it was given.
    const screen: unknown[][] = [];
    const shows =
        (kind: string) =>
        (...given: unknown[]) => {
            screen.push([kind, ...given]);
        };
    let home = "";
    // What the replacements answer: the harnesses that are installed, the one that the user picks, and how a part ends.
    let installed: HarnessAdapter[];
    let pick: "opencode" | "pi" | Error;
    let ends: number | Error;

    /** Runs the command from its entry, with a terminal for its input or without one. */
    const setup = (argv: string[], input: boolean) => {
        screen.length = 0;
        return withTerminals(input, output, () => dispatchCli(["setup", ...argv]));
    };

    beforeEach(() => {
        home = mkdtempSync(join(tmpdir(), "eidnara-setup-"));
        setHomes(home, join(home, "config"));
        for (const kind of ["info", "success", "warn", "error", "message", "step"] as const) {
            spyOn(prompts.log, kind).mockImplementation(shows(kind));
        }
        for (const kind of ["intro", "note", "outro"] as const) {
            spyOn(prompts, kind).mockImplementation(shows(kind));
        }
        // What goes past the prompts' functions shows as well.
        for (const kind of ["log", "info", "warn", "error", "debug"] as const) {
            spyOn(console, kind).mockImplementation(shows(`console.${kind}`));
        }
        for (const stream of [process.stdout, process.stderr]) {
            spyOn(stream, "write").mockImplementation((text) => {
                screen.push(["write", text]);
                return true;
            });
        }
        // No test here runs a real part, looks for a harness on the host or opens a question.
        [installed, pick, ends] = [both, "pi", 0];
        spyOn(adapters, "getInstalledAdapters").mockImplementation(() => installed);
        for (const [kind, module] of [
            ["opencode", openCodeSetup],
            ["pi", piSetup],
        ] as const) {
            spyOn(module, "runSetup").mockImplementation(async (...given: unknown[]) => {
                screen.push(["part", kind, ...given]);
                if (ends instanceof Error) throw ends;
                return ends;
            });
        }
        spyOn(prompts, "selectOne").mockImplementation(async (...question) => {
            screen.push(["selectOne", ...question]);
            if (pick instanceof Error) throw pick;
            return pick;
        });
        spyOn(prompts, "selectMany").mockImplementation(async (...question) => {
            screen.push(["selectMany", ...question]);
            throw new Error("setup asks for one harness");
        });
    });

    afterEach(() => {
        mock.restore();
        setHomes(HOME, XDG_CONFIG_HOME, PI_CODING_AGENT_DIR);
        rmSync(home, { recursive: true, force: true });
    });

    const titled = (argv: string[]) => [
        "intro",
        argv.includes("--dry-run") ? "Eidnara setup (dry run)" : "Eidnara setup",
    ];
    /** The line ahead of the harness's part, and the part with what it is given. */
    const part = (kind: "opencode" | "pi", argv: string[]) => {
        const dryRun = argv.includes("--dry-run");
        return kind === "pi"
            ? [
                  ["step", "Configuring Pi (@eidnara/pi)…"],
                  ["part", "pi", { dryRun }],
              ]
            : [
                  ["step", "Configuring OpenCode (@eidnara/opencode)…"],
                  ["part", "opencode", dryRun],
              ];
    };
    const nextSteps = {
        opencode:
            "Restart OpenCode, including a server that `opencode attach` clients use, so the plugin loads.\n" +
            "Verify with: eidnara doctor",
        pi:
            "Restart your Pi session so the extension registers.\n" +
            "Verify with: eidnara doctor --harness pi",
    };
    /** What stands behind a part that went well. */
    const done = (kind: "opencode" | "pi", argv: string[]) =>
        argv.includes("--dry-run")
            ? [["outro", "Dry run done — no changes were made."]]
            : [
                  ["note", nextSteps[kind], "Next steps"],
                  ["outro", "Done."],
              ];

    // The name of the home holds a line feed, which Windows has in no name.
    it.if(process.platform !== "win32").each(commandLines)(
        "setup_without_a_terminal_stops_ahead_of_every_question: eidnara setup %s",
        async (line) => {
            const argv = wordsOf(line);
            const base = join(home, "a-\n-home");
            // The loaders prefer `XDG_CONFIG_HOME` over `HOME`, and an existing `eidnara.json` over a new
            // `eidnara.jsonc`. One file holds what outweighs its model, and in the other the model counts. The message
            // shows no model of either, and a write would move the old date.
            const written = new Date("2020-02-02T00:00:00Z");
            const [outweighed, counts] = [
                '{ "model": "a-provider/a-model", "module_model": "a-provider/another", "disable": true }',
                '{ "model": "a-provider/a-model" }',
            ].map((block, index) => {
                const configHome = join(base, `config-${index}`);
                const file = join(configHome, "eidnara", "eidnara.json");
                const text = `{ "history_summarizer": ${block} }`;
                mkdirSync(dirname(file), { recursive: true });
                writeFileSync(file, text);
                utimesSync(file, written, written);
                return { configHome, file, text };
            });
            const files = readdirSync(home, { recursive: true });

            const said =
                "Setup did not run: it asks its questions in a terminal, and standard input is none. " +
                "Nothing was asked, written or registered. ";
            // The stop reads no file. So what a file can hold against the model is said of each, and on a condition.
            const acts = (file: string) =>
                "Run it in a terminal. " +
                `To set the summarizer model without one, write history_summarizer.model into ${shownFilePath(file)}. ` +
                "Where history_summarizer.module_model names a model there, that one goes ahead, with its own fallbacks: " +
                "take it out. " +
                "Where history_summarizer.disable is true in that file, no summarizer model in it is used " +
                "until you take that key out or set it to false. " +
                "With memory capture on, messages that waited for a model can go to it as well. " +
                "Restart OpenCode or Pi after the change. " +
                // OpenCode reads the file too, whatever harness the run is for, so the message says what OpenCode needs.
                "OpenCode reads the same Eidnara config, and where its own compaction is on, " +
                "Eidnara stays off in OpenCode with a summarizer in that config: " +
                "for OpenCode, run `eidnara setup --harness opencode` in a terminal.";
            // With no absolute home there is no file to name, and the message gives that cause.
            const noHome =
                "No user configuration directory: " +
                "set HOME (or XDG_CONFIG_HOME) to an absolute path so eidnara.jsonc has a location.";
            expect(shownFilePath(base)).toContain("/a-\\n-home");
            // Relative, and below the home of this test, where the look at its files would see a write.
            const relativeTo = (name: string) => relative(process.cwd(), join(base, name));
            // With no flag the selection asks where several are installed or none, and names the one where it finds one.
            const forms: [string | undefined, string | undefined, string, HarnessAdapter[]][] = [
                [base, undefined, acts(join(base, ".config", "eidnara", "eidnara.jsonc")), both],
                [base, outweighed.configHome, acts(outweighed.file), []],
                [base, counts.configHome, acts(counts.file), both],
                [undefined, undefined, noHome, [adapters.getAdapter("pi")]],
                [relativeTo("no-home"), relativeTo("no-config"), noHome, both],
            ];
            for (const [atHome, atConfigHome, next, found] of forms) {
                setHomes(atHome, atConfigHome);
                installed = found;
                const status = await setup(argv, false);
                // No question and no part is on the screen. The next test is the control, which sees both there.
                expect(screen).toEqual([
                    titled(argv),
                    ["message", `${said}${next}`],
                    ["outro", "Setup stopped."],
                ]);
                expect(status).toBe(1);
            }
            expect(readdirSync(home, { recursive: true })).toEqual(files);
            for (const { file, text } of [outweighed, counts]) {
                expect(readFileSync(file, "utf8")).toBe(text);
                expect(statSync(file).mtime).toEqual(written);
            }
        },
    );

    it.each(
        commandLines,
    )("says on a machine that is not supported why it asks nothing, and writes nothing: eidnara setup %s", async (line) => {
        const argv = wordsOf(line);
        const restore = asUnsupportedMachine();
        try {
            for (const input of [true, false]) {
                const files = readdirSync(home, { recursive: true });
                expect(await setup(argv, input)).toBe(1);
                expect(screen).toEqual([
                    titled(argv),
                    ["message", `${UNSUPPORTED_MACHINE} Nothing was asked, written or registered.`],
                    ["outro", "Setup stopped."],
                ]);
                expect(readdirSync(home, { recursive: true })).toEqual(files);
            }
        } finally {
            restore();
        }
    });

    const amongSeveral = [
        "selectOne",
        "Multiple harnesses detected — which one to setup?",
        [
            { label: "OpenCode", value: "opencode" },
            { label: "Pi", value: "pi" },
        ],
    ];
    const whereNoneIsFound = [
        "selectOne",
        "Which harness do you want to setup?",
        [
            { label: "OpenCode", value: "opencode", hint: "@eidnara/opencode" },
            { label: "Pi", value: "pi", hint: "@eidnara/pi" },
        ],
    ];

    it.each(
        commandLines,
    )("setup_in_a_terminal_runs_one_part_and_shows_how_it_ends: eidnara setup %s", async (line) => {
        const argv = wordsOf(line);
        const [kind, other] = argv.includes("opencode")
            ? (["opencode", "pi"] as const)
            : (["pi", "opencode"] as const);
        const failed = ["outro", "Setup finished with warnings — see above."];
        // How the part ends, the status, and what setup shows behind it.
        const runs: [number | Error, number, unknown[][]][] = [
            [0, 0, done(kind, argv)],
            [1, 1, [failed]],
            [new Error("the part's own words"), 1, [["error", "the part's own words"], failed]],
            [cancelled, 1, [["outro", "Setup cancelled — nothing further was changed."]]],
        ];
        // A harness that is named goes ahead of what is installed, also where the other one alone is.
        const named = argv.includes("--harness");
        const states = named ? [both, [adapters.getAdapter(other)]] : [both];
        for (const found of states) {
            for (const [end, answer, shown] of runs) {
                [installed, ends] = [found, end];
                const status = await setup(argv, true);
                expect(screen).toEqual([
                    titled(argv),
                    ...(named ? [] : [amongSeveral]),
                    ...part(kind, argv),
                    ...shown,
                ]);
                expect(status).toBe(answer);
            }
        }
    });

    it.each([
        "--dry-run",
        "",
    ])("setup_in_a_terminal_sets_up_the_harness_that_is_picked_or_found: eidnara setup %s", async (line) => {
        const argv = wordsOf(line);
        for (const [kind, name] of [
            ["opencode", "OpenCode"],
            ["pi", "Pi"],
        ] as const) {
            // What is installed, and what setup says and asks ahead of the part.
            const roads: [HarnessAdapter[], unknown[][]][] = [
                [both, [amongSeveral]],
                [
                    [],
                    [
                        ["warn", "No supported harness was detected on PATH (opencode, pi)."],
                        whereNoneIsFound,
                    ],
                ],
                [[adapters.getAdapter(kind)], [["info", `Detected ${name} — using it for setup.`]]],
            ];
            for (const [found, ahead] of roads) {
                [installed, pick] = [found, kind];
                const status = await setup(argv, true);
                expect(screen).toEqual([
                    titled(argv),
                    ...ahead,
                    ...part(kind, argv),
                    ...done(kind, argv),
                ]);
                expect(status).toBe(0);
            }
        }
    });

    it.each([
        "--dry-run",
        "",
    ])("setup_in_a_terminal_runs_no_part_behind_a_cancelled_choice: eidnara setup %s", async (line) => {
        const argv = wordsOf(line);
        pick = cancelled;
        const status = await setup(argv, true);
        expect(screen).toEqual([titled(argv), amongSeveral]);
        expect(status).toBe(1);
    });

    const refused = (line: string, ...said: unknown[][]): [string, unknown[][]] => [
        line,
        [
            titled(wordsOf(line)),
            ...said,
            ["outro", "Setup stopped — correct the command arguments and try again."],
        ],
    ];
    it.each<[string, unknown[][]]>([
        // The entry refuses this one ahead of setup. It takes what stands behind `--harness` for its value.
        [
            "--dryrun",
            [
                ["console.error", "Unknown setup argument: --dryrun"],
                ["console.log", usageText()],
            ],
        ],
        refused(
            "--harness --dryrun",
            ["error", "Unknown option: --dryrun"],
            ["message", "Supported options: --dry-run, --harness <opencode|pi>"],
        ),
        refused("--harness", ["error", "Missing value for --harness (expected opencode or pi)"]),
        refused("--harness omp", [
            "error",
            "Invalid --harness value: omp (expected opencode or pi)",
        ]),
        // The flag need not stand first for the selection to refuse its value ahead of the stop.
        refused("--dry-run --harness omp", [
            "error",
            "Invalid --harness value: omp (expected opencode or pi)",
        ]),
    ])("refuses %s in its own words, in a terminal and without one", async (line, shown) => {
        for (const input of [false, true]) {
            const status = await setup(wordsOf(line), input);
            expect(screen).toEqual(shown);
            expect(status).toBe(1);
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
            expect(await withTerminals(false, false, () => runSetup(["--harness", "omp"]))).toBe(1);
            expect(errors).toEqual(["Invalid --harness value: omp (expected opencode or pi)"]);
            expect(openCode).not.toHaveBeenCalled();
            expect(pi).not.toHaveBeenCalled();
        } finally {
            for (const spy of [error, openCode, pi]) spy.mockRestore();
        }
    });
});
