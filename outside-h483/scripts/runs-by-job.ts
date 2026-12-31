// Outside seat h483: for each row of the fault registry, the job and the step of .github/workflows/ci.yml whose
// command starts its evidence, by the patterns of the three shares of the Rust tests (read at ef6c644f22) and by the
// parts of the retained end-to-end suite. Prints one line a row.
import { readFileSync } from "node:fs";
import { selectedTestFiles } from "/data/tsw/checkout/packages/e2e-tests/scripts/run-test-selection.ts";
import { rowsOf } from "/data/tsw/checkout/scripts/fault-case-run.ts";

const SHARD_1 = "test (1.98, shard 1/2), step Tests: --lib --bins --examples --benches --test '[a-e]*'";
const SHARD_2 = "test (1.98, shard 2/2), step Tests: --test '[!a-el-r]*'";
const CAMPAIGN = "eval campaign (S0, budgeted), step Tests: --test '[l-r]*'";
const BUDGET = "eval campaign (S0, budgeted), step S0 campaigns: --test eval_fault --run-ignored all";

function shareOf(target: string): string {
    if (/^[a-e]/.test(target)) return SHARD_1;
    return /^[l-r]/.test(target) ? CAMPAIGN : SHARD_2;
}

const parts = (["fixture-1", "fixture-2", "payload"] as const).map(
    (part) => [part, selectedTestFiles("rust", part)] as const,
);

for (const row of rowsOf(readFileSync("/data/tsw/checkout/crates/eval-core/fault-cases.tsv", "utf8"))) {
    const rust = /^crates\/[^/]+\/(tests|src)\/([^/:]+)/.exec(row.evidence);
    const title = /^packages\/e2e-tests\/(tests\/[^:]+)::/.exec(row.evidence);
    let where: string;
    if (row.runs === "none") where = "no job";
    else if (row.runs === "budget") where = BUDGET;
    else if (row.evidence.endsWith(".json")) {
        const build = `; the real build's, portable_build: ${shareOf("portable_build")}`;
        where = `the scripted provider's, scripted: ${shareOf("scripted")}${row.runs === "scripted+build" ? build : ""}`;
    } else if (rust !== null) where = rust[1] === "src" ? SHARD_1 : shareOf((rust[2] ?? "").replace(/\.rs$/, ""));
    else if (title !== null) {
        const part = parts.find(([, files]) => files.includes(title[1] ?? ""))?.[0] ?? "no part";
        where = `native addon package (${part}): bun run --cwd packages/e2e-tests test:rust --part ${part}`;
    } else where = "unknown";
    console.log(`${row.number}\t${row.word}\t${row.runs}\t${where}`);
}
