import { writeFileSync } from "node:fs";
const dir = process.argv[2] ?? ".";
const big = (n: number) => ({ key: `log-${n}`, revision: 1, text: `the harbor crane ${"x".repeat(3 * 1024 * 1024)}` });
writeFileSync(`${dir}/st-c15c.json`, JSON.stringify({ records: [big(1), big(2), big(3)], readers: { ada: null }, all: true }));
