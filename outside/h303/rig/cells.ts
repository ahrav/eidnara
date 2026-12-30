// Seat h303: the cells of the table from the scans. bun cells.ts <person> <step>:<pre-label>:<post-label>:<sentence numbers (1..20 of the person)> ...
import { readFileSync } from "node:fs";
import { firstOf, marker } from "./words";
const S = "/data/tsw/tmp/h303.0aRkP9";
const [person, ...steps] = process.argv.slice(2) as string[];
const load = (label: string): Record<string, Record<string, { text: number; whole: number; id: number; digest: number }>> => (JSON.parse(readFileSync(`${S}/out/scan-${person}-${label}.json`, "utf8")) as { table: Record<string, Record<string, { text: number; whole: number; id: number; digest: number }>> }).table;
const PLACES = ["kernel store (kernel.sqlite*)", "kernel artifact files", "memory store (context/store.db*)", "search files", ".eidnara-coordination (daemon log)", "TMPDIR eidnara-*", "pi session files", "opencode data (opencode.db)"];
const cell = (t: ReturnType<typeof load>, place: string, m: string): string => {
    const c = t[place]?.[m];
    if (!c) return "gone";
    return c.text > 0 ? `text ${c.text}` : c.id > 0 ? "id" : c.digest > 0 ? "digest" : "gone";
};
for (const step of steps) {
    const [name, pre, post, list] = step.split(":") as [string, string, string, string];
    const a = load(pre);
    const b = load(post);
    for (const k of list.split(",").map(Number)) {
        const m = marker(firstOf(person as string) + k - 1);
        console.log(`${name} | ${m} | ${PLACES.filter((p) => !(person as string).startsWith("p") || p !== "opencode data (opencode.db)").filter((p) => !(person as string).startsWith("o") || p !== "pi session files").map((p) => `${p.replace(/ \(.*\)/, "")}: ${cell(a, p, m)} -> ${cell(b, p, m)}`).join(" | ")}`);
    }
}
