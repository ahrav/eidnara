// cut.ts <root> <workspace> <file> <statements> <marker>...: sends the first <statements> statements of the file's
// replay, as replay.ts makes them, and stops there, as an import that was ended or stopped. Then it prints what
// `workspace show` says of the target and, word for word, the Find and the Read of each marker.
import { Gateway, host, seed, type Written } from "./lib.ts";
const [root, workspace, file, count, ...markers] = process.argv.slice(2);
const lines = (await Bun.file(file).text()).trim().split("\n").map((line) => JSON.parse(line)).slice(1, -1);
const steps: { kind: string; line: any }[] = [];
for (const line of lines) {
  steps.push({ kind: line.replaces ? "correct" : "put", line });
  if (line.state === "retired") steps.push({ kind: "retire", line });
}
const written = new Map<string, Written>();
for (const { kind, line } of steps.slice(0, Number(count))) {
  const memory = { category: line.category, summary: line.summary, rationale: line.rationale, source_kind: line.source_kind, lineage: line.lineage };
  const write =
    kind === "put" ? { put: { name: `from-${line.object_id}`, memory } }
    : kind === "correct" ? { correct: { predecessor: written.get(line.replaces), memory } }
    : { retire: { memory: written.get(line.object_id) } };
  const answer = seed(root, workspace, write, process.env.H466_STAGED ? { under_archive: process.env.H466_STAGED } : {});
  if ("refused" in answer) throw new Error(answer.refused);
  if (kind !== "retire") written.set(line.object_id, answer);
}
console.log(`$ eidnara-host workspace show --workspace ${workspace}   (behind ${count} of ${steps.length} statements)`);
const shown = host(root, ["workspace", "show", "--workspace", workspace]);
console.log(shown.out.trim() + "\n" + shown.err.trim() + `\nexit ${shown.rc}`);
const gateway = await Gateway.open(root, workspace);
for (const marker of markers) {
  const found = await gateway.find(marker);
  console.log(`find "${marker}" -> ${JSON.stringify(found)}`);
  for (const result of found.results ?? []) console.log(`read -> ${JSON.stringify(await gateway.read(result.key, result.revision))}`);
}
await gateway.close();
