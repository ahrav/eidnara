// Seat h677: the time of one small workspace's Find and Read as the store gains workspaces (scopes), and the list of projects.
import { Gateway, hostCmd, median, reports } from "./lib";
const [root] = process.argv.slice(2);
async function measure(label: string) {
  const out: string[] = [];
  for (const version of [2, 1]) {
    const g = new Gateway(root);
    await g.bind("sc-base", "alice", version === 1 ? { versions: [1], sources: ["memory"], operations: ["find", "read"] } : {});
    const ms: number[] = [], none: number[] = [], rd: number[] = [];
    let said = "", hit: any;
    for (let i = 0; i < 15; i++) {
      const f = await g.find("quay", 32); ms.push(f.ms); said = `${(f.answer.results ?? []).length} ${reports(f.answer)}`; hit = (f.answer.results ?? [])[0];
      const n = await g.find("zzyzxq", 32); none.push(n.ms);
      if (hit) { const r = await g.read(hit.key, hit.revision); rd.push(r.ms); }
    }
    await g.close();
    out.push(`v${version}: find ${median(ms).toFixed(2)} ms (${said}), no-match ${median(none).toFixed(2)} ms, read ${median(rd).toFixed(2)} ms`);
  }
  console.log(`${label}: ${out.join(" | ")}`);
}
const g0 = new Gateway(root);
await g0.bind("sc-base", "alice");
for (let i = 0; i < 20; i++) await g0.write(`sc-base-${i}`, { put: { content: { category: "FACT", summary: `base record ${i} about the quay`, rationale: "" } } });
await g0.close();
await measure("workspaces added 0");
let added = 0;
for (const target of [100, 400, 500, 505, 510, 515, 520, 600, 1000]) {
  const pool = Array.from({ length: 8 }, async () => {
    for (;;) {
      if (added >= target) return;
      const i = added++;
      const g = new Gateway(root);
      await g.bind(`sc-ws-${i}`, "alice");
      const a = await g.write(`sc-ws-${i}-put`, { put: { content: { category: "FACT", summary: `record of workspace ${i} about the quay`, rationale: "" } } });
      if (a.answer.outcome !== "written") console.log(JSON.stringify(a.answer));
      await g.close();
    }
  });
  await Promise.all(pool);
  await measure(`workspaces added ${target}`);
}
const t0 = performance.now();
const st = await hostCmd(root, ["status"]);
console.log(`status ${st.ms.toFixed(0)} ms`);
