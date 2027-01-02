// The prototype: a read-only lookback for one memory's key. It starts at the key and never at a text that the
// operator types: it reads what the record's revisions say while they still stand, and then names every place
// that it can reach from there.
//   by number: the record's chain of corrections, the statement records that name it, rows and exported lines
//              elsewhere that carry one of its ids;
//              every row, line and file whose text names one of its ids (a writer that carried the number), and
//              the artifact files that the store's own records tie to a row that was named, and what the Memory
//              Store holds of a session in a table (its stored prompt state, its messages, its summaries);
//   by words:  every row, artifact file, exported line and saved file that holds a run of K words of one of the
//              record's own sentences (letters and digits in lower case, everything else one space);
//   by a word that came with it (only with --came-with): every other row that holds a word which no row of the
//              root held before the record's first revision. The mock recall counts this list apart: it named
//              more wrong places than right ones, and it is kept here only so that the count can be made again.
// usage: bun lookback.ts (--root <label>=<data root> | --from-file <label>=<exported file>) --key <object id> [--k <words>] [--came-with]
//            [--other-root <label>=<data root>]... [--file <label>=<exported file>]... [--saved <label>=<json file>]... [--text <label>=<any text file>]...
import { readFileSync } from "node:fs";
import { grams, readExport, readStore, storeFromExport, words, type Row, type Store } from "./stores.ts";

export interface Named { place: string; how: "number" | "words" | "came-with"; shared?: number; word?: string; state?: string }

function argument(name: string): string[] {
    const values: string[] = [];
    for (let at = 2; at < process.argv.length; at++) if (process.argv[at] === name) values.push(process.argv[at + 1]);
    return values;
}

const labelled = (value: string): [string, string] => [value.slice(0, value.indexOf("=")), value.slice(value.indexOf("=") + 1)];

/** What a captured record's text says of the user's own words: the product puts "User stated: " ahead of them. */
const own = (text: string) => text.replace(/^User stated: /, "");

export function lookback(home: Store, key: string, k: number, others: Store[], files: [string, string][], saved: [string, string][], byWords = true, cameWithToo = false, extra: { place: string; text: string }[] = []): { chain: string[]; sentences: number; named: Named[] } {
    const byId = new Map(home.rows.map((row) => [row.object_id, row]));
    const start = byId.get(key);
    if (!start) return { chain: [], sentences: 0, named: [] };
    // By number, inside the store: the chain both ways, then the statement records that name a member of it.
    const chain = new Set<string>([key]);
    for (let grew = true; grew; ) {
        grew = false;
        for (const row of home.rows) {
            const linked = (chain.has(row.object_id) && row.superseded_by && !chain.has(row.superseded_by) && row.superseded_by) || (row.superseded_by && chain.has(row.superseded_by) && !chain.has(row.object_id) && row.object_id);
            if (linked) { chain.add(linked); grew = true; }
        }
    }
    const backing = home.rows.filter((row) => row.backs !== null && chain.has(row.backs)).map((row) => row.object_id);
    const numbers = new Set<string>([...chain, ...backing]);
    const named: Named[] = [];
    const state = (row: Row) => (row.invalidated === null ? "live" : "ended");
    const placeOf = (store: Store, row: Row) => row.place ?? `${store.label}:row:${row.object_id}`;
    for (const id of numbers) named.push({ place: placeOf(home, byId.get(id)!), how: "number", state: state(byId.get(id)!) });

    // The record's own sentences, from every revision whose text still stands.
    const sources = [...chain].map((id) => byId.get(id)!).filter(Boolean).flatMap((row) => row.text.split("\n").map(own)).filter((text) => words(text).length >= k);
    const sourceGrams = new Set<string>();
    for (const text of sources) for (const gram of grams(text, k)) sourceGrams.add(gram);
    const sharedGrams = (text: string) => { let count = 0; for (const gram of grams(text, k)) if (sourceGrams.has(gram)) count += 1; return count; };

    // Words that came into the root with this record: no row created before its first revision holds them.
    const first = Math.min(...[...chain].map((id) => byId.get(id)!.created));
    const earlier = new Set<string>();
    for (const row of home.rows) if (row.created < first) for (const word of words(row.text)) earlier.add(word);
    const cameWith = new Set<string>();
    for (const text of sources) for (const word of words(text)) if (!earlier.has(word)) cameWith.add(word);
    const sharedWord = (text: string) => words(text).find((word) => cameWith.has(word));

    const carries = (text: string) => [...numbers].some((id) => text.includes(id));
    const look = (place: string, id: string | null, text: string, live?: string) => {
        if ((id !== null && numbers.has(id)) || carries(text)) { if (!named.some((entry) => entry.place === place)) named.push({ place, how: "number", state: live }); return; }
        if (!byWords) return;
        const shared = sharedGrams(text);
        if (shared > 0) { named.push({ place, how: "words", shared, state: live }); return; }
        const word = cameWithToo ? sharedWord(text) : undefined;
        if (word) named.push({ place, how: "came-with", word, state: live });
    };
    for (const store of [home, ...others]) {
        for (const row of store.rows) if (!(store === home && numbers.has(row.object_id))) look(placeOf(store, row), store === home ? null : row.object_id, row.text, state(row));
        for (const artifact of store.artifacts) look(`${store.label}:artifact:${artifact.digest}`, null, artifact.text);
        for (const session of store.sessions ?? []) look(session.place, null, session.text);
    }
    // The store ties an artifact to the row it was published from: what a named row published is named with it.
    for (const store of [home, ...others]) {
        const onDisk = new Set(store.artifacts.map((artifact) => artifact.digest));
        for (const entry of [...named]) {
            const [label, kind, id] = entry.place.split(":");
            if (label !== store.label || kind !== "row" || entry.how === "came-with") continue;
            for (const digest of store.links.get(id) ?? []) {
                const place = `${store.label}:artifact:${digest}`;
                const already = named.find((other) => other.place === place);
                if (already && already.how === "came-with") already.how = "number";
                if (!already && onDisk.has(digest)) named.push({ place, how: "number", state: "tied to a named row" });
            }
        }
    }
    for (const [label, path] of files) for (const line of readExport(path)) look(`${label}:line:${line.object_id}@${line.revision}`, line.object_id, line.text);
    for (const [label, path] of saved) {
        const entries = JSON.parse(readFileSync(path, "utf8"));
        for (const entry of Array.isArray(entries) ? entries : [entries]) look(`${label}:saved:${entry.key}@${entry.revision}`, entry.key, `${entry.content?.summary ?? ""}\n${entry.content?.rationale ?? ""}`);
    }
    for (const each of extra) look(each.place, null, each.text);
    return { chain: [...chain], sentences: sources.length, named };
}

if (import.meta.main) {
    const fromFile = argument("--from-file")[0];
    const [label, root] = labelled(fromFile ?? argument("--root")[0]);
    const k = Number(argument("--k")[0] ?? 8);
    const result = lookback(fromFile ? storeFromExport(label, root) : readStore(label, root), argument("--key")[0], k, argument("--other-root").map(labelled).map(([name, path]) => readStore(name, path)), argument("--file").map(labelled), argument("--saved").map(labelled), true, process.argv.includes("--came-with"), argument("--text").map(labelled).map(([name, path]) => ({ place: `${name}:file`, text: readFileSync(path, "utf8") })));
    console.log(JSON.stringify({ key: argument("--key")[0], k, chain: result.chain, sentences: result.sentences, named: result.named }, null, 1));
}
