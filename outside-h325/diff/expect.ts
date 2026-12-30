// What the document has a build answer to each line of the corpus, as this host reads it: `malformed:<id or ->` or
// `not malformed`. `bun run expect.ts <corpus.tsv> <out.tsv> pinned|source`
import { check, yieldedId } from "../src/requests.ts";
import { parse } from "../src/json.ts";
const [corpus, outPath, build] = process.argv.slice(2);
const rows = (await Bun.file(corpus!).text()).split("\n").filter((l) => l.includes("\t"));
const out = rows.map((row) => {
  const [line, label] = row.split("\t") as [string, string];
  const c = check(line);
  let verdict = c.ok ? "not malformed" : `malformed:${c.id ?? "-"}`;
  if (c.ok) {
    const body = JSON.parse(line)[c.op];
    // A build of release 1 serves version 1 alone: it refuses a line of version 2 with the id the line yields,
    // and every Find that carries `candidates`.
    if (build === "pinned" && (["reach", "end", "write", "capture"].includes(c.op) || (c.op === "find" && "candidates" in body))) verdict = `malformed:${yieldedId(parse(line)) ?? "-"}`;
    if (build === "source") {
      // The build of the release's source: candidates only for `host_records`; no `work` and no `result` of a capture.
      if (c.op === "find" && "candidates" in body && !(body.sources.includes("host_records") && body.candidates.every((e: any) => e.source === "host_records"))) verdict = `malformed:${c.id}`;
      if (c.op === "capture" && !("offer" in body)) verdict = `malformed:${c.id}`;
    }
  }
  return `${verdict}\t${label}`;
});
await Bun.write(outPath!, out.join("\n") + "\n");
