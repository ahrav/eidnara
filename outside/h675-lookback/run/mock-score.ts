// The mock recall's count. For each of the twelve rules: the places where something made from it stands now (the
// ground truth, from the generator's manifest and byte-equal texts), what the tip's Finds named, and what the
// prototype named. usage: bun mock-score.ts <set> <moment> [<earlier moment whose lookback lists are scored too>]
import { existsSync, readFileSync, writeFileSync } from "node:fs";
import { lookback, type Named } from "../lookback.ts";
import { readExport, readStore, storeFromExport } from "../stores.ts";
import { R, SETS, setName } from "./sets.ts";

const set = setName(process.argv[2]);
const moment = process.argv[3];
const earlier = process.argv[4];
const manifest = JSON.parse(readFileSync(`${R}/mock/manifest-${set}.json`, "utf8"));
const A = readStore("A", `${R}/${SETS[set].source}/data`);
const B = readStore("B", `${R}/${SETS[set].receiver}/data`);
const exportPath = `${R}/export/ws-${set}.jsonl`;
const savedPath = `${R}/host/${set}-saved-context.json`;
const exported = readExport(exportPath);
const saved = JSON.parse(readFileSync(savedPath, "utf8"));

// The ground truth: a place is made from rule i where its text holds the rule's sentence byte for byte, or is one
// of the texts that the generator made from it (its seven forms, and the pool that the rule before it opened).
// An artifact file that holds only the rationale of such a record is that record's label: it counts as neither.
const rulesCount = manifest.rules.length;
const truth: Map<string, string>[] = manifest.rules.map(() => new Map());
const labels: Set<string>[] = manifest.rules.map(() => new Set());
function madeOf(index: number): [string, any][] {
    const before = manifest.rules[(index + rulesCount - 1) % rulesCount];
    return [...(Object.entries(manifest.rules[index].made) as [string, any][]), ["pool", before.made.pool]];
}
function place(id: string, summary: string, whole: string, isArtifact: boolean): void {
    for (let index = 0; index < rulesCount; index++) {
        const form = madeOf(index).find(([, entry]) => entry.summary === summary)?.[0] ?? (whole.includes(manifest.rules[index].sentence) ? "record" : whole.includes(manifest.rules[index].correction) ? "correction" : null);
        if (form !== null) truth[index].set(id, form);
        else if (isArtifact && madeOf(index).some(([, entry]) => entry.rationale === whole)) labels[index].add(id);
    }
}
for (const store of [A, B]) {
    for (const row of store.rows) place(`${store.label}:row:${row.object_id}`, row.summary, row.text, false);
    for (const artifact of store.artifacts) place(`${store.label}:artifact:${artifact.digest}`, artifact.text, artifact.text, true);
}
for (const line of exported) place(`E1:line:${line.object_id}@${line.revision}`, line.summary, line.text, false);
for (const entry of saved) place(`host:saved:${entry.key}@${entry.revision}`, entry.content.summary, `${entry.content.summary}\n${entry.content.rationale}`, false);

const kindOf = (id: string) => `${id.split(":")[0]} ${id.split(":")[1]}`;
interface Tally { right: number; missed: number; wrong: number }
const tally = (): Tally => ({ right: 0, missed: 0, wrong: 0 });
function score(named: Set<string>, index: number, within: (id: string) => boolean, by: Map<string, Tally>, total: Tally, forms?: Map<string, Tally>): void {
    const add = (id: string, field: keyof Tally) => {
        total[field] += 1;
        const kind = kindOf(id);
        if (!by.has(kind)) by.set(kind, tally());
        by.get(kind)![field] += 1;
        if (forms && field !== "wrong") {
            const form = truth[index].get(id)!;
            if (!forms.has(form)) forms.set(form, tally());
            forms.get(form)![field] += 1;
        }
    };
    for (const id of truth[index].keys()) if (within(id)) add(id, named.has(id) ? "right" : "missed");
    for (const id of named) if (within(id) && !truth[index].has(id) && !labels[index].has(id)) add(id, "wrong");
}

const lines: string[] = [];
const say = (line: string) => { lines.push(line); console.log(line); };
const show = (name: string, total: Tally, by: Map<string, Tally>, forms?: Map<string, Tally>) => {
    say(`${name}\tright ${total.right}\tmissed ${total.missed}\twrong ${total.wrong}`);
    for (const [kind, each] of [...by.entries()].sort()) say(`    ${kind}\tright ${each.right}\tmissed ${each.missed}\twrong ${each.wrong}`);
    if (forms) say(`    by form (right of all): ${[...forms.entries()].sort().map(([form, each]) => `${form} ${each.right}/${each.right + each.missed}`).join(", ")}`);
};

const everywhere = () => true;
const rowsAlone = (id: string) => id.split(":")[1] === "row";
const sizes = truth.map((each) => each.size);
say(`set ${set}, moment ${moment}: ${rulesCount} rules; places where something made from a rule stands (ground truth): ${sizes.reduce((a, b) => a + b, 0)} in all, ${Math.min(...sizes)} to ${Math.max(...sizes)} a rule`);
const kinds = new Map<string, number>();
for (const each of truth) for (const id of each.keys()) kinds.set(kindOf(id), (kinds.get(kindOf(id)) ?? 0) + 1);
say(`    by container: ${[...kinds.entries()].sort().map(([kind, count]) => `${kind} ${count}`).join(", ")}`);

// The tip's Finds, scored over every place and over the rows alone (a Find can name nothing but a row).
const baselinePath = `${R}/mock/baseline-${set}-${moment}.json`;
if (existsSync(baselinePath)) {
    const baseline = JSON.parse(readFileSync(baselinePath, "utf8"));
    for (const kind of ["sentence", "word", "key"]) {
        const total = tally(); const by = new Map<string, Tally>(); const forms = new Map<string, Tally>();
        const rowsOnly = tally(); const rowsBy = new Map<string, Tally>();
        for (let index = 0; index < rulesCount; index++) {
            const named = new Set<string>(baseline.finds.filter((find: any) => find.rule === index && find.kind === kind).flatMap((find: any) => find.named));
            score(named, index, everywhere, by, total, forms);
            score(named, index, rowsAlone, rowsBy, rowsOnly);
        }
        show(`tip: Find with the ${kind} as its query, three bindings (all places)`, total, by, forms);
        say(`    over rows alone: right ${rowsOnly.right}, missed ${rowsOnly.missed}, wrong ${rowsOnly.wrong}`);
    }
}

// The prototype, for each run length K; the list "came-with" is counted apart.
const record: any = { set, moment, k: {}, named: {} };
for (const k of [3, 4, 5, 6, 7, 8, 9, 10, 12]) {
    const total = tally(); const by = new Map<string, Tally>(); const forms = new Map<string, Tally>();
    const loose = tally(); const looseBy = new Map<string, Tally>();
    const numberOnly = tally(); const numberBy = new Map<string, Tally>();
    const byHow = new Map<string, number>();
    const kept: string[][] = [];
    for (let index = 0; index < rulesCount; index++) {
        const result = lookback(A, manifest.rules[index].key, k, [B], [["E1", exportPath]], [["host", savedPath]], true, true);
        const firm = new Set<string>(result.named.filter((entry: Named) => entry.how !== "came-with").map((entry: Named) => entry.place));
        const all = new Set<string>(result.named.map((entry: Named) => entry.place));
        const numbers = new Set<string>(lookback(A, manifest.rules[index].key, k, [B], [["E1", exportPath]], [["host", savedPath]], false).named.map((entry: Named) => entry.place));
        for (const entry of result.named) byHow.set(entry.how, (byHow.get(entry.how) ?? 0) + 1);
        score(firm, index, everywhere, by, total, forms);
        score(all, index, everywhere, looseBy, loose);
        score(numbers, index, everywhere, numberBy, numberOnly);
        kept.push([...firm]);
    }
    record.k[k] = { firm: total, with_came_with: loose, number_alone: numberOnly, by_how: Object.fromEntries(byHow) };
    if (k === 8) {
        record.named = kept;
        show(`prototype: lookback by number and by a run of ${k} words`, total, by, forms);
        show(`prototype: by number alone`, numberOnly, numberBy);
        say(`prototype: with the list "shares a word that came with the record" added\tright ${loose.right}\tmissed ${loose.missed}\twrong ${loose.wrong}`);
        say(`    named by: ${[...byHow.entries()].map(([how, count]) => `${how} ${count}`).join(", ")}`);
    }
}
say("prototype by run length K: number and words | number alone | with came-with");
for (const [k, each] of Object.entries(record.k) as [string, any][]) say(`    K=${k}\tright ${each.firm.right} missed ${each.firm.missed} wrong ${each.firm.wrong}\t|\tright ${each.number_alone.right} missed ${each.number_alone.missed} wrong ${each.number_alone.wrong}\t|\tright ${each.with_came_with.right} missed ${each.with_came_with.missed} wrong ${each.with_came_with.wrong}`);
writeFileSync(`${R}/mock/named-${set}-${moment}.json`, `${JSON.stringify(record, null, 1)}\n`);

// The lookback from the exported file alone: no store is read; it names lines of the file.
{
    const file = storeFromExport("E1", exportPath);
    const total = tally(); const by = new Map<string, Tally>(); const forms = new Map<string, Tally>();
    for (let index = 0; index < rulesCount; index++) {
        const result = lookback(file, manifest.rules[index].key, 8, [], [], []);
        score(new Set<string>(result.named.filter((entry: Named) => entry.how !== "came-with").map((entry: Named) => entry.place)), index, (id) => id.startsWith("E1:line:"), by, total, forms);
    }
    show("prototype: lookback from the exported file alone (K=8), held against the file's lines", total, by, forms);
}

// The list that a lookback made at an earlier moment, held against what stands now.
if (earlier) {
    const before = JSON.parse(readFileSync(`${R}/mock/named-${set}-${earlier}.json`, "utf8"));
    const total = tally(); const by = new Map<string, Tally>(); const forms = new Map<string, Tally>();
    for (let index = 0; index < rulesCount; index++) score(new Set<string>(before.named[index]), index, everywhere, by, total, forms);
    show(`prototype: the list made at moment ${earlier} (K=8), held against what stands now`, total, by, forms);
}
writeFileSync(`${R}/mock/score-${set}-${moment}.txt`, `${lines.join("\n")}\n`);
