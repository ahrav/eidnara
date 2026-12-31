import { expect, test } from "bun:test";
import { readFileSync } from "node:fs";
import { join } from "node:path";
import { tableFaults } from "./fault-controls";

const ROOT = join(import.meta.dir, "..");
const REGISTRY = "crates/eval-core/fault-cases.tsv";
const CONTROLS = "crates/eval-core/fault-controls.tsv";

function read(path: string): string | undefined {
    try {
        return readFileSync(join(ROOT, path), "utf8");
    } catch {
        return undefined;
    }
}

test("the table of controls fits the registry of the fault cases and the tree", () => {
    expect(tableFaults(read(REGISTRY) ?? "", read(CONTROLS) ?? "", read)).toEqual([]);
});

// An invented registry of three rows that a job runs and one that none runs, and an invented tree of two test files.
const TEST = "crates/invented/tests/crash.rs::a_kill_is_survived";
const OTHER = "packages/invented/tests/off.test.ts::answers as the harness alone";
const CASE = "crates/portable-conformance/fixtures/invented.json";
const UNRUN = "crates/portable-conformance/fixtures/invented-stale.json";
const registered = (word: string, evidence: string, runs: string) =>
    [word, evidence, runs, "An invented row.", "-", "-"].join("\t");
const INVENTED_REGISTRY = [
    registered("crashes", TEST, "gates"),
    registered("disabled", OTHER, "gates"),
    registered("stale-updates", CASE, "scripted+build"),
    registered("stale-updates", UNRUN, "scripted"),
    registered(
        "adapters-and-old-stores",
        "crates/invented/tests/old.rs::opens_an_old_store",
        "gates",
    ),
].join("\n");
const TREE: Record<string, string> = {
    "crates/invented/tests/crash.rs": 'if !fault_control("no-kill") { child.kill(); }',
    "packages/invented/tests/off.test.ts": 'const off = !faultControl("left-on");',
};
const controlled = (evidence: string, control: string, expects = "fails") =>
    [evidence, control, "An invented twin.", expects].join("\t");
const SOUND = [
    controlled(TEST, "no-kill"),
    controlled(OTHER, "left-on"),
    controlled(CASE, "drop:3"),
];
const faultsOf = (...rows: string[]) =>
    tableFaults(INVENTED_REGISTRY, rows.join("\n"), (path) => TREE[path]);

test("a sound table has no fault, with a row of no control and one that is known to pass", () => {
    expect(faultsOf(...SOUND)).toEqual([]);
    expect(faultsOf(controlled(TEST, "-", "-"), ...SOUND.slice(1))).toEqual([]);
    expect(faultsOf(controlled(TEST, "no-kill", "passes:#2603"), ...SOUND.slice(1))).toEqual([]);
    expect(faultsOf(...SOUND, controlled(UNRUN, "drop:1"))).toEqual([]);
});

const NO_ROW = "the registry has no such row";
const KIND = "its control does not fit its kind of evidence";
const EXPECTS = "it expects neither `fails` nor `passes:` with an issue";

// Each table is sound but for its last row, which stands in the place of the sound row of the same evidence.
test.each([
    [
        "a row of three fields",
        TEST,
        [TEST, "no-kill", "A twin."].join("\t"),
        "the row is not four filled fields",
    ],
    [
        "an empty twin",
        TEST,
        [TEST, "no-kill", "", "fails"].join("\t"),
        "the row is not four filled fields",
    ],
    ["an evidence that the registry lacks", "", controlled(`${TEST}_twice`, "no-kill"), NO_ROW],
    ["a case file with a word", CASE, controlled(CASE, "no-correction"), KIND],
    ["a test with an edit", TEST, controlled(TEST, "drop:3"), KIND],
    ["an edit of no known verb", CASE, controlled(CASE, "move:3"), KIND],
    [
        "a word that the test's file lacks",
        TEST,
        controlled(TEST, "no-crash"),
        "its test's file does not hold the word of its control",
    ],
    [
        "a test whose file is absent",
        OTHER,
        controlled(OTHER.replace("off.test", "on.test"), "left-on"),
        NO_ROW,
    ],
    ["an expectation of another word", TEST, controlled(TEST, "no-kill", "passes"), EXPECTS],
    ["a pass with no issue", TEST, controlled(TEST, "no-kill", "passes:unfiled"), EXPECTS],
    [
        "no control and an expectation",
        TEST,
        controlled(TEST, "-"),
        "a row with no control expects nothing",
    ],
])("a planted table fails with its row named: %s", (_, replaced, planted, fault) => {
    const rest = SOUND.filter((row) => !row.startsWith(`${replaced}\t`) || replaced === "");
    const [evidence] = planted.split("\t");
    const left = replaced === "" || evidence === replaced ? [] : [replaced];
    const unheld = left.map(
        (gone) =>
            `${gone === TEST ? "crashes" : "disabled"} ${gone}: a job runs it, and the table holds no row for it`,
    );
    expect(faultsOf(...rest, planted)).toEqual([`${evidence}: ${fault}`, ...unheld]);
});

test("a planted table fails with the rows named: an evidence twice, and a row that a job runs left out", () => {
    const twice = faultsOf(...SOUND, controlled(OTHER, "left-on"));
    expect(twice).toEqual([`${OTHER}: an earlier row names the same evidence`]);
    const without = (evidence: string) =>
        faultsOf(...SOUND.filter((row) => !row.startsWith(`${evidence}\t`)));
    const left = "a job runs it, and the table holds no row for it";
    expect(without(TEST)).toEqual([`crashes ${TEST}: ${left}`]);
    expect(without(CASE)).toEqual([`stale-updates ${CASE}: ${left}`]);
});
