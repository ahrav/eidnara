// Seat h288's fifth change to its own cell.ts: the variant `stalenr`, the README's cure of mark_stale and a new rule,
// with a model that names no stored rule under `replaces` for the new one (seat h225's switch `noreplace` of the
// scripted model). The stale rule and the new rule then stand side by side, and the host's task holds the stale one.
import { readFileSync, writeFileSync } from "node:fs";
const f = "/data/tsw/tmp/h288.RugW/rig/cell.ts";
let t = readFileSync(f, "utf8");
const swap = (from: string, to: string, all = false): void => {
    if (!t.includes(from)) throw new Error(`not found: ${from.slice(0, 80)}`);
    t = all ? t.split(from).join(to) : t.replace(from, to);
};
swap(`const CORRECTION = corr === "stale" || corr === "late" ?`, `const isStale = corr === "stale" || corr === "stalenr";\nif (corr === "stalenr") writeFileSync(\`\${peerDir(lane)}/noreplace\`, "1");\nconst CORRECTION = isStale || corr === "late" ?`);
swap(`    if (corr === "stale") {`, `    if (isStale) {`);
swap(`/eidnara-memory-mark list\`, corr === "stale" ? `, `/eidnara-memory-mark list\`, isStale ? `);
swap(`    const stopped = daemon("stop");\n    await sleep(500);`, `    if (corr === "stalenr") rmSync(\`\${peerDir(lane)}/noreplace\`, { force: true });\n    const stopped = daemon("stop");\n    await sleep(500);`);
writeFileSync(f, t);
console.log("patched");
