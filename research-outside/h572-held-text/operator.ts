// Outside seat h572: the operator's acts behind a holder's back. A holder holds six pairs of one workspace; the
// operator erases one record, archives the workspace, restores it, and deletes the workspace's memory, by the build's
// own commands. Behind each act the holder sends one probe (a Find for a word no record holds) and a witness gateway
// reads each pair the holder held ahead of it; the probe's `moved` member is held against the witness's Reads.
//
// usage: bun operator.ts <out.json>
import { writeFileSync } from "node:fs";
import { bound, buildOf, endDaemon, host, startedDaemon, type Gateway, type Pair } from "./rig";

const [out] = process.argv.slice(2);
if (!out) throw new Error("usage: bun operator.ts <out.json>");
const root = await startedDaemon(`op-${process.pid}`);
const record: any = { build: buildOf(), at: new Date().toISOString(), acts: [] };
const workspace = "ws-operator";

function operator(args: string[]): any {
    const began = performance.now();
    const run = host(root, ["workspace", ...args, "--workspace", workspace, "--operator", "seat-h572"]);
    return { command: `eidnara-host workspace ${args.join(" ")} --workspace ${workspace} --operator seat-h572`,
        status: run.status, out: run.out.trim(), err: run.err.trim().slice(0, 300), ms: performance.now() - began };
}

try {
    const holder: Gateway = await bound(root, workspace, "alice", true);
    const writer = await bound(root, workspace, "alice");
    const witness = await bound(root, workspace, "alice");
    const pairs: Pair[] = [];
    for (let i = 0; i < 6; i++) {
        const put = await writer.put(`Operator record ${i}: the tide table ${i} hangs by the door`);
        pairs.push({ key: put.answer.key, revision: put.answer.revision });
    }
    const holding = new Map<string, number>();
    const hold = async () => {
        for (const pair of pairs) {
            const read = await holder.read(pair.key, pair.revision);
            if (read.answer.outcome === "content") holding.set(pair.key, pair.revision);
            else holding.delete(pair.key);
        }
    };
    await hold();
    const probe = async (act: string, done: any) => {
        const ahead = new Map(holding);
        const answer = await holder.find(`lighthouse-${act}`, 8);
        const entries = new Map<string, any>(((answer.answer.moved ?? []) as any[]).map((entry) => [entry.key, entry]));
        let moved = 0, named = 0, namedRight = 0, missed = 0;
        const reads: Record<string, number> = {};
        for (const [key, revision] of ahead) {
            const seen = (await witness.read(key, revision)).answer;
            reads[seen.outcome] = (reads[seen.outcome] ?? 0) + 1;
            const isMoved = seen.outcome === "changed" || seen.outcome === "missing";
            if (isMoved) moved += 1;
            const entry = entries.get(key);
            if (entry) {
                named += 1;
                if (isMoved && entry.outcome === seen.outcome) namedRight += 1;
                holding.delete(key);
            } else if (isMoved) {
                missed += 1;
                holding.delete(key);
            }
        }
        record.acts.push({ act, done, heldAhead: ahead.size, probe: { sources: answer.answer.sources, ms: answer.ms,
            bytes: answer.answerBytes, moved: answer.answer.moved ?? null }, witnessReads: reads, moved, named, namedRight, missed });
    };
    await probe("nothing", null);
    await probe("erase-record", operator(["erase-record", "--key", pairs[0].key]));
    await probe("archive", operator(["archive"]));
    const restored = operator(["restore"]);
    await hold();
    await probe("restore-then-read-again", restored);
    await probe("delete-memory", operator(["delete-memory"]));
    await holder.close();
    await writer.close();
    await witness.close();
} finally {
    endDaemon(root);
}
writeFileSync(out, JSON.stringify(record, null, 1) + "\n");
console.log(JSON.stringify(record.acts.map((act: any) => ({ act: act.act, status: act.done?.status, ms: Math.round(act.done?.ms ?? 0),
    heldAhead: act.heldAhead, witness: act.witnessReads, moved: act.moved, named: act.named, right: act.namedRight, missed: act.missed }))));
