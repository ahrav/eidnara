// Seat h677: the byte side of one read (8 MiB): records of long text written by a host for the project.
import { Gateway } from "./lib";
const [root, dir, countText, kbText] = process.argv.slice(2);
const g = new Gateway(root);
await g.bind("bytes-ws", "alice", { directory: dir, existing_project: true, host_session: "bytes" });
const kb = Number(kbText);
let written = 0;
for (let i = 0; i < Number(countText); i++) {
  const a = await g.write(`bytes-${kb}-${i}`, { put: { content: { category: "ARCHITECTURE", summary: `Long note ${i} about the quay crane`, rationale: ("lorem quay " + i + " ").repeat(Math.floor((kb * 1024) / 14)).slice(0, kb * 1024 - 100) } } });
  if (a.answer.outcome === "written") written++; else { console.log(JSON.stringify(a.answer).slice(0, 200)); break; }
}
await g.close();
console.log(`${written} records of about ${kb} KiB written`);
