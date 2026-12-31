// N daemons started in the same instant, each on a data root of its own, then stopped. Research rig of the
// outside seat h397. Usage: RIG_SCRATCH=<dir> bun atonce.ts <variant> <N> <tag>
import { spawn } from "node:child_process";
import { mkdirSync, rmSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { S, daemonPid, makeOrg, orgDir, orgEnv, run, sample, variant } from "./rig.ts";

const [name, count, tag] = process.argv.slice(2);
const v = variant(name ?? "tip");
const n = Number(count);
mkdirSync(join(S, "records"), { recursive: true });
for (let r = 1; r <= n; r++) makeOrg(tag, r);
const t0 = performance.now();
const starts = Array.from({ length: n }, (_, k) =>
    new Promise<{ root: number; ms: number; state: string }>((resolve) => {
        const child = spawn(join(S, "thp"), [v.hugePages ? "1" : "0", v.bin, "start", ...v.startArgs], { env: orgEnv(tag, k + 1, v), stdio: ["ignore", "pipe", "pipe"] });
        let out = "";
        child.stdout.on("data", (chunk) => (out += String(chunk)));
        child.stderr.on("data", (chunk) => (out += String(chunk)));
        child.on("close", () => {
            let state = out.trim().slice(0, 300);
            try {
                const said = JSON.parse(out.trim().split("\n")[0] ?? "");
                state = `${said.state}/${said.reason}`;
            } catch {
                // The words stand as they were printed.
            }
            resolve({ root: k + 1, ms: Math.round(performance.now() - t0), state });
        });
    }),
);
const started = await Promise.all(starts);
const wall = Math.round(performance.now() - t0);
await new Promise((resolve) => setTimeout(resolve, 5000));
const samples = started.filter((s) => s.state.startsWith("running")).map((s) => sample(daemonPid(tag, s.root)));
const states: Record<string, number> = {};
for (const s of started) states[s.state] = (states[s.state] ?? 0) + 1;
const stops = [];
for (let r = 1; r <= n; r++) stops.push(run(v, orgEnv(tag, r, v), ["stop"]).stdout.includes('"ok":true'));
const record = { tag, variant: name, n, wall_ms: wall, states, start_ms: started.map((s) => s.ms), rss_kb: samples.map((s) => s.rss_kb), stopped: stops.filter(Boolean).length };
writeFileSync(join(S, "records", `${tag}.json`), `${JSON.stringify(record)}\n`);
rmSync(join(S, "r", tag), { recursive: true, force: true });
const sorted = [...record.start_ms].sort((a, b) => a - b);
console.log(`${tag} ${name} N=${n} at once: states=${JSON.stringify(states)} wall_ms=${wall} start_ms min/median/max=${sorted[0]}/${sorted[Math.floor(n / 2)]}/${sorted[n - 1]} sum_rss_MB=${Math.round(record.rss_kb.reduce((a, b) => a + b, 0) / 1024)} stopped=${record.stopped}`);
