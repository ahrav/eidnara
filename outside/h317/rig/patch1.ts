// One-time edit of the copied peer (h252's): a summary that keeps each sentence that holds one of the walk's marker
// words, as a summarizer that keeps a fact it was shown, and a delay a caller read from the file delay-<caller>.
import { readFileSync, writeFileSync } from "node:fs";
const f = `${import.meta.dir}/peer.ts`;
let s = readFileSync(f, "utf8");
const rep = (a: string, b: string): void => { if (!s.includes(a)) throw new Error(`not found: ${a.slice(0, 60)}`); s = s.replace(a, b); };
rep(`const m = /^\\[(\\d+)(?:-(\\d+))?\\] [^:]*: (.*)$/.exec(line);`, `const m = /^\\[(\\d+)(?:-(\\d+))?\\] [^:]*: (.*)$/.exec(line);\n            raw.push(line);`);
rep(`const lines: Array<[number, number, string]> = [];`, `const lines: Array<[number, number, string]> = [];\n    const raw: string[] = [];`);
rep(`let segments = "";`, `let segments = "";\n    const kept = [...new Set([...raw.join("\\n").matchAll(/[A-Za-z][^.\\n\\\\"«»]*\\b(?:pilot ledger|TIDEMARK|QUAYMARK)\\b[^.\\n\\\\"«»]*\\./g)].map((x) => x[0].trim()))].slice(0, 6);`);
rep(`<p1>SUMMARY-H317 \${text}</p1>`, `<p1>SUMMARY-H317 \${text}\${at === 0 && kept.length > 0 ? " Facts kept: " + esc(kept.join(" ")) : ""}</p1>`);
rep(`if (caller === "memory_capture") {\n            try {\n                wait = Number(readFileSync(join(DIR, "delay"), "utf8").trim()) || 0;`, `{\n            try {\n                wait = Number(readFileSync(join(DIR, caller === "memory_capture" ? "delay" : \`delay-\${caller}\`), "utf8").trim()) || 0;`);
writeFileSync(f, s);
console.log("patched");
