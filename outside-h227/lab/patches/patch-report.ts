// patch-report.ts: adds the filter by lab to report.ts (an edit of the seat's own tool)
import { readFileSync, writeFileSync } from "node:fs";
const path = "/data/tsw/tmp/h227.VVhLF8/lab/report.ts";
let text = readFileSync(path, "utf8");
text = text.replace(
    `    .filter((entry) => tags.length === 0 || tags.includes(entry.tag));`,
    `    .filter((entry) => tags.length === 0 || tags.includes(entry.tag))
    .filter((entry) => ofThisLab.has(entry.session));`,
);
text = text.replace(
    `const plan = readFileSync(`,
    `// The sessions of the lab that laid this root: the second lab's roots are copied under "r2-".
const labOut = join(S, String(obs).startsWith("r2-") ? "lab2" : "lab", "out");
const ofThisLab = new Set<string>();
for (const name of readdirSync(labOut)) for (const id of readFileSync(join(labOut, name), "utf8").match(/ses_[A-Za-z0-9]+/g) ?? []) ofThisLab.add(id);
const plan = readFileSync(`,
);
text = text.replace(`import { existsSync, readFileSync, rmSync } from "node:fs";`, `import { existsSync, readdirSync, readFileSync, rmSync } from "node:fs";`);
writeFileSync(path, text);
