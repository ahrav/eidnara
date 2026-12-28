import { describe, expect, test } from "bun:test";
import { assertEidnaraMemoryWriteShape } from "./write-shape";

describe("the shape of a finding", () => {
    // A shape that took a finding as it takes any positive memory would store one that no later session can check.
    test("a finding with no evidence is refused, and the refusal names what is missing", () => {
        expect(() =>
            assertEidnaraMemoryWriteShape({ action: "create", category: "FINDING", content: "x" }),
        ).toThrow(
            "create under FINDING requires evidence: the command or the file, and the line of its output, that showed it",
        );
        expect(() =>
            assertEidnaraMemoryWriteShape({
                action: "create",
                category: "FINDING",
                content: "x",
                evidence: "   ",
            }),
        ).toThrow("create under FINDING requires evidence");
    });

    test("a finding with evidence is taken, and another category asks for none", () => {
        expect(() =>
            assertEidnaraMemoryWriteShape({
                action: "create",
                category: "FINDING",
                content: "x",
                evidence: "sh run-report.sh: total north: 0.00",
            }),
        ).not.toThrow();
        expect(() =>
            assertEidnaraMemoryWriteShape({
                action: "create",
                category: "ARCHITECTURE",
                content: "x",
            }),
        ).not.toThrow();
    });
});
