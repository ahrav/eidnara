// Seat h677: what the capture's work offers as reference memories for one person's messages, recorded by content; changes nothing that stays
// (each piece is answered with no memory, so nothing is stored).
// usage: bun run offered.ts <root> <projects dir> <person> <project> <run letter> <count> <out.json>
import { writeFileSync } from "node:fs";
import { Gateway } from "./lib";
import { statementText } from "./gen";
const [root, projDir, person, pText, run, countText, outPath] = process.argv.slice(2);
const p = Number(pText), count = Number(countText);
const me = person === "alice" ? "a" : "b";
const dir = `${projDir}/proj-${String(p).padStart(2, "0")}`, ws = `proj-${String(p).padStart(2, "0")}`;
const out: any[] = [];
for (let i = 0; i < count; i++) {
  const idx = 2 + 3 * (7 * i + 40); // statements of the first wave that were never corrected (index 2 mod 3)
  const text = statementText(me, p, idx, 9);
  const g = new Gateway(root);
  await g.bind(ws, person, { directory: dir, existing_project: true, host_session: `offered-${run}-${i}` });
  await g.send("capture", { deadline_ms: 5000, offer: { parts: [{ id: "m1", by: "user", text }] } });
  const w = await g.timed("capture", { deadline_ms: 5000, work: {} });
  if (w.answer.outcome === "work") {
    const prompt = JSON.parse(w.answer.prompt);
    const tagWord = text.slice("Correction for ".length).split(/[,:]/)[0];
    const existing: any[] = prompt.existing_memories ?? [];
    out.push({ i, idx, tag: tagWord, ms: w.ms, promptBytes: w.answer.prompt.length, offered: existing.length, targetOffered: existing.some((e) => e.content.includes(tagWord)), contents: existing.map((e) => `${e.can_replace ? "R" : "-"}${e.user_statement ? "U" : "-"} ${e.content.slice(0, 70)}`) });
    await g.send("capture", { deadline_ms: 5000, result: { work_id: w.answer.work_id, output: JSON.stringify({ version: 1, decisions: (prompt.messages ?? []).map((m: any) => ({ message_id: m.id, memories: [] })) }) } });
  } else out.push({ i, idx, none: w.answer });
  await g.close();
}
writeFileSync(outPath, JSON.stringify(out, null, 1));
console.log(`offered: ${out.filter((o) => o.targetOffered).length} of ${out.length} targets were among the reference memories; median offered ${out.map((o) => o.offered).sort((a, b) => a - b)[Math.floor(out.length / 2)]}`);
