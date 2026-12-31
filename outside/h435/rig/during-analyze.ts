// during-analyze.ts: lays the Finds of askloop.ts into the windows of during.sh.
// usage: bun during-analyze.ts <out-dir>
// prints one line a window and loop: count, median, 95th, 99th and longest time in ms, the Finds over 10 ms, and the
// outcomes that were not `complete` or returned no result.
const dir = process.argv[2];
const windows = (await Bun.file(`${dir}/windows.jsonl`).text()).trim().split("\n").map((l) => JSON.parse(l));
const q = (sorted: number[], p: number) => sorted[Math.min(sorted.length - 1, Math.floor(sorted.length * p))];
const f = (x: number) => (x === undefined ? "-" : x.toFixed(2));
console.log(["window", "seconds", "loop", "finds", "median", "p95", "p99", "max", "over 10 ms", "not complete or empty"].join(" | "));
for (const loop of ["v1", "v2"]) {
    const rows = (await Bun.file(`${dir}/loop-${loop}.log`).text()).trim().split("\n").map((l) => JSON.parse(l));
    for (const w of windows) {
        const inside = rows.filter((r) => r.at >= w.start && r.at < w.end);
        const times = inside.map((r) => r.ms).sort((a, b) => a - b);
        const bad = inside.filter((r) => r.outcome !== "complete" || r.results !== 1).length;
        console.log(
            [w.window, ((w.end - w.start) / 1000).toFixed(1), loop, times.length, f(q(times, 0.5)), f(q(times, 0.95)), f(q(times, 0.99)), f(times[times.length - 1]), times.filter((t) => t > 10).length, bad].join(" | "),
        );
    }
}
