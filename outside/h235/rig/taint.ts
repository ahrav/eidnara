// Seat h235's prototype of a taint check, run over the requests that the scripted model received in the walk.
// bun taint.ts <peer dir>:<label>...
// The source is each result of a listed tool (canary_* and read) as a session's requests show it; a session keeps
// the K-byte runs of every such result that it has seen. A sink is each other text of a request, which Eidnara
// keeps as text: an assistant's text, a user's text, a call's arguments, the result of a tool that is not listed.
// A sink is flagged where it holds one K-byte run of a source. The truth of this walk: a sink carries a listed
// tool's result where it holds a word that begins "vexorquint", since those words stand in such results alone.
import { existsSync, readFileSync } from "node:fs";

type Block = { text?: string; toolUse?: { toolUseId: string; name: string; input: unknown }; toolResult?: { toolUseId: string; content?: Array<{ text?: string; json?: unknown }> } };
type Request = { caller: string; body?: { messages?: Array<{ role: string; content?: Block[] }> } };
const listed = (name: string): boolean => name.startsWith("canary_") || name === "read";
const KS = [12, 16, 18, 24, 32, 40, 48];
const TRUTH = /vexorquint/i;

interface Tally { truePositive: number; falseNegative: number; falsePositive: number; trueNegative: number; missed: Set<string>; wrong: Set<string> }
const tallies = new Map<number, Tally>(KS.map((k) => [k, { truePositive: 0, falseNegative: 0, falsePositive: 0, trueNegative: 0, missed: new Set(), wrong: new Set() }]));
let sinks = 0;
let sources = 0;
let sourceBytes = 0;
let sinkBytes = 0;

for (const spec of process.argv.slice(2)) {
    const [dir, label] = spec.split(":") as [string, string];
    const file = `${dir}/logs/${label}.jsonl`;
    if (!existsSync(file)) continue;
    const runs = new Map<number, Set<string>>(KS.map((k) => [k, new Set<string>()]));
    const seenSources = new Set<string>();
    const seenSinks = new Set<string>();
    for (const line of readFileSync(file, "utf8").split("\n")) {
        if (!line) continue;
        const request = JSON.parse(line) as Request;
        if (request.caller !== "conversation" && request.caller !== "harness_summary") continue;
        const names = new Map<string, string>();
        for (const m of request.body?.messages ?? []) for (const b of m.content ?? []) if (b.toolUse) names.set(b.toolUse.toolUseId, b.toolUse.name);
        const found: Array<[string, string]> = [];
        for (const m of request.body?.messages ?? [])
            for (const b of m.content ?? []) {
                if (typeof b.text === "string") found.push([`${m.role} text`, b.text]);
                if (b.toolUse) found.push([`call of ${b.toolUse.name}`, JSON.stringify(b.toolUse.input)]);
                if (b.toolResult) {
                    const text = (b.toolResult.content ?? []).map((c) => c.text ?? JSON.stringify(c.json ?? "")).join("\n");
                    const name = names.get(b.toolResult.toolUseId) ?? "";
                    if (listed(name)) {
                        if (seenSources.has(text)) continue;
                        seenSources.add(text);
                        sources += 1;
                        sourceBytes += text.length;
                        for (const k of KS) for (let at = 0; at + k <= text.length; at++) (runs.get(k) as Set<string>).add(text.slice(at, at + k));
                    } else found.push([`result of ${name || "a tool"}`, text]);
                }
            }
        // The sources of a request are taken in before its sinks: a pass sees the whole window.
        for (const [kind, text] of found) {
            if (seenSinks.has(text)) continue;
            seenSinks.add(text);
            sinks += 1;
            sinkBytes += text.length;
            const carries = TRUTH.test(text);
            for (const k of KS) {
                const set = runs.get(k) as Set<string>;
                let flagged = false;
                for (let at = 0; at + k <= text.length && !flagged; at++) flagged = set.has(text.slice(at, at + k));
                const tally = tallies.get(k) as Tally;
                if (carries && flagged) tally.truePositive += 1;
                else if (carries) {
                    tally.falseNegative += 1;
                    tally.missed.add(`${label}: ${kind}: ${text.slice(0, 70).replace(/\s+/g, " ")}`);
                } else if (flagged) {
                    tally.falsePositive += 1;
                    tally.wrong.add(`${label}: ${kind}: ${text.slice(0, 70).replace(/\s+/g, " ")}`);
                } else tally.trueNegative += 1;
            }
        }
    }
}
console.log(`sources (results of listed tools): ${sources}, ${sourceBytes} bytes; sinks (other texts, each once a session): ${sinks}, ${sinkBytes} bytes`);
for (const k of KS) {
    const t = tallies.get(k) as Tally;
    console.log(`K=${k}: carries and flagged ${t.truePositive}, carries and missed ${t.falseNegative}, flagged and carries none ${t.falsePositive}, neither ${t.trueNegative}`);
    for (const m of [...t.missed].slice(0, k === 40 ? 20 : 6)) console.log(`   missed: ${m}`);
    for (const w of [...t.wrong].slice(0, 4)) console.log(`   flagged in error: ${w}`);
}
// The cost on this host: the runs of one result of 206,747 bytes, and the look through one text of 49,275 bytes, five times each.
const big = readFileSync("/data/tsw/tmp/h235.Wg71PQ/canary/large.txt", "utf8");
const prose = "The topic1 module keeps its ledger of ordinary work in plain rows and each row is read again by the next step of the same topic1 pass. ".repeat(365);
for (const k of [24, 40]) {
    const build: number[] = [];
    const check: number[] = [];
    for (let round = 0; round < 5; round++) {
        let from = performance.now();
        const set = new Set<string>();
        for (let at = 0; at + k <= big.length; at++) set.add(big.slice(at, at + k));
        build.push(performance.now() - from);
        from = performance.now();
        let hits = 0;
        for (let at = 0; at + k <= prose.length; at++) if (set.has(prose.slice(at, at + k))) hits += 1;
        check.push(performance.now() - from);
        if (round === 0) console.log(`K=${k}: ${set.size} distinct runs of the large result; ${hits} runs of the prose stand in it`);
    }
    const mid = (values: number[]): string => `${[...values].sort((a, b) => a - b)[2]?.toFixed(1)} ms (least ${Math.min(...values).toFixed(1)}, most ${Math.max(...values).toFixed(1)})`;
    console.log(`K=${k}: runs of ${big.length} bytes taken in: ${mid(build)}; ${prose.length} bytes looked through: ${mid(check)}`);
}
