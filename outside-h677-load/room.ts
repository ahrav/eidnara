// Seat h677: by project, how many of a person's memories can enter the block and how many the daemon says find no room (block_room of the list's read).
import { Wire } from "./wire";
const [root, projDir, person] = process.argv.slice(2);
const lines: string[] = [];
for (let p = 1; p <= 20; p++) {
  const dir = `${projDir}/proj-${String(p).padStart(2, "0")}`;
  const identity = { project_root: dir, harness: "pi", session: `pi-room-${person}-${p}`, principal: person };
  const wire = await Wire.connect(root, identity);
  const { ms, answer } = await wire.request(identity, { method: "kernel.read", surface: "explicit_search", gated: false, block_room: true });
  const a = answer as any;
  const rows = a.rows ?? [];
  const rules = rows.filter((r: any) => r.object.domain_id === "memory" && r.object.object_kind === "decision" && r.visibility === "visible");
  const bytes = rules.reduce((n: number, r: any) => n + (r.decision?.payload?.summary?.length ?? 0), 0);
  lines.push(`proj-${String(p).padStart(2, "0")}: rows ${rows.length}, rules that can enter the block ${rules.length} (${bytes} bytes of text), find no room ${Array.isArray(a.block_left_out) ? a.block_left_out.length : "not told"}, ${Math.round(ms)} ms`);
  await wire.close();
}
console.log(lines.join("\n"));
