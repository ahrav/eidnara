import { expect, test } from "bun:test";
import { existsSync, readFileSync } from "node:fs";
import { join } from "node:path";

const ROOT = join(import.meta.dir, "..");
const REGISTRY = "crates/eval-core/fault-cases.tsv";
const FINDINGS = "crates/daemon/tests/portable_isolation/findings.tsv";
const E2E = "packages/e2e-tests/";

const CASES = [
    "crossed-identities",
    "access-revoked-during-retrieval",
    "stale-updates",
    "crashes",
    "cancellation",
    "replay",
    "disabled",
    "adapters-and-old-stores",
];
const RUN_BY_A_JOB = ["gates", "budget", "scripted+build"];
const RUNS = [...RUN_BY_A_JOB, "scripted", "none"];
// Units of issue #1622, an issue, or an issue with the name of one of its changes.
const CLOSER = /^(U\d+(,U\d+)*|#\d+( T\d+[a-z]?)?)$/;

function read(path: string): string {
    return readFileSync(join(ROOT, path), "utf8");
}

function rowsOf(text: string): string[][] {
    return text
        .split("\n")
        .filter((line) => line !== "" && !line.startsWith("#"))
        .map((line) => line.split("\t"));
}

// What keeps `name` from being a Rust test that the row's job runs. It reads the attribute and comment lines above the
// function, as `declares_test` of `crates/eval-core/tests/method_records.rs` does.
function rustFaults(source: string, name: string, runs: string): string[] {
    const lines = source.split("\n").map((line) => line.trim());
    const at = lines.findIndex((line) => line.replace(/^async /, "").startsWith(`fn ${name}(`));
    const above = lines.slice(0, Math.max(at, 0)).reverse();
    const end = above.findIndex((line) => !line.startsWith("#[") && !line.startsWith("//"));
    const attributes = end < 0 ? above : above.slice(0, end);
    if (!attributes.some((line) => line === "#[test]" || line.startsWith("#[tokio::test"))) {
        return ["the file declares no such test"];
    }
    const ignored = attributes.find((line) => line.startsWith("#[ignore"));
    if (ignored === undefined) return [];
    if (!ignored.includes("BUDGET_MS")) return ["the test is ignored for a reason that names no budget"];
    return runs === "budget" ? [] : ["the test is ignored outside the budgeted step"];
}

function titleFaults(path: string, source: string, title: string): string[] {
    const starts = [`it("${title}"`, `test("${title}"`];
    if (!source.split("\n").some((line) => starts.some((start) => line.trim().startsWith(start)))) {
        return ["the file holds no such title"];
    }
    if (!path.startsWith(`${E2E}tests/`)) return [];
    const { entries } = JSON.parse(read(`${E2E}mode-manifest.json`)) as { entries: { path: string }[] };
    return entries.some((entry) => E2E + entry.path === path) ? [] : ["the mode manifest lacks the file"];
}

function fixtureFaults(source: string): string[] {
    try {
        if (typeof JSON.parse(source).name === "string") return [];
    } catch {}
    return ["the fixture does not parse with a name"];
}

// The probes a row names, behind its test or in its gap, against its case file and the registry of the findings.
function probeFaults(source: string, probe: string | undefined, gap: string, closes: string): string[] {
    const open: string[] = gap.match(/\b\d+\.\d+\b/g) ?? [];
    const probes = probe === undefined ? open : [probe, ...open];
    if (probes.length === 0) return [];
    const units = new Map(rowsOf(read(FINDINGS)).map((fields) => [fields[0], fields[4] ?? ""]));
    // A probe behind the test may have no finding; one that a gap names must have.
    const given = probes.filter((name) => units.has(name) || open.includes(name));
    const closers = [...new Set(given.map((name) => units.get(name) ?? "no finding"))].sort().join(",") || "-";
    return [
        ...probes.filter((name) => !source.includes(`"${name}"`)).map((name) => `its case file has no probe ${name}`),
        ...(closes.split(",").sort().join(",") === closers
            ? []
            : ["its closer is not what the findings give its probes"]),
    ];
}

function evidenceFaults(evidence: string, runs: string, gap: string, closes: string): string[] {
    if (evidence === "-") return runs === "none" ? [] : ["a job runs no evidence"];
    const [path = "", named] = evidence.split("::");
    if (!existsSync(join(ROOT, path))) return ["the file is absent"];
    const source = read(path);
    if (named === undefined) return fixtureFaults(source);
    if (!path.endsWith(".rs")) return titleFaults(path, source, named);
    const [name = "", probe] = named.split("#");
    return [...rustFaults(source, name, runs), ...probeFaults(source, probe, gap, closes)];
}

// Each fault of a registry's text, behind the case and the evidence of its row.
function faults(registry: string): string[] {
    const rows = rowsOf(registry);
    const ofRows = rows.flatMap((fields) => {
        const [word = "", evidence = "", runs = "", , gap = "", closes = ""] = fields;
        const found: string[] = [];
        if (fields.length !== 6 || !CASES.includes(word) || !RUNS.includes(runs)) {
            found.push("the row is not six fields with a known case and a known run");
        }
        if (gap === "-" ? closes !== "-" : !CLOSER.test(closes)) found.push("a gap and its closer do not pair");
        if (runs === "none" && gap === "-") found.push("no job runs it and it names no gap");
        found.push(...evidenceFaults(evidence, runs, gap, closes));
        return found.map((fault) => `${word} ${evidence}: ${fault}`);
    });
    const run = new Set(rows.filter((fields) => RUN_BY_A_JOB.includes(fields[2] ?? "")).map((fields) => fields[0]));
    return [...ofRows, ...CASES.filter((word) => !run.has(word)).map((word) => `${word}: no job runs a row of it`)];
}

test("the registry of the fault cases names what stands in the tree", () => {
    expect(faults(read(REGISTRY))).toEqual([]);
});

function row(word: string, evidence: string, runs = "gates", gap = "-", closes = "-"): string {
    return [word, evidence, runs, "An invented row.", gap, closes].join("\t");
}

const TITLE = "scripts/ci-test-split.test.ts::each Rust test target runs in the tests of exactly one job";
const SOUND = CASES.map((word) => row(word, TITLE));
const FAULT = "crates/daemon/tests/eval_fault.rs";
const CASE_1 = "crates/daemon/tests/portable_isolation/case1.rs::case1_two_users";

// Each registry is sound but for its last row. No expected text holds a value that a file of the tree gives.
test.each([
    ["an absent file", row("replay", "scripts/absent.test.ts::a title"), "the file is absent"],
    ["an absent function", row("crashes", `${FAULT}::absent`, "budget"), "the file declares no such test"],
    [
        "a function that is no test",
        row("crashes", `${FAULT}::budget_or_panic`, "budget"),
        "the file declares no such test",
    ],
    [
        "an ignored test whose reason names no budget",
        row("crashes", `${FAULT}::fault_child_entrypoint_reexecuted_by_the_parent`, "budget"),
        "the test is ignored for a reason that names no budget",
    ],
    [
        "a budgeted test in a job that sets no budget",
        row("crashes", `${FAULT}::a_test_binary_child_killed_at_a_named_cut_recovers`),
        "the test is ignored outside the budgeted step",
    ],
    ["an absent title", row("replay", "scripts/ci-test-split.test.ts::absent"), "the file holds no such title"],
    ["a fixture with no name", row("replay", "tsconfig.json"), "the fixture does not parse with a name"],
    ["a job with no evidence", row("disabled", "-"), "a job runs no evidence"],
    ["a gap with no closer", row("disabled", "-", "none", "A gap."), "a gap and its closer do not pair"],
    ["a closer of no known form", row("disabled", "-", "none", "A gap.", "later"), "a gap and its closer do not pair"],
    ["no job and no gap", row("replay", TITLE, "none"), "no job runs it and it names no gap"],
    [
        "a unit that differs from the findings",
        row("replay", `${CASE_1}#1.7`, "gates", "A gap.", "U1"),
        "its closer is not what the findings give its probes",
    ],
    ["a probe its case file lacks", row("replay", `${CASE_1}#1.99`), "its case file has no probe 1.99"],
    ["a word that is no case", row("crash", TITLE), "the row is not six fields with a known case and a known run"],
])("a planted registry fails with its row named: %s", (_, planted, fault) => {
    const [word, evidence] = planted.split("\t");
    expect(faults([...SOUND, planted].join("\n"))).toEqual([`${word} ${evidence}: ${fault}`]);
});

test("a planted registry fails with its case named: a case that no job runs", () => {
    const rest = SOUND.filter((line) => !line.startsWith("crashes\t"));
    const planted = [...rest, row("crashes", TITLE, "scripted")].join("\n");
    expect(faults(planted)).toEqual(["crashes: no job runs a row of it"]);
});
