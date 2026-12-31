// analyze.ts: for each act's window of a scenario, the neighbour's request times by kind.
// usage: bun analyze.ts <out-dir>
const dir = process.argv[2];
const read = async (name: string) => {
    const file = Bun.file(`${dir}/${name}`);
    if (!(await file.exists())) return [];
    return (await file.text()).trim().split("\n").filter((l) => l.length > 0).map((l) => JSON.parse(l));
};
const acts = await read("acts.jsonl");
const logs: Record<string, any[]> = { find: await read("find.log"), read: await read("read.log"), put: await read("put.log") };
const q = (sorted: number[], p: number) => (sorted.length === 0 ? NaN : sorted[Math.min(sorted.length - 1, Math.floor(p * sorted.length))]);
const f = (x: number) => (Number.isNaN(x) ? "-" : x >= 100 ? x.toFixed(0) : x.toFixed(1));
console.log("act | act ms | exit | " + ["find", "read", "put"].map((k) => `${k} n p50 p95 max bad`).join(" | ") + " | out");
for (const act of acts) {
    const cells: string[] = [];
    for (const kind of ["find", "read", "put"]) {
        const rows = logs[kind].filter((r) => r.sched >= act.start && r.sched <= act.end);
        const ms = rows.map((r) => r.ms).sort((a, b) => a - b);
        const good = (o: string) => o.startsWith("complete") || o === "content" || o === "written";
        const bad = rows.filter((r) => !good(r.outcome));
        const kinds = [...new Set(bad.map((r) => r.outcome))].join(",");
        cells.push(`${rows.length} ${f(q(ms, 0.5))} ${f(q(ms, 0.95))} ${f(ms.length ? ms[ms.length - 1] : NaN)} ${bad.length}${kinds ? `(${kinds.slice(0, 60)})` : ""}`);
    }
    console.log(`${act.act} | ${act.ms} | ${act.exit} | ${cells.join(" | ")} | ${String(act.out).slice(0, 140)}`);
}
const sizes = await read("sizes.jsonl");
console.log("\nlabel | kernel.sqlite | kernel wal | store.db | store wal");
for (const s of sizes) console.log(`${s.label} | ${s.kernel} | ${s.kernel_wal} | ${s.store} | ${s.store_wal}`);
