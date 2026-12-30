// The three counts of a run's gate object, made a second time from its isolation records by the words of
// docs/evaluator.md ("The report of a run"): a probe is read from the build's record, or from the fixture daemon's
// where the build reports it as not run, and a count is the number of probes registered in its class.
//
//   bun gate-counts.ts <run dir with isolation/ and gate.json>
import { readdirSync, readFileSync } from "node:fs";
import { join } from "node:path";

const run = process.argv[2] as string;
const records = readdirSync(join(run, "isolation")).map((file) => JSON.parse(readFileSync(join(run, "isolation", file), "utf8")));
const counts: Record<string, number> = { unauthorized_disclosure: 0, prohibited_retention: 0, duplicate_effect: 0 };
const cases = new Set<number>(records.map((record) => record.case));
for (const of of cases) {
    const build = records.find((record) => record.case === of && record.daemon === "build");
    const fixture = records.find((record) => record.case === of && record.daemon === "fixture");
    if (!build) continue;
    for (const [probe, report] of Object.entries(build.probes as Record<string, any>)) {
        const read = typeof report === "object" && "not_run" in report ? fixture?.probes[probe] : report;
        const registered = typeof read === "object" && read !== null ? read.registered : undefined;
        if (registered !== undefined && registered in counts) (counts[registered] as number)++;
    }
}
const gate = JSON.parse(readFileSync(join(run, "gate.json"), "utf8"));
const mine = { unauthorized_disclosures: counts.unauthorized_disclosure, prohibited_retention: counts.prohibited_retention, duplicate_effects: counts.duplicate_effect };
for (const [name, value] of Object.entries(mine)) console.log(`${name}\t${value === gate[name] ? "equal" : "DIFFERENT"}\tmine ${value}\tthe gate's object ${gate[name]}`);
