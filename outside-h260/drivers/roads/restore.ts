// restore.ts: the README's way back. A root with memories and typed sessions is stopped and its eidnara/context
// copied with cp -a; started; 100 more memories, 10 older ones retired, one session deleted; stopped; context moved
// away and the copy put back (restore-pre-start); started, 30 s, stopped (restore).
import { spawnSync } from "node:child_process";
import { renameSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { deliver, log, mkRepo, mkRoot, OUT, openWire, start, stop, tallyOf, type Wire, writeMemories } from "./lib";
import { typeSessions } from "./oc";

const NAME = "rst";
const config = { source_capture: { enabled: true }, memory: { auto_capture: false } };
const root = mkRoot(NAME, config);
const repos = [mkRepo(join(root.base, "pa")), mkRepo(join(root.base, "pb"))];
const open = async (label: string): Promise<Wire[]> => {
    const wires: Wire[] = [];
    for (let k = 0; k < 4; k += 1) wires.push(await openWire(root, repos[k % 2] as string, `h260-${NAME}-${label}-s${k}`));
    return wires;
};
const cp = (from: string, to: string) => {
    const copied = spawnSync("cp", ["-a", from, to], { encoding: "utf8" });
    if (copied.status !== 0) throw new Error(`cp -a ${from} ${to}: ${copied.stderr}`);
};

start(root);
let wires = await open("a");
const first = await writeMemories(wires, NAME, 0, 300, (i) => i % 10 === 0 || i % 10 === 5, (i) => i % 50 === 7 || i % 50 === 32);
for (const wire of wires) await wire.close();
log("first batch", { ...tallyOf(first.rows), errors: first.errors.slice(0, 5) });
const typed = await typeSessions(root, repos, NAME, 6, 4, config);
await stop(root);
const context = join(root.dataDir, "eidnara/context");
const kept = join(root.base, "context-copy");
cp(context, kept);
log("copy", `cp -a ${context} ${kept}`);
const manifest: Record<string, unknown> = { config, workspaces: repos, first: first.rows, typed };
deliver(root, "restore-at-copy", "the state the context copy was taken at: 300 memories (every tenth and its +5 revised, i % 50 in {7, 32} archived) over 2 workspaces, 6 OpenCode sessions of 4 typed messages with source capture on; stopped; eidnara/context copied with cp -a to a directory outside the root", { ...tallyOf(first.rows), sessions: typed.length, context_copy: kept });

start(root);
wires = await open("b");
const second = await writeMemories(wires, NAME, 300, 400, () => false, () => false);
const older = first.rows.filter((row) => !row.corrected && !row.retired).filter((_, at) => at % 20 === 3).slice(0, 10);
const retiredOlder: number[] = [];
for (const row of older) {
    const wire = wires.find((candidate) => candidate.projectRoot === row.workspace) as Wire;
    const answer = await wire.memory("archive", `call_${NAME}_${row.i}_retire_later`, { objectId: row.id, reason: "h260 retired behind the copy" });
    if (/"outcome":"applied"/.test(answer)) retiredOlder.push(row.i);
    else log(`archive ${row.i}`, answer.slice(0, 300));
}
for (const wire of wires) await wire.close();
const victim = typed[1] as (typeof typed)[number];
const wire = await openWire(root, victim.workspace, victim.session);
const deleted = await wire.raw({ method: "session.delete" }, 60_000).catch((error: unknown) => `no answer: ${String(error).slice(0, 200)}`);
await wire.close();
log("behind the copy", { ...tallyOf(second.rows), errors: second.errors.slice(0, 5), retired_older: retiredOlder, session_delete: deleted });
await Bun.sleep(5_000);
await stop(root);
Object.assign(manifest, { second: second.rows, retired_older: retiredOlder, deleted_session: victim.session, session_delete: deleted });
writeFileSync(join(OUT, "restore.manifest.json"), JSON.stringify(manifest));
deliver(root, "restore-later", "the later state that the way back discards: behind the copy 100 more memories written, 10 older ones archived, one typed session deleted with the wire's session.delete; 5 s; stopped", { created_later: second.rows.length, retired_older: retiredOlder.length, session_delete: deleted });

const away = join(root.base, "context-later");
renameSync(context, away);
cp(kept, context);
log("swap", `mv ${context} ${away}; cp -a ${kept} ${context}`);
deliver(root, "restore-pre-start", "the later build's context moved away and the cp -a copy put in its place (the rest of the root as the later stop left it); before the start", { manifest: join(OUT, "restore.manifest.json") });
start(root);
await Bun.sleep(30_000);
await stop(root);
deliver(root, "restore", "the root of restore-pre-start started, left running 30 s, stopped", { manifest: join(OUT, "restore.manifest.json") });
process.exit(0);
