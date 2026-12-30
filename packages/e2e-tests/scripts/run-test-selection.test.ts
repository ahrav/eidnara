import { describe, expect, it } from "bun:test";
import { parseArgs, selectedTestFiles, UsageError } from "./run-test-selection";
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
        });
        expect(parseArgs(["--mode", "rust"])).toEqual({
            mode: "rust",
            part: null,
            timeoutMs: 120_000,
            maxConcurrency: null,
        });
    });

    it("accepts the two parts and no other name", () => {
        expect(parseArgs(["--mode", "rust", "--part", "payload"]).part).toBe("payload");
        expect(parseArgs(["--mode", "rust", "--part", "fixture"]).part).toBe("fixture");
        for (const part of [["Payload"], [""], []]) {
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
            "tests/payload-transient-retention.test.ts",
        ]);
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
});
