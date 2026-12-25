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

describe("setup without a terminal", () => {
    it.each([
        "opencode",
        "pi",
    ])("says ahead of %s's setup that pasted blocks are not asked about", async (harness) => {
        const line =
            "Pasted blocks: without a terminal setup does not ask about them, and memory.pasted_text.enabled stays as it is.";
        const steps: string[] = [];
        const message = spyOn(prompts.log, "message").mockImplementation((text: string) => {
            if (text === line) steps.push("said");
        });
        const begin = async () => {
            steps.push("setup");
            return 1;
        };
        const openCode = spyOn(openCodeSetup, "runSetup").mockImplementation(begin);
        const pi = spyOn(piSetup, "runSetup").mockImplementation(begin);
        const own = Object.getOwnPropertyDescriptor(process.stdin, "isTTY");
        try {
            for (const [isTTY, expected] of [
                [undefined, ["said", "setup"]],
                [true, ["setup"]],
            ] as const) {
                Object.defineProperty(process.stdin, "isTTY", { value: isTTY, configurable: true });
                steps.length = 0;
                expect(await runSetup(["--harness", harness])).toBe(1);
                expect(steps).toEqual([...expected]);
            }
        } finally {
            if (own === undefined) Reflect.deleteProperty(process.stdin, "isTTY");
            else Object.defineProperty(process.stdin, "isTTY", own);
            for (const spy of [message, openCode, pi]) spy.mockRestore();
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
            expect(await runSetup(["--harness", "omp"])).toBe(1);
            expect(errors).toEqual(["Invalid --harness value: omp (expected opencode or pi)"]);
            expect(openCode).not.toHaveBeenCalled();
            expect(pi).not.toHaveBeenCalled();
        } finally {
            for (const spy of [error, openCode, pi]) spy.mockRestore();
        }
    });
});
