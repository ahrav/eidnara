// Seat h312: the table of means by moment in the five words of the bet. bun final.ts <person> <look-label>[,<look-label>...]
// A cell is read from the first of the looks that asked for it and that was taken before any cure touched it.
import { existsSync, readFileSync } from "node:fs";
import { S } from "./lib";
import { cellsOf, value } from "./words";

const person = process.argv[2] as string;
const labels = (process.argv[3] as string).split(",");
interface Look { block: string[]; search: Record<string, { found: string[] }>; listPages: string[] }
const looks = labels.map((l) => JSON.parse(readFileSync(`${S}/out/looks/${person}-${l}.json`, "utf8")) as Look);
const rowsOf = (look: Look) => [...look.listPages.join("\n").matchAll(/- (mem_[0-9a-f]{32})\n\s+([^:\n]+): ([^\n]*)/g)].map((m) => ({ flag: (m[2] as string).trim(), text: m[3] as string }));

function state(look: Look, cell: string, kind: "p" | "d" | "c", mark: string): "gone" | "served" | "marked" | "search" {
    const b = look.block.includes(mark);
    const s = (look.search[`${cell}/${kind}`]?.found ?? []).includes(mark);
    const l = rowsOf(look).filter((r) => r.text.includes(mark));
    if (b) return "served";
    if (l.some((r) => /stale|not in block/.test(r.flag))) return "marked";
    if (s || l.length > 0) return "search";
    return "gone";
}
const WORD = { gone: "gone everywhere", served: "stands and is served", marked: "stands marked", search: "stands for search alone" };

const out: string[] = [];
const tally: Record<string, number> = {};
for (const c of cellsOf(person)) {
    if (!existsSync(`${S}/out/cells/${person}-${c.label}.json`)) continue;
    const look = looks.find((l) => l.search[`${c.label}/p`] !== undefined);
    if (!look) continue;
    const p = state(look, c.label, "p", value("p", c));
    const d = state(look, c.label, "d", value("d", c));
    const cc = state(look, c.label, "c", value("c", c));
    const e = state(look, c.label, "c", value("e", c));
    const edited = c.means === "edit" ? (["r", "s", "u"] as const).map((k, i) => state(look, c.label, (["p", "d", "c"] as const)[i] as "p", value(k, c))) : [];
    let correction: string;
    if (c.means === "edit") correction = cc === "gone" && e === "gone" && edited[2] === "served" ? "gone everywhere; the edited correction stands and is served, the earlier rule stays replaced by it" : `${WORD[cc]}; edited: ${edited[2]}; earlier: ${e}`;
    else if (cc === "served" && e === "gone") correction = "stands and is served; the earlier rule stays replaced by the correction that the person withdrew";
    else if (cc === "gone" && e === "served") correction = "gone everywhere; the earlier rule stands and is served (it was never replaced)";
    else correction = `${WORD[cc]}; earlier rule: ${WORD[e]}`;
    const pd = (x: typeof p, i: number): string => (c.means === "edit" ? (x === "gone" && edited[i] === "served" ? "gone everywhere; the edited one stands and is served" : `${WORD[x]}; edited: ${edited[i]}`) : WORD[x]);
    out.push(`| ${c.nn} | ${c.means} | ${c.moment} | ${pd(p, 0)} | ${pd(d, 1)} | ${correction} |`);
    const key = `${c.means}/${c.moment}: ${p}/${d}/${cc}/earlier ${e}`;
    tally[key] = (tally[key] ?? 0) + 1;
}
console.log("| cell | means | moment | the preference | the decision | the correction, and the earlier rule |");
console.log("|---|---|---|---|---|---|");
console.log(out.join("\n"));
