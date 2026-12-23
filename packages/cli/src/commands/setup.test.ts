import { describe, expect, it, spyOn } from "bun:test";
import { existsSync, mkdtempSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { getAdapter } from "../adapters";
import * as harnessSelect from "../lib/harness-select";
import { OMP_UNSUPPORTED } from "../lib/omp-helpers";
import * as prompts from "../lib/prompts";
import { runSetup, unknownSetupArguments } from "./setup";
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
    it("stops ahead of every question and every change and goes on with the next harness", async () => {
        const root = mkdtempSync(join(tmpdir(), "eidnara-setup-omp-"));
        const commandLog = join(root, "commands.log");
        writeFileSync(join(root, "omp"), `#!/bin/sh\necho "$*" >> "${commandLog}"\n`, {
            mode: 0o755,
        });
        const originalPath = process.env.PATH;
        process.env.PATH = root;
        const errors: string[] = [];
        const spies = [
            spyOn(harnessSelect, "resolveAdaptersForCommand").mockResolvedValue([
                getAdapter("omp"),
                getAdapter("pi"),
            ]),
            spyOn(prompts.log, "error").mockImplementation((message: string) => {
                errors.push(message);
            }),
        ];
        const pi = spyOn(piSetup, "runSetup").mockResolvedValue(0);
        try {
            expect(await runSetup([])).toBe(1);
            expect(errors).toEqual([`${OMP_UNSUPPORTED} Setup changed nothing.`]);
            expect(existsSync(commandLog)).toBe(false);
            expect(pi).toHaveBeenCalledTimes(1);
        } finally {
            for (const spy of [...spies, pi]) spy.mockRestore();
            if (originalPath === undefined) delete process.env.PATH;
            else process.env.PATH = originalPath;
            rmSync(root, { recursive: true, force: true });
        }
    });
});
