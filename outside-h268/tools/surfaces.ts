// surfaces.ts LAB: what every surface of lab LAB gave in the readers' step, from the scripted model's request log
// (every request whole, by the phase the step set) and the step's own answer. Writes <S>/surfaces/LAB.json (one
// string a surface) and <S>/surfaces/LAB.txt (one line `surface | line` for every line, for diff). After seat
// h232's readers.ts.
import { existsSync, mkdirSync, readFileSync, writeFileSync } from "node:fs";
import { join } from "node:path";

const S = "/data/tsw/tmp/h268.CwYOBU";
const lab = process.argv[2] as string;
const stepName = process.argv[3] ?? "80";
const week: Record<string, string> = JSON.parse(readFileSync(join(S, "week-sessions.json"), "utf8"));
const weekIds = new Map(Object.entries(week).map(([name, id]) => [id, name]));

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
// What differs from lab to lab and says nothing: the ids of the readers' own sessions, times, the lab's root.
const normal = (text: string): string =>
    text
        .replace(/\b[0-9a-f]{8}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{12}\b/g, (id) => (weekIds.has(id) ? `<${weekIds.get(id)}>` : "<pi-session>"))
        .replace(/\bses_[0-9A-Za-z]{20,}\b/g, (id) => (weekIds.has(id) ? `<${weekIds.get(id)}>` : "<oc-session>"))
        .replace(/\d{4}-\d{2}-\d{2}T\d{2}:\d{2}:\d{2}(\.\d+)?Z/g, "<time>")
        .replace(/tooluse_h268_\d+/g, "<tooluse>")
        .replace(/§\d+§ /g, "")
        .replace(/[A-Z][a-z]{2} \d{1,2}, \d{4}, \d{1,2}:\d{2} [AP]M/g, "<clock>")
        .replace(/\bses_[0-9a-zA-Z]{8}\b/g, "<oc-session-short>")
        .replace(/last active \d+s ago/g, "last active <n>s ago")
        .replace(/<!-- \+\d+[smhd] -->/g, "<!-- +<gap> -->")
        .replace(new RegExp(`${S}/[A-Za-z0-9_-]+(-pi|-oc|-home)?/`, "g"), "<root>/")
        .replace(/(ballast words ){3,}/g, "ballast words ... ");

const out: Record<string, string> = {};
const put = (key: string, value: unknown) => {
    if (value === undefined || value === null) return;
    const text = typeof value === "string" ? value : Array.isArray(value) && value.every((item) => typeof item === "string") ? value.join("\n") : JSON.stringify(value, null, 1);
    if (out[key] === undefined) out[key] = normal(text);
};
const tagged = (text: string, tag: string): string | undefined => {
    const from = text.indexOf(`<${tag}>`);
    const to = text.indexOf(`</${tag}>`);
    return from >= 0 && to > from ? text.slice(from, to + tag.length + 3) : undefined;
};

const READER: Record<string, string> = { "rd:pi-new": "pi", "rd:oc-new": "oc", "rd:pi-folded": "pi-folded", "rd:oc-folded": "oc-folded", "rd:pi-b": "pi-b" };
const counts: Record<string, number> = {};
const logFile = join(S, `model-requests-${lab}.jsonl`);
const lines = existsSync(logFile) ? readFileSync(logFile, "utf8").split("\n").filter((line) => line.length > 0) : [];
for (const line of lines) {
    const entry = JSON.parse(line);
    const reader = READER[entry.phase as string];
    if (!reader) continue;
    counts[`${reader} ${entry.caller}`] = (counts[`${reader} ${entry.caller}`] ?? 0) + 1;
    if (entry.caller !== "conversation") continue;
    let body: any;
    try {
        body = JSON.parse(entry.body);
    } catch {
        continue;
    }
    const system = textOf(body.system);
    if (system.includes("You are a title generator")) continue;
    const messages: any[] = body.messages ?? [];
    const last = messages.at(-1);
    const result = last?.role === "user" ? resultOf(last.content) : undefined;
    const all = `${system}\n${messages.map((message) => `${textOf(message.content)}\n${resultOf(message.content) ?? ""}`).join("\n")}`;
    if (result === undefined) {
        const lastText = textOf(last?.content);
        if (/A new day \(|After the restart \(/.test(lastText) && out[`request.${reader}`] === undefined) {
            put(`block.${reader}`, tagged(all, "project-memory") ?? "(no <project-memory> block in the request)");
            put(`history.${reader}`, tagged(all, "session-history") ?? "(no <session-history> in the request)");
            put(`request.${reader}`, messages.map((message) => `[${message.role}] ${textOf(message.content).slice(0, 1500)}${resultOf(message.content) ? ` [tool result] ${resultOf(message.content)?.slice(0, 600)}` : ""}`).join("\n"));
            put(`request-shape.${reader}`, `${messages.length} messages, ${system.length} bytes of system text`);
        }
        continue;
    }
    const before = messages.at(-2);
    const use = (before?.content ?? []).find((block: any) => block?.toolUse)?.toolUse;
    if (use?.name === "eidnara_search") put(`search.${reader}.${use.input?.query}`, result);
    else if (use?.name === "eidnara_note") put(`notes.${reader}`, result);
}
put("model-calls", Object.entries(counts).sort().map(([key, n]) => `${key}: ${n}`));

const stepFile = join(S, `lab-${lab}`, "out", `${stepName}.ts.json`);
if (existsSync(stepFile)) {
    const step = JSON.parse(readFileSync(stepFile, "utf8"));
    if (step.ok) {
        const result = step.result;
        for (const reader of ["pi", "oc"]) {
            const given = result[reader] ?? {};
            if (given.error) put(`error.${reader}`, given.error);
            for (const [ask, said] of Object.entries(given.lists ?? {})) put(`list.${reader}.${ask}`, said);
            put(`status.${reader}`, given.status);
            put(`caught-up.${reader}`, typeof given.search === "string" ? given.search.slice(0, 300) : given.search === undefined ? undefined : "caught up");
            put(`notices.${reader}`, given.said);
        }
        for (const reader of ["piFolded", "ocFolded", "piB"]) {
            const given = result[reader] ?? {};
            if (given.error) put(`error.${reader}`, given.error);
            if (given.status) put(`session-status.${reader}`, typeof given.status === "string" ? given.status : { history_segment_count: given.status.history_segment_count, history_summarizer_state: given.status.history_summarizer?.state, compartments: given.status.compartment_count });
            if (given.list) put(`list.${reader}.list`, given.list);
            if (given.said) put(`said.${reader}`, given.said);
        }
        for (const version of ["gateway-v1", "gateway-v2", "gateway-b"]) {
            for (const answer of (result[version] ?? []) as string[]) {
                let parsed: any;
                try {
                    parsed = JSON.parse(answer);
                } catch {
                    continue;
                }
                if (parsed.bind) put(`${version}.bind`, parsed.bind);
                if (parsed.find) {
                    const find = parsed.find;
                    const head = Object.fromEntries(Object.entries(find).filter(([key]) => key !== "results" && key !== "request_id"));
                    const rows = ((find.results ?? []) as any[]).map((row, index) => `${index + 1}. ${row.source} ${row.key} rev ${row.revision}${row.label ? ` label ${JSON.stringify(row.label)}` : ""}`);
                    put(`${version}.find.${parsed.query}`, [JSON.stringify(head), ...rows]);
                }
                if (parsed.read) {
                    const read = parsed.read;
                    const n = Object.keys(out).filter((key) => key.startsWith(`${version}.read.${parsed.query}.`)).length + 1;
                    put(`${version}.read.${parsed.query}.${n}`, `${read.outcome ?? read.refusal ?? "?"} rev ${read.revision} ${JSON.stringify(read.content ?? read).slice(0, 500)}`);
                }
            }
            if (result[`${version}-exit`]) put(`${version}.exit`, result[`${version}-exit`]);
        }
        put("search-status.at-start", result.searchStatusAtStart);
        put("search-status.before-read", result.pi?.searchStatusBeforeRead);
        put("search-status.at-end", result.searchStatusAtEnd);
        put("step-ms", `readers ${step.ms} ms; pi ${result.piMs}; piFolded ${result.piFoldedMs}; oc ${result.ocMs}; ocFolded ${result.ocFoldedMs}; piB ${result.piBMs}`);
    } else put("step-error", step.error);
} else put("step-error", `no ${stepFile}`);
const startFile = join(S, `lab-${lab}`, "out", "01.ts.json");
if (existsSync(startFile)) {
    const start = JSON.parse(readFileSync(startFile, "utf8"));
    put("start", start.ok ? `daemon start ${start.result.startMs} ms` : `start failed: ${String(start.error).slice(0, 1500)}`);
}

mkdirSync(join(S, "surfaces"), { recursive: true });
writeFileSync(join(S, "surfaces", `${lab}.json`), JSON.stringify(out, null, 1));
const flat: string[] = [];
for (const key of Object.keys(out).sort()) for (const line of (out[key] as string).split("\n")) flat.push(`${key} | ${line}`);
writeFileSync(join(S, "surfaces", `${lab}.txt`), `${flat.join("\n")}\n`);
console.log(`${lab}: ${Object.keys(out).length} surfaces, ${flat.length} lines`);
