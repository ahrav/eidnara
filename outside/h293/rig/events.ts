// Seat h293: request by what left it: for each cell, every request of the conversation at which something left the
// request, with what it held before and behind: bun events.ts <cell> ...
import { readFileSync } from "node:fs";
const S = "/data/tsw/tmp/h293.fyB2Cg";
interface Req { caller: string; tokens: number; cachedTokens: number; uncachedTokens: number; heavy: number }
interface Turn { turn: number; typed: string; answered: string; requests: Req[] }
console.log("| cell | turn | the request before, tokens [outputs] | this request, tokens [outputs] | outputs that left | tokens that left | by | shared with the request before | new to the cache |");
console.log("| --- | --- | --- | --- | --- | --- | --- | --- | --- |");
for (const cell of process.argv.slice(2)) {
    const out = JSON.parse(readFileSync(`${S}/out/${cell}.json`, "utf8")) as { turns: Turn[] };
    let prev: Req | undefined;
    let left = 0;
    let leftTokens = 0;
    for (const t of out.turns) {
        const conv = t.requests.filter((r) => r.caller === "conversation");
        const others = t.requests.filter((r) => r.caller !== "conversation" && r.caller !== "memory_capture" && r.caller !== "title");
        conv.forEach((r, i) => {
            // The first request of a turn adds a typed line; the second adds the turn's tool results.
            const added = i === 0 ? 0 : /^LOOK/.test(t.typed) ? 1 : 2;
            const gone = prev ? prev.heavy + added - r.heavy : 0;
            if (prev && gone > 0) {
                const by = others.some((o) => /compaction/.test(o.caller)) ? `the harness's compaction (${others.filter((o) => /compaction/.test(o.caller)).map((o) => o.tokens).join(" + ")} tokens of its own)` : others.some((o) => o.caller === "history_summarizer") ? "a drop, with a summary in the turn" : "a drop";
                const tokens = prev.tokens + added * 6560 - r.tokens;
                left += gone;
                leftTokens += tokens;
                console.log(`| ${cell} | ${t.turn} ${t.typed} | ${prev.tokens} [${prev.heavy}] | ${r.tokens} [${r.heavy}] | ${gone} | ${tokens} | ${by} | ${r.cachedTokens} | ${r.uncachedTokens} |`);
            }
            prev = r;
        });
    }
    console.log(`| ${cell} | the day | | | ${left} | ${leftTokens} | | | |`);
}
