// Seat h212's generator of made-up text: the scripted model's script and the typed lines of the old machine's
// five projects. Run with Bun 1.3.14: `bun gen.ts <out dir>`. Nothing here is real: every rule is invented.
import { mkdirSync, writeFileSync } from "node:fs";
import { join } from "node:path";

const OUT = process.argv[2] ?? ".";
mkdirSync(OUT, { recursive: true });
export const PROJECTS = ["tidewatch", "ledgerbook", "quillpress", "harborlight", "saltmarsh"];

const RULES = (p: string): string[] => [
    `Write each ${p} commit message in the imperative mood.`,
    `Print every ${p} timestamp in UTC.`,
    `Name every ${p} migration file with a four-digit prefix.`,
    `Run the linter named quibble before each ${p} push.`,
    `Keep every public ${p} function under forty lines.`,
    `Use the logger named marrow for every ${p} warning.`,
    `Store every ${p} fixture under the folder named tidepool.`,
    `Round every ${p} currency amount to two decimal places.`,
    `Close every ${p} database cursor in a finally block.`,
    `Give each ${p} background job a timeout of thirty seconds.`,
    `Tag every ${p} release with its build number.`,
    `Document every new ${p} flag in the file docs/FLAGS.md.`,
    `Wrap every ${p} network call in the helper named kelpnet.`,
    `Sort every ${p} import block alphabetically.`,
    `Use tabs for indentation in every ${p} Makefile.`,
    `Keep the ${p} staging port at 4610.`,
    `Deploy ${p} only from the branch named main.`,
    `Review every ${p} schema change with a second engineer.`,
    `Write every ${p} error message in lower case.`,
    `Prefix every ${p} environment variable with HBL_.`,
    `Cache the ${p} lookup tables for ten minutes.`,
    `Return every ${p} list endpoint in pages of fifty items.`,
    `Keep the ${p} test database named gullwing.`,
    `Compress every ${p} log archive with zstd.`,
    `Retry every failed ${p} upload three times.`,
    `Name every ${p} feature flag with the prefix ff_.`,
    `Keep the ${p} changelog in the file CHANGES.md.`,
    `Run the slow ${p} suite only on the nightly build.`,
    `Ship every ${p} hotfix behind a feature flag.`,
    `Keep the ${p} API version in the header named X-Tide-Version.`,
];
const CORRECTIONS = (p: string) => [
    { quote: `Keep the ${p} staging port at 4777, not 4610.`, replacesKey: `Keep the ${p} staging port at 4610.` },
    { quote: `Cache the ${p} lookup tables for two minutes, not ten.`, replacesKey: `Cache the ${p} lookup tables for ten minutes.` },
];
// Typed last, while the scripted model answers capture with no JSON: they wait in the queue of the old machine.
const WAITING = (p: string): string[] => [
    `Use the queue named driftwood for every ${p} email job.`,
    `Pin every ${p} container image by its digest.`,
];
const REJECTED = (p: string) => ({
    typed: `We tried caching the ${p} totals in Redis and it double-counted refunds, so record that as a rejected approach.`,
    when: `caching the ${p} totals in Redis`,
    name: "eidnara_memory",
    input: {
        action: "create",
        category: "REJECTED_APPROACH",
        antiMemory: {
            trigger: `speeding up the ${p} totals`,
            rejectedStrategy: `Cache the ${p} totals in Redis.`,
            rejectionReason: "It double-counted refunds.",
        },
    },
});
const NOTE = (p: string) => ({
    typed: `Take a note for later about the flaky ${p} upload test, to look at after the release.`,
    when: `the flaky ${p} upload test`,
    name: "eidnara_note",
    input: { action: "write", content: `Revisit the flaky ${p} upload test after the release.` },
});

const rules: { quote: string; replacesKey?: string }[] = [];
const tools: unknown[] = [];
for (const p of PROJECTS) {
    for (const quote of RULES(p)) rules.push({ quote });
    for (const c of CORRECTIONS(p)) rules.push(c);
    for (const quote of WAITING(p)) rules.push({ quote });
    const r = REJECTED(p);
    const n = NOTE(p);
    tools.push({ when: r.when, name: r.name, input: r.input }, { when: n.when, name: n.name, input: n.input });
    // phase A: 30 rules, the rejected approach, 2 corrections, the note (34 typed lines); phase B: 2 lines that wait.
    const a = [...RULES(p).slice(0, 20), r.typed, ...RULES(p).slice(20), ...CORRECTIONS(p).map((c) => c.quote), n.typed];
    writeFileSync(join(OUT, `turnsA-${p}.txt`), `${a.join("\n")}\n`);
    writeFileSync(join(OUT, `turnsB-${p}.txt`), `${WAITING(p).join("\n")}\n`);
}
// The replacement project of the new machine and a rule typed there (task 8's rule that parts the two roots).
rules.push({ quote: "Keep the tidewatch retry budget at seven attempts." });
rules.push({ quote: "Lock the tidewatch deploy window to Tuesdays." });
rules.push({ quote: "Keep the saltmarsh2 schema in the folder named reedbed." });
const base = { rules, reviews: [], tools };
writeFileSync(join(OUT, "script.json"), JSON.stringify(base, null, 1));
writeFileSync(join(OUT, "script-capture-fails.json"), JSON.stringify({ ...base, captureFails: true }, null, 1));
console.log(`${rules.length} rules, ${tools.length} tool rows, ${PROJECTS.length} projects`);
