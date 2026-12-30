/**
 * Seat h332: lays two runs of the driver side by side, case by case, by the digests of every request, of the harness's
 * session file at each turn and of the daemon's state at each turn. It says how many cases the same build gave twice.
 *
 * Run from packages/e2e-tests: bun outside-h332/compare.ts <out-dir> <out-dir>
 */
import { readdirSync } from "node:fs";
import { join } from "node:path";
import { type Json, readEvents } from "./lib";

const [first, second] = process.argv.slice(2) as [string, string];
/**
 * The daemon's state as the driver read it. The boundary's anchor names a stored entry by its id; an entry that a
 * second harness process wrote has an id that Pi drew at random, so only the driver's own ids (`m72`) are compared.
 */
const daemonDigest = ({ sha: _sha, rendered, ...rest }: Json): string =>
    JSON.stringify({ ...rest, rendered: String(rendered ?? "").replace(/@(?!m\d+$).*$/, "@an id of Pi's own") });
const digests = (events: Json[]): [string[], string[], string[]] => [
    events.filter((event) => event.ev === "request").map((event) => `t${event.turn}:${(event.view as { sha: string }).sha}`),
    events.filter((event) => event.ev === "turn").map((event) => `t${event.turn}:${(event.file as { sha: string }).sha}`),
    events.filter((event) => event.ev === "turn").map((event) => `t${event.turn}:${daemonDigest(event.daemon as Json)}`),
];
const names = readdirSync(join(first, "cases")).sort();
const apart: string[] = [];
const count = { cases: 0, equal: 0, requests: 0, files: 0, daemons: 0, missing: 0 };
for (const name of names) {
    const a = readEvents(join(first, "cases", name, "events.jsonl"));
    const b = readEvents(join(second, "cases", name, "events.jsonl"));
    if (b.length === 0) {
        count.missing += 1;
        continue;
    }
    count.cases += 1;
    const [ra, fa, da] = digests(a);
    const [rb, fb, db] = digests(b);
    const same = [ra.join() === rb.join(), fa.join() === fb.join(), da.join() === db.join()];
    if (same[0]) count.requests += 1;
    if (same[1]) count.files += 1;
    if (same[2]) count.daemons += 1;
    if (same.every(Boolean)) count.equal += 1;
    else {
        const where = (x: string[], y: string[]) => x.find((value, at) => value !== y[at])?.split(":")[0] ?? (x.length === y.length ? "" : "length");
        apart.push(`${name}: requests ${same[0] ? "equal" : `apart from ${where(ra, rb)}`}, file ${same[1] ? "equal" : `apart from ${where(fa, fb)}`}, daemon ${same[2] ? "equal" : `apart from ${where(da, db)}`}`);
    }
}
console.log(
    `${count.cases} cases in both runs (${count.missing} in the first alone): ${count.equal} equal in every digest; requests equal in ${count.requests}, the session file in ${count.files}, the daemon's state in ${count.daemons}.`,
);
for (const line of apart) console.log(`  ${line}`);
