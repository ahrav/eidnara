// The probe with a model that takes time: H277_DELAY_MS makes the scripted model answer each extraction that late, as
// a real model answers in seconds, and the two windows then type hundreds of milliseconds apart.
import { readFileSync, writeFileSync } from "node:fs";
const file = "/data/tsw/tmp/h277.Cm7obu/rig/probe-late.ts";
let t = readFileSync(file, "utf8");
const swap = (from: string, to: string, all = false): void => {
    if (!t.includes(from)) throw new Error(`not found: ${from.slice(0, 60)}`);
    t = all ? t.replaceAll(from, to) : t.replace(from, to);
};
swap(`const mode = process.argv[4] ?? "idle";`, `const mode = process.argv[4] ?? "idle";\nconst DELAY = Number(process.env.H277_DELAY_MS ?? 0);\nwriteFileSync(\`\${S}/peer-\${lane.name}/delay\`, String(DELAY));\nout_delay: void 0;`);
swap(`const deltas = [-15, -20, -10, -25, -5, -30, -12, -18, -8, -22, -35, -40, 0, -45, -50, -3];`, `const deltas = DELAY > 0 ? [700, -700, 1500, -1500, 300, -300, 2200, -2200] : [-15, -20, -10, -25, -5, -30, -12, -18, -8, -22, -35, -40, 0, -45, -50, -3];`);
swap(`    await obs.prompt(\`For \${topic} we use amber.\`);\n    await sleep(2500);`, `    await obs.prompt(\`For \${topic} we use amber.\`);\n    await sleep(2500 + DELAY);`);
swap(`    await sleep(2500);\n    const after = await list(topic);`, `    await sleep(2500 + DELAY + Math.abs(d));\n    const after = await list(topic);`);
swap(`        await sleep(2500);\n        const now = await list(found as string);`, `        await sleep(2500 + DELAY);\n        const now = await list(found as string);`);
swap(`await pi.quit();\nawait oc.quit();\nawait obs.quit();`, `writeFileSync(\`\${S}/peer-\${lane.name}/delay\`, "0");\nawait pi.quit();\nawait oc.quit();\nawait obs.quit();`);
swap(`out_delay: void 0;`, ``);
writeFileSync(file, t);
console.log("changed");
