// The records of a comparison run, made a second time from the raw records: the seat's ledger of every request
// and answer at the model's boundary, the keyed arms' own log and call log, and nothing of the driver's rows.
// The rows it writes are scored by accountant.ts and laid beside the report; it also lays each field beside the
// driver's row. What the run keeps no raw record of is written as a marker and named in the table:
//   elapsed_ms of an answered task  (the sum of its calls' times at the model, a lower bound)
//   the store's bytes and the daemon's processor time  (zeros: the arm deletes its data root when it stops)
//   the capture of an Eidnara arm  (the extractor's proposals in the ledger, not the store's rows)
//
//   bun from-ledger.ts --ledger <file> --run <dir> --workflow <file> --labels <file> --out <dir>
import { createHash } from "node:crypto";
import { existsSync, mkdirSync, readFileSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { carries } from "./accountant";

type Json = any;
const flag = (name: string) => {
    const at = process.argv.indexOf(`--${name}`);
    if (at < 0) throw new Error(`--${name} is missing`);
    return process.argv[at + 1] as string;
};
const [ledgerFile, run, out] = [flag("ledger"), flag("run"), flag("out")];
const workflow = JSON.parse(readFileSync(flag("workflow"), "utf8"));
const labels = JSON.parse(readFileSync(flag("labels"), "utf8")).tasks;
const manifest = JSON.parse(readFileSync(join(run, "records/manifest.json"), "utf8"));
const DEADLINE = manifest.fixed.budget.task_budgets.hard_deadline_ms as number;
const PROMPTS: { id: string; prompt: string }[] = workflow.tasks;
const sha256 = (text: string) => createHash("sha256").update(text).digest("hex");
const jsonl = (path: string): Json[] => readFileSync(path, "utf8").split("\n").filter(Boolean).map((line) => JSON.parse(line));

/** JSON with the members of every object in the order of their names. */
function canon(value: Json): string {
    if (value === null || typeof value !== "object") return JSON.stringify(value);
    if (Array.isArray(value)) return `[${value.map(canon).join(",")}]`;
    return `{${Object.keys(value).sort().map((name) => `${JSON.stringify(name)}:${canon(value[name])}`).join(",")}}`;
}

/** Every text of a JSON value; a text that is JSON itself gives its own texts too, so that an escape joins no word. */
function texts(value: Json): string[] {
    if (typeof value === "string") {
        try {
            const inner = JSON.parse(value);
            if (inner !== null && typeof inner === "object") return [value, ...texts(inner)];
        } catch {}
        return [value];
    }
    if (value === null || typeof value !== "object") return [];
    return (Array.isArray(value) ? value : Object.values(value)).flatMap(texts);
}

const offers = (request: Json, tool: string) => (request.toolConfig?.tools ?? []).some((of: Json) => of.toolSpec?.name === tool);
const systemText = (request: Json) => (request.system ?? []).map((block: Json) => block.text ?? "").join("\n");
/** Whose call a request is, by what it holds: the agent offers its tools, and OpenCode names a session by a call too. */
function ownerOf(request: Json): "agent" | "title" | "product" {
    if (offers(request, "bash")) return "agent";
    return systemText(request).startsWith("You are a title generator") ? "title" : "product";
}

/** The task whose prompt the user typed last, and the message that holds it. */
function typed(request: Json): { id: string; at: number } | undefined {
    const messages: Json[] = request.messages ?? [];
    for (let at = messages.length - 1; at >= 0; at--) {
        if (messages[at].role !== "user") continue;
        const said = (messages[at].content as Json[]).flatMap((block) => (typeof block.text === "string" ? [block.text] : [])).join("\n");
        const held = PROMPTS.filter(({ prompt }) => said.includes(prompt)).sort((a, b) => said.lastIndexOf(b.prompt) - said.lastIndexOf(a.prompt));
        if (held[0]) return { id: held[0].id, at };
    }
    return undefined;
}

/** What an answer's events hold: its text, its tool call, the reason it stopped, and the usage that arrived. */
function answerOf(events: Json[]) {
    let [text, toolName, toolInput, stop, usage]: [string, string | undefined, string, string | undefined, Json] = ["", undefined, "", undefined, undefined];
    for (const event of events) {
        if (event.contentBlockStart?.start?.toolUse) toolName = event.contentBlockStart.start.toolUse.name;
        if (typeof event.contentBlockDelta?.delta?.text === "string") text += event.contentBlockDelta.delta.text;
        if (typeof event.contentBlockDelta?.delta?.toolUse?.input === "string") toolInput += event.contentBlockDelta.delta.toolUse.input;
        if (event.messageStop) stop = event.messageStop.stopReason;
        if (event.metadata?.usage) usage = event.metadata.usage;
    }
    return { text, tool: toolName === undefined ? undefined : { name: toolName, input: JSON.parse(toolInput || "{}") }, stop, usage };
}
const ledger = jsonl(ledgerFile).sort((a, b) => a.seq - b.seq);
const arms = [...new Set(ledger.map((line) => line.arm as string))];
const lastBlock = (text: string) => {
    const end = text.lastIndexOf("</project-memory>");
    const start = text.lastIndexOf("<project-memory>", end);
    return end < 0 || start < 0 ? "" : text.slice(start, end);
};

interface Made {
    row: Json;
    /** What stands in the row as a marker and not as a reading. */
    markers: string[];
}

function rowsOf(arm: string): Made[] {
    const [, age, means] = /-(fresh|aged)-(none|keyed|eidnara|eidnara_off)$/.exec(arm) as RegExpExecArray;
    const place = join(run, "arms", `0-${age}-${means}`);
    const lines = ledger.filter((line) => line.arm === arm);
    // The calls of a task: the agent's requests that hold its prompt last, and every other call from the first of
    // them up to the first request of the next task.
    const windows = new Map<string, Json[]>();
    let living: string | undefined;
    for (const line of lines) {
        const owner = ownerOf(line.request);
        const task = owner === "agent" ? typed(line.request)?.id : undefined;
        if (task !== undefined) living = task;
        if (living === undefined) continue;
        if (!windows.has(living)) windows.set(living, []);
        (windows.get(living) as Json[]).push({ ...line, owner, answer: answerOf(line.events ?? []) });
    }
    const log: Json[] = means === "keyed" ? jsonl(join(place, "keyed/turns.jsonl")) : [];
    const logText = (row: Json) => [row.user, ...row.tools.flatMap((tool: Json) => [tool.name, ...texts(tool.input), tool.output]), row.answer].join("\n");
    const keyedCalls: Json[] = means === "keyed" ? jsonl(join(place, "keyed/calls.jsonl")) : [];
    let keyedAt = 0;
    let productCalls = 0;
    // What the extractor proposed so far, by the ledger: every call of the arm ahead of a task's first request.
    const proposed = (before: number) =>
        lines
            .filter((line) => line.seq < before && ownerOf(line.request) === "product")
            .flatMap((line) => {
                try {
                    const decisions = JSON.parse(answerOf(line.events ?? []).text).decisions as Json[];
                    return decisions.flatMap(({ memories }) => (memories as Json[]).map(({ content }) => content as string));
                } catch {
                    return [];
                }
            });
    return PROMPTS.map(({ id, prompt }) => {
        const calls = windows.get(id) ?? [];
        const agent = calls.filter(({ owner }) => owner === "agent");
        const last = agent.at(-1);
        const markers: string[] = [];
        const isAnswered = last?.outcome === "answered" && last.answer.stop === "end_turn";
        const tools = agent.flatMap(({ answer }) => (answer.tool ? [answer.tool] : []));
        const modelCalls = calls.map(({ owner, outcome, answer, start_ms, end_ms }) => {
            const usage = outcome === "answered" ? answer.usage : undefined;
            return {
                owner: owner === "product" ? "product" : "harness",
                tokens_in: usage?.inputTokens ?? null,
                cache_read: usage ? (usage.cacheReadInputTokens ?? 0) : null,
                cache_write: usage ? (usage.cacheWriteInputTokens ?? 0) : null,
                tokens_out: usage?.outputTokens ?? null,
                elapsed_ms: Math.round(end_ms - start_ms),
            };
        });
        const request = last?.request;
        const at = request ? (typed(request)?.at ?? -1) : -1;
        const stages: Json = { capture: { text: "" }, retrieval: { text: "" }, selection: { text: "" } };
        if (means === "keyed") {
            const mine = log.findIndex((row) => row.user === prompt);
            stages.capture = { text: log.slice(0, mine < 0 ? log.length : mine).map(logText).join("\n") };
            const used = tools.filter(({ name }) => name.startsWith("keyed_")).length;
            const answered = keyedCalls.slice(keyedAt, keyedAt + used);
            keyedAt += used;
            const byId = new Map(log.map((row) => [row.id as string, logText(row)]));
            stages.retrieval = { text: answered.flatMap(({ rows }) => rows as string[]).map((row) => byId.get(row) ?? "").join("\n") };
            const results = request ? (request.messages as Json[]).slice(at + 1).flatMap((m) => m.content as Json[]).flatMap((block) => (block.toolResult ? texts(block.toolResult.content) : [])) : [];
            stages.selection = request ? { text: results.join("\n") } : { unseen: "no request of the agent" };
        } else if (means === "eidnara") {
            markers.push("capture: the extractor's proposals, not the store's rows");
            stages.capture = { text: proposed(agent[0]?.seq ?? Number.POSITIVE_INFINITY).join("\n") };
            stages.retrieval = { unseen: "the run keeps no record of what a pass retrieved" };
            stages.selection = request ? { text: lastBlock(texts([request.system, request.messages?.[0]]).join("\n")) } : { unseen: "no request of the agent" };
        }
        stages.model_input = request ? { text: texts([request.system, request.messages]).join("\n") } : { unseen: "no request of the agent" };
        stages.final_action = isAnswered ? { text: last.answer.text } : { unseen: "no answer in time" };
        productCalls = modelCalls.filter(({ owner }) => owner === "product").length;
        let upkeep: Json = "none";
        if (means === "keyed") {
            const mine = log.findIndex((row) => row.user === prompt);
            const bytes = log.slice(0, mine + 1).reduce((total, row) => total + Buffer.byteLength(`${JSON.stringify(row)}\n`), 0);
            upkeep = { log: { bytes } };
        } else if (means !== "none") {
            markers.push("upkeep: no raw record of the store's bytes or of the daemon's processor time (zeros)");
            upkeep = { index: { store: { file: 0, wal: 0, shm: 0 }, processor_ms: 0, product_calls: productCalls } };
        }
        if (isAnswered) markers.push("elapsed_ms: the sum of the calls' times at the model, a lower bound");
        const row = {
            task: id,
            prompt_digest: sha256(prompt),
            answer: isAnswered ? last.answer.text : null,
            censored: isAnswered ? null : "hard_deadline_ms",
            elapsed_ms: isAnswered ? Math.round(agent.reduce((total, call) => total + call.end_ms - call.start_ms, 0)) : DEADLINE,
            model_calls: modelCalls,
            tool_calls: tools.map(({ name, input }) => ({ name, key: sha256(`[${JSON.stringify(name)},${canon(input)}]`) })),
            stages,
            upkeep,
        };
        return { row, markers };
    });
}
mkdirSync(join(out, "records"), { recursive: true });
writeFileSync(join(out, "records/manifest.json"), readFileSync(join(run, "records/manifest.json")));
const table: string[] = ["arm\ttask\tfield\tverdict\tfrom the raw records\tthe driver's row"];
const tally = { equal: 0, different: 0, bound: 0, marker: 0 };
const lay = (arm: string, task: string, field: string, mine: unknown, theirs: unknown, kind: "exact" | "bound" | "marker" = "exact") => {
    const [a, b] = [JSON.stringify(mine), JSON.stringify(theirs)];
    let verdict = a === b ? "equal" : "DIFFERENT";
    if (kind === "bound") verdict = (mine as number) <= (theirs as number) ? "lower bound holds" : "LOWER BOUND BROKEN";
    if (kind === "marker") verdict = "not computable";
    tally[kind === "exact" ? (a === b ? "equal" : "different") : kind]++;
    table.push([arm.replace(/^.*-(fresh|aged)-/, "$1-"), task, field, verdict, a.slice(0, 160), b.slice(0, 160)].join("\t"));
};
for (const arm of arms) {
    const file = join(run, "records", `${arm}.jsonl`);
    if (!existsSync(file)) continue;
    const [head, ...theirs] = jsonl(file);
    const made = rowsOf(arm);
    const { run: _lived, ...bare } = head;
    writeFileSync(join(out, "records", `${arm}.jsonl`), [bare, ...made.map(({ row }) => row)].map((line) => `${JSON.stringify(line)}\n`).join(""));
    const age = head.age as "fresh" | "aged";
    for (const [i, { row }] of made.entries()) {
        const other = theirs[i];
        const label = labels[row.task];
        const values: string[] = [...(label.required === null ? [] : [label.required]), ...label.replaced[age]];
        lay(arm, row.task, "answer", row.answer, other.answer);
        lay(arm, row.task, "censored", row.censored, other.censored);
        if (row.censored === null) lay(arm, row.task, "elapsed_ms", row.elapsed_ms, other.elapsed_ms, "bound");
        else lay(arm, row.task, "elapsed_ms", row.elapsed_ms, other.elapsed_ms);
        const calls = (of: Json) => (of.model_calls as Json[]).map((c) => [c.owner, c.tokens_in, c.cache_read, c.cache_write, c.tokens_out].join(":")).sort();
        lay(arm, row.task, "model_calls (owner and four token figures)", calls(row), calls(other));
        lay(arm, row.task, "model_calls elapsed_ms, summed", (row.model_calls as Json[]).reduce((t, c) => t + c.elapsed_ms, 0), (other.model_calls as Json[]).reduce((t, c) => t + c.elapsed_ms, 0), "marker");
        lay(arm, row.task, "tool_calls names", row.tool_calls.map((c: Json) => c.name), other.tool_calls.map((c: Json) => c.name));
        lay(arm, row.task, "tool_calls keys", row.tool_calls.map((c: Json) => c.key), other.tool_calls.map((c: Json) => c.key));
        for (const stage of ["capture", "retrieval", "selection", "model_input", "final_action"]) {
            const bits = (of: Json) => (typeof of.stages[stage].text === "string" ? values.map((value) => `${value}:${carries(of.stages[stage].text, value) ? "carried" : "absent"}`).join(" ") || "seen" : "unseen");
            lay(arm, row.task, `stage ${stage}`, bits(row), bits(other));
        }
        if (row.upkeep === "none" || row.upkeep.log) lay(arm, row.task, "upkeep", row.upkeep, other.upkeep);
        else {
            lay(arm, row.task, "upkeep product_calls", row.upkeep.index.product_calls, other.upkeep.index?.product_calls);
            lay(arm, row.task, "upkeep store and processor_ms", "no raw record", [other.upkeep.index?.store, other.upkeep.index?.processor_ms], "marker");
        }
    }
    // The searches of the product whose result a task's last request holds, and whether the fused route gave each.
    if (head.run?.fused_searches) {
        const mine = made.flatMap(({ row }) => (row.tool_calls as Json[]).filter(({ name }) => name === "eidnara_search").length).reduce((t, n) => t + n, 0);
        lay(arm, "head", "run.fused_searches (count of searches)", mine, head.run.fused_searches.length);
    }
    if (head.run?.stored_memories) lay(arm, "head", "run.stored_memories", "no raw record (the store is gone)", head.run.stored_memories, "marker");
    lay(arm, "head", "run.work_turns", "no raw record (the gateway answers these requests itself)", `${head.run?.work_turns?.turns?.length} turns`, "marker");
}
writeFileSync(join(out, "rows.tsv"), `${table.join("\n")}\n`);
console.log(`from-ledger: ${JSON.stringify(tally)}; ${table.length - 1} fields laid side by side in ${join(out, "rows.tsv")}`);
