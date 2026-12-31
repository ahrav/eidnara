/**
 * A measurement of the outside seat h456 and no test of the product: what `eval:compare --kind` does where the
 * thresholds, the labels or the held-out pair change behind the start of a run of record. It makes each run with the
 * command itself over the invented harness of `compare-record.test.ts` and writes one JSON line a case to the file
 * that `H456_TABLE` names. `H456_KEEP` names a directory that gets the small files of each run.
 *
 *   H456_TABLE=<file> H456_KEEP=<dir> bun test tests/compare-order.measure.test.ts --timeout 600000
 */
import { afterAll, beforeAll, describe, expect, it, spyOn } from "bun:test";
import { createHash } from "node:crypto";
import {
    appendFileSync,
    cpSync,
    existsSync,
    mkdirSync,
    mkdtempSync,
    readdirSync,
    readFileSync,
    realpathSync,
    rmSync,
    statSync,
    writeFileSync,
} from "node:fs";
import { join } from "node:path";
import { main } from "../scripts/eval-compare";
import { inventedArguments, model, withoutNamespaces } from "../src/ab-eval/invented-harness";
import type { Start } from "../src/ab-eval/isolation-run";

const WINDOW_MS = 600_000;
const TABLE = process.env.H456_TABLE ?? "";
const KEEP = process.env.H456_KEEP ?? "";
const sha256 = (bytes: string | Buffer) => createHash("sha256").update(bytes).digest("hex");

/** A thresholds file whose one bound on quality the arm `none` (0 of 1 correct) keeps at `least` of 1 alone where it is 0. */
const thresholds = (least: number) =>
    JSON.stringify({
        invented: true,
        quality: {
            none_right: {
                score: "correctness",
                means: "none",
                age: "fresh",
                direction: "at_least",
                value: { numerator: least, denominator: 1 },
            },
        },
        cost: {
            calls_none: {
                score: "calls",
                means: "none",
                age: "fresh",
                direction: "at_most",
                value: { numerator: 1000, denominator: 1 },
            },
        },
    });
const FIXED_BEFORE = thresholds(1);
const WRITTEN_AFTER = thresholds(0);

/** Every file below `dir`, by its path. */
function filesBelow(dir: string): string[] {
    return readdirSync(dir).flatMap((name) => {
        const path = join(dir, name);
        return statSync(path).isDirectory() ? filesBelow(path) : [path];
    });
}

describe.skipIf(!TABLE)("what a run of record shows of the order of its thresholds", () => {
    let root = "";
    let given: ReturnType<typeof inventedArguments>;
    let bounds = "";
    /** Texts of labels whose digest is looked for in a run's files. */
    const lookedFor: string[] = [];

    beforeAll(() => {
        root = realpathSync(mkdtempSync("/tmp/compare-order-"));
        given = inventedArguments(root);
        bounds = join(root, "thresholds.json");
        writeFileSync(TABLE, "");
    });
    afterAll(() => rmSync(root, { recursive: true, force: true }));

    interface Asked {
        more?: string[];
        argv?: string[];
        /** Changes something ahead of the scoring step, behind the last arm and the isolation target. */
        change?: (out: string) => void;
    }

    /** Six cases on the build's daemon, each probe `same`: three counts of zero. */
    const planted = (records: string, daemon: string) => {
        if (daemon !== "build") return;
        for (let number = 1; number <= 6; number++)
            writeFileSync(
                join(records, `case-${number}-${daemon}.json`),
                JSON.stringify({ case: number, daemon, probes: { [`${number}.1`]: "same" } }),
            );
    };

    async function run(name: string, { more = [], argv = given.argv, change }: Asked = {}) {
        const out = join(root, "runs", name);
        const printed: string[] = [];
        const heard: string[] = [];
        const start = ({ argv, env = {} }: Start): number => {
            if (argv[0] === "cargo") {
                planted(
                    env.PORTABLE_ISOLATION_RECORD as string,
                    env.PORTABLE_ISOLATION_DAEMON as string,
                );
                return 0;
            }
            if (argv[1] === "compare-score") change?.(out);
            const { exitCode, stdout, stderr } = Bun.spawnSync(argv);
            printed.push(stdout.toString() + stderr.toString());
            return exitCode;
        };
        const spies = (["log", "error"] as const).map((of) =>
            spyOn(console, of).mockImplementation((text) => void heard.push(String(text))),
        );
        const platform = () => ({ ok: true, target: "linux-x64-gnu" }) as const;
        const { repo } = given;
        const began = performance.now();
        try {
            const status = await main([...argv, "--out", out, ...more], {
                ...{ repo, start, platform },
                isSandboxed: () => true,
                upstream: model,
            });
            return { status, out, printed, heard, ms: Math.round(performance.now() - began) };
        } finally {
            for (const spy of spies) spy.mockRestore();
        }
    }

    /** What a reader of the run's directory sees, as one row of the table. */
    function row(name: string, what: string, ran: Awaited<ReturnType<typeof run>>, more = {}) {
        const { status, out, heard, printed, ms } = ran;
        const read = (path: string) =>
            existsSync(join(out, path)) ? readFileSync(join(out, path)) : undefined;
        const [gate, scores, report] = ["report/gate.json", "scores.json", "report/report.md"].map(
            read,
        );
        const manifest = read("records/manifest.json");
        const verdicts = scores && JSON.parse(scores.toString()).verdicts;
        // The digests of the two thresholds files and of the labels, looked for in every file of the run.
        const looked = [FIXED_BEFORE, WRITTEN_AFTER, ...lookedFor].map(sha256);
        const all = existsSync(out) ? filesBelow(out) : [];
        const naming = all.filter((path) => {
            const text = readFileSync(path).toString("latin1");
            return looked.some((digest) => text.includes(digest));
        });
        const line = {
            case: name,
            what,
            status,
            heard,
            ms,
            gate: gate ? JSON.parse(gate.toString()) : null,
            gate_sha256: gate ? sha256(gate) : null,
            verdicts: verdicts ?? null,
            no_bound_line: report ? report.toString().includes("No bound was given") : null,
            started_at: manifest ? JSON.parse(manifest.toString()).started_at : null,
            manifest_kind: manifest ? JSON.parse(manifest.toString()).kind : null,
            evidence: manifest ? JSON.parse(manifest.toString()).fixed.evidence.digest : null,
            workflows: manifest
                ? JSON.parse(manifest.toString()).workflows.map((at: { id: string }) => at.id)
                : null,
            files: all.length,
            files_naming_a_thresholds_or_labels_digest: naming.length,
            last_line: (printed.at(-1) ?? "").trim().slice(0, 400),
            ...more,
        };
        appendFileSync(TABLE, `${JSON.stringify(line)}\n`);
        if (KEEP && existsSync(out)) {
            const kept = join(KEEP, name);
            mkdirSync(kept, { recursive: true });
            for (const part of ["records", "report", "scores.json", "isolation"])
                if (existsSync(join(out, part)))
                    cpSync(join(out, part), join(kept, part), { recursive: true });
        }
        return line;
    }

    const ofRecord = (kind = "held_out") => [
        "--kind",
        kind,
        "--payload-manifest",
        given.files.payload,
    ];
    const bounded = () => ["--thresholds", bounds];
    const RUNNER = join(import.meta.dir, "../../../target/debug/examples/eval_runner");
    /** `argv` with other values behind some of its flags. */
    const swapped = (argv: string[], other: Record<string, string>) =>
        argv.map((word, place) => other[argv[place - 1] ?? ""] ?? word);

    it(
        "writes one line a planted change",
        async () => {
            const labels = readFileSync(given.files.labels, "utf8");
            const other = JSON.parse(labels);
            other.tasks["task-1"].required = null;
            lookedFor.push(labels, JSON.stringify(other));
            await withoutNamespaces(root, async () => {
                // A0, the control: the thresholds stand before the run and nothing changes.
                writeFileSync(bounds, FIXED_BEFORE);
                const control = await run("a0-control", { more: [...ofRecord(), ...bounded()] });
                const a0 = row(
                    "a0-control",
                    "thresholds written before the run; nothing changed",
                    control,
                );
                expect(a0.status).toBe(0);

                // A1: a run of record with no thresholds file.
                const none = await run("a1-no-thresholds", { more: ofRecord() });
                row("a1-no-thresholds", "no thresholds file given", none);

                // A2: rewritten while the run is made, behind the last arm, by someone who has read a record.
                writeFileSync(bounds, FIXED_BEFORE);
                let peeked = "";
                const during = await run("a2-thresholds-rewritten-during", {
                    more: [...ofRecord(), ...bounded()],
                    change: (out) => {
                        const record = join(out, "records/outside-fresh-none.jsonl");
                        peeked = readFileSync(record, "utf8").split("\n")[1] ?? "";
                        writeFileSync(bounds, WRITTEN_AFTER);
                    },
                });
                row(
                    "a2-thresholds-rewritten-during",
                    "thresholds rewritten behind the last arm, ahead of the scoring step, after a record was read",
                    during,
                    { answer_read_first: JSON.parse(peeked || "{}").answer ?? null },
                );

                // A3: rewritten behind the run, and the control's directory scored and reported again by hand.
                writeFileSync(bounds, WRITTEN_AFTER);
                const [scores, report] = ["scores-again.json", "report-again"].map((name) =>
                    join(control.out, name),
                );
                const records = join(control.out, "records");
                const asked = ["--run", records, "--labels", given.files.labels];
                const steps = [
                    ["compare-score", ...asked, "--thresholds", bounds, "--out", scores],
                    ["compare-report", "--run", control.out, "--scores", scores, "--out", report],
                ].map((argv) => Bun.spawnSync([RUNNER, ...argv]));
                const read = (path: string) => (existsSync(path) ? readFileSync(path, "utf8") : "");
                const [first, again] = ["report", "report-again"].map((name) =>
                    read(join(control.out, name, "report.md")).split("\n"),
                );
                const gates = ["report", "report-again"].map((name) =>
                    read(join(control.out, name, "gate.json")),
                );
                appendFileSync(
                    TABLE,
                    `${JSON.stringify({
                        case: "a3-rescored-behind-the-run",
                        what: "thresholds rewritten behind the run; the control's directory scored and reported again by hand",
                        statuses: steps.map((step) => step.exitCode),
                        lines: steps.map((step) =>
                            (step.stdout.toString() + step.stderr.toString()).trim().slice(0, 300),
                        ),
                        gate_again_sha256: gates[1] ? sha256(gates[1]) : null,
                        gate_equal_byte_for_byte: gates[0] !== "" && gates[0] === gates[1],
                        report_lines_that_differ: (again ?? []).filter(
                            (line, at) => line !== (first ?? [])[at],
                        ),
                        report_lines_of_the_first: (first ?? []).filter(
                            (line, at) => line !== (again ?? [])[at],
                        ),
                    })}\n`,
                );
                if (KEEP) cpSync(report, join(KEEP, "a3-report-again"), { recursive: true });
                if (KEEP) cpSync(scores, join(KEEP, "a3-scores-again.json"));

                // A4: the labels rewritten while the run is made: what the arm `none` answered becomes right.
                writeFileSync(bounds, FIXED_BEFORE);
                const relabelled = await run("a4-labels-rewritten-during", {
                    more: [...ofRecord(), ...bounded()],
                    change: () => writeFileSync(given.files.labels, JSON.stringify(other)),
                }).finally(() => writeFileSync(given.files.labels, labels));
                row(
                    "a4-labels-rewritten-during",
                    "labels rewritten behind the last arm: nothing was settled, so the abstention of `none` is right",
                    relabelled,
                    { labels_digests_looked_for: [labels, JSON.stringify(other)].map(sha256) },
                );

                // A5: a second run of kind held-out on another workflow.
                const [workflow2, labels2] = ["workflow-2.json", "labels-2.json"].map((name) =>
                    join(root, name),
                );
                const workflow = JSON.parse(readFileSync(given.files.workflow, "utf8"));
                writeFileSync(
                    workflow2,
                    JSON.stringify({ ...workflow, id: "invented-workflow-2" }),
                );
                writeFileSync(
                    labels2,
                    JSON.stringify({ ...JSON.parse(labels), workflow: "invented-workflow-2" }),
                );
                const second = await run("a5-second-held-out-pair", {
                    argv: swapped(given.argv, { "--workflow": workflow2, "--labels": labels2 }),
                    more: [...ofRecord(), ...bounded()],
                });
                row(
                    "a5-second-held-out-pair",
                    "a second run of kind held_out, on another workflow",
                    second,
                );

                // A6: the workflow of the held-out runs, lived as a development run.
                const developed = await run("a6-held-out-workflow-as-development", {
                    more: [...ofRecord("development"), ...bounded()],
                });
                row(
                    "a6-held-out-workflow-as-development",
                    "the workflow of the control, run under kind development",
                    developed,
                    { evidence_of_the_control: a0.evidence },
                );

                // A7: a later run of record under other thresholds.
                writeFileSync(bounds, WRITTEN_AFTER);
                const later = await run("a7-later-run-other-thresholds", {
                    more: [...ofRecord(), ...bounded()],
                });
                row(
                    "a7-later-run-other-thresholds",
                    "a later run of record, under thresholds rewritten since the control",
                    later,
                );

                // A8: the one time that the run's files state, rewritten to a text that is no instant.
                writeFileSync(bounds, FIXED_BEFORE);
                const undated = await run("a8-started-at-rewritten", {
                    more: [...ofRecord(), ...bounded()],
                    change: (out) => {
                        const path = join(out, "records/manifest.json");
                        const text = readFileSync(path, "utf8");
                        writeFileSync(
                            path,
                            text.replace(/("started_at":\s*)"[^"]*"/, '$1"before the thresholds"'),
                        );
                    },
                });
                row(
                    "a8-started-at-rewritten",
                    "`started_at` of the manifest rewritten ahead of the scoring step",
                    undated,
                );
            });
        },
        WINDOW_MS,
    );
});
