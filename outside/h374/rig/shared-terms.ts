import { readFileSync } from "node:fs";
const source = readFileSync("/data/tsw/checkout/packages/e2e-tests/tests/fixture-production-search.test.ts", "utf8");
const literal = (name: string): string => { const from = source.indexOf(`const ${name}`); const open = source.indexOf("= [", from) + 2; const close = source.indexOf("\n];", open) + 2; return source.slice(open, close); };
const MEMORIES = new Function(`return ${literal("MEMORIES")}`)() as string[];
const QUESTIONS = new Function(`return ${literal("QUESTIONS")}`)() as Array<[string, number]>;
const stop = new Set(process.argv[2]!.split(","));
const absent = readFileSync(process.argv[3]!, "utf8").split("\n").filter((l) => l.startsWith("absent")).map((l) => l.split(" | ")[1]);
for (const [q, t] of QUESTIONS) {
    if (!absent.includes(q)) continue;
    const terms = [...new Set(q.toLowerCase().split(/[^a-z0-9]+/).filter((w) => w.length >= 2 && !stop.has(w)))];
    const text = (MEMORIES[t] as string).toLowerCase();
    console.log(`${terms.filter((w) => text.includes(w)).join(",") || "(none)"} | ${q}`);
}
