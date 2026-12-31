// One cell of the table of the outside seat h397: N organizations in one arrangement on one build, from the
// start of their daemons to their stop. Usage:
//   RIG_SCRATCH=<dir> bun run.ts cell <variant> <roots|one> <N> <rows> <tag> [finds]
import { spawn, spawnSync } from "node:child_process";
import { mkdirSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import {
    type Arrangement, Gateway, S, bind, daemonPid, find, makeOrg, marker, namesOf, orgDir, orgEnv, probeOrg, run, sample, seedOrg, variant,
} from "./rig.ts";

const sleep = (ms: number) => new Promise((resolve) => setTimeout(resolve, ms));
const median = (xs: number[]) => [...xs].sort((a, b) => a - b)[Math.floor(xs.length / 2)] ?? NaN;
const quantile = (xs: number[], q: number) => [...xs].sort((a, b) => a - b)[Math.min(xs.length - 1, Math.floor(xs.length * q))] ?? NaN;
const sum = (xs: number[]) => xs.reduce((a, b) => a + b, 0);
const duBytes = (dir: string) => Number(spawnSync("du", ["-sb", dir], { encoding: "utf8" }).stdout.split("\t")[0]);

/** The gateway's own `duration_us` of each Find it answered, from its log on standard error. */
function findDurations(stderr: string, skip: number): number[] {
    const out: number[] = [];
    for (const line of stderr.split("\n")) {
        if (!line.startsWith("{")) continue;
        const record = JSON.parse(line);
        if (record.event === "answered" && record.outcome === "complete") out.push(Number(record.duration_us));
    }
    return out.slice(skip);
}

/** `finds` Finds of organization 1 through one bound gateway; the durations that the gateway logged, in microseconds. */
async function findSeries(set: string, arr: Arrangement, v: ReturnType<typeof variant>, finds: number): Promise<{ us: number[]; bound: ReturnType<typeof sample> }> {
    const { root, names } = namesOf(arr, 1);
    const g = new Gateway(v, orgEnv(set, root, v));
    const bound = await bind(g, names);
    for (let k = 0; k < 20; k++) await find(g, bound.answer.handle, "vault code");
    for (let k = 0; k < finds; k++) await find(g, bound.answer.handle, "vault code");
    const boundSample = sample(daemonPid(set, root));
    await g.close();
    return { us: findDurations(g.stderr, 20), bound: boundSample };
}

async function cell(name: string, arr: Arrangement, n: number, rows: number, tag: string, finds: number): Promise<void> {
    const v = variant(name);
    const set = tag;
    const roots = arr === "roots" ? n : 1;
    const record: any = { tag, variant: name, arrangement: arr, n, rows, finds, started_at: new Date().toISOString() };
    // 1. The daemons, one after the other.
    record.start_ms = [];
    for (let r = 1; r <= roots; r++) {
        makeOrg(set, r);
        const started = run(v, orgEnv(set, r, v), ["start", ...v.startArgs]);
        const said = started.stdout.trim();
        if (!said.includes('"state":"running"')) throw new Error(`root ${r} did not start: ${said} ${started.stderr}`);
        record.start_ms.push(Math.round(started.ms));
    }
    await sleep(5000);
    const idleA = Array.from({ length: roots }, (_, k) => sample(daemonPid(set, k + 1)));
    await sleep(10000);
    record.idle = Array.from({ length: roots }, (_, k) => sample(daemonPid(set, k + 1)));
    // What an idle daemon spends: CPU milliseconds and voluntary context switches in each second of the ten.
    record.idle_cpu_ms_per_s = record.idle.map((s: any, k: number) => (s.cpu_ticks - idleA[k].cpu_ticks) * 10 / 10);
    record.idle_wakeups_per_s = record.idle.map((s: any, k: number) =>
        sum(Object.keys(s.wake).filter((tid) => tid in idleA[k].wake).map((tid) => s.wake[tid] - idleA[k].wake[tid])) / 10);
    // 2. The seeding, each organization under the same names.
    const t0 = performance.now();
    record.seed_first = [];
    for (let i = 1; i <= n; i++) record.seed_first.push(seedOrg(set, arr, i, v, rows).slice(0, 3));
    record.seed_ms = Math.round(performance.now() - t0);
    // 3. Each organization asks for what it wrote.
    record.probes = [];
    for (let i = 1; i <= n; i++) record.probes.push(await probeOrg(set, arr, i, v));
    await sleep(3000);
    record.worked = Array.from({ length: roots }, (_, k) => sample(daemonPid(set, k + 1)));
    // 4. Every other root is searched for each organization's marker.
    record.scan = [];
    if (arr === "roots") {
        for (let r = 1; r <= roots; r++) {
            const others = Array.from({ length: n }, (_, k) => k + 1).filter((i) => i !== r).map((i) => marker(set, i));
            if (others.length === 0) continue;
            const patterns = join(S, "records", `${tag}.patterns`);
            writeFileSync(patterns, `${others.join("\n")}\n`);
            const hit = spawnSync("grep", ["-r", "-a", "-F", "-l", "-f", patterns, join(orgDir(set, r), "d")], { encoding: "utf8" });
            record.scan.push({ root: r, files_with_a_foreign_marker: hit.stdout.split("\n").filter(Boolean).length });
            const own = spawnSync("grep", ["-r", "-a", "-F", "-l", marker(set, r), join(orgDir(set, r), "d")], { encoding: "utf8" });
            record.scan[record.scan.length - 1].files_with_its_own_marker = own.stdout.split("\n").filter(Boolean).length;
        }
    }
    // 5. The Find of organization 1: alone twice, then beside working neighbours, then alone again.
    const alone1 = await findSeries(set, arr, v, finds);
    const alone2 = await findSeries(set, arr, v, finds);
    const neighbours = arr === "roots" ? n - 1 : Math.min(n - 1, 3);
    const loads = Array.from({ length: neighbours }, (_, k) =>
        spawn("bun", [join(import.meta.dir, "load.ts"), set, arr, String(k + 2), name, "8"], { env: { ...process.env, RIG_SCRATCH: S }, stdio: ["ignore", "pipe", "inherit"] }),
    );
    const counts = loads.map((child) => new Promise<string>((resolve) => {
        let out = "";
        child.stdout.on("data", (chunk) => (out += String(chunk)));
        child.on("close", () => resolve(out.trim()));
    }));
    await sleep(1500);
    const beside = neighbours > 0 ? await findSeries(set, arr, v, finds) : { us: [], bound: alone1.bound };
    record.neighbour_finds = await Promise.all(counts);
    const alone3 = await findSeries(set, arr, v, finds);
    const stats = (us: number[]) => ({ median_us: median(us), p95_us: quantile(us, 0.95), n: us.length });
    record.find = { alone1: stats(alone1.us), alone2: stats(alone2.us), beside: stats(beside.us), alone3: stats(alone3.us), neighbours };
    record.bound = alone1.bound;
    // 6. The bytes on disk and the stop.
    record.disk_bytes = Array.from({ length: roots }, (_, k) => duBytes(join(orgDir(set, k + 1), "d")));
    record.stop = [];
    for (let r = 1; r <= roots; r++) {
        const stopped = run(v, orgEnv(set, r, v), ["stop"]);
        record.stop.push(stopped.stdout.includes('"ok":true') ? Math.round(stopped.ms) : stopped.stdout.trim().slice(0, 200));
    }
    record.ended_at = new Date().toISOString();
    writeFileSync(join(S, "records", `${tag}.json`), `${JSON.stringify(record)}\n`);
    rmSync(join(S, "r", set), { recursive: true, force: true });
    const pick = (samples: any[], key: string) => Math.round(sum(samples.map((s) => s[key])) / samples.length);
    console.log([
        tag, name, arr, `N=${n}`, `rows=${rows}`,
        `own=${sum(record.probes.map((p: any) => p.own))}`, `foreign=${sum(record.probes.map((p: any) => p.foreign))}`,
        `texts=${sum(record.probes.map((p: any) => p.texts))}`,
        `scan_foreign=${sum(record.scan.map((s: any) => s.files_with_a_foreign_marker))}`,
        `start_ms(med)=${median(record.start_ms)}`,
        `idle rss/anon/file/thp kB (mean)=${pick(record.idle, "rss_kb")}/${pick(record.idle, "anon_kb")}/${pick(record.idle, "file_kb")}/${pick(record.idle, "thp_kb")}`,
        `worked rss/anon/pss kB (mean)=${pick(record.worked, "rss_kb")}/${pick(record.worked, "anon_kb")}/${pick(record.worked, "pss_kb")}`,
        `sum worked rss MB=${Math.round(sum(record.worked.map((s: any) => s.rss_kb)) / 1024)}`,
        `threads=${pick(record.worked, "threads")}`, `fds=${pick(record.worked, "fds")}`,
        `idle cpu ms/s (sum)=${sum(record.idle_cpu_ms_per_s).toFixed(1)}`, `idle wakeups/s (sum)=${sum(record.idle_wakeups_per_s).toFixed(1)}`,
        `disk MB (sum)=${Math.round(sum(record.disk_bytes) / 1e6)}`,
        `find us alone1/alone2/beside/alone3 median=${record.find.alone1.median_us}/${record.find.alone2.median_us}/${record.find.beside.median_us}/${record.find.alone3.median_us}`,
        `p95=${record.find.alone1.p95_us}/${record.find.alone2.p95_us}/${record.find.beside.p95_us}/${record.find.alone3.p95_us}`,
    ].join("  "));
}

const [command, name, arr, n, rows, tag, finds] = process.argv.slice(2);
if (command !== "cell" || !name || (arr !== "roots" && arr !== "one") || !tag) {
    console.error("usage: bun run.ts cell <variant> <roots|one> <N> <rows> <tag> [finds]");
    process.exit(2);
}
mkdirSync(join(S, "records"), { recursive: true });
await cell(name, arr, Number(n), Number(rows), tag, Number(finds ?? 300));
