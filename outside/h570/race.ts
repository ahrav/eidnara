// Seat h570: the race. One gateway (the prototype's, with its variable) asks a set of questions over and over with the
// remote's position of the questions' instant stated (2302), while a second gateway brings the day-old index of the
// same principal level: the batch's `refer`s with a pause behind each, and the mark last. Each answer is held against
// the level index's answer of the run `level-proto`: an answer that reads `current` must hold the level index's
// records, whenever it was made; the program counts the answers by their word ahead of the mark's write, while it
// was on its way, and behind it.
// Run: bun race.ts <asker's program> <writer's program> <principal> <ledger file> <out file> [--pause=15]
//          [--from-days=1] [--behind=day-proto] [NAME=VALUE ...]   (the index's age in days, and the run of that index)
import { readFileSync, writeFileSync } from "node:fs";
import { Gateway, HOME, MARK_KEY, T1, copyAt, position, questions, records } from "./lib";

const [asker, writer, principal, ledgerFile, out, ...rest] = process.argv.slice(2);
if (!asker || !writer || !principal || !ledgerFile || !out) throw new Error("usage: bun race.ts <asker> <writer> <principal> <ledger> <out> [--pause=15] [NAME=VALUE ...]");
const pause = Number(rest.find((word) => word.startsWith("--pause="))?.slice(8) ?? "15");
const extra = Object.fromEntries(rest.filter((word) => !word.startsWith("--") && word.includes("=")).map((word) => [word.slice(0, word.indexOf("=")), word.slice(word.indexOf("=") + 1)]));
const load = (name: string) => new Map(readFileSync(`${HOME}/runs/${name}.jsonl`, "utf8").trim().split("\n").slice(1).map((line) => JSON.parse(line)).filter((row: any) => row.road === "stated" && row.limit === 32).map((row: any) => [row.q as string, row]));
const keysOf = (res: string[]) => res.filter((one) => one.startsWith("r:") && !one.startsWith(`r:${MARK_KEY}@`)).map((one) => one.slice(0, one.lastIndexOf("@"))).join(" ");
const days = Number(rest.find((word) => word.startsWith("--from-days="))?.slice(12) ?? "1");
const level = load("level-proto"), day = load(rest.find((word) => word.startsWith("--behind="))?.slice(9) ?? "day-proto");
// The questions whose answer the day-old index gives otherwise than the level one, the first 60 of them.
const asked = questions.filter((question) => keysOf(level.get(question.id).res) !== keysOf(day.get(question.id).res)).slice(0, 60);
const from = T1 - days * 86400;
const held = JSON.parse(readFileSync(ledgerFile, "utf8"));
if (held.position !== position(from)) throw new Error(`the ledger stands at ${held.position}, not at ${position(from)}`);

const a = new Gateway(asker, extra);
const b = new Gateway(writer);
const boundA = await a.bind(principal, `${principal}-race-asker`, ["memory", "host_records", "host_references"], ["find", "read"]);
const boundB = await b.bind(principal, `${principal}-race-writer`, ["memory", "host_records", "host_references"], ["find", "read", "write"]);
const rows: string[] = [];
let markSent = Infinity, markAnswered = Infinity, done = false;
const counts = { before: { current: 0, stale: 0, other: 0 }, during: { current: 0, stale: 0, other: 0 }, after: { current: 0, stale: 0, other: 0 } };
let wrongCurrent = 0, currentLevel = 0, staleLevel = 0, partial = 0, finds = 0;
async function ask(): Promise<void> {
    // The questions in turn until one whole turn was made behind the writer's end.
    for (;;) {
        const wasDone = done;
        for (const question of asked) {
            const sent = performance.now();
            const [got] = await a.send({ find: { request_id: `f${++finds}`, handle: boundA.handle, query: question.query, sources: ["memory", "host_records", "host_references"], limit: 32, deadline_ms: 5000, candidates: [{ source: "host_records", key: MARK_KEY, revision: position(T1), fields: [] }] } });
            const back = performance.now();
            const report = got.sources.find((one: any) => one.source === "host_references");
            const res = got.results.map((result: any) => `${result.source === "memory" ? "m" : result.source === "host_records" ? "h" : "r"}:${result.key}@${result.revision}`);
            const isLevel = keysOf(res) === keysOf(level.get(question.id).res);
            const when = back < markSent ? "before" : sent > markAnswered ? "after" : "during";
            const word = report.freshness === "current" ? "current" : report.freshness === "stale" ? "stale" : "other";
            counts[when][word] += 1;
            if (report.outcome !== "complete") partial += 1;
            if (word === "current" && !isLevel) wrongCurrent += 1;
            if (word === "current" && isLevel) currentLevel += 1;
            if (word === "stale" && isLevel) staleLevel += 1;
            rows.push(JSON.stringify({ q: question.id, sent: Number(sent.toFixed(1)), back: Number(back.toFixed(1)), when, outcome: report.outcome, gap: report.gap ?? "", freshness: report.freshness ?? "", level: isLevel }));
        }
        if (wasDone) return;
    }
}
async function write(): Promise<void> {
    await Bun.sleep(400);
    let writes = 0;
    const refer = async (key: string, revision: number, order: number, fields: string[]) => {
        const [got] = await b.send({ write: { request_id: `w${++writes}`, handle: boundB.handle, source: "host_references", write_id: `${principal}-race-${key}-${order}`, deadline_ms: 5000, refer: { key, revision, order, fields } } });
        if (got.outcome !== "written") throw new Error(`${key}: ${JSON.stringify(got)}`);
    };
    for (const record of [...records].reverse()) {
        const now = copyAt(record, T1);
        if (!now) continue;
        const before = copyAt(record, from);
        if (before !== null && before.meta.every((field, at) => field === now.meta[at])) continue;
        await refer(now.key, now.revision, before === null ? 1 : 2, now.meta);
        held.ledger[now.key] = { revision: now.revision, order: before === null ? 1 : 2, fields: now.meta };
        await Bun.sleep(pause);
    }
    markSent = performance.now();
    const order = Math.max(held.mark_order + 1, position(T1));
    await refer(MARK_KEY, position(T1), order, [MARK_KEY]);
    markAnswered = performance.now();
    held.mark_order = order;
    held.instant = new Date(T1 * 1000).toISOString();
    held.position = position(T1);
    console.log(`the writer: ${writes} writes, the mark sent at ${markSent.toFixed(1)} ms and answered at ${markAnswered.toFixed(1)} ms`);
    await Bun.sleep(600);
    done = true;
}
await Promise.all([ask(), write()]);
await a.end();
await b.end();
writeFileSync(ledgerFile, `${JSON.stringify(held)}\n`);
writeFileSync(out, `${rows.join("\n")}\n`);
console.log(`${principal}: ${asked.length} questions asked in turn, ${finds} Finds; by the mark's write: before ${JSON.stringify(counts.before)}, while it was on its way ${JSON.stringify(counts.during)}, behind it ${JSON.stringify(counts.after)}`);
console.log(`answers that read current and hold the level index's records: ${currentLevel}; that read current and do not: ${wrongCurrent}; that read stale and hold the level index's records: ${staleLevel}; reports other than complete: ${partial}`);
