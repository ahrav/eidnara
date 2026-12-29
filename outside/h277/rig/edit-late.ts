// The probe's second mode ("newer"): behind the held-back correction the other window types a newer correction, the
// daemon is restarted, and only then another window of the held-back harness speaks.
import { readFileSync, writeFileSync } from "node:fs";
const file = "/data/tsw/tmp/h277.Cm7obu/rig/probe-late.ts";
let t = readFileSync(file, "utf8");
const swap = (from: string, to: string): void => {
    if (!t.includes(from)) throw new Error(`not found: ${from.slice(0, 60)}`);
    t = t.replace(from, to);
};
swap(`import { env, iso, lane,`, `import { eidnaraCli, env, iso, lane,`);
swap(`const idle = Number(process.argv[3] ?? 120);`, `const idle = Number(process.argv[3] ?? 120);\nconst mode = process.argv[4] ?? "idle";`);
swap(
    `    await look("nothing typed");\n    // the window that won speaks of something else`,
    `    await look("nothing typed");\n    if (mode === "newer") {\n        await pi.prompt(\`For \${found} we use dusk.\`);\n        await look("the Pi window typed a newer correction, dusk");\n        steps.push(\`\${iso()} restart: \${(await eidnaraCli(["daemon", "restart"])).slice(0, 120)}\`);\n        await look("the daemon was restarted (eidnara daemon restart)");\n    }\n    // the window that won speaks of something else`,
);
writeFileSync(file, t);
console.log("changed");
