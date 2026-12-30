// Seat h311 rig: for the first request of a dump whose last user message holds <line>, prints the text around each place of <needle>. bun req.ts <requests.jsonl> <line> <needle> [before] [after] [max]
import { readFileSync } from "node:fs";
const [file, line, needle, before = "200", after = "500", max = "6"] = process.argv.slice(2) as string[];
const bodies = readFileSync(file as string, "utf8").split("\n").filter((row) => row.length > 0);
const index = bodies.findIndex((row) => {
    const messages = (JSON.parse(row) as { messages?: Array<{ role?: string; content?: unknown }> }).messages ?? [];
    const last = messages.filter((message) => message.role === "user").at(-1);
    return JSON.stringify(last ?? "").includes(line as string) && Array.isArray((JSON.parse(row) as { tools?: unknown[] }).tools) && ((JSON.parse(row) as { tools?: unknown[] }).tools ?? []).length > 0;
});
if (index < 0) { console.log(`no request whose last user message holds: ${line}`); process.exit(1); }
const text = bodies[index] as string;
console.log(`request ${index + 1} of ${bodies.length}, ${text.length} chars; the needle stands in it ${text.split(needle as string).length - 1} times`);
let at = text.indexOf(needle as string);
let shown = 0;
while (at >= 0 && shown < Number(max)) {
    console.log(`--- at ${at}\n${text.slice(Math.max(0, at - Number(before)), at + Number(after))}`);
    shown += 1;
    at = text.indexOf(needle as string, at + Number(after));
}
