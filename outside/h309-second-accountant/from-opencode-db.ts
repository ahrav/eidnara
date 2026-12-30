// A third set of books: what OpenCode itself wrote down of each task (its own session store under the arm's
// home, `home/data/opencode/opencode.db`), laid beside the driver's rows. The run keeps these files by itself:
// the answers, the agent's calls with their tokens, the tool calls with their arguments, and the harness's own
// clock for each message. Nothing of the product's calls stands in them.
//
//   bun from-opencode-db.ts --dbs <dir with one copy of the store an arm: <age>-<means>/opencode.db> --run <dir>
//                           --workflow <file> --out <file.tsv> [--records-out <dir>]
//
// With --records-out it also writes each record a second time from the run's own files alone (OpenCode's store and
// a keyed arm's log), for accountant.ts to score: what no file of the run holds is written as `unseen` or as zero.
import { Database } from "bun:sqlite";
import { createHash } from "node:crypto";
import { existsSync, mkdirSync, readFileSync, writeFileSync } from "node:fs";
import { join } from "node:path";

type Json = any;
const flag = (name: string) => process.argv[process.argv.indexOf(`--${name}`) + 1] as string;
const [dbs, run, out] = [flag("dbs"), flag("run"), flag("out")];
const WORKFLOW = JSON.parse(readFileSync(flag("workflow"), "utf8"));
const PROMPTS: { id: string; prompt: string }[] = WORKFLOW.tasks;
/** Where a project asks a task: the session and the turn, as the gateways name a turn. */
function turnOf(age: string, task: string): string | undefined {
    for (const [session, turns] of (WORKFLOW.projects[age].sessions as Json[][]).entries()) {
        const at = turns.findIndex((turn) => turn.task === task);
        if (at >= 0) return `${session}:${at}`;
    }
    return undefined;
}
// With `--books`, the two files that the seat's prototype of the driver keeps under `results/<arm>/` are read too:
// `calls.jsonl` (each call's record of the gateways) and `readings.jsonl` (the `/proc` line and the size of each file
// of the stores at each task's reading).
const BOOKS = process.argv.includes("--books");
const TICKS_A_SECOND = 100;
const OF_THE_PRODUCT = ["memory_capture", "history_summarizer", "memory_classifier", "context_researcher"];
const sha256 = (text: string) => createHash("sha256").update(text).digest("hex");
function canon(value: Json): string {
    if (value === null || typeof value !== "object") return JSON.stringify(value);
    if (Array.isArray(value)) return `[${value.map(canon).join(",")}]`;
    return `{${Object.keys(value).sort().map((name) => `${JSON.stringify(name)}:${canon(value[name])}`).join(",")}}`;
}

const recordsOut = process.argv.includes("--records-out") ? flag("records-out") : undefined;
const jsonl = (path: string): Json[] => readFileSync(path, "utf8").split("\n").filter(Boolean).map((line) => JSON.parse(line));
/** Every text of a JSON value; a text that is JSON itself gives its own texts too. */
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

const table: string[] = ["arm\ttask\tfield\tverdict\tOpenCode's store\tthe driver's row"];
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
        const file = join(dbs, arm, "opencode.db");
        if (!existsSync(file)) continue;
        const db = new Database(file, { readonly: true });
        const messages = db.query("select id, session_id, data from message order by time_created, id").all() as { id: string; session_id: string; data: string }[];
        const parts = db.query("select message_id, data from part order by time_created, id").all() as { message_id: string; data: string }[];
        const partsOf = (id: string) => parts.filter((part) => part.message_id === id).map((part) => JSON.parse(part.data));
        const all = messages.map(({ id, session_id, data }) => ({ ...JSON.parse(data), session: session_id, parts: partsOf(id) }));
        const made: Json[] = [];
        const place = join(run, "arms", `0-${arm}`);
        const log: Json[] = means === "keyed" ? jsonl(join(place, "keyed/turns.jsonl")) : [];
        const logText = (row: Json) => [row.user, ...row.tools.flatMap((tool: Json) => [tool.name, ...texts(tool.input), tool.output]), row.answer].join("\n");
        const keyedCalls: Json[] = means === "keyed" ? jsonl(join(place, "keyed/calls.jsonl")) : [];
        let keyedAt = 0;
        const deadline = JSON.parse(readFileSync(join(run, "records", "manifest.json"), "utf8")).fixed.budget.task_budgets.hard_deadline_ms;
        const name = JSON.parse(readFileSync(join(run, "records", "manifest.json"), "utf8")).harnesses[0].name;
        const rows: Json[] = readFileSync(join(run, "records", `${name}-${arm}.jsonl`), "utf8").split("\n").filter(Boolean).slice(1).map((line) => JSON.parse(line));
        for (const { id, prompt } of PROMPTS) {
            const at = all.findIndex((m) => m.role === "user" && m.parts.some((part: Json) => part.type === "text" && part.text === prompt));
            const row = rows.find((of) => of.task === id);
            if (at < 0) {
                lay(arm, id, "the task's turn", "absent", "present");
                continue;
            }
            let end = at + 1;
            while (end < all.length && all[end].role === "assistant") end++;
            const answers = all.slice(at + 1, end);
            const last = answers.at(-1);
            const stopped = last === undefined || last.error !== undefined;
            const text = stopped ? null : (last.parts.filter((part: Json) => part.type === "text").at(-1)?.text ?? null);
            const own = (row.model_calls as Json[]).filter((call) => call.owner === "harness");
            const tools = answers.flatMap((m) => m.parts.filter((part: Json) => part.type === "tool"));
            lay(arm, id, "answer", text, row.answer);
            lay(arm, id, "stopped ahead of an answer", stopped, row.censored !== null);
            lay(arm, id, "the agent's calls", answers.length, own.length);
            const sum = (of: (number | null)[]) => of.reduce((total: number, figure) => total + (figure ?? 0), 0);
            lay(arm, id, "tokens in", sum(answers.map((m) => m.tokens.input + m.tokens.cache.read + m.tokens.cache.write)), sum(own.flatMap((c) => [c.tokens_in, c.cache_read, c.cache_write])));
            lay(arm, id, "tokens out", sum(answers.map((m) => m.tokens.output)), sum(own.map((c) => c.tokens_out)));
            if (own.some((call) => call.tokens_in === null)) {
                const aborted = answers.filter((m) => m.error !== undefined).map((m) => m.tokens.input);
                lay(arm, id, "a call with no figure", `OpenCode wrote ${JSON.stringify(aborted)}`, "null", "the store states 0 where the row states null");
            }
            lay(arm, id, "tool calls", tools.map((part) => part.tool), row.tool_calls.map((call: Json) => call.name));
            lay(arm, id, "tool call keys", tools.map((part) => sha256(`[${JSON.stringify(part.tool)},${canon(part.state.input)}]`)), row.tool_calls.map((call: Json) => call.key));
            if (!stopped) {
                const ms = last.time.completed - all[at].time.created;
                apart.push(row.elapsed_ms - ms);
                lay(arm, id, "time of the task, ms", ms, row.elapsed_ms, `the row is ${row.elapsed_ms - ms} ms above the store`);
            } else {
                lay(arm, id, "time of the task, ms", last ? last.time.completed - all[at].time.created : null, row.elapsed_ms, "stopped: the row states the deadline");
            }
            // The row a second time, from the run's own files alone.
            const shown = all
                .slice(0, end - 1)
                .filter((m) => m.session === all[at].session)
                .flatMap((m) => m.parts.flatMap((part: Json) => (part.type === "text" ? [part.text] : part.type === "tool" ? [part.tool, ...texts(part.state.input), ...texts(part.state.output ?? "")] : [])));
            const noFile = { unseen: "no file of the run holds it" };
            const stages: Json = means === "none" ? { capture: { text: "" }, retrieval: { text: "" }, selection: { text: "" } } : { capture: noFile, retrieval: noFile, selection: noFile };
            let upkeep: Json = means === "none" ? "none" : { index: { store: { file: 0, wal: 0, shm: 0 }, processor_ms: 0, product_calls: 0 } };
            const books = join(run, "results", `${name}-${arm}`);
            // The product's calls of the task, as the gateways named their caller: in an OpenCode arm the extractor's calls come
            // to the harness's own gateway, so the gateway that heard a call does not say whose it is.
            const product: Json[] = BOOKS && existsSync(join(books, "calls.jsonl")) ? jsonl(join(books, "calls.jsonl")).filter((call) => call.turn === turnOf(age, id) && (call.role === "closure" || OF_THE_PRODUCT.includes(call.caller))) : [];
            const reading: Json = BOOKS && existsSync(join(books, "readings.jsonl")) ? jsonl(join(books, "readings.jsonl")).find((of) => of.task === id) : undefined;
            if (reading) {
                const size = (suffix: string) => ["store.db", "kernel/kernel.sqlite"].reduce((total, file) => total + (reading.files[`${file}${suffix}`] ?? 0), 0);
                const fields = (reading.proc_stat as string).slice(reading.proc_stat.lastIndexOf(")") + 2).split(" ");
                const processor = Math.round(((Number(fields[11]) + Number(fields[12])) * 1000) / TICKS_A_SECOND);
                upkeep = { index: { store: { file: size(""), wal: size("-wal"), shm: size("-shm") }, processor_ms: processor, product_calls: product.length } };
            }
            // The third kept file: the read behind capture as it came, each statement with whether memory serves it to a
            // block. With it the store's statements and the candidates of a block have a file; the block itself has none.
            const read: Json = BOOKS && existsSync(join(books, "captures.jsonl")) ? jsonl(join(books, "captures.jsonl")).find((of) => of.turn === turnOf(age, id)) : undefined;
            if (read) {
                const found = tools.filter((part) => part.tool === "eidnara_search").flatMap((part) => texts(part.state.output ?? ""));
                stages.capture = { text: (read.statements as [string, string][]).map(([statement]) => statement).join("\n") };
                stages.retrieval = { text: [...(read.statements as [string, string][]).flatMap(([statement, visibility]) => (visibility === "visible" ? [statement] : [])), ...found].join("\n") };
            }
            if (means === "keyed") {
                const mine = log.findIndex((of) => of.user === prompt);
                stages.capture = { text: log.slice(0, mine < 0 ? log.length : mine).map(logText).join("\n") };
                const used = tools.filter((part) => part.tool.startsWith("keyed_")).length;
                const byId = new Map(log.map((of) => [of.id as string, logText(of)]));
                stages.retrieval = { text: keyedCalls.slice(keyedAt, keyedAt + used).flatMap(({ rows: found }) => found as string[]).map((found) => byId.get(found) ?? "").join("\n") };
                keyedAt += used;
                stages.selection = { text: tools.flatMap((part) => texts(part.state.output ?? "")).join("\n") };
                upkeep = { log: { bytes: log.slice(0, mine + 1).reduce((total, of) => total + Buffer.byteLength(`${JSON.stringify(of)}\n`), 0) } };
            }
            made.push({
                task: id,
                prompt_digest: sha256(prompt),
                answer: text,
                censored: stopped ? "hard_deadline_ms" : null,
                elapsed_ms: stopped ? deadline : last.time.completed - all[at].time.created,
                model_calls: [
                    ...answers.map((m) => {
                        const figures = m.error === undefined;
                        const of = (figure: number) => (figures ? figure : null);
                        return { owner: "harness", tokens_in: of(m.tokens.input), cache_read: of(m.tokens.cache.read), cache_write: of(m.tokens.cache.write), tokens_out: of(m.tokens.output), elapsed_ms: (m.time.completed ?? m.time.created) - m.time.created };
                    }),
                    ...product.map(({ reported, status, ms }) => {
                        const cached = status === 200 && reported ? 0 : null;
                        return { owner: "product", tokens_in: reported?.inputTokens ?? null, cache_read: reported?.cacheReadInputTokens ?? cached, cache_write: reported?.cacheWriteInputTokens ?? cached, tokens_out: reported?.outputTokens ?? null, elapsed_ms: Math.round(ms) };
                    }),
                ],
                tool_calls: tools.map((part) => ({ name: part.tool, key: sha256(`[${JSON.stringify(part.tool)},${canon(part.state.input)}]`) })),
                stages: { ...stages, model_input: { text: shown.join("\n") }, final_action: stopped ? { unseen: "no answer in time" } : { text } },
                upkeep,
            });
        }
        if (recordsOut) {
            mkdirSync(recordsOut, { recursive: true });
            writeFileSync(join(recordsOut, "manifest.json"), readFileSync(join(run, "records", "manifest.json")));
            const { run: _lived, ...head } = jsonl(join(run, "records", `${name}-${arm}.jsonl`))[0];
            writeFileSync(join(recordsOut, `${name}-${arm}.jsonl`), [head, ...made].map((line) => `${JSON.stringify(line)}\n`).join(""));
        }
        db.close();
    }
}
writeFileSync(out, `${table.join("\n")}\n`);
const sorted = [...apart].sort((a, b) => a - b);
const words = Object.entries(tally).filter(([word]) => !word.startsWith("the row is")).map(([word, n]) => `${word}: ${n}`).join("; ");
console.log(`from-opencode-db: ${words}; times of ${sorted.length} answered tasks: the row less the store is ${sorted[0]} to ${sorted.at(-1)} ms, median ${sorted[Math.floor(sorted.length / 2)]} ms`);
