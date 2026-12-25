#!/usr/bin/env bun

import { readFileSync } from "node:fs";
import { resolve } from "node:path";
import { E2E_ROOT, filesForMode, type Mode, validateModeManifest } from "./validate-mode-manifest";

/** The parts of the suite, each of which CI runs on a runner of its own. */
export const PARTS = ["payload", "fixture"] as const;
export type Part = (typeof PARTS)[number];

interface CliArgs {
    mode: Mode;
    part: Part | null;
    timeoutMs: number;
    maxConcurrency: number | null;
}

/** Exit status for a malformed command line, distinct from a failing test run's status. */
export const USAGE_EXIT_CODE = 2;

export class UsageError extends Error {}

export function parseArgs(args: string[]): CliArgs {
    let mode: Mode | null = null;
    let part: Part | null = null;
    let timeoutMs = 120_000;
    let maxConcurrency: number | null = null;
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
        } else if (arg === "--help" || arg === "-h") {
            console.log(
                `Usage: run-test-selection.ts --mode rust [--part ${PARTS.join("|")}] [--timeout <ms>] [--max-concurrency <n>]`,
            );
            process.exit(0);
        } else {
            throw new UsageError(`unknown argument: ${arg}`);
        }
    }
    if (mode === null) throw new UsageError("--mode rust is required");
    return { mode, part, timeoutMs, maxConcurrency };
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
    const files = filesForMode(validateModeManifest(), mode).filter(
        (file) => part === null || dialsPayload(file) === (part === "payload"),
    );
    if (files.length === 0) throw new Error(`${mode} ${part ?? "whole"} selection is empty`);
    return files;
}

async function main(): Promise<number> {
    const args = parseArgs(Bun.argv.slice(2));
    const files = selectedTestFiles(args.mode, args.part);
    console.log(`Running ${files.length} selected test files`);
    const command = [
        process.execPath,
        "test",
        "--timeout",
        String(args.timeoutMs),
        ...(args.maxConcurrency === null ? [] : [`--max-concurrency=${args.maxConcurrency}`]),
        ...files,
    ];
    const child = Bun.spawn(command, {
        cwd: resolve(E2E_ROOT),
        env: { ...process.env, EIDNARA_E2E_MODE: args.mode },
        stdin: "inherit",
        stdout: "inherit",
        stderr: "inherit",
    });
    return await child.exited;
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
