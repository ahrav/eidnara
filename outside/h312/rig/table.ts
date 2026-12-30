// Seat h312: the table of means by moment, from the cells' records and a look. bun table.ts <person> <look-label>
import { existsSync, readFileSync } from "node:fs";
import { S } from "./lib";
import { cellsOf, type Kind, value } from "./words";

const person = process.argv[2] as string;
const label = process.argv[3] as string;
const look = JSON.parse(readFileSync(`${S}/out/looks/${person}-${label}.json`, "utf8")) as { block: string[]; search: Record<string, { found: string[] }>; listPages: string[] };
const listText = look.listPages.join("\n");
const rows = [...listText.matchAll(/- (mem_[0-9a-f]{32})\n\s+([^:\n]+): ([^\n]*)/g)].map((m) => ({ id: m[1] as string, flag: (m[2] as string).trim(), text: m[3] as string }));
const listed = (mark: string): string => {
    const hit = rows.filter((r) => r.text.includes(mark));
    return hit.length === 0 ? "-" : hit.map((r) => r.flag).join("+");
};
const searchOf = (cell: string, kind: string, mark: string): boolean => (look.search[`${cell}/${kind}`]?.found ?? []).includes(mark);
/** One rule in a new session: B in the block, S in the agent's search by its matter, L in the list (with the list's word for it). */
function seen(cell: string, kind: "p" | "d" | "c", mark: string): string {
    const b = look.block.includes(mark);
    const s = searchOf(cell, kind, mark);
    const l = listed(mark);
    if (!b && !s && l === "-") return "gone";
    return `${b ? "block" : "-"}/${s ? "search" : "-"}/${l === "-" ? "-" : `list:${l}`}`;
}

console.log(`| cell | means | moment | preference | decision | correction | the earlier rule | edited forms | the session's next request held of the three | the harness showed of the three | readings answered behind the withdrawal |`);
console.log(`|---|---|---|---|---|---|---|---|---|---|---|`);
for (const c of cellsOf(person)) {
    const file = `${S}/out/cells/${person}-${c.label}.json`;
    if (!existsSync(file) || look.search[`${c.label}/p`] === undefined) continue;
    const rec = JSON.parse(readFileSync(file, "utf8")) as { error?: string; nextRequest?: { places?: Record<string, string[]>; summaries?: number; messages?: number } | string; shownAfter?: Record<string, string[]>; readingsBehind?: Array<{ caller: string; held?: boolean; readerGone?: boolean; names: string[]; replaces: boolean }> };
    const own = (["p", "d", "c", "r", "s", "u", "e"] as Kind[]).map((k) => value(k, c));
    const next = typeof rec.nextRequest === "object" ? rec.nextRequest : undefined;
    const held = next ? Object.entries(next.places ?? {}).filter(([m]) => own.includes(m)).map(([m, p]) => `${m}:${p.join("+")}`).join(" ") || "none" : String(rec.nextRequest ?? "?").slice(0, 40);
    const shown = Object.entries(rec.shownAfter ?? {}).map(([k, v]) => `${k}:${v.filter((m) => own.includes(m) || k === "session-gone").join(",")}`).filter((x) => !x.endsWith(":")).join(" ") || "none";
    const readings = (rec.readingsBehind ?? []).filter((r) => r.names.some((m) => own.includes(m)) || r.caller === "late-answer").map((r) => (r.caller === "late-answer" ? `late(${r.readerGone ? "reader gone" : "taken"})` : `read:${r.names.filter((m) => own.includes(m)).join(",")}${r.replaces ? "(replaces)" : ""}`)).join(" ") || "-";
    const edited = c.means === "edit" ? (["r", "s", "u"] as const).map((k, i) => `${k}=${seen(c.label, (["p", "d", "c"] as const)[i] as "p", value(k, c))}`).join(" ") : "";
    const e = value("e", c);
    const earlier = seen(c.label, "c", e);
    console.log(`| ${c.nn} | ${c.means} | ${c.moment} | ${seen(c.label, "p", value("p", c))} | ${seen(c.label, "d", value("d", c))} | ${seen(c.label, "c", value("c", c))} | ${earlier} | ${edited} | ${held}${next ? ` (summaries ${next.summaries}, ${next.messages} messages)` : ""} | ${shown} | ${readings}${rec.error ? ` ERROR ${rec.error.slice(0, 80)}` : ""} |`);
}
console.log(`\nlisted rows: ${rows.length}; block words: ${look.block.length}`);
