// Seat h706: fill one project's memory with records of the largest content through a gateway bound to the project's directory.
// usage: bun run seedbig.ts <root> <project dir> <workspace> <count> [bytes]
import { Gateway } from "./lib";
const [root, dir, ws, countText, bytesText] = process.argv.slice(2);
const bytes = Number(bytesText ?? String(131072 - 4));
const FILL = "abcdefghi ".repeat(13200);
const g = new Gateway(root, "seed");
const b = await g.ask("bind", { versions: [1, 2], workspace: ws, principal: "seeder", host_session: "seed-1", sources: ["memory"], operations: ["find", "read", "write"], directory: dir, existing_project: true });
if (!b.obj?.handle) { console.log("bind failed", b.raw); process.exit(1); }
g.handle = b.obj.handle;
let ok = 0;
for (let i = 0; i < Number(countText); i++) {
  const a = await g.ask("write", { source: "memory", write_id: `big-${ws}-${i}`, deadline_ms: 5000, put: { content: { category: "note", summary: (`big${i.toString(36).padStart(5, "0")}x ` + FILL).slice(0, bytes), rationale: "" } } });
  if (a.obj?.outcome === "written") ok++; else console.log("write", i, a.raw.slice(0, 200));
}
console.log(JSON.stringify({ written: ok }));
await g.close();
