import { readFileSync, writeFileSync } from "node:fs";
let t = readFileSync("peer.ts", "utf8");
const a = `        firstMessageHead: textOf((body.messages ?? [])[0]?.content).slice(0, 300),`;
if (!t.includes(a)) throw new Error("not found");
t = t.replace(a, `${a}\n        // Which outputs stand anywhere in the request, also as the text of a summary's input: "3a,3b,4a".\n        outputsSeen: [...new Set([...JSON.stringify(body).matchAll(/row 00001 of step (\\d+) part (\\w)/g)].map((m) => \`\${m[1]}\${m[2]}\`))].join(","),`);
writeFileSync("peer.ts", t);
console.log("peer patched 3");
