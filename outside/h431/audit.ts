// Seat h431: every recorded answer to a Find, held against the rules of the contract's section "Find's answer" and
// against its request: the results are at most `limit`; each result's source is one the Find named; the reports are
// one for each named source, in the request's order; `gap` stands with `partial` alone and `freshness` with `complete`
// and `partial` alone; a result of `host_records` holds its key and revision as a candidate of the request sent them
// and neither `label` nor `provenance`; a result of `memory` holds a key that begins `mem_`.
import { existsSync, readFileSync, readdirSync } from "node:fs";

let finds = 0;
let results = 0;
let ofRecords = 0;
const broken: string[] = [];
for (const file of readdirSync("cases").filter((f) => f.endsWith(".answers.json") && !f.startsWith("p-") && !f.startsWith("r-")).sort()) {
    const name = file.replace(".answers.json", "");
    if (!existsSync(`specs/${name}.json`)) {
        broken.push(`${name}: no case file to hold its answers against`);
        continue;
    }
    const spec = JSON.parse(readFileSync(`specs/${name}.json`, "utf8"));
    const answers = JSON.parse(readFileSync(`cases/${file}`, "utf8"));
    // The lines that were answered: every line but a command of the seat's own and a notification.
    const sent = spec.lines.filter((line: any) => !(line && typeof line === "object" && (line.$run !== undefined || line.$tell !== undefined)));
    sent.forEach((line: any, at: number) => {
        const request = typeof line === "string" ? null : (line.find ?? (line.params?.name === "memory_find" ? line.params.arguments : null));
        const raw = answers[at];
        const answer = raw?.result?.structuredContent ?? raw;
        if (!request || !answer || !Array.isArray(answer.sources)) return;
        finds += 1;
        const where = `${name}:${answer.request_id}`;
        const fail = (what: string) => broken.push(`${where}: ${what}`);
        if (!Array.isArray(answer.results) || answer.results.length > request.limit) fail("more results than the limit");
        const named = request.sources as string[];
        if (JSON.stringify(answer.sources.map((s: any) => s.source)) !== JSON.stringify(named)) fail("the reports are not the named sources in their order");
        for (const report of answer.sources) {
            const withGap = report.outcome === "partial";
            const withFreshness = report.outcome === "complete" || report.outcome === "partial";
            if ((report.gap !== undefined) !== withGap) fail(`gap beside ${report.outcome}`);
            if ((report.freshness !== undefined) !== withFreshness) fail(`freshness beside ${report.outcome}`);
            if (!["complete", "partial", "denied", "unavailable"].includes(report.outcome)) fail(`the outcome ${report.outcome}`);
        }
        const candidates = new Map<string, number>((request.candidates ?? []).map((c: any) => [c.key, c.revision]));
        for (const result of answer.results ?? []) {
            results += 1;
            if (!named.includes(result.source)) fail(`a result of ${result.source}, which the Find did not name`);
            const report = answer.sources.find((s: any) => s.source === result.source);
            if (!report || !["complete", "partial"].includes(report.outcome)) fail(`a result of a source that reads ${report?.outcome}`);
            if (result.source === "host_records") {
                ofRecords += 1;
                if (candidates.get(result.key) !== result.revision) fail(`${result.key} at ${result.revision} is no candidate as sent`);
                if (result.label !== undefined || result.provenance !== undefined) fail(`${result.key} holds a label or a provenance`);
            } else if (typeof result.key !== "string" || !result.key.startsWith("mem_")) fail(`a memory's key ${result.key}`);
        }
        const keys = (answer.results ?? []).map((r: any) => `${r.source}\u0000${r.key}`);
        if (new Set(keys).size !== keys.length) fail("one record twice in the results");
    });
}
console.log(`Finds held against their requests: ${finds}; results: ${results}, of them ${ofRecords} of host_records.`);
console.log(broken.length === 0 ? "No answer breaks a rule." : `Broken:\n${broken.join("\n")}`);
