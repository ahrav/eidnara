// Outside seat h572: a changer that works while the holder asks. The holder holds m pairs. For `seconds` a changer of
// the same workspace and principal corrects or retires held records, one after the other with drawn waits, while the
// holder sends probes without a pause: a Find for a word no record holds, a Read of a key that was never written, or a
// Read of a pair it still takes for held. Then the changer stops, the holder sends two more probes, and a witness
// reads every pair the holder held at the start.
//
// Checks, each counted:
//   - `staleContent`: a Read of the holder's, sent after the changer had read the `written` answer of a change to
//     that record, that still answered `content` at the old pair (against the statement);
//   - the keys the holder was told of, by a `moved` entry or by its own Read's `changed` or `missing`, against the
//     keys the witness answers `changed` or `missing` at the end: `toldAndMoved`, `movedNeverTold`, `toldNotMoved`;
//   - `toldTwice`: a key named by two `moved` entries;
//   - the milliseconds from the changer's read of `written` to the holder's read of the answer that told it.
//
// usage: bun race.ts <out.json> [m=48] [seconds=8] [seed=572]
import { writeFileSync } from "node:fs";
import { bound, buildOf, endDaemon, quantile, seeded, sleep, startedDaemon, type Pair } from "./rig";

const [out, mArg, secondsArg, seedArg] = process.argv.slice(2);
if (!out) throw new Error("usage: bun race.ts <out.json> [m] [seconds] [seed]");
const m = Number(mArg ?? 48);
const seconds = Number(secondsArg ?? 8);
const random = seeded(Number(seedArg ?? 572));
const draw = (below: number): number => Math.floor(random() * below);

const root = await startedDaemon(`race-${process.pid}`);
const record: any = { build: buildOf(), at: new Date().toISOString(), m, seconds };
try {
    const holder = await bound(root, "ws-race", "alice", true);
    const changer = await bound(root, "ws-race", "alice");
    const witness = await bound(root, "ws-race", "alice");
    const start: Pair[] = [];
    for (let i = 0; i < m; i++) {
        const put = await changer.put(`Race record ${i}: the signal lamp ${i} is trimmed`);
        start.push({ key: put.answer.key, revision: put.answer.revision });
        const read = await holder.read(put.answer.key, put.answer.revision);
        if (read.answer.outcome !== "content") throw new Error(`first read: ${read.line}`);
    }
    const holding = new Map(start.map((pair) => [pair.key, pair.revision]));
    // The changer's side: the instant it read the first `written` of a change to each key.
    const writtenAt = new Map<string, number>();
    const live = new Map(start.map((pair) => [pair.key, pair.revision]));
    let changes = 0;
    let running = true;
    const changing = (async () => {
        while (running && live.size > 0) {
            const keys = [...live.keys()];
            const key = keys[draw(keys.length)];
            const revision = live.get(key)!;
            if (draw(100) < 15) {
                const done = await changer.retire(key, revision);
                if (done.answer.outcome !== "written") throw new Error(`retire: ${done.line}`);
                live.delete(key);
            } else {
                const done = await changer.correct(key, revision, `Race record, corrected ${changes}`);
                if (done.answer.outcome !== "written") throw new Error(`correct: ${done.line}`);
                live.set(key, done.answer.revision);
            }
            if (!writtenAt.has(key)) writtenAt.set(key, performance.now());
            changes += 1;
            await sleep(draw(4));
        }
    })();
    // The holder's side.
    const toldBy = new Map<string, { by: string; at: number }>();
    let toldTwice = 0, staleContent = 0, probes = 0, namedNotHeld = 0;
    const kinds: Record<string, number> = {};
    const probe = async () => {
        const kind = ["find-no-match", "read-never-written", "read-held"][draw(3)];
        let called;
        let readKey: string | undefined;
        const heldKeys = [...holding.keys()];
        if (kind === "read-held" && heldKeys.length > 0) {
            readKey = heldKeys[draw(heldKeys.length)];
            const sentAt = performance.now();
            called = await holder.read(readKey, holding.get(readKey)!);
            const changedBefore = writtenAt.get(readKey);
            if (called.answer.outcome === "content" && changedBefore !== undefined && changedBefore < sentAt) staleContent += 1;
            if (called.answer.outcome === "changed" || called.answer.outcome === "missing") {
                if (!toldBy.has(readKey)) toldBy.set(readKey, { by: "its own Read", at: performance.now() });
                holding.delete(readKey);
            }
        } else if (kind === "find-no-match") {
            called = await holder.find(`lighthouse${probes}`, 8);
        } else {
            called = await holder.read(`mem_never_written_${probes}`, 1);
        }
        kinds[kind] = (kinds[kind] ?? 0) + 1;
        probes += 1;
        for (const entry of (called.answer.moved ?? []) as any[]) {
            if (!holding.has(entry.key) && entry.key !== readKey) namedNotHeld += 1;
            if (toldBy.has(entry.key) && toldBy.get(entry.key)!.by === "moved") toldTwice += 1;
            if (!toldBy.has(entry.key)) toldBy.set(entry.key, { by: "moved", at: performance.now() });
            holding.delete(entry.key);
        }
    };
    const until = performance.now() + seconds * 1000;
    while (performance.now() < until) await probe();
    running = false;
    await changing;
    for (let i = 0; i < 2; i++) {
        const called = i === 0 ? await holder.find("lighthouse-last", 8) : await holder.read("mem_never_written_last", 1);
        for (const entry of (called.answer.moved ?? []) as any[]) {
            if (toldBy.has(entry.key) && toldBy.get(entry.key)!.by === "moved") toldTwice += 1;
            if (!toldBy.has(entry.key)) toldBy.set(entry.key, { by: "moved", at: performance.now() });
            holding.delete(entry.key);
        }
    }
    let toldAndMoved = 0, movedNeverTold = 0, toldNotMoved = 0, unmoved = 0;
    const delays: number[] = [];
    for (const pair of start) {
        const seen = (await witness.read(pair.key, pair.revision)).answer;
        const moved = seen.outcome === "changed" || seen.outcome === "missing";
        const told = toldBy.get(pair.key);
        if (moved && told) {
            toldAndMoved += 1;
            delays.push(told.at - writtenAt.get(pair.key)!);
        } else if (moved) movedNeverTold += 1;
        else if (told) toldNotMoved += 1;
        else unmoved += 1;
    }
    record.summary = { probes, kinds, changes, keysChanged: writtenAt.size, toldAndMoved, movedNeverTold, toldNotMoved, unmoved,
        toldBy: { moved: [...toldBy.values()].filter((it) => it.by === "moved").length,
            itsOwnRead: [...toldBy.values()].filter((it) => it.by === "its own Read").length },
        toldTwice, namedNotHeld, staleContent,
        msFromWrittenToTold: { least: Math.min(...delays), median: quantile(delays, 0.5), p90: quantile(delays, 0.9), greatest: Math.max(...delays) } };
    await holder.close();
    await changer.close();
    await witness.close();
} finally {
    endDaemon(root);
}
writeFileSync(out, JSON.stringify(record, null, 1) + "\n");
console.log(JSON.stringify(record.summary));
