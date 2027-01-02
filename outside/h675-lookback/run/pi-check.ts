// Two checks on the Pi road's copies: which sessions sent the requests that held the rule outside the block, and
// whether the lookback's list of the corrected moment names every place that holds a word behind the erase.
import { readdirSync, readFileSync } from "node:fs";
import { join } from "node:path";
import { lookback } from "../lookback.ts";
import { readStore } from "../stores.ts";
const out = process.argv[2];
const run = JSON.parse(readFileSync(join(out, "run.json"), "utf8"));
const labelOf = (id: string) => run.sessions.find((session: any) => session.id === id)?.label ?? id;
const requests = readFileSync(join(out, "snap-3-erased/requests.jsonl"), "utf8").split("\n").filter(Boolean).map((line) => JSON.parse(line));
const elsewhere = requests.filter((r) => r.caller === "conversation" && r.old && !r.old_in_block);
console.log("requests for an answer with the rule outside the block, by session:", JSON.stringify(Object.fromEntries([...new Set(elsewhere.map((r) => labelOf(r.session)))].map((label) => [label, elsewhere.filter((r) => labelOf(r.session) === label).length]))));
const inBlock = requests.filter((r) => r.caller === "conversation" && r.old_in_block);
console.log("requests for an answer with the rule in the block, by session:", JSON.stringify(Object.fromEntries([...new Set(inBlock.map((r) => labelOf(r.session)))].map((label) => [label, inBlock.filter((r) => labelOf(r.session) === label).length]))));
const files = (snap: string) => {
    const texts: { place: string; text: string }[] = [];
    for (const project of readdirSync(join(snap, "pi-sessions"))) for (const name of readdirSync(join(snap, "pi-sessions", project))) texts.push({ place: `pi:session-file:${name.replace(/^.*_/, "").replace(/\.jsonl$/, "")}`, text: readFileSync(join(snap, "pi-sessions", project, name), "utf8") });
    return texts;
};
const before = join(out, "snap-2-corrected");
const after = join(out, "snap-3-erased");
const named = new Set(lookback(readStore("P", before), run.key, 8, [], [], [], true, false, files(before)).named.map((entry) => entry.place));
const store = readStore("P", after);
const truth = new Set<string>();
for (const word of ["quorvintha", "zelmuriq"]) {
    for (const row of store.rows) if (`${row.summary}\n${row.rationale}`.includes(word)) truth.add(`P:row:${row.object_id}`);
    for (const session of store.sessions ?? []) if (session.text.includes(word)) truth.add(session.place);
    for (const file of files(after)) if (file.text.includes(word)) truth.add(file.place);
}
console.log(`behind the erase ${truth.size} places hold a word; the list of the corrected moment (${named.size} places) names ${[...truth].filter((place) => named.has(place)).length} of them; not named: ${[...truth].filter((place) => !named.has(place)).join(", ") || "none"}; named and cleared: ${[...named].filter((place) => !truth.has(place)).length}`);
