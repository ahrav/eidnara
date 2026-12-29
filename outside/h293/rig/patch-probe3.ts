import { readFileSync, writeFileSync } from "node:fs";
let t = readFileSync("probe.ts", "utf8");
const must = (a: string, b: string): void => {
    if (!t.includes(a)) throw new Error(`not found: ${a.slice(0, 80)}`);
    t = t.replace(a, b);
};
// OpenCode: seat h266's two plugins, one listed ahead of Eidnara's that keeps what OpenCode hands over and one listed
// behind it that puts that back, so that the request goes out without Eidnara's edit.
must(
    `if (harness === "opencode") setOc({ auto: true });`,
    `if (harness === "opencode") setOc({ auto: true });
if (harness === "opencode" && probe === "unapplied") {
    mkdirSync(root, { recursive: true });
    writeFileSync(\`\${root}/ahead.js\`, \`export const Ahead = async () => ({ "experimental.chat.messages.transform": async (_input, output) => { globalThis.__h293Store = structuredClone(output.messages); } });\\n\`);
    writeFileSync(\`\${root}/behind.js\`, \`export const Behind = async () => ({ "experimental.chat.messages.transform": async (_input, output) => { const kept = globalThis.__h293Store; if (Array.isArray(kept)) output.messages.splice(0, output.messages.length, ...kept); } });\\n\`);
    const oc = JSON.parse(readFileSync(ocFile, "utf8")) as { plugin: string[] };
    oc.plugin = [\`file://\${root}/ahead.js\`, ...oc.plugin, \`file://\${root}/behind.js\`];
    writeFileSync(ocFile, \`\${JSON.stringify(oc, null, 2)}\\n\`);
}`,
);
must(
    `if (existsSync(root)) rmSync(root, { recursive: true, force: true });
mkdirSync(repo, { recursive: true });`,
    `mkdirSync(repo, { recursive: true });`,
);
must(
    `} else if (probe === "unapplied") {
    for (const n of [11, 12, 13]) await typed(\`STEP \${n}\`);`,
    `} else if (probe === "unapplied") {
    for (const n of [11, 12, 13, 14, 15, 16]) await typed(\`STEP \${n}\`);`,
);
writeFileSync("probe.ts", t);
console.log("probe patched 3");
