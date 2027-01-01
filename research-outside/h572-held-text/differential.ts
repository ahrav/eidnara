// Outside seat h572: generated histories in which the member `moved` is held against the contract's own report.
//
// In each history a holder reads m records (so it holds m pairs), a changer of the same workspace and principal makes
// drawn changes (a correction, two corrections of one record, a retirement, a new record, a new record in a
// neighbour's workspace), and after each batch of changes the holder sends one probe: a Find for a word no record
// holds, a Read of a key that was never written (a lookup alone answers it, so the request's own work reads no page),
// or a Read of a record it does not hold yet. Behind the probe a third gateway, the witness, reads every pair the
// holder held ahead of the probe. The changer is idle from the probe to the last witness Read, so the two say the same
// of one state:
//   - a pair the probe's answer names in `moved` must be answered `changed` or `missing` by the witness, with the same
//     current pair (else "named-wrong");
//   - a pair it does not name must be answered `content` (else "missed").
// On the tip no answer has the member, so "missed" counts the moved pairs that the probe's answer left untold.
//
// usage: bun differential.ts <out.json> [histories=100] [seed=572]
import { writeFileSync } from "node:fs";
import { bound, buildOf, endDaemon, seeded, startedDaemon, type Gateway } from "./rig";

const [out, historiesArg, seedArg] = process.argv.slice(2);
const histories = Number(historiesArg ?? 100);
const seed = Number(seedArg ?? 572);
if (!out) throw new Error("usage: bun differential.ts <out.json> [histories] [seed]");
const random = seeded(seed);
const draw = (below: number): number => Math.floor(random() * below);

const root = await startedDaemon(`diff-${process.pid}`);
const totals = { histories, probes: 0, pairsChecked: 0, named: 0, namedRight: 0, namedWrong: 0, missed: 0, movedAtProbe: 0,
    unmovedNamed: 0 };
const byProbe: Record<string, { probes: number; moved: number; named: number; missed: number }> = {};
const byChange: Record<string, number> = {};
const disagreements: any[] = [];
const started = performance.now();
try {
    const neighbour = await bound(root, "ws-neighbour", "bob");
    for (let h = 0; h < histories; h++) {
        const workspace = `ws-d${seed}-${h}`;
        const holder: Gateway = await bound(root, workspace, "alice", true);
        const changer: Gateway = await bound(root, workspace, "alice");
        const witness: Gateway = await bound(root, workspace, "alice");
        // The store's truth as the changer knows it: key -> current revision, or null once retired.
        const truth = new Map<string, number | null>();
        const holding = new Map<string, number>();
        const m = 4 + draw(21);
        for (let i = 0; i < m; i++) {
            const put = await changer.put(`History ${h} record ${i}: the mill sluice ${i} is greased`);
            truth.set(put.answer.key, put.answer.revision);
            const read = await holder.read(put.answer.key, put.answer.revision);
            if (read.answer.outcome !== "content") throw new Error(`first read: ${read.line}`);
            holding.set(put.answer.key, put.answer.revision);
        }
        const unheld: { key: string; revision: number }[] = [];
        const rounds = 3 + draw(6);
        for (let round = 0; round < rounds; round++) {
            const changes = 1 + draw(4);
            for (let c = 0; c < changes; c++) {
                const live = [...truth.entries()].filter(([, revision]) => revision !== null) as [string, number][];
                const kind = ["correct", "correct", "correct-twice", "retire", "put", "neighbour-put"][draw(6)];
                byChange[kind] = (byChange[kind] ?? 0) + 1;
                if (kind === "put" || live.length === 0) {
                    const put = await changer.put(`History ${h} later record ${round}.${c}: the weir gate is oiled`);
                    truth.set(put.answer.key, put.answer.revision);
                    unheld.push({ key: put.answer.key, revision: put.answer.revision });
                } else if (kind === "neighbour-put") {
                    await neighbour.put(`A neighbour's record ${h}.${round}.${c}: the ferry bell is polished`);
                } else {
                    const [key, revision] = live[draw(live.length)];
                    if (kind === "retire") {
                        const done = await changer.retire(key, revision);
                        if (done.answer.outcome !== "written") throw new Error(`retire: ${done.line}`);
                        truth.set(key, null);
                    } else {
                        let at = revision;
                        for (let times = kind === "correct-twice" ? 2 : 1; times > 0; times--) {
                            const done = await changer.correct(key, at, `History ${h} record, corrected at ${round}.${c}.${times}`);
                            if (done.answer.outcome !== "written") throw new Error(`correct: ${done.line}`);
                            at = done.answer.revision;
                        }
                        truth.set(key, at);
                    }
                }
            }
            // The probe.
            const heldAhead = new Map(holding);
            const probeKind = ["find-no-match", "read-never-written", "read-unheld"][draw(3)];
            let probe;
            let probed = probeKind;
            if (probeKind === "read-unheld" && unheld.length > 0) {
                const pair = unheld.pop()!;
                const current = truth.get(pair.key);
                probe = await holder.read(pair.key, pair.revision);
                if (probe.answer.outcome === "content") holding.set(pair.key, pair.revision);
                void current;
            } else if (probeKind === "read-never-written" || probeKind === "read-unheld") {
                probed = "read-never-written";
                probe = await holder.read(`mem_never_written_${h}_${round}`, 1);
            } else {
                probe = await holder.find(`lighthouse${h}x${round}`, 8);
            }
            const entries = new Map<string, any>(((probe.answer.moved ?? []) as any[]).map((entry) => [entry.key, entry]));
            const tally = (byProbe[probed] ??= { probes: 0, moved: 0, named: 0, missed: 0 });
            tally.probes += 1;
            totals.probes += 1;
            for (const [key, revision] of heldAhead) {
                totals.pairsChecked += 1;
                const seen = (await witness.read(key, revision)).answer;
                const moved = seen.outcome === "changed" || seen.outcome === "missing";
                if (moved) {
                    totals.movedAtProbe += 1;
                    tally.moved += 1;
                }
                const entry = entries.get(key);
                if (entry) {
                    totals.named += 1;
                    tally.named += 1;
                    const same = moved && entry.outcome === seen.outcome && entry.revision === revision &&
                        (seen.outcome === "missing" ||
                            (entry.current?.key === seen.key && entry.current?.revision === seen.revision));
                    if (same) totals.namedRight += 1;
                    else {
                        totals.namedWrong += 1;
                        if (!moved) totals.unmovedNamed += 1;
                        disagreements.push({ h, round, probed, kind: "named-wrong", key, revision, entry, witness: seen });
                    }
                    holding.delete(key);
                    // A holder that refreshes reads the pair the entry names, and holds it from then on.
                    if (entry.outcome === "changed" && draw(2) === 0) {
                        const fresh = await holder.read(entry.current.key, entry.current.revision);
                        if (fresh.answer.outcome === "content") holding.set(entry.current.key, entry.current.revision);
                    }
                } else if (moved) {
                    totals.missed += 1;
                    tally.missed += 1;
                    if (disagreements.length < 40) disagreements.push({ h, round, probed, kind: "missed", key, revision, witness: seen });
                    // What a holder of the tip has to do: it learns of the move from its own Read alone.
                    holding.delete(key);
                }
            }
            for (const key of entries.keys()) {
                if (!heldAhead.has(key)) {
                    totals.namedWrong += 1;
                    disagreements.push({ h, round, probed, kind: "named-not-held", entry: entries.get(key) });
                }
            }
        }
        await holder.close();
        await changer.close();
        await witness.close();
    }
    await neighbour.close();
} finally {
    endDaemon(root);
}
const record = { build: buildOf(), seed, at: new Date().toISOString(), seconds: (performance.now() - started) / 1000,
    totals, byProbe, byChange, disagreements };
writeFileSync(out, JSON.stringify(record, null, 1) + "\n");
console.log(JSON.stringify({ totals, byProbe }));
