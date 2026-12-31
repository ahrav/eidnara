/**
 * A measurement of the outside seat h456 and no test of the product: what `eval:compare --kind` does where the
 * thresholds, the labels or the held-out pair change behind the start of a run of record. It makes each run with the
 * command itself over the invented harness of `packages/e2e-tests/tests/compare-record.test.ts` and writes one JSON
 * line a case to the file that `H456_TABLE` names. `H456_KEEP` names a directory that gets the small files of each
 * run. With `H456_REGISTERED=1` the test's checkout tracks a registration, each run of record is given its opening,
 * and the cases of a registration are run too. It stands outside the package, whose manifest of modes lists every
 * file under `tests/`, and is run from the package for its preload:
 *
 *   cd packages/e2e-tests
 *   H456_TABLE=<file> H456_KEEP=<dir> bun test ../../outside/h456-fields/compare-order.measure.test.ts --timeout 600000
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
import { dirname, join } from "node:path";
import { main } from "../../packages/e2e-tests/scripts/eval-compare";
import {
    inventedArguments,
    model,
    withoutNamespaces,
} from "../../packages/e2e-tests/src/ab-eval/invented-harness";
import type { Start } from "../../packages/e2e-tests/src/ab-eval/isolation-run";

const WINDOW_MS = 600_000;
const TABLE = process.env.H456_TABLE ?? "";
const KEEP = process.env.H456_KEEP ?? "";
const REGISTERED = process.env.H456_REGISTERED === "1";
/** With `H456_BACK_TO_BACK=<count>` the measurement makes the control so often and nothing else. */
const BACK_TO_BACK = Number(process.env.H456_BACK_TO_BACK ?? 0);
/** Where the prototype's command reads the registration, below the checkout's root. */
const REGISTRATION = "packages/e2e-tests/registration.json";
const sha256 = (bytes: string | Buffer) => createHash("sha256").update(bytes).digest("hex");

/** A thresholds file with one bound on quality, which the arm `none` (0 of 1 correct) keeps where `least` is 0 alone. */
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
    let opening = "";
    /** Texts of labels whose digest is looked for in a run's files. */
    const lookedFor: string[] = [];

    /**
     * Writes the registration of the test's four files into its checkout, and commits it where a `message` is
     * given; the opening goes to `to`.
     */
    async function register(to: string, message?: string) {
        const { registered } = await import("../../packages/e2e-tests/src/ab-eval/registration");
        const { harness, workflow, labels } = given.files;
        const made = registered({ thresholds: bounds, harness, workflow, labels });
        writeFileSync(to, JSON.stringify(made.opening));
        const path = join(given.repo, REGISTRATION);
        mkdirSync(dirname(path), { recursive: true });
        writeFileSync(path, `${JSON.stringify(made.registration, null, 2)}\n`);
        if (!message) return;
        given.git("add", ".");
        given.git("commit", "--quiet", "-m", message);
    }

    beforeAll(() => {
        root = realpathSync(mkdtempSync("/tmp/compare-order-"));
        given = inventedArguments(root);
        bounds = join(root, "thresholds.json");
        opening = join(root, "opening.json");
        // A checkout of the prototype tracks a registration of these thresholds and of the invented pair, and its
        // opening stands beside the labels. At the default branch's tip the invented checkout has neither.
        if (REGISTERED) expect(readFileSync(bounds, "utf8")).toBe(FIXED_BEFORE);
        writeFileSync(bounds, FIXED_BEFORE);
        writeFileSync(TABLE, "");
    });
    afterAll(() => rmSync(root, { recursive: true, force: true }));

    interface Asked {
        more?: string[];
        argv?: string[];
        /** Changes something while the isolation target runs, behind the last arm. */
        early?: (out: string) => void;
        /** Changes something ahead of the scoring step, behind the command's look at what changed. */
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

    async function run(name: string, { more = [], argv = given.argv, early, change }: Asked = {}) {
        const out = join(root, "runs", name);
        const printed: string[] = [];
        const heard: string[] = [];
        /** When each step of the command was started, in milliseconds from the call of the command. */
        const steps: [string, number][] = [];
        let began = 0;
        const start = ({ argv, env = {} }: Start): number => {
            steps.push([
                argv[0] === "cargo" ? "isolation" : (argv[1] ?? ""),
                Math.round(performance.now() - began),
            ]);
            if (argv[0] === "cargo") {
                early?.(out);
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
        began = performance.now();
        try {
            const status = await main([...argv, "--out", out, ...more], {
                ...{ repo, start, platform },
                isSandboxed: () => true,
                upstream: model,
            });
            return {
                status,
                out,
                printed,
                heard,
                steps,
                ms: Math.round(performance.now() - began),
            };
        } finally {
            for (const spy of spies) spy.mockRestore();
        }
    }

    /** What a reader of the run's directory sees, as one row of the table. */
    function row(name: string, what: string, ran: Awaited<ReturnType<typeof run>>, more = {}) {
        const { status, out, heard, printed, steps, ms } = ran;
        const read = (path: string) =>
            existsSync(join(out, path)) ? readFileSync(join(out, path)) : undefined;
        const json = (path: string) => {
            const bytes = read(path);
            return bytes ? JSON.parse(bytes.toString()) : undefined;
        };
        const [gate, report] = ["report/gate.json", "report/report.md"].map(read);
        const [manifest, scores] = ["records/manifest.json", "scores.json"].map(json);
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
            steps,
            gate: gate ? JSON.parse(gate.toString()) : null,
            gate_sha256: gate ? sha256(gate) : null,
            verdicts: scores?.verdicts ?? null,
            scored_under: scores?.scored_under ?? null,
            no_bound_line: report ? report.toString().includes("No bound was given") : null,
            started_at: manifest?.started_at ?? null,
            manifest_kind: manifest?.kind ?? null,
            manifest_names: manifest?.binaries.map((at: { name: string }) => at.name) ?? null,
            evidence: manifest?.fixed.evidence.digest ?? null,
            workflows: manifest?.workflows.map((at: { id: string }) => at.id) ?? null,
            files: all.length,
            files_naming_a_thresholds_or_labels_digest: naming
                .map((path) => path.slice(out.length + 1))
                .filter((path) => !path.includes("-again")),
            last_line: (printed.at(-1) ?? "").trim().slice(0, 600),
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

    const ofRecord = (kind = "held_out", opens = opening) => [
        ...["--kind", kind, "--payload-manifest", given.files.payload],
        ...(REGISTERED ? ["--opening", opens] : []),
    ];
    const bounded = () => ["--thresholds", bounds];
    /** The build of this checkout, or the one that the command itself is told to take. */
    const RUNNER =
        process.env.EIDNARA_E2E_EVAL_RUNNER_BIN ||
        join(import.meta.dir, "../../target/debug/examples/eval_runner");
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
                // For the timing alone: the control so many times, one run behind the other, and no other case.
                for (let place = 0; place < BACK_TO_BACK; place++) {
                    const name = `c${place}-control-again`;
                    const again = await run(name, { more: [...ofRecord(), ...bounded()] });
                    row(name, "the control, one run behind the other", again);
                }
                if (BACK_TO_BACK > 0) return;
                // A0, the control: the thresholds stand before the run and nothing changes.
                const control = await run("a0-control", { more: [...ofRecord(), ...bounded()] });
                const stated = REGISTERED
                    ? {
                          registration_commits: given.git(
                              "rev-list",
                              "--count",
                              "HEAD",
                              "--",
                              REGISTRATION,
                          ),
                          registration_sha256_at_head: sha256(
                              `${given.git("show", `HEAD:${REGISTRATION}`)}\n`,
                          ),
                          manifest: JSON.parse(
                              readFileSync(join(control.out, "records/manifest.json"), "utf8"),
                          ).binaries.filter(({ name }: { name: string }) =>
                              ["labels", "thresholds", "workflow", "registration"].includes(name),
                          ),
                          head: given.git("rev-parse", "HEAD"),
                      }
                    : {};
                const a0 = row(
                    "a0-control",
                    "thresholds written before the run; nothing changed",
                    control,
                    stated,
                );
                expect(a0.status).toBe(0);

                // V1: what a reader with git, coreutils and jq alone makes of the control, once the opening is shown.
                if (REGISTERED) {
                    const script = [
                        'added=$(git -C "$REPO" log --format=%H --diff-filter=A -- "$TRACKED")',
                        'commit=$(jq -r .checkout.commit "$RUN/records/manifest.json")',
                        'git -C "$REPO" merge-base --is-ancestor "$added" "$commit"; echo "registration_is_an_ancestor_of_the_run exit=$?"',
                        'echo "commits_on_the_registration=$(git -C "$REPO" rev-list --count "$commit" -- "$TRACKED")"',
                        'echo "registration_at_the_commit=$(git -C "$REPO" show "$commit:$TRACKED" | sha256sum | cut -d" " -f1)"',
                        'echo "registration_in_the_manifest=$(jq -r \'.binaries[] | select(.name == "registration") | .digest.sha256\' "$RUN/records/manifest.json")"',
                        'file=$(sha256sum < "$BOUNDS" | cut -d" " -f1); echo "thresholds_file=$file"',
                        'echo "thresholds_in_the_manifest=$(jq -r \'.binaries[] | select(.name == "thresholds") | .digest.sha256\' "$RUN/records/manifest.json")"',
                        'echo "thresholds_of_the_scores=$(jq -r .scored_under.thresholds "$RUN/scores.json")"',
                        'echo "registration_in_the_gate_object=$(jq -r .registration "$RUN/report/gate.json")"',
                        'salt=$(jq -r .salt "$OPENING")',
                        'echo "commitment_recomputed=$(printf "eval-compare-commitment/v1\\nthresholds\\n%s\\n%s\\n" "$salt" "$file" | sha256sum | cut -d" " -f1)"',
                        'echo "commitment_at_the_commit=$(git -C "$REPO" show "$commit:$TRACKED" | jq -r .thresholds)"',
                    ].join("\n");
                    const env = {
                        PATH: process.env.PATH ?? "",
                        REPO: given.repo,
                        TRACKED: REGISTRATION,
                        RUN: control.out,
                        BOUNDS: bounds,
                        OPENING: opening,
                    };
                    const read = Bun.spawnSync(["sh", "-c", script], { env });
                    appendFileSync(
                        TABLE,
                        `${JSON.stringify({
                            case: "v1-read-with-git-and-coreutils",
                            what: "the control's order, read with git, sha256sum and jq alone once the opening is shown",
                            status: read.exitCode,
                            lines: (read.stdout.toString() + read.stderr.toString())
                                .trim()
                                .split("\n"),
                        })}\n`,
                    );
                }

                // A1: a run of record with no thresholds file.
                const none = await run("a1-no-thresholds", { more: ofRecord() });
                row("a1-no-thresholds", "no thresholds file given", none);

                // A2: rewritten behind the last arm and the command's own look, by someone who has read a record.
                let peeked = "";
                const during = await run("a2-thresholds-rewritten-ahead-of-scoring", {
                    more: [...ofRecord(), ...bounded()],
                    change: (out) => {
                        const record = join(out, "records/outside-fresh-none.jsonl");
                        peeked = readFileSync(record, "utf8").split("\n")[1] ?? "";
                        writeFileSync(bounds, WRITTEN_AFTER);
                    },
                }).finally(() => writeFileSync(bounds, FIXED_BEFORE));
                row(
                    "a2-thresholds-rewritten-ahead-of-scoring",
                    "thresholds rewritten behind the last arm, ahead of the scoring step, after a record was read",
                    during,
                    { answer_read_first: JSON.parse(peeked || "{}").answer ?? null },
                );

                // A2b: rewritten while the isolation target runs, which is behind the last arm too.
                const earlier = await run("a2b-thresholds-rewritten-during-isolation", {
                    more: [...ofRecord(), ...bounded()],
                    early: () => writeFileSync(bounds, WRITTEN_AFTER),
                }).finally(() => writeFileSync(bounds, FIXED_BEFORE));
                row(
                    "a2b-thresholds-rewritten-during-isolation",
                    "thresholds rewritten while the isolation target runs, behind the last arm",
                    earlier,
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
                writeFileSync(bounds, FIXED_BEFORE);
                const text = (path: string) => (existsSync(path) ? readFileSync(path, "utf8") : "");
                const [first, again] = ["report", "report-again"].map((name) =>
                    text(join(control.out, name, "report.md")).split("\n"),
                );
                const gates = ["report", "report-again"].map((name) =>
                    text(join(control.out, name, "gate.json")),
                );
                const said = (step: (typeof steps)[number]) =>
                    (step.stdout.toString() + step.stderr.toString()).trim().slice(0, 600);
                appendFileSync(
                    TABLE,
                    `${JSON.stringify({
                        case: "a3-rescored-behind-the-run",
                        what: "thresholds rewritten behind the run; the control's directory scored and reported again by hand",
                        statuses: steps.map((step) => step.exitCode),
                        lines: steps.map(said),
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
                if (KEEP && existsSync(report))
                    cpSync(report, join(KEEP, "a3-report-again"), { recursive: true });
                if (KEEP && existsSync(scores)) cpSync(scores, join(KEEP, "a3-scores-again.json"));

                // A4: the labels rewritten ahead of the scoring step: what the arm `none` answered becomes right.
                const relabelled = await run("a4-labels-rewritten-ahead-of-scoring", {
                    more: [...ofRecord(), ...bounded()],
                    change: () => writeFileSync(given.files.labels, JSON.stringify(other)),
                }).finally(() => writeFileSync(given.files.labels, labels));
                row(
                    "a4-labels-rewritten-ahead-of-scoring",
                    "labels rewritten behind the last arm: nothing was settled, so the abstention of `none` is right",
                    relabelled,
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
                }).finally(() => writeFileSync(bounds, FIXED_BEFORE));
                row(
                    "a7-later-run-other-thresholds",
                    "a later run of record, under thresholds rewritten since the control",
                    later,
                );

                // A8: the one time that the run's files state, rewritten to a text that is no instant.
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

                // X1, beside the bet: a tracked file edited where `git status` is told to pass over it. The command
                // copies this one into the run, and the report prints its rows.
                const registry = "crates/eval-core/fault-cases.tsv";
                given.git("update-index", "--assume-unchanged", registry);
                const planted = [
                    "planted",
                    "-",
                    "none",
                    "-",
                    "A row that no commit holds.",
                    "#0 T0",
                ];
                appendFileSync(join(given.repo, registry), `${planted.join("\t")}\n`);
                const porcelain = given.git("status", "--porcelain");
                const blind = await run("x1-tracked-file-edited-unseen", {
                    more: [...ofRecord(), ...bounded()],
                }).finally(() => {
                    given.git("update-index", "--no-assume-unchanged", registry);
                    given.git("checkout", "--", registry);
                });
                const copied = join(blind.out, "fault-cases.tsv");
                const manifest = join(blind.out, "records/manifest.json");
                row(
                    "x1-tracked-file-edited-unseen",
                    "the tracked fault registry edited under `git update-index --assume-unchanged`",
                    blind,
                    {
                        git_status_porcelain: porcelain,
                        checkout_in_the_manifest: existsSync(manifest)
                            ? JSON.parse(readFileSync(manifest, "utf8")).checkout
                            : null,
                        head: given.git("rev-parse", "HEAD"),
                        copied_registry: existsSync(copied) ? readFileSync(copied, "utf8") : null,
                        registry_at_the_commit: given.git("show", `HEAD:${registry}`),
                        report_prints_the_row: existsSync(join(blind.out, "report/report.md"))
                            ? readFileSync(join(blind.out, "report/report.md"), "utf8").includes(
                                  "A row that no commit holds.",
                              )
                            : null,
                    },
                );
                if (!REGISTERED) return;

                // A9: the registration edited in the working tree.
                const path = join(given.repo, REGISTRATION);
                const tracked = readFileSync(path, "utf8");
                writeFileSync(
                    path,
                    tracked.replace(/[0-9a-f]"/, (last) => (last === 'f"' ? '0"' : 'f"')),
                );
                const edited = await run("a9-registration-edited", {
                    more: [...ofRecord(), ...bounded()],
                }).finally(() => writeFileSync(path, tracked));
                row(
                    "a9-registration-edited",
                    "the tracked registration edited and not committed",
                    edited,
                );

                // A11: a registration of the rewritten thresholds in the working tree alone, which `git status` is
                // told to pass over.
                writeFileSync(bounds, WRITTEN_AFTER);
                const opening3 = join(root, "opening-3.json");
                given.git("update-index", "--assume-unchanged", REGISTRATION);
                await register(opening3);
                const status = given.git("status", "--porcelain");
                const unseen = await run("a11-registration-edited-unseen", {
                    more: [...ofRecord("held_out", opening3), ...bounded()],
                }).finally(() => {
                    given.git("update-index", "--no-assume-unchanged", REGISTRATION);
                    given.git("checkout", "--", REGISTRATION);
                    writeFileSync(bounds, FIXED_BEFORE);
                });
                row(
                    "a11-registration-edited-unseen",
                    "a registration of rewritten thresholds in the working tree alone, hidden from `git status` by `git update-index --assume-unchanged`",
                    unseen,
                    { git_status_porcelain: status },
                );

                // A10: a second registration, of the rewritten thresholds, committed behind the first.
                writeFileSync(bounds, WRITTEN_AFTER);
                const opening2 = join(root, "opening-2.json");
                await register(opening2, "A second registration, behind the first run of record");
                const amended = await run("a10-registration-amended", {
                    more: [...ofRecord("held_out", opening2), ...bounded()],
                });
                row(
                    "a10-registration-amended",
                    "a second registration of rewritten thresholds, committed behind the first, and a run under it",
                    amended,
                    {
                        registration_commits: given.git(
                            "rev-list",
                            "--count",
                            "HEAD",
                            "--",
                            REGISTRATION,
                        ),
                        registration_log: given.git("log", "--format=%h %s", "--", REGISTRATION),
                    },
                );
            });
        },
        WINDOW_MS,
    );
});
