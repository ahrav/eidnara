// Seat h293: the table of request by what left it, for a list of cells: bun table.ts <title> <cell> [<cell> ...]
// A row a turn: the turn's last conversation request as tokens (bytes/4 at the scripted provider) and, in brackets,
// the heavy tool outputs that stand in it; behind it the events of the turn:
//   C the harness's own compaction ran (calls and tokens in the foot), S a summary of Eidnara's summarizer was asked,
//   X the provider refused a request as too long, 2 the agent ran a tool again for a row it had read before,
//   ! the turn came back with no answer.
// The foot: tokens of all conversation requests, cached and uncached by an ideal prefix cache (the prefix a request
// shares with the conversation's request before it; cold behind a pause), the priced sum 1.25 x uncached + 0.1 x cached,
// and the other calls of the day.
import { readFileSync } from "node:fs";
const S = "/data/tsw/tmp/h293.fyB2Cg";
const [title, ...cells] = process.argv.slice(2);
interface Req { caller: string; tokens: number; cachedTokens: number; uncachedTokens: number; heavy: number; reply: string; reduceOffered: boolean; tagged: number; whole: number }
interface Turn { turn: number; typed: string; answered: string; requests: Req[] }
interface Out { turns: Turn[]; steps: Array<{ step: string }>; userFile: unknown; build: string; arm: string }
const outs = cells.map((c) => JSON.parse(readFileSync(`${S}/out/${c}.json`, "utf8")) as Out);
const pauses = outs.map((o) => new Set(o.steps.map((s) => /ahead of turn (\d+)/.exec(s.step)?.[1]).filter(Boolean).map(Number)));
const k = (n: number): string => (n >= 1000 ? `${(n / 1000).toFixed(1)}k` : String(n));
console.log(`### ${title}\n`);
console.log(`| turn | typed | ${cells.join(" | ")} |`);
console.log(`| --- | --- | ${cells.map(() => "---").join(" | ")} |`);
const foot = cells.map(() => ({ sent: 0, cached: 0, uncached: 0, requests: 0, max: 0, own: {} as Record<string, { n: number; tokens: number }>, drops: 0, reduceCalls: 0, offered: 0, noAnswer: 0, reruns: 0 }));
const maxTurns = Math.max(...outs.map((o) => o.turns.length));
for (let t = 0; t < maxTurns; t++) {
    const row: string[] = [];
    let typed = "";
    outs.forEach((o, i) => {
        const turn = o.turns[t];
        if (!turn) {
            row.push("");
            return;
        }
        typed = turn.typed;
        const f = foot[i] as (typeof foot)[number];
        const conv = turn.requests.filter((r) => r.caller === "conversation");
        let events = "";
        conv.forEach((r, n) => {
            const cold = n === 0 && (pauses[i] as Set<number>).has(turn.turn);
            f.requests += 1;
            f.sent += r.tokens;
            f.cached += cold ? 0 : r.cachedTokens;
            f.uncached += cold ? Math.ceil(r.whole / 4) : r.uncachedTokens;
            f.max = Math.max(f.max, r.tokens);
            if (r.reduceOffered) f.offered += 1;
            if (/eidnara_reduce/.test(r.reply)) f.reduceCalls += 1;
        });
        for (const r of turn.requests) {
            if (r.caller === "conversation") continue;
            f.own[r.caller] ??= { n: 0, tokens: 0 };
            (f.own[r.caller] as { n: number; tokens: number }).n += 1;
            (f.own[r.caller] as { n: number; tokens: number }).tokens += r.tokens;
        }
        if (turn.requests.some((r) => /compaction/.test(r.caller))) events += "C";
        if (turn.requests.some((r) => r.caller === "history_summarizer")) events += "S";
        if (turn.requests.some((r) => r.caller === "refused-too-long")) events += "X";
        if (/second run/.test(turn.answered)) {
            events += "2";
            f.reruns += 1;
        }
        if (turn.answered.trim() === "" || /^NO ANSWER|^LOST/.test(turn.answered)) {
            events += "!";
            f.noAnswer += 1;
        }
        const last = conv.at(-1);
        row.push(last ? `${k(last.tokens)} [${last.heavy}]${events ? ` ${events}` : ""}${(pauses[i] as Set<number>).has(turn.turn) ? " (pause)" : ""}` : `none${events ? ` ${events}` : ""}`);
    });
    console.log(`| ${t} | ${typed} | ${row.join(" | ")} |`);
}
const line = (name: string, f: (x: (typeof foot)[number]) => string): void => console.log(`| | ${name} | ${foot.map(f).join(" | ")} |`);
line("conversation requests", (x) => String(x.requests));
line("tokens sent in them", (x) => k(x.sent));
line("largest request", (x) => k(x.max));
line("cached (shared prefix)", (x) => k(x.cached));
line("uncached", (x) => k(x.uncached));
line("priced: 1.25 x uncached + 0.1 x cached", (x) => k(Math.round(1.25 * x.uncached + 0.1 * x.cached)));
line("requests that offered eidnara_reduce", (x) => `${x.offered} of ${x.requests}`);
line("turns with a call of eidnara_reduce", (x) => String(x.reduceCalls));
line("tool runs repeated for a row read before", (x) => String(x.reruns));
line("turns with no answer", (x) => String(x.noAnswer));
line("other calls: n (tokens)", (x) => Object.entries(x.own).filter(([c]) => c !== "memory_capture" && c !== "title").map(([c, v]) => `${c} ${v.n} (${k(v.tokens)})`).join("; ") || "none");
line("memory_capture calls (tokens)", (x) => `${x.own.memory_capture?.n ?? 0} (${k(x.own.memory_capture?.tokens ?? 0)})`);
console.log("");
