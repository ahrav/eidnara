/**
 * The command `eval:compare` with an invented harness, whose program the test writes, a scripted model and a checkout
 * of the test's own. The driver is the real one but where a test says otherwise. No daemon runs, no process of the
 * isolation target or of the scorer starts, and no call leaves the loopback.
 */
import { afterEach, beforeEach, describe, expect, it, setDefaultTimeout, spyOn } from "bun:test";
import { spawnSync } from "node:child_process";
import { createHash } from "node:crypto";
import * as fs from "node:fs";
import {
    appendFileSync,
    chmodSync,
    existsSync,
    mkdirSync,
    mkdtempSync,
    readdirSync,
    readFileSync,
    realpathSync,
    renameSync,
    rmSync,
    symlinkSync,
    writeFileSync,
} from "node:fs";
import { homedir } from "node:os";
import { basename, dirname, join, relative } from "node:path";
import { checkPlatform } from "@eidnara/opencode/shared/host-lifecycle/bootstrap";
import { CommandArm } from "../src/ab-eval/command-arm";
import {
    type ArmReport,
    armPlace,
    type Comparison,
    type RecordHead,
    type RunStated,
} from "../src/ab-eval/compare";
import type { Upstream } from "../src/ab-eval/gateway";
import {
    inventedArguments,
    inventedInputs,
    model,
    PROJECT,
    turn,
    WORKFLOW,
    withoutNamespaces,
} from "../src/ab-eval/invented-harness";
import type { Start } from "../src/ab-eval/isolation-run";
import { readJsonl } from "../src/ab-eval/results";
import { launcher, otherUserAvailable } from "../src/ab-eval/sandbox";
import { COMPARE_FLAGS } from "../src/ab-eval/usage";
import { canonicalJson } from "../src/canonical-json";
import { type Given, main } from "./eval-compare";

setDefaultTimeout(120_000);

const REPO_ROOT = join(import.meta.dir, "../../..");
const CASES = [
    "case1::case1_two_users",
    "case2::case2_two_overlapping_teams",
    "case3::case3_two_organizations",
    "case4::case4_a_shared_project",
    "case5::case5_a_revoked_membership",
    "case6::case6_identical_names",
];
const digestOf = (path: string) => createHash("sha256").update(readFileSync(path)).digest("hex");

describe("eval:compare", () => {
    let root = "";
    let out = "";
    let runner = "";
    let given: ReturnType<typeof inventedArguments>;
    let started: Start[] = [];
    let asked = 0;
    let built = 0;
    let scorers = 0;
    /** What the planted record of a case says of its one probe where that is no `same`, by the case's number. */
    let reported: Record<number, object> = {};
    /** The pauses ahead of a task, which the tests do not wait for. */
    let pauses = 0;
    const heard: string[] = [];
    const spies: { mockRestore(): void }[] = [];

    const counted: Upstream = (command, sent) => {
        asked++;
        return model(command, sent);
    };
    /** Keeps the start of each process, and plants what the isolation target and the report's step would leave. */
    const planting = (of: Start): number => {
        started.push(of);
        const { argv, env = {} } = of;
        const records = env.PORTABLE_ISOLATION_RECORD;
        if (records) {
            const daemon = env.PORTABLE_ISOLATION_DAEMON as string;
            for (const [i, name] of CASES.entries()) {
                if (!argv.at(-1)?.includes(name)) continue;
                const probe = reported[i + 1] ?? "same";
                const record = { case: i + 1, daemon, probes: { [`${i + 1}.8`]: probe } };
                // The target writes its records with an indent.
                writeFileSync(
                    join(records, `case-${i + 1}-${daemon}.json`),
                    JSON.stringify(record, null, 2),
                );
            }
        }
        if (argv[1] === "compare-report") {
            mkdirSync(join(out, "report"));
            writeFileSync(join(out, "report/report.md"), "An invented report.\n");
        }
        return 0;
    };
    const isScoring = ({ argv }: Start) => argv[1] === "compare-score";
    /** Runs the command over the test's checkout. */
    const command = (more: string[] = [], change: Partial<Given> = {}) =>
        main([...given.argv, "--out", out, ...more], {
            repo: given.repo,
            upstream: counted,
            start: planting,
            build: () => void built++,
            runner: async () => {
                scorers++;
                return runner;
            },
            platform: () => ({ ok: true, target: "linux-x64-gnu" }),
            isSandboxed: () => true,
            hasOtherUser: () => true,
            ...change,
        });
    /** The arguments of a run of record. */
    const ofRecord = () =>
        ["--kind", "development", "--payload-manifest", given.files.payload].concat(
            "--cause",
            "an invented cause",
        );
    /** The Pi plugin of an earlier release as its build leaves it, of which the command asks for the entry alone. */
    const releasePlugin = () => {
        const plugin = join(root, "release-plugin");
        mkdirSync(join(plugin, "dist"), { recursive: true });
        writeFileSync(join(plugin, "dist/index.js"), "An invented build of a release.");
        return plugin;
    };

    beforeEach(() => {
        // The sandbox hides this directory on every host, so a run of record takes the labels that stand in it.
        root = realpathSync(mkdtempSync("/tmp/eval-compare-"));
        runner = join(root, "runner");
        out = join(root, "runs/one");
        given = inventedArguments(root);
        writeFileSync(runner, "An invented runner.");
        started = [];
        asked = 0;
        built = 0;
        scorers = 0;
        reported = {};
        pauses = 0;
        heard.length = 0;
        const sleep = Bun.sleep.bind(Bun);
        const pause = spyOn(Bun, "sleep").mockImplementation(async (ms) => {
            if (ms !== 10_000) return sleep(ms as number);
            pauses++;
        });
        spies.push(pause);
        for (const name of ["log", "error"] as const)
            spies.push(
                spyOn(console, name).mockImplementation((text) => void heard.push(String(text))),
            );
    });
    afterEach(() => {
        for (const spy of spies.splice(0)) spy.mockRestore();
        rmSync(root, { recursive: true, force: true });
    });

    /** The directory of an arm of the one harness, by the arm's name behind the harness's. */
    const armDir = (arm: string) => join(out, "arms", armPlace(0, `outside-${arm}`));

    /** Nothing was asked, built, started or made. */
    const expectUntouched = () => {
        expect({ asked, built, scorers, started, out: existsSync(out) }).toEqual({
            asked: 0,
            built: 0,
            scorers: 0,
            started: [],
            out: false,
        });
    };

    it("says in the manifest what the run was, ahead of the first arm", async () => {
        const before = Date.now();
        const bound = ["--host-revision", "invented-host-7", "--contract-version", "2"];
        expect(await command(bound)).toBe(0);
        // The program of the first arm kept what stood there as it was asked for its version, ahead of all else.
        const atFirstArm = readFileSync(join(armDir("fresh-none"), "home/manifest.json"), "utf8");
        const manifest = JSON.parse(atFirstArm);
        const digests = Object.fromEntries(
            manifest.binaries.map(({ name, digest }: { name: string; digest: object }) => [
                name,
                digest,
            ]),
        );
        const present = (path: string) => ({ kind: "present", sha256: digestOf(path) });
        expect(digests).toEqual({
            direct_host_fixture: present(given.fixture),
            eval_runner: present(runner),
            bun: present(process.execPath),
            outside: present(given.program),
        });
        expect(manifest.checkout).toEqual({ commit: given.git("rev-parse", "HEAD"), clean: true });
        expect(manifest).toMatchObject({ host_revision: "invented-host-7", contract_version: 2 });
        const at = Date.parse(manifest.started_at);
        expect(at >= before && at <= Date.now()).toBe(true);
        expect(manifest.started_at).toEndWith("Z");
        expect(Object.keys(manifest.fixed).sort()).toEqual(
            ["budget", "evidence", "model", "permissions", "time"].sort(),
        );
        expect(manifest.fixed.time.value.task_deadline_ms).toBe(120_000);
        expect(manifest.fixed.model.value.harness.identifier).toBe("invented.scripted-model-v1");
        expect("kind" in manifest).toBe(false);
        // Nothing of the run changes it but the end of its own start.
        const { started_at } = manifest;
        const begun = { started_at, cause: "the first start" };
        expect(manifest.starts).toEqual([begun]);
        const behind = JSON.parse(readFileSync(join(out, "records/manifest.json"), "utf8"));
        expect(behind).toEqual({ ...manifest, starts: [{ ...begun, end: "whole" }] });
    });

    it("names each start of the workflow with its cause and its end, and starts none of record again without a cause", async () => {
        const startsOf = (run: string) =>
            JSON.parse(readFileSync(join(run, "records/manifest.json"), "utf8")).starts;
        const live = async (of: Comparison) => {
            const { kind, started_at, starts } = of.stated as RunStated;
            mkdirSync(join(out, "records"), { recursive: true });
            writeFileSync(join(out, "records/manifest.json"), JSON.stringify({ starts }));
            of.onManifest?.();
            return [report("eidnara", { stored: kind === undefined && started_at !== "" })];
        };
        const uncaused = ofRecord().slice(0, -2);
        // The first stores nothing and is thrown away, and nothing but the command's own journal tells of it then.
        expect(await command(uncaused, { live })).toBe(1);
        const lacks = "outside-aged-eidnara: Eidnara stored no memory; the run has no gate object";
        const [first] = startsOf(out);
        expect(first).toEqual({
            started_at: expect.stringMatching(/Z$/),
            kind: "development",
            cause: "the first start",
            end: lacks,
        });
        const thrown = out;
        rmSync(thrown, { recursive: true });
        out = join(root, "runs/two");
        [started, heard.length, scorers] = [[], 0, 0];
        expect(await command(uncaused, { live })).toBe(1);
        expect(heard).toEqual([
            `eval:compare: a run of record needs \`--cause\`: this workflow was started 1 times before, last at ${first.started_at}, and that start ended so: ${lacks}. Nothing was started.`,
        ]);
        expectUntouched();
        // One that ends by a fault of its own says so, and a trial needs no cause.
        const stop = (of: Start) => {
            if (of.env?.PORTABLE_ISOLATION_RECORD) throw new Error("an invented stop");
            return planting(of);
        };
        expect(await command([], { live, start: stop })).toBe(1);
        // One that is stopped from outside leaves no end.
        const journal = `${given.files.workflow}.starts.jsonl`;
        const started_at = "2026-01-02T03:04:05.000Z";
        const other = { id: "other", workflow: first.workflow, started_at, cause: "another's" };
        other.workflow = JSON.parse(readFileSync(given.files.workflow, "utf8")).id;
        // A start of another workflow that had the file's name is none of this one.
        for (const of of [other, { ...other, id: "elsewhere", workflow: "another-workflow" }])
            appendFileSync(journal, `${JSON.stringify(of)}\n`);
        out = join(root, "runs/three");
        expect(await command(ofRecord(), { live })).toBe(1);
        const [one, two, three, four, ...more] = startsOf(out);
        expect(more).toEqual([]);
        expect(one).toEqual(first);
        expect(two).toMatchObject({
            cause: "not stated",
            end: "it ended ahead of its report, by a fault of its own",
        });
        expect("kind" in two).toBe(false);
        expect(three.end).toBe("no end was written: it was stopped from outside, or it still runs");
        expect(four).toMatchObject({ cause: "an invented cause", end: lacks });
    });

    it("sees a start that began while it was made ready or while it ran", async () => {
        const journal = `${given.files.workflow}.starts.jsonl`;
        const begin = (cause: string) => {
            const workflow = JSON.parse(readFileSync(given.files.workflow, "utf8")).id;
            // Two of them begin in one instant.
            const other = { id: cause, workflow, started_at: "2026-01-02T03:04:05.000Z", cause };
            appendFileSync(journal, `${JSON.stringify(other)}\n`);
        };
        const during = (of: Start) => {
            if (isScoring(of) && started.length === 0) begin("first");
            if (of.env?.PORTABLE_ISOLATION_RECORD) begin("second");
            return planting(of);
        };
        // With no cause stated the run of record is refused ahead of its first arm.
        const live = async ({ dir, stated, onManifest }: Comparison) => {
            mkdirSync(join(dir, "records"), { recursive: true });
            writeFileSync(join(dir, ".claimed"), "");
            const path = join(dir, "records/manifest.json");
            writeFileSync(path, JSON.stringify({ starts: stated?.starts }));
            onManifest?.();
            return [report("none", {})];
        };
        expect(await command(ofRecord().slice(0, -2), { live, start: during })).toBe(1);
        expect(heard).toEqual([expect.stringContaining("was started 1 times before")]);
        expect(started.length).toBe(1);
        // Its directory serves again, and the list says what became of it.
        expect(readdirSync(out)).toEqual([]);
        expect(readFileSync(journal, "utf8").trim().split("\n").at(-1)).toContain(
            "refused ahead of its first arm",
        );
        const causesOf = async (more: string[]) => {
            [journal, out].map((path) => rmSync(path, { recursive: true, force: true }));
            started = [];
            await command(more, { live, start: during });
            const { starts } = JSON.parse(readFileSync(join(out, "records/manifest.json"), "utf8"));
            return starts.map(({ cause }: { cause: string }) => cause);
        };
        expect(await causesOf(ofRecord())).toEqual(["first", "second", "an invented cause"]);
        // A trial needs no cause, and is not the first start where another came ahead of it.
        expect(await causesOf([])).toEqual(["first", "second", "not stated"]);
    });

    it("tells one end in the journal and in the manifest, in words of its own alone, and keeps its manifest from an arm", async () => {
        const WORD = "a word that the harness printed";
        const journal = `${given.files.workflow}.starts.jsonl`;
        const manifest = () => join(out, "records/manifest.json");
        const lastEnd = () =>
            JSON.parse(readFileSync(journal, "utf8").trim().split("\n").at(-1) as string).end;
        const seen: string[] = [];
        const watched =
            (statuses: Record<string, number>) =>
            (of: Start): number => {
                if (isScoring(of)) seen.push(readFileSync(manifest(), "utf8"));
                const isLast = of.argv.at(-1) === join(out, "scores.json");
                return (
                    planting(of) ||
                    (isLast || !isScoring(of) ? (statuses[of.argv[1] ?? ""] ?? 0) : 0)
                );
            };
        /** A driver whose arms change the manifest or take it away, and which then ends with what `then` gives. */
        const lived =
            (change: (path: string) => void, then: () => ArmReport[]) => async (of: Comparison) => {
                mkdirSync(join(out, "records"), { recursive: true });
                writeFileSync(
                    manifest(),
                    JSON.stringify({ workflows: ["its own"], starts: of.stated?.starts }),
                );
                of.onManifest?.();
                change(manifest());
                return then();
            };
        const leave = () => undefined;
        const cases: [string, Parameters<typeof command>, number, string][] = [
            ["whole", [[], { live: lived(leave, () => []) }], 0, "whole"],
            [
                "unanswered",
                [
                    [],
                    {
                        live: lived(leave, () => [
                            report("none", { unanswered: 1, failures: [WORD] }),
                        ]),
                    },
                ],
                1,
                "outside-aged-none: 1 of 1 probes got no answer",
            ],
            [
                "broken",
                [
                    [],
                    {
                        live: lived(leave, () => {
                            throw new Error(WORD);
                        }),
                    },
                ],
                1,
                "an arm broke off",
            ],
            [
                "unscored",
                [[], { live: lived(leave, () => []), start: watched({ "compare-score": 2 }) }],
                2,
                "a step ended with 2",
            ],
            [
                "unreported",
                [[], { live: lived(leave, () => []), start: watched({ "compare-report": 2 }) }],
                2,
                "a step ended with 2",
            ],
            [
                "changed",
                [
                    [],
                    {
                        live: lived(
                            (path) => writeFileSync(path, '{"workflows":["another"]}'),
                            () => [],
                        ),
                        start: watched({}),
                    },
                ],
                0,
                "whole",
            ],
            [
                "gone",
                [
                    [],
                    {
                        live: lived(
                            (path) => writeFileSync(path, "{"),
                            () => [],
                        ),
                        start: watched({}),
                    },
                ],
                0,
                "whole",
            ],
        ];
        for (const [name, asked, status, end] of cases) {
            out = join(root, "runs", name);
            seen.length = 0;
            expect(await command(...asked), name).toBe(status);
            const { starts, workflows } = JSON.parse(readFileSync(manifest(), "utf8"));
            expect([lastEnd(), starts.at(-1).end], name).toEqual([end, end]);
            expect(workflows, name).toEqual(["its own"]);
            // The last scoring read what the first one did.
            for (const text of seen) expect(JSON.parse(text).workflows, name).toEqual(["its own"]);
        }
        expect(readFileSync(journal, "utf8")).not.toContain(WORD);
        // What a harness printed stands on the console and in the run that it broke.
        expect(heard.join("\n")).toContain(WORD);
        expect(readFileSync(join(root, "runs/broken/broken-arm.txt"), "utf8")).toContain(WORD);
        // A manifest that cannot be written is told, and the report is made and the end stands in the journal all the same.
        out = join(root, "runs/elsewhere");
        heard.length = 0;
        const moved = lived(
            (path) => {
                renameSync(path, join(root, "moved.json"));
                symlinkSync(join(root, "moved.json"), path);
            },
            () => [],
        );
        expect(await command([], { live: moved })).toBe(1);
        expect(heard[0]).toContain("is reached by a link");
        expect(existsSync(join(out, "report/report.md"))).toBe(true);
        expect(lastEnd()).toContain("is reached by a link");
        expect(
            JSON.parse(readFileSync(join(root, "moved.json"), "utf8")).starts.at(-1).end,
        ).toBeUndefined();
    });

    it("reads no journal but its own, and names a line that is none of its lines", async () => {
        const journal = `${given.files.workflow}.starts.jsonl`;
        const elsewhere = join(root, "elsewhere");
        writeFileSync(elsewhere, "An invented file.\n");
        const ends = async () => {
            out = join(root, `runs/${heard.length}-journal`);
            heard.length = 0;
            expect(await command()).toBe(1);
            expect(started).toEqual([]);
            return heard.join();
        };
        symlinkSync(elsewhere, journal);
        expect(await ends()).toContain("ELOOP");
        rmSync(journal);
        symlinkSync(join(root, "nowhere"), journal);
        expect(await ends()).toContain("ELOOP");
        rmSync(journal);
        expect(spawnSync("mkfifo", [journal]).status).toBe(0);
        expect(await ends()).toContain("is no regular file");
        rmSync(journal);
        expect(readFileSync(elsewhere, "utf8")).toBe("An invented file.\n");
        const of = { id: "1", workflow: "invented-workflow", started_at: "then", cause: "first" };
        const start = JSON.stringify(of);
        for (const [line, at] of [
            ["null", 1],
            ["[]", 1],
            [start.slice(0, -4), 1],
            [JSON.stringify({ ...of, started_at: undefined }), 1],
            ['{"id":"1","end":"whole"}', 1],
            [`${start}\n${start}`, 2],
            [`${start}\n{"id":"2","end":"whole"}`, 2],
            [`${start}\n{"id":"1","end":"whole","cause":"another"}`, 2],
            [`${start}\n{"id":"1","end":"whole"}\n{"id":"1","end":"again"}`, 3],
            [`${start}\n\n${start}`, 2],
        ] as const) {
            writeFileSync(journal, `${line}\n`);
            expect(await ends()).toContain(`${journal}:${at} is no start`);
        }
    });

    it("keeps its journal beside the workflow that it read, where a link to it is changed meanwhile", async () => {
        const [link, other] = [join(root, "link.json"), join(root, "other-workflow.json")];
        writeFileSync(other, readFileSync(given.files.workflow));
        symlinkSync(given.files.workflow, link);
        given.argv = given.argv.map((word) => (word === given.files.workflow ? link : word));
        const platform = () => {
            rmSync(link);
            symlinkSync(other, link);
            return { ok: true, target: "linux-x64-gnu" } as const;
        };
        expect(await command([], { platform })).toBe(0);
        expect(existsSync(`${other}.starts.jsonl`)).toBe(false);
        expect(readFileSync(`${given.files.workflow}.starts.jsonl`, "utf8")).toContain("whole");
    });

    it("says that a checkout with a change was not clean, and runs the trial", async () => {
        writeFileSync(join(given.repo, "a new file"), "");
        expect(await command()).toBe(0);
        const manifest = JSON.parse(readFileSync(join(out, "records/manifest.json"), "utf8"));
        expect(manifest.checkout.clean).toBe(false);
        expect(manifest.fixed.permissions.value.sandbox).toBe("off");
    });

    it("runs the isolation target's six case tests on a real build and on no other daemon, and ends as not whole where a probe did not run", async () => {
        reported = {
            1: { not_run: "it has no model" },
            5: { not_run: "it has one user" },
        };
        expect(await command()).toBe(1);
        expect(heard).toEqual([
            "the isolation set is not whole, case-1-build.json: 1.8: it has no model",
            "the isolation set is not whole, case-5-build.json: 5.8: it has one user",
        ]);
        const [first, build, score, report, ...more] = started;
        expect(more).toEqual([]);
        const filter = (names: (string | undefined)[]) =>
            names.map((name) => `test(=${name})`).join(" | ");
        const words =
            "cargo +1.98 nextest run --profile ci -p daemon --all-features --locked --test portable_isolation --success-output final -E";
        const records = join(out, "isolation");
        expect(build).toEqual({
            argv: [...words.split(" "), filter(CASES)],
            env: { PORTABLE_ISOLATION_RECORD: records, PORTABLE_ISOLATION_DAEMON: "build" },
        });
        const { labels } = given.files;
        const scores = join(out, "scores.json");
        expect(score?.argv).toEqual(
            [runner, "compare-score", "--run", join(out, "records")].concat(
                "--labels",
                labels,
                "--out",
                scores,
            ),
        );
        // The scoring over the manifest alone, ahead of the arms, takes the same files and writes to a place of its own.
        expect(first?.argv.slice(0, -1)).toEqual(score?.argv.slice(0, -1) as string[]);
        expect(first?.argv.at(-1)).toStartWith(`${out}/`);
        expect(first?.argv.at(-1)).not.toBe(scores);
        expect(report?.argv).toEqual(
            [runner, "compare-report", "--run", out].concat(
                "--scores",
                scores,
                "--out",
                join(out, "report"),
            ),
        );
        expect(readFileSync(join(out, "fault-cases.tsv"), "utf8")).toBe(
            "# An invented registry.\n",
        );
    });

    it("is not whole where a case left no record of the build, whatever the target's status was", async () => {
        const some = (of: Start) => {
            const status = planting(of);
            const records = of.env?.PORTABLE_ISOLATION_RECORD;
            if (records) for (const at of [2, 6]) rmSync(join(records, `case-${at}-build.json`));
            return status;
        };
        expect(await command([], { start: some })).toBe(1);
        const line = "the isolation set is not whole: no case-2-build.json, case-6-build.json";
        expect(heard).toEqual([line]);
        const { starts } = JSON.parse(readFileSync(join(out, "records/manifest.json"), "utf8"));
        expect(starts.at(-1).end).toBe(line);
    });

    it("hands the thresholds on by path, and takes no value of them or of the labels", async () => {
        const thresholds = join(root, "thresholds.json");
        // Neither is JSON, so a command that read one for its form would end here.
        for (const path of [thresholds, given.files.labels])
            writeFileSync(path, "An invented value, kept from the arms.");
        const read = spyOn(fs, "readFileSync");
        expect(await command(["--thresholds", thresholds])).toBe(0);
        const opened = read.mock.calls.map(([path]) => path);
        read.mockRestore();
        expect(opened).toContain(given.files.harness);
        for (const path of [thresholds, given.files.labels]) expect(opened).not.toContain(path);
        const handed = started.filter(isScoring).map(({ argv }) => argv);
        expect(handed.map((argv) => argv[argv.indexOf("--thresholds") + 1])).toEqual([
            thresholds,
            thresholds,
        ]);
        // The command says nothing of them, and no file of the run holds what they hold.
        expect(heard).toEqual([]);
        const left = readdirSync(out, { recursive: true, withFileTypes: true })
            .filter((entry) => entry.isFile())
            .map((entry) => readFileSync(join(entry.parentPath, entry.name), "utf8"));
        expect(left.length).toBeGreaterThan(0);
        expect(left.filter((text) => text.includes("An invented value"))).toEqual([]);
    });

    it("refuses a run of record in one line ahead of its claim", async () => {
        const { harness } = given.files;
        const refusal = async (line: string, more: string[], change: Partial<Given> = {}) => {
            heard.length = 0;
            expect(await command(more, change)).toBe(1);
            expect(heard).toEqual([`eval:compare: ${line}. Nothing was started.`]);
            expectUntouched();
        };
        // A `sudo` that refuses is what a host without the right has.
        const sudo = join(root, "bin/sudo");
        writeFileSync(sudo, "#!/bin/sh\nexit 1\n");
        chmodSync(sudo, 0o755);
        const { path } = launcher;
        launcher.path = join(root, "bin");
        try {
            await refusal(
                "a run of record needs the sandbox (passwordless `sudo` that can create mount and PID namespaces)",
                ofRecord(),
                { isSandboxed: undefined },
            );
            // So is one with no second user, with one whom it does not reach, and with a name for this user or for root.
            const second =
                "a run of record needs a second system user, named in `PORTABLE_ISOLATION_OTHER_USER`, whom `sudo -n -u` reaches and who can read the checkout, for probe 5.17 of the isolation set";
            const ids = {
                absent: undefined,
                unreached: "exit 1",
                own: `echo ${process.getuid?.()}`,
                root: "echo 0",
            };
            for (const [user, script] of Object.entries(ids)) {
                if (script) process.env.PORTABLE_ISOLATION_OTHER_USER = user;
                writeFileSync(sudo, `#!/bin/sh\n${script ?? "echo 4242"}\n`);
                await refusal(second, ofRecord(), { hasOtherUser: undefined });
            }
            // The rest of what it is asked runs here as it would there: it reads the checkout and says who it is.
            const path = `${join(root, "bin")}:/bin`;
            const reached = `[ "$1 $2 $3" = "-n -u invented" ] || exit 1; shift 3; PATH=${path} exec "$@"`;
            writeFileSync(sudo, `#!/bin/sh\n${reached}\n`);
            const id = join(root, "bin/id");
            writeFileSync(id, "#!/bin/sh\necho 4242\n");
            chmodSync(id, 0o755);
            process.env.PORTABLE_ISOLATION_OTHER_USER = "invented";
            expect(otherUserAvailable()).toBe(true);
            // Where it finds no file of the checkout, it is none that the probe can use.
            writeFileSync(sudo, `#!/bin/sh\ncd /; ${reached}\n`);
            expect(otherUserAvailable()).toBe(false);
            rmSync(id);
        } finally {
            launcher.path = path;
            delete process.env.PORTABLE_ISOLATION_OTHER_USER;
        }
        await refusal(
            "a run of record needs `--payload-manifest`, the path of a built payload's manifest, for the production search route",
            ["--kind", "held_out"],
        );
        const detail = "unsupported operating system";
        await refusal(`this host is not Linux x64 gnu (${detail})`, [], {
            platform: () => ({ ok: false, reason: "unsupported_platform", detail }),
        });
        // A file that the checkout ignores leaves `git status` empty.
        writeFileSync(join(given.repo, ".git/info/exclude"), "ignored.json\n");
        const ignored = join(given.repo, "ignored.json");
        writeFileSync(ignored, readFileSync(harness));
        given.argv[1] = ignored;
        await refusal(
            `a run of record needs a clean checkout; ${ignored} is not tracked`,
            ofRecord(),
        );
        given.argv[1] = harness;
        writeFileSync(harness, `${readFileSync(harness, "utf8")}\n`);
        await refusal(
            "a run of record needs a clean checkout; `git status` shows changes",
            ofRecord(),
        );
    });

    it.each([
        "pi",
        "opencode",
    ])("refuses for a run of record a harness file of another release than the pinned one: %s", async (name) => {
        const { harness } = given.files;
        const harnesses = join(REPO_ROOT, "packages/e2e-tests/harnesses");
        const file = readFileSync(join(harnesses, `${name}.json`), "utf8");
        const { version } = JSON.parse(file);
        writeFileSync(harness, file.replace(`"version": "${version}"`, '"version": "0.0.0"'));
        // The file as it stands is taken, and the one behind it is named.
        const pinned = join(given.repo, "pinned.json");
        writeFileSync(pinned, file);
        given.git("add", ".");
        given.git("commit", "--quiet", "-m", "An invented release");
        given.argv[1] = `${pinned},${harness}`;
        expect(await command(ofRecord())).toBe(1);
        expect(heard).toEqual([
            `eval:compare: a run of record needs harness files of the pinned releases; ${harness} states 0.0.0 and the pinned release is ${version}. Nothing was started.`,
        ]);
        expectUntouched();
    });

    // A home of `/` is the one mask of all, so no place under `/dev/shm` stands outside the masks and the refusals of
    // such a place have no case. The refusals of a place in a kept directory have one there too, and the skip leaves
    // them out with the others.
    const outsideHome = it.skipIf(homedir() === "/");

    outsideHome(
        "refuses a run of record whose labels or workflow an arm could read, ahead of its claim",
        async () => {
            const refusal = (path: string) =>
                `eval:compare: a run of record needs ${path} in a place that the sandbox hides (\`/tmp\` or the home directory, and outside the checkout). Nothing was started.`;
            // The program's own directory is kept for the arms, and /dev/shm is no place that the sandbox hides.
            const beside = mkdtempSync("/dev/shm/eval-compare-");
            try {
                for (const [flag, name] of [
                    ["--labels", "labels"],
                    ["--workflow", "workflow"],
                    ["--thresholds", "labels"],
                ] as const)
                    for (const place of ["kept", "beside", "linked"]) {
                        const dir = place === "kept" ? join(root, "bin") : beside;
                        const file = join(dir, `${name}.json`);
                        writeFileSync(file, readFileSync(given.files[name]));
                        // A link that stands in a hidden place hides nothing of the file that it names.
                        const moved = place === "linked" ? join(root, `${flag}.json`) : file;
                        if (place === "linked") symlinkSync(file, moved);
                        const own = [...given.argv];
                        if (flag === "--thresholds") given.argv.push(flag, moved);
                        else given.argv[given.argv.indexOf(flag) + 1] = moved;
                        heard.length = 0;
                        expect(await command(ofRecord())).toBe(1);
                        // One file is read and named, whatever the link is changed to.
                        expect(heard).toEqual([refusal(flag === "--workflow" ? file : moved)]);
                        expectUntouched();
                        given.argv = own;
                    }
            } finally {
                rmSync(beside, { recursive: true, force: true });
            }
        },
    );

    outsideHome(
        "refuses a run of record in a place where the arms could read it or an earlier one, ahead of its claim",
        async () => {
            // The program's own directory is kept for the arms.
            out = join(root, "bin/run");
            expect(await command(ofRecord())).toBe(1);
            expect(heard.join()).toContain("which every sandboxed arm can read");
            expectUntouched();
            heard.length = 0;
            out = join("/dev/shm", basename(root), "run");
            expect(await command(ofRecord())).toBe(1);
            expect(heard).toEqual([
                "eval:compare: a run of record needs --out below `/tmp` or the home directory, where the sandbox hides earlier runs. Nothing was started.",
            ]);
            expectUntouched();
        },
    );

    it("launches each arm of a run of record in the sandbox and states that it did", async () => {
        // Programs of these names on the harness's own PATH are the arm's, and the launcher starts none of them.
        const ran = join(root, "ran");
        for (const name of ["sudo", "mount", "setpriv", "env", "find"]) {
            writeFileSync(join(root, "bin", name), `#!/bin/sh\necho ${name} >> ${ran}\nexit 1\n`);
            chmodSync(join(root, "bin", name), 0o755);
        }
        const file = JSON.parse(readFileSync(given.files.harness, "utf8"));
        file.command.env.PATH = `${join(root, "bin")}:{path}`;
        writeFileSync(given.files.harness, JSON.stringify(file));
        given.git("commit", "--quiet", "-am", "An own PATH");
        // The keyed arm meets a late event behind two cut attempts in each turn, which ends no comparison, and its
        // harness leaves a file of the marks' name in its own directory.
        const { prompt } = CommandArm.prototype;
        const met = async function (this: CommandArm, text: string, ms: number) {
            const lived = await prompt.call(this, text, ms);
            if (this.spec.memory !== "keyed") return lived;
            writeFileSync(join(this.ctx.root, "marks.json"), "An invented file.");
            return { ...lived, lateEvents: 1, cutAttempts: 2 };
        };
        spies.push(spyOn(CommandArm.prototype, "prompt").mockImplementation(met));
        const launches = await withoutNamespaces(root, async () => {
            // The planted report's step writes no gate's object, which a run of record is held to.
            expect(await command(ofRecord())).toBe(1);
        });
        expect(heard).toEqual(["the run has no gate object"]);
        const manifest = JSON.parse(readFileSync(join(out, "records/manifest.json"), "utf8"));
        expect(manifest.binaries.at(-1)).toEqual({
            name: "payload_manifest",
            digest: { kind: "present", sha256: digestOf(given.files.payload) },
        });
        // Each of the four arms, whose one task is asked in the second session, paused once ahead of it.
        expect(pauses).toBe(4);
        const { time } = manifest.fixed;
        expect(time.value.index_pause_ms).toBe(10_000);
        // The digest is of that value too, so a record of the form without the pause agrees with none of this one.
        const digestWith = (value: object) =>
            createHash("sha256").update(canonicalJson(value)).digest("hex");
        const { index_pause_ms: _, ...before } = time.value;
        expect([time.digest, digestWith(before) === time.digest]).toEqual([
            digestWith(time.value),
            false,
        ]);
        // Each launch keeps of the run its own arm's root alone.
        const keptOf = (isInRun: boolean) =>
            launches.map((kept) => kept.filter((of) => of.startsWith(`${root}/runs`) === isInRun));
        // The version, then the two turns and the task; a keyed arm registers its tool server too.
        const arm = (name: string, count: number) =>
            Array.from({ length: count }, () => [armDir(name)]);
        expect(keptOf(true)).toEqual([
            ...arm("fresh-none", 4),
            ...arm("fresh-keyed", 5),
            ...arm("aged-none", 4),
            ...arm("aged-keyed", 5),
        ]);
        for (const kept of launches) {
            expect(kept).toContain(join(root, "bin"));
            for (const hidden of ["/tmp", root, given.repo, given.files.labels])
                expect(kept).not.toContain(hidden);
        }
        // Each arm keeps the same directories beside its own root, the one of the keyed log's Bun among them.
        const shared = keptOf(false);
        for (const kept of shared) expect(kept).toEqual(shared[0] as string[]);
        expect(shared[0]).toContain(realpathSync(dirname(process.execPath)));
        expect(existsSync(ran)).toBe(false);
        // The script stands in the run's root, which it masks with the user's home and /tmp.
        expect(existsSync(join(out, "sandbox.sh"))).toBe(true);
        // The stand-in for `sudo` set another home, and the harness was given the one of its file.
        const home = join(armDir("fresh-none"), "home");
        const env = JSON.parse(readFileSync(join(home, "env.json"), "utf8"));
        expect(env.HOME).toBe(home);
        expect(env.PATH).toBe(`${join(root, "bin")}:${process.env.PATH}`);
        expect(Object.keys(env).filter((name) => /^(AB|SUDO)_/.test(name))).toEqual([]);
        expect(manifest.kind).toBe("development");
        expect(manifest.fixed.permissions.value.sandbox).toBe("on");
        const work: ArmReport[] = JSON.parse(readFileSync(join(out, "work.json"), "utf8"));
        for (const age of ["fresh", "aged"])
            for (const means of ["none", "keyed"]) {
                const record = join(out, `records/outside-${age}-${means}.jsonl`);
                const [head] = readJsonl<RecordHead>(record);
                expect(head?.run?.sandbox).toBe("on");
                // The test's pause takes no time, and the figure is of the time that one took.
                const { count, open_ms, paused_ms } = head?.run?.sessions ?? {};
                expect([count, Number(paused_ms) < Number(open_ms)]).toEqual([2, true]);
                expect(head?.fixed.time.digest).toBe(
                    digestWith({ ...time.value, commit_date: time.value.commit_date[age] }),
                );
                expect(head?.fixed.permissions.value).toMatchObject({ sandbox: "on" });
                // A mark for each turn of history and for the task, in the file and in the arm's report.
                const counts = { cutAttempts: 2, lateEvents: 1 };
                const names = [{ turn: "0:0" }, { turn: "1:0" }, { task: "task-1" }];
                const met = means === "keyed" ? names.map((name) => ({ ...name, ...counts })) : [];
                const marks = join(out, `results/outside-${age}-${means}/marks.json`);
                expect(JSON.parse(readFileSync(marks, "utf8"))).toEqual(met);
                expect(work.find((arm) => arm.age === age && arm.means === means)?.marks).toEqual(
                    met,
                );
            }
        // The harness's own file stands as it left it.
        expect(readFileSync(join(armDir("aged-keyed"), "marks.json"), "utf8")).toBe(
            "An invented file.",
        );
    });

    const report = (means: ArmReport["means"], change: Partial<ArmReport>): ArmReport => ({
        harness: "outside",
        age: "aged",
        means,
        place: "0-invented",
        unanswered: 0,
        failures: [],
        stored: null,
        searchAdmission: null,
        fusedSearches: [],
        sessions: { count: 0, open_ms: 0, paused_ms: 0 },
        waits: { turns: 0, total_ms: 0, longest_ms: 0, late: 0 },
        workTurns: [],
        marks: [],
        ...change,
    });
    const reason = "task-1: the invented stream ended without a stop reason";
    it.each([
        [
            "a task got no answer",
            report("none", { unanswered: 1, failures: [reason] }),
            `outside-aged-none: 1 of 1 probes got no answer; ${reason}`,
        ],
        [
            "an arm with Eidnara stored nothing",
            report("eidnara", { stored: false }),
            "outside-aged-eidnara: Eidnara stored no memory",
        ],
    ])("ends nonzero and says so with the report written where %s", async (_, of, line) => {
        const live = async ({ dir }: { dir: string }) => {
            mkdirSync(dir, { recursive: true });
            return [of, report("eidnara_off", {})];
        };
        expect(await command([], { live })).toBe(1);
        expect(heard).toEqual([line]);
        expect(existsSync(join(out, "report/report.md"))).toBe(true);
    });

    it("keeps the gate object of a run of record in which a task alone got no answer", async () => {
        const live = async ({ dir }: { dir: string }) => {
            mkdirSync(dir, { recursive: true });
            return [report("none", { unanswered: 1, failures: [reason] })];
        };
        const start = (of: Start) => {
            planting(of);
            if (of.argv[1] === "compare-report" && existsSync(join(out, "isolation")))
                writeFileSync(join(out, "report/gate.json"), "{}");
            return 0;
        };
        expect(await command(ofRecord(), { live, start })).toBe(1);
        expect(heard).toEqual([`outside-aged-none: 1 of 1 probes got no answer; ${reason}`]);
        expect(existsSync(join(out, "report/gate.json"))).toBe(true);
        expect(readdirSync(join(out, "isolation")).length).toBe(6);
    });

    it("hands the driver the route of a payload's manifest, and the sandbox for a run of record alone", async () => {
        const handed: unknown[] = [];
        const live = async (of: Comparison) => {
            mkdirSync(of.dir, { recursive: true });
            handed.push([of.stated?.kind, of.sandbox, of.productionSearchManifest]);
            return [];
        };
        const { payload } = given.files;
        for (const [name, more] of [
            ["record", ofRecord()],
            ["trial", ["--payload-manifest", payload]],
            ["scan", []],
        ] as const) {
            out = join(root, name);
            await command([...more], { live });
        }
        expect(handed).toEqual([
            ["development", true, payload],
            [undefined, false, payload],
            [undefined, false, undefined],
        ]);
    });

    it("names a run of the isolation target that failed, and writes the report", async () => {
        const start = (of: Start) => planting(of) || (of.argv[0] === "cargo" ? 100 : 0);
        expect(await command([], { start })).toBe(1);
        expect(heard).toEqual(["the isolation target ended with 100"]);
        expect(existsSync(join(out, "report/report.md"))).toBe(true);
        // A trial has no gate object, and keeps its records where its report reads them.
        expect(readdirSync(join(out, "isolation")).length).toBe(6);
    });

    it("leaves no gate object of a run of record whose isolation target failed", async () => {
        const start = (of: Start) => {
            planting(of);
            // The target's records are whole, and the report's step gives an object to a directory that holds them.
            if (of.argv[1] === "compare-report" && existsSync(join(out, "isolation")))
                writeFileSync(join(out, "report/gate.json"), "{}");
            return of.env?.PORTABLE_ISOLATION_RECORD ? 101 : 0;
        };
        await withoutNamespaces(root, async () => {
            expect(await command(ofRecord(), { start })).toBe(1);
        });
        expect(heard).toEqual([
            "the isolation target ended with 101",
            "the run has no gate object",
        ]);
        expect(readdirSync(join(out, "report"))).toEqual(["report.md"]);
        expect(readdirSync(join(out, "isolation-of-a-failed-target")).length).toBe(6);
        expect(existsSync(join(out, "isolation"))).toBe(false);
    });

    it.each([
        ["passed", 0],
        ["failed", 1],
    ])("gives no report the records of a run of record that stops behind a target that %s", async (_, status) => {
        // The older-store test comes behind the target and ahead of the look at the checkout and the binaries.
        const start = (of: Start) => {
            if (of.env?.EIDNARA_E2E_REQUIRE_RELEASE) throw new Error("an invented stop");
            planting(of);
            return of.env?.PORTABLE_ISOLATION_RECORD ? status : 0;
        };
        const plugin = releasePlugin();
        const release = ["--release-fixture", given.fixture, "--release-pi-plugin", plugin];
        await withoutNamespaces(root, async () => {
            const ended = command([...ofRecord(), ...release], { start });
            expect(await ended.catch(() => "stopped")).not.toBe(0);
        });
        expect(heard.join("\n")).toContain("an invented stop");
        expect(existsSync(join(out, "isolation"))).toBe(false);
        expect(readdirSync(join(out, "isolation-unchecked")).length).toBe(6);
    });

    it("moves the records once where the isolation target failed and the checkout changed", async () => {
        const start = (of: Start) => {
            planting(of);
            if (!of.env?.PORTABLE_ISOLATION_RECORD) return 0;
            writeFileSync(join(given.repo, "an edit"), "");
            return 1;
        };
        await withoutNamespaces(root, async () => {
            expect(await command(ofRecord(), { start })).toBe(1);
        });
        expect(heard).toEqual([
            "the isolation target ended with 1",
            "the checkout changed while the run was made",
            "the run has no gate object",
        ]);
        expect(readdirSync(join(out, "report"))).toEqual(["report.md"]);
        expect(readdirSync(join(out, "isolation-of-a-changed-checkout")).length).toBe(6);
    });

    it("runs the older-store test over an earlier release, and names its digest and its failure", async () => {
        const release = join(root, "bin/release-fixture");
        const plugin = releasePlugin();
        writeFileSync(release, "An invented release.");
        chmodSync(release, 0o755);
        const more = ["--release-fixture", release, "--release-pi-plugin", plugin];
        const file = "tests/standing-rules-older-store.test.ts";
        const start = (of: Start) => planting(of) || (of.argv[2] === file ? 3 : 0);
        expect(await command(more, { start })).toBe(1);
        expect(heard).toEqual(["the older-store test ended with 3"]);
        // It loads this tree's Pi extension, which no arm of the run did.
        expect(built).toBe(1);
        expect(started.find(({ argv }) => argv[2] === file)).toEqual({
            argv: [process.execPath, "test", file, "--reporter=junit"].concat(
                `--reporter-outfile=${join(out, "older-store.xml")}`,
            ),
            env: {
                EIDNARA_E2E_RELEASE_FIXTURE: release,
                EIDNARA_E2E_RELEASE_PI_PLUGIN: plugin,
                EIDNARA_E2E_REQUIRE_RELEASE: "1",
                EIDNARA_E2E_DIRECT_HOST_FIXTURE_BIN: given.fixture,
            },
            cwd: join(REPO_ROOT, "packages/e2e-tests"),
        });
        const { binaries } = JSON.parse(readFileSync(join(out, "records/manifest.json"), "utf8"));
        expect(binaries.at(-1)).toEqual({
            name: "release_direct_host_fixture",
            digest: { kind: "present", sha256: digestOf(release) },
        });
        expect(existsSync(join(out, "report/report.md"))).toBe(true);
    });

    it.each([
        ["the checkout", "an edit", () => {}],
        [
            "a binary",
            "another program",
            () => {
                rmSync(join(given.repo, "an edit"));
                writeFileSync(given.program, `${readFileSync(given.program, "utf8")}\n`);
            },
        ],
        [
            "a binary",
            "no program",
            () => {
                rmSync(join(given.repo, "an edit"));
                rmSync(given.program);
            },
        ],
        [
            "a binary",
            "another build of a plugin",
            () => {
                rmSync(join(given.repo, "an edit"));
                // A process beside the run writes a chunk where it lies, and no entry of a plugin differs.
                writeFileSync(
                    join(given.repo, "packages/pi-plugin/dist/chunk.js"),
                    "Another build.",
                );
            },
        ],
        [
            "the checkout",
            "a commit",
            () => {
                const before = given.git("rev-parse", "HEAD");
                given.git("add", ".");
                given.git("commit", "--quiet", "-m", "An edit");
                expect(given.git("rev-parse", "HEAD")).not.toBe(before);
                expect(given.git("status", "--porcelain")).toBe("");
            },
        ],
    ])("leaves no gate object of a run of record under which %s changed: %s", async (what, _, then) => {
        const start = (of: Start) => {
            // The older-store test is the last step that runs from the checkout.
            if (of.env?.EIDNARA_E2E_REQUIRE_RELEASE) {
                writeFileSync(join(given.repo, "an edit"), "");
                then();
            }
            const status = planting(of);
            // The report's step gives an object to a directory that holds the isolation target's records.
            if (of.argv[1] === "compare-report" && existsSync(join(out, "isolation")))
                writeFileSync(join(out, "report/gate.json"), "{}");
            return status;
        };
        const release = [
            "--release-fixture",
            given.fixture,
            "--release-pi-plugin",
            releasePlugin(),
        ];
        // The checkout ignores what a build leaves, as the real one does: scripts at any depth, and files that no arm runs.
        const scripts = ["opencode-plugin/dist/deep/entry.js", "pi-plugin/dist/chunk.js"];
        writeFileSync(join(given.repo, ".gitignore"), "dist/\n");
        given.git("add", ".");
        given.git("commit", "--quiet", "-m", "An ignored build");
        for (const file of [...scripts, "opencode-plugin/dist/index.d.ts", "cli/dist/index.js"]) {
            mkdirSync(dirname(join(given.repo, "packages", file)), { recursive: true });
            writeFileSync(join(given.repo, "packages", file), `An invented build of ${file}.`);
        }
        const built = scripts.map((file) => ({
            name: `packages/${file}`,
            digest: { kind: "present", sha256: digestOf(join(given.repo, "packages", file)) },
        }));
        await withoutNamespaces(root, async () => {
            expect(await command([...ofRecord(), ...release], { start })).toBe(1);
        });
        expect(heard).toEqual([
            `${what} changed while the run was made`,
            "the run has no gate object",
        ]);
        const { binaries } = JSON.parse(readFileSync(join(out, "records/manifest.json"), "utf8"));
        expect(binaries.filter(({ name }: { name: string }) => name.includes("/"))).toEqual(built);
        expect(readdirSync(join(out, "report"))).toEqual(["report.md"]);
        expect(readdirSync(join(out, "isolation-of-a-changed-checkout")).length).toBe(6);
    });

    it("takes the directory of a trial for no change of the checkout that it stands in", async () => {
        out = join(given.repo, "trial");
        expect(await command()).toBe(0);
    });

    it("starts each step with the run's own variables, and counts one that a signal ended as failed", async () => {
        // In the place of cargo stands a program that says what it was given and ends itself.
        const bin = join(root, "stand-in");
        const said = join(root, "said");
        mkdirSync(bin);
        writeFileSync(
            join(bin, "cargo"),
            `#!/bin/sh\necho "$PORTABLE_ISOLATION_DAEMON $PORTABLE_ISOLATION_RECORD" > ${said}\nkill -9 $$\n`,
        );
        writeFileSync(runner, "#!/bin/sh\nexit 0\n");
        for (const path of [join(bin, "cargo"), runner]) chmodSync(path, 0o755);
        const before = { ...process.env };
        // A value of the caller's gives way.
        Object.assign(process.env, {
            PATH: `${bin}:${before.PATH}`,
            PORTABLE_ISOLATION_DAEMON: "fixture",
        });
        try {
            expect(await command([], { start: undefined })).toBe(1);
        } finally {
            process.env.PATH = before.PATH;
            delete process.env.PORTABLE_ISOLATION_DAEMON;
        }
        const [ended, absent, ...more] = heard;
        expect([ended, more]).toEqual(["the isolation target ended with 1", []]);
        expect(absent?.match(/case-\d-build/g)?.length).toBe(6);
        expect(readFileSync(said, "utf8")).toBe(`build ${join(out, "isolation")}\n`);
    });

    it("ends with the status of a report's step that failed", async () => {
        const start = (of: Start) => planting(of) || (of.argv[1] === "compare-report" ? 3 : 0);
        expect(await command([], { start })).toBe(3);
    });

    it("ends at the scoring step's refusal with its status, and starts no report", async () => {
        const start = (of: Start) =>
            planting(of) || (of.argv.at(-1) === join(out, "scores.json") ? 2 : 0);
        expect(await command([], { start })).toBe(2);
        const steps = started.map(({ argv }) => argv[1]).join(" ");
        expect(steps).toBe("compare-score +1.98 compare-score");
        expect(existsSync(join(out, "report"))).toBe(false);
    });

    it("ends at the first scoring's refusal with its status, starts nothing more and leaves --out empty", async () => {
        const start = (of: Start) => planting(of) || (isScoring(of) ? 3 : 0);
        expect(await command([], { start })).toBe(3);
        expect(heard).toEqual([]);
        expect(started.length).toBe(1);
        expect(readdirSync(out)).toEqual([]);
        expect(await command()).toBe(0);
        // What this start did not write stays.
        out = join(root, "runs/two");
        const planted = (of: Start) => {
            for (const name of ["of another", "records/of another"])
                writeFileSync(join(out, name), "");
            return start(of);
        };
        expect(await command([], { start: planted })).toBe(3);
        const left = readdirSync(out, { recursive: true }).sort();
        expect(left).toEqual(["of another", "records", "records/of another"]);
    });

    it("ends in one line where the first scoring does not come to its end, and takes it for no broken arm", async () => {
        const start = (of: Start) => {
            planting(of);
            throw new Error("an invented fault");
        };
        expect(await command([], { start })).toBe(1);
        expect(heard).toEqual(["eval:compare: an invented fault"]);
        expect([started.length, existsSync(join(out, "broken-arm.txt"))]).toEqual([1, false]);
    });

    it("leaves nothing of the first scoring for an arm to find", async () => {
        const start = (of: Start) => {
            if (isScoring(of)) {
                writeFileSync(of.argv.at(-1) as string, '{"invented":"scores"}');
            }
            return planting(of);
        };
        let found: unknown;
        const live = async ({ onManifest }: Comparison) => {
            mkdirSync(join(out, "records"), { recursive: true });
            writeFileSync(join(out, "records/manifest.json"), "{}");
            onManifest?.();
            found = { started: started.length, left: readdirSync(out) };
            return [];
        };
        expect(await command([], { start, live })).toBe(0);
        expect(found).toEqual({ started: 1, left: ["records"] });
    });

    /** A driver whose first arm breaks behind what `then` does. */
    const breaking = (then: () => void) => async (of: Comparison) => {
        mkdirSync(join(out, "records"), { recursive: true });
        writeFileSync(join(out, "records/manifest.json"), "{}");
        of.onManifest?.();
        then();
        throw new Error("an invented end");
    };

    it("starts the scoring alone behind a broken arm, looks for no change, and says the arm last where the scorer refuses", async () => {
        const release = ["--release-fixture", given.fixture];
        const more = [...ofRecord(), ...release, "--release-pi-plugin", releasePlugin()];
        const start = (of: Start) =>
            planting(of) || (of.argv.at(-1) === join(out, "scores.json") ? 2 : 0);
        for (const change of [
            () => writeFileSync(given.program, "Another program."),
            () => writeFileSync(join(given.repo, "an edit"), ""),
        ]) {
            out = join(root, `runs/${started.length}`);
            [started, heard.length] = [[], 0];
            expect(await command(more, { live: breaking(change), start })).toBe(2);
            expect(started.map(({ argv }) => argv[1])).toEqual(["compare-score", "compare-score"]);
            expect(heard).toEqual(["eval:compare: an invented end"]);
            expect(console.error).toHaveBeenLastCalledWith("eval:compare: an invented end");
        }
    });

    it.each([
        "broken-arm.txt",
        "fault-cases.tsv",
    ])("says the arm last and starts no step where a file of a broken run cannot be written: %s", async (name) => {
        const live = breaking(() => writeFileSync(join(out, name), "Of another run."));
        expect(await command([], { live })).toBe(1);
        expect(heard).toEqual([expect.stringContaining(name), "eval:compare: an invented end"]);
        expect(started.length).toBe(1);
        expect(readFileSync(join(out, name), "utf8")).toBe("Of another run.");
        // A whole run ends at its registry too, and does not write the other file.
        out = join(root, "runs/two");
        const whole = async () => {
            mkdirSync(out, { recursive: true });
            writeFileSync(join(out, name), "");
            return [];
        };
        expect(await command([], { live: whole })).toBe(name === "fault-cases.tsv" ? 1 : 0);
    });

    it("starts and writes nothing where the driver throws ahead of its own manifest", async () => {
        // The directory is another run's by then, with a manifest in it.
        const live = async () => {
            mkdirSync(join(out, "records"), { recursive: true });
            writeFileSync(join(out, "records/manifest.json"), "{}");
            throw new Error("an invented claim");
        };
        expect(await command([], { live })).toBe(1);
        expect(heard).toEqual(["eval:compare: an invented claim"]);
        expect(started).toEqual([]);
        expect(readdirSync(out)).toEqual(["records"]);
        expect(readdirSync(join(out, "records"))).toEqual(["manifest.json"]);
        out = join(root, "runs/two");
        expect(await command([], { live: () => Promise.reject(undefined) })).toBe(1);
        expect(heard.at(-1)).toBe("eval:compare: undefined");
    });

    it("takes a directory once", async () => {
        expect(await command()).toBe(0);
        const record = readFileSync(join(out, "records/outside-aged-keyed.jsonl"), "utf8");
        started = [];
        expect(await command()).toBe(1);
        expect(heard.at(-1)).toContain("an earlier run");
        expect(started).toEqual([]);
        expect(readFileSync(join(out, "records/outside-aged-keyed.jsonl"), "utf8")).toBe(record);
    });

    it("ends the run at an arm whose record's name is taken, and leaves what stands there", async () => {
        const taken = join(out, "records/outside-fresh-none.jsonl");
        // The first scoring starts behind the manifest, where the directory of the records stands.
        const start = (of: Start) => {
            if (started.length === 0) writeFileSync(taken, "Of another run.");
            return planting(of);
        };
        expect(await command([], { start })).toBe(1);
        expect(heard).toEqual([expect.stringContaining(taken)]);
        expect(readFileSync(taken, "utf8")).toBe("Of another run.");
        expect(readdirSync(join(out, "records")).length).toBe(2);
    });

    it("refuses a directory that is taken, a fixture that does not run and a place that is no checkout, ahead of its request", async () => {
        const refused = async (named: string, more: string[], change: Partial<Given> = {}) => {
            heard.length = 0;
            expect(await command(more, change)).toBe(1);
            expect(heard.join()).toContain(named);
            expect({ asked, started }).toEqual({ asked: 0, started: [] });
        };
        await refused("is not read as a checkout", [], { repo: join(root, "bin") });
        chmodSync(given.fixture, 0o644);
        await refused("is not an executable file", []);
        chmodSync(given.fixture, 0o755);
        mkdirSync(out, { recursive: true });
        writeFileSync(join(out, "of another"), "");
        await refused("an earlier run", []);
        expect(readdirSync(out)).toEqual(["of another"]);
    });

    it("reads its own checkout, whatever repository the environment names", async () => {
        const other = join(root, "other");
        mkdirSync(other);
        const second = inventedArguments(other);
        second.git("commit", "--quiet", "--allow-empty", "-m", "Another commit");
        const own = given.git("rev-parse", "HEAD");
        const names = { GIT_DIR: join(second.repo, ".git"), GIT_WORK_TREE: second.repo };
        Object.assign(process.env, names);
        try {
            expect(await command()).toBe(0);
            writeFileSync(join(given.repo, "a new file"), "");
            heard.length = 0;
            out = join(root, "runs/two");
            expect(await command(ofRecord())).toBe(1);
        } finally {
            for (const name of Object.keys(names)) delete process.env[name];
        }
        const manifest = readFileSync(join(root, "runs/one/records/manifest.json"), "utf8");
        expect(JSON.parse(manifest).checkout).toEqual({ commit: own, clean: true });
        expect(heard.join()).toContain("`git status` shows changes");
    });

    it("takes the name of a harness file as it is written and as no pattern", async () => {
        // The name of the ignored file would match the tracked one's.
        const ignored = join(given.repo, "outsid[e].json");
        writeFileSync(join(given.repo, ".git/info/exclude"), "outsid\\[e\\].json\n");
        writeFileSync(ignored, readFileSync(given.files.harness));
        given.argv[1] = ignored;
        expect(await command(ofRecord())).toBe(1);
        expect(heard.join()).toContain(`${ignored} is not tracked`);
        expectUntouched();
    });

    it("refuses a harness whose name another binary of the manifest has", async () => {
        const file = JSON.parse(readFileSync(given.files.harness, "utf8"));
        writeFileSync(given.files.harness, JSON.stringify({ ...file, name: "bun" }));
        const inputs = JSON.parse(readFileSync(given.files.inputs, "utf8"));
        inputs.permissions.tools.bun = inputs.permissions.tools.outside;
        writeFileSync(given.files.inputs, JSON.stringify(inputs));
        expect(await command()).toBe(1);
        expect(heard).toEqual(["eval:compare: two binaries of the run are named bun"]);
        expectUntouched();
    });

    it("starts the scorer that it hashed, where its path is the caller's own", async () => {
        const near = relative(process.cwd(), runner);
        expect(await command([], { runner: async () => near })).toBe(0);
        const own = started.filter(({ argv }) => argv[1]?.startsWith("compare-"));
        expect(own.map(({ argv }) => argv[0])).toEqual([runner, runner, runner]);
    });

    it("goes by the files and the directory that it checked, where a link to one changes during the run", async () => {
        const link = join(root, "link.json");
        const place = join(root, "place");
        const [first = "", second = ""] = ["first", "second"].map((name) => join(root, name));
        for (const dir of [first, second]) mkdirSync(dir);
        symlinkSync(given.files.labels, link);
        symlinkSync(first, place);
        given.argv[given.argv.indexOf("--labels") + 1] = link;
        const real = join(first, "run");
        out = join(place, "run");
        const upstream: Upstream = (command, sent) => {
            if (asked === 1)
                for (const [path, to] of [
                    [link, given.files.workflow],
                    [place, second],
                ] as const) {
                    rmSync(path);
                    symlinkSync(to, path);
                }
            return counted(command, sent);
        };
        const start = (of: Start) => {
            // What the steps leave stands in the directory that they are given.
            out = real;
            return planting(of);
        };
        expect(await command([], { upstream, start })).toBe(0);
        const scorings = started.filter(isScoring);
        expect(scorings.length).toBe(2);
        for (const { argv } of scorings) {
            expect(argv).toContain(given.files.labels);
            expect(argv).toContain(join(real, "records"));
        }
        expect(readdirSync(real)).toContain("fault-cases.tsv");
        expect(readdirSync(second)).toEqual([]);
    });

    it("goes on to the report where a record of the isolation target was cut short", async () => {
        const start = (of: Start) => {
            const status = planting(of);
            if (of.env?.PORTABLE_ISOLATION_DAEMON === "build")
                writeFileSync(join(out, "isolation/case-3-build.json"), "{");
            return status;
        };
        expect(await command([], { start })).toBe(1);
        expect(heard).toEqual([
            "the isolation set is not whole, case-3-build.json: the record: it is not read as one",
        ]);
        const steps = started.map(({ argv }) => argv[1]).join(" ");
        expect(steps).toBe("compare-score +1.98 compare-score compare-report");
    });

    /**
     * Runs the command in a process of its own, with `more` in its environment and no credentials or profile of the
     * host's. Bun colors what a process says under the caller's `FORCE_COLOR`, also into a pipe.
     */
    const inProcess = (more: Record<string, string>) => {
        const own = Object.entries(process.env).filter(([name]) => !name.startsWith("AWS_"));
        const none = {
            AWS_CONFIG_FILE: "/dev/null",
            AWS_SHARED_CREDENTIALS_FILE: "/dev/null",
            AWS_EC2_METADATA_DISABLED: "true",
            FORCE_COLOR: "0",
        };
        const env = { ...Object.fromEntries(own), ...none, ...more };
        const words = [join(import.meta.dir, "eval-compare.ts"), ...given.argv, "--out", out];
        const run = spawnSync(process.execPath, words, { env, encoding: "utf8", timeout: 60_000 });
        return [run.status, run.stderr];
    };

    // The script itself asks this host what it is, and starts nothing on another than Linux x64 gnu.
    const here = it.skipIf(!checkPlatform().ok);

    here(
        "builds the scorer that it runs, and ends where that build fails",
        () => {
            writeFileSync(join(root, "bin/cargo"), "#!/bin/sh\necho $@ >&2\nexit 1\n", {
                mode: 0o755,
            });
            const PATH = `${join(root, "bin")}:${process.env.PATH}`;
            const [status, said] = inProcess({ PATH, EIDNARA_E2E_EVAL_RUNNER_BIN: "" });
            expect(status).toBe(1);
            expect(said).toMatch(
                /^eval:compare: eval_runner example build failed build .*eval_runner/,
            );
            expectUntouched();
        },
        90_000,
    );

    here(
        "ends at the deadline of its request, also where the credentials never come",
        () => {
            // The program that the profile names for them writes down who it is and does not end.
            const [program, pid, config] = ["credentials", "pid", "config"].map((of) =>
                join(root, of),
            );
            writeFileSync(program, `#!/bin/sh\necho $$ > ${pid}\nexec sleep 300\n`, {
                mode: 0o755,
            });
            writeFileSync(
                config,
                `[default]\nregion = us-west-2\ncredential_process = ${program}\n`,
            );
            writeFileSync(given.files.inputs, JSON.stringify(inventedInputs(2000)));
            const asked = { AWS_CONFIG_FILE: config, EIDNARA_E2E_EVAL_RUNNER_BIN: given.program };
            const ended = inProcess(asked);
            // The command may end ahead of the program's first line, and a file that is made holds no number yet.
            // Where no number comes within five seconds of the command's end, the test ends no program.
            let child = 0;
            for (let waited = 0; !(child > 0) && waited < 5_000; waited += 50) {
                child = existsSync(pid) ? Number(readFileSync(pid, "utf8")) : 0;
                if (!(child > 0)) Bun.sleepSync(50);
            }
            if (child > 0) process.kill(child, "SIGKILL");
            expect(ended).toEqual([1, "eval:compare: the call timed out after 2000 ms\n"]);
            expectUntouched();
        },
        90_000,
    );

    it("answers --help with each flag, and --plan with the run's size, and starts nothing", async () => {
        expect(await main(["--help"])).toBe(0);
        const listed = [...heard.join("\n").matchAll(/^ {2}--(\S+) </gm)].map(([, name]) => name);
        expect(listed).toEqual(Object.keys(COMPARE_FLAGS));
        heard.length = 0;
        const none = () => {
            throw new Error("a plan starts nothing");
        };
        const change = { start: none, live: none, isSandboxed: none, platform: none, runner: none };
        const { projects, ...rest } = WORKFLOW;
        const sessions = [[turn("Hello."), turn("Go on.")], ...PROJECT.sessions];
        const workflow = { ...rest, projects: { ...projects, aged: { ...PROJECT, sessions } } };
        writeFileSync(given.files.workflow, JSON.stringify(workflow));
        expect(await command(["--plan", ...ofRecord()], change)).toBe(0);
        // By hand from the invented workflow: a session of one turn, then one of a turn and the task; the aged project
        // has one of two turns ahead of them.
        expect(heard.join("\n").split("\n")).toEqual([
            "cell outside, fresh: none, keyed",
            "cell outside, aged: none, keyed",
            "fresh: 2 sessions, 3 turns an arm, 1 of them probes",
            "aged: 3 sessions, 5 turns an arm, 1 of them probes",
        ]);
        expectUntouched();
    });

    it("says in the plan of a means that the harness cannot be given that it is not offered", async () => {
        given.argv.splice(given.argv.indexOf("--means"), 2);
        const all = ["--means", "none,keyed,eidnara,eidnara_off"];
        expect(await command([...all, "--plan"])).toBe(0);
        const lacking = "none, keyed; not offered: eidnara, eidnara_off";
        expect(heard.join("\n")).toStartWith(
            `cell outside, fresh: ${lacking}\ncell outside, aged: ${lacking}\nfresh: 2 sessions`,
        );
        // Without the flag a run lives these four, and a means with a changed default only where it is named.
        heard.length = 0;
        expect(await command(["--plan"])).toBe(0);
        expect(heard.join("\n")).toStartWith(`cell outside, fresh: ${lacking}\n`);
        // The plan names the means in the order in which the run lives them.
        heard.length = 0;
        expect(await command([...all, "--plan", "--order", "turned"])).toBe(0);
        expect(heard.join("\n")).toStartWith("cell outside, fresh: keyed, none; not offered:");
        heard.length = 0;
        // A harness with Eidnara's tools is offered the means where the run has a program to serve them.
        const file = JSON.parse(readFileSync(given.files.harness, "utf8"));
        const byTools = { ...file, memory: ["none", "keyed", "eidnara"], eidnara: "tools" };
        writeFileSync(given.files.harness, JSON.stringify(byTools));
        const inputs = inventedInputs(120_000);
        (inputs.permissions.tools.outside as object as { eidnara: string[] }).eidnara = ["bash"];
        writeFileSync(given.files.inputs, JSON.stringify(inputs));
        heard.length = 0;
        const payload = ["--payload-manifest", given.files.payload];
        expect(await command([...all, "--plan", ...payload])).toBe(0);
        expect(heard.join("\n")).toStartWith(
            "cell outside, fresh: none, keyed, eidnara; not offered: eidnara_off\n",
        );
        expectUntouched();
    });

    it("refuses a plan in the run's own line where the run refuses its harness or its inputs", async () => {
        const none = () => {
            throw new Error("a plan starts nothing");
        };
        const change = { start: none, live: none, isSandboxed: none, platform: none, runner: none };
        given.argv.splice(given.argv.indexOf("--means"), 2);
        // A plan that prints the cells of means which no run lives passes every other test. A harness that reaches Eidnara
        // by the tool mode is given none where the run names no payload.
        const file = JSON.parse(readFileSync(given.files.harness, "utf8"));
        const byTools = { ...file, memory: ["none", "eidnara"], eidnara: "tools" };
        const tools = { outside: { none: ["bash"], eidnara: ["bash"] } };
        const inputs = { ...inventedInputs(120_000), permissions: { tools } };
        writeFileSync(given.files.inputs, JSON.stringify(inputs));
        // The first line is the driver's, which `compare.test.ts` holds. A run with a means of Eidnara asks this host for
        // the shared-memory addon ahead of it, so the run stands beside the plan in the second case alone.
        const cases: [object, string, string, string[][]][] = [
            [byTools, "none,eidnara", "the harness outside is given no tool mode", [["--plan"]]],
            [file, "keyed", "the inputs state no tools of outside with keyed", [[], ["--plan"]]],
        ];
        for (const [harness, means, line, ways] of cases) {
            writeFileSync(given.files.harness, JSON.stringify(harness));
            for (const more of ways) {
                heard.length = 0;
                const stood = more.length > 0 ? change : {};
                expect(await command(["--means", means, ...more], stood)).toBe(1);
                expect(heard).toEqual([expect.stringContaining(`eval:compare: ${line}`)]);
                expectUntouched();
            }
        }
    });

    it("refuses arguments and inputs that name no run, ahead of its claim", async () => {
        const inputs = JSON.parse(readFileSync(given.files.inputs, "utf8"));
        const refused = async (named: string, more: string[]) => {
            heard.length = 0;
            expect(await command(more)).toBe(1);
            expect(heard.length).toBe(1);
            expect(heard[0]).toStartWith("eval:compare: ");
            expect(heard[0]).toContain(named);
            expectUntouched();
        };
        await refused('--kind "held-out"; accepted: development, held_out', ["--kind", "held-out"]);
        await refused("--contract-version", ["--host-revision", "invented"]);
        await refused("--release-pi-plugin go together", ["--release-fixture", given.program]);
        given.argv.splice(given.argv.indexOf("--means"), 2);
        const labels = given.argv.splice(given.argv.indexOf("--labels"), 2);
        await refused("--labels has to be given", []);
        given.argv.push(...labels);
        await refused('--means "keyd"; accepted: none, keyed, eidnara, eidnara_off', [
            "--means",
            "none,keyd",
        ]);
        await refused("whole number", ["--host-revision", "invented", "--contract-version", "2a"]);
        await refused("unexpected arguments: --bogus", ["--bogus"]);
        await refused("unexpected arguments: stray", ["stray"]);
        // A name that every object inherits is no flag.
        await refused("unexpected arguments: --constructor", ["--constructor"]);
        await refused("unexpected arguments: --plan=true", ["--plan=true"]);
        await refused("--kind needs a value", ["--kind", ""]);
        await refused("--kind needs a value", ["--kind"]);
        await refused("is no payload manifest", ["--payload-manifest", given.files.labels]);
        // The schema alone is no payload: what the daemon starts from it stands beside it.
        const bare = join(root, "bare");
        mkdirSync(bare);
        writeFileSync(join(bare, "payload-manifest.json"), readFileSync(given.files.payload));
        await refused("is no payload manifest", [
            "--payload-manifest",
            join(bare, "payload-manifest.json"),
        ]);
        await refused("--kind needs a value", ["--kind", "--plan"]);
        await refused("--kind given twice", ["--kind", "held_out", "--kind", "held_out"]);
        await refused("is absent", ["--thresholds", join(root, "absent.json")]);
        // The scorer opens both files ahead of the first arm, behind the builds, so one that is no file or is not read is refused here.
        await refused(`${root} is no file`, ["--thresholds", root]);
        chmodSync(given.files.labels, 0o000);
        if (process.getuid?.() !== 0) await refused("permission denied", []);
        chmodSync(given.files.labels, 0o644);
        // The driver makes the run's directory behind the builds: a place that takes none is refused here.
        const first = out;
        out = join(given.files.labels, "run");
        await refused("not a directory", []);
        mkdirSync(join(root, "closed"), { mode: 0o500 });
        out = join(root, "closed/deep/run");
        if (process.getuid?.() !== 0) await refused("permission denied", []);
        out = first;
        const { budget: _, ...short } = inputs;
        writeFileSync(given.files.inputs, "{");
        await refused(given.files.inputs, []);
        writeFileSync(given.files.inputs, JSON.stringify(short));
        await refused("inputs file: $.budget is absent", []);
        writeFileSync(
            given.files.inputs,
            JSON.stringify({ ...inputs, time: { ...inputs.time, pace_ms: -1 } }),
        );
        await refused("inputs file: $.time.pace_ms is not a count", []);
        // The scorer reads a budget in 32 bits.
        const wide = { ...inputs, budget: { ...inputs.budget, max_tool_calls: 2 ** 32 } };
        writeFileSync(given.files.inputs, JSON.stringify(wide));
        await refused("inputs file: $.budget.max_tool_calls is not a count", []);
        // A timer holds 2^31 - 1 ms, and an arm waits up to twice a deadline and six minutes.
        for (const name of ["history_deadline_ms", "task_deadline_ms"]) {
            const long = { ...inputs, time: { ...inputs.time, [name]: 1_073_561_824 } };
            writeFileSync(given.files.inputs, JSON.stringify(long));
            await refused(`inputs file: $.time.${name} is over 1073561823 ms`, []);
        }
        const tools = { outside: { none: "bash" } };
        writeFileSync(given.files.inputs, JSON.stringify({ ...inputs, permissions: { tools } }));
        await refused("inputs file: $.permissions.tools.outside.none is not a list", []);
        // So is what only a later step would open: a release that is no program or is not read, a release's plugin that
        // was not built, and a scorer to take.
        const release = join(root, "release");
        const ofRelease = ["--release-pi-plugin", root, "--release-fixture", release];
        writeFileSync(given.files.inputs, JSON.stringify(inputs));
        await refused(`${root}/dist/index.js is absent`, ofRelease);
        mkdirSync(join(root, "dist"));
        writeFileSync(join(root, "dist/index.js"), "An invented build.");
        await refused("release is not an executable file", ofRelease);
        writeFileSync(release, "An invented release.", { mode: 0o300 });
        // Root reads it all the same.
        if (process.getuid?.() !== 0) await refused("permission denied", ofRelease);
        process.env.EIDNARA_E2E_EVAL_RUNNER_BIN = given.files.labels;
        await refused("EIDNARA_E2E_EVAL_RUNNER_BIN=", []);
        process.env.EIDNARA_E2E_EVAL_RUNNER_BIN = release;
        if (process.getuid?.() !== 0) await refused(`permission denied, access '${release}'`, []);
        delete process.env.EIDNARA_E2E_EVAL_RUNNER_BIN;
        // What the driver refuses is refused here too, ahead of the builds.
        writeFileSync(given.files.inputs, JSON.stringify(inputs));
        await refused("outside runs none of the means", ["--means", "eidnara"]);
        const permissions = { tools: { outside: { none: ["bash"] } } };
        writeFileSync(given.files.inputs, JSON.stringify({ ...inputs, permissions }));
        await refused("the inputs state no tools of outside with keyed", ["--means", "keyed"]);
        given.argv[1] = [given.files.harness, given.files.harness].join();
        await refused("not one or more of distinct names", ["--means", "none"]);
    });
});
