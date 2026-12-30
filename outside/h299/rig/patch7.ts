// Seat h299: check.ts judges a row at a read only where the row was written ahead of that read, and takes the runs of
// the tip or of the prototype apart: bun patch7.ts
import { readFileSync, writeFileSync } from "node:fs";
let t = readFileSync("check.ts", "utf8");
const swap = (from: string, to: string): void => {
    if (!t.includes(from)) throw new Error(`anchor not found: ${from.slice(0, 50)}`);
    t = t.replace(from, to);
};
swap("for (const file of readdirSync(dir).filter((f) => /^s\\d+-[a-z]+(-p)?\\.json$/.test(f)).sort()) {", "const proto = process.argv[3] === \"proto\";\nfor (const file of readdirSync(dir).filter((f) => (proto ? /^s\\d+-[a-z]+-p\\.json$/ : /^s\\d+-[a-z]+\\.json$/).test(f)).sort()) {");
swap("    let running: string | null = null;", "    let running: string | null = null;\n    const written = new Set<string>();");
swap("            if (a.act !== \"read\") continue;", "            const made = /^(c|n|w|q):(.+)$/.exec(a.act);\n            if (made) written.add(made[2] as string);\n            if (a.act !== \"read\") continue;");
swap("                const owner = ownerOf(e, mark);\n                if (owner === undefined) continue;", "                const owner = ownerOf(e, mark);\n                if (owner === undefined || !written.has(mark)) continue;");
writeFileSync("check.ts", t);
console.log("patched");
