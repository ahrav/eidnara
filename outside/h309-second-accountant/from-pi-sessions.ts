// A third set of books for a Pi arm: what Pi itself wrote down of each task (its session files under the arm's
// home, `home/.pi/agent/sessions/<project>/*.jsonl`), laid beside the driver's rows: the answers, the stops, the
// agent's calls with their tokens, the tool calls with their keys, and Pi's own clock.
//
//   bun from-pi-sessions.ts --sessions <dir with one directory an arm: 0-<age>-<means>/*.jsonl> --run <dir>
//                           --workflow <file> --out <file.tsv>
import { createHash } from "node:crypto";
import { readdirSync, readFileSync, writeFileSync } from "node:fs";
import { join } from "node:path";

type Json = any;
const flag = (name: string) => process.argv[process.argv.indexOf(`--${name}`) + 1] as string;
const [sessions, run, out] = [flag("sessions"), flag("run"), flag("out")];
const PROMPTS: { id: string; prompt: string }[] = JSON.parse(readFileSync(flag("workflow"), "utf8")).tasks;
const jsonl = (path: string): Json[] => readFileSync(path, "utf8").split("\n").filter(Boolean).map((line) => JSON.parse(line));
const sha256 = (text: string) => createHash("sha256").update(text).digest("hex");
function canon(value: Json): string {
    if (value === null || typeof value !== "object") return JSON.stringify(value);
    if (Array.isArray(value)) return `[${value.map(canon).join(",")}]`;
    return `{${Object.keys(value).sort().map((name) => `${JSON.stringify(name)}:${canon(value[name])}`).join(",")}}`;
}
const harness = JSON.parse(readFileSync(join(run, "records/manifest.json"), "utf8")).harnesses[0].name as string;
const table: string[] = ["arm\ttask\tfield\tverdict\tPi's session file\tthe driver's row"];
const tally: Record<string, number> = {};
const apart: number[] = [];
function lay(arm: string, task: string, field: string, mine: unknown, theirs: unknown, verdict?: string) {
    const [a, b] = [JSON.stringify(mine), JSON.stringify(theirs)];
    const word = verdict ?? (a === b ? "equal" : "DIFFERENT");
    tally[word] = (tally[word] ?? 0) + 1;
    table.push([arm, task, field, word, a.slice(0, 200), b.slice(0, 200)].join("\t"));
}

for (const age of ["fresh", "aged"]) {
    for (const means of ["none", "keyed", "eidnara", "eidnara_off"]) {
        const arm = `${age}-${means}`;
        const dir = join(sessions, `0-${arm}`);
        // The sessions in the order of their files' names, which begin with the time of their start.
        const messages: Json[] = readdirSync(dir).sort().flatMap((file) => jsonl(join(dir, file))).filter((line) => line.type === "message").map((line) => line.message);
        const rows: Json[] = jsonl(join(run, "records", `${harness}-${arm}.jsonl`)).slice(1);
        for (const { id, prompt } of PROMPTS) {
            const at = messages.findIndex((m) => m.role === "user" && (m.content as Json[]).some((part) => part.type === "text" && part.text === prompt));
            const row = rows.find((of) => of.task === id);
            if (at < 0) {
                lay(arm, id, "the task's turn", "absent", "present");
                continue;
            }
            let end = at + 1;
            while (end < messages.length && messages[end].role !== "user") end++;
            const answers = messages.slice(at + 1, end).filter((m) => m.role === "assistant");
            const last = answers.at(-1);
            const stopped = last === undefined || last.stopReason !== "stop";
            const text = stopped ? null : ((last.content as Json[]).filter((part) => part.type === "text").at(-1)?.text ?? null);
            const own = (row.model_calls as Json[]).filter((call) => call.owner === "harness");
            const tools = answers.flatMap((m) => (m.content as Json[]).filter((part) => part.type === "toolCall"));
            const sum = (of: (number | null)[]) => of.reduce((total: number, figure) => total + (figure ?? 0), 0);
            lay(arm, id, "answer", text, row.answer);
            lay(arm, id, "stopped ahead of an answer", stopped, row.censored !== null);
            lay(arm, id, "the agent's calls", answers.length, own.length);
            lay(arm, id, "tokens in", sum(answers.map((m) => m.usage.input + m.usage.cacheRead + m.usage.cacheWrite)), sum(own.flatMap((c) => [c.tokens_in, c.cache_read, c.cache_write])));
            lay(arm, id, "tokens out", sum(answers.map((m) => m.usage.output)), sum(own.map((c) => c.tokens_out)));
            lay(arm, id, "tool calls", tools.map((part) => part.name), row.tool_calls.map((call: Json) => call.name));
            lay(arm, id, "tool call keys", tools.map((part) => sha256(`[${JSON.stringify(part.name)},${canon(part.arguments)}]`)), row.tool_calls.map((call: Json) => call.key));
            if (!stopped) {
                const ms = last.timestamp + (last.durationMs ?? 0) - messages[at].timestamp;
                apart.push(row.elapsed_ms - ms);
                lay(arm, id, "time of the task, ms", ms, row.elapsed_ms, `the row is ${row.elapsed_ms - ms} ms above the file`);
            } else {
                lay(arm, id, "a call with no figure", `Pi wrote ${JSON.stringify(last?.usage?.input)}`, "null", "the file states 0 where the row states null");
            }
        }
    }
}
writeFileSync(out, `${table.join("\n")}\n`);
const sorted = [...apart].sort((a, b) => a - b);
const words = Object.entries(tally).filter(([word]) => !word.startsWith("the row is")).map(([word, n]) => `${word}: ${n}`).join("; ");
console.log(`from-pi-sessions: ${words}; times of ${sorted.length} answered tasks: the row less the file is ${sorted[0]} to ${sorted.at(-1)} ms, median ${sorted[Math.floor(sorted.length / 2)]} ms`);
