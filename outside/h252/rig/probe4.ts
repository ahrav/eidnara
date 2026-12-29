// Requests of a session that hold a search hint: bun probe4.ts <lane> <label>...   (seat h252)
import { readFileSync } from "node:fs";
const [lane, ...labels] = process.argv.slice(2);
for (const label of labels) {
    let recs: any[] = [];
    try { recs = readFileSync(`/data/tsw/tmp/h252.y1G6YZ/peer-${lane}/logs/${label}.jsonl`, "utf8").split("\n").filter(Boolean).map((l) => JSON.parse(l)); } catch { console.log(label, "no log"); continue; }
    const conv = recs.filter((x) => x.caller === "conversation");
    let withHint = 0; const heads = new Set<string>();
    for (const r of conv) {
        const texts: string[] = r.cut ? r.cut.messages.map((m: any) => m.head) : (r.body?.messages ?? []).flatMap((m: any) => (m.content ?? []).map((b: any) => b.text ?? ""));
        const hits = texts.filter((t) => t.includes("<eidnara-search-hint>"));
        if (hits.length) withHint++;
        for (const h of hits) heads.add(h.slice(h.indexOf("<eidnara-search-hint>"), h.indexOf("<eidnara-search-hint>") + 70).replace(/\n/g, " / "));
    }
    console.log(`${label}: conversation requests ${conv.length}, with a hint ${withHint}; distinct hints ${heads.size}: ${[...heads].join(" || ")}`);
}
