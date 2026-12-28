// move.ts CONFIG.json OUT.json: the prototype of seat h181. It walks one binding of a first data root through the
// contract's Find and Read (walk.ts) and writes what it read into a binding of a second data root through the
// `write` of three forms that seat h175's prototype adds to the gateway (version 2, operation `write`).
// CONFIG: {src: {dataRoot, bin, versions, bind}, dst: {dataRoot, bin, bind}, walk, writeIds: "derived" | "random", order}
// A derived write id is a digest of the source workspace, key and revision, so a second run of the tool over an
// unchanged source sends every write under the id of its first run.
import { createHash, randomUUID } from "node:crypto";
import { existsSync, readFileSync, writeFileSync } from "node:fs";
import { Gw } from "./gw.ts";
import { walk, walkByList } from "./walk.ts";

const [configPath, out] = process.argv.slice(2) as [string, string];
const config = JSON.parse(await Bun.file(configPath).text());
const started = performance.now();
const src = new Gw(config.src.dataRoot, config.src.bin);
// With `walk.list`, the source is read by the `list` prototype of the seat's branch in place of the crawl by Find.
const byList = Boolean(config.walk?.list);
const bound = await src.bind({ sources: ["memory"], operations: byList ? ["find", "read", "list"] : ["find", "read"], ...config.src.bind, versions: config.src.versions ?? [1] });
const walked = byList ? await walkByList(src, String(bound.handle), config.walk.limit ?? 256) : await walk(src, String(bound.handle), config.walk ?? {});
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
// With `state`, the tool keeps a file of its own beside the contract: for each source key, the destination key and
// revision it wrote and the source revision it read. A source record at another revision is then sent as `correct`,
// and a source key that a Read now answers `missing` as `retire`. Without it every record is a `put`.
type Entry = { to: string; to_revision: number; src_revision: number; retired?: boolean };
const state: Record<string, Entry> = config.state && existsSync(config.state) ? JSON.parse(readFileSync(config.state, "utf8")) : {};
const bump = (word: string) => {
    outcomes[word] = (outcomes[word] ?? 0) + 1;
};
const idOf = (key: string, revision: number, form: string) =>
    config.writeIds === "random" ? randomUUID() : createHash("sha256").update(`h181-move\n${config.src.bind.workspace}\n${key}\n${revision}${form === "put" ? "" : `\n${form}`}`).digest("hex");
for (const record of records) {
    const content = (record.read as { content: { category: string; summary: string; rationale: string } }).content;
    const known = config.state ? state[record.key] : undefined;
    if (known && !known.retired && known.src_revision === record.revision) {
        bump("unchanged, not sent");
        continue;
    }
    const form = known && !known.retired ? "correct" : "put";
    // With `carryStale`, a `put` of a record that the source's Read labeled `outdated` carries that word, which the
    // seat's branch of the write prototype turns into a stale mark on the record it makes.
    const stale = config.carryStale && (record.read as any).provenance.label === "outdated" ? { label: "outdated" } : {};
    const members = form === "correct" ? { correct: { key: (known as Entry).to, revision: (known as Entry).to_revision, ...content } } : { put: { ...content, ...stale } };
    const { answer } = await dst.call("write", { handle: target.handle, write_id: idOf(record.key, record.revision, form), deadline_ms: 5000, ...members });
    const word = `${form}: ${String(answer.outcome ?? answer.refusal)}`;
    bump(config.state ? word : String(answer.outcome ?? answer.refusal));
    if (answer.outcome === "written") state[record.key] = { to: String(answer.key), to_revision: Number(answer.revision), src_revision: record.revision };
    moved.push({ from: record.key, revision: record.revision, label: (record.read as any).provenance.label ?? null, to: answer.key ?? null, to_revision: answer.revision ?? null, outcome: word, form });
}
if (config.state) {
    // what the destination holds of source keys that the walk no longer gave: ask the source once more by key
    const again = new Gw(config.src.dataRoot, config.src.bin);
    const rebound = await again.bind({ sources: ["memory"], operations: ["find", "read"], ...config.src.bind, host_session: `${config.src.bind.host_session}-gone`, versions: config.src.versions ?? [1] });
    for (const [key, entry] of Object.entries(state)) {
        if (entry.retired || walked.records.has(key)) continue;
        const { answer: read } = await again.call("read", { handle: rebound.handle, source: "memory", key, revision: entry.src_revision, deadline_ms: 5000 });
        if (read.outcome !== "missing") {
            bump(`not walked, source answers ${read.outcome}: left`);
            continue;
        }
        const { answer } = await dst.call("write", { handle: target.handle, write_id: idOf(key, entry.src_revision, "retire"), deadline_ms: 5000, retire: { key: entry.to, revision: entry.to_revision } });
        bump(`retire: ${String(answer.outcome ?? answer.refusal)}`);
        if (answer.outcome === "retired") entry.retired = true;
        moved.push({ from: key, revision: entry.src_revision, to: entry.to, outcome: `retire: ${answer.outcome}`, form: "retire" });
    }
    await again.close();
    writeFileSync(config.state, JSON.stringify(state, null, 1));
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
