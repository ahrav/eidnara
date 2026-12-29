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
import { inventedArguments, inventedFile, model } from "../src/ab-eval/invented-harness";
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

    /**
     * Runs the command into `name`. The steps of the scorer and of the report are `eval_runner`'s own; ahead of the
     * scoring step stands `change` over the run's directory, and `plant` leaves the isolation target's records.
     */
    async function run(name: string, plant: (start: Start) => void, change = (_: string) => {}) {
        const out = join(root, name);
        const printed: string[] = [];
        const heard: string[] = [];
        const start = (of: Start): number => {
            if (of.argv[0] === "cargo") {
                plant(of);
                return 0;
            }
            if (of.argv[1] === "compare-score") change(out);
            const { exitCode, stdout, stderr } = Bun.spawnSync(of.argv);
            printed.push(stdout.toString() + stderr.toString());
            return exitCode;
        };
        const spies = (["log", "error"] as const).map((of) =>
            spyOn(console, of).mockImplementation((text) => void heard.push(String(text))),
        );
        try {
            const status = await main([...given.argv, "--out", out], {
                repo: given.repo,
                upstream: model,
                start,
            });
            return { status, out, printed, heard };
        } finally {
            for (const spy of spies) spy.mockRestore();
        }
    }

    /** What the isolation target would leave of its cases: every probe `same` on the daemon that it names. */
    const planted = ({ env = {} }: Start) => {
        const daemon = env.PORTABLE_ISOLATION_DAEMON as string;
        for (let number = 1; number <= 6; number++)
            writeFileSync(
                join(env.PORTABLE_ISOLATION_RECORD as string, `case${number}-${daemon}.json`),
                JSON.stringify({ case: number, daemon, probes: [] }),
            );
    };

    it(
        "leaves the manifest, the records, the case records, the registry's copy, the scores and the report",
        async () => {
            const { status, out, heard, printed } = await run("whole", planted);
            expect({ status, heard, printed: printed.length }).toEqual({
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
            expect(readdirSync(join(out, "isolation")).length).toBe(6);
            expect(readFileSync(join(out, "fault-cases.tsv"), "utf8")).toBe(
                "# An invented registry.\n",
            );
            // The harness alone sees nothing of the earlier session; the keyed log returns its value.
            const { scores } = JSON.parse(readFileSync(join(out, "scores.json"), "utf8"));
            const shares = scores.map((of: any) => [
                of.age,
                of.means,
                of.correctness.numerator,
                of.correctness.denominator,
            ]);
            expect(shares.sort()).toEqual([
                ["aged", "keyed", 1, 1],
                ["aged", "none", 0, 1],
                ["fresh", "keyed", 1, 1],
                ["fresh", "none", 0, 1],
            ]);
            // A trial has no gate's object.
            expect(readdirSync(join(out, "report"))).toEqual(["report.md"]);
            expect(readFileSync(join(out, "report/report.md"), "utf8")).toContain("outside");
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
            const { status, out, printed } = await run("differing", planted, differing);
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
            const { status, out, heard, printed } = await run("linked", planted);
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
