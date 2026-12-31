// Seat h425: what a cell's request log shows of Eidnara, without the harness's own prompt: for each request the
// scripted model was sent, the count of tools, Eidnara's tools as the model saw them (name, bytes of description,
// the schema of its arguments), what the script decided, and the text of each tool result that stood in the request.
// usage: bun digest.ts <out directory> <digest directory>
import { readdirSync, readFileSync, writeFileSync, mkdirSync } from "node:fs";
const [outDir, digDir] = process.argv.slice(2);
mkdirSync(digDir, { recursive: true });
const text = (c: any): string => (typeof c === "string" ? c : Array.isArray(c) ? c.map((x) => (typeof x === "string" ? x : x.text ?? JSON.stringify(x))).join("\n") : c == null ? "" : JSON.stringify(c));
for (const f of readdirSync(outDir).filter((f) => f.endsWith("-peer.jsonl"))) {
  const rows = readFileSync(`${outDir}/${f}`, "utf8").split("\n").filter(Boolean).map((l) => JSON.parse(l));
  const out = rows.map((r) => {
    const b = r.body ?? {};
    let tools: any[] = [];
    let results: string[] = [];
    if (r.kind === "responses") {
      for (const t of b.tools ?? []) {
        if (t.type === "namespace") for (const u of t.tools ?? []) tools.push({ namespace: t.name, name: u.name, description: u.description, schema: u.parameters });
        else tools.push({ name: t.name ?? t.type, description: t.description, schema: t.parameters });
      }
      results = (Array.isArray(b.input) ? b.input : []).filter((i: any) => /_output$/.test(i.type ?? "")).map((i: any) => text(i.output));
    } else if (r.kind === "gemini-stream" || r.kind === "gemini") {
      tools = (b.tools ?? []).flatMap((t: any) => (t.functionDeclarations ?? []).map((d: any) => ({ name: d.name, description: d.description, schema: d.parametersJsonSchema ?? d.parameters })));
      results = (b.contents ?? []).flatMap((c: any) => (c.parts ?? []).filter((p: any) => p.functionResponse).map((p: any) => JSON.stringify(p.functionResponse.response)));
    } else if (r.kind === "anthropic") {
      tools = (b.tools ?? []).map((t: any) => ({ name: t.name, description: t.description, schema: t.input_schema }));
      results = (b.messages ?? []).flatMap((m: any) => (Array.isArray(m.content) ? m.content : []).filter((p: any) => p.type === "tool_result").map((p: any) => (p.is_error ? "[is_error] " : "") + text(p.content)));
    }
    const eidnara = tools.filter((t) => /eidnara|memory_(find|read)/.test((t.namespace ?? "") + t.name));
    const decided = r.note?.decided ? (r.note.decided.call ? { call: r.note.decided.call.name, args: r.note.decided.args } : { text: r.note.decided.text }) : undefined;
    return { n: r.n, at: r.t, kind: r.kind, path: r.path, model: b.model, tools: tools.length, tool_names: tools.map((t) => (t.namespace ? t.namespace + "/" : "") + t.name), eidnara_tools: eidnara.map((t) => ({ namespace: t.namespace, name: t.name, description_bytes: Buffer.byteLength(t.description ?? ""), schema: t.schema })), decided, tool_results: results.map((s) => ({ bytes: Buffer.byteLength(s), text: s })) };
  });
  writeFileSync(`${digDir}/${f.replace(/-peer\.jsonl$/, ".digest.json")}`, JSON.stringify(out, null, 1) + "\n");
}
console.log("digests written");
