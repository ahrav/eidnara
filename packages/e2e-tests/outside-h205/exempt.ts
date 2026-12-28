// Seat h205: the wrong target of phase B that the guard's exemption for restatements lets through.
import { byId, CORPUS } from "./corpus";
import { words } from "./model";
const shared = (a: string, b: string): number => {
    const wa = words(a);
    let n = 0;
    for (const w of words(b)) if (wa.has(w)) n += 1;
    return n;
};
const rules = CORPUS.filter((s) => s.kind === "rule");
for (const s of CORPUS.filter((c) => c.target)) {
    const target = byId.get(s.target as string) as { id: string; text: string };
    const other = rules
        .filter((r) => r.id !== target.id)
        .map((r) => ({ r, n: shared(s.text, r.text) }))
        .sort((a, b) => b.n - a.n)[0];
    if (!other) continue;
    const p = words(other.r.text);
    if (2 * shared(other.r.text, target.text) >= p.size)
        console.log(
            `${s.id} "${s.text}"\n  right target ${target.id} "${target.text}" shares ${shared(s.text, target.text)}\n  wrong target ${other.r.id} "${other.r.text}" shares ${other.n}; its content words ${[...p].join(",")}; the right target holds ${shared(other.r.text, target.text)} of them`,
        );
}
