// The count on Pi's road. For each moment's copy: the places that hold the typed rule's made-up word or its
// correction's (the ground truth, by bytes, deflated columns inflated), the sessions that were shown either in
// their block (from the provider's requests), and what the lookback names from the memory's key.
// usage: bun pi-score.ts <out dir>
import { existsSync, readdirSync, readFileSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { lookback, type Named } from "../lookback.ts";
import { readStore } from "../stores.ts";

const out = process.argv[2];
const run = JSON.parse(readFileSync(join(out, "run.json"), "utf8"));
const OLD = "quorvintha";
const NEW = "zelmuriq";
const lines: string[] = [];
const say = (line: string) => { lines.push(line); console.log(line); };
const labelOf = (id: string) => run.sessions.find((session: any) => session.id === id)?.label ?? id;
const pretty = (place: string) => place.replace(/[0-9a-f]{8}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{12}/g, (id) => labelOf(id)).replace(/mem_([0-9a-f]{6})[0-9a-f]{26}/g, "mem_$1…").replace(/stm_([0-9a-f]{6})[0-9a-f]{26}/g, "stm_$1…");
const list = (places: Iterable<string>) => [...places].map(pretty).sort().join(", ") || "none";

for (const moment of ["1-given", "2-corrected", "3-erased"]) {
    const snap = join(out, `snap-${moment}`);
    if (!existsSync(snap)) continue;
    const store = readStore("P", snap);
    const piFiles: { place: string; text: string }[] = [];
    for (const [dir, tag] of [["pi-sessions", "pi"], ["pi-sessions-other-project", "pi-other"]] as [string, string][]) {
        for (const project of existsSync(join(snap, dir)) ? readdirSync(join(snap, dir)) : []) {
            for (const name of readdirSync(join(snap, dir, project))) {
                const id = name.replace(/^.*_/, "").replace(/\.jsonl$/, "");
                piFiles.push({ place: `${tag}:session-file:${id}`, text: readFileSync(join(snap, dir, project, name), "utf8") });
            }
        }
    }
    // The ground truth by bytes, for the typed rule and for its typed correction.
    const holds = (word: string) => {
        const places = new Set<string>();
        for (const row of store.rows) if (`${row.summary}\n${row.rationale}`.includes(word)) places.add(`P:row:${row.object_id}`);
        for (const artifact of store.artifacts) if (artifact.text.includes(word)) places.add(`P:artifact:${artifact.digest}`);
        for (const session of store.sessions ?? []) if (session.text.includes(word)) places.add(session.place);
        for (const file of piFiles) if (file.text.includes(word)) places.add(file.place);
        return places;
    };
    const old = holds(OLD);
    const corrected = holds(NEW);
    const truth = new Set<string>([...old, ...corrected]);
    // The sessions that were shown the rule or its correction: a request for an answer whose block held it.
    const requests = readFileSync(join(snap, "requests.jsonl"), "utf8").split("\n").filter(Boolean).map((line) => JSON.parse(line));
    const inBlock = (request: any) => request.old_in_block || (request.corrected && request.caller === "conversation" && !String(request.last_user).includes(NEW));
    const shownOld = new Set<string>(requests.filter((request) => request.caller === "conversation" && request.old_in_block && request.session).map((request) => request.session));
    const shown = new Set<string>(requests.filter((request) => request.caller === "conversation" && request.session && inBlock(request)).map((request) => request.session));
    const count = (test: (request: any) => boolean) => requests.filter(test).length;
    say(`== moment ${moment}: ${store.rows.length} Kernel rows, ${(store.sessions ?? []).length} session-and-table texts of the Memory Store, ${piFiles.length} session files of Pi`);
    say(`   places that hold the typed rule (${old.size}): ${list(old)}`);
    say(`   places that hold its typed correction (${corrected.size}): ${list(corrected)}`);
    say(`   the provider's requests that held the typed rule: ${count((r) => r.caller === "conversation" && r.old_in_block)} for an answer with it in the block, ${count((r) => r.caller === "conversation" && r.old && !r.old_in_block)} for an answer with it elsewhere, ${count((r) => r.caller === "memory_capture" && r.old)} of the capture, ${count((r) => r.old && !["conversation", "memory_capture"].includes(r.caller))} other; of ${requests.length} requests in all`);
    say(`   sessions shown the rule in their block (${shownOld.size}): ${[...shownOld].map(labelOf).sort().join(", ")}; shown the rule or its correction (${shown.size}): ${[...shown].map(labelOf).sort().join(", ")}`);
    for (const [name, byWords] of [["by number and a run of 8 words", true], ["by number alone", false]] as [string, boolean][]) {
        const result = lookback(store, run.key, 8, [], [], [], byWords, false, piFiles);
        const named = new Set<string>(result.named.map((entry: Named) => entry.place));
        const right = [...named].filter((place) => truth.has(place));
        const other = [...named].filter((place) => !truth.has(place));
        const missed = [...truth].filter((place) => !named.has(place));
        say(`   lookback ${name} (chain of ${result.chain.length} ids, ${result.sentences} sentences still readable): right ${right.length}, missed ${missed.length}, named and holding neither word ${other.length}`);
        say(`      missed: ${list(missed)}`);
        say(`      named and holding neither word: ${list(other)}`);
        const namedSessions = new Set<string>([...named].filter((place) => place.endsWith(":cache_state")).map((place) => place.split(":")[2]));
        say(`      sessions named by their stored prompt state: ${[...namedSessions].map(labelOf).sort().join(", ") || "none"}; of the ${shown.size} shown: right ${[...namedSessions].filter((id) => shown.has(id)).length}, missed ${[...shown].filter((id) => !namedSessions.has(id)).map(labelOf).join(", ") || "none"}, named and not shown ${[...namedSessions].filter((id) => !shown.has(id)).map(labelOf).join(", ") || "none"}`);
    }
}
writeFileSync(join(out, "score.txt"), `${lines.join("\n")}\n`);
