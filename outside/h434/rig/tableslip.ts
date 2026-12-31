// Seat h434: the result tables from out/rows.json: bun tableslip.ts writes out/table-1.md (counts) and out/table-2.md (words).
import { readFileSync, writeFileSync } from "node:fs";
import { S } from "./lib";

interface Row { cell: string; slip: string; harness: string; wants: string; wrote: string; ended: boolean; toolsS1: string; toolsS3: string; capture: number; summarizer: number; foldedAt: number | null; blockS2: string; blockS4: string; reduce: string; search: string; memoryTool: string; toldAtOpen: string[]; status: Array<{ session: string; lines: string[] }>; doctorBehindSlip: string; setupAgain: string | null; daemonLog: string[]; pluginLog: string[]; captureJobs: string; hintBytes: number }
const rows = JSON.parse(readFileSync(`${S}/out/rows.json`, "utf8")) as Row[];
const by = new Map(rows.map((r) => [r.cell, r]));
const ORDER = ["none", "ok-cap", "t-cap-str", "t-cap-num", "o-cap", "d-cap-first", "d-cap-last", "f-json", "f-proj-cap", "s-comma", "s-bom", "s-word", "ok-inj", "t-inj-str", "t-inj-str-r2", "t-inj-num", "o-inj", "o-inj-r2", "u-inj", "d-inj-first", "f-proj-inj", "ok-hint", "t-hint-str", "o-hint", "u-hint", "f-proj-hint", "ok-win", "ok-win-r2", "t-win-str", "t-win-str-r2", "t-win-num", "o-win", "p-win", "f-proj-win", "ok-sum", "t-sum-str", "t-sum-num", "o-sum", "p-sum", "d-sum-first", "f-proj-sum", "none-r2", "t-inj-str-fix", "t-win-str-fix"];
const base = { pi: by.get("pi-none") as Row, oc: by.get("oc-none") as Row };
const n = (t: string): number => Number(/^\d+/.exec(t)?.[0] ?? -1);
/** Did the capability that the person wrote off stop, by the counts of the scripted model? */
function took(r: Row): string {
    const tools = r.toolsS1;
    if (tools === "none") return "all of Eidnara off";
    if (/disabled by configuration/.test(r.memoryTool)) return "memory off whole";
    switch (r.wants) {
        case "C": return r.capture === 0 ? "yes" : "NO";
        case "B": return n(r.blockS2) === 0 && n(r.blockS4) === 0 ? "yes" : "NO";
        case "W": return r.summarizer === 0 && !tools.includes("reduce") ? "yes" : "NO";
        case "S": return r.summarizer === 0 && r.capture === 0 ? "yes" : "NO";
        case "H": return "not shown by a run";
        default: return "-";
    }
}
/** What went beside it: a capability that the right form of the same no leaves on. */
function beside(r: Row): string {
    const lost: string[] = [];
    if (r.toolsS1 === "none") return "the two tools, capture, the block, summaries, the edit";
    const okOf: Record<string, string> = { C: "ok-cap", B: "ok-inj", H: "ok-hint", W: "ok-win", S: "ok-sum", "-": "none" };
    const ok = by.get(`${r.harness === "pi" ? "pi" : "oc"}-${okOf[r.wants]}`) as Row;
    if (ok.capture > 0 && r.capture === 0) lost.push("capture");
    if (ok.summarizer > 0 && r.summarizer === 0) lost.push("summaries");
    if (ok.toolsS1.includes("reduce") && !r.toolsS1.includes("reduce")) lost.push("the edit");
    if (/disabled by configuration/.test(r.memoryTool)) lost.push("explicit memory");
    if (/^0,0/.test(r.search) && !/^0,0/.test(ok.search)) lost.push("search of stored memories");
    if (n(ok.blockS2) > 0 && n(r.blockS2) === 0 && r.capture > 0) lost.push("the block");
    return lost.join(", ") || "-";
}
const cfgTold = (r: Row): string => {
    const t = r.toldAtOpen.filter((x) => /config|Eidnara is off|Memory is off|eidnara\.jsonc/i.test(x));
    return t.length === 0 ? "0" : `${t.length}`;
};
const doctor = (r: Row): string => {
    const m = /PASS (\d+) \/ WARN (\d+) \/ FAIL (\d+)/.exec(r.doctorBehindSlip);
    return m ? `${m[1]}/${m[2]}/${m[3]}` : "?";
};
const pair = (a: string | number, b: string | number): string => (String(a) === String(b) ? String(a) : `${a} / ${b}`);
let t1 = "| slip | what the person wrote | wants off | took (Pi / OpenCode where they part) | extraction requests Pi / OpenCode | summaries Pi / OpenCode | block bytes in the 2nd, 4th session | Eidnara tools offered | went beside it | Pi: notices of the file in 4 starts | doctor PASS/WARN/FAIL, Pi | doctor, OpenCode |\n|---|---|---|---|---|---|---|---|---|---|---|---|\n";
const WANTS: Record<string, string> = { C: "capture", B: "the block", H: "the hint", W: "summaries and the edit", S: "the summarizer (summaries, capture)", "-": "nothing" };
let parted = 0;
for (const id of ORDER) {
    const pi = by.get(`pi-${id}`);
    const oc = by.get(`oc-${id}`);
    if (!pi || !oc || !pi.ended || !oc.ended) continue;
    if (took(pi) !== took(oc) || beside(pi) !== beside(oc)) parted += 1;
    const told = pi.toldAtOpen.filter((x) => /config|Eidnara is off|Memory is off|eidnara\.jsonc/i.test(x)).length;
    const tools = (r: Row): number => (r.toolsS1 === "none" ? 0 : r.toolsS1.split(",").length);
    t1 += `| ${id} | \`${pi.wrote.replaceAll("|", "/")}\` | ${WANTS[pi.wants]} | ${pair(took(pi), took(oc))} | ${pi.capture} / ${oc.capture} | ${pi.summarizer} / ${oc.summarizer} | ${pair(`${n(pi.blockS2)}, ${n(pi.blockS4)}`, `${n(oc.blockS2)}, ${n(oc.blockS4)}`)} | ${pair(tools(pi), tools(oc))} | ${pair(beside(pi), beside(oc))} | ${told} | ${doctor(pi)} | ${doctor(oc)} |\n`;
}
writeFileSync(`${S}/out/table-1.md`, t1);
console.log("rows in which the harnesses part in took or beside:", parted);

// Table 2: the words of each surface, one block a slip, shortened to the sentences that name the file, the key or the state.
const strip = (t: string): string => t.replace(new RegExp(`${S}/[hw]/(pi|oc)-[a-z0-9-]+/`, "g"), "~/").replace(/\s+/g, " ").trim();
const cutAt = (t: string, k: number): string => (t.length > k ? `${t.slice(0, k)}…` : t);
const toldOf = (r: Row): string[] => r.toldAtOpen.filter((x) => !/daemon is not up yet/.test(x)).map((x) => cutAt(strip(x), 300));
const statusOf = (r: Row): string[] => [...new Set(r.status.flatMap((s) => s.lines.filter((l) => /\*\*Memory:\*\*|\*\*Compaction:\*\*|UnknownError/.test(l)).map((l) => cutAt(strip(l).replace(/\d+ messages wait/, "N messages wait").replace(/the oldest since [^.]*\./, "the oldest since <time>.").replace(/"ref":"err_[0-9a-f]+"/, '"ref":"err_<id>"'), 230))))];
const doctorOf = (r: Row): string[] => r.doctorBehindSlip.split("\n").filter((l) => /WARN|FAIL/.test(l)).map((l) => cutAt(strip(l.replace(/^[▲■│└ ]+/, "")).replace(/\[(merged|user) config\]/, "[<tier> config]"), 250));
const show = (list: string[], none: string): string => (list.length ? list.join(" // ") : none);
let t2 = "";
for (const id of ORDER.filter((x) => !/-r2$|-fix$/.test(x))) {
    const pi = by.get(`pi-${id}`);
    const oc = by.get(`oc-${id}`);
    if (!pi || !oc || !pi.ended || !oc.ended) continue;
    const same = (a: string[], b: string[]): boolean => a.join("|") === b.join("|");
    const line = (name: string, a: string[], b: string[], none: string): string => `  - ${name}: Pi: ${show(a, none)}${same(a, b) ? "; OpenCode: the same" : `; OpenCode: ${show(b, none)}`}\n`;
    t2 += `- **${id}** \`${pi.wrote}\` (took: ${took(pi)}; beside it: ${beside(pi)})\n`;
    t2 += `  - at a start: Pi: ${show(toldOf(pi), "nothing of the file")}; OpenCode's server: ${show(toldOf(oc), "nothing of the file")}\n`;
    t2 += line("status", statusOf(pi), statusOf(oc), "no line of it");
    t2 += line(`doctor (Pi ${doctor(pi)}, OpenCode ${doctor(oc)})`, doctorOf(pi), doctorOf(oc), "no WARN, no FAIL");
    if (oc.setupAgain) t2 += `  - OpenCode's setup run again, as the README's row says: ${cutAt(strip(String(oc.setupAgain).split("\n").filter((l) => /■|Fold authority: |stays as it is|exit /.test(l)).map((l) => l.replace(/^[●■│ ]+/, "")).join(" // ")), 380)}\n`;
}
writeFileSync(`${S}/out/table-2.md`, t2);
console.log(t1.length, t2.length);
