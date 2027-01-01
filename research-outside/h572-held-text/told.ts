// Outside seat h572: how many later answers pass until a holder is told that a text it holds has moved.
//
// A holder reads `n` records (its Reads answer `content`, so by the client rules it may keep each text for the
// binding's life). A second gateway of the same workspace and principal then corrects some, retires some, and the
// operator erases one. The holder goes on with `later` other requests: Finds for words that none of its held records
// holds, Reads of records it does not hold yet, and, at one place, a Find for the word that the corrected texts hold.
// For each moved pair the run records the first later answer that names it in the member `moved` (the prototype's),
// and the first later Find whose results name its key at another revision (what the tip gives a host that compares).
// At the end the holder reads every pair it held once more, which is the contract's own report.
//
// usage: bun told.ts <out.json> [n=32] [later=40]
import { writeFileSync } from "node:fs";
import { bound, buildOf, endDaemon, host, startedDaemon, type Pair } from "./rig";

const [out, nArg, laterArg] = process.argv.slice(2);
const n = Number(nArg ?? 32);
const later = Number(laterArg ?? 40);
if (!out) throw new Error("usage: bun told.ts <out.json> [n] [later]");

const root = await startedDaemon(`told-${process.pid}`);
const record: any = { build: buildOf(), n, later, at: new Date().toISOString() };
try {
    const holder = await bound(root, "ws-told", "alice", true);
    const other = await bound(root, "ws-told", "alice");
    // The held records, and `later` records that the holder reads only afterwards.
    const held: Pair[] = [];
    for (let i = 0; i < n; i++) {
        const put = await other.put(`Held record ${i}: the cistern valve number ${i} stays shut`);
        held.push({ key: put.answer.key, revision: put.answer.revision });
    }
    const fresh: Pair[] = [];
    for (let i = 0; i < later; i++) {
        const put = await other.put(`Fresh record ${i}: the belfry rope ${i} is waxed`);
        fresh.push({ key: put.answer.key, revision: put.answer.revision });
    }
    for (const pair of held) {
        const read = await holder.read(pair.key, pair.revision);
        if (read.answer.outcome !== "content") throw new Error(`first read: ${read.line}`);
    }
    // The pairs that the answers to those Reads named `unwatched`: the prototype's word for a pair pushed out at its bound.
    const unwatched = new Set(holder.told.filter((entry) => entry.outcome === "unwatched").map((entry) => entry.key));
    // The changes: a quarter corrected, an eighth retired, one erased by the operator.
    const moves: { pair: Pair; kind: string; answer: any; doneAt: number }[] = [];
    const corrected = Math.max(1, Math.floor(n / 4));
    const retired = Math.floor(n / 8);
    for (let i = 0; i < corrected; i++) {
        const answer = (await other.correct(held[i].key, held[i].revision, `Held record ${i}: the quayside valve ${i} stays open`)).answer;
        moves.push({ pair: held[i], kind: "correct", answer, doneAt: performance.now() });
    }
    for (let i = corrected; i < corrected + retired; i++) {
        const answer = (await other.retire(held[i].key, held[i].revision)).answer;
        moves.push({ pair: held[i], kind: "retire", answer, doneAt: performance.now() });
    }
    if (n > corrected + retired) {
        const at = corrected + retired;
        const erased = host(root, ["workspace", "erase-record", "--workspace", "ws-told", "--key", held[at].key, "--operator", "seat-h572"]);
        moves.push({ pair: held[at], kind: "erase", answer: { status: erased.status, out: erased.out.trim(), err: erased.err.trim() }, doneAt: performance.now() });
    }
    // The holder's later requests.
    const toldAt = new Map<string, { answer: number; ms: number }>();
    const impliedAt = new Map<string, number>();
    const movedKeys = new Map(moves.map((move) => [move.pair.key, move]));
    const steps: any[] = [];
    for (let step = 1; step <= later; step++) {
        const before = holder.told.length;
        let called;
        let what: string;
        if (step === Math.ceil(later / 2)) {
            what = "find quayside";
            called = await holder.find("quayside", 32);
        } else if (step % 2 === 1) {
            what = `find lighthouse${step}`;
            called = await holder.find(`lighthouse${step}`, 8);
        } else {
            what = "read fresh";
            called = await holder.read(fresh[step - 1].key, fresh[step - 1].revision);
        }
        const now = performance.now();
        for (const entry of holder.told.slice(before)) {
            if (entry.outcome === "unwatched") {
                unwatched.add(entry.key);
                continue;
            }
            const move = movedKeys.get(entry.key);
            if (!toldAt.has(entry.key)) toldAt.set(entry.key, { answer: step, ms: move ? now - move.doneAt : NaN });
        }
        for (const result of called.answer.results ?? []) {
            const move = movedKeys.get(result.key);
            if (move && result.revision !== move.pair.revision && !impliedAt.has(result.key)) impliedAt.set(result.key, step);
        }
        steps.push({ step, what, outcome: called.answer.outcome ?? called.answer.sources?.[0]?.outcome, ms: called.ms,
            bytes: called.answerBytes, moved: holder.told.length - before });
    }
    // The contract's own report: a Read of each pair the holder held.
    const again: Record<string, number> = {};
    const disagreements: any[] = [];
    for (const pair of held) {
        const read = await holder.read(pair.key, pair.revision);
        again[read.answer.outcome] = (again[read.answer.outcome] ?? 0) + 1;
        const move = movedKeys.get(pair.key);
        const expected = !move ? "content" : move.kind === "correct" ? "changed" : "missing";
        if (read.answer.outcome !== expected) disagreements.push({ pair, kind: move?.kind, read: read.line.slice(0, 300) });
    }
    record.moves = moves.map((move) => ({ key: move.pair.key, kind: move.kind, answer: move.answer,
        toldAtAnswer: toldAt.get(move.pair.key)?.answer ?? null, toldAfterMs: toldAt.get(move.pair.key)?.ms ?? null,
        impliedByFindAtAnswer: impliedAt.get(move.pair.key) ?? null }));
    record.summary = {
        moved: moves.length,
        toldByAnAnswer: [...toldAt.keys()].filter((key) => movedKeys.has(key)).length,
        toldOfAnUnmovedPair: [...toldAt.keys()].filter((key) => !movedKeys.has(key)).length,
        impliedByAFind: impliedAt.size,
        neverToldIn: later,
        namedUnwatched: unwatched.size,
        movedAndNamedUnwatchedAhead: moves.filter((move) => unwatched.has(move.pair.key)).length,
        movedAndNeitherToldNorNamedUnwatched: moves.filter((move) => !unwatched.has(move.pair.key) && !toldAt.has(move.pair.key)).length,
        readAgain: again,
        readsThatDisagreeWithTheChange: disagreements.length,
    };
    record.disagreements = disagreements;
    record.steps = steps;
    await holder.close();
    await other.close();
} finally {
    endDaemon(root);
}
writeFileSync(out, JSON.stringify(record, null, 1) + "\n");
console.log(JSON.stringify(record.summary));
