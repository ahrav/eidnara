// Seat h570: the host's hand-in of its remote's records as references under one principal, with a level mark.
// The host keeps its own list of what it handed in (its ledger, a file), as the contract says; behind each batch that
// is settled it hands in the mark: one reference under MARK_KEY whose `revision` is the remote's position at the
// instant of the batch. The mark is written last, so it never runs ahead of the references.
// Run: bun handin.ts <program> <principal> <to: ISO instant> <ledger file>
//          [--from-mark]      start from the position that the store's own mark holds (one Find), not from the ledger
//          [--from-ledger]    start from the ledger file as it stands (the contract's road); without either: a first hand-in
//          [--no-mark]        hand in no mark behind the batch
//          [--cut=N]          end the gateway's process behind N writes of the batch (no mark, the ledger is not written)
//          [--again]          hand every record of the instant in again at the next order (behind a delete)
import { existsSync, readFileSync, writeFileSync } from "node:fs";
import { Gateway, MARK_KEY, MARK_WORD, T1, copyAt, position, records } from "./lib";

const [program, principal, iso, out, ...rest] = process.argv.slice(2);
if (!program || !principal || !iso || !out) throw new Error("usage: bun handin.ts <program> <principal> <to ISO> <ledger file> [options]");
const has = (name: string) => rest.includes(`--${name}`);
const option = (name: string) => rest.find((word) => word.startsWith(`--${name}=`))?.slice(name.length + 3);
const to = Date.parse(iso) / 1000;
const cut = option("cut") === undefined ? Infinity : Number(option("cut"));
type Entry = { revision: number; order: number; fields: string[] };
type Ledger = { principal: string; instant: string; position: number; mark_order: number; ledger: Record<string, Entry> };
const held: Ledger = (has("from-ledger") || has("from-mark") || has("again")) && existsSync(out)
    ? JSON.parse(readFileSync(out, "utf8"))
    : { principal, instant: "", position: 0, mark_order: 0, ledger: {} };
const gateway = new Gateway(program);
const bound = await gateway.bind(principal, `${principal}-handin`, ["memory", "host_records", "host_references"], ["find", "read", "write"]);
const handle: string = bound.handle;
const started = performance.now();
const outcomes: Record<string, number> = {};
const times: number[] = [];
let writes = 0, finds = 0;
const say = (word: string) => { outcomes[word] = (outcomes[word] ?? 0) + 1; };

// The store's own word on where the index stands: the mark's revision, by one Find for the mark's word.
async function readMark(): Promise<{ position: number | null; ms: number }> {
    const [got, ms] = await gateway.send({ find: { request_id: `m${++finds}`, handle, query: MARK_WORD, sources: ["host_references"], limit: 1, deadline_ms: 5000 } });
    const result = (got.results ?? []).find((one: any) => one.key === MARK_KEY);
    return { position: result ? result.revision : null, ms };
}
async function refer(key: string, revision: number, order: number, fields: string[]): Promise<string> {
    if (writes >= cut) {
        gateway.child.kill(9);
        await gateway.child.exited;
        console.log(`${principal}: the gateway's process was ended behind ${writes} writes of the batch; no mark was handed in and the ledger file was not written`);
        process.exit(0);
    }
    const [got, ms] = await gateway.send({ write: { request_id: `w${++writes}`, handle, source: "host_references", write_id: `${principal}-${key}-${order}`, deadline_ms: 5000, refer: { key, revision, order, fields } } });
    times.push(ms);
    const word = got.outcome ?? got.refusal;
    say(word);
    return word;
}

// Where the batch starts: the instant whose state the index is taken to hold. A first hand-in starts from nothing.
let from: number | null = null;
let told = "a first hand-in";
if (has("from-ledger")) {
    from = held.instant ? Date.parse(held.instant) / 1000 : null;
    told = `from the host's own list, which says ${held.instant || "nothing"} (position ${held.position})`;
}
if (has("from-mark")) {
    const mark = await readMark();
    // The position names the instant for this remote: the earliest instant of that position among the ones of the runs.
    const known = [T1 - 7 * 86400, T1 - 86400, T1].find((instant) => position(instant) === mark.position);
    from = mark.position === null ? null : (known ?? null);
    told = `from the store's mark, which stands at ${mark.position === null ? "no position (no mark)" : mark.position} (read in ${mark.ms.toFixed(2)} ms)`;
    if (mark.position !== null && known === undefined) throw new Error(`the mark's position ${mark.position} is none of the runs' instants`);
}
const again = has("again");
// The batch: every record whose title and state at `to` the index does not hold yet, the oldest first.
let fresh = 0, turned = 0, same = 0;
for (const record of [...records].reverse()) {
    const now = copyAt(record, to);
    if (!now) continue;
    const before = from === null ? null : copyAt(record, from);
    const level = before !== null && before.meta.every((field, at) => field === now.meta[at]);
    if (level && !again) { same += 1; continue; }
    const had = held.ledger[now.key];
    let order = again ? (had?.order ?? 0) + 1 : before === null ? 1 : 2;
    let word = await refer(now.key, now.revision, order, now.meta);
    // A key that stands retired at this order (behind an operator's delete), or that stands at another order with other
    // members, takes the next order, so that this hand-in is the one that stands.
    let tried = word;
    for (let more = 0; (tried === "missing" || tried === "changed") && more < 4; more++) tried = await refer(now.key, now.revision, ++order, now.meta);
    if (tried !== "written") throw new Error(`${now.key}: ${word}, then ${tried}`);
    held.ledger[now.key] = { revision: now.revision, order, fields: now.meta };
    if (before === null) fresh += 1; else turned += 1;
}
// The mark, behind the batch: the remote's position at `to`, at an order above every earlier one of this host.
let markWord = "none";
if (!has("no-mark")) {
    const at = position(to);
    let order = Math.max(held.mark_order + 1, at);
    markWord = await refer(MARK_KEY, at, order, [MARK_WORD]);
    for (let more = 0; (markWord === "missing" || markWord === "changed") && more < 4; more++) {
        order += 1_000_000;
        markWord = await refer(MARK_KEY, at, order, [MARK_WORD]);
    }
    if (markWord !== "written") throw new Error(`the mark: ${markWord}`);
    held.mark_order = order;
}
held.instant = iso;
held.position = position(to);
await gateway.end();
writeFileSync(out, `${JSON.stringify(held)}\n`);
times.sort((a, b) => a - b);
const mid = times.length > 0 ? times[times.length >> 1].toFixed(2) : "-";
const p95 = times.length > 0 ? times[Math.floor(times.length * 0.95)].toFixed(2) : "-";
console.log(`${principal}: ${told}; to ${iso} (position ${position(to)}): ${fresh} records the index lacked, ${turned} whose title or state had changed, ${same} left as they stood; ` +
    `${writes} writes and ${finds} Finds in ${((performance.now() - started) / 1000).toFixed(2)} s; a write: median ${mid} ms, 95th ${p95} ms; outcomes ${JSON.stringify(outcomes)}; the mark: ${markWord}`);
