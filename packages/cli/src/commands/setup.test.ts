import { describe, expect, it, spyOn } from "bun:test";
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

describe("setup for a harness Eidnara does not know", () => {
    it("names the harnesses it knows and sets nothing up", async () => {
        const errors: string[] = [];
        const error = spyOn(prompts.log, "error").mockImplementation((message: string) => {
            errors.push(message);
        });
        const openCode = spyOn(openCodeSetup, "runSetup").mockResolvedValue(0);
        const pi = spyOn(piSetup, "runSetup").mockResolvedValue(0);
        try {
            expect(await runSetup(["--harness", "omp"])).toBe(1);
            expect(errors).toEqual(["Invalid --harness value: omp (expected opencode or pi)"]);
            expect(openCode).not.toHaveBeenCalled();
            expect(pi).not.toHaveBeenCalled();
        } finally {
            for (const spy of [error, openCode, pi]) spy.mockRestore();
        }
    });
});

describe("the next steps behind a setup", () => {
    it("come from the dispatcher for OpenCode, and from Pi's own setup for Pi", async () => {
        const titles: (string | undefined)[] = [];
        const spies = [
            spyOn(prompts, "note").mockImplementation((_message, title) => {
                titles.push(title);
            }),
            spyOn(openCodeSetup, "runSetup").mockResolvedValue(0),
            spyOn(piSetup, "runSetup").mockResolvedValue(0),
        ];
        try {
            expect(await runSetup(["--harness", "pi"])).toBe(0);
            expect(titles).toEqual([]);
            expect(await runSetup(["--harness", "opencode"])).toBe(0);
            expect(titles).toEqual(["Next steps"]);
        } finally {
            for (const spy of spies) spy.mockRestore();
        }
    });
});
