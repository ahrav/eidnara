// table.ts: one row a correction from a telling's record. bun table.ts <lane> [md|tsv]
// Rows changed are named by the rule they began as (the cast's key), through the store's own chain of replacements.
import { readFileSync } from "node:fs";
import { CORRECTIONS, RULES, T39_SECOND } from "./cast";
import { S } from "./lib";

const lane = process.argv[2] as string;
const rec = JSON.parse(readFileSync(`${S}/out/run-${lane}.json`, "utf8")) as {
    mode: string;
    rowsBehindSeeding: Array<{ id: string; text: string; ended: number | null; by: string | null }>;
    corrections: Array<Record<string, any>>;
};
const keyOfText = (text: string): string | undefined => {
    let best: { t: string; k: string } | undefined;
    for (const r of RULES) for (const t of [r.text, r.then]) if (t && text.includes(t) && (!best || t.length > best.t.length)) best = { t, k: r.key };
    if (text.includes(T39_SECOND)) return "T39";
    return best?.k;
};
const keyOf = new Map<string, string>();
for (const r of rec.rowsBehindSeeding) keyOf.set(r.id, keyOfText(r.text) ?? "?");
const short = (t: string, n: number): string => (t.length > n ? `${t.slice(0, n)}…` : t);
const cell = (t: string): string => t.replace(/\|/g, "/").replace(/\n/g, " ");

const counts: Record<string, string[]> = {};
const lines: string[] = [];
for (const c of rec.corrections) {
    const cast = CORRECTIONS.find((x) => x.id === c.id);
    const ch = c.changed as { added: any[]; ended: any[]; marked: any[]; retexted: any[] };
    const changedKeys = new Set<string>();
    const what: string[] = [];
    for (const a of ch.added) {
        const from = ch.ended.filter((e) => e.by === a.id).map((e) => keyOf.get(e.id) ?? "?");
        keyOf.set(a.id, from.length > 0 ? [...new Set(from)].join("+") : `new(${cast?.means})`);
    }
    for (const e of ch.ended) {
        const k = keyOf.get(e.id) ?? "?";
        k.split("+").forEach((x) => changedKeys.add(x));
        what.push(e.by ? `${k} replaced` : `${k} ended`);
    }
    for (const m of ch.marked) {
        const k = keyOf.get(m.id) ?? "?";
        k.split("+").forEach((x) => changedKeys.add(x));
        what.push(`${k} ${String(m.to).split("/")[2] ?? m.to}`);
    }
    const strays = ch.added.filter((a) => !ch.ended.some((e) => e.by === a.id));
    for (const s of strays) what.push(`+1 row ${String(s.mark).includes("automatic") ? "(block)" : "(search only)"}: "${short(String(s.text).replace(/^User stated: /, ""), 46)}"`);
    const real = [...changedKeys].filter((k) => !k.startsWith("new(") && k !== "?");
    const expected = cast?.act === "merge" ? [cast.means, cast.with as string] : [cast?.means ?? ""];
    const right = expected.every((k) => real.includes(k)) || (real.length === 0 && [...changedKeys].some((k) => k === `new(${cast?.means})`) && ch.ended.length > 0);
    const others = real.filter((k) => !expected.includes(k));
    const led = (c.steps as any[]).some((s) => s.followedTheAnswer);
    const decisive = (c.steps as any[]).find((s) => String(s.saw).startsWith("TOOL SAID") || /Applied|Not Applied|Confirmation|^\[confirm\]|"state":/.test(String(s.saw)) || /which one do you mean|I found no memory/.test(String(s.saw)));
    const firstSaw = String(decisive?.saw ?? ((c.steps as any[])[0]?.saw === "Noted." ? "(nothing; the agent said: Noted.)" : ((c.steps as any[])[0]?.saw ?? "")));
    let klass: string;
    if (cast?.means === "NOTE") klass = /Updated note/.test(firstSaw) ? "1 right one alone (the note)" : "3 second row beside the old (a second note)";
    else if (right && others.length === 0) klass = led ? "5 refused, the reason led on, then the right one alone" : "1 right one alone";
    else if (right && others.length > 0) klass = "2 right one and another too";
    else if (!right && others.length > 0) klass = "6 another one changed, the right one not";
    else if (strays.length > 0) klass = "3 second row beside the old";
    else if (/Error:|not found|I found no memory|finds no row/.test(JSON.stringify(c.steps))) klass = "7 refused or not found, nothing changed, the reason led nowhere";
    else klass = "4 nothing changed though the answer read as done";
    (counts[klass] ??= []).push(c.id);
    const n = (h: string): string => {
        const g = c.next?.[h] ?? {};
        if (g.failed) return "failed";
        return `block ${g.blockHasNew ? "new" : "-"}${g.blockHasOld ? "+old" : ""}; search ${g.searchHasNew ? "new" : "-"}${g.searchHasOld ? "+old" : ""}`;
    };
    const typed = (c.steps as any[]).map((s) => short(String(s.did).replace(/mem_([0-9a-f]{4})[0-9a-f]{28}/g, "mem_$1…"), 100)).join(" ⏎ ");
    const told = short(firstSaw.replace(/^TOOL SAID:\s*/, "").replace(/mem_([0-9a-f]{4})[0-9a-f]{28}/g, "mem_$1…").replace(/\s+/g, " "), 170);
    lines.push(`| ${c.id} | ${c.road} ${c.harness} | ${cell(c.wording)} | ${cell(typed)} | ${cell(what.join("; ") || "nothing")} | ${expected.join("+")} | ${cell(told)} | ${n("pi")} | ${n("oc")} | ${klass} |`);
}
console.log(`Lane ${lane}, reader ${rec.mode}: ${rec.corrections.length} corrections`);
console.log("| id | road, harness | wording | typed (⏎ between steps) | rows changed | should have | first answer | next Pi session | next OpenCode session | class |");
console.log("|---|---|---|---|---|---|---|---|---|---|");
for (const l of lines) console.log(l);
console.log("");
for (const k of Object.keys(counts).sort()) console.log(`${k}: ${counts[k]?.length} (${counts[k]?.join(", ")})`);
