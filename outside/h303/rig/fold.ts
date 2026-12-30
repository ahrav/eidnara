// Seat h303: a new session filled until Eidnara's summarizer is called; which made-up words the summarizer's requests hold outside the new messages.
// bun fold.ts <person> <label>
import { peerRecords, sleep } from "./lib";
import { open } from "./sess";
const [person, label] = process.argv.slice(2) as [string, string];
const cell = `fold-${label}`;
const s = await open(person, cell);
await s.prompt("Hello.").catch(() => "");
let calls = 0;
for (let turn = 1; turn <= 14 && calls < 2; turn++) {
    await s.prompt(`Tell me about the fold${turn} module.\nFILL 48 fold${turn}`).catch(() => "");
    await sleep(1200);
    calls = peerRecords(person, cell).filter((r) => r.caller === "history_summarizer").length;
}
await sleep(1500);
const records = peerRecords(person, cell);
const first = records.find((r) => r.caller === "conversation");
const blockMarks = [...new Set((/<project-memory>[\s\S]*?<\/project-memory>/.exec(JSON.stringify(first?.body ?? first?.cut ?? {}))?.[0] ?? "").match(/qvx\d\dzed/g) ?? [])].map((m) => m.slice(3, 5)).sort().join(",");
console.log(`block of this session: ${blockMarks || "-"}`);
for (const r of records.filter((x) => x.caller === "history_summarizer")) {
    const whole = JSON.stringify(r.body ?? r.cut ?? {});
    const at = whole.indexOf("<new_messages>");
    const outside = at >= 0 ? whole.slice(0, at) + whole.slice(whole.indexOf("</new_messages>", at)) : whole;
    const inside = at >= 0 ? whole.slice(at, whole.indexOf("</new_messages>", at)) : "";
    const short = (t: string): string => [...new Set(t.match(/qvx\d\dzed/g) ?? [])].map((m) => m.slice(3, 5)).sort().join(",") || "-";
    console.log(`summarizer call: ${r.bytes} bytes, body logged ${r.body ? "whole" : "cut"}; words outside <new_messages>: ${short(outside)}; inside: ${short(inside)}`);
}
console.log(`other callers in this cell: ${[...new Set(records.map((r) => r.caller))].join(", ")}`);
await s.quit();
process.exit(0);
