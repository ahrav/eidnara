// The cell contest-mark-settle marks the id that the list shows behind the contest (the newest), not the id from
// before it: the contest puts the rule under a new id, so the first run's marks all named an earlier version.
import { readFileSync, writeFileSync } from "node:fs";
const file = "/data/tsw/tmp/h277.Cm7obu/rig/cells.ts";
let t = readFileSync(file, "utf8");
const swap = (from: string, to: string): void => {
    if (!t.includes(from)) throw new Error(`not found: ${from.slice(0, 60)}`);
    t = t.replace(from, to);
};
swap(
    `        await w.obs.prompt(\`SAY \${part.map((t) => \`Observed that \${t} uses zinc.\`).join(" ")}\`);\n        await w.settle(from);\n    }\n    return items;`,
    `        await w.obs.prompt(\`SAY \${part.map((t) => \`Observed that \${t} uses zinc.\`).join(" ")}\`);\n        await w.settle(from);\n    }\n    for (const item of items) item.head = (await w.listOf(item.topic)).find((row) => /contested/.test(row.line))?.id ?? item.first;\n    return items;`,
);
swap(`acts: (w, i) => [w.ocMark("mark_stale", i.first), w.piTyped(rule(i.topic, "zinc"))] },`, `acts: (w, i) => [w.ocMark("mark_stale", i.head ?? i.first), w.piTyped(rule(i.topic, "zinc"))] },`);
writeFileSync(file, t);
console.log("changed");
