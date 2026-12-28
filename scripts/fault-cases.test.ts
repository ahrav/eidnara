import { expect, test } from "bun:test";
import { readFileSync, statSync } from "node:fs";
import { join } from "node:path";

const ROOT = join(import.meta.dir, "..");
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

// Reads the attribute and comment lines above the function, as `declares_test` of
// `crates/eval-core/tests/method_records.rs` does, and takes `#[tokio::test]` too.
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
    // A long title stands on the line behind its call.
    const lines = source.replace(/\b(it|test)\(\s+"/g, '$1("').split("\n");
    if (!lines.some((line) => starts.some((start) => line.trim().startsWith(start)))) {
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

function evidenceFaults(evidence: string, runs: string): string[] {
    if (evidence === "-") return runs === "none" ? [] : ["a job runs no evidence"];
    const [path = "", ...rest] = evidence.split("::");
    if (!statSync(join(ROOT, path), { throwIfNoEntry: false })?.isFile()) return ["the file is absent"];
    const source = read(path);
    const named = rest.join("::");
    if (named === "") return fixtureFaults(source);
    if (!path.endsWith(".rs")) return titleFaults(path, source, named);
    const [, name = named, probe] = /^(\w+)#(.+)$/.exec(named) ?? [];
    const hasProbe = probe === undefined || source.includes(`"${probe}"`);
    return [...rustFaults(source, name, runs), ...(hasProbe ? [] : [`its case file has no probe ${probe}`])];
}

// The closer of a row that names probes, behind its test or in its gap, is the units of their findings. A probe behind
// the test may have no finding.
function closerFaults(evidence: string, gap: string, closes: string, units: Map<string, string>): string[] {
    const probe = /\.rs::\w+#(.+)$/.exec(evidence)?.[1];
    const open: string[] = /\bprobes?\b/i.test(gap) ? (gap.match(/\b\d+\.\d+\b/g) ?? []) : [];
    const settled = open.filter((name) => !units.has(name));
    if (settled.length > 0) return [`its gap names a probe with no finding: ${settled.join(", ")}`];
    const probes = probe === undefined ? open : [probe, ...open];
    if (probes.length === 0) return [];
    const closers = [...new Set(probes.flatMap((name) => units.get(name) ?? []))].sort().join(",") || "-";
    return closes.split(",").sort().join(",") === closers ? [] : ["its closer is not the units of its probes"];
}

// Each fault of a registry's text, behind the case and the evidence of its row.
function faults(registry: string, findings: string): string[] {
    const units = new Map(rowsOf(findings).map((fields) => [fields[0] ?? "", fields[4] ?? ""]));
    const rows = rowsOf(registry);
    const ofRows = rows.flatMap((fields) => {
        const [word = "", evidence = "", runs = "", , gap = "", closes = ""] = fields;
        if (fields.length !== 6 || fields.includes("") || !CASES.includes(word) || !RUNS.includes(runs)) {
            return [`${word} ${evidence}: the row is not six filled fields with a known case and a known run`];
        }
        const found = [...evidenceFaults(evidence, runs), ...closerFaults(evidence, gap, closes, units)];
        if (gap === "-" ? closes !== "-" : !CLOSER.test(closes)) found.push("a gap and its closer do not pair");
        if (runs === "none" && gap === "-") found.push("no job runs it and it names no gap");
        return found.map((fault) => `${word} ${evidence}: ${fault}`);
    });
    const run = new Set(rows.filter((fields) => RUN_BY_A_JOB.includes(fields[2] ?? "")).map((fields) => fields[0]));
    const idle = CASES.filter((word) => !run.has(word));
    return [...ofRows, ...idle.map((word) => `${word}: no row of it is ${RUN_BY_A_JOB.join(", ")}`)];
}

test("the registry of the fault cases names what stands in the tree", () => {
    const findings = read("crates/daemon/tests/portable_isolation/findings.tsv");
    expect(faults(read("crates/eval-core/fault-cases.tsv"), findings)).toEqual([]);
});

function row(word: string, evidence: string, runs = "gates", gap = "-", closes = "-"): string {
    return [word, evidence, runs, "An invented row.", gap, closes].join("\t");
}

const TITLE = "scripts/ci-test-split.test.ts::each Rust test target runs in the tests of exactly one job";
const FAULT = "crates/daemon/tests/eval_fault.rs";
const CASE_1 = "crates/daemon/tests/portable_isolation/case1.rs::case1_two_users";
const SOUND = CASES.map((word) => row(word, TITLE));
// Invented findings of two probes that the case file has.
const FOUND = "1.1\t1\tDIFFERS\tnone\tU1\tan answer\n1.5\t1\tDIFFERS\tnone\tU2\tan answer\n";

const SHAPE = "the row is not six filled fields with a known case and a known run";
const PAIR = "a gap and its closer do not pair";
const UNITS = "its closer is not the units of its probes";

// Each registry is sound but for its last row.
test.each([
    ["an absent file", row("replay", "scripts/absent.test.ts::a title"), "the file is absent"],
    ["an absent function", row("crashes", `${FAULT}::absent`, "budget"), "the file declares no such test"],
    ["a function that is no test", row("crashes", `${FAULT}::budget_or_panic`), "the file declares no such test"],
    [
        "an ignored test whose reason names no budget",
        row("crashes", `${FAULT}::fault_child_entrypoint_reexecuted_by_the_parent`, "budget"),
        "the test is ignored for a reason that names no budget",
    ],
    [
        "a budgeted test outside its step",
        row("crashes", `${FAULT}::a_test_binary_child_killed_at_a_named_cut_recovers`),
        "the test is ignored outside the budgeted step",
    ],
    ["the start of a title", row("replay", TITLE.replace(" of exactly one job", "")), "the file holds no such title"],
    ["a fixture with no name", row("replay", "tsconfig.json"), "the fixture does not parse with a name"],
    ["a fixture that does not parse", row("replay", "README.md"), "the fixture does not parse with a name"],
    ["a job with no evidence", row("disabled", "-"), "a job runs no evidence"],
    ["a gap with no closer", row("disabled", "-", "none", "A gap."), PAIR],
    ["a closer of no known form", row("disabled", "-", "none", "A gap.", "later"), PAIR],
    ["a closer with no gap", row("replay", TITLE, "gates", "-", "#1"), PAIR],
    ["no job and no gap", row("replay", TITLE, "none"), "no job runs it and it names no gap"],
    ["a unit that differs from the findings", row("replay", `${CASE_1}#1.1`, "gates", "A gap since 1.3.", "U2"), UNITS],
    ["a unit too many", row("replay", CASE_1, "gates", "Probe 1.1 is open.", "U1,U2"), UNITS],
    ["a unit too few", row("replay", "-", "none", "Probes 1.1 and 1.5 are open.", "U1"), UNITS],
    [
        "a gap whose probe has no finding",
        row("replay", CASE_1, "gates", "Probes 1.1 and 1.6 are open.", "U1"),
        "its gap names a probe with no finding: 1.6",
    ],
    ["a probe its case file lacks", row("replay", `${CASE_1}#1.99`), "its case file has no probe 1.99"],
    ["a word that is no case", row("crash", TITLE), SHAPE],
    ["a run of no known word", row("replay", TITLE, "gate"), SHAPE],
    ["a seventh field", `${row("replay", TITLE)}\t-`, SHAPE],
    ["an empty field", row("replay", TITLE, "none", "", "#1"), SHAPE],
])("a planted registry fails with its row named: %s", (_, planted, fault) => {
    const [word, evidence] = planted.split("\t");
    expect(faults([...SOUND, planted].join("\n"), FOUND)).toEqual([`${word} ${evidence}: ${fault}`]);
});

test("a planted registry fails with its case named: a case that no job runs", () => {
    const rest = SOUND.filter((line) => !line.startsWith("crashes\t"));
    const planted = [...rest, row("crashes", TITLE, "scripted"), row("crashes", "-", "none", "A gap.", "#1")];
    expect(faults(planted.join("\n"), FOUND)).toEqual(["crashes: no row of it is gates, budget, scripted+build"]);
});

test("a title fails where the mode manifest lacks its file, and one on the line behind its call is found", () => {
    const source = 'it(\n    "a title",';
    expect(titleFaults(`${E2E}tests/absent.test.ts`, source, "a title")).toEqual(["the mode manifest lacks the file"]);
    expect(titleFaults("scripts/absent.test.ts", source, "a title")).toEqual([]);
});
