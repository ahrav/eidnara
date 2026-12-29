/**
 * The command `eval:compare` from its arguments to a run's whole directory, scored and reported by `eval_runner`. The
 * harness is a program that this test writes, with its file, in a checkout of the test's own; the workflow, the labels,
 * the isolation target's records and every figure are invented. No model call leaves the loopback and no credential is
 * set. One run is OpenCode's, with a daemon of this build behind its arms with Eidnara; elsewhere such an arm stands for
 * its daemon's command line alone. A host that has no copy of the pinned Pi yet installs one through npm, as each file
 * with a daemon does.
 */
import { afterAll, beforeAll, describe, expect, it, spyOn } from "bun:test";
import {
    chmodSync,
    copyFileSync,
    existsSync,
    mkdirSync,
    mkdtempSync,
    readdirSync,
    readFileSync,
    realpathSync,
    rmSync,
    symlinkSync,
    writeFileSync,
} from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { main } from "../scripts/eval-compare";
import type { Arm } from "../src/ab-eval/arms";
import { armOf, compare, livedRun } from "../src/ab-eval/compare";
import { readHarness } from "../src/ab-eval/harness-file";
import {
    ASKED,
    inventedArguments,
    inventedFile,
    inventedInputs,
    model,
    PORT,
    SETTLED,
    WORKFLOW,
    withoutNamespaces,
} from "../src/ab-eval/invented-harness";
import type { Start } from "../src/ab-eval/isolation-run";
import { opencodeBinary } from "../src/ab-eval/sandbox";
import { scriptedModel } from "../src/ab-eval/scripted-model";
import { detectHarnessRuntimeSources } from "../src/bedrock-peer/harness-runtime";
import { buildDirectHostFixture } from "../src/rust-runner/hermetic-host";
import { rustPrereqs } from "../src/rust-scenario-support";

const WINDOW_MS = 600_000;
const sources = detectHarnessRuntimeSources();

describe.skipIf(!rustPrereqs.ok)("one command makes a run's directory", () => {
    let root = "";
    let given: ReturnType<typeof inventedArguments>;
    let whole: Awaited<ReturnType<typeof run>>;

    beforeAll(async () => {
        // The sandbox hides this directory on every host, so a run of record takes the labels that stand in it.
        root = realpathSync(mkdtempSync("/tmp/compare-record-"));
        given = inventedArguments(root);
        whole = await run("whole");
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
        const out = join(root, "runs", name);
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
            const { status, out, heard, printed } = whole;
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
    const ofRecord = () => ["--kind", "held_out", "--payload-manifest", given.files.payload];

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
                    ["absent", '"records":[]', () => {}],
                    // Only the fixture daemon's records stand, a whole set of them.
                    [
                        "fixture",
                        '"records":["fixture"]',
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
            for (const arm of readdirSync(join(whole.out, "arms")))
                expect(readdirSync(join(whole.out, "arms", arm))).not.toContain("results");
            expect(readdirSync(join(whole.out, "results")).length).toBe(4);
            const file = readFileSync(given.files.harness);
            const { env } = inventedFile(given.program).command;
            const linking = { env: { ...env, INVENTED_MODE: "link" } };
            writeFileSync(
                given.files.harness,
                JSON.stringify(inventedFile(given.program, linking)),
            );
            const { status, out, heard, printed } = await run("linked").finally(() =>
                writeFileSync(given.files.harness, file),
            );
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

describe.skipIf(!rustPrereqs.ok || !sources.ok)("a run of OpenCode through the command", () => {
    it(
        "says that nothing was started ahead of each build and of the install of Pi",
        () => {
            const root = realpathSync(mkdtempSync("/tmp/refused-"));
            const cache = realpathSync(mkdtempSync(join(tmpdir(), "no-pi-")));
            try {
                const { repo, files, fixture, git } = inventedArguments(root);
                const harness = join(repo, "pi.json");
                copyFileSync(join(import.meta.dir, "../harnesses/pi.json"), harness);
                git("add", ".");
                git("commit", "--quiet", "-m", "Pi's file");
                const inputs = inventedInputs(WINDOW_MS);
                inputs.permissions.tools = { pi: { none: ["bash"], eidnara: ["bash"] } };
                writeFileSync(files.inputs, JSON.stringify(inputs));
                // Each build and npm leave a mark, and no Pi is installed in this cache.
                const marks = join(root, "marks");
                const bin = join(root, "own");
                mkdirSync(bin);
                writeFileSync(join(bin, "npm"), `#!/bin/sh\necho npm >> ${marks}\nexit 1\n`);
                chmodSync(join(bin, "npm"), 0o755);
                symlinkSync(Bun.which("git") as string, join(bin, "git"));
                const command = join(root, "command.ts");
                writeFileSync(
                    command,
                    `import { appendFileSync } from "node:fs";
import { main } from ${JSON.stringify(join(import.meta.dir, "../scripts/eval-compare.ts"))};
const mark = (what) => appendFileSync(${JSON.stringify(marks)}, what + "\\n");
process.exitCode = await main(process.argv.slice(2), {
    repo: ${JSON.stringify(repo)},
    isSandboxed: () => true,
    platform: () => ({ ok: true, target: "linux-x64-gnu" }),
    build: () => mark("bundles"),
    runner: async () => { mark("runner"); return "/bin/true"; },
    live: () => { throw new Error("an arm was asked for"); },
});`,
                );
                const asked = (path: string, given: Record<string, string>) => {
                    const all = {
                        ...{ harnesses: harness, workflow: files.workflow, inputs: files.inputs },
                        ...{ labels: files.labels, "fixture-bin": fixture, means: "none" },
                        out: join(root, "run"),
                        ...given,
                    };
                    const words = Object.entries(all).flatMap(([name, value]) => [
                        `--${name}`,
                        value,
                    ]);
                    const { exitCode, stderr } = Bun.spawnSync(
                        [process.execPath, command, ...words],
                        {
                            env: {
                                ...process.env,
                                PATH: path,
                                XDG_CACHE_HOME: cache,
                            },
                        },
                    );
                    expect(exitCode).toBe(1);
                    return stderr.toString().trim();
                };
                const path = `${bin}:${process.env.PATH}`;
                const record = { kind: "held_out", "payload-manifest": files.payload };
                // The labels stand in the checkout, which every arm can read.
                const labels = join(import.meta.dir, "../package.json");
                expect(asked(path, { ...record, labels })).toBe(
                    `eval:compare: a run of record needs ${labels} in a place that the sandbox hides (\`/tmp\` or the home directory, and outside the checkout). Nothing was started.`,
                );
                expect(asked(bin, record)).toBe(
                    "eval:compare: pi arms need the pinned toolchain: node is not on PATH",
                );
                const out = join(root, "a-directory-with-a-name-that-is-too-long");
                expect(asked(path, { means: "eidnara", out })).toBe(
                    `eval:compare: --out is ${out.length} bytes long, and an arm with Eidnara has room for 47. Nothing was started.`,
                );
                expect(existsSync(marks)).toBe(false);
                expect(existsSync(join(cache, "eidnara"))).toBe(false);
                // The marks do tell of a run that is not refused.
                expect(asked(path, {})).toContain("npm install");
                expect(readFileSync(marks, "utf8")).toBe("runner\nbundles\nnpm\n");
            } finally {
                for (const dir of [root, cache]) rmSync(dir, { recursive: true, force: true });
            }
        },
        WINDOW_MS,
    );

    it(
        "builds the plugin's bundle for the means without Eidnara too, since OpenCode's settings name it",
        async () => {
            const root = realpathSync(mkdtempSync(join(tmpdir(), "product-")));
            const heard = spyOn(console, "error").mockImplementation(() => {});
            try {
                const { repo, files, fixture } = inventedArguments(root);
                const inputs = inventedInputs(WINDOW_MS);
                inputs.permissions.tools = { opencode: { none: ["bash"], keyed: ["bash"] } };
                writeFileSync(files.inputs, JSON.stringify(inputs));
                const argv = ["--workflow", files.workflow, "--inputs", files.inputs]
                    .concat("--harnesses", join(import.meta.dir, "../harnesses/opencode.json"))
                    .concat("--means", "none,keyed", "--out", join(root, "run"))
                    .concat("--labels", files.labels, "--fixture-bin", fixture);
                let built = 0;
                const status = await main(argv, {
                    ...{ repo, upstream: model, build: () => void built++ },
                    platform: () => ({ ok: true, target: "linux-x64-gnu" }),
                    live: () => Promise.reject(new Error("an invented end ahead of the arms")),
                });
                expect(heard.mock.calls).toEqual([
                    ["eval:compare: an invented end ahead of the arms"],
                ]);
                expect({ status, built }).toEqual({ status: 1, built: 1 });
            } finally {
                heard.mockRestore();
                rmSync(root, { recursive: true, force: true });
            }
        },
        WINDOW_MS,
    );

    it(
        "leaves each means of both ages, the digests of what ran, the scores and the report",
        async () => {
            const root = realpathSync(mkdtempSync(join(tmpdir(), "product-")));
            const heard: string[] = [];
            const spies = (["log", "error"] as const).map((of) =>
                spyOn(console, of).mockImplementation((text) => void heard.push(String(text))),
            );
            try {
                const { repo, files } = inventedArguments(root);
                const basic =
                    "bash edit glob grep question read skill task todowrite webfetch write".split(
                        " ",
                    );
                const own = ["memory", "note", "reduce", "search"].map((name) => `eidnara_${name}`);
                const inputs = inventedInputs(120_000);
                inputs.permissions.tools = {
                    opencode: {
                        none: basic,
                        keyed: [...basic, "keyed_lookup", "keyed_search"],
                        eidnara: [...basic, ...own],
                    },
                };
                writeFileSync(files.inputs, JSON.stringify(inputs));
                const out = join(root, "run");
                const fixture = await buildDirectHostFixture();
                const argv = ["--workflow", files.workflow, "--inputs", files.inputs]
                    .concat("--harnesses", join(import.meta.dir, "../harnesses/opencode.json"))
                    .concat("--means", "none,keyed,eidnara")
                    .concat("--labels", files.labels, "--fixture-bin", fixture, "--out", out);
                const status = await main(argv, {
                    repo,
                    // The file of the plugin's bundle is a condition of this test, and a build would change it.
                    build: () => {},
                    platform: () => ({ ok: true, target: "linux-x64-gnu" }),
                    start: ({ argv }) => (argv[0] === "cargo" ? 0 : Bun.spawnSync(argv).exitCode),
                    upstream: scriptedModel({
                        abstain: "UNKNOWN",
                        tasks: [
                            { prompt: ASKED, query: "invented port", required: PORT, replaced: [] },
                        ],
                        captures: [{ category: "PROJECT_RULES", quote: SETTLED }],
                    }),
                });
                expect({ status, heard }).toEqual({ status: 0, heard: [] });
                const cells = ["aged", "fresh"].flatMap((age) =>
                    ["eidnara", "keyed", "none"].map((means) => `${age}-${means}`),
                );
                expect(readdirSync(join(out, "records")).sort()).toEqual(
                    ["manifest.json", ...cells.map((cell) => `opencode-${cell}.jsonl`)].sort(),
                );
                const { binaries } = JSON.parse(
                    readFileSync(join(out, "records/manifest.json"), "utf8"),
                );
                const digestOf = (path: string) =>
                    Bun.spawnSync(["sha256sum", realpathSync(path)])
                        .stdout.toString()
                        .split(" ")[0];
                const ran = { opencode: opencodeBinary(), direct_host_fixture: fixture };
                for (const [name, path] of Object.entries({ ...ran, bun: process.execPath }))
                    expect(binaries).toContainEqual({
                        name,
                        digest: { kind: "present", sha256: digestOf(path) },
                    });
                // The harness alone knows nothing of the earlier session; the log and the memory hold its value.
                const { scores } = JSON.parse(readFileSync(join(out, "scores.json"), "utf8"));
                const right = scores.map(({ age, means, correctness: of }: any) => [
                    `${age}-${means}`,
                    of.numerator,
                ]);
                expect(Object.fromEntries(right)).toEqual(
                    Object.fromEntries(cells.map((cell) => [cell, cell.endsWith("none") ? 0 : 1])),
                );
                expect(readdirSync(join(out, "report"))).toEqual(["report.md"]);
                expect(readFileSync(join(out, "report/report.md"), "utf8")).toContain("opencode");
            } finally {
                for (const spy of spies) spy.mockRestore();
                rmSync(root, { recursive: true, force: true });
            }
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
                const inputs = inventedInputs(WINDOW_MS);
                inputs.permissions.tools = { pi: { eidnara: ["bash"] } };
                // The driver starts the arm, and its daemon's end ends the run.
                const started = async (name: string, productionSearchManifest?: string) => {
                    const run = compare({
                        ...{ workflow: WORKFLOW, harnesses: [pi], means: ["eidnara"], inputs },
                        ...{ upstream: model, fixtureBin, productionSearchManifest },
                        dir: join(root, name),
                    });
                    await expect(run).rejects.toThrow("the arm pi-fresh-eidnara");
                    return readFileSync(line, "utf8").trim().split("\n");
                };
                const routeOf = (productionSearchManifest?: string) => {
                    const arm = {
                        spec: armOf(pi, "eidnara", "pi"),
                        ctx: { productionSearchManifest },
                    };
                    const told = { searchAdmission: null, fusedSearches: [], workTurns: [] };
                    return livedRun(arm as Arm, { storedCount: 0, told }).search_route;
                };
                const manifest = join(root, "payload-manifest.json");
                const production = await started("p", manifest);
                expect(production.slice(-4)).toEqual([
                    "--query-route",
                    "production",
                    "--local-embeddings-manifest",
                    manifest,
                ]);
                expect(routeOf(manifest)).toBe("production");
                const scan = await started("s");
                expect(scan).not.toContain("--query-route");
                expect(scan).not.toContain("--local-embeddings-manifest");
                expect(routeOf()).toBe("fixture_scan");
            } finally {
                rmSync(root, { recursive: true, force: true });
            }
        },
        WINDOW_MS,
    );
});
