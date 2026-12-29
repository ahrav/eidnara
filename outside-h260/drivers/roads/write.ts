// write.ts <name> <count> [wires per workspace] [budget seconds] [config json]
// Writes <count> memories through executeEidnaraMemory (kernel.commit) over 2 workspaces; every tenth is revised
// once, every fiftieth (i % 50 == 7) is archived. Stops creating when the budget is spent.
import { writeFileSync } from "node:fs";
import { join } from "node:path";
import { CATEGORIES, deliver, log, mkRepo, mkRoot, OUT, openWire, start, stop, text, type Wire } from "./lib";

const [name, countArg, wiresArg, budgetArg, configArg] = process.argv.slice(2) as string[];
const count = Number(countArg);
const perWorkspace = Number(wiresArg ?? 8);
const budgetMs = Number(budgetArg ?? 1500) * 1000;
const root = mkRoot(name, configArg ? JSON.parse(configArg) : undefined);
start(root);
const repos = [mkRepo(join(root.base, "pa")), mkRepo(join(root.base, "pb"))];
const wires: Wire[] = [];
for (const [w, repo] of repos.entries())
    for (let k = 0; k < perWorkspace; k += 1) wires.push(await openWire(root, repo, `h260-${name}-w${w}-s${String(k).padStart(2, "0")}`));

const began = Date.now();
const tally = { created: 0, corrected: 0, retired: 0, errors: 0 };
const written: { i: number; workspace: string; session: string; id: string; corrected?: string; retired?: boolean }[] = [];
const errors: string[] = [];
const ok = (answer: string, what: string): boolean => {
    if (answer.startsWith("{") && /"outcome":"(applied|already applied)"/.test(answer)) return true;
    tally.errors += 1;
    if (errors.length < 20) errors.push(`${what}: ${answer.slice(0, 300)}`);
    return false;
};
let stopCreating = false;
const BLOCK = 50;
/** Memory i belongs to workspace i % 2 and to wire (i >> 1) % perWorkspace of it. */
async function run(wire: Wire, mine: number[]): Promise<void> {
    for (let at = 0; at < mine.length && !stopCreating; at += BLOCK) {
        const block = mine.slice(at, at + BLOCK);
        const made: typeof written = [];
        for (const i of block) {
            if (Date.now() - began > budgetMs) {
                stopCreating = true;
                break;
            }
            const call = `call_${name}_${i}`;
            const answer = await wire.memory("create", call, { category: CATEGORIES[i % CATEGORIES.length], content: text(name, i) });
            if (!ok(answer, `create ${i}`)) continue;
            tally.created += 1;
            made.push({ i, workspace: wire.projectRoot, session: wire.sessionId, id: wire.objectId(call) });
            if (tally.created % 1000 === 0) log("created", { created: tally.created, seconds: (Date.now() - began) / 1000 });
        }
        for (const row of made) {
            if (row.i % 10 === 0) {
                const call = `call_${name}_${row.i}_fix`;
                const answer = await wire.memory("revise", call, { objectId: row.id, content: text(name, row.i, true) });
                if (ok(answer, `revise ${row.i}`)) {
                    tally.corrected += 1;
                    row.corrected = wire.objectId(call);
                }
            } else if (row.i % 50 === 7) {
                const answer = await wire.memory("archive", `call_${name}_${row.i}_retire`, { objectId: row.id, reason: "h260 retired by the driver" });
                if (ok(answer, `archive ${row.i}`)) {
                    tally.retired += 1;
                    row.retired = true;
                }
            }
        }
        written.push(...made);
    }
}
const lists: number[][] = wires.map(() => []);
for (let i = 0; i < count; i += 1) (lists[(i % 2) * perWorkspace + ((i >> 1) % perWorkspace)] as number[]).push(i);
await Promise.all(wires.map((wire, at) => run(wire, lists[at] as number[])));
const seconds = (Date.now() - began) / 1000;
const commits = tally.created + tally.corrected + tally.retired;
const rate = { seconds, memories_per_second: tally.created / seconds, commits_per_second: commits / seconds };
log("done", { ...tally, ...rate, errors_sample: errors });
for (const wire of wires) await wire.close();
await stop(root);
written.sort((a, b) => a.i - b.i);
writeFileSync(join(OUT, `${name}.manifest.json`), JSON.stringify({ name, workspaces: repos, sessions: wires.map((w) => w.sessionId), tally, rate, written }));
deliver(root, name, `${tally.created} memories written with executeEidnaraMemory create (kernel.commit insert_decision) over 2 workspaces (git repositories pa, pb) on ${wires.length} routes; every tenth (i % 10 == 0) revised once (supersede_decision), every fiftieth (i % 50 == 7) archived (retire_decision); stopped with the launcher`, { ...tally, ...rate, asked: count, manifest: join(OUT, `${name}.manifest.json`) });
process.exit(0);
