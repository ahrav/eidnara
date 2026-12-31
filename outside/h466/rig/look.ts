// look.ts <root> <workspace> <source-served.json>: what a version 1 binding of the workspace is served for each
// record's marker, beside what the source served before its archive: the four counts of replay.ts and the texts
// that the source no longer served.
import { Gateway, marker } from "./lib.ts";
const [root, workspace, servedFile] = process.argv.slice(2);
const source: Record<string, { summary: string }[]> = JSON.parse(await Bun.file(servedFile).text());
const gateway = await Gateway.open(root, workspace);
let [right, stale, retired, missing] = [0, 0, 0, 0];
const wrong: string[] = [];
for (const rec of Object.keys(source)) {
  const here = (await gateway.served(marker(Number(rec))))[0];
  const there = source[rec]?.[0]?.summary;
  if (here?.summary === there) {
    if (there !== undefined) right++;
  } else if (here === undefined) missing++;
  else if (there === undefined) (retired++, wrong.push(`${here.key} revision ${here.revision}: ${here.summary}`));
  else (stale++, wrong.push(`${here.key} revision ${here.revision}: ${here.summary}`));
}
await gateway.close();
console.log(JSON.stringify({ workspace, served_as_at_the_source: right, served_though_corrected_since: stale, served_though_retired_since: retired, not_yet_served: missing }));
for (const text of wrong) console.log("  " + text);
