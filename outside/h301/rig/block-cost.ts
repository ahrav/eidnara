// Seat h301: what a line of the memory block costs, from a recorded request.
//   bun outside/h301/rig/block-cost.ts <request json>
import { readFileSync } from "node:fs";
import { gunzipSync } from "node:zlib";
import { tok } from "./meter";

const path = process.argv[2] as string;
const body = JSON.parse(path.endsWith(".gz") ? gunzipSync(readFileSync(path)).toString("utf8") : readFileSync(path, "utf8"));
const first = body.messages[0].content;
const text: string = typeof first === "string" ? first : first.map((b: { text?: string }) => b.text ?? "").join("\n");
const block = /<project-memory>[\s\S]*?<\/project-memory>/.exec(text)?.[0] ?? "";
const lines = block.split("\n").filter((line) => /^mem_[0-9a-f]{32}: /.test(line));
const ids = lines.reduce((s, line) => s + tok(line) - tok(line.replace(/^mem_[0-9a-f]{32}: /, "")), 0);
const words = lines.reduce((s, line) => s + tok(line.replace(/^mem_[0-9a-f]{32}: /, "")), 0);
console.log(JSON.stringify({ blockTokens: tok(block), lines: lines.length, idTokens: ids, ruleTokens: words, frameTokens: tok(block) - lines.reduce((s, line) => s + tok(line), 0), sample: lines[0] }));
