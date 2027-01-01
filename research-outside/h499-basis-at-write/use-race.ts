// Outside seat h499: against the source's statement O4.3, the moment at which a host uses what it read. A host holds
// n pairs that it found and read earlier and writes a new record made from them. A corrector on a second gateway
// corrects one of the n records at an instant drawn evenly over the host's sequence.
//
// Modes of the host's sequence:
//   rules        the client rules as they stand: a Read of each held pair (a `changed` is followed and the new pair is
//                held), then the `put`. Runs on the tip and on the prototype.
//   rules+basis  the same Reads, then a `put` that names the held pairs as its `basis` (the prototype's member).
//   basis        no Read: the `put` with its `basis` alone.
//
// A round's class, by the instants of the lines on this process's clock and, where two lines overlap, by the order in
// which the store took the two writes (a Find for a term that both texts hold returns the later-written first, which
// the run checks at its start):
//   refreshed   the host held the corrected pair when it sent its `put`: a Read answered `changed` and was followed.
//   stale       the host held the old pair, and the correction took effect ahead of the `put`:
//               `certain` where the correction's `written` answer was read before the `put` was sent,
//               `overlap` where the two lines overlapped and the store took the correction first.
//   ahead       the host held the old pair and the `put` took effect ahead of the correction.
// The statement is not met where a `stale` round's `put` answers `written`: the record was made from a pair that was
// no longer current when the write took effect, and no answer said so.
//
// bun use-race.ts <out.json> <mode> [rounds=400] [seed=499] [sizes=1,4,16]
import { writeFileSync } from "node:fs";
import { bound, endDaemon, quantile, seeded, spin, startedDaemon, HOST, type Called, type Gateway, type Pair } from "./rig";

const [out, mode, roundsArg, seedArg, sizesArg] = process.argv.slice(2);
if (!["rules", "rules+basis", "basis"].includes(mode)) throw new Error("mode: rules | rules+basis | basis");
const rounds = Number(roundsArg ?? 400);
const random = seeded(Number(seedArg ?? 499));
const sizes = (sizesArg ?? "1,4,16").split(",").map(Number);
const reads = mode !== "basis";
const names = mode !== "rules";
/** Milliseconds by which the host's sequence starts behind the round, so a correction can land ahead of it. */
const LEAD = 8;
/** Rounds on one set of records before the next set is written, so no chain grows long. */
const PER_SET = 40;

interface Sequence {
    held: Pair[];
    readAnswers: Called[];
    put: Called;
    beganAt: number;
}

/** The host's sequence over the pairs it holds. */
async function sequence(host: Gateway, holds: Pair[], text: string): Promise<Sequence> {
    const held = holds.map((pair) => ({ ...pair }));
    const readAnswers: Called[] = [];
    const beganAt = performance.now();
    if (reads) {
        for (const pair of held) {
            let read = await host.read(pair.key, pair.revision);
            readAnswers.push(read);
            // The client rule: `changed` is followed at most three times.
            for (let follows = 0; read.answer.outcome === "changed" && follows < 3; follows++) {
                pair.key = read.answer.key;
                pair.revision = read.answer.revision;
                read = await host.read(pair.key, pair.revision);
            }
            if (read.answer.outcome !== "content") throw new Error(`a held pair reads ${read.line}`);
        }
    }
    const put = await host.put(text, names ? held : undefined);
    return { held, readAnswers, put, beganAt };
}

const root = await startedDaemon(`ur-${process.pid}`);
const table: Record<string, unknown> = {};
const samples: unknown[] = [];
try {
    const host = await bound(root, "ws-ur", "p-1");
    const corrector = await bound(root, "ws-ur", "p-1");

    // The check of the order a Find gives: the later-written of two records that hold one term comes first.
    const first = await corrector.put("order check zzorderaa first");
    const second = await corrector.put("order check zzorderaa second");
    const ahead = await host.find("zzorderaa", 2);
    const moved = await corrector.correct(first.answer.key, first.answer.revision, "order check zzorderaa first, corrected");
    const behind = await host.find("zzorderaa", 2);
    const orderHolds =
        ahead.answer.results?.[0]?.key === second.answer.key &&
        behind.answer.results?.[0]?.key === first.answer.key &&
        moved.answer.outcome === "written";
    if (!orderHolds) throw new Error(`a Find does not return the later-written first: ${ahead.line} ${behind.line}`);

    for (const n of sizes) {
        const tally = {
            rounds: 0,
            refreshed: { written: 0, changed: 0, other: 0 },
            stale_certain: { written: 0, changed_naming_the_corrected_pair: 0, other: 0 },
            stale_overlap: { written: 0, changed_naming_the_corrected_pair: 0, other: 0 },
            ahead: { written: 0, changed: 0, other: 0 },
            unsettled: 0,
        };
        const sequenceMs: number[] = [];
        const windowMs: number[] = [];
        let pairs: Pair[] = [];
        let width = 0;
        for (let round = -20; round < rounds; round++) {
            if ((round + 20) % PER_SET === 0) {
                pairs = [];
                for (let j = 0; j < n; j++) {
                    const put = await corrector.put(`set ${round} record ${j} of ${n} at its first text`);
                    if (put.answer.outcome !== "written") throw new Error(`put: ${put.line}`);
                    pairs.push({ key: put.answer.key, revision: put.answer.revision });
                }
            }
            const term = `zzn${n}r${round < 0 ? "w" + -round : round}q`;
            if (round < 0) {
                // Twenty rounds with no corrector give the width of the host's sequence, which the draws below span.
                const alone = await sequence(host, pairs, `made from ${n} pairs ${term}`);
                if (alone.put.answer.outcome !== "written") throw new Error(`warm-up put: ${alone.put.line}`);
                sequenceMs.push(alone.put.answeredAt - alone.beganAt);
                if (round === -1) width = quantile(sequenceMs, 0.5);
                continue;
            }
            const j = Math.floor(random() * n);
            const old = { ...pairs[j] };
            const delay = random() * (LEAD + 1.2 * width);
            const correcting = spin(delay).then(() =>
                corrector.correct(old.key, old.revision, `set record ${j} of ${n} corrected ${term}`),
            );
            const ran = await spin(LEAD).then(() => sequence(host, pairs, `made from ${n} pairs ${term}`));
            const corrected = await correcting;
            if (corrected.answer.outcome !== "written") throw new Error(`correct: ${corrected.line}`);
            const next: Pair = { key: corrected.answer.key, revision: corrected.answer.revision };
            pairs[j] = next;
            tally.rounds++;
            const put = ran.put;
            const outcome = put.answer.outcome as string;
            const namesNext = outcome === "changed" && put.answer.key === next.key && put.answer.revision === next.revision;
            const heldNew = ran.held[j].revision === next.revision && ran.held[j].key === next.key;
            let cls: string;
            if (heldNew) {
                cls = "refreshed";
                const cell = tally.refreshed;
                outcome === "written" ? cell.written++ : outcome === "changed" ? cell.changed++ : cell.other++;
            } else {
                // The host held the old pair when it sent its put. Which write did the store take first?
                let correctionFirst: boolean | undefined;
                if (corrected.answeredAt < put.sentAt) correctionFirst = true;
                else if (put.answeredAt < corrected.sentAt) correctionFirst = false;
                else if (outcome === "written") {
                    const found = await host.find(term, 2);
                    const top = found.answer.results?.[0]?.key;
                    if (found.answer.results?.length === 2 && top === put.answer.key) correctionFirst = true;
                    else if (found.answer.results?.length === 2 && top === next.key) correctionFirst = false;
                } else if (namesNext) correctionFirst = true;
                if (correctionFirst === undefined) {
                    cls = "unsettled";
                    tally.unsettled++;
                } else if (correctionFirst) {
                    cls = corrected.answeredAt < put.sentAt ? "stale_certain" : "stale_overlap";
                    const cell = cls === "stale_certain" ? tally.stale_certain : tally.stale_overlap;
                    outcome === "written" ? cell.written++ : namesNext ? cell.changed_naming_the_corrected_pair++ : cell.other++;
                    if (reads) windowMs.push(put.sentAt - ran.readAnswers[j].answeredAt);
                } else {
                    cls = "ahead";
                    const cell = tally.ahead;
                    outcome === "written" ? cell.written++ : outcome === "changed" ? cell.changed++ : cell.other++;
                }
            }
            if (samples.length < 60 && (cls.startsWith("stale") || cls === "unsettled")) {
                samples.push({
                    n,
                    round,
                    class: cls,
                    corrected_pair: old,
                    correction: { line: corrected.line, sent: corrected.sentAt, answered: corrected.answeredAt },
                    read_of_that_pair: reads
                        ? { line: ran.readAnswers[j].line.slice(0, 160), answered: ran.readAnswers[j].answeredAt }
                        : null,
                    put: { line: put.line, sent: put.sentAt, answered: put.answeredAt },
                });
            }
        }
        table[`n=${n}`] = {
            ...tally,
            sequence_alone_ms: { p50: quantile(sequenceMs, 0.5), p95: quantile(sequenceMs, 0.95) },
            // From the answer of the Read of the corrected pair to the send of the put, in the stale rounds.
            read_to_put_ms_in_stale_rounds: windowMs.length
                ? { p50: quantile(windowMs, 0.5), max: Math.max(...windowMs) }
                : null,
        };
        console.log(`n=${n}`, JSON.stringify(table[`n=${n}`]));
    }
    await Promise.all([host.close(), corrector.close()]);
} finally {
    endDaemon(root);
}
writeFileSync(out, JSON.stringify({ host: HOST, mode, rounds, lead_ms: LEAD, table, samples }, null, 1) + "\n");
