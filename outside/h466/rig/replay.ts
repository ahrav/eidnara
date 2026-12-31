// replay.ts: sends the lines of an export's file into a workspace of another data root by the build's seeding statements
// (put, correct, retire: the write that #2304 names for its import), in the file's order, and asks a bound gateway behind
// chosen statements what it then serves for each record's marker, beside what the source served before its archive.
// It is the seat's stand-in for an import, to look at a target while it is written, and no import: it keeps no key.
//
// bun replay.ts --root b --workspace w-dst --file source.mem --source-served source-served.json --out dir
//   [--cuts all|<count>] [--sample <records>] [--neighbor <workspace> --neighbor-records <n>] [--staged <operator>]
import { Gateway, host, marker, seed, type Written } from "./lib.ts";
import { mkdirSync } from "node:fs";

const arg = (name: string, fallback?: string) => {
  const at = process.argv.indexOf(`--${name}`);
  return at < 0 ? fallback : process.argv[at + 1];
};
const root = arg("root")!;
const workspace = arg("workspace")!;
const outdir = arg("out")!;
const staged = arg("staged");
const cutsWanted = arg("cuts", "all")!;
const sample = Number(arg("sample", "0"));
const neighbor = arg("neighbor");
const neighborRecords = Number(arg("neighbor-records", "0"));
mkdirSync(outdir, { recursive: true });

const lines = (await Bun.file(arg("file")!).text()).trim().split("\n").map((line) => JSON.parse(line));
const revisions = lines.slice(1, -1);
const sourceServed: Record<string, { summary: string }[]> = JSON.parse(await Bun.file(arg("source-served")!).text());
const records = Object.keys(sourceServed).length;
const recOf = (summary: string) => Number(/rq(\d{5})x/.exec(summary)?.[1] ?? 0);

// The statements, in the file's order: one for a line, and a retirement behind the line of a retired head. With
// `--order record` each record's lines stand together, a record at the place of its first line.
type Step = { kind: "put" | "correct" | "retire"; line: any };
const steps: Step[] = [];
let ordered = revisions;
if (arg("order", "file") === "record") {
  const next = new Map<string, any>();
  for (const line of revisions) if (line.replaces) next.set(line.replaces, line);
  ordered = [];
  for (const first of revisions.filter((line: any) => !line.replaces))
    for (let line = first; line; line = next.get(line.object_id)) ordered.push(line);
}
for (const line of ordered) {
  steps.push({ kind: line.replaces ? "correct" : "put", line });
  if (line.state === "retired") steps.push({ kind: "retire", line });
}
const askAt = new Set<number>();
if (cutsWanted === "all") for (let i = 1; i <= steps.length; i++) askAt.add(i);
else for (let i = 1; i <= Number(cutsWanted); i++) askAt.add(Math.round((i * steps.length) / Number(cutsWanted)));
const asked: number[] = [];
if (sample > 0 && sample < records) for (let i = 0; i < sample; i++) asked.push(1 + Math.floor((i * records) / sample));
else for (let rec = 1; rec <= records; rec++) asked.push(rec);

const acts: any[] = [];
const act = (args: string[]) => {
  const r = host(root, args);
  acts.push({ line: `eidnara-host ${args.join(" ")}`, rc: r.rc, out: r.out.trim(), err: r.err.trim() });
  return r;
};
if (staged) act(["workspace", "archive", "--workspace", workspace, "--operator", staged]);

const target = await Gateway.open(root, workspace);
const beside = neighbor ? await Gateway.open(root, neighbor) : null;
const neighborLook = async () => {
  const look: Record<string, any> = {};
  for (let rec = 1; rec <= neighborRecords; rec++) look[rec] = await beside!.served(`nb${String(rec).padStart(5, "0")}x`);
  return JSON.stringify(look);
};
const neighborBefore = beside ? await neighborLook() : "";
const neighborShowBefore = neighbor ? act(["workspace", "show", "--workspace", neighbor]).out.trim() : "";

const look = async (cut: number, step: Step | null, elapsed: number) => {
  let [right, stale, retired, missing, more] = [0, 0, 0, 0, 0];
  const wrong: string[] = [];
  for (const rec of asked) {
    const here = await target.served(marker(rec));
    const there = sourceServed[rec]?.[0]?.summary;
    if (here.length > 1) more++;
    const text = here[0]?.summary;
    if (text === there) {
      if (text !== undefined) right++;
    } else if (text === undefined) missing++;
    else if (there === undefined) (retired++, wrong.push(text));
    else (stale++, wrong.push(text));
  }
  let neighborMs = 0;
  let neighborEqual: boolean | null = null;
  if (beside) {
    const t0 = performance.now();
    await beside.served(`nb${String(1 + (cut % neighborRecords)).padStart(5, "0")}x`);
    neighborMs = performance.now() - t0;
    if (cut % 8 === 0 || cut === steps.length) neighborEqual = (await neighborLook()) === neighborBefore;
  }
  return {
    cut,
    statement: step ? step.kind : "none",
    seconds: Number(elapsed.toFixed(3)),
    asked: asked.length,
    served_as_at_the_source: right,
    served_though_corrected_since: stale,
    served_though_retired_since: retired,
    not_yet_served: missing,
    more_than_one_result: more,
    neighbor_find_read_ms: Number(neighborMs.toFixed(2)),
    neighbor_equal: neighborEqual,
    examples: wrong.slice(0, 2),
  };
};

const table: any[] = [await look(0, null, 0)];
const written = new Map<string, Written>();
const refusals: any[] = [];
let spent = 0;
const more = staged ? { under_archive: staged } : {};
for (let i = 0; i < steps.length; i++) {
  const { kind, line } = steps[i];
  const memory = { category: line.category, summary: line.summary, rationale: line.rationale, source_kind: line.source_kind, lineage: line.lineage };
  let write: object;
  if (kind === "put") write = { put: { name: `from-${line.object_id}`, memory } };
  else if (kind === "correct") write = { correct: { predecessor: written.get(line.replaces), memory } };
  else write = { retire: { memory: written.get(line.object_id) } };
  const t0 = performance.now();
  const answer = seed(root, workspace, write, more);
  spent += (performance.now() - t0) / 1000;
  if ("refused" in answer) {
    refusals.push({ step: i + 1, kind, refused: answer.refused });
    if (refusals.length === 1) console.error(`refused at step ${i + 1} (${kind}): ${answer.refused}`);
    if (refusals.length > 3) break;
    continue;
  }
  if (kind !== "retire") written.set(line.object_id, answer);
  if (askAt.has(i + 1)) table.push(await look(i + 1, steps[i], spent));
}
let verified: any = null;
if (staged && refusals.length === 0) {
  // Behind the last statement and ahead of the restore, the target is exported as the source was and the two files are
  // laid side by side: each line without its ids, a replaced line named by its place in the file.
  const file = `${outdir}/target.mem`;
  const exported = act(["workspace", "export", "--workspace", workspace, "--operator", staged, "--to", file]);
  if (exported.rc === 0) {
    const plain = (all: any[]) => {
      const place = new Map<string, number>(all.map((line, at) => [line.object_id, at]));
      return all.map(({ object_id, decision_id, replaces, ...rest }) => JSON.stringify({ ...rest, replaces_line: replaces ? place.get(replaces) : null }));
    };
    const target = (await Bun.file(file).text()).trim().split("\n").map((line) => JSON.parse(line));
    const [theirs, ours] = [plain(revisions), plain(target.slice(1, -1))];
    verified = {
      lines_of_the_source: theirs.length,
      lines_of_the_target: ours.length,
      equal_in_order: JSON.stringify(theirs) === JSON.stringify(ours),
      equal_as_a_set: JSON.stringify([...theirs].sort()) === JSON.stringify([...ours].sort()),
    };
  } else verified = { export_refused: (exported.out + exported.err).trim() };
  const t0 = performance.now();
  act(["workspace", "restore", "--workspace", workspace, "--operator", staged]);
  const restoreMs = performance.now() - t0;
  table.push({ ...(await look(steps.length, null, spent)), statement: "restore", restore_command_ms: Number(restoreMs.toFixed(1)) });
}
const neighborAfter = beside ? await neighborLook() : "";
if (neighbor) acts.push({ neighbor_show_before: neighborShowBefore, neighbor_show_behind: act(["workspace", "show", "--workspace", neighbor]).out.trim() });
act(["workspace", "show", "--workspace", workspace]);
await target.close();
if (beside) await beside.close();

await Bun.write(`${outdir}/table.jsonl`, table.map((row) => JSON.stringify(row)).join("\n") + "\n");
await Bun.write(`${outdir}/acts.json`, JSON.stringify(acts, null, 1));
await Bun.write(`${outdir}/refusals.json`, JSON.stringify(refusals, null, 1));
const cuts = table.filter((row) => row.cut > 0 && row.statement !== "restore");
const withWrong = cuts.filter((row) => row.served_though_corrected_since + row.served_though_retired_since > 0);
console.log(
  JSON.stringify({
    statements: steps.length,
    seconds_of_statements: Number(spent.toFixed(2)),
    cuts_asked: cuts.length,
    cuts_that_serve_a_text_the_source_did_not: withWrong.length,
    most_such_texts_at_one_cut: Math.max(0, ...cuts.map((row) => row.served_though_corrected_since + row.served_though_retired_since)),
    last: table[table.length - 1],
    refusals: refusals.length,
    neighbor_equal_behind: beside ? neighborAfter === neighborBefore : null,
    target_exported_ahead_of_the_restore: verified,
  }),
);
