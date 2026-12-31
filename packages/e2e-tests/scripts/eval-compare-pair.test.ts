/** The command `eval:compare:pair`: the files it writes, the line it prints, and what ends it. It starts nothing. */
import { afterEach, beforeEach, describe, expect, it, spyOn } from "bun:test";
import { createHash } from "node:crypto";
import { existsSync, mkdtempSync, readdirSync, readFileSync, rmSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { checkFiles } from "../src/ab-eval/file-pair";
import { readWorkflow } from "../src/ab-eval/workflow";
import { main } from "./eval-compare-pair";

const sha256 = (value: unknown) => createHash("sha256").update(JSON.stringify(value)).digest("hex");

describe("eval:compare:pair", () => {
    let root = "";
    const heard: string[] = [];
    const spies: { mockRestore(): void }[] = [];
    const named = (out: string) => [
        "--id",
        "a-pair",
        "--commit-date",
        "2026-01-02T03:04:05Z",
        "--out",
        out,
    ];

    beforeEach(() => {
        root = mkdtempSync(join(tmpdir(), "eval-compare-pair-"));
        heard.length = 0;
        for (const name of ["log", "error"] as const)
            spies.push(
                spyOn(console, name).mockImplementation((text) => void heard.push(String(text))),
            );
    });
    afterEach(() => {
        for (const spy of spies.splice(0)) spy.mockRestore();
        rmSync(root, { recursive: true, force: true });
    });

    it("writes a pair that the plan's check accepts, prints its arguments and digests, and makes the same bytes again", () => {
        const [one, two] = [join(root, "one"), join(root, "two")];
        expect(main(named(one))).toBe(0);
        expect(heard.length).toBe(1);
        const printed = JSON.parse(heard[0] as string);
        const workflow = readWorkflow(readFileSync(join(one, "workflow.json"), "utf8"));
        const labels = JSON.parse(readFileSync(join(one, "labels.json"), "utf8"));
        expect(checkFiles(workflow, labels)).toEqual([]);
        // By hand: the tier `xs` is two sessions of work and one of tasks, and the default history puts one session
        // ahead of each. A digest is of a project as the file writes it, which is what a run's manifest states.
        expect(workflow.projects.fresh.sessions.length).toBe(3);
        expect(workflow.projects.aged.sessions.length).toBe(6);
        expect(printed).toEqual({
            workflow: join(one, "workflow.json"),
            labels: join(one, "labels.json"),
            projects: {
                fresh: sha256(workflow.projects.fresh),
                aged: sha256(workflow.projects.aged),
            },
            arguments: {
                seed: 7,
                tier: "xs",
                components: 16,
                history: { sessions: 1, turns: 6, replaced: 2, others: 1 },
                id: "a-pair",
                commit_date: "2026-01-02T03:04:05Z",
            },
        });
        expect(main(named(two))).toBe(0);
        for (const file of ["workflow.json", "labels.json"])
            expect(readFileSync(join(two, file), "utf8")).toBe(
                readFileSync(join(one, file), "utf8"),
            );
        // Another seed is another pair.
        expect(main([...named(join(root, "three")), "--seed", "8"])).toBe(0);
        expect(JSON.parse(heard[2] as string).projects.fresh).not.toBe(printed.projects.fresh);
    });

    it("ends at status 1 with one line that names the flag, and writes no file", () => {
        const out = join(root, "none");
        const refused = (words: string[], argv: string[]) => {
            heard.length = 0;
            expect(main(argv)).toBe(1);
            expect(heard.length).toBe(1);
            expect(heard[0]).toStartWith("eval:compare:pair: ");
            for (const word of words) expect(heard[0]).toContain(word);
            expect(existsSync(out)).toBe(false);
        };
        refused(["--id has to be given"], ["--commit-date", "2026-01-02T03:04:05Z", "--out", out]);
        refused(
            ["--out has to be given"],
            ["--id", "a-pair", "--commit-date", "2026-01-02T03:04:05Z"],
        );
        refused(['--tier "zz"; accepted: xs, c, s, m, l'], [...named(out), "--tier", "zz"]);
        refused(["--history takes four counts"], [...named(out), "--history", "1,6"]);
        refused(['--seed "x" is no whole number from 0 on'], [...named(out), "--seed", "x"]);
        refused(
            ["commit_date is not a date like"],
            ["--id", "a-pair", "--commit-date", "today", "--out", out],
        );
        // A history with no replaced value and no other subject leaves the aged project no more competing statements.
        refused(
            ['"aged_not_longer"', "--history one session or more"],
            [...named(out), "--history", "1,6,0,0"],
        );
        refused(
            ['"aged_not_longer"', "--history one session or more"],
            [...named(out), "--history", "0,6,2,1"],
        );
    });

    it("leaves a file that stands as it is", () => {
        const out = join(root, "kept");
        expect(main(named(out))).toBe(0);
        const before = readFileSync(join(out, "workflow.json"), "utf8");
        heard.length = 0;
        expect(main([...named(out), "--seed", "8"])).toBe(1);
        expect(heard).toEqual([`eval:compare:pair: ${join(out, "workflow.json")} stands`]);
        expect(readFileSync(join(out, "workflow.json"), "utf8")).toBe(before);
        expect(readdirSync(out).sort()).toEqual(["labels.json", "workflow.json"]);
    });
});
