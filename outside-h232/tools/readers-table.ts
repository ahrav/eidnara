// readers-table.ts LAB...: reader by state: for each reader, whether it was given the rule's own sentence (R, with the
// count of results or lines) or only other stored text with the word (w), or neither (0).
import { existsSync, readFileSync } from "node:fs";
import { join } from "node:path";
const S = "/data/tsw/tmp/h232.s3sLaR";
const labs = process.argv.slice(2) as string[];
const H = { pi: { word: "vorpaquin", rule: "ledger export through the vorpaquin relay" }, oc: { word: "selmbrudak", rule: "invoice archive on the selmbrudak volume" } } as const;
const cell = (text: string | undefined, h: "pi" | "oc"): string => {
    if (text === undefined) return "n/a";
    const lines = text.split("\n");
    const rule = lines.filter((line) => line.includes(H[h].rule) && !line.trim().startsWith("{") && !line.includes("Contested by")).length;
    const word = lines.filter((line) => !line.includes(H[h].rule) && line.includes(H[h].word) && !line.trim().startsWith("{") && !line.startsWith("> /") && !/^Found \d+|No results found|memories of/.test(line.trim())).length;
    return rule > 0 ? `R${rule}${word > 0 ? `+w${word}` : ""}` : word > 0 ? `w${word}` : "0";
};
const rows: Record<string, string[]> = {};
const push = (name: string, value: string) => {
    rows[name] ??= [];
    (rows[name] as string[]).push(value);
};
for (const lab of labs) {
    const file = join(S, "readers", `${lab}.json`);
    const out = existsSync(file) ? JSON.parse(readFileSync(file, "utf8")) : {};
    for (const h of ["pi", "oc"] as const) {
        const reader = out[h] ?? {};
        const first = reader.first ? `${reader.first.system}\n${reader.first.messages.join("\n")}` : undefined;
        push(`block of a new session, ${h}`, cell(first, h));
        push(`eidnara_search, ${h}`, cell(reader.search?.result, h));
        push(`/eidnara-memory-mark list WORD, ${h}`, cell(reader.lists?.[`list ${H[h].word}`], h));
    }
    for (const version of ["v1", "v2"]) {
        const answers = ((out.gateway?.[version] ?? []) as string[]).map((line) => JSON.parse(line));
        for (const h of ["pi", "oc"] as const) {
            const reads = answers.filter((answer) => answer.query === H[h].word && answer.read).map((answer) => answer.read);
            const rule = reads.filter((read) => String(read.content?.summary ?? "").includes(H[h].rule));
            const word = reads.filter((read) => !String(read.content?.summary ?? "").includes(H[h].rule) && String(read.content?.summary ?? "").includes(H[h].word));
            const label = rule.map((read) => read.provenance?.label ?? "no label").join(",");
            push(`gateway Find and Read, ${version}, ${h}'s word`, answers.length === 0 ? "n/a" : rule.length > 0 ? `R${rule.length} (${label})${word.length > 0 ? `+w${word.length}` : ""}` : word.length > 0 ? `w${word.length}` : "0");
        }
    }
    const status = out.searchStatus ?? {};
    push("search projection at the readers' pass", typeof status === "object" ? `${status.record?.state ?? "?"}/${status.admission?.state ?? "?"}${status.admission?.reason ? `:${status.admission.reason}` : ""}` : "n/a");
}
console.log(`| reader | ${labs.join(" | ")} |`);
console.log(`|---|${labs.map(() => "---").join("|")}|`);
for (const [name, values] of Object.entries(rows)) console.log(`| ${name} | ${values.join(" | ")} |`);
