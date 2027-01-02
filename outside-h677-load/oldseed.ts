// Seat h677: a store written by an earlier release: three workspaces seeded with that release's own `eidnara-host gateway --seed`
// (put, correct, retire), one process a statement. H677_HOST names the release's program.
import { seed } from "./lib";
import { statementText } from "./gen";
const [root, countText] = process.argv.slice(2);
const count = Number(countText ?? 300);
const mem = (summary: string) => ({ category: "PROJECT_RULES", summary, rationale: "", source_kind: "assistant", lineage: "eidnara_memory" });
const stats = { put: 0, correct: 0, retire: 0, failed: 0 };
async function workspace(p: number) {
  const ws = `old-ws-${p}`;
  const held: { object_id: string; revision: number }[] = [];
  const one = async (statement: Record<string, unknown>) => {
    for (let i = 0; i < 20; i++) {
      const s = await seed(root, { workspace: ws, existing_project: false, ...statement });
      if (s.code === 0) return JSON.parse(s.out);
      if (!s.err.includes("store_starting") && !s.err.includes("daemon_busy")) { stats.failed++; console.log(s.err.slice(0, 200)); return undefined; }
      await Bun.sleep(200);
    }
    stats.failed++;
    return undefined;
  };
  for (let idx = 0; idx < count; idx++) {
    const a = await one({ write: { put: { name: `old-${p}-${idx}`, memory: mem(statementText("o", p, idx, 0).replace(/^Rule /, "Note ")) } } });
    held.push(a ?? { object_id: "", revision: 0 });
    if (a) stats.put++;
  }
  for (let idx = 0; idx < count; idx++) {
    if (!held[idx].object_id) continue;
    if (idx % 3 === 0) {
      const chain = idx % 30 === 0 ? 4 : 1;
      for (let take = 1; take <= chain; take++) {
        const a = await one({ write: { correct: { predecessor: held[idx], memory: mem(statementText("o", p, idx, take).replace(/^Correction for /, "Note corrected ")) } } });
        if (a) { held[idx] = a; stats.correct++; }
      }
    } else if (idx % 10 === 1) {
      const a = await one({ write: { retire: { memory: held[idx] } } });
      if (a) stats.retire++;
    }
  }
}
const t0 = performance.now();
await Promise.all([1, 2, 3].map(workspace));
console.log(JSON.stringify({ ...stats, secs: Math.round((performance.now() - t0) / 1000) }));
