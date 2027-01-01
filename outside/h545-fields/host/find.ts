// What stands in the store of the eight parts of `loss.ts`: `workspace show`, and one reader's Find for each mark.
// usage: bun find.ts <label> <records dir> <gateway argv...>
import { spawnSync } from "node:child_process";
import { appendFileSync } from "node:fs";
import { Gateway, bind } from "./host.ts";
import { mark } from "./texts.ts";

const [label, records, ...argv] = process.argv.slice(2);
const say = (text: string) => { appendFileSync(`${records}/${label}.loss.log`, text + "\n"); console.log(text); };
const workspace = `h545-${label}`;
say(`workspace show -> ${spawnSync(argv[0], ["workspace", "show", "--workspace", workspace], { encoding: "utf8" }).stdout.trim()}`);
const reader = new Gateway(argv, "reader", `${records}/${label}.lines.log`);
const reading = await bind(reader, { versions: [2], workspace, principal: "alice", host_session: "reader-1", sources: ["memory"], operations: ["find", "read"] });
const found: string[] = [];
for (let i = 0; i < 8; i += 1) {
  const answer = await reader.send("find", { handle: reading.handle, query: mark(i), sources: ["memory"], limit: 4, deadline_ms: 2000 });
  found.push(`part ${i} (${mark(i)}): ${((answer.results ?? []) as unknown[]).length}`);
}
await reader.close();
say(`the reader's Find by each part's mark, results: ${found.join("; ")}`);
