// The probe with one person in two Pi windows (H277_SECOND=pi): the second hand and the new window are Pi sessions.
import { readFileSync, writeFileSync } from "node:fs";
const file = "/data/tsw/tmp/h277.Cm7obu/rig/probe-late.ts";
let t = readFileSync(file, "utf8");
const swap = (from: string, to: string): void => {
    if (!t.includes(from)) throw new Error(`not found: ${from.slice(0, 60)}`);
    t = t.replace(from, to);
};
swap(`const oc = await OcSession.open(repo, env, \`\${OUT}/\${label}.oc.jsonl\`);`, `const SECOND_PI = process.env.H277_SECOND === "pi";\nconst oc: { prompt(t: string): Promise<string>; told: string[]; quit(): Promise<void>; command(name: string, args: string): Promise<string> } = SECOND_PI ? ((await PiSession.open(repo, env, \`\${OUT}/\${label}.pi2.jsonl\`)) as never) : await OcSession.open(repo, env, \`\${OUT}/\${label}.oc.jsonl\`);`);
swap(`    const oc2 = await OcSession.open(repo, env, \`\${OUT}/\${label}.oc2.jsonl\`);`, `    const oc2 = SECOND_PI ? await PiSession.open(repo, env, \`\${OUT}/\${label}.pi3.jsonl\`) : await OcSession.open(repo, env, \`\${OUT}/\${label}.oc2.jsonl\`);`);
swap(`${"`"}\${r.at.slice(11, 23)} \${/opencode/.test(String(r.agent)) ? "oc" : "pi"} \${String(r.reply?.text).slice(0, 220)}${"`"}`, `${"`"}\${r.at.slice(11, 23)} \${SECOND_PI ? (JSON.stringify(r.body ?? "").includes("we use cedar") ? "oc" : "pi") : /opencode/.test(String(r.agent)) ? "oc" : "pi"} \${String(r.reply?.text).slice(0, 220)}${"`"}`);
writeFileSync(file, t);
console.log("changed");
