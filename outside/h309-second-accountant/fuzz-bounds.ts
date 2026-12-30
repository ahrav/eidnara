// Bounds drawn at the figures themselves: for a generated run that has been scored once, a thresholds file whose
// values stand on a figure of one cell, or a step beside it, so that a verdict's edge (equal to the bound, a range
// that the bound cuts, a difference of two ranges) is tried and not left to chance.
//
//   bun fuzz-bounds.ts <dir of a generated run, with scores.json> <seed>
//
// It writes <dir>/thresholds-at-figures.json.
import { readFileSync, writeFileSync } from "node:fs";
import { join } from "node:path";

const [dir, seedText] = process.argv.slice(2);
if (!dir || !seedText) throw new Error("fuzz-bounds.ts <dir> <seed>");
let state = (Number(seedText) ^ 0x9e3779b9) >>> 0;
function random(): number {
    state = (state + 0x6d2b79f5) >>> 0;
    let t = state;
    t = Math.imul(t ^ (t >>> 15), t | 1);
    t ^= t + Math.imul(t ^ (t >>> 7), t | 61);
    return ((t ^ (t >>> 14)) >>> 0) / 4294967296;
}
const pick = <T>(items: readonly T[]): T => items[Math.floor(random() * items.length)] as T;

// The scores as text, so that a count past what a double holds stays whole.
const scores: any[] = JSON.parse(readFileSync(join(dir, "scores.json"), "utf8").replace(/([:[,])(\d{16,})/g, '$1"$2"')).scores;
const MAX = 9007199254740991n;
type Q = [bigint, bigint];
const big = (value: number | string) => BigInt(value);
const gcd = (a: bigint, b: bigint): bigint => (b === 0n ? (a < 0n ? -a : a) : gcd(b, a % b));

/** The ends between which a score's figure is known, as the generator reads the scores; an end that is open is left out. */
function ends(score: string, s: any): Q[] {
    const tokens = (of: any): Q[] => (of ? [[big(of.tokens_in) + big(of.tokens_out), 1n]] : []);
    switch (score) {
        case "correctness":
        case "stale_answers":
            return s[score].denominator ? [[big(s[score].numerator), big(s[score].denominator)]] : [];
        case "missed_evidence": {
            const { numerator, denominator } = s.missed_evidence;
            return denominator ? [[big(numerator), big(denominator)], [big(numerator - s.unseen_inputs), big(denominator)]] : [];
        }
        case "duplicate_actions":
            return [[big(s.duplicate_actions), 1n]];
        case "latency":
            return s.latency.percentiles[0] ? [[big(s.latency.percentiles[0].value), 1n]] : [];
        case "calls":
            return [[big(s.calls.model_calls + s.calls.tool_calls), 1n]];
        case "tokens":
            return tokens(s.tokens);
        case "upkeep_tokens":
            return tokens(s.upkeep_tokens);
        default: {
            const upkeep = s.index_upkeep;
            if (upkeep === "none") return [];
            if (upkeep.log) return [[big(upkeep.log.bytes), 1n]];
            return [[big(upkeep.index.store.file) + big(upkeep.index.store.wal) + big(upkeep.index.store.shm), 1n]];
        }
    }
}

function bound(names: readonly string[]): object | undefined {
    for (let tries = 0; tries < 40; tries++) {
        const score = pick(names);
        const own = pick(scores);
        const others = scores.filter((s) => s.harness === own.harness && s.age === own.age && s.means !== own.means);
        const against = random() < 0.4 && others.length > 0 ? pick(others) : undefined;
        const mine = ends(score, own);
        const theirs = against ? ends(score, against) : [[0n, 1n] as Q];
        if (mine.length === 0 || theirs.length === 0) continue;
        const [[a, b], [c, d]] = [pick(mine), pick(theirs)];
        // The figure, or the difference of two, then a step of one beside it now and then.
        let [numerator, denominator] = [a * d - c * b, b * d];
        numerator += pick([0n, 0n, 1n, -1n]);
        const by = gcd(numerator, denominator) || 1n;
        [numerator, denominator] = [numerator / by, denominator / by];
        if (numerator > MAX || numerator < -MAX || denominator > MAX) continue;
        if (!against && numerator < 0n) continue;
        return { score, means: own.means, age: own.age, ...(against && { against: against.means }), direction: pick(["at_least", "at_most"]), value: { numerator: Number(numerator), denominator: Number(denominator) } };
    }
    return undefined;
}
const section = (names: readonly string[], letter: string, spare: object) => {
    const bounds = Array.from({ length: 6 }, () => bound(names)).filter((of) => of !== undefined);
    return Object.fromEntries((bounds.length > 0 ? bounds : [spare]).map((of, i) => [`${letter}${i + 1}`, of]));
};
const spare = (score: string) => ({ score, means: "none", age: "fresh", direction: "at_most", value: { numerator: 1, denominator: 1 } });
const thresholds = {
    invented: true,
    quality: section(["correctness", "missed_evidence", "stale_answers", "duplicate_actions"], "q", spare("correctness")),
    cost: section(["latency", "calls", "tokens", "index_upkeep", "upkeep_tokens"], "c", spare("calls")),
};
writeFileSync(join(dir, "thresholds-at-figures.json"), `${JSON.stringify(thresholds, null, 2)}\n`);
