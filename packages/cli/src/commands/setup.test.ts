import { afterEach, beforeEach, describe, expect, it, spyOn } from "bun:test";
import { mkdtempSync, readdirSync, rmSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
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

describe("setup without a terminal", () => {
    const spies: { mockRestore(): void }[] = [];
    const ownHome = process.env.HOME;
    const ownConfigHome = process.env.XDG_CONFIG_HOME;
    let home = "";

    beforeEach(() => {
        // The message shows a line feed in the path by its escape.
        home = mkdtempSync(join(tmpdir(), "eidnara-\n-setup-"));
        process.env.HOME = home;
        delete process.env.XDG_CONFIG_HOME;
    });

    afterEach(() => {
        for (const spy of spies.splice(0)) spy.mockRestore();
        if (ownHome === undefined) delete process.env.HOME;
        else process.env.HOME = ownHome;
        if (ownConfigHome !== undefined) process.env.XDG_CONFIG_HOME = ownConfigHome;
        rmSync(home, { recursive: true, force: true });
    });

    it.each([
        "--harness opencode",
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
        const installed = spyOn(adapters, "getInstalledAdapters").mockReturnValue([
            adapters.getAdapter("opencode"),
            adapters.getAdapter("pi"),
        ]);
        const choice = spyOn(prompts, "selectOne").mockResolvedValue("pi");
        const message = spyOn(prompts.log, "message").mockImplementation(() => {});
        const closing = spyOn(prompts, "outro").mockImplementation(() => {});
        const info = spyOn(prompts.log, "info").mockImplementation(() => {});
        spies.push(openCode, pi, installed, choice, message, closing, info);

        const said =
            "Setup did not run: it asks its questions in a terminal, and standard input is none. " +
            "Nothing was asked, written or registered. Run it in a terminal. " +
            "To set the summarizer model without one, write history_summarizer.model into ";
        const shownHome = home.replace("\n", "\\n");
        for (const file of [
            `${shownHome}/.config/eidnara/eidnara.jsonc`,
            "your Eidnara user file",
        ]) {
            if (file.startsWith("your")) delete process.env.HOME;
            message.mockClear();
            closing.mockClear();
            expect(await withStdinTTY(undefined, () => runSetup(argv))).toBe(1);
            expect(message.mock.calls).toEqual([[`${said}${file}.`]]);
            expect(closing.mock.calls).toEqual([["Setup stopped."]]);
        }
        for (const spy of [openCode, pi, choice]) expect(spy).not.toHaveBeenCalled();
        expect(readdirSync(home)).toEqual([]);

        // The control: in a terminal the same command line asks for the harness where none is named, and runs its part.
        const [called, other] = argv.includes("opencode") ? [openCode, pi] : [pi, openCode];
        const dryRun = argv.includes("--dry-run");
        const given: unknown[] = called === pi ? [{ dryRun }] : [dryRun];
        message.mockClear();
        for (status of [0, 1]) {
            expect(await withStdinTTY(true, () => runSetup(argv))).toBe(status);
        }
        expect(called.mock.calls as unknown[][]).toEqual([given, given]);
        expect(other).not.toHaveBeenCalled();
        expect(choice).toHaveBeenCalledTimes(argv.includes("--harness") ? 0 : 2);
        expect(message).not.toHaveBeenCalled();
        expect(info).not.toHaveBeenCalled();
    });

    it("refuses an unknown option in its own words", async () => {
        const error = spyOn(prompts.log, "error").mockImplementation(() => {});
        spies.push(error);
        expect(await withStdinTTY(undefined, () => runSetup(["--dryrun"]))).toBe(1);
        expect(error.mock.calls).toEqual([["Unknown option: --dryrun"]]);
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
