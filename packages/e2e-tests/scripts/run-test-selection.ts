#!/usr/bin/env bun

import { closeSync, mkdtempSync, openSync, readFileSync, rmSync } from "node:fs";
import { tmpdir } from "node:os";
import { join, resolve } from "node:path";
import { PORT_CLAIMS_ENV } from "../src/opencode-runner/port-claims";
import { E2E_ROOT, filesForMode, type Mode, validateModeManifest } from "./validate-mode-manifest";

/** The two parts of the suite and the two shards of the fixture part. */
export const PARTS = ["payload", "fixture", "fixture-1", "fixture-2"] as const;
export type Part = (typeof PARTS)[number];

interface CliArgs {
    mode: Mode;
    part: Part | null;
    timeoutMs: number;
    maxConcurrency: number | null;
    /** How many test files run at once, each in a process of its own. */
    jobs: number;
}

/** Exit status for a malformed command line, distinct from a failing test run's status. */
export const USAGE_EXIT_CODE = 2;

export class UsageError extends Error {}

export function parseArgs(args: string[]): CliArgs {
    let mode: Mode | null = null;
    let part: Part | null = null;
    let timeoutMs = 120_000;
    let maxConcurrency: number | null = null;
    let jobs = 1;
    for (let index = 0; index < args.length; index += 1) {
        const arg = args[index];
        if (arg === "--mode") {
            const value = args[++index];
            if (value !== "rust") {
                throw new UsageError(`--mode accepts only rust; got ${JSON.stringify(value)}`);
            }
            mode = value;
        } else if (arg === "--part") {
            const value = args[++index];
            part = PARTS.find((known) => known === value) ?? null;
            if (part === null) {
                throw new UsageError(
                    `--part accepts ${PARTS.join(" or ")}; got ${JSON.stringify(value)}`,
                );
            }
        } else if (arg === "--timeout") {
            const value = Number(args[++index]);
            if (!Number.isInteger(value) || value <= 0) {
                throw new UsageError("--timeout requires positive milliseconds");
            }
            timeoutMs = value;
        } else if (arg === "--max-concurrency") {
            const value = Number(args[++index]);
            if (!Number.isInteger(value) || value <= 0) {
                throw new UsageError("--max-concurrency requires a positive integer");
            }
            maxConcurrency = value;
        } else if (arg === "--jobs") {
            const value = Number(args[++index]);
            if (!Number.isInteger(value) || value <= 0) {
                throw new UsageError("--jobs requires a positive integer");
            }
            jobs = value;
        } else if (arg === "--help" || arg === "-h") {
            console.log(
                `Usage: run-test-selection.ts --mode rust [--part ${PARTS.join("|")}] [--timeout <ms>] [--max-concurrency <n>] [--jobs <n>]`,
            );
            process.exit(0);
        } else {
            throw new UsageError(`unknown argument: ${arg}`);
        }
    }
    if (mode === null) throw new UsageError("--mode rust is required");
    return { mode, part, timeoutMs, maxConcurrency, jobs };
}

/** Whether a file dials the built payload package, which it finds through `PAYLOAD_DIR_ENV`. */
function dialsPayload(file: string): boolean {
    return readFileSync(resolve(E2E_ROOT, file), "utf8").includes("PAYLOAD_DIR_ENV");
}

/**
 * The files of the suite, or of one part: `payload` holds those that dial the built payload and
 * `fixture` every other one. The manifest is the only source of the file list, so a test file
 * cannot run unclassified.
 */
export function selectedTestFiles(mode: Mode, part: Part | null = null): string[] {
    let files = filesForMode(validateModeManifest(), mode).filter(
        (file) => part === null || dialsPayload(file) === (part === "payload"),
    );
    if (part === "fixture-1" || part === "fixture-2") {
        // Alternate in start order so the long history walk starts first on its runner.
        const parity = part === "fixture-1" ? 0 : 1;
        files = startOrder(files).filter((_, index) => index % 2 === parity);
    }
    if (files.length === 0) throw new Error(`${mode} ${part ?? "whole"} selection is empty`);
    return files;
}

const STARTS_FIRST = "tests/whole-history.test.ts";

export function startOrder(files: readonly string[]): string[] {
    return [
        ...files.filter((file) => file === STARTS_FIRST),
        ...files.filter((file) => file !== STARTS_FIRST),
    ];
}

/**
 * Runs `command` once for each file, `jobs` of them at once, and returns the files whose run failed or did not start, in
 * the order of `files`. A run's output is printed whole behind its end, so the lines of two files never mix. The start of
 * each is printed at once: a run that never ends is the one with a start and no output.
 */
export async function runEach(
    files: readonly string[],
    jobs: number,
    command: (file: string) => string[],
    env: Record<string, string | undefined> = process.env,
): Promise<string[]> {
    const shared = mkdtempSync(join(tmpdir(), "eidnara-test-selection-"));
    const failed = new Set<string>();
    const waiting = files.entries();
    const work = async () => {
        for (const [index, file] of waiting) {
            console.log(`start ${file}`);
            const path = join(shared, `${index}.log`);
            // One descriptor for both streams keeps their order.
            const output = openSync(path, "a");
            let end: string;
            try {
                const child = Bun.spawn(command(file), {
                    cwd: E2E_ROOT,
                    env: { ...env, [PORT_CLAIMS_ENV]: shared },
                    stdin: "ignore",
                    stdout: output,
                    stderr: output,
                });
                const status = await child.exited;
                end = `status ${status}`;
                if (status !== 0) failed.add(file);
            } catch (error) {
                failed.add(file);
                end = `not started: ${error instanceof Error ? error.message : String(error)}`;
            } finally {
                closeSync(output);
            }
            console.log(`${readFileSync(path, "utf8")}end ${file}, ${end}`);
        }
    };
    try {
        await Promise.all(Array.from({ length: jobs }, work));
    } finally {
        rmSync(shared, { recursive: true, force: true });
    }
    return files.filter((file) => failed.has(file));
}

async function main(): Promise<number> {
    const args = parseArgs(Bun.argv.slice(2));
    const files = startOrder(selectedTestFiles(args.mode, args.part));
    console.log(`Running ${files.length} selected test files, ${args.jobs} at once`);
    const failed = await runEach(
        files,
        args.jobs,
        (file) => [
            process.execPath,
            "test",
            "--timeout",
            String(args.timeoutMs),
            ...(args.maxConcurrency === null ? [] : [`--max-concurrency=${args.maxConcurrency}`]),
            file,
        ],
        { ...process.env, EIDNARA_E2E_MODE: args.mode },
    );
    if (failed.length > 0) console.error(`failed test files: ${failed.join(", ")}`);
    return failed.length > 0 ? 1 : 0;
}

if (import.meta.main) {
    main()
        .then((code) => process.exit(code))
        .catch((error: unknown) => {
            console.error(
                `test selection failed: ${error instanceof Error ? error.message : String(error)}`,
            );
            process.exit(error instanceof UsageError ? USAGE_EXIT_CODE : 1);
        });
}
