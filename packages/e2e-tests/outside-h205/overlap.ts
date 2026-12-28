// Seat h205: how many content words a correcting sentence shares with the rule it changes, and with the nearest other rule.
import { byId, CORPUS } from "./corpus";
import { words } from "./model";

const shared = (a: string, b: string): number => {
    const wa = words(a);
    let n = 0;
    for (const w of words(b)) if (wa.has(w)) n += 1;
    return n;
};
const rules = CORPUS.filter((s) => s.kind === "rule");
const row = (label: string, pairs: Array<{ q: string; t: string }>): void => {
    const counts = pairs.map(({ q, t }) => shared(q, t));
    const ofTarget = pairs.map(({ q, t }) => shared(q, t) / Math.max(1, words(t).size));
    const hist = new Map<number, number>();
    for (const c of counts) hist.set(c, (hist.get(c) ?? 0) + 1);
    const sorted = [...ofTarget].sort((a, b) => a - b);
    console.log(
        `${label}: n=${pairs.length} shared words min=${Math.min(...counts)} max=${Math.max(...counts)} histogram=${JSON.stringify([...hist.entries()].sort((a, b) => a[0] - b[0]))} share of the target's words min=${sorted[0]?.toFixed(2)} median=${sorted[Math.floor(sorted.length / 2)]?.toFixed(2)} max=${sorted.at(-1)?.toFixed(2)}`,
    );
};
const changes = CORPUS.filter((s) => s.target);
row(
    "right target (correction or retraction against the rule it changes)",
    changes.map((s) => ({ q: s.text, t: (byId.get(s.target as string) as { text: string }).text })),
);
const nearestOther = (q: string, except: string, pool: readonly { id: string; text: string }[]) =>
    pool
        .filter((r) => r.id !== except)
        .map((r) => ({ r, n: shared(q, r.text) }))
        .sort((a, b) => b.n - a.n)[0];
row(
    "wrong target, phase B (correction or retraction against the nearest other rule)",
    changes.flatMap((s) => {
        const other = nearestOther(s.text, s.target as string, rules);
        return other ? [{ q: s.text, t: other.r.text }] : [];
    }),
);
row(
    "wrong target, phase A (a new rule against the nearest rule typed before it)",
    rules.flatMap((s, i) => {
        const other = nearestOther(s.text, s.id, rules.slice(0, i));
        return other ? [{ q: s.text, t: other.r.text }] : [];
    }),
);
let beaten = 0;
for (const s of changes) {
    const target = byId.get(s.target as string) as { text: string };
    const other = nearestOther(s.text, s.target as string, rules);
    if (other && other.n >= shared(s.text, target.text)) beaten += 1;
}
console.log(`right targets that another rule ties or beats in shared words: ${beaten} of ${changes.length}`);

// The daemon's `restates(primary, further)`: the further one holds at least half of the primary's content words.
const restates = (primary: string, further: string): boolean => {
    const p = words(primary);
    return p.size > 0 && 2 * shared(primary, further) >= p.size;
};
let exempt = 0;
let half = 0;
for (const s of changes) {
    const target = byId.get(s.target as string) as { text: string };
    const other = nearestOther(s.text, s.target as string, rules);
    if (!other) continue;
    if (restates(other.r.text, target.text)) exempt += 1;
    if (2 * other.n >= words(other.r.text).size) half += 1;
}
console.log(`phase B wrong targets that the right target "restates" (the guard's exemption would let them through): ${exempt} of ${changes.length}`);
console.log(`phase B wrong targets of which the correction holds at least half the content words: ${half} of ${changes.length}`);
let halfA = 0;
let overA = 0;
rules.forEach((s, i) => {
    const other = nearestOther(s.text, s.id, rules.slice(0, i));
    if (!other || other.n === 0) return;
    if (2 * other.n >= words(other.r.text).size) halfA += 1;
    if (2 * other.n > words(other.r.text).size) overA += 1;
});
console.log(`phase A wrong targets of which the new rule holds at least half the content words: ${halfA} of 39; more than half: ${overA}`);
