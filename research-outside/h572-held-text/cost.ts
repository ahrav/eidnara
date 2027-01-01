// Outside seat h572: what it costs a holder to know that the texts it holds still stand.
//
// For a text size (small: a summary of about 60 bytes; large: a rationale of 100,000 bytes beside it) and a count n
// of held pairs, in a workspace of their own on one daemon, each round takes, in this order:
//   a. `steady`: a Read of a key that was never written, with nothing committed since the round before;
//   b. `held`: a Read of one held pair, which answers `content` (the probe a host sends anyway);
//   c. `neighbour`: the same Read as (a) behind one `put` in another workspace (the store's commit sequence moved,
//      no held pair did);
//   d. `moved`: the same Read behind one correction of one held pair, then the refresh of that pair (on the tip a Read
//      that answers `changed` and a Read of the pair it names; on the prototype a Read of the pair `moved` names);
//   e. `poll`: a Read of every held pair again, the contract's cure on the tip: lines, bytes and milliseconds.
// Each figure is the median over the rounds, with the least and the greatest beside it.
//
// usage: bun cost.ts <out.json> [rounds=15] [sizes=small,large] [counts=1,8,32,128,256]
import { writeFileSync } from "node:fs";
import { bound, buildOf, endDaemon, median, seeded, startedDaemon, sum, type Pair } from "./rig";

const [out, roundsArg, sizesArg, countsArg] = process.argv.slice(2);
if (!out) throw new Error("usage: bun cost.ts <out.json> [rounds] [sizes] [counts]");
const rounds = Number(roundsArg ?? 15);
const sizes = (sizesArg ?? "small,large").split(",");
const counts = (countsArg ?? "1,8,32,128,256").split(",").map(Number);
const words = ["harbor", "ledger", "timber", "orchard", "granary", "lantern", "saddle", "copper", "meadow", "anchor",
    "barrel", "chimney", "ferry", "quarry", "thimble", "walnut"];
const random = seeded(572);
function rationaleOf(bytes: number): string {
    const parts: string[] = [];
    let length = 0;
    while (length < bytes) {
        const word = words[Math.floor(random() * words.length)];
        parts.push(word);
        length += word.length + 1;
    }
    return parts.join(" ").slice(0, bytes);
}
const stat = (values: number[]) => ({ median: median(values), least: Math.min(...values), greatest: Math.max(...values) });

const root = await startedDaemon(`cost-${process.pid}`);
const record: any = { build: buildOf(), at: new Date().toISOString(), rounds, cells: [] };
try {
    const neighbour = await bound(root, "ws-cost-neighbour", "bob");
    for (const size of sizes) {
        for (const n of counts) {
            const workspace = `ws-cost-${size}-${n}`;
            const holder = await bound(root, workspace, "alice", true);
            const changer = await bound(root, workspace, "alice");
            const held: Pair[] = [];
            for (let i = 0; i < n; i++) {
                const rationale = size === "large" ? rationaleOf(100_000) : "";
                const put = await changer.put(`Cost record ${i}: the ${words[i % words.length]} store ${i} is counted on Fridays`, rationale);
                if (put.answer.outcome !== "written") throw new Error(`put: ${put.line.slice(0, 300)}`);
                held.push({ key: put.answer.key, revision: put.answer.revision });
            }
            for (const pair of held) {
                const read = await holder.read(pair.key, pair.revision);
                if (read.answer.outcome !== "content") throw new Error(`first read: ${read.line.slice(0, 300)}`);
            }
            const ms: Record<string, number[]> = { steady: [], held: [], neighbour: [], moved: [], refresh: [], poll: [] };
            const bytes: Record<string, number[]> = { steady: [], held: [], neighbour: [], moved: [], refresh: [], poll: [] };
            let told = 0, refreshLines = 0, pollLines = 0;
            for (let round = 0; round < rounds; round++) {
                const never = `mem_never_written_${size}_${n}_${round}`;
                const steady = await holder.read(never, 1);
                ms.steady.push(steady.ms);
                bytes.steady.push(steady.answerBytes);
                const one = held[round % n];
                const again = await holder.read(one.key, one.revision);
                if (again.answer.outcome !== "content") throw new Error(`held read: ${again.line.slice(0, 300)}`);
                ms.held.push(again.ms);
                bytes.held.push(again.answerBytes);
                await neighbour.put(`A neighbour's record ${size}.${n}.${round}: the ferry bell is polished`);
                const behind = await holder.read(never, 1);
                ms.neighbour.push(behind.ms);
                bytes.neighbour.push(behind.answerBytes);
                // One held pair moves.
                const at = (round * 7) % n;
                const corrected = await changer.correct(held[at].key, held[at].revision,
                    `Cost record ${at}: the ${words[at % words.length]} store ${at} is counted on Mondays, round ${round}`,
                    size === "large" ? rationaleOf(100_000) : "");
                if (corrected.answer.outcome !== "written") throw new Error(`correct: ${corrected.line.slice(0, 300)}`);
                const probe = await holder.read(never, 1);
                ms.moved.push(probe.ms);
                bytes.moved.push(probe.answerBytes);
                const entry = ((probe.answer.moved ?? []) as any[]).find((it) => it.key === held[at].key);
                let refreshMs = 0, refreshBytes = 0;
                if (entry) {
                    told += 1;
                    const fresh = await holder.read(entry.current.key, entry.current.revision);
                    if (fresh.answer.outcome !== "content") throw new Error(`refresh: ${fresh.line.slice(0, 300)}`);
                    refreshMs += fresh.ms; refreshBytes += fresh.answerBytes; refreshLines += 1;
                } else {
                    const first = await holder.read(held[at].key, held[at].revision);
                    if (first.answer.outcome !== "changed") throw new Error(`refresh: ${first.line.slice(0, 300)}`);
                    const fresh = await holder.read(first.answer.key, first.answer.revision);
                    if (fresh.answer.outcome !== "content") throw new Error(`refresh: ${fresh.line.slice(0, 300)}`);
                    refreshMs += first.ms + fresh.ms; refreshBytes += first.answerBytes + fresh.answerBytes; refreshLines += 2;
                }
                ms.refresh.push(refreshMs);
                bytes.refresh.push(refreshBytes);
                held[at] = { key: corrected.answer.key, revision: corrected.answer.revision };
                // The contract's cure on the tip: every held pair read again.
                const polled = [];
                for (const pair of held) polled.push(await holder.read(pair.key, pair.revision));
                if (polled.some((read) => read.answer.outcome !== "content")) throw new Error("a poll met a moved pair");
                ms.poll.push(sum(polled.map((read) => read.ms)));
                bytes.poll.push(sum(polled.map((read) => read.answerBytes)));
                pollLines += polled.length;
            }
            const cell: any = { size, n, told, toldOf: rounds, refreshLinesPerRound: refreshLines / rounds, pollLinesPerRound: pollLines / rounds, ms: {}, bytes: {} };
            for (const name of Object.keys(ms)) {
                cell.ms[name] = stat(ms[name]);
                cell.bytes[name] = stat(bytes[name]);
            }
            record.cells.push(cell);
            console.log(JSON.stringify({ size, n, told, steady: cell.ms.steady.median, held: cell.ms.held.median,
                neighbour: cell.ms.neighbour.median, moved: cell.ms.moved.median, refresh: cell.ms.refresh.median,
                poll: cell.ms.poll.median, pollBytes: cell.bytes.poll.median, movedBytes: cell.bytes.moved.median }));
            await holder.close();
            await changer.close();
        }
    }
    await neighbour.close();
} finally {
    endDaemon(root);
}
writeFileSync(out, JSON.stringify(record, null, 1) + "\n");
