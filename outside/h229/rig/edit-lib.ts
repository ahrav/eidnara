// One-time edit of the copied lib: a configuration home per variant, by the environment of the processes the seat starts.
import { readFileSync, writeFileSync } from "node:fs";
const file = "/data/tsw/tmp/h229.nEBdg8/rig/lib.ts";
let t = readFileSync(file, "utf8");
const must = (a: string, b: string): void => {
    if (!t.includes(a)) throw new Error(`missing: ${a.slice(0, 60)}`);
    t = t.replace(a, b);
};
must(
    `export function personEnv(lane: Lane, dataRoot: string, home = \`\${S}/h\`): Record<string, string> {
    mkdirSync(\`\${S}/t/\${lane.name}\`, { recursive: true });
    return {`,
    `export function personEnv(lane: Lane, dataRoot: string, home = \`\${S}/h\`, configHome?: string): Record<string, string> {
    mkdirSync(\`\${S}/t/\${lane.name}\`, { recursive: true });
    return {
        ...(configHome ? { XDG_CONFIG_HOME: configHome } : {}),`,
);
writeFileSync(file, t);
console.log("edited");
