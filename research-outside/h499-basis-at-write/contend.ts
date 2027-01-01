// Outside seat h499: what the check costs where writers contend, as a database pays for optimistic control. k hosts on k
// gateways of one daemon; each owns one record and corrects it again and again from what the other k - 1 records say.
//   rules  the client rules as they stand: a Read of each other record's pair (each `changed` followed), then the
//          `correct`. Every `correct` is written; the run counts how many were written over a pair that some other
//          host's correction had replaced before the `correct` was sent (its `written` answer already read).
//   rules+basis  the same Reads, then the `correct` with the pairs it holds of the other records as its basis.
//   basis  the `correct` names the other records' pairs as its basis and no Read goes ahead. A `changed` answer names
//          one pair that moved; the host takes that pair (by its key) and sends the correction again under a new
//          `write_id`. Its view of the others is renewed by such answers alone, so each write of another host costs
//          it one refused send.
// Between two writes of its own a host waits `think` milliseconds, drawn evenly from 0 to twice the mean given.
//
// bun contend.ts <out.json> <mode> [seconds=8] [seed=499] [hosts=2,3,4] [think=0,20]
import { writeFileSync } from "node:fs";
import { bound, endDaemon, quantile, seeded, sleep, startedDaemon, HOST, type Gateway, type Pair } from "./rig";

const [out, mode, secondsArg, seedArg, hostsArg, thinkArg] = process.argv.slice(2);
if (!["rules", "rules+basis", "basis"].includes(mode)) throw new Error("mode: rules | rules+basis | basis");
const reads = mode !== "basis";
const names = mode !== "rules";
const seconds = Number(secondsArg ?? 8);
const random = seeded(Number(seedArg ?? 499));
const hostCounts = (hostsArg ?? "2,3,4").split(",").map(Number);
const thinks = (thinkArg ?? "0,20").split(",").map(Number);

const root = await startedDaemon(`ct-${process.pid}`);
const table: Record<string, unknown> = {};
try {
    const gateways: Gateway[] = [];
    for (let at = 0; at < Math.max(...hostCounts); at++) gateways.push(await bound(root, "ws-ct", "p-1"));
    for (const k of hostCounts) {
        for (const think of thinks) {
            // The records of this cell, and each revision a record took with the instant its `written` answer was read.
            const stands: Pair[] = [];
            const took: { revision: number; at: number }[][] = [];
            for (let at = 0; at < k; at++) {
                const put = await gateways[0].put(`cell ${k}/${think}: record ${at} at its first text`);
                stands.push({ key: put.answer.key, revision: put.answer.revision });
                took.push([]);
            }
            const until = performance.now() + seconds * 1000;
            const tally = { written: 0, attempts: 0, written_over_a_replaced_pair: 0, other: 0 };
            const attemptsOf: number[] = [];
            let longest = 0;
            const host = async (me: number) => {
                const gateway = gateways[me];
                const view: Pair[] = stands.map((pair) => ({ ...pair }));
                let tries = 0;
                while (performance.now() < until) {
                    if (reads) {
                        for (let other = 0; other < k; other++) {
                            if (other === me) continue;
                            let read = await gateway.read(view[other].key, view[other].revision);
                            for (let follows = 0; read.answer.outcome === "changed" && follows < 3; follows++) {
                                view[other] = { key: read.answer.key, revision: read.answer.revision };
                                read = await gateway.read(view[other].key, view[other].revision);
                            }
                        }
                    }
                    const others = view.filter((_, at) => at !== me);
                    const text = `record ${me} of ${k} corrected from the others at ${Math.round(performance.now())}`;
                    const sent = await gateway.correct(view[me].key, view[me].revision, text, names ? others : undefined);
                    tries++;
                    tally.attempts++;
                    const answer = sent.answer;
                    if (answer.outcome === "written") {
                        // Was a pair the host held of another record replaced, and that told, before this line was sent?
                        const replaced = view.some(
                            (pair, at) => at !== me && took[at].some((it) => it.revision > pair.revision && it.at < sent.sentAt),
                        );
                        if (replaced) tally.written_over_a_replaced_pair++;
                        view[me] = { key: answer.key, revision: answer.revision };
                        took[me].push({ revision: answer.revision, at: sent.answeredAt });
                        tally.written++;
                        attemptsOf.push(tries);
                        longest = Math.max(longest, tries);
                        tries = 0;
                        if (think > 0) await sleep(random() * 2 * think);
                    } else if (answer.outcome === "changed") {
                        const at = view.findIndex((pair) => pair.key === answer.key);
                        if (at < 0) throw new Error(`a changed answer names no record of the cell: ${sent.line}`);
                        view[at] = { key: answer.key, revision: answer.revision };
                    } else {
                        tally.other++;
                        throw new Error(`a correction answered ${sent.line}`);
                    }
                }
            };
            await Promise.all(Array.from({ length: k }, (_, me) => host(me)));
            const row = {
                ...tally,
                written_a_second: tally.written / seconds,
                attempts_for_one_written: { mean: tally.attempts / Math.max(1, tally.written), p95: quantile(attemptsOf, 0.95), most: longest },
            };
            table[`hosts=${k}, think=${think} ms`] = row;
            console.log(`hosts=${k} think=${think}`, JSON.stringify(row));
        }
    }
    await Promise.all(gateways.map((gateway) => gateway.close()));
} finally {
    endDaemon(root);
}
writeFileSync(out, JSON.stringify({ host: HOST, mode, seconds, table }, null, 1) + "\n");
