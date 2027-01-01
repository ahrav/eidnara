// Seat h525: how the remote of corpus/ stands at two instants. Run: bun stats.ts <T0 ISO> <T1 ISO>
import { readFileSync } from "node:fs";
const [a, b] = process.argv.slice(2);
const t0 = Date.parse(a) / 1000, t1 = Date.parse(b) / 1000;
const records: { key: string; number: number; title: string; merged_at: number; commits: { at: number; subject: string }[] }[] = JSON.parse(readFileSync("corpus/records.json", "utf8"));
const opened = (r: (typeof records)[number]) => (r.commits.length > 0 ? Math.min(r.commits[0].at, r.merged_at) : r.merged_at);
const at = (t: number) => records.filter((r) => opened(r) <= t);
const e0 = at(t0), e1 = at(t1);
const open0 = e0.filter((r) => r.merged_at > t0), open1 = e1.filter((r) => r.merged_at > t1);
const fresh = e1.filter((r) => opened(r) > t0);
const changedState = e0.filter((r) => r.merged_at > t0 && r.merged_at <= t1);
const grew = e0.filter((r) => r.commits.some((c) => c.at > t0 && c.at <= t1));
console.log(`records ${records.length}; exist at T0 ${e0.length} (open ${open0.length}), at T1 ${e1.length} (open ${open1.length}); new between ${fresh.length}; open at T0 and merged by T1 ${changedState.length}; gained a commit between ${grew.length}`);
