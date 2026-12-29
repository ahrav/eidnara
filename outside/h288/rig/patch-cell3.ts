// Seat h288's third change to its own cell.ts: two more places, the ones a person most often has: a checkout under the
// home directory (hrepo, ~/src/shop) and a folder with no repository under it (hplain, ~/work/plain).
import { readFileSync, writeFileSync } from "node:fs";
const f = "/data/tsw/tmp/h288.RugW/rig/cell.ts";
let t = readFileSync(f, "utf8");
const swap = (from: string, to: string): void => {
    if (!t.includes(from)) throw new Error(`not found: ${from.slice(0, 80)}`);
    t = t.replace(from, to);
};
swap(`if (place === "repo") run("bash", ["-c", "git init`, `const folder = place === "hrepo" ? \`\${home}/src/shop\` : place === "hplain" ? \`\${home}/work/plain\` : \`\${root}/\${place}\`;\nmkdirSync(folder, { recursive: true });\nif (place === "repo" || place === "hrepo") run("bash", ["-c", "git init`);
swap(`, env, \`\${root}/repo\`);\nelse writeFileSync(\`\${root}/plain/notes.txt\`, "one\\n");\nconst folder = \`\${root}/\${place}\`;`, `, env, folder);\nelse writeFileSync(\`\${folder}/notes.txt\`, "one\\n");`);
writeFileSync(f, t);
console.log("patched");
