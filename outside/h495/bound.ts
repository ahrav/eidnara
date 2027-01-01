// Seat h495: what a Find costs at the candidates' bound: 1,024 candidates of 4,096 bytes each (made from the second
// remote's texts, joined and cut), against the best 32 of the same candidates, for a question of three terms and for
// one of 4,096 bytes. Each Find 20 times through one gateway; the median and the longest time, and the line's bytes.
// Run: bun bound.ts <program>
import { readFileSync } from "node:fs";
import { count, docTerms } from "./terms";

const [program] = process.argv.slice(2);
if (!program) throw new Error("usage: bun bound.ts <program>");
const home = "/home/tsw/research/outside";
const scratch = readFileSync(`${home}/scratch-path`, "utf8").trim();
const env = { PATH: "/usr/bin:/bin", HOME: `${scratch}/home`, XDG_CONFIG_HOME: `${scratch}/cfg`, XDG_DATA_HOME: `${scratch}/d1` };
const records: { key: string; text: string }[] = JSON.parse(readFileSync(`${home}/corpus-c/records.json`, "utf8"));
// 1,024 texts of exactly 4,096 bytes: the remote's texts one behind another, cut.
const whole = records.map((record) => record.text).join("\n");
const texts: string[] = [];
for (let at = 0; texts.length < 1024; at += 4096) texts.push(whole.slice(at, at + 4096));
const candidate = (at: number) => JSON.stringify({ source: "host_records", key: `big/${String(at).padStart(4, "0")}`, revision: 1, fields: [texts[at]] });
const lowered = texts.map((text) => text.toLowerCase());
const long = whole.slice(0, 4096).replace(/[^A-Za-z ]+/g, " ").slice(0, 4096);
const child = Bun.spawn([program, "gateway"], { env, stdin: "pipe", stdout: "pipe", stderr: "pipe" });
const decoder = new TextDecoder();
const reader = child.stdout.getReader();
let pending = "";
async function send(line: string): Promise<[any, number]> {
    const from = performance.now();
    child.stdin.write(line);
    await child.stdin.flush();
    for (;;) {
        const at = pending.indexOf("\n");
        if (at >= 0) {
            const got = pending.slice(0, at);
            pending = pending.slice(at + 1);
            return [JSON.parse(got), performance.now() - from];
        }
        const more = await reader.read();
        if (more.done) throw new Error("the gateway's output ended");
        pending += decoder.decode(more.value, { stream: true });
    }
}
const [bound] = await send(`${JSON.stringify({ bind: { request_id: "b1", versions: [2], workspace: "ws-h495", principal: "h495", host_session: "h495-bound", sources: ["memory", "host_records"], operations: ["find", "read"] } })}\n`);
let asked = 0;
console.log("| question | candidates sent | bytes of the line | median ms of 20 | longest | results | live among them | reports |");
console.log("| --- | --- | --- | --- | --- | --- | --- | --- |");
for (const [name, query] of [["three terms", "the scan bound of a Find"], [`4,096 bytes, ${docTerms(long).length} terms`, long]] as [string, string][]) {
    const terms = docTerms(query);
    const best = texts.map((_, at) => at).filter((at) => count(lowered[at], terms) > 0)
        .sort((a, b) => count(lowered[b], terms) - count(lowered[a], terms) || a - b).slice(0, 32);
    let whole32 = "";
    for (const [label, picked] of [["all 1,024", texts.map((_, at) => at)], ["the best 32", best]] as [string, number[]][]) {
        const head = (id: string) => JSON.stringify({ request_id: id, handle: bound.handle, query, sources: ["memory", "host_records"], limit: 32, deadline_ms: 5000 });
        const body = picked.map(candidate).join(",");
        const times: number[] = [];
        let got: any, bytes = 0;
        for (let round = 0; round < 20; round++) {
            const line = `{"find":${head(`f${++asked}`).slice(0, -1)},"candidates":[${body}]}}\n`;
            bytes = line.length;
            let ms: number;
            [got, ms] = await send(line);
            times.push(ms);
        }
        times.sort((a, b) => a - b);
        const results = JSON.stringify(got.results.map((result: any) => `${result.source}:${result.key}`));
        if (label === "all 1,024") whole32 = results;
        const reports = got.sources.map((report: any) => `${report.source} ${report.outcome}${report.gap ? ` ${report.gap}` : ""}`).join("; ");
        console.log(`| ${name} | ${label} | ${bytes} | ${times[10].toFixed(2)} | ${times[19].toFixed(2)} | ${got.results.length}${label === "the best 32" ? (results === whole32 ? ", the same as of all" : ", NOT the same as of all") : ""} | ${got.results.filter((result: any) => result.source === "host_records").length} | ${reports} |`);
    }
}
child.stdin.end();
await child.exited;
