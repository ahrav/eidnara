// Marks one memory stale in the native house, as the person does (seat h509): bun pi-mark.ts <place> <object id>
// One Pi session types `/eidnara-memory-mark mark_stale <id>` and agrees to the dialog, then lists the memory by a word.
import { mkdirSync } from "node:fs";
import { now, personEnv, PiSession, S, sleep } from "./lib";

const [place, id, word] = process.argv.slice(2) as [string, string, string];
const env = personEnv({ name: "a", port: 18509 }, process.env.H509_DATA_ROOT ?? `${S}/d/real`);
mkdirSync(`${S}/out/seed`, { recursive: true });
const name = place.split("/").filter(Boolean).slice(-3).join("-");
const pi = await PiSession.open(place, env, `${S}/out/seed/mark-${name}.jsonl`);
await sleep(1500);
const marked = await pi.command(`/eidnara-memory-mark mark_stale ${id}`, 4000);
const listed = (await pi.command(`/eidnara-memory-mark list ${word}`, 4000)).join("\n");
await pi.quit();
const line = new RegExp(`- (mem_[0-9a-f]{32})\\n\\s+([^\\n]*)`).exec(listed);
console.log(JSON.stringify({ at: now(), place, id, dialog: marked.filter((l) => l.startsWith("[confirm]")).map((l) => l.slice(0, 300)), listed: line ? `${line[1]} ${line[2]}` : listed.slice(0, 300) }));
process.exit(0);
