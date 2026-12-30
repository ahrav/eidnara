// Seat h312: the object id that a look's list shows for a marked word. bun ids.ts <person> <look-label> <word> [<word> ...]
import { readFileSync } from "node:fs";
import { S } from "./lib";
const [person, label, ...words] = process.argv.slice(2) as [string, string, ...string[]];
const look = JSON.parse(readFileSync(`${S}/out/looks/${person}-${label}.json`, "utf8")) as { listPages: string[] };
const rows = [...look.listPages.join("\n").matchAll(/- (mem_[0-9a-f]{32})\n\s+([^:\n]+): ([^\n]*)/g)];
for (const w of words) console.log(`${w} ${rows.filter((r) => (r[3] as string).includes(w)).map((r) => r[1]).join(",") || "-"}`);
