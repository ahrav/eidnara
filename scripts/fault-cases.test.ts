import { expect, test } from "bun:test";
import { existsSync, readFileSync, statSync } from "node:fs";
import { join, posix } from "node:path";
import ts from "typescript";

const ROOT = join(import.meta.dir, "..");
const E2E = "packages/e2e-tests/";
const FIXTURES = /^crates\/portable-conformance\/fixtures(-version-2)?\/[^/]+\.json$/;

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
// Units of issue #1622 and tickets of issue #2021, an issue, which can close a row of probes too, or issue #2027 with
// the name of one of its changes.
const CLOSER = /^([UT]\d+(,[UT]\d+)*|#[1-9]\d*|#2027 T(1[ab]|[2-6]|7[ab]))$/;

const RUST_STRING = String.raw`"(?:[^"\\]|\\[\s\S])*"`;
// A comment, or a string or character whose text could be taken for one.
const RUST_TEXT = new RegExp(
    String.raw`\/\/[^\n]*|\/\*[\s\S]*?\*\/|\br(#*)"[\s\S]*?"\1|${RUST_STRING}|'(?:\\.|[^\\'])'`,
    "g",
);
const RUST_ATTRIBUTE = String.raw`#\[(?:[^\]"]|${RUST_STRING})*\]`;
// The conditions on a test that the runner of the jobs meets (Linux, x86-64, gnu). A test under any other `#[cfg(…)]`
// of its own may compile out there, and its name stays in the file.
const CFG_OF_THE_JOBS = [
    "#[cfg(unix)]",
    '#[cfg(target_os = "linux")]',
    '#[cfg(all(target_os = "linux", target_arch = "x86_64", target_env = "gnu"))]',
];
// The one way a suite of the end-to-end tests may be skipped under a row: for a prerequisite that is not met.
const SKIPPED_FOR_A_PREREQUISITE = /^describe\.skipIf\(!\w+(\.ok)?\)$/;

function read(path: string): string {
    return readFileSync(join(ROOT, path), "utf8");
}

function rowsOf(text: string): string[][] {
    return text
        .split("\n")
        .filter((line) => line !== "" && !line.startsWith("#"))
        .map((line) => line.split("\t"));
}

function rustCode(source: string): string {
    return source.replace(RUST_TEXT, (text) => (/^\/[/*]/.test(text) ? "" : text));
}

// Holds what `declares_test` of `crates/eval-core/tests/method_records.rs` holds, for `#[tokio::test]` too, over the
// whole attributes that stand on the function.
function rustFaults(source: string, name: string, runs: string): string[] {
    const exact = name.replace(/\W/g, "\\$&");
    const declared = new RegExp(`((?:${RUST_ATTRIBUTE}\\s*)+)(?:async )?fn ${exact}\\(`).exec(rustCode(source));
    const attributes = declared?.[1]?.match(new RegExp(RUST_ATTRIBUTE, "g")) ?? [];
    if (!attributes.some((text) => text === "#[test]" || text.startsWith("#[tokio::test"))) {
        return ["the file declares no such test"];
    }
    if (attributes.some((text) => text.startsWith("#[cfg(") && !CFG_OF_THE_JOBS.includes(text))) {
        return ["the test stands under a condition that the jobs' runner is not known to meet"];
    }
    const ignored = attributes.find((text) => text.startsWith("#[ignore"));
    if (ignored === undefined) return [];
    if (!ignored.includes("EIDNARA_EVAL_S0_BUDGET_MS"))
        return ["the test is ignored for a reason without the budget of its step"];
    return runs === "budget" ? [] : ["the test is ignored outside the budgeted step"];
}

// A file in a directory of `tests/` is compiled where the target's root file, named for the directory, declares it.
function moduleFaults(path: string, root: (path: string) => string | undefined): string[] {
    const [, target, module] = /^(crates\/[^/]+\/tests\/[^/]+)\/([^/]+)\.rs$/.exec(path) ?? [];
    if (target === undefined || module === undefined) return [];
    const source = root(`${target}.rs`);
    if (source === undefined) return ["the file's directory has no target of its name"];
    const declared = new RegExp(`^(?:pub )?mod ${module};`, "m").test(rustCode(source));
    return declared ? [] : ["the target of the file's directory declares no module of the file"];
}

// Whether a call declares the title, and whether it or a suite around it is switched off where it stands.
function titleState(node: ts.Node, title: string, skipped = false): "held" | "skipped" | undefined {
    let within = skipped;
    if (ts.isCallExpression(node)) {
        const [first] = node.arguments;
        const named = first !== undefined && ts.isStringLiteral(first) && first.text === title;
        const callee = node.expression.getText();
        if (named && (callee === "it" || callee === "test")) return skipped ? "skipped" : "held";
        if (named && /^(it|test)\./.test(callee)) return "skipped";
        if (/^describe\.(skip|todo|if|skipIf)\b/.test(callee) && !SKIPPED_FOR_A_PREREQUISITE.test(callee)) within = true;
    }
    const states: ("held" | "skipped")[] = [];
    ts.forEachChild(node, (child) => {
        const state = titleState(child, title, within);
        if (state !== undefined) states.push(state);
    });
    return states.includes("held") ? "held" : states[0];
}

function titleFaults(path: string, source: string, title: string, runs: string, manifest: string): string[] {
    const state = titleState(ts.createSourceFile(path, source, ts.ScriptTarget.Latest, true), title);
    if (state === undefined) return ["the file holds no such title"];
    if (state === "skipped" && runs !== "none") return ["the title is switched off where it stands"];
    if (!path.startsWith(`${E2E}tests/`)) return [];
    const { entries } = JSON.parse(manifest) as { entries: { path: string; quarantined?: string }[] };
    const entry = entries.find((listed) => E2E + listed.path === path);
    if (entry === undefined) return ["the mode manifest lacks the file"];
    return entry.quarantined === undefined || runs === "none" ? [] : ["the mode manifest quarantines the file"];
}

function fixtureFaults(path: string, source: string): string[] {
    if (!FIXTURES.test(path)) return ["no conformance suite reads the file"];
    try {
        const { name } = JSON.parse(source);
        if (typeof name === "string" && name !== "") return [];
    } catch {}
    return ["the fixture does not parse with a name"];
}

function evidenceFaults(path: string, name: string, probes: string[], runs: string): string[] {
    if (path === "-") return runs === "none" ? [] : ["a job runs no evidence"];
    if (path !== posix.normalize(path) || /^(\/|\.\.)/.test(path))
        return ["the path is not the file's own in the tree"];
    if (!existsSync(join(ROOT, path)) || !statSync(join(ROOT, path)).isFile()) return ["the file is absent"];
    const isRust = path.endsWith(".rs");
    const fitting = name === "" ? ["scripted+build", "scripted"] : isRust ? ["gates", "budget"] : ["gates"];
    if (runs !== "none" && !fitting.includes(runs)) return ["its run is not one of its kind of evidence"];
    const source = read(path);
    if (name === "") return fixtureFaults(path, source);
    if (!isRust) return titleFaults(path, source, name, runs, read(`${E2E}mode-manifest.json`));
    const pinned = /const NAMES: \[&str; \d+\] = \[([^\]]*)\]/.exec(rustCode(source))?.[1] ?? "";
    const absent = probes.filter((probe) => !pinned.includes(`"${probe}"`));
    const compiled = moduleFaults(path, (root) => (existsSync(join(ROOT, root)) ? read(root) : undefined));
    return [
        ...rustFaults(source, name, runs),
        ...compiled,
        ...absent.map((probe) => `its case file has no probe ${probe}`),
    ];
}

// The closer of a row that names probes is the units, tickets or issue of their findings. A probe behind the test may
// have no finding.
function closerFaults(probes: string[], open: string[], gap: string, closes: string, units: Map<string, string>) {
    if (/\d\.\d+ ?(to|through|-|–) ?\d/.test(gap) && open.length > 0) return ["its gap names a range of probes"];
    const settled = open.filter((probe) => !units.has(probe));
    if (settled.length > 0) return [`its gap names a probe with no finding: ${settled.join(", ")}`];
    if (probes.length === 0) return /^[UT]/.test(closes) ? ["a unit closes it with no probe named"] : [];
    const closers = [...new Set(probes.flatMap((probe) => units.get(probe) ?? []))].sort().join(",") || "-";
    return closes.split(",").sort().join(",") === closers ? [] : ["its closer is not the units of its probes"];
}

function rowFaults(fields: string[], units: Map<string, string>): string[] {
    const [word = "", evidence = "", runs = "", , gap = "", closes = ""] = fields;
    const isFilled = fields.length === 6 && fields.every((field) => field !== "" && field === field.trim());
    if (!isFilled || !CASES.includes(word) || !RUNS.includes(runs)) {
        return ["the row is not six filled fields with a known case and a known run"];
    }
    const [path = "", ...rest] = evidence.split("::");
    const named = rest.join("::");
    const [, name = named, behind] = (path.endsWith(".rs") && /^(\w+)#(.+)$/.exec(named)) || [];
    const open: string[] = /\bprobes?\b/i.test(gap) ? (gap.match(/\b\d+[a-z]?\.\d+\b/g) ?? []) : [];
    const probes = [...new Set(behind === undefined ? open : [behind, ...open])];
    return [
        ...evidenceFaults(path, name, probes, runs),
        ...closerFaults(probes, open, gap, closes, units),
        ...((gap === "-" ? closes === "-" : CLOSER.test(closes)) ? [] : ["a gap and its closer do not pair"]),
        ...(runs === "none" && gap === "-" ? ["no job runs it and it names no gap"] : []),
    ];
}

// Each fault of a registry's text, behind the case and the evidence of its row.
function faults(registry: string, findings: string): string[] {
    const units = new Map(rowsOf(findings).map((fields) => [fields[0] ?? "", fields[4] ?? ""]));
    const rows = rowsOf(registry);
    const ofCases = CASES.flatMap((word) => {
        const own = rows.filter((fields) => fields[0] === word);
        if (own.some((fields) => RUN_BY_A_JOB.includes(fields[2] ?? ""))) return [];
        const evidence = own.map((fields) => fields[1]).join(", ") || "no row";
        return [`${word} ${evidence}: none of it is ${RUN_BY_A_JOB.join(", ")}`];
    });
    const ofRows = rows.flatMap((fields) =>
        rowFaults(fields, units).map((fault) => `${fields[0]} ${fields[1]}: ${fault}`),
    );
    return [...ofRows, ...ofCases];
}

test("the registry of the fault cases names what stands in the tree", () => {
    const findings = read("crates/daemon/tests/portable_isolation/findings.tsv");
    expect(faults(read("crates/eval-core/fault-cases.tsv"), findings)).toEqual([]);
});

function row(word: string, evidence: string, runs = "gates", gap = "-", closes = "-"): string {
    return [word, evidence, runs, "An invented row.", gap, closes].join("\t");
}

function open(evidence: string, gap: string, closes: string): string {
    return row("replay", evidence, "gates", gap, closes);
}

const TITLE = "scripts/fault-cases.test.ts::the registry of the fault cases names what stands in the tree";
const FAULT = "crates/daemon/tests/eval_fault.rs";
const KILLED = `${FAULT}::a_test_binary_child_killed_at_a_named_cut_recovers`;
const CHILD = `${FAULT}::fault_child_entrypoint_reexecuted_by_the_parent`;
const S1 = "crates/daemon/tests/eval_campaign.rs::an_s1_campaign_runs_only_under_its_budget";
const CASE_1 = "crates/daemon/tests/portable_isolation/case1.rs::case1_two_users";
const FIXTURE = "crates/portable-conformance/fixtures/denied.json";
const SOUND = CASES.map((word) => row(word, TITLE));
// Invented findings: 1.1 and 1.5 are probes of the case file, and 9.1 is none.
const FOUND = ["1.1\tU1", "1.5\tU2", "9.1\tU1"].map((line) => line.replace("\t", "\t1\tDIFFERS\tnone\t")).join("\n");

const ABSENT = "the file declares no such test";
const NO_BUDGET = "the test is ignored for a reason without the budget of its step";
const NO_TITLE = "the file holds no such title";
const SHAPE = "the row is not six filled fields with a known case and a known run";
const PAIR = "a gap and its closer do not pair";
const UNITS = "its closer is not the units of its probes";
const KIND = "its run is not one of its kind of evidence";
const PATH = "the path is not the file's own in the tree";

// Each registry is sound but for its last row.
test.each([
    ["an absent file", row("replay", "scripts/absent.test.ts::a title"), "the file is absent"],
    ["a path through a file", row("replay", `${TITLE.replace("::", "/")}::a title`), "the file is absent"],
    ["a path with a dot ahead", row("replay", `./${TITLE}`), PATH],
    ["a path out of the tree", row("replay", `../${TITLE}`), PATH],
    ["an absent function", row("crashes", `${FAULT}::absent`), ABSENT],
    ["a pattern for a function", row("crashes", `${FAULT}::a_lost.*`), ABSENT],
    ["an absent function with a probe", row("replay", CASE_1.replace("two", "ten").concat("#1.6")), ABSENT],
    ["an ignored test whose reason names no budget", row("crashes", CHILD, "budget"), NO_BUDGET],
    ["a test of a budget that the step does not set", row("crashes", S1, "budget"), NO_BUDGET],
    ["a budgeted test outside its step", row("crashes", KILLED), "the test is ignored outside the budgeted step"],
    ["the start of a title", row("replay", TITLE.replace(" in the tree", "")), NO_TITLE],
    ["text behind a title", row("replay", `${TITLE}::more`), NO_TITLE],
    ["a file that no suite reads", row("replay", "package.json", "scripted"), "no conformance suite reads the file"],
    ["a fixture in a job of tests", row("replay", FIXTURE), KIND],
    ["a title in the budgeted step", row("replay", TITLE, "budget"), KIND],
    ["a job with no evidence", row("disabled", "-"), "a job runs no evidence"],
    ["a gap with no closer", row("disabled", "-", "none", "A gap."), PAIR],
    ["a change that the issue lacks", row("disabled", "-", "none", "A gap.", "#2027 T7c"), PAIR],
    ["a change of another issue", row("disabled", "-", "none", "A gap.", "#1622 T4"), PAIR],
    ["a closer with no gap", row("replay", TITLE, "gates", "-", "#1"), PAIR],
    ["no job and no gap", row("replay", TITLE, "none"), "no job runs it and it names no gap"],
    ["a unit that differs from the findings", open(`${CASE_1}#1.1`, "A gap since 1.3.", "U2"), UNITS],
    ["a finding with no gap", row("replay", `${CASE_1}#1.1`), UNITS],
    ["a unit too many", open(CASE_1, "Probe 1.1 is open.", "U1,U2"), UNITS],
    ["a unit too few", row("replay", "-", "none", "Probes 1.1 and 1.5 are open.", "U1"), UNITS],
    ["the unit of the test's probe alone", open(`${CASE_1}#1.1`, "Probe 1.5 is open.", "U1"), UNITS],
    ["the unit of the gap's probe alone", open(`${CASE_1}#1.1`, "Probe 1.5 is open.", "U2"), UNITS],
    ["a unit and no probe", open(CASE_1, "The answer of 1.1 is open.", "U1"), "a unit closes it with no probe named"],
    ["a ticket and no probe", open(CASE_1, "The answer of 1.1 is open.", "T1"), "a unit closes it with no probe named"],
    ["a closer of another letter", open(CASE_1, "The answer of 1.1 is open.", "X1"), PAIR],
    ["a range of probes", open(CASE_1, "Probes 1.1 to 1.5 are open.", "U1,U2"), "its gap names a range of probes"],
    ["a settled probe", open(CASE_1, "Probes 1.1, 1.6.", "U1"), "its gap names a probe with no finding: 1.6"],
    ["a probe its case file lacks", row("replay", `${CASE_1}#harbor`), "its case file has no probe harbor"],
    ["a probe of another case", open(CASE_1, "Probe 9.1 is open.", "U1"), "its case file has no probe 9.1"],
    ["a word that is no case", row("crash", TITLE), SHAPE],
    ["a run of no known word", row("replay", TITLE, "gate"), SHAPE],
    ["a seventh field", `${row("replay", TITLE)}\t-`, SHAPE],
    ["an empty field", row("replay", TITLE).replace("An invented row.", ""), SHAPE],
    ["a blank gap", row("disabled", "-", "none", " ", "#1"), SHAPE],
])("a planted registry fails with its row named: %s", (_, planted, fault) => {
    const [word, evidence] = planted.split("\t");
    expect(faults([...SOUND, planted].join("\n"), FOUND)).toEqual([`${word} ${evidence}: ${fault}`]);
});

test("a planted registry fails with its case named: a case that no job runs", () => {
    const rest = SOUND.filter((line) => !line.startsWith("crashes\t"));
    const faultsWith = (...rows: string[]) => faults([...rest, ...rows].join("\n"), FOUND);
    const none = "none of it is gates, budget, scripted+build";
    expect(faultsWith()).toEqual([`crashes no row: ${none}`]);
    const idle = [row("crashes", FIXTURE, "scripted"), row("crashes", "-", "none", "A gap.", "#1")];
    expect(faultsWith(...idle)).toEqual([`crashes ${FIXTURE}, -: ${none}`]);
    expect(faultsWith(row("crashes", KILLED, "budget"))).toEqual([]);
    expect(faultsWith(row("crashes", FIXTURE, "scripted+build"))).toEqual([]);
    const ticket = [...SOUND, open(CASE_1, "Probe 1.5 is open.", "T2")].join("\n");
    expect(faults(ticket, FOUND.replace("U2", "T2"))).toEqual([]);
    const closedBy = (issue: string) => [...SOUND, open(CASE_1, "Probe 1.5 is open.", issue)].join("\n");
    expect(faults(closedBy("#1926"), FOUND.replace("U2", "#1926"))).toEqual([]);
    expect(faults(closedBy("#2160"), FOUND.replace("U2", "#1926"))).toEqual([`replay ${CASE_1}: ${UNITS}`]);
});

test("a Rust test counts by its own whole attributes, and none in a comment", () => {
    const budget = '#[ignore = "set EIDNARA_EVAL_S0_BUDGET_MS"]';
    const source = `#[cfg_attr(miri, ignore)]\n#[test]\nfn plain() {}\nfn helper() {}\n/*\n#[test]\nfn gone() {}\n*/\n#[ignore]\n\n// a note\n#[test]\nfn apart() {}
#[test]\n#[ignore] // EIDNARA_EVAL_S0_BUDGET_MS\nfn noted() {}\n#[test]\n#[should_panic(\n    expected = "a ] // b"\n)]\nfn long() {}\n${budget}\n#[test]\nfn paid() {}`;
    const of = (name: string) => rustFaults(source, name, "budget");
    expect(["plain", "long", "paid"].flatMap(of)).toEqual([]);
    expect(["helper", "gone"].map(of)).toEqual([[ABSENT], [ABSENT]]);
    expect(["apart", "noted"].map(of)).toEqual([[NO_BUDGET], [NO_BUDGET]]);
    // A test that another platform alone compiles keeps its name in the file and runs in no job.
    const conditional = (cfg: string) => rustFaults(`#[cfg(${cfg})]\n#[test]\nfn placed() {}`, "placed", "gates");
    const met = ['target_os = "linux"', "unix", 'all(target_os = "linux", target_arch = "x86_64", target_env = "gnu")'];
    expect(met.flatMap(conditional)).toEqual([]);
    for (const cfg of ['target_os = "macos"', 'feature = "slow"', "not(unix)"])
        expect(conditional(cfg)).toEqual(["the test stands under a condition that the jobs' runner is not known to meet"]);
});

test("a Rust file in a directory of tests counts where the directory's target declares its module", () => {
    const file = "crates/daemon/tests/portable_isolation/case5.rs";
    const root = '#[path = "portable_isolation/case4.rs"]\nmod case4;\n// mod case5;\n#[path = "portable_isolation/case5.rs"]\n';
    const of = (source: string | undefined, path = file) => moduleFaults(path, () => source);
    expect(of(`${root}mod case5;\n`)).toEqual([]);
    expect(of(root)).toEqual(["the target of the file's directory declares no module of the file"]);
    expect(of(`${root}mod case55;\n`)).toEqual(["the target of the file's directory declares no module of the file"]);
    expect(of(undefined)).toEqual(["the file's directory has no target of its name"]);
    // A file that is a target itself, or stands under `src/`, has no such line to hold.
    expect(of(undefined, "crates/daemon/tests/eval_fault.rs")).toEqual([]);
    expect(of(undefined, "crates/portable-contract/src/client.rs")).toEqual([]);
});

test("a title counts where a call declares it and the mode manifest runs its file", () => {
    const path = `${E2E}tests/invented.test.ts`;
    const listed = (entry: object) => JSON.stringify({ entries: [{ path: "tests/invented.test.ts", ...entry }] });
    const source =
        '/*\nit("gone", f);\n*/\n// it("off", f);\nit("a" + "b", f);\ndescribe("s", () => {\n  it(\n    "live",\n    f);\n});';
    const of = (title: string, runs: string, manifest: string) => titleFaults(path, source, title, runs, manifest);
    expect(of("live", "gates", listed({}))).toEqual([]);
    for (const title of ["gone", "off", "a", "s"]) expect(of(title, "gates", listed({}))).toEqual([NO_TITLE]);
    expect(of("live", "gates", '{"entries": []}')).toEqual(["the mode manifest lacks the file"]);
    expect(of("live", "gates", listed({ quarantined: "why" }))).toEqual(["the mode manifest quarantines the file"]);
    expect(of("live", "none", listed({ quarantined: "why" }))).toEqual([]);
    // A title that stands and is switched off: by its own call, or by a suite around it for another cause than a
    // prerequisite. The file then ends at status 0 with the test skipped.
    const off =
        'it.skip("own", f);\ntest.todo("later");\nit.skipIf(slow)("cond", f);\ndescribe.skip("d", () => {\n  it("under", f);\n});\n' +
        'describe.skipIf(true)("e", () => {\n  describe("inner", () => {\n    it("deep", f);\n  });\n});\n' +
        'describe.skipIf(!rustPrereqs.ok)("p", () => {\n  it("gated", f);\n});\ndescribe.skipIf(!active)(\n  "q",\n  () => {\n    it("ready", f);\n  });';
    const state = (title: string, runs = "gates") => titleFaults(path, off, title, runs, listed({}));
    for (const title of ["own", "later", "cond", "under", "deep"])
        expect(state(title)).toEqual(["the title is switched off where it stands"]);
    expect(["gated", "ready"].flatMap((title) => state(title))).toEqual([]);
    expect(state("under", "none")).toEqual([]);
    expect(state("inner")).toEqual([NO_TITLE]);
});

test("a fixture counts where it parses with a name", () => {
    const sources = ['{"name": "a case"}', '{"name": ""}', '{"steps": []}', "{"];
    expect(sources.map((source) => fixtureFaults(FIXTURE, source).length)).toEqual([0, 1, 1, 1]);
});
