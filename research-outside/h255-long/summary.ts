// Seat h255: bun summary.ts R UPTO ARM... prints one line an arm: what went out, what no cache held, the rewrites, the turn.
import { rows } from "./table.ts";
const [R, upto_, ...arms] = process.argv.slice(2) as [string, string, ...string[]];
const upto = Number(upto_);
for (const arm of arms) {
    const req = (rows(`${R}/${arm}`, "requests.jsonl") as any[]).filter((r) => r.turn > 0 && r.turn <= upto);
    const ok = req.filter((r) => r.status === 200);
    const calls = (rows(`${R}/${arm}`, "calls.jsonl") as any[]).filter((c) => c.turn > 0 && c.turn <= upto);
    const turns = (rows(`${R}/${arm}`, "turns.jsonl") as any[]).filter((t) => t.turn > 0 && t.turn <= upto && t.kind !== "probe");
    const busts = ok.filter((x) => x.bytes - x.same > 60000);
    const sorted = (list: number[]) => [...list].sort((a, b) => a - b);
    const tok = sorted(ok.map((x) => x.tokens));
    const msgs = sorted(ok.map((x) => x.messages));
    const ms = sorted(turns.map((t) => t.ms));
    const sum = calls.filter((c) => c.caller === "history_summarizer");
    const native = calls.filter((c) => c.caller === "native_compaction");
    const mb = (n: number) => (n / 1e6).toFixed(1);
    console.log(
        `${arm} to ${upto}: requests ${req.length}, refused ${req.length - ok.length}; no cache ${mb(ok.reduce((s, x) => s + x.bytes - x.same, 0))} MB of ${mb(ok.reduce((s, x) => s + x.bytes, 0))} MB; rewrites ${busts.length}, mean ${Math.round(busts.reduce((s, x) => s + x.bytes - x.same, 0) / 1000 / Math.max(1, busts.length))} KB; request tokens median ${tok[tok.length >> 1]}, 95th ${tok[Math.floor(tok.length * 0.95)]}, most ${tok.at(-1)}; messages tenth ${msgs[Math.floor(msgs.length / 10)]}, median ${msgs[msgs.length >> 1]}; summaries ${sum.length} (${Math.round(sum.reduce((s, c) => s + c.tokens, 0) / 1000)}k tokens), own compactions ${native.length} (${Math.round(native.reduce((s, c) => s + c.tokens, 0) / 1000)}k); turn median ${ms[ms.length >> 1]} ms, 95th ${ms[Math.floor(ms.length * 0.95)]}; errors ${turns.filter((t) => t.error).length}`,
    );
}
