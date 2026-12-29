// Seat h237 (outside, explore, system): the plan of the two projects, made from a seed alone.
// Forty current facts (rules, decisions, open work, agent notes), each with a made-up subject and a final value. The
// fresh project states each once. The aged project reaches the same final values through corrections, beside facts
// that are later retired and statements that contradict a current fact and are never corrected.
import { type Kind, NOUNS } from "./grammar";

export interface Current {
    i: number;
    kind: Kind;
    subject: string;
    /** Every value of the chain in order; the last is current. */
    values: string[];
    /** Statements about the subject with a value of their own that nothing corrects. */
    contradictions: { how: "remark" | "report" | "agent_note"; value: string }[];
}
export type Retirement = "mark_stale" | "explicit_reject" | "archive" | "done" | "expire" | "erase";
export interface Retired {
    j: number;
    how: Retirement;
    subject: string;
    value: string;
}
export interface Op {
    t: number;
    act: "state" | "change" | "remark" | "report" | "agent_note" | "retired_state" | "retire";
    current?: number;
    retired?: number;
    /** The index of the value in the chain, for `state` and `change`. */
    version?: number;
    value?: string;
}
export interface Plan {
    seed: number;
    current: Current[];
    retired: Retired[];
    ops: Op[];
}

function mulberry(seed: number): () => number {
    let a = seed >>> 0;
    return () => {
        a = (a + 0x6d2b79f5) >>> 0;
        let t = a;
        t = Math.imul(t ^ (t >>> 15), t | 1);
        t ^= t + Math.imul(t ^ (t >>> 7), t | 61);
        return ((t ^ (t >>> 14)) >>> 0) / 4294967296;
    };
}
const ONSET = ["b", "br", "d", "dr", "f", "fl", "g", "gl", "h", "k", "kr", "l", "m", "n", "p", "pl", "r", "s", "sk", "st", "t", "tr", "v", "z"];
const VOWEL = ["a", "e", "i", "o", "u"];
const CODA = ["l", "m", "n", "r", "k", "s", "x", "nd", "rt", "sk", "lm", "st"];

export function makePlan(seed: number, scale = 1): Plan {
    const random = mulberry(seed);
    const pick = <T>(list: readonly T[]): T => list[Math.floor(random() * list.length)] as T;
    const between = (low: number, high: number): number => low + random() * (high - low);
    const words = new Set<string>(NOUNS);
    const word = (): string => {
        for (;;) {
            const made = pick(ONSET) + pick(VOWEL) + pick(ONSET) + pick(VOWEL) + pick(CODA);
            if ([...words].some((other) => other.includes(made) || made.includes(other))) continue;
            words.add(made);
            return made;
        }
    };
    const value = (): string => `${word()}${100 + Math.floor(random() * 900)}`;
    const subject = (): string => `${word()} ${pick(NOUNS)}`;
    const kinds: Kind[] = [
        ...Array<Kind>(12).fill("rule"),
        ...Array<Kind>(10).fill("decision"),
        ...Array<Kind>(8).fill("todo"),
        ...Array<Kind>(10).fill("note"),
    ];
    const ops: Op[] = [];
    const current: Current[] = kinds.map((kind, i) => {
        const corrections = 3 + Math.floor(random() * 8);
        const fact: Current = { i, kind, subject: subject(), values: Array.from({ length: corrections + 1 }, value), contradictions: [] };
        const start = between(0, 0.3);
        const times = Array.from({ length: corrections }, () => between(start + 0.02, 1)).sort((a, b) => a - b);
        ops.push({ t: start, act: "state", current: i, version: 0, value: fact.values[0] });
        times.forEach((t, k) => ops.push({ t, act: "change", current: i, version: k + 1, value: fact.values[k + 1] }));
        return fact;
    });
    // Sixty statements that contradict a current fact, each made before the fact's last correction.
    const hows = ["remark", "report", "agent_note"] as const;
    for (let n = 0; n < Math.round(60 * scale); n += 1) {
        const how = hows[n % 3] as (typeof hows)[number];
        // A remark and a report are about a typed fact; the agent's note can be about any.
        const pool = how === "agent_note" ? current : current.filter((fact) => fact.kind !== "note");
        const fact = pick(pool);
        const chain = ops.filter((op) => op.current === fact.i && (op.act === "state" || op.act === "change"));
        const first = (chain[0] as Op).t;
        const last = (chain.at(-1) as Op).t;
        const made = value();
        fact.contradictions.push({ how, value: made });
        ops.push({ t: between(first + 0.001, last - 0.001), act: how, current: fact.i, value: made });
    }
    // Two hundred facts that are retired, replaced, marked stale, expired or erased later.
    const ways: [Retirement, number][] = [["mark_stale", 40], ["explicit_reject", 30], ["archive", 40], ["done", 30], ["expire", 30], ["erase", 30]];
    const retired: Retired[] = [];
    for (const [how, count] of ways) {
        for (let n = 0; n < Math.round(count * scale); n += 1) {
            const fact: Retired = { j: retired.length, how, subject: subject(), value: value() };
            retired.push(fact);
            const made = between(0, 0.85);
            ops.push({ t: made, act: "retired_state", retired: fact.j, value: fact.value });
            // What expires does so by its own date, set at its writing.
            if (how !== "expire") ops.push({ t: between(made + 0.05, 1), act: "retire", retired: fact.j });
        }
    }
    ops.sort((a, b) => a.t - b.t);
    return { seed, current, retired, ops };
}

/** The fresh project's steps: each current fact stated once with its final value. */
export function freshOps(plan: Plan): Op[] {
    return plan.current.map((fact, n) => ({ t: n / plan.current.length, act: "state", current: fact.i, version: fact.values.length - 1, value: fact.values.at(-1) }));
}
