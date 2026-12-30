// searchfull.ts <lane>: the whole search answer that each next session's agent was given (from the peer's log of
// request bodies): how many results, at which rank the corrected value and the old value stand, and how many of the
// answer's bytes are the stored line of internal fields under a result.
import { readFileSync, writeFileSync } from "node:fs";
import { CORRECTIONS } from "./cast";
import { type Lane, peerRecords, S } from "./lib";
const laneName = process.argv[2] as string;
const lane: Lane = { name: laneName, port: 0 };
const out: Record<string, unknown>[] = [];
let all = 0;
let blobs = 0;
let results = 0;
for (const c of CORRECTIONS) {
    for (const h of ["pi", "oc"]) {
        const recs = peerRecords(lane, `${laneName}-${c.id}-next-${h}`).filter((r) => r.caller === "conversation");
        let said = "";
        for (const r of recs) {
            const last = r.body?.messages?.at(-1);
            for (const b of last?.content ?? []) {
                const tr = (b as { toolResult?: { content?: Array<{ text?: string }> } }).toolResult;
                if (tr) said = (tr.content ?? []).map((x) => x.text ?? "").join("\n");
            }
        }
        const parts = said.split(/\n(?=\[\d+\] \[)/).slice(1);
        const rank = (v: string): number => parts.findIndex((p) => p.includes(v)) + 1;
        const blob = parts.map((p) => p.split("\n").filter((l) => l.trim().startsWith("{\"anchor\"")).join("\n").length).reduce((a, b) => a + b, 0);
        all += said.length;
        blobs += blob;
        results += parts.length;
        out.push({ id: c.id, harness: h, results: parts.length, bytes: said.length, blobBytes: blob, newAt: rank(c.value), oldAt: rank(c.oldValue), first: (parts[0] ?? "").split("\n")[1]?.trim().slice(0, 90) });
    }
}
writeFileSync(`${S}/out/search-${laneName}.json`, JSON.stringify(out, null, 1));
for (const o of out) console.log(`${o.id} ${o.harness} results=${o.results} bytes=${o.bytes} blob=${o.blobBytes} new@${o.newAt} old@${o.oldAt} first="${o.first}"`);
console.log(`TOTAL answers=${out.length} bytes=${all} blobBytes=${blobs} results=${results} share=${(blobs / all).toFixed(3)}`);
