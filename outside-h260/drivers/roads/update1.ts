// update1.ts: a root written by the release's build (payload <R>/relp). A copy of this file, lib.ts and oc.ts with the
// release worktree's paths in place of the checkout's runs from the worktree, so that client, plugin and harness are
// the release's too. 300 memories, 6 typed OpenCode sessions, stop, copy as update-pre.
import { writeFileSync } from "node:fs";
import { join } from "node:path";
import { deliver, launch, log, mkRepo, mkRoot, OUT, openWire, R, ready, start, stop, tallyOf, type Wire, writeMemories } from "./lib";
import { typeSessions } from "./oc";

const NAME = process.argv[2] ?? "upd";
const config = { source_capture: { enabled: true }, memory: { auto_capture: false } };
const root = mkRoot(NAME, config, join(R, "relp"));
const repos = [mkRepo(join(root.base, "pa")), mkRepo(join(root.base, "pb"))];
log("release launcher", launch(root, ["--version"]).stdout.slice(0, 300));
log("release-info", launch(root, ["release-info"]).stdout.slice(0, 400));
start(root);
const wires: Wire[] = [];
for (let k = 0; k < 4; k += 1) wires.push(await openWire(root, repos[k % 2] as string, `h260-${NAME}-s${k}`));
const began = Date.now();
await ready(wires[0] as Wire);
log("store open", `${Date.now() - began} ms behind the start`);
const first = await writeMemories(wires, NAME, 0, 300, (i) => i % 10 === 0 || i % 10 === 5, (i) => i % 50 === 7 || i % 50 === 32);
for (const wire of wires) await wire.close();
log("memories", { ...tallyOf(first.rows), errors: first.errors.slice(0, 5) });
if (first.rows.length !== 300) throw new Error("the memories were not written");
const typed = await typeSessions(root, repos, NAME, 6, 4, config, import.meta.dir.startsWith(R) ? join(R, "rel") : "/data/tsw/checkout");
await stop(root);
writeFileSync(join(OUT, "update.manifest.json"), JSON.stringify({ config, workspaces: repos, written: first.rows, typed }));
deliver(root, "update-pre", "written by the build of the release eidnara-2026.12.28.4 (commit a932e6fb7f44: daemon, payload, plugin client and e2e harness of that worktree): 300 memories (i % 10 in {0, 5} revised, i % 50 in {7, 32} archived) over 2 workspaces, 6 OpenCode sessions of 4 typed messages with source capture on; stopped with the release's launcher", { ...tallyOf(first.rows), errors: first.errors.length, sessions: typed.length, manifest: join(OUT, "update.manifest.json") });
process.exit(0);
