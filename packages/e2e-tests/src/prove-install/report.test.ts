import { afterEach, beforeEach, expect, it, spyOn } from "bun:test";
import { mkdtempSync, readFileSync, rmSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { Red, Report } from "./report";

let dir = "";
beforeEach(() => {
    dir = mkdtempSync(join(tmpdir(), "prove-install-report-"));
    spyOn(console, "log").mockImplementation(() => undefined);
});
afterEach(() => rmSync(dir, { recursive: true, force: true }));

/** The status of a run with a good step, a red one and one that needs the red one, and the last lines that it prints. */
async function ran(
    until?: string,
    leftOut?: string[],
): Promise<{ status: number; last: string[] }> {
    const file = join(dir, "report.txt");
    const report = new Report(file, [], until);
    await report.step("good", "A good one", [], async () => undefined);
    await report.step("bad", "A bad one", ["good"], async () => {
        throw new Red("it broke");
    });
    await report.step("behind", "One behind it", ["bad"], async () => undefined);
    const status = report.end(leftOut);
    return { status, last: readFileSync(file, "utf8").trimEnd().split("\n").slice(-5) };
}

it("names the red step, and each that did not run for it", async () => {
    expect(await ran()).toEqual({
        status: 1,
        last: [
            "  ok       good",
            "  red      bad: it broke",
            "  not run  behind: it needs the step bad",
            "",
            "RED at bad.",
        ],
    });
});

it("says behind a green run what it was told to leave out", async () => {
    const { status, last } = await ran("good", ["OpenCode"]);
    expect(status).toBe(0);
    expect(last.slice(-2)).toEqual([
        "GREEN: each step came out as it should.",
        "NOT LOOKED AT, as this run was told: all behind good, and OpenCode.",
    ]);
});
