import { readFileSync, writeFileSync } from "node:fs";
let t = readFileSync("day.ts", "utf8");
const must = (a: string, b: string): void => {
    if (!t.includes(a)) throw new Error(`not found: ${a.slice(0, 80)}`);
    t = t.replace(a, b);
};
must(
    `    if (Object.keys(compaction).length > 0) c.compaction = compaction;`,
    `    if (Object.keys(compaction).length > 0) c.compaction = compaction;
    // H293_TTL: the cache's lifetime as the user's file names it (cache_ttl), so that a pause of the day outlasts it.
    if (process.env.H293_TTL) c.cache_ttl = process.env.H293_TTL;`,
);
must(
    `for (let n = 1; n <= TURNS; n++) {
    const line =`,
    `// H293_PAUSE: the turns ahead of which the person is away for H293_PAUSE_MS (longer than the cache's lifetime).
const PAUSES = new Set((process.env.H293_PAUSE ?? "").split(",").filter(Boolean).map(Number));
for (let n = 1; n <= TURNS; n++) {
    if (PAUSES.has(n)) {
        const ms = Number(process.env.H293_PAUSE_MS ?? 14_000);
        steps.push({ step: \`the person is away for \${ms} ms ahead of turn \${n}\`, at: now() });
        await sleep(ms);
    }
    const line =`,
);
writeFileSync("day.ts", t);
console.log("day patched");
