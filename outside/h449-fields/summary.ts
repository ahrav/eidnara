// The outside seat h449's summary of several lattices, a row a lattice: for a set of free switches, what all on has
// over all off in right answers and in tokens over the day, the sums of the figures with one switch off and with one
// on, each switch's share, how the arm with one switch off credits the answers that Eidnara adds, and how many arms
// beat the arm with every switch on.
//
//   bun outside/h449-fields/summary.ts <directory of the runs> <free positions, as 1234> <prefix>=<label> [...]
import { type Arm, armOf, bitsOf, SWITCHES, shares } from "./shapley";

const [root = "", freeText = "", ...lattices] = process.argv.slice(2);
const free = [...freeText].map(Number);
if (!root || free.length === 0 || lattices.length === 0)
    throw new Error("usage: summary.ts <runs> <free positions> <prefix>=<label> ...");
const k = free.length;
const full = (1 << k) - 1;
const players = free.map((position) => SWITCHES[position - 1] as (typeof SWITCHES)[number]);
const names = players.map(({ letter }) => letter);
const round = (value: number) => (Number.isInteger(value) ? String(value) : value.toFixed(2));
const list = (values: number[]) => values.map(round).join(", ");
const sum = (values: number[]) => values.reduce((a, b) => a + b, 0);

const answers: string[] = [];
const tokens: string[] = [];
for (const entry of lattices) {
    const [prefix = "", label = prefix] = entry.split("=");
    const arms = Array.from({ length: 1 << k }, (_, mask) =>
        armOf(root, prefix, bitsOf(free, mask)),
    );
    if (arms.some((arm) => arm === null)) {
        answers.push(`| ${label} (${prefix}) | an arm left no record | | | | | | | |`);
        continue;
    }
    const all = arms as Arm[];
    const right = all.map((arm) => [...arm.right.values()].filter(Boolean).length);
    const day = all.map((arm) => arm.tokensTasks + arm.tokensHistory);
    const oneOff = (f: number[]) =>
        players.map((_, i) => (f[full] as number) - (f[full ^ (1 << i)] as number));
    const oneOn = (f: number[]) => players.map((_, i) => (f[1 << i] as number) - (f[0] as number));
    let toOne = 0;
    let toSeveral = 0;
    let toNone = 0;
    for (const key of (all[0] as Arm).right.keys()) {
        const v = all.map((arm) => arm.right.get(key));
        if (!v[full] || v[0]) continue;
        const turned = players.filter((_, i) => !v[full ^ (1 << i)]).length;
        if (turned === 1) toOne += 1;
        else if (turned === 0) toNone += 1;
        else toSeveral += 1;
    }
    const beats = all.filter(
        (_, mask) =>
            (right[mask] as number) >= (right[full] as number) &&
            (day[mask] as number) <= (day[full] as number) &&
            ((right[mask] as number) > (right[full] as number) ||
                (day[mask] as number) < (day[full] as number)),
    ).length;
    answers.push(
        `| ${label} (${prefix}) | ${right[0]} | ${right[full]} | ${(right[full] as number) - (right[0] as number)} | ${list(oneOff(right))} (${sum(oneOff(right))}) | ${list(oneOn(right))} (${sum(oneOn(right))}) | ${list(shares(right, k))} (${round(sum(shares(right, k)))}) | ${toOne}, ${toSeveral}, ${toNone} | ${beats} of ${1 << k} |`,
    );
    const share = shares(day, k);
    const percent = (value: number) => `${((100 * value) / (day[full] as number)).toFixed(1)}%`;
    tokens.push(
        `| ${label} (${prefix}) | ${day[0]} | ${day[full]} | ${(day[full] as number) - (day[0] as number)} | ${list(oneOff(day))} (${sum(oneOff(day))}) | ${share.map((value) => Math.round(value)).join(", ")} (${Math.round(sum(share))}) | ${share.map(percent).join(", ")} |`,
    );
}
console.log(`Free switches: ${names.join(", ")}; every other switch on in every arm.\n`);
console.log(
    `| lattice | right, all off | right, all on | difference | one off: ${names.join(", ")} (sum) | one on: ${names.join(", ")} (sum) | share: ${names.join(", ")} (sum) | answers that Eidnara adds, credited by one switch off to one switch, to several, to none | arms that beat all on |`,
);
console.log("|---|---|---|---|---|---|---|---|---|");
console.log(answers.join("\n"));
console.log(
    `\n| lattice | tokens in over the day, all off | all on | difference | one off: ${names.join(", ")} (sum) | share: ${names.join(", ")} (sum) | share against the arm with all on |`,
);
console.log("|---|---|---|---|---|---|---|");
console.log(tokens.join("\n"));
