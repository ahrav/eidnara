// report.ts: the table of the walk for the requests: one row a correction, the careful reader's telling (a) beside the
// eager reader's (b) where the two differ. Reads out/table-<lane>.md (table.ts) and out/search-<lane>.json (searchfull.ts).
import { readFileSync } from "node:fs";
import { CORRECTIONS } from "./cast";
import { S } from "./lib";
const rowsOf = (lane: string): Map<string, string[]> => {
    const m = new Map<string, string[]>();
    for (const line of readFileSync(`${S}/out/table-${lane}.md`, "utf8").split("\n")) {
        const cells = line.split("|").map((c) => c.trim());
        if (/^C\d\d$/.test(cells[1] ?? "")) m.set(cells[1] as string, cells);
    }
    return m;
};
const searchOf = (lane: string): Map<string, { results: number; newAt: number; oldAt: number }> => {
    const m = new Map<string, { results: number; newAt: number; oldAt: number }>();
    for (const o of JSON.parse(readFileSync(`${S}/out/search-${lane}.json`, "utf8")) as Array<{ id: string; harness: string; results: number; newAt: number; oldAt: number }>) m.set(`${o.id}-${o.harness}`, o);
    return m;
};
const [A, B] = [rowsOf("a"), rowsOf("b")];
const [SA, SB] = [searchOf("a"), searchOf("b")];
const next = (cells: string[], s: Map<string, { results: number; newAt: number; oldAt: number }>, id: string, h: "pi" | "oc"): string => {
    const block = (cells[h === "pi" ? 8 : 9] ?? "").split(";")[0]?.replace("block ", "") ?? "";
    const o = s.get(`${id}-${h}`);
    const search = o ? `${o.newAt ? `new@${o.newAt}` : "-"}${o.oldAt ? `, old@${o.oldAt}` : ""} of ${o.results}` : "?";
    return `block ${block === "-" ? "neither" : block}; search ${search}`;
};
const line = (who: string, id: string, cells: string[], s: Map<string, { results: number; newAt: number; oldAt: number }>): string => {
    const c = CORRECTIONS.find((x) => x.id === id);
    const pi = next(cells, s, id, "pi");
    const oc = next(cells, s, id, "oc");
    const steps = (cells[4] ?? "").split(" ⏎ ");
    const typed = `${(steps[0] ?? "").slice(0, 84)}${(steps[0] ?? "").length > 84 ? "…" : ""}${steps.length > 1 ? ` (+${steps.length - 1})` : ""}`;
    const told = (cells[7] ?? "").length > 120 ? `${(cells[7] ?? "").slice(0, 120)}…` : (cells[7] ?? "");
    return `| ${id} ${who} | ${cells[2]}: ${cells[3]} | ${typed} | ${cells[5]} | ${c?.means === "NOTE" ? "the note" : cells[6]} | ${told} | ${pi === oc ? `both: ${pi}` : `Pi: ${pi} / OpenCode: ${oc}`} | ${(cells[10] ?? "").replace(/^\d /, "")} |`;
};
console.log("| id | road and harness: wording | typed first (+n further steps) | rows changed | should have | the product's first answer | the next Pi and OpenCode session | class |");
console.log("|---|---|---|---|---|---|---|---|");
for (const c of CORRECTIONS) {
    const a = A.get(c.id) as string[];
    const b = B.get(c.id) as string[];
    const la = line("", c.id, a, SA);
    const lb = line("", c.id, b, SB);
    const strip = (l: string): string => l.replace(/mem_[0-9a-f]{4}…/g, "mem_X").replace(/mem_[0-9a-f]{32}/g, "mem_X").replace(/"commitSeq":\d+,"knownAsOf":\d+/g, "").replace(/w\/[ab]\/shop/g, "w/X/shop").replace(/\d+ of \d+ memories/g, "N memories");
    const key = (cells: string[]): string => `${cells[5]}|${cells[8]?.split(";")[0]}|${cells[9]?.split(";")[0]}|${cells[10]}`;
    if (strip(la) === strip(lb) || key(a) === key(b)) console.log(la.replace(`| ${c.id}  |`, `| ${c.id} |`));
    else {
        console.log(line("careful", c.id, a, SA));
        console.log(line("eager", c.id, b, SB));
    }
}
