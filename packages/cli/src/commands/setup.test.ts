import { afterEach, beforeEach, describe, expect, it, spyOn } from "bun:test";
import { execFileSync } from "node:child_process";
import {
    existsSync,
    mkdirSync,
    mkdtempSync,
    readdirSync,
    readFileSync,
    rmSync,
    writeFileSync,
} from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import * as adapters from "../adapters";
import { OMP_UNSUPPORTED } from "../lib/omp-helpers";
import * as prompts from "../lib/prompts";
import { runSetup, unknownSetupArguments } from "./setup";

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
        expect(unknownSetupArguments(["--harness", "pi", "--harness", "omp"])).toEqual([
            "--harness omp (repeated)",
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

describe("setup for Oh My Pi", () => {
    const saved = new Map<string, string | undefined>();
    let root: string;
    let commandLog: string;
    let errors: string[];
    let questions: string[];
    let spies: { mockRestore(): void }[];

    beforeEach(() => {
        root = mkdtempSync(join(tmpdir(), "eidnara-setup-omp-"));
        commandLog = join(root, "commands.log");
        const bin = join(root, "bin");
        mkdirSync(bin);
        writeFileSync(join(bin, "omp"), `#!/bin/sh\necho "$*" >> "${commandLog}"\n`, {
            mode: 0o755,
        });
        for (const [key, value] of [
            ["PATH", bin],
            ["HOME", root],
            ["XDG_CONFIG_HOME", join(root, ".config")],
            ["PI_CODING_AGENT_DIR", undefined],
        ] as const) {
            saved.set(key, process.env[key]);
            if (value === undefined) delete process.env[key];
            else process.env[key] = value;
        }
        errors = [];
        questions = [];
        const asked = (message: string): never => {
            questions.push(message);
            throw new Error(`unexpected question: ${message}`);
        };
        spies = [
            spyOn(prompts.log, "error").mockImplementation((message: string) => {
                errors.push(message);
            }),
            spyOn(prompts, "selectOne").mockImplementation(async (message) => asked(message)),
            spyOn(prompts.promptIO, "selectOne").mockImplementation(async (m) => asked(m)),
            spyOn(prompts.promptIO, "confirm").mockImplementation(async (m) => asked(m)),
            spyOn(prompts.promptIO, "text").mockImplementation(async (m) => asked(m)),
        ];
    });

    afterEach(() => {
        for (const spy of spies) spy.mockRestore();
        for (const [key, value] of saved) {
            if (value === undefined) delete process.env[key];
            else process.env[key] = value;
        }
        rmSync(root, { recursive: true, force: true });
    });

    const expectStopped = async (argv: string[]) => {
        expect(await runSetup(argv)).toBe(1);
        expect(errors).toEqual([`${OMP_UNSUPPORTED} Setup changed nothing.`]);
        expect(questions).toEqual([]);
        expect(existsSync(commandLog)).toBe(false);
        expect(readdirSync(root)).toEqual(["bin"]);
    };

    it("stops ahead of every question and every change where --harness names it", async () => {
        await expectStopped(["--harness", "omp"]);
        errors.length = 0;
        await expectStopped(["--harness", "omp", "--dry-run"]);
        // The launcher does record a start, so its silence above says that there was none.
        execFileSync(join(root, "bin", "omp"), ["config", "get", "x"]);
        expect(readFileSync(commandLog, "utf-8")).toBe("config get x\n");
    });

    it("stops as well where it is the only harness that setup finds", async () => {
        const installed = spyOn(adapters, "getInstalledAdapters").mockReturnValue([
            adapters.getAdapter("omp"),
        ]);
        spies.push(installed);
        await expectStopped([]);
        expect(installed).toHaveBeenCalledTimes(1);
    });
});
