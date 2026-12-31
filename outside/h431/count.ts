// Seat h431: counts over the recorded answers for the result table.
import { readdirSync, readFileSync } from "node:fs";
let withReport = 0;
const words: Record<string, string[]> = {};
for (const file of readdirSync("cases").filter((f) => f.endsWith(".answers.json") && !f.startsWith("p-") && !f.startsWith("r-"))) {
    const name = file.replace(".answers.json", "");
    for (const raw of JSON.parse(readFileSync(`cases/${file}`, "utf8"))) {
        const answer = raw?.result?.structuredContent ?? raw;
        if (!answer || !Array.isArray(answer.sources) || answer.handle) continue;
        const report = answer.sources.find((s: any) => s.source === "host_records");
        if (!report) continue;
        withReport += 1;
        const word = [report.outcome, report.freshness].filter(Boolean).join(" ");
        (words[word] ??= []).push(`${name}:${answer.request_id}`);
    }
}
console.log("Finds with a report of host_records:", withReport);
for (const [word, list] of Object.entries(words)) console.log(word, list.length, list.length <= 12 ? list.join(" ") : "");
