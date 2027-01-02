// Seat h677: `eidnara-host workspace delete-memory` of one project at size: each run's time, exit and line, until `done` (at most <max> runs).
import { hostCmd } from "./lib";
const [root, dir, maxText] = process.argv.slice(2);
const show0 = await hostCmd(root, ["workspace", "show", "--workspace", "any", "--directory", dir]);
console.log(`before: ${show0.out.trim().replace(/,"root".*/, "}")}`);
const t0 = performance.now();
for (let run = 1; run <= Number(maxText ?? 10); run++) {
  const d = await hostCmd(root, ["workspace", "delete-memory", "--workspace", "any", "--directory", dir, "--operator", "h677"]);
  console.log(`run ${run}: ${(d.ms / 1000).toFixed(1)} s, exit ${d.code}: ${d.out.trim().slice(0, 300)} | ${d.err.trim().slice(0, 260)}`);
  if (d.code === 0) break;
}
console.log(`total ${((performance.now() - t0) / 1000).toFixed(1)} s`);
const show1 = await hostCmd(root, ["workspace", "show", "--workspace", "any", "--directory", dir]);
console.log(`behind: ${show1.out.trim().replace(/,"root".*/, "}")}`);
