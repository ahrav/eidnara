// probe-same.ts with an extraction that takes time (H277_DELAY_MS): the gaps are then 300, 1,000 and 2,000 ms.
import { readFileSync, writeFileSync } from "node:fs";
const file = "/data/tsw/tmp/h277.Cm7obu/rig/probe-same.ts";
let t = readFileSync(file, "utf8");
const swap = (from: string, to: string, all = false): void => {
    if (!t.includes(from)) throw new Error(`not found: ${from.slice(0, 60)}`);
    t = all ? t.replaceAll(from, to) : t.replace(from, to);
};
swap(`import { env, iso, lane, OcSession, OUT, PiSession, repo, setCell, sleep, valuesOf, writeFileSync } from "./hands";`, `import { env, iso, lane, OcSession, OUT, PiSession, repo, S, setCell, sleep, valuesOf, writeFileSync } from "./hands";`);
swap(`const label = \`probe-same-\${harness}-\${series}\`;`, `const DELAY = Number(process.env.H277_DELAY_MS ?? 0);\nconst label = \`probe-same-\${harness}-\${series}\`;\nwriteFileSync(\`\${S}/peer-\${lane.name}/delay\`, String(DELAY));`);
swap(`const gaps = [0, 5, 15, 40, 100, 250];`, `const gaps = DELAY > 0 ? [300, 1000, 2000] : [0, 5, 15, 40, 100, 250];`);
swap(`await sleep(2500);`, `await sleep(2500 + DELAY);`, true);
swap(`await one.quit();\nawait two.quit();`, `writeFileSync(\`\${S}/peer-\${lane.name}/delay\`, "0");\nawait one.quit();\nawait two.quit();`);
swap(`const out: Record<string, unknown> = { label, harness, began`, `const out: Record<string, unknown> = { label, harness, delayMs: DELAY, began`);
writeFileSync(file, t);
console.log("changed");
