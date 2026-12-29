// table.ts GROUP KIND LAB...: one matrix of place by lab for one needle group (as P.word) and one kind of count
// (live: rows of a table's column that hold it; raw: occurrences in a file's bytes; rawFiles: files that hold it;
// git: occurrences in a Git store's objects; objectKinds: artifact objects by kind of text), from <S>/scans/LAB.json.
import { readFileSync } from "node:fs";
import { join } from "node:path";
const S = "/data/tsw/tmp/h232.s3sLaR";
const [group, kind, ...labs] = process.argv.slice(2) as string[];
const scans = labs.map((lab) => JSON.parse(readFileSync(join(S, "scans", `${lab}.json`), "utf8")));
const places = new Set<string>();
for (const scan of scans) for (const place of Object.keys(scan[kind as string]?.[group as string] ?? {})) places.add(place);
const width = Math.max(...[...places].map((place) => place.length), 10);
console.log(`${`${group} ${kind}`.padEnd(width)}  ${labs.map((lab) => lab.padStart(7)).join("")}`);
for (const place of [...places].sort()) {
    console.log(`${place.padEnd(width)}  ${scans.map((scan) => String(scan[kind as string]?.[group as string]?.[place] ?? "-").padStart(7)).join("")}`);
}
