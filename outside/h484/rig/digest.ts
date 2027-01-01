// Seat h484: what each harness handed the scripted model, cut to what the requests cite: for every request the cell,
// the count of messages, the names of the tools, the model's scripted reply and the end of the last user text.
// The request logs themselves hold each harness's own prompt whole and stay under the seat's research directory.
import { readdirSync, readFileSync, writeFileSync } from "node:fs";

const S = "/data/tsw/tmp/h484.vQjcgy";
const out: string[] = [];
const text = (content: unknown): string =>
  typeof content === "string" ? content : Array.isArray(content) ? content.map((b: any) => b.text ?? (b.type === "tool_result" ? `[tool_result] ${JSON.stringify(b.content).slice(0, 600)}` : `[${b.type}]`)).join("\n") : "";
const clean = (t: string): string => t.replace(/<system-reminder>[\s\S]*?<\/system-reminder>/g, "").trim();
for (const file of readdirSync(`${S}/peer/logs`).sort()) {
  const cell = file.replace(/\.jsonl$/, "");
  for (const line of readFileSync(`${S}/peer/logs/${file}`, "utf8").split("\n").filter(Boolean)) {
    const r = JSON.parse(line);
    const users = (r.body?.messages ?? []).filter((m: any) => m.role === "user");
    const last = clean(text(users.at(-1)?.content));
    out.push(JSON.stringify({ peer: "anthropic", cell, at: r.at, agent: r.agent, bytes: r.bytes, messages: r.messages, tools: r.tools, reply: r.reply, last_user_text_end: last.slice(-900) }));
  }
}
let cell = "none";
for (const line of readFileSync(`${S}/peer2/requests.jsonl`, "utf8").split("\n").filter(Boolean)) {
  const r = JSON.parse(line);
  if (r.cell) {
    cell = r.cell;
    continue;
  }
  const tools = (r.body?.tools ?? []).flatMap((t: any) => (t.functionDeclarations ?? [t]).map((f: any) => f.name ?? f.type));
  out.push(JSON.stringify({ peer: "multi", cell, at: r.t, kind: r.kind, path: String(r.path).slice(0, 80), tools, note: JSON.stringify(r.note).slice(0, 900) }));
}
writeFileSync(`${S}/out/peer-digest.jsonl`, out.join("\n") + "\n");
console.log(out.length);
