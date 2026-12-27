import { afterEach, beforeEach, describe, expect, it, mock, spyOn } from "bun:test";
import { mkdirSync, mkdtempSync, readdirSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { dirname, join } from "node:path";
import { shownFilePath } from "@eidnara/opencode/config/schema/eidnara";
import * as adapters from "../adapters";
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

/** Runs `body` with standard input that is, or is not, a terminal, and puts the test runner's own back. */
async function withStdinTTY<T>(isTTY: true | undefined, body: () => Promise<T>): Promise<T> {
    const own = Object.getOwnPropertyDescriptor(process.stdin, "isTTY");
    Object.defineProperty(process.stdin, "isTTY", { value: isTTY, configurable: true });
    try {
        return await body();
    } finally {
        if (own === undefined) Reflect.deleteProperty(process.stdin, "isTTY");
        else Object.defineProperty(process.stdin, "isTTY", own);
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
    const screen: [kind: string, text: string][] = [];
    let home = "";

    beforeEach(() => {
        // The message shows a line feed in the path by its escape.
        home = mkdtempSync(join(tmpdir(), "eidnara-\n-setup-"));
        screen.length = 0;
        const shows = (kind: string) => (text: string) => {
            screen.push([kind, text]);
        };
        for (const kind of ["info", "success", "warn", "error", "message", "step"] as const) {
            spyOn(prompts.log, kind).mockImplementation(shows(kind));
        }
        spyOn(prompts, "outro").mockImplementation(shows("outro"));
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
        let status = 0;
        const part = async () => status;
        const openCode = spyOn(openCodeSetup, "runSetup").mockImplementation(part);
        const pi = spyOn(piSetup, "runSetup").mockImplementation(part);
        spyOn(adapters, "getInstalledAdapters").mockReturnValue([
            adapters.getAdapter("opencode"),
            adapters.getAdapter("pi"),
        ]);
        const choice = spyOn(prompts, "selectOne").mockResolvedValue("pi");

        // The loaders prefer `XDG_CONFIG_HOME` over `HOME`, and an existing `eidnara.json` over a new `eidnara.jsonc`.
        const configHome = join(home, "config");
        const chosen = join(configHome, "eidnara", "eidnara.json");
        mkdirSync(dirname(chosen), { recursive: true });
        writeFileSync(chosen, "{}");
        const files = readdirSync(home, { recursive: true });

        const said =
            "Setup did not run: it asks its questions in a terminal, and standard input is none. " +
            "Nothing was asked, written or registered. ";
        const acts =
            "Run it in a terminal. " +
            "To set the summarizer model without one, write history_summarizer.model into ";
        // OpenCode reads the file too, so the message says what OpenCode needs unless the run is for Pi alone.
        const forOpenCode = argv.includes("pi")
            ? ""
            : " OpenCode reads the same Eidnara config, and where its own compaction is on, " +
              "Eidnara stays off in OpenCode with a summarizer in that config: " +
              "for OpenCode, run `eidnara setup --harness opencode` in a terminal.";
        // With no home there is no file to name, and setup in a terminal would stop for the same cause.
        const noHome =
            "No user configuration directory: " +
            "set HOME (or XDG_CONFIG_HOME) to an absolute path so eidnara.jsonc has a location.";
        const unset = shownFilePath(join(home, ".config", "eidnara", "eidnara.jsonc"));
        expect(shownFilePath(home)).toContain("/eidnara-\\n-setup-");
        for (const [atHome, atConfigHome, next] of [
            [home, undefined, `${acts}${unset}.${forOpenCode}`],
            [home, configHome, `${acts}${shownFilePath(chosen)}.${forOpenCode}`],
            [undefined, undefined, noHome],
        ] as const) {
            setHomes(atHome, atConfigHome);
            screen.length = 0;
            expect(await withStdinTTY(undefined, () => runSetup(argv))).toBe(1);
            expect(screen).toEqual([
                ["message", `${said}${next}`],
                ["outro", "Setup stopped."],
            ]);
        }
        for (const spy of [openCode, pi, choice]) expect(spy).not.toHaveBeenCalled();
        expect(readdirSync(home, { recursive: true })).toEqual(files);
        expect(readFileSync(chosen, "utf8")).toBe("{}");

        // The control: in a terminal the same command line asks for the harness where none is named, and runs its part.
        const [called, other] = argv.includes("opencode") ? [openCode, pi] : [pi, openCode];
        const dryRun = argv.includes("--dry-run");
        const given: unknown[] = called === pi ? [{ dryRun }] : [dryRun];
        screen.length = 0;
        for (status of [0, 1]) {
            expect(await withStdinTTY(true, () => runSetup(argv))).toBe(status);
        }
        expect(called.mock.calls as unknown[][]).toEqual([given, given]);
        expect(other).not.toHaveBeenCalled();
        expect(choice).toHaveBeenCalledTimes(argv.includes("--harness") ? 0 : 2);
        expect(screen.map(([kind]) => kind)).toEqual(["step", "outro", "step", "outro"]);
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
    ])("refuses %s in its own words", async (line, said) => {
        expect(await withStdinTTY(undefined, () => runSetup(line.split(" ")))).toBe(1);
        expect(screen).toEqual([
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
