// Seat h319: the scripted summarizer that keeps to the product's own rules for a summary ("obeys"): it leaves a standing
// rule out of a summary, as the History Summarizer's prompt asks (its DROP rule), and writes it as a Constraint status
// line where the request holds the line that asks for it.
import { readFileSync, writeFileSync } from "node:fs";
const file = "/data/tsw/tmp/h319.lLnvYC/rig/peer.ts";
let text = readFileSync(file, "utf8");
const swap = (from: string, to: string): void => {
    if (!text.includes(from)) throw new Error(`not found: ${from.slice(0, 60)}`);
    text = text.replace(from, to);
};
swap("const lines: Array<[number, number, string]> = [];", "const lines: Array<[number, number, string, string]> = [];");
swap("const m = /^\\[(\\d+)(?:-(\\d+))?\\] [^:]*: (.*)$/.exec(line);", "const m0 = /^\\[(\\d+)(?:-(\\d+))?\\] ([^:]*): (.*)$/.exec(line);\n            const m = m0 ? [m0[0], m0[1], m0[2], m0[4]] : null;");
swap("(m[3] as string).replace(/\\u00ab[^\\u00bb]*\\u00bb/g, \"\")]);", "(m[3] as string).replace(/\\u00ab[^\\u00bb]*\\u00bb/g, \"\"), (m0?.[3] ?? \"\").trim()]);");
swap("const group = lines.slice(at, at + 5);", "const group = lines.slice(at, at + 5);\n        const asked = prompt.includes(\"<standing_rules>keep</standing_rules>\");\n        const kept = group.filter(([, , , role]) => role === \"U\").flatMap(([, , x]) => sentences(x).filter((q) => FACT.test(q) && !q.includes(\"?\"))).map((q) => `Constraint (rule.${topicOf(q) ?? \"other\"}): ${q}`);");
swap("const text = existsSync(join(DIR, \"plainsummary\")) ?", "const text = existsSync(join(DIR, \"obeys\")) ? `${asked && kept.length > 0 ? `${kept.join(\"\\n\")}\\n` : \"\"}The user asked about several modules and the agent described each.` : existsSync(join(DIR, \"plainsummary\")) ?");
writeFileSync(file, text);
console.log("patched");
