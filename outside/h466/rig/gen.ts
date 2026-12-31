// gen.ts <records> <seed> <out.jsonl>: a made-up history of one workspace: records that are put, some corrected once or
// twice, some retired, in an order that a seeded generator draws, each record's own steps in their order.
import { marker, prng } from "./lib.ts";

const [records, seedText, out] = [Number(process.argv[2]), Number(process.argv[3]), process.argv[4]];
const next = prng(seedText);
type Event = { at: number; rec: number; kind: "put" | "correct" | "retire"; version: number; summary: string };
const events: Event[] = [];
const words = ["harbor", "ferry", "market", "bridge", "mill", "orchard", "quarry", "lighthouse"];
let corrected = 0;
let retired = 0;
for (let rec = 1; rec <= records; rec++) {
  const draw = next();
  // 50 in 100 stand as put, 25 are corrected once, 10 twice, 15 are retired (5 of them behind a correction).
  const corrections = draw < 0.5 ? 0 : draw < 0.75 ? 1 : draw < 0.85 ? 2 : draw < 0.95 ? 0 : 1;
  const isRetired = draw >= 0.85;
  let at = next() * 0.7;
  const text = (version: number) =>
    `${marker(rec)} wording ${version} of rule ${rec}: the ${words[rec % words.length]} ${version === 0 ? "opens" : version === 1 ? "closes" : "moves"} at ${rec + version}`;
  events.push({ at, rec, kind: "put", version: 0, summary: text(0) });
  for (let version = 1; version <= corrections; version++) {
    at += next() * (1 - at) * 0.6;
    events.push({ at, rec, kind: "correct", version, summary: text(version) });
    corrected++;
  }
  if (isRetired) {
    at += next() * (1 - at) * 0.6;
    events.push({ at, rec, kind: "retire", version: corrections, summary: "" });
    retired++;
  }
}
events.sort((a, b) => a.at - b.at || a.rec - b.rec);
await Bun.write(out, events.map((event) => JSON.stringify(event)).join("\n") + "\n");
console.log(JSON.stringify({ records, events: events.length, corrections: corrected, retired }));
