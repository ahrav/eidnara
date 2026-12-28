// move.ts CONFIG.json OUT.json: the prototype of seat h181. It walks one binding of a first data root through the
// contract's Find and Read (walk.ts) and writes what it read into a binding of a second data root through the
// `write` of three forms that seat h175's prototype adds to the gateway (version 2, operation `write`).
// CONFIG: {src: {dataRoot, bin, versions, bind}, dst: {dataRoot, bin, bind}, walk, writeIds: "derived" | "random", order}
// A derived write id is a digest of the source workspace, key and revision, so a second run of the tool over an
// unchanged source sends every write under the id of its first run.
import { createHash, randomUUID } from "node:crypto";
import { writeFileSync } from "node:fs";
import { Gw } from "./gw.ts";
import { walk } from "./walk.ts";

const [configPath, out] = process.argv.slice(2) as [string, string];
const config = JSON.parse(await Bun.file(configPath).text());
const started = performance.now();
const src = new Gw(config.src.dataRoot, config.src.bin);
const bound = await src.bind({ sources: ["memory"], operations: ["find", "read"], ...config.src.bind, versions: config.src.versions ?? [1] });
const walked = await walk(src, String(bound.handle), config.walk ?? {});
await src.close();
const walkMs = performance.now() - started;

if (!config.dst) {
    // a walk alone: what the source side of a move costs and reaches
    const report = { at: new Date().toISOString(), config, source: { version: bound.version, walked: walked.records.size, stats: walked.stats, requests: src.counts, ms: Math.round(walkMs) }, keys: [...walked.records.keys()] };
    writeFileSync(out, JSON.stringify(report));
    console.log(JSON.stringify({ source: report.source.requests, walked: report.source.walked, walkMs: report.source.ms, findMs: Math.round(walked.stats.findMs), readMs: Math.round(walked.stats.readMs), saturated: walked.stats.saturated, budgetEnded: walked.stats.budgetEnded, outcomes: walked.stats.outcomes, phases: walked.stats.byPhase }));
    process.exit(0);
}
const dst = new Gw(config.dst.dataRoot, config.dst.bin);
const target = await dst.bind({ sources: ["memory"], operations: ["find", "read", "write"], ...config.dst.bind, versions: [1, 2] });
const outcomes: Record<string, number> = {};
const moved: Array<Record<string, unknown>> = [];
const writeStarted = performance.now();
const records = [...walked.records.values()].filter((record) => record.outcome === "content");
if (config.order === "reverse") records.reverse();
for (const record of records) {
    const content = (record.read as { content: { category: string; summary: string; rationale: string } }).content;
    const write_id =
        config.writeIds === "random"
            ? randomUUID()
            : createHash("sha256").update(`h181-move\n${config.src.bind.workspace}\n${record.key}\n${record.revision}`).digest("hex");
    const { answer } = await dst.call("write", { handle: target.handle, write_id, deadline_ms: 5000, put: content });
    const word = String(answer.outcome ?? answer.refusal);
    outcomes[word] = (outcomes[word] ?? 0) + 1;
    moved.push({ from: record.key, revision: record.revision, label: (record.read as any).provenance.label ?? null, to: answer.key ?? null, to_revision: answer.revision ?? null, outcome: word });
}
const writeMs = performance.now() - writeStarted;
await dst.close();
const report = {
    at: new Date().toISOString(),
    config,
    source: { version: bound.version, walked: walked.records.size, with_content: records.length, stats: walked.stats, requests: src.counts, ms: Math.round(walkMs) },
    destination: { version: target.version, outcomes, requests: dst.counts, ms: Math.round(writeMs) },
    total: { requests: src.requests() + dst.requests(), ms: Math.round(performance.now() - started) },
    moved,
};
writeFileSync(out, JSON.stringify(report, null, 1));
console.log(JSON.stringify({ source: report.source.requests, walked: report.source.walked, walkMs: report.source.ms, written: outcomes, writeRequests: report.destination.requests, writeMs: report.destination.ms, total: report.total }));
