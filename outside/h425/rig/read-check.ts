// Seat h425: what the model was handed for the last Read of a cell's request log: bytes, the two marks at the
// record's ends, the label's word and sentence, how many of the record's numbered words. usage: bun read-check.ts <log>
import { readFileSync } from "node:fs";
const rows = readFileSync(process.argv[2], "utf8").split("\n").filter(Boolean).map((l) => JSON.parse(l));
const text = (c: any): string => (typeof c === "string" ? c : Array.isArray(c) ? c.map((x) => (typeof x === "string" ? x : x.text ?? JSON.stringify(x))).join("\n") : JSON.stringify(c));
let best: string[] = [];
for (const r of rows) {
  const b = r.body ?? {};
  let outs: string[] = [];
  if (r.kind === "responses") outs = (b.input ?? []).filter((i: any) => /_output$/.test(i.type ?? "")).map((i: any) => text(i.output));
  else if (r.kind === "gemini-stream") outs = (b.contents ?? []).flatMap((c: any) => (c.parts ?? []).filter((p: any) => p.functionResponse).map((p: any) => JSON.stringify(p.functionResponse.response)));
  else if (r.kind === "anthropic") outs = (b.messages ?? []).flatMap((m: any) => (Array.isArray(m.content) ? m.content : []).filter((p: any) => p.type === "tool_result").map((p: any) => text(p.content)));
  else if (r.kind === "chat") outs = (b.messages ?? []).filter((m: any) => m.role === "tool").map((m: any) => text(m.content));
  if (outs.length > best.length) best = outs;
}
const o = best[best.length - 1] ?? "";
const words = new Set(o.match(/w\d{5}/g) ?? []).size;
console.log(`the Read as the model got it: ${Buffer.byteLength(o)} bytes; HEADMARK ${o.includes("HEADMARK")}; TAILMARK ${o.includes("TAILMARK")}; label word ${/label\\*":\\*"inferred/.test(o)}; label sentence ${o.includes("No verification or approval")}; numbered words ${words}`);
