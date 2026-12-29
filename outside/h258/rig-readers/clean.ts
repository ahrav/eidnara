// Prints a terminal record as text: bun clean.ts <file>
const raw = require("fs").readFileSync(process.argv[2], "utf8");
const text = raw.replace(/\x1b\][^\x07\x1b]*(\x07|\x1b\\)/g, "").replace(/\x1b\[[0-9;?<>=]*[A-Za-z~$]/g, "\n").replace(/\][0-9]+;[^\s\]]*/g, "").replace(/[\x00-\x08\x0b-\x1f]/g, "").split("\n").map((l: string) => l.replace(/\s+/g, " ").trim()).filter((l: string) => /[A-Za-z]{3}/.test(l));
const seen = new Set<string>();
for (const l of text) { if (seen.has(l)) continue; seen.add(l); console.log(l.slice(0, 300)); }
