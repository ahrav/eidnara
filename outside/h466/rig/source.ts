// source.ts <root> <workspace> <events.jsonl> <outdir>: makes the source workspace by the README's seeding statements,
// asks a bound gateway what it serves for each record's marker, then archives the workspace and exports it.
import { Gateway, host, marker, seed, type Written } from "./lib.ts";
import { mkdirSync } from "node:fs";

const [root, workspace, eventsFile, outdir] = process.argv.slice(2);
mkdirSync(outdir, { recursive: true });
const events = (await Bun.file(eventsFile).text()).trim().split("\n").map((line) => JSON.parse(line));
const memory = (summary: string) => ({ category: "FACT", summary, rationale: "", source_kind: "assistant", lineage: "eidnara_memory" });
const head = new Map<number, Written>();
const log: string[] = [];
const t0 = performance.now();
for (const event of events) {
  let write: object;
  if (event.kind === "put") write = { put: { name: `r${event.rec}`, memory: memory(event.summary) } };
  else if (event.kind === "correct") write = { correct: { predecessor: head.get(event.rec), memory: memory(event.summary) } };
  else write = { retire: { memory: head.get(event.rec) } };
  const written = seed(root, workspace, write);
  if ("refused" in written) throw new Error(`refused at ${JSON.stringify(event)}: ${written.refused}`);
  head.set(event.rec, written);
  log.push(JSON.stringify({ event, written }));
}
const seconds = (performance.now() - t0) / 1000;
await Bun.write(`${outdir}/source-writes.jsonl`, log.join("\n") + "\n");

const records = Math.max(...events.map((event: any) => event.rec));
const gateway = await Gateway.open(root, workspace);
const served: Record<string, any> = {};
let live = 0;
for (let rec = 1; rec <= records; rec++) {
  served[rec] = await gateway.served(marker(rec));
  if (served[rec].length > 0) live++;
}
await gateway.close();
await Bun.write(`${outdir}/source-served.json`, JSON.stringify(served, null, 1));

const acts = [];
for (const args of [
  ["workspace", "show", "--workspace", workspace],
  ["workspace", "archive", "--workspace", workspace, "--operator", "op-h466"],
  ["workspace", "export", "--workspace", workspace, "--operator", "op-h466", "--to", `${outdir}/source.mem`],
]) {
  const r = host(root, args);
  acts.push({ line: `eidnara-host ${args.join(" ")}`, rc: r.rc, out: r.out.trim(), err: r.err.trim() });
}
await Bun.write(`${outdir}/source-acts.json`, JSON.stringify(acts, null, 1));
console.log(JSON.stringify({ statements: events.length, seconds: Number(seconds.toFixed(2)), records, served_records: live, acts: acts.map((a) => [a.rc, a.out]) }));
