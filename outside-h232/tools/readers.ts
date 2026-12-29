// readers.ts LAB: what each reader of lab LAB was given in the step r50-readers, from the scripted model's request log
// (every request whole) and the step's own answer. For each harness: the first request of the new session (the block
// stands in it), the result of the agent's memory search, the notes read back, the list; and the gateway's Find and
// Read under both versions. Writes <S>/readers/LAB.json and prints one line a reader with the words it holds.
import { existsSync, mkdirSync, readFileSync, writeFileSync } from "node:fs";
import { join } from "node:path";

const S = "/data/tsw/tmp/h232.s3sLaR";
const lab = process.argv[2] as string;
const phase = process.argv[3] ?? "50";
const WORDS = ["vorpaquin", "selmbrudak", "kestrimol", "dravenquil", "tamberlux", "ospreywick"];
const OLD = { P: "vorpaquin", O: "selmbrudak" } as const;

const textOf = (blocks: any[] | undefined): string => (blocks ?? []).map((block) => (typeof block?.text === "string" ? block.text : "")).join("\n");
const resultOf = (blocks: any[] | undefined): string | undefined => {
    const parts: string[] = [];
    for (const block of blocks ?? []) {
        const result = block?.toolResult;
        if (!result) continue;
        for (const item of result.content ?? []) {
            if (typeof item?.text === "string") parts.push(item.text);
            else if (item?.json !== undefined) parts.push(JSON.stringify(item.json));
        }
    }
    return parts.length > 0 ? parts.join("\n") : undefined;
};

const out: Record<string, any> = { lab, phase };
const lines = readFileSync(join(S, `model-requests-${lab}.jsonl`), "utf8").split("\n").filter((line) => line.length > 0);
for (const line of lines) {
    const entry = JSON.parse(line);
    if (entry.phase !== phase || entry.caller !== "conversation") continue;
    let body: any;
    try {
        body = JSON.parse(entry.body);
    } catch {
        continue;
    }
    const system = textOf(body.system);
    if (system.includes("You are a title generator")) continue;
    const messages: any[] = body.messages ?? [];
    const all = `${system}\n${messages.map((message) => `${textOf(message.content)}\n${resultOf(message.content) ?? ""}`).join("\n")}`;
    const harness = / pi\): /.test(all) ? "P" : / oc\): /.test(all) ? "O" : undefined;
    if (!harness) continue;
    const key = harness === "P" ? "pi" : "oc";
    out[key] ??= {};
    const last = messages.at(-1);
    const result = last?.role === "user" ? resultOf(last.content) : undefined;
    if (result === undefined) {
        const lastText = textOf(last?.content);
        if (/A new day \(/.test(lastText) && out[key].first === undefined) {
            // The first request of the session: everything the model was sent before it answered the question.
            out[key].first = { seq: entry.seq, bytes: entry.body.length, system, messages: messages.map((message) => `[${message.role}] ${textOf(message.content)}`) };
        }
        continue;
    }
    const before = messages.at(-2);
    const tool = (before?.content ?? []).find((block: any) => block?.toolUse)?.toolUse?.name;
    if (tool === "eidnara_search" && out[key].search === undefined) out[key].search = { seq: entry.seq, result };
    else if (tool === "eidnara_note" && out[key].notes === undefined) out[key].notes = { seq: entry.seq, result };
}
const stepFile = join(S, `lab-${lab}`, "out", `${phase}.ts.json`);
if (existsSync(stepFile)) {
    const step = JSON.parse(readFileSync(stepFile, "utf8"));
    if (step.ok) {
        const result = step.result;
        out.search = result.search;
        out.searchStatus = result.searchStatus;
        for (const key of ["pi", "oc"]) {
            out[key] ??= {};
            out[key].lists = {};
            for (const [ask, said] of Object.entries(result[key] ?? {})) if (ask.startsWith("list")) out[key].lists[ask] = Array.isArray(said) ? (said as string[]).join("\n") : String(said);
            out[key].status = Array.isArray(result[key]?.status) ? result[key].status.join("\n") : String(result[key]?.status);
        }
        out.gateway = { v1: result["gateway-v1"], v2: result["gateway-v2"] };
    } else out.stepError = step.error;
}
mkdirSync(join(S, "readers"), { recursive: true });
writeFileSync(join(S, "readers", `${lab}.json`), JSON.stringify(out, null, 1));

const has = (text: string | undefined): string => {
    if (text === undefined) return "(absent)";
    const found = WORDS.filter((word) => text.includes(word));
    return found.length > 0 ? found.join(",") : "none";
};
const linesWith = (text: string | undefined, word: string): string[] => (text ?? "").split("\n").filter((line) => line.includes(word)).map((line) => line.trim().slice(0, 260));
for (const [key, h] of [["pi", "P"], ["oc", "O"]] as const) {
    const reader = out[key] ?? {};
    const first = reader.first ? `${reader.first.system}\n${reader.first.messages.join("\n")}` : undefined;
    console.log(`${lab} ${key} block(first request): ${has(first)}`);
    for (const line of linesWith(first, OLD[h])) console.log(`    | ${line}`);
    console.log(`${lab} ${key} search: ${has(reader.search?.result)}`);
    for (const line of linesWith(reader.search?.result, OLD[h])) console.log(`    | ${line}`);
    console.log(`${lab} ${key} notes: ${has(reader.notes?.result)}`);
    for (const line of linesWith(reader.notes?.result, OLD[h])) console.log(`    | ${line}`);
    const list = reader.lists?.[`list ${OLD[h]}`];
    console.log(`${lab} ${key} list ${OLD[h]}: ${has(list)}`);
    for (const line of linesWith(list, OLD[h])) console.log(`    | ${line}`);
}
for (const version of ["v1", "v2"]) {
    const answers = (out.gateway?.[version] ?? []) as string[];
    for (const word of [OLD.P, OLD.O]) {
        const find = answers.map((line) => JSON.parse(line)).find((answer) => answer.query === word && answer.find);
        const reads = answers.map((line) => JSON.parse(line)).filter((answer) => answer.query === word && answer.read);
        console.log(`${lab} gateway ${version} find ${word}: ${find ? `${(find.find.results ?? []).length} results, ${JSON.stringify(find.find.sources)}` : "(no answer)"}`);
        for (const read of reads) console.log(`    | ${read.read.outcome} rev ${read.read.revision}: ${String(read.read.content?.summary ?? JSON.stringify(read.read)).slice(0, 200)}`);
    }
}
