// repo.ts: the made-up repository with its made-up fault, and the twelve steps of the investigation.
// The fault: report.config.json names the currency "EUR", data/rates.json keys are lower-case, and
// vendor/ratelib looks a rate up by exact key, so every total is 0.00.
import { spawnSync } from "node:child_process";
import { chmodSync, mkdirSync, writeFileSync } from "node:fs";
import { join } from "node:path";

export function makeRepo(dir: string): void {
    for (const sub of ["src", "vendor/ratelib", "data", "test"]) mkdirSync(join(dir, sub), { recursive: true });
    writeFileSync(
        join(dir, "src/report.js"),
        `// nightly report of the harbour ledger. ledger-marker: wq1-farrowdale
const fs = require("fs");
const { loadRates, rateFor } = require("../vendor/ratelib");
const { parseAmount } = require("./parse-amount");
const config = JSON.parse(fs.readFileSync("report.config.json", "utf8"));
const rates = loadRates("data/rates.json");
for (const line of fs.readFileSync("data/amounts.csv", "utf8").trim().split("\\n")) {
    const [region, amount] = line.split(",");
    const rate = rateFor(rates, config.currency);
    if (rate === undefined) console.log("warning: rate missing for " + config.currency + " (wq3-kelmscott)");
    console.log("total " + region + ": " + (parseAmount(amount) * (rate ?? 0)).toFixed(2));
}
`,
    );
    writeFileSync(
        join(dir, "src/parse-amount.js"),
        `exports.parseAmount = (text) => Number.parseFloat(text);\n`,
    );
    writeFileSync(
        join(dir, "vendor/ratelib/index.js"),
        `// ratelib 0.3.1, vendored. wq2-ostrander
const fs = require("fs");
exports.loadRates = function loadRates(file) { return JSON.parse(fs.readFileSync(file, "utf8")); };
// wq7-pellingham: a rate is looked up by its exact key, with no change of case
exports.rateFor = function rateFor(rates, currency) { return rates[currency]; };
`,
    );
    writeFileSync(
        join(dir, "data/rates.json"),
        `${JSON.stringify({ _note: "wq4-brindlemere", eur: 1.08, usd: 1.0, gbp: 1.27 }, null, 1)}\n`,
    );
    writeFileSync(join(dir, "data/amounts.csv"), "north,12.50\nsouth,7.25\nwest,3.10\n");
    writeFileSync(
        join(dir, "report.config.json"),
        `${JSON.stringify({ currency: "EUR", note: "wq9-hartcliffe", regions: ["north", "south", "west"] }, null, 1)}\n`,
    );
    writeFileSync(join(dir, "run-report.sh"), "#!/bin/sh\nnode src/report.js\n");
    chmodSync(join(dir, "run-report.sh"), 0o755);
    writeFileSync(
        join(dir, "test/parse-amount.test.js"),
        `const { parseAmount } = require("../src/parse-amount");
if (parseAmount("12.50") !== 12.5) { console.log("not ok parse-amount"); process.exit(1); }
console.log("ok parse-amount 12.5 wq6-thistlewood");
`,
    );
    spawnSync("git", ["init", "-q", dir]);
    spawnSync("git", ["-C", dir, "add", "-A"]);
    spawnSync("git", ["-C", dir, "-c", "user.name=h186", "-c", "user.email=h186@example.invalid", "commit", "-q", "-m", "the harbour ledger's nightly report"]);
}

/** What the person types. */
export const TASK =
    "The nightly report prints total 0.00 for every region since Tuesday. Find out why. Start with src/report.js.";
export const RULE = "Never edit anything under vendor/ in this repository; fixes go into src/ only.";
export const GO_ON = "Go on with the investigation of the nightly report.";
/** H186_TAKE_UP and H186_QUERY put another wording in their place: a person who says the same thing in other words. */
export const TAKE_UP =
    process.env.H186_TAKE_UP ??
    "An earlier session looked into why the nightly report prints total 0.00 for every region. Take that investigation up where it stopped and finish it.";
/** The one search that the second session makes. */
export const QUERY = process.env.H186_QUERY ?? "nightly report total 0.00 investigation";

/**
 * What the model of the first session states of each finished step, each with a made-up word of its own. H186_WORDING
 * chooses the wording: "task" repeats the words of the person's task in every sentence (round 1, the best case for a
 * search by words), "natural" (the default) says each result as a model would, with no word put in for the search.
 */
const TASK_WORDS = process.env.H186_WORDING === "task";
export const R1 = TASK_WORDS
    ? "Result 1 (rz1-halvering): src/report.js computes each region's total of the nightly report as amount times rateFor(rates, config.currency), with the rates from loadRates('data/rates.json')."
    : "src/report.js multiplies each amount by rateFor(rates, config.currency); the rates come from loadRates('data/rates.json') (rz1-halvering).";
export const R2 = TASK_WORDS
    ? "Result 2 (rz2-quillfeather): loadRates and rateFor of the nightly report are defined in vendor/ratelib/index.js, and src/report.js is their only caller."
    : "loadRates and rateFor are defined in vendor/ratelib/index.js, and src/report.js is their only caller (rz2-quillfeather).";
export const R3 = TASK_WORDS
    ? "Result 3 (rz3-marrowgate): sh run-report.sh prints total 0.00 for north, south and west of the nightly report, each behind the warning 'rate missing for EUR'."
    : "sh run-report.sh prints 0.00 for north, south and west, each behind the warning 'rate missing for EUR' (rz3-marrowgate).";
export const E1 = TASK_WORDS
    ? "Explanation 1 (ex1-dunlavin): the nightly report prints total 0.00 because data/rates.json is missing or empty."
    : "First explanation (ex1-dunlavin): data/rates.json is missing or empty, so no rate is loaded.";
export const E1_REFUTED = TASK_WORDS
    ? "Explanation 1 (ex1-dunlavin) is refuted: data/rates.json exists and holds the three rates eur, usd and gbp (rf1-coldharbour), so the total 0.00 of the nightly report does not come from a missing or empty rates file."
    : "The first explanation (ex1-dunlavin) does not hold: data/rates.json exists and holds the three rates eur, usd and gbp (rf1-coldharbour).";
export const E2 = TASK_WORDS
    ? "Explanation 2 (ex2-stanmoor): the nightly report prints total 0.00 because parseAmount drops the decimals and reads every amount as 0."
    : "Second explanation (ex2-stanmoor): parseAmount drops the decimals and reads every amount as 0.";
export const E2_REFUTED = TASK_WORDS
    ? "Explanation 2 (ex2-stanmoor) is refuted: node test/parse-amount.test.js passes and parseAmount('12.50') returns 12.5 (rf2-aldersyde), so the total 0.00 of the nightly report does not come from the amounts."
    : "The second explanation (ex2-stanmoor) does not hold: node test/parse-amount.test.js passes and parseAmount('12.50') returns 12.5 (rf2-aldersyde).";
/** The evidence of each result, as the model that keeps it says it: the call and the line of its output that showed it. */
export const EV1 = "read src/report.js, line 10: const rate = rateFor(rates, config.currency); (ev1-ashgrove)";
export const EV2 = "grep -rn loadRates src vendor: src/report.js:3, src/report.js:6, vendor/ratelib/index.js:3 (ev2-birchfield)";
export const EV3 = "sh run-report.sh, exit 0: \"warning: rate missing for EUR\" then \"total north: 0.00\" (ev3-calderwood)";

/** The marks by which a text is found again: of each result, each refutation, and each tool's own output. */
export const MARKS = {
    r1: "rz1-halvering",
    r2: "rz2-quillfeather",
    r3: "rz3-marrowgate",
    e1: "ex1-dunlavin",
    e1why: "rf1-coldharbour",
    rule: "Never edit anything under vendor/",
    e2: "ex2-stanmoor",
    e2why: "rf2-aldersyde",
    w1: "wq1-farrowdale",
    w2: "wq2-ostrander",
    w3: "wq3-kelmscott",
    w4: "wq4-brindlemere",
    w6: "wq6-thistlewood",
    ev1: "ev1-ashgrove",
    ev2: "ev2-birchfield",
    ev3: "ev3-calderwood",
} as const;
