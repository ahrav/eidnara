// The lines of a report under "What each arm lived", made a second time: the tasks answered, the searches that the
// fused route answered, the stored memories of both ages, and the calls and input tokens of the scripted turns of
// history. Each is computed (A) from the record's head and rows, and where a raw record holds it, (B) from the seat's
// ledger and (C) from OpenCode's own store. The seat wrote this after it had seen lines of compare_report.rs; the
// figures are counts and sums of members that docs/evaluator.md names.
//
//   bun lived-lines.ts --run <dir> --report <file> --ledger <file> --dbs <dir> --workflow <file>
import { Database } from "bun:sqlite";
import { readFileSync } from "node:fs";
import { join } from "node:path";

type Json = any;
const flag = (name: string) => process.argv[process.argv.indexOf(`--${name}`) + 1] as string;
const run = flag("run");
const report = readFileSync(flag("report"), "utf8");
const jsonl = (path: string): Json[] => readFileSync(path, "utf8").split("\n").filter(Boolean).map((line) => JSON.parse(line));
const ledger = jsonl(flag("ledger"));
const workflow = JSON.parse(readFileSync(flag("workflow"), "utf8"));
const PROMPTS: string[] = workflow.tasks.map((task: Json) => task.prompt);
const manifest = JSON.parse(readFileSync(join(run, "records/manifest.json"), "utf8"));
const harness = manifest.harnesses[0].name as string;

/** The lines of one arm's section of the report. */
function section(age: string, means: string): string[] {
    const head = `### ${harness}, ${age}, ${means}\n`;
    const from = report.indexOf(head);
    if (from < 0) return [];
    const to = report.indexOf("\n### ", from + head.length);
    return report.slice(from + head.length, to < 0 ? undefined : to).split("\n").filter((line) => line.startsWith("- "));
}
const records = new Map<string, { head: Json; rows: Json[] }>();
for (const age of ["fresh", "aged"]) {
    for (const means of ["none", "keyed", "eidnara", "eidnara_off"]) {
        const [head, ...rows] = jsonl(join(run, "records", `${harness}-${age}-${means}.jsonl`));
        records.set(`${age}-${means}`, { head, rows });
    }
}

/** The prompt that the user typed last in a request, and the message that holds it. */
function typed(request: Json): { prompt: string; at: number } | undefined {
    const messages: Json[] = request.messages ?? [];
    for (let at = messages.length - 1; at >= 0; at--) {
        if (messages[at].role !== "user") continue;
        const said = (messages[at].content as Json[]).flatMap((block) => (typeof block.text === "string" ? [block.text] : [])).join("\n");
        const held = PROMPTS.filter((prompt) => said.includes(prompt)).sort((a, b) => said.lastIndexOf(b) - said.lastIndexOf(a));
        if (held[0]) return { prompt: held[0], at };
    }
    return undefined;
}

let [equal, different, absent] = [0, 0, 0];
const lay = (arm: string, what: string, books: string, mine: string | undefined, lines: string[], find: RegExp) => {
    const printed = lines.map((line) => find.exec(line)?.[1]).find((hit) => hit !== undefined);
    if (mine === undefined) {
        absent++;
        console.log([arm, what, books, "not computable", "", printed ?? "not printed"].join("\t"));
        return;
    }
    if (printed === mine) equal++;
    else different++;
    console.log([arm, what, books, printed === mine ? "equal" : "DIFFERENT", mine, printed ?? "not printed"].join("\t"));
};

console.log("arm\tline\tbooks\tverdict\tmine\tthe report");
for (const [arm, { head, rows }] of records) {
    const [age, means] = arm.split("-") as [string, string];
    const lines = section(age, means);
    const calls = ledger.filter((line) => line.arm === `${harness}-${arm}`);
    const agent = calls.filter((line) => (line.request.toolConfig?.tools ?? []).some((tool: Json) => tool.toolSpec?.name === "bash"));
    // Tasks answered: A by the rows, B by the last answer of the agent to each prompt in the ledger.
    const answered = rows.filter((row) => row.answer !== null).length;
    const TASKS = /^- tasks: (\d+ answered, \d+ not answered)$/;
    lay(arm, "tasks answered", "A records", `${answered} answered, ${rows.length - answered} not answered`, lines, TASKS);
    const byLedger = PROMPTS.filter((prompt) => {
        const last = agent.filter((line) => typed(line.request)?.prompt === prompt).at(-1);
        const stop = (last?.events ?? []).find((event: Json) => event.messageStop)?.messageStop.stopReason;
        return last?.outcome === "answered" && stop === "end_turn";
    }).length;
    lay(arm, "tasks answered", "B ledger", `${byLedger} answered, ${PROMPTS.length - byLedger} not answered`, lines, TASKS);
    // Scripted turns of history: A by the head; C by OpenCode's store (the answers to the turns that ask no task).
    const turns: Json[] = head.run?.work_turns?.turns ?? [];
    const sum = (member: string) => turns.reduce((total, turn) => total + turn[member], 0);
    const WORK = /^- scripted work turns: (\d+ calls, about \d+ input tokens)/;
    lay(arm, "scripted work turns", "A records", `${sum("requests")} calls, about ${sum("input_tokens")} input tokens`, lines, WORK);
    const db = new Database(join(flag("dbs"), arm, "opencode.db"), { readonly: true });
    const messages = (db.query("select id, data from message order by time_created, id").all() as { id: string; data: string }[]).map(({ id, data }) => ({ id, ...JSON.parse(data) }));
    const texts = new Map((db.query("select message_id, data from part order by time_created, id").all() as { message_id: string; data: string }[]).flatMap(({ message_id, data }) => {
        const part = JSON.parse(data);
        return part.type === "text" ? [[message_id, part.text as string] as const] : [];
    }));
    let [history, stored, tokens] = [false, 0, 0];
    for (const message of messages) {
        if (message.role === "user") history = !PROMPTS.includes(texts.get(message.id) ?? "");
        else if (history) {
            stored++;
            tokens += message.tokens.input + message.tokens.cache.read + message.tokens.cache.write;
        }
    }
    db.close();
    lay(arm, "scripted work turns", "C OpenCode's store", `${stored} calls, about ${tokens} input tokens`, lines, WORK);
    if (means !== "eidnara" && means !== "eidnara_off") continue;
    // Searches of the product whose result a task's last request holds, and those the fused route answered.
    const fused: boolean[] = head.run?.fused_searches ?? [];
    const FUSED = /the fused route answered (\d+ of \d+ searches)/;
    lay(arm, "fused searches", "A records", `${fused.filter(Boolean).length} of ${fused.length} searches`, lines, FUSED);
    const results = PROMPTS.flatMap((prompt) => {
        const last = agent.filter((line) => typed(line.request)?.prompt === prompt).at(-1);
        const at = last ? (typed(last.request)?.at ?? -1) : -1;
        const blocks = ((last?.request.messages as Json[] | undefined) ?? []).slice(at + 1).flatMap((m) => m.content as Json[]);
        const uses = new Set(blocks.filter((block) => block.toolUse?.name === "eidnara_search").map((block) => block.toolUse.toolUseId));
        return blocks.filter((block) => block.toolResult && uses.has(block.toolResult.toolUseId)).map((block) => JSON.stringify(block.toolResult.content).includes("match=fused"));
    });
    lay(arm, "fused searches", "B ledger", `${results.filter(Boolean).length} of ${results.length} searches`, lines, FUSED);
    // Stored memories: A by the heads of both ages; B by the distinct texts that the extractor proposed (a stand-in).
    if (means !== "eidnara") continue;
    const STORED = /^- stored memories: (fresh project count \d+, aged project count \d+)$/;
    const count = (of: string) => records.get(`${of}-${means}`)?.head.run?.stored_memories?.count;
    lay(arm, "stored memories", "A records", `fresh project count ${count("fresh")}, aged project count ${count("aged")}`, lines, STORED);
    const proposed = (of: string) => {
        const all = ledger.filter((line) => line.arm === `${harness}-${of}-${means}` && !(line.request.toolConfig?.tools ?? []).length);
        const contents = all.flatMap((line) => {
            try {
                const text = (line.events as Json[]).map((event) => event.contentBlockDelta?.delta?.text ?? "").join("");
                return (JSON.parse(text).decisions as Json[]).flatMap(({ memories }) => (memories as Json[]).map(({ content }) => content as string));
            } catch {
                return [];
            }
        });
        return new Set(contents).size;
    };
    lay(arm, "stored memories", "B ledger (what the extractor proposed)", `fresh project count ${proposed("fresh")}, aged project count ${proposed("aged")}`, lines, STORED);
}
console.log(`lived-lines: ${equal} equal, ${different} different, ${absent} not computable`);
