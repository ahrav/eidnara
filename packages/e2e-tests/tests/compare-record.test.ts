/**
 * The command `eval:compare` from its arguments to a run's whole directory, scored and reported by `eval_runner`. The
 * harness is a program that this test writes, with its file, in a checkout of the test's own; the workflow, the labels,
 * the isolation target's records and every figure are invented. No model call leaves the loopback and no credential is
 * set. An arm with Eidnara stands here for its daemon's command line alone: no daemon of this build runs.
 */
import { afterAll, beforeAll, describe, expect, it, spyOn } from "bun:test";
import {
    chmodSync,
    mkdtempSync,
    readdirSync,
    readFileSync,
    realpathSync,
    rmSync,
    writeFileSync,
} from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { main } from "../scripts/eval-compare";
import { type ArmContext, armRoot, makeArm } from "../src/ab-eval/arms";
import { armOf, livedRun } from "../src/ab-eval/compare";
import { readHarness } from "../src/ab-eval/harness-file";
import {
    inventedArguments,
    inventedFile,
    model,
    withoutNamespaces,
} from "../src/ab-eval/invented-harness";
import type { Start } from "../src/ab-eval/isolation-run";
import { detectHarnessRuntimeSources } from "../src/bedrock-peer/harness-runtime";
import { EVAL_RUNNER } from "../src/rust-runner/daemon-examples";
import { buildDaemonExample } from "../src/rust-runner/hermetic-host";
import { rustPrereqs } from "../src/rust-scenario-support";

const WINDOW_MS = 600_000;
const sources = detectHarnessRuntimeSources();

describe.skipIf(!rustPrereqs.ok)("one command makes a run's directory", () => {
    let root = "";
    let given: ReturnType<typeof inventedArguments>;

    beforeAll(async () => {
        root = realpathSync(mkdtempSync(join(tmpdir(), "compare-record-")));
        given = inventedArguments(root);
        await buildDaemonExample(EVAL_RUNNER);
    }, WINDOW_MS);
    afterAll(() => rmSync(root, { recursive: true, force: true }));

    /** A run of the command over the test's checkout. */
    interface Asked {
        more?: string[];
        /** Leaves the isolation target's records of one daemon. */
        plant?: (records: string, daemon: string) => void;
        /** Changes the run's directory ahead of the scoring step. */
        change?: (out: string) => void;
    }

    /** Runs the command into `name`. The steps that score and report are `eval_runner`'s own. */
    async function run(name: string, { more = [], plant = planted, change }: Asked = {}) {
        const out = join(root, name);
        const printed: string[] = [];
        const heard: string[] = [];
        const start = ({ argv, env = {} }: Start): number => {
            if (argv[0] === "cargo") {
                plant(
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
        try {
            const status = await main([...given.argv, "--out", out, ...more], {
                ...{ repo, start, platform },
                isSandboxed: () => true,
                upstream: model,
            });
            return { status, out, printed, heard };
        } finally {
            for (const spy of spies) spy.mockRestore();
        }
    }

    const record = (records: string, number: number, daemon: string, probes: object) =>
        writeFileSync(
            join(records, `case-${number}-${daemon}.json`),
            JSON.stringify({ case: number, daemon, probes }),
        );
    const NOT_RUN = { not_run: "an invented reason" };
    /** Six cases, of which the first has a probe that the real build did not run and the fixture daemon registered. */
    const planted = (records: string, daemon: string) => {
        if (daemon === "fixture")
            return record(records, 1, daemon, {
                "1.1": "same",
                "1.8": { registered: "duplicate_effect" },
            });
        for (let number = 2; number <= 6; number++)
            record(records, number, daemon, { [`${number}.1`]: "same" });
        record(records, 1, daemon, { "1.1": "same", "1.8": NOT_RUN });
    };

    it(
        "leaves the manifest, the records, the case records, the registry's copy, the scores and the report",
        async () => {
            const { status, out, heard, printed } = await run("whole");
            expect({ status, heard, printed: printed.length }, printed.join()).toEqual({
                status: 0,
                heard: [],
                printed: 2,
            });
            const names = ["fresh", "aged"].flatMap((age) =>
                ["none", "keyed"].map((means) => `outside-${age}-${means}.jsonl`),
            );
            expect(readdirSync(join(out, "records")).sort()).toEqual(
                [...names, "manifest.json"].sort(),
            );
            expect(readdirSync(join(out, "isolation")).length).toBe(7);
            expect(readFileSync(join(out, "fault-cases.tsv"), "utf8")).toBe(
                readFileSync(join(given.repo, "crates/eval-core/fault-cases.tsv"), "utf8"),
            );
            // The harness alone sees nothing of the earlier session; the keyed log returns its value.
            const { scores } = JSON.parse(readFileSync(join(out, "scores.json"), "utf8"));
            const shares = scores.map(({ age, means, correctness: of }: any) =>
                [age, means, of.numerator, of.denominator].join(),
            );
            expect(shares.sort()).toEqual([
                "aged,keyed,1,1",
                "aged,none,0,1",
                "fresh,keyed,1,1",
                "fresh,none,0,1",
            ]);
            // A trial has no gate's object.
            expect(readdirSync(join(out, "report"))).toEqual(["report.md"]);
            expect(readFileSync(join(out, "report/report.md"), "utf8")).toContain("outside");
        },
        WINDOW_MS,
    );

    /** The arguments of a run of record. No arm of this harness starts a daemon, so no payload is read. */
    const ofRecord = () => ["--kind", "held_out", "--payload-manifest", given.files.labels];

    it(
        "leaves the gate's object of a run of record, and none where an input is absent or a case is short",
        async () => {
            await withoutNamespaces(root, async () => {
                const { status, out, heard } = await run("record", { more: ofRecord() });
                expect({ status, heard }).toEqual({ status: 0, heard: [] });
                const gate = JSON.parse(readFileSync(join(out, "report/gate.json"), "utf8"));
                expect(gate).toMatchObject({
                    kind: "held-out",
                    combinations: [{ harness: "outside", workflow: "invented-workflow" }],
                    unauthorized_disclosures: 0,
                    prohibited_retention: 0,
                    duplicate_effects: 1,
                });
                expect(gate.cases.length).toBe(6);
                const lacking: [string, string, Asked["plant"]][] = [
                    ["absent", "", () => {}],
                    // Only the fixture daemon's records stand, a whole set of them.
                    [
                        "fixture",
                        "",
                        (records) => {
                            for (let number = 1; number <= 6; number++)
                                record(records, number, "fixture", { [`${number}.1`]: "same" });
                        },
                    ],
                    [
                        "short",
                        "1.8",
                        (records, daemon) => {
                            if (daemon === "build") planted(records, daemon);
                        },
                    ],
                ];
                for (const [name, named, plant] of lacking) {
                    const none = await run(name, { more: ofRecord(), plant });
                    expect({ name, status: none.status, heard: none.heard }).toEqual({
                        name,
                        status: 1,
                        heard: ["the run has no gate object"],
                    });
                    expect(readdirSync(join(none.out, "report"))).toEqual(["report.md"]);
                    const { no_gate } = JSON.parse(none.printed[1] ?? "");
                    expect(JSON.stringify(no_gate)).toContain(named);
                }
            });
        },
        WINDOW_MS,
    );

    it(
        "ends with the scoring step's line and status where two records of a cell differ in a fixed input",
        async () => {
            const differing = (out: string) => {
                const record = join(out, "records/outside-aged-keyed.jsonl");
                const [head = "", ...rows] = readFileSync(record, "utf8").split("\n");
                const other = JSON.parse(head);
                other.fixed.evidence.digest = "f".repeat(64);
                writeFileSync(record, [JSON.stringify(other), ...rows].join("\n"));
            };
            const { status, out, printed } = await run("differing", { change: differing });
            expect(status).toBe(2);
            expect(printed.length).toBe(1);
            expect(printed[0]).toStartWith("eval_runner: ");
            expect(printed[0]).toContain("evidence");
            expect(readdirSync(out)).not.toContain("report");
            expect(readdirSync(out)).not.toContain("scores.json");
        },
        WINDOW_MS,
    );

    it(
        "keeps the results outside every arm's root, and ends where a link stands in a keyed arm's file",
        async () => {
            const whole = join(root, "whole");
            for (const arm of readdirSync(join(whole, "arms")))
                expect(readdirSync(join(whole, "arms", arm))).not.toContain("results");
            expect(readdirSync(join(whole, "results")).length).toBe(4);
            const { env } = inventedFile(given.program).command;
            const linking = { env: { ...env, INVENTED_MODE: "link" } };
            writeFileSync(
                given.files.harness,
                JSON.stringify(inventedFile(given.program, linking)),
            );
            const { status, out, heard, printed } = await run("linked");
            expect({ status, printed }).toEqual({ status: 1, printed: [] });
            expect(heard.length).toBe(1);
            expect(heard[0]).toContain("outside-fresh-keyed");
            expect(heard[0]).toContain("calls.jsonl");
            // The program that the link named was not taken for the calls.
            expect(readdirSync(join(out, "records"))).not.toContain("outside-fresh-keyed.jsonl");
        },
        WINDOW_MS,
    );
});

describe.skipIf(!sources.ok)("the daemon of an arm with Eidnara", () => {
    it(
        "is started with the route's two flags where the run has a payload's manifest, and its record names the route",
        async () => {
            const root = realpathSync(mkdtempSync(join(tmpdir(), "route-")));
            try {
                // In the daemon's place stands a program that writes its command line down and ends.
                const fixtureBin = join(root, "fixture");
                const line = join(root, "line");
                writeFileSync(fixtureBin, `#!/bin/sh\nprintf '%s\\n' "$@" > ${line}\nexit 1\n`);
                chmodSync(fixtureBin, 0o755);
                const pi = readHarness(join(import.meta.dir, "../harnesses/pi.json"));
                const started = async (name: string, productionSearchManifest?: string) => {
                    const ctx: ArmContext = {
                        root: armRoot(root, name),
                        resultsDir: root,
                        workdir: root,
                        sandboxDir: "",
                        enforceWindow: false,
                        onCall: () => undefined,
                        fixtureBin,
                        productionSearchManifest,
                        upstream: model,
                    };
                    const arm = makeArm(armOf(pi, "eidnara", name), ctx);
                    await expect(arm.start()).rejects.toThrow();
                    await arm.stop();
                    const told = { searchAdmission: null, fusedSearches: [], workTurns: [] };
                    const words = readFileSync(line, "utf8").trim().split("\n");
                    return { words, route: livedRun(arm, { storedCount: 0, told }).search_route };
                };
                const manifest = join(root, "payload-manifest.json");
                const production = await started("p", manifest);
                expect(production.words.slice(-4)).toEqual([
                    "--query-route",
                    "production",
                    "--local-embeddings-manifest",
                    manifest,
                ]);
                expect(production.route).toBe("production");
                const scan = await started("s");
                expect(scan.words).not.toContain("--query-route");
                expect(scan.words).not.toContain("--local-embeddings-manifest");
                expect(scan.route).toBe("fixture_scan");
            } finally {
                rmSync(root, { recursive: true, force: true });
            }
        },
        WINDOW_MS,
    );
});
