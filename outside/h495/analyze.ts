// Seat h495's tables: holds every road's last answer against the whole remote's answer (the tournament's, through the
// tip's gateway), counts what each road shipped and how long it took, and checks the prototype's members.
// Run: bun analyze.ts --tip=<run>,<its repeat> --proto=<run>,<its repeat>[,<run>,<its repeat>...] [--plain=<run>]
// A run of `--proto` is one of the prototype's gateway with its variable; `--plain` is one of it without.
import { readFileSync } from "node:fs";
import { count, docTerms, refTerms } from "./terms";

const option = (name: string) => process.argv.slice(2).find((word) => word.startsWith(`--${name}=`))?.slice(name.length + 3);
const [tipName, tipAgain] = (option("tip") ?? "").split(",");
const protoNames = (option("proto") ?? "").split(",").filter((name) => name.length > 0);
const plainName = option("plain");
// Further runs of the tip's gateway, a run and its repeat, whose roads stand in the first table beside the first run's.
const moreNames = (option("more") ?? "").split(",").filter((name) => name.length > 0);
if (!tipName) throw new Error("usage: bun analyze.ts --tip=<run>,<repeat> [--proto=<run>,<repeat>[,...]] [--more=<run>,<repeat>[,...]] [--plain=<run>]");
const home = "/home/tsw/research/outside";
const corpusName = process.env.H495_CORPUS ?? "corpus";
const records: { key: string; text: string }[] = JSON.parse(readFileSync(`${home}/${corpusName}/records.json`, "utf8"));
const queries: { id: string; family: string; query: string }[] = JSON.parse(readFileSync(`${home}/${corpusName}/queries.json`, "utf8"));
const familyOf = new Map(queries.map((query) => [query.id, query.family]));
const loweredOf = new Map(records.map((record) => [record.key, record.text.toLowerCase()]));

type Step = { q: string; road: string; step: string; limit: number; sent?: number; bytes?: number; ms: number; res?: string[]; cov?: string[]; terms?: string[]; matched?: number[] };
type Walk = { steps: Step[]; ms: number };
type Run = { name: string; head: any; walks: Map<string, Map<string, Walk>> };
// A run: for each question and limit, each road's Finds in the order sent and the time of the whole road.
function load(name: string): Run {
    const lines = readFileSync(`${home}/runs/${name}.jsonl`, "utf8").trim().split("\n");
    const walks = new Map<string, Map<string, Walk>>();
    for (const line of lines.slice(1)) {
        const step: Step = JSON.parse(line);
        const at = `${step.q}|${step.limit}`;
        if (!walks.has(at)) walks.set(at, new Map());
        const roads = walks.get(at)!;
        if (!roads.has(step.road)) roads.set(step.road, { steps: [], ms: 0 });
        if (step.step === "road") roads.get(step.road)!.ms = step.ms;
        else roads.get(step.road)!.steps.push(step);
    }
    return { name, head: JSON.parse(lines[0]), walks };
}
const last = (walk: Walk) => walk.steps[walk.steps.length - 1];
const same = (a: Step, b: Step) => a.res!.join(" ") === b.res!.join(" ") && a.cov!.join(" ") === b.cov!.join(" ");
const vouched = (step: Step) => step.cov!.every((report) => report.endsWith(":complete::current"));
const quantile = (values: number[], q: number) => {
    const sorted = [...values].sort((a, b) => a - b);
    return sorted[Math.min(sorted.length - 1, Math.floor(q * sorted.length))];
};
const mean = (values: number[]) => values.reduce((sum, value) => sum + value, 0) / Math.max(1, values.length);
const fixed = (value: number, digits = 1) => value.toFixed(digits);

const tip = load(tipName);
// The prototype's runs come in pairs, a run and its repeat.
const protoPairs: [Run, Run | undefined][] = [];
for (let at = 0; at < protoNames.length; at += 2) protoPairs.push([load(protoNames[at]), protoNames[at + 1] ? load(protoNames[at + 1]) : undefined]);
const morePairs: [Run, Run | undefined][] = [];
for (let at = 0; at < moreNames.length; at += 2) morePairs.push([load(moreNames[at]), moreNames[at + 1] ? load(moreNames[at + 1]) : undefined]);
const ofTip = (run: Run) => run === tip || morePairs.some(([more]) => more === run);
const limits: number[] = tip.head.limits;
const out: string[] = [];
const say = (line = "") => out.push(line);
say(`# Seat h495: the roads of a remote system to a spanning Find (${corpusName})`);
say();
say(`The tip's gateway: ${[tip, ...morePairs.map(([run]) => run)].map((run) => `\`${run.name}\` (${run.head.program}, roads ${run.head.roads.join(", ")})`).join("; ")}.${protoPairs.length === 0 ? "" : ` The prototype's gateway with its variable: ${protoPairs.map(([run]) => `\`${run.name}\` (${run.head.program}, ${JSON.stringify(run.head.env)}, roads ${run.head.roads.join(", ")})`).join("; ")}.`}`);
say(`The binding is of version ${tip.head.bound.version}.`);
say(`The remote holds ${records.length} records (${records.reduce((sum, record) => sum + record.text.length, 0)} bytes of text); ${queries.length} questions, every ${tip.head.every === 1 ? "one" : `${tip.head.every}th`} asked; limits ${limits.join(", ")}. "The whole remote's answer" is the tournament's last answer in \`${tipName}\`: every record ranked by the gateway itself, each 1,024 in a Find of their own and the live records of those answers in a last one.`);
say();

// Table 1: each road by limit.
say("## 1. Each road by limit");
say();
say("| road | gateway | limit | questions | equal to the whole remote's | not equal | of those, every report `complete`, `current` | records shipped, mean | median | most | bytes to the gateway, mean | Finds, mean | time of the road ms, median | 95th | of which in its Finds, median |");
say("| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |");
const roadsOf: [string, Run][] = [
    ...tip.head.roads.map((road: string) => [road, tip] as [string, Run]),
    ...[...morePairs, ...protoPairs].flatMap(([run]) => run.head.roads.filter((road: string) => road !== "tournament").map((road: string) => [road, run] as [string, Run])),
];
const unequalByFamily = new Map<string, Map<string, [number, number]>>();
for (const [road, run] of roadsOf) {
    for (const limit of limits) {
        let asked = 0, equal = 0, unequalVouched = 0;
        const shippedRecords: number[] = [], bytes: number[] = [], finds: number[] = [], times: number[] = [], inFinds: number[] = [];
        for (const [at, roads] of run.walks) {
            if (!at.endsWith(`|${limit}`)) continue;
            const walk = roads.get(road);
            const oracle = tip.walks.get(at)?.get("tournament");
            if (!walk || !oracle) continue;
            asked += 1;
            const isEqual = same(last(walk), last(oracle));
            if (isEqual) equal += 1;
            else if (vouched(last(walk))) unequalVouched += 1;
            const family = familyOf.get(at.split("|")[0])!;
            const cell = `${road}|${limit}`;
            if (!unequalByFamily.has(cell)) unequalByFamily.set(cell, new Map());
            const tally = unequalByFamily.get(cell)!.get(family) ?? [0, 0];
            unequalByFamily.get(cell)!.set(family, [tally[0] + 1, tally[1] + (isEqual ? 0 : 1)]);
            shippedRecords.push(walk.steps.reduce((sum, step) => sum + (step.sent ?? 0), 0));
            bytes.push(walk.steps.reduce((sum, step) => sum + (step.bytes ?? 0), 0));
            finds.push(walk.steps.length);
            times.push(walk.ms);
            inFinds.push(walk.steps.reduce((sum, step) => sum + step.ms, 0));
        }
        say(`| ${road} | ${ofTip(run) ? "tip" : "prototype"} | ${limit} | ${asked} | ${equal} | ${asked - equal} | ${unequalVouched} | ${fixed(mean(shippedRecords))} | ${quantile(shippedRecords, 0.5)} | ${Math.max(...shippedRecords)} | ${Math.round(mean(bytes))} | ${fixed(mean(finds), 2)} | ${fixed(quantile(times, 0.5), 2)} | ${fixed(quantile(times, 0.95), 2)} | ${fixed(quantile(inFinds, 0.5), 2)} |`);
    }
}
say();
// Table 2: the answers that are not the whole remote's, by the family of the question.
say("## 2. Answers that are not the whole remote's, by the family of the question");
say();
say("Families: `w1` one word that stands in a memory and in a title; `w2` to `w4` that many content words; `nat` the first six words as written, stop words among them.");
say();
const families = ["w1", "w2", "w3", "w4", "nat"];
say(`| road | limit | ${families.map((family) => `${family}: not equal of asked`).join(" | ")} |`);
say(`| --- | --- | ${families.map(() => "---").join(" | ")} |`);
for (const [cell, tally] of unequalByFamily) {
    const [road, limit] = cell.split("|");
    if ([...tally.values()].every(([, unequal]) => unequal === 0)) continue;
    say(`| ${road} | ${limit} | ${families.map((family) => { const [asked, unequal] = tally.get(family) ?? [0, 0]; return `${unequal} of ${asked}`; }).join(" | ")} |`);
}
say();
say("A road and limit with no answer that is not the whole remote's has no row.");
say();

// Table 3: what an answer of the page road lacks.
say("## 3. What the page's answer lacks");
say();
say("For each answer of the road `page` that is not the whole remote's: the live records of the whole remote's answer that it does not hold.");
say();
say("| limit | answers not equal | live records lacking, in all | mean an answer | most | answers that lack the whole remote's first live record |");
say("| --- | --- | --- | --- | --- | --- |");
for (const limit of limits) {
    let unequal = 0, lacking = 0, most = 0, lackFirst = 0;
    for (const [at, roads] of tip.walks) {
        if (!at.endsWith(`|${limit}`)) continue;
        const page = roads.get("page"), oracle = roads.get("tournament");
        if (!page || !oracle || same(last(page), last(oracle))) continue;
        unequal += 1;
        const held = new Set(last(page).res!);
        const live = last(oracle).res!.filter((result) => result.startsWith("h:"));
        const lacks = live.filter((result) => !held.has(result));
        lacking += lacks.length;
        most = Math.max(most, lacks.length);
        if (live.length > 0 && !held.has(live[0])) lackFirst += 1;
    }
    say(`| ${limit} | ${unequal} | ${lacking} | ${fixed(lacking / Math.max(1, unequal), 2)} | ${most} | ${lackFirst} |`);
}
say();

// Table 4: the prototype's members.
say("## 4. The prototype's members: the terms of an answer and the count of each result");
say();
let answers = 0, liveResults = 0, liveMismatch = 0, again = 0, walksChecked = 0, termsDiffer = 0, unordered = 0;
const againByFamily = new Map<string, [number, number]>();
for (const [run] of protoPairs) {
    for (const [at, roads] of run.walks) {
        for (const [road, walk] of roads) {
            for (const step of walk.steps) {
                if (!step.terms) continue;
                answers += 1;
                // The results stand by their counts, the most first.
                if (step.matched!.some((held, place) => place > 0 && held > step.matched![place - 1])) unordered += 1;
                // A record's own text is held against the count; a road that ships no text has none to hold.
                if (road === "signature") continue;
                step.res!.forEach((result, place) => {
                    if (!result.startsWith("h:")) return;
                    liveResults += 1;
                    const key = result.slice(2, result.lastIndexOf("@"));
                    if (count(loweredOf.get(key)!, step.terms!) !== step.matched![place]) liveMismatch += 1;
                });
            }
            if (road !== "checked") continue;
            walksChecked += 1;
            const family = familyOf.get(at.split("|")[0])!;
            const tally = againByFamily.get(family) ?? [0, 0];
            const asksAgain = walk.steps.length > 1;
            if (asksAgain) again += 1;
            againByFamily.set(family, [tally[0] + 1, tally[1] + (asksAgain ? 1 : 0)]);
            if (asksAgain && walk.steps[0].terms!.join(" ") !== walk.steps[1].terms!.join(" ")) termsDiffer += 1;
        }
    }
}
say(`- Answers that name their terms: ${answers}; answers whose results do not stand by their counts, the most first: ${unordered}.`);
say(`- Live records among the results of the roads that ship text: ${liveResults}; of those, the host's own count of the answer's terms in the record's text differs from the answer's \`matched\` in ${liveMismatch}.`);
say(`- Road \`checked\`: ${walksChecked} questions by limit; the host's terms (the reference function's) were not the answer's in ${again}, and it asked once more: ${families.map((family) => { const [asked, more] = againByFamily.get(family) ?? [0, 0]; return `${family} ${more} of ${asked}`; }).join(", ")}. The terms of the second answer differed from the first's in ${termsDiffer}.`);
say();
// The answer's terms against the two rules a host can take from the repository, once a question.
{
    const queryOf = new Map(queries.map((query) => [query.id, query.query]));
    const seen = new Set<string>();
    let asDocument = 0, asReference = 0;
    for (const [run] of protoPairs) {
        for (const [at, roads] of run.walks) {
            const q = at.split("|")[0];
            if (seen.has(q)) continue;
            const named = [...roads.values()].flatMap((walk) => walk.steps).find((step) => step.terms);
            if (!named) continue;
            seen.add(q);
            if (named.terms!.join(" ") === docTerms(queryOf.get(q)!).join(" ")) asDocument += 1;
            if (named.terms!.join(" ") === refTerms(queryOf.get(q)!).join(" ")) asReference += 1;
        }
    }
    say(`- Questions whose answers name terms: ${seen.size}. The terms are those of the document's rule for this build (the reference function's without the 32 listed words) in ${asDocument}, and those of the reference function alone in ${asReference}.`);
    say();
}
// Table 5: the prototype's build beside the tip's.
say("## 5. The prototype's build beside the tip's");
say();
for (const [run] of [...morePairs, ...protoPairs]) {
    let pairs = 0, equal = 0;
    for (const [at, roads] of run.walks) {
        const mine = roads.get("tournament"), theirs = tip.walks.get(at)?.get("tournament");
        if (!mine || !theirs) continue;
        pairs += 1;
        if (same(last(mine), last(theirs))) equal += 1;
    }
    say(`- ${ofTip(run) ? "The tip's gateway again:" : "With the variable,"} the tournament's last answer of \`${run.name}\` has the results and the reports of \`${tipName}\`'s in ${equal} of ${pairs} questions by limit${ofTip(run) ? "" : " (the two members aside)"}.`);
}
if (plainName) {
    const plain = load(plainName);
    let finds = 0, equal = 0, named = 0;
    for (const [at, roads] of plain.walks) {
        for (const [road, walk] of roads) {
            const theirs = tip.walks.get(at)?.get(road);
            if (!theirs) continue;
            walk.steps.forEach((step, place) => {
                finds += 1;
                if (step.terms) named += 1;
                if (theirs.steps[place] && same(step, theirs.steps[place])) equal += 1;
            });
        }
    }
    say(`- Without the variable (\`${plainName}\`, ${plain.head.program}): ${equal} of ${finds} Finds have the results and the reports of the tip's gateway for the same question, road, step and limit; ${named} name terms.`);
}
say();

// Table 6: one build against itself.
const pairsOf: [Run, Run][] = [];
if (tipAgain) pairsOf.push([tip, load(tipAgain)]);
for (const [first, second] of [...morePairs, ...protoPairs]) if (second) pairsOf.push([first, second]);
if (pairsOf.length > 0) {
    say("## 6. One build against itself: the time of a road in a run and in its repeat");
    say();
    say("| road | runs | limit | median ms, the run | its repeat | spread of the medians | 95th, the run | its repeat |");
    say("| --- | --- | --- | --- | --- | --- | --- | --- |");
    for (const [first, second] of pairsOf) {
        for (const road of first.head.roads) {
            for (const limit of limits) {
                const times = (run: Run) => [...run.walks].filter(([at]) => at.endsWith(`|${limit}`)).map(([, roads]) => roads.get(road)!.ms);
                const a = times(first), b = times(second);
                const ma = quantile(a, 0.5), mb = quantile(b, 0.5);
                say(`| ${road} | ${first.name}, ${second.name} | ${limit} | ${fixed(ma, 2)} | ${fixed(mb, 2)} | ${fixed((Math.abs(ma - mb) / Math.min(ma, mb)) * 100)}% | ${fixed(quantile(a, 0.95), 2)} | ${fixed(quantile(b, 0.95), 2)} |`);
            }
        }
    }
    say();
    let finds = 0, equal = 0;
    for (const [first, second] of pairsOf) {
        for (const [at, roads] of second.walks) {
            for (const [road, walk] of roads) {
                const theirs = first.walks.get(at)?.get(road);
                if (!theirs) continue;
                walk.steps.forEach((step, place) => {
                    finds += 1;
                    if (theirs.steps[place] && same(step, theirs.steps[place])) equal += 1;
                });
            }
        }
    }
    say(`The repeats' Finds have the results and the reports of their runs' in ${equal} of ${finds}.`);
    say();
}
console.log(out.join("\n"));
