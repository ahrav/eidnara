// Seat h277: reads the cells' records into one summary a cell: the runs by what each hand was answered and what
// stood afterwards, the answers word for word (ids, counters and topic words masked), and what a new session holds.
// Run: bun table.ts [cell ...]  -> out/summary.md
import { existsSync, readdirSync, readFileSync, writeFileSync } from "node:fs";
import { OUT, S } from "./hands";

const want = process.argv.slice(2);
const files = readdirSync(OUT).filter((f) => f.endsWith(".json") && !f.startsWith("probe")).map((f) => f.replace(/\.json$/, "")).filter((n) => want.length === 0 || want.includes(n));
const cls = (answer: string): string => {
    if (/"outcome":"applied"/.test(answer)) return "applied";
    if (/"outcome":"already applied"/.test(answer)) return "already-applied";
    if (/Error: memory not found or not visible/.test(answer)) return "ERR not-found-or-not-visible";
    if (/Error: The object was superseded/.test(answer)) return "ERR superseded-reread";
    if (/rests on the user's own statement/.test(answer)) return "ERR users-own";
    if (/^(TOOL SAID:\s*)?Error:/.test(answer)) return `ERR ${answer.replace(/^TOOL SAID:\s*/, "").slice(7, 60)}`;
    if (/^Noted\.$/.test(answer.trim())) return "Noted.";
    const mark = /Eidnara Memory: ([A-Za-z ]+)/.exec(answer);
    if (mark) return `mark: ${mark[1]?.trim()}`;
    if (/^exit \d+ \| stdout: \{.*"state":"done"/.test(answer)) return "erase done";
    const pending = /"cause":"(\w+)".*"state":"pending"/.exec(answer);
    if (pending) return `erase pending (${pending[1]})`;
    if (/^exit 0 \| stdout: \{"object_id"/.test(answer)) return "seed ok";
    const seedNo = /seeding (\w+) \(([^)]*)\)/.exec(answer);
    if (seedNo) return `seed ${seedNo[1]} (${seedNo[2]})`;
    if (/^exit \d+/.test(answer)) return answer.replace(/mem_[0-9a-f]{32}/g, "mem_X").slice(0, 90);
    if (/NO ANSWER/.test(answer)) return "NO ANSWER";
    return `other: ${answer.slice(0, 50)}`;
};
const mask = (text: string, topic: string): string => text.replace(/mem_[0-9a-f]{32}/g, "mem_X").replaceAll(topic, "T").replace(/"(commitSeq|knownAsOf)":\d+/g, '"$1":N').replace(/Receipt #\d+/g, "Receipt #N").replace(/call-\d+/g, "call-N");
interface Run { i: number; topic: string; first: string; delta: number; restart: boolean; restartSaid?: string; a: { hand: string; act: string; answer: string; startMs: number; endMs: number }; b: { hand: string; act: string; answer: string; startMs: number; endMs: number }; told: { pi: string[]; oc: string[] }; peer: Array<{ at: string; who: string; caller: string; reply: string }>; after: { list?: string; listValues?: string[]; get?: string; show?: string; find?: Array<{ key: string; revision: number; label?: string }>; reads?: Array<{ summary?: string; label?: string; outcome?: string }>; readByFirstId?: { outcome?: string; summary?: string } | null; error?: string } }
const lines: string[] = [];
const rowsOut: string[] = [];
for (const name of files.sort()) {
    const record = JSON.parse(readFileSync(`${OUT}/${name}.json`, "utf8")) as { cell: string; kind: string; pair: string; what: string; runs: Run[]; listAtCellEnd?: Record<string, string[]>; openWindowsNextTurn?: { pi: { told: string[] }; oc: { told: string[] } }; newSession?: Record<string, { told: string[]; per: Record<string, { block: string[]; blockLines: string[]; search: string[]; searchSaid: string }> }>; hostRelaunches?: string[]; seconds?: number };
    lines.push(`\n## ${name}: ${record.kind}; ${record.pair}\n\n${record.what}. ${record.runs.length} runs, ${record.seconds ?? "?"} s.\n`);
    const sigs = new Map<string, string[]>();
    const answers = new Map<string, { text: string; n: number }>();
    for (const run of record.runs) {
        const t = run.topic;
        const listTags = (run.after.list ?? "").split("\n").filter((l) => /^\s+\S/.test(l) && !l.startsWith("- ")).map((l) => { const m = /^\s+([^:]*): (.*)$/.exec(l); return m ? `${m[1]}=${(/we use (\w+)|to (\w+) next|uses (\w+)/.exec(m[2] ?? "") ?? []).slice(1).find(Boolean) ?? "?"}` : l.trim(); });
        const late = (record.listAtCellEnd?.[t] ?? []).map((l) => { const m = /^mem_\w+ ([^:]*): (.*)$/.exec(l); return m ? `${m[1]}=${(/we use (\w+)|to (\w+) next|uses (\w+)/.exec(m[2] ?? "") ?? []).slice(1).find(Boolean) ?? "?"}` : l; });
        const fresh = (h: string): string => { const p = record.newSession?.[h]?.per?.[t]; return p ? `block[${p.block.join(",")}] search[${p.search.join(",")}]` : "-"; };
        const read = run.after.readByFirstId ? (run.after.readByFirstId.summary ? `content(${(/we use (\w+)|to (\w+) next|uses (\w+)/.exec(run.after.readByFirstId.summary) ?? []).slice(1).find(Boolean) ?? "?"})` : String(run.after.readByFirstId.outcome).slice(0, 40)) : "-";
        const find = (run.after.reads ?? []).map((r) => `${(/we use (\w+)|to (\w+) next|uses (\w+)/.exec(r.summary ?? "") ?? []).slice(1).find(Boolean) ?? r.outcome}${r.label ? `:${r.label}` : ""}`).join(",");
        const sig = `A[${run.a.hand}]=${cls(run.a.answer)} | B[${run.b.hand}]=${cls(run.b.answer)} | list at once: ${listTags.join("; ") || "(nothing)"} | Find: ${find || "(nothing)"} | Read by first id: ${read} | list at the cell's end: ${late.join("; ") || "(nothing)"} | new Pi: ${fresh("pi")} | new OpenCode: ${fresh("oc")}`;
        const key = `${run.restart ? "RESTART " : ""}${sig}`;
        sigs.set(key, [...(sigs.get(key) ?? []), run.restart ? "restart" : `${run.delta}`]);
        for (const side of [run.a, run.b]) {
            const k = `${side.hand} :: ${cls(side.answer)}`;
            const text = mask(side.answer, t);
            const have = answers.get(k);
            if (have) have.n += 1;
            else answers.set(k, { text, n: 1 });
        }
    }
    lines.push("Runs by outcome (B's offset behind A in ms, or restart):\n");
    for (const [sig, deltas] of sigs) lines.push(`- ${deltas.length} run(s) [${deltas.join(", ")}]: ${sig}`);
    lines.push("\nAnswers, word for word (first of each kind; mem_X an id, T the topic word):\n");
    for (const [k, v] of answers) lines.push(`- ${k} (${v.n}x): ${v.text.replace(/\n/g, " / ").slice(0, 900)}`);
    const told = record.runs.flatMap((r) => [...r.told.pi.map((x) => `pi: ${mask(x, r.topic)}`), ...r.told.oc.map((x) => `oc: ${mask(x, r.topic)}`)]).filter((x) => !/^\w+: \[(notify|entry)\] (## Eidnara Memory|\/eidnara-memory-mark)/.test(x) && !/\/eidnara-memory-mark was answered/.test(x));
    const toldKinds = new Map<string, number>();
    for (const x of told) toldKinds.set(x.slice(0, 500), (toldKinds.get(x.slice(0, 500)) ?? 0) + 1);
    lines.push(`\nTold unasked during the runs (beside a command's own answer): ${toldKinds.size === 0 ? "nothing" : ""}`);
    for (const [k, n] of toldKinds) lines.push(`- (${n}x) ${k.replace(/\n/g, " / ")}`);
    const next = record.openWindowsNextTurn;
    lines.push(`At the open windows' next turn: pi told ${JSON.stringify(next?.pi.told ?? []).slice(0, 700)}; oc told ${JSON.stringify(next?.oc.told ?? []).slice(0, 700)}`);
    lines.push(`New sessions told: pi ${JSON.stringify(record.newSession?.pi?.told ?? []).slice(0, 500)}; oc ${JSON.stringify(record.newSession?.oc?.told ?? []).slice(0, 500)}. Host relaunches: ${(record.hostRelaunches ?? []).length} ${JSON.stringify(record.hostRelaunches ?? []).slice(0, 300)}`);
    const restart = record.runs.find((r) => r.restart);
    if (restart) lines.push(`Restart said: ${String(restart.restartSaid).slice(0, 260)}`);
}
writeFileSync(`${S}/out/summary.md`, `${lines.join("\n")}\n`);
console.log(`${files.length} cells -> ${S}/out/summary.md (${lines.join("\n").length} bytes)`);
void existsSync;
void rowsOut;
