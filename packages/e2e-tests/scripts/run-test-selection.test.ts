import { afterEach, beforeEach, describe, expect, it } from "bun:test";
import { closeSync, existsSync, mkdtempSync, openSync, rmSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { claimPort } from "../src/opencode-runner/port-claims";
import {
    parseArgs,
    runEach,
    selectedTestFiles,
    startOrder,
    UsageError,
} from "./run-test-selection";
import { validateModeManifest } from "./validate-mode-manifest";

describe("test selection arguments", () => {
    it("accepts --mode rust with timeout and concurrency", () => {
        expect(
            parseArgs(["--mode", "rust", "--timeout", "600000", "--max-concurrency", "1"]),
        ).toEqual({
            mode: "rust",
            part: null,
            timeoutMs: 600_000,
            maxConcurrency: 1,
            jobs: 1,
        });
        expect(parseArgs(["--mode", "rust"])).toEqual({
            mode: "rust",
            part: null,
            timeoutMs: 120_000,
            maxConcurrency: null,
            jobs: 1,
        });
        expect(parseArgs(["--mode", "rust", "--jobs", "3"]).jobs).toBe(3);
    });

    it("accepts the whole parts and both fixture shards", () => {
        expect(parseArgs(["--mode", "rust", "--part", "payload"]).part).toBe("payload");
        expect(parseArgs(["--mode", "rust", "--part", "fixture"]).part).toBe("fixture");
        for (const shard of ["fixture-1", "fixture-2"] as const) {
            expect(parseArgs(["--mode", "rust", "--part", shard]).part).toBe(shard);
        }
        for (const part of [["Payload"], ["fixture-3"], [""], []]) {
            expect(() => parseArgs(["--mode", "rust", "--part", ...part])).toThrow(UsageError);
        }
    });

    it("gives each file to exactly one part", () => {
        const payload = selectedTestFiles("rust", "payload");
        const fixture = selectedTestFiles("rust", "fixture");
        expect([...payload, ...fixture].sort()).toEqual(selectedTestFiles("rust"));
        expect(payload).toEqual([
            "tests/fixture-production-search.test.ts",
            "tests/installed-start.test.ts",
            "tests/payload-fused-search.test.ts",
            "tests/payload-gateway-memory.test.ts",
            "tests/retention-scan-admission.test.ts",
        ]);
    });

    it("runs each fixture file once across the two CI shards and no payload files", () => {
        const fixture = selectedTestFiles("rust", "fixture");
        const first = selectedTestFiles("rust", "fixture-1");
        const second = selectedTestFiles("rust", "fixture-2");
        expect([...first, ...second].sort()).toEqual(fixture);
        const order = startOrder(fixture);
        for (const [index, file] of order.entries()) {
            const shard = index % 2 === 0 ? first : second;
            expect(shard[Math.floor(index / 2)]).toBe(file);
        }
        expect(first.length).toBe(Math.ceil(fixture.length / 2));
        expect(second.length).toBe(Math.floor(fixture.length / 2));
    });

    it("rejects every mode other than rust as a usage error", () => {
        for (const value of ["ts", "pi", "", "RUST"]) {
            expect(() => parseArgs(["--mode", value])).toThrow(UsageError);
            expect(() => parseArgs(["--mode", value])).toThrow(/--mode accepts only rust/);
        }
        expect(() => parseArgs([])).toThrow(/--mode rust is required/);
        expect(() => parseArgs(["--harness", "all", "--mode", "rust"])).toThrow(/unknown argument/);
    });

    it("rejects non-positive timeout and concurrency", () => {
        expect(() => parseArgs(["--mode", "rust", "--jobs", "0"])).toThrow(UsageError);
        expect(() => parseArgs(["--mode", "rust", "--timeout", "0"])).toThrow(UsageError);
        expect(() => parseArgs(["--mode", "rust", "--max-concurrency", "x"])).toThrow(UsageError);
    });

    it("selects exactly the manifest's files", () => {
        const files = selectedTestFiles("rust");
        // The validator lists the test files that stand on disk.
        expect(files).toEqual(validateModeManifest().files);
        expect(files).toContain("tests/pi-smoke.test.ts");
        expect(files).toContain("tests/pi-rust-delivery.test.ts");
        expect(files).toContain("tests/rust-native-delivery.test.ts");
        expect(files).toContain("tests/pi-rust-folding.test.ts");
        expect(files).toContain("tests/compression-fidelity-qualification.test.ts");
        expect(files).toEqual([...files].sort());
        expect(files.every((file) => file.startsWith("tests/") && file.endsWith(".test.ts"))).toBe(
            true,
        );
    });

    it("starts whole-history first, and every other file once in its order", () => {
        const fixture = selectedTestFiles("rust", "fixture");
        const [first, ...others] = startOrder(fixture);
        expect(first).toBe("tests/whole-history.test.ts");
        expect(others).toEqual(fixture.filter((file) => file !== first));
        const payload = selectedTestFiles("rust", "payload");
        expect(startOrder(payload)).toEqual(payload);
    });
});

describe("the runs of the selected files", () => {
    let dir = "";
    beforeEach(() => {
        dir = mkdtempSync(join(tmpdir(), "eidnara-run-each-"));
    });
    afterEach(() => rmSync(dir, { recursive: true, force: true }));
    const mark = (name: string) => join(dir, name);

    /** A run that writes the mark `own`, waits ten seconds at most for the mark `awaited`, and ends with `status`. */
    const run = (own: string, awaited: string, status = 0) => [
        process.execPath,
        "-e",
        `const [own, awaited, status] = process.argv.slice(1);
         await Bun.write(own, "");
         for (const end = Date.now() + 10_000; !(await Bun.file(awaited).exists()); await Bun.sleep(5))
             if (Date.now() > end) process.exit(9);
         process.exit(Number(status));`,
        mark(own),
        mark(awaited),
        String(status),
    ];

    it("are as many at once as the jobs, and each file that failed is named", async () => {
        const runs: Record<string, string[]> = {
            a: run("a", "go", 0),
            b: run("b", "go", 3),
            c: run("c", "c"),
            // No such program: the run does not start, and those beside it and behind it go on.
            d: [mark("none")],
            e: run("e", "e"),
        };
        const files = Object.keys(runs);
        const ended = runEach(files, 2, (file) => runs[file] ?? []);
        // `a` and `b` stand at once and hold both places, so `c` waits.
        while (!existsSync(mark("a")) || !existsSync(mark("b"))) await Bun.sleep(5);
        await Bun.sleep(100);
        expect(existsSync(mark("c"))).toBe(false);
        await Bun.write(mark("go"), "");
        expect(await ended).toEqual(["b", "d"]);
        expect(files.filter((file) => existsSync(mark(file)))).toEqual(["a", "b", "c", "e"]);
    });

    it("share one place in which a port is claimed once", () => {
        expect(claimPort(1, dir)).toBe(true);
        expect(claimPort(1, dir)).toBe(false);
        // Another process of the run has claimed it.
        closeSync(openSync(mark("port-2"), "wx"));
        expect(claimPort(2, dir)).toBe(false);
        expect(claimPort(3, dir)).toBe(true);
    });
});
