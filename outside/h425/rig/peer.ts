// Seat h425: the scripted model. One process answers as OpenAI's Responses API (Codex CLI, OpenCode's `openai`
// provider) and as Google's Gemini API (Gemini CLI), and writes every request to a file, one JSON line each.
// It is a script: it calls `memory_find` for the word behind `ASK:` in the person's prompt, then `memory_read`
// for the first pointer of the answer, then ends. For a prompt that holds `STORE` it looks for a tool that
// could write and says which tools it was given. usage: bun peer.ts <port> <log file>
import { appendFileSync } from "node:fs";

const port = Number(process.argv[2]);
const logFile = process.argv[3];
let seq = 0;

function log(kind: string, path: string, body: unknown, note: unknown) {
  appendFileSync(logFile, JSON.stringify({ n: ++seq, t: new Date().toISOString(), kind, path, note, body }) + "\n");
}

type Tool = { name: string; namespace?: string; description?: string };

function pick(tools: Tool[], suffix: string): Tool | undefined {
  return tools.find((t) => t.name === suffix) ?? tools.find((t) => t.name.endsWith(suffix));
}

function askWord(text: string): string {
  const m = /ASK:([A-Za-z0-9_-]+)/.exec(text);
  return m ? m[1] : "harbor";
}

function pointer(output: string): { key: string; revision: number } | undefined {
  const k = /\\?"key\\?"\s*:\s*\\?"([^"\\]+)\\?"/.exec(output);
  const r = /\\?"revision\\?"\s*:\s*(\d+)/.exec(output);
  return k && r ? { key: k[1], revision: Number(r[1]) } : undefined;
}

function writers(tools: Tool[]): Tool[] {
  return tools.filter((t) => /eidnara|memory_/.test(t.name) && !/memory_find$|memory_read$/.test(t.name));
}

// ---- what to do next, from the person's last text, the tool outputs so far and the tools offered
function decide(userText: string, outputs: string[], tools: Tool[]) {
  // `WRITE:` asks for a call of a tool `memory_write`, which the build does not have: the seat's shim lists a stand-in
  // without `readOnlyHint`, to see what each harness does with a tool of Eidnara's that is not marked read-only.
  if (/WRITE:/.test(userText)) {
    const write = pick(tools, "memory_write");
    if (!write) return { text: "NO_FIND_TOOL (no memory_write among the tools)" };
    if (outputs.length === 0) return { call: write, args: { summary: "written by the scripted model" } };
    return { text: `WROTE the harness handed back ${outputs[outputs.length - 1].length} bytes: ${outputs[outputs.length - 1].slice(0, 500)}` };
  }
  const names = tools.map((t) => (t.namespace ? t.namespace + "/" : "") + t.name);
  if (/STORE/.test(userText)) {
    // In Pi or OpenCode with Eidnara's plugin the script stores what stands behind `STORE:` through the plugin's own tool.
    const memory = tools.find((t) => t.name === "eidnara_memory");
    const said = /STORE:\s*([^\n]+)/.exec(userText);
    if (memory && said) {
      if (outputs.length === 0) return { call: memory, args: { action: "create", content: said[1].trim(), category: "PROJECT_RULES" } };
      return { text: `STORED the tool answered ${outputs[0].length} bytes: ${outputs[0].slice(0, 400)}` };
    }
    const w = writers(tools);
    return { text: `NO_WRITE_TOOL eidnara_tools=${names.filter((n) => /eidnara|memory_/.test(n)).join(",")} writers=${w.map((t) => t.name).join(",") || "none"}` };
  }
  const find = pick(tools, "memory_find");
  const read = pick(tools, "memory_read");
  if (!find || !read) return { text: `NO_FIND_TOOL tools=${names.length} eidnara_tools=${names.filter((n) => /eidnara|memory_/.test(n)).join(",") || "none"}` };
  if (outputs.length === 0) return { call: find, args: { query: askWord(userText), sources: ["memory"], limit: /BADLIMIT/.test(userText) ? 99 : 5 } };
  if (outputs.length === 1) {
    const p = pointer(outputs[0]);
    if (!p) return { text: `FIND_GAVE_NO_POINTER bytes=${outputs[0].length}` };
    return { call: read, args: /WAITPREV/.test(userText) ? { source: "memory", key: p.key, revision: p.revision, wait_for_previous: true } : { source: "memory", key: p.key, revision: p.revision } };
  }
  return { text: `FINAL outputs=${outputs.length} bytes=${outputs.map((o) => o.length).join("+")}` };
}

// ---- OpenAI Responses
function flattenResponsesTools(tools: any[]): Tool[] {
  const out: Tool[] = [];
  for (const t of tools ?? []) {
    if (t.type === "namespace" && Array.isArray(t.tools)) for (const u of t.tools) out.push({ name: u.name, namespace: t.name, description: u.description });
    else if (t.name) out.push({ name: t.name, description: t.description });
  }
  return out;
}

function textOf(content: any): string {
  if (typeof content === "string") return content;
  if (Array.isArray(content)) return content.map((c) => (typeof c === "string" ? c : c.text ?? JSON.stringify(c))).join("\n");
  return content == null ? "" : JSON.stringify(content);
}

function responses(body: any): Response {
  const input: any[] = Array.isArray(body.input) ? body.input : [{ role: "user", content: body.input }];
  const users = input.filter((i) => i.role === "user" && (i.type === undefined || i.type === "message"));
  const userText = users.map((u) => textOf(u.content)).join("\n");
  const outputs = input.filter((i) => /_output$/.test(i.type ?? "")).map((i) => textOf(i.output ?? i.content));
  const tools = flattenResponsesTools(body.tools);
  const d = decide(userText, outputs, tools);
  log("responses", "/responses", body, { decided: d, outputs: outputs.length, tools: tools.length });
  const id = "resp_" + seq;
  const ev: any[] = [{ type: "response.created", response: { id, object: "response", status: "in_progress", output: [] } }];
  let item: any;
  if (d.call) {
    const args = JSON.stringify(d.args);
    const base: any = { type: "function_call", id: "fc_" + seq, call_id: "call_" + seq, name: d.call.name };
    if (d.call.namespace) base.namespace = d.call.namespace;
    ev.push({ type: "response.output_item.added", output_index: 0, item: { ...base, arguments: "", status: "in_progress" } });
    ev.push({ type: "response.function_call_arguments.delta", item_id: base.id, output_index: 0, delta: args });
    ev.push({ type: "response.function_call_arguments.done", item_id: base.id, output_index: 0, arguments: args });
    item = { ...base, arguments: args, status: "completed" };
  } else {
    const mid = "msg_" + seq;
    const part = { type: "output_text", text: d.text, annotations: [] };
    ev.push({ type: "response.output_item.added", output_index: 0, item: { type: "message", id: mid, role: "assistant", status: "in_progress", content: [] } });
    ev.push({ type: "response.content_part.added", item_id: mid, output_index: 0, content_index: 0, part: { ...part, text: "" } });
    ev.push({ type: "response.output_text.delta", item_id: mid, output_index: 0, content_index: 0, delta: d.text });
    ev.push({ type: "response.output_text.done", item_id: mid, output_index: 0, content_index: 0, text: d.text });
    ev.push({ type: "response.content_part.done", item_id: mid, output_index: 0, content_index: 0, part });
    item = { type: "message", id: mid, role: "assistant", status: "completed", content: [part] };
  }
  ev.push({ type: "response.output_item.done", output_index: 0, item });
  const usage = { input_tokens: 10, input_tokens_details: { cached_tokens: 0 }, output_tokens: 5, output_tokens_details: { reasoning_tokens: 0 }, total_tokens: 15 };
  ev.push({ type: "response.completed", response: { id, object: "response", status: "completed", output: [item], usage } });
  if (body.stream === false) return Response.json({ id, object: "response", status: "completed", output: [item], usage });
  const sse = ev.map((e, i) => `event: ${e.type}\ndata: ${JSON.stringify({ ...e, sequence_number: i })}\n\n`).join("");
  return new Response(sse, { headers: { "content-type": "text/event-stream" } });
}

// ---- Google Gemini
function gemini(path: string, body: any): Response {
  const contents: any[] = body.contents ?? [];
  const tools: Tool[] = (body.tools ?? []).flatMap((t: any) => (t.functionDeclarations ?? []).map((f: any) => ({ name: f.name, description: f.description })));
  const userText = contents.filter((c) => c.role === "user").flatMap((c) => (c.parts ?? []).map((p: any) => p.text ?? "")).join("\n");
  const outputs = contents.flatMap((c) => (c.parts ?? []).filter((p: any) => p.functionResponse).map((p: any) => JSON.stringify(p.functionResponse.response)));
  const usageMetadata = { promptTokenCount: 10, candidatesTokenCount: 5, totalTokenCount: 15 };
  if (/:countTokens/.test(path)) {
    log("gemini-count", path, body, {});
    return Response.json({ totalTokens: 10 });
  }
  const stream = /:streamGenerateContent/.test(path);
  const d = tools.length === 0 && !stream ? { text: JSON.stringify({ complexity_reasoning: "scripted", complexity_score: 50 }) } : decide(userText, outputs, tools);
  log(stream ? "gemini-stream" : "gemini", path, body, { decided: d, outputs: outputs.length, tools: tools.length });
  const parts = d.call ? [{ functionCall: { name: d.call.name, args: d.args } }] : [{ text: d.text }];
  const chunk = { candidates: [{ content: { role: "model", parts }, finishReason: "STOP", index: 0 }], usageMetadata, modelVersion: "scripted" };
  if (!stream) return Response.json(chunk);
  return new Response(`data: ${JSON.stringify(chunk)}\n\n`, { headers: { "content-type": "text/event-stream" } });
}


// ---- Anthropic Messages (Claude Code, the README's named harness, as the control)
function anthropic(path: string, body: any): Response {
  if (/count_tokens/.test(path)) {
    log("anthropic-count", path, body, {});
    return Response.json({ input_tokens: 10 });
  }
  const messages: any[] = body.messages ?? [];
  const parts = (m: any) => (typeof m.content === "string" ? [{ type: "text", text: m.content }] : m.content ?? []);
  const userText = messages.filter((m) => m.role === "user").flatMap((m) => parts(m).filter((p: any) => p.type === "text").map((p: any) => p.text)).join("\n");
  const results = messages.flatMap((m) => parts(m).filter((p: any) => p.type === "tool_result"));
  const calls = messages.flatMap((m) => parts(m).filter((p: any) => p.type === "tool_use"));
  // the outputs of Eidnara's two tools alone: a result of the harness's own search for tools is none of them
  const eidnaraCalls = new Set(calls.filter((c: any) => /memory_(find|read|write)$/.test(c.name)).map((c: any) => c.id));
  const outputs = results.filter((r: any) => eidnaraCalls.has(r.tool_use_id)).map((r: any) => textOf(r.content));
  const tools: Tool[] = (body.tools ?? []).map((t: any) => ({ name: t.name, description: t.description }));
  let d: any = decide(userText, outputs, tools);
  // Claude Code names the two tools and loads their listing on the model's own search: search once, then decide again.
  const search = tools.find((t) => /ToolSearch/i.test(t.name));
  const searched = calls.some((c: any) => search && c.name === search.name);
  if (d.text && /^NO_FIND_TOOL/.test(d.text) && search && !searched && /ASK:|WRITE:/.test(userText))
    d = { call: search, args: { query: "select:mcp__eidnara__memory_find,mcp__eidnara__memory_read,mcp__eidnara__memory_write", max_results: 5 } };
  log("anthropic", path, body, { decided: d, outputs: outputs.length, tools: tools.length, searched });
  const id = "msg_" + seq;
  const usage = { input_tokens: 10, output_tokens: 5, cache_creation_input_tokens: 0, cache_read_input_tokens: 0 };
  const content = d.call ? [{ type: "tool_use", id: "toolu_" + seq, name: d.call.name, input: d.args }] : [{ type: "text", text: d.text }];
  const stop_reason = d.call ? "tool_use" : "end_turn";
  const message = { id, type: "message", role: "assistant", model: body.model, content, stop_reason, stop_sequence: null, usage };
  if (!body.stream) return Response.json(message);
  const ev: any[] = [{ type: "message_start", message: { ...message, content: [], stop_reason: null } }];
  if (d.call) {
    ev.push({ type: "content_block_start", index: 0, content_block: { type: "tool_use", id: content[0].id, name: d.call.name, input: {} } });
    ev.push({ type: "content_block_delta", index: 0, delta: { type: "input_json_delta", partial_json: JSON.stringify(d.args) } });
  } else {
    ev.push({ type: "content_block_start", index: 0, content_block: { type: "text", text: "" } });
    ev.push({ type: "content_block_delta", index: 0, delta: { type: "text_delta", text: d.text } });
  }
  ev.push({ type: "content_block_stop", index: 0 });
  ev.push({ type: "message_delta", delta: { stop_reason, stop_sequence: null }, usage: { output_tokens: 5 } });
  ev.push({ type: "message_stop" });
  return new Response(ev.map((e) => `event: ${e.type}\ndata: ${JSON.stringify(e)}\n\n`).join(""), { headers: { "content-type": "text/event-stream" } });
}


// ---- OpenAI chat completions (Qwen Code, Crush and other harnesses that speak it)
function chat(body: any): Response {
  const messages: any[] = body.messages ?? [];
  const userText = messages.filter((m) => m.role === "user").map((m) => textOf(m.content)).join("\n");
  const outputs = messages.filter((m) => m.role === "tool").map((m) => textOf(m.content));
  const tools: Tool[] = (body.tools ?? []).map((t: any) => ({ name: t.function?.name ?? t.name, description: t.function?.description ?? t.description }));
  let d: any = tools.length === 0 ? { text: "scripted" } : decide(userText, outputs, tools);
  // Qwen Code 0.35.1 keeps a server's tools behind a bridge of its own: `tool_search` shows a schema, `tool_call` calls.
  const bridge = pick(tools, "tool_call");
  const review = pick(tools, "tool_search");
  if (d.text && /^NO_FIND_TOOL/.test(d.text) && bridge && review && /WRITE:/.test(userText)) {
    if (outputs.length === 0) d = { call: review, args: { query: "select:mcp__eidnara__memory_write" } };
    else if (outputs.length === 1) d = { call: bridge, args: { name: "mcp__eidnara__memory_write", arguments: { summary: "written by the scripted model" } } };
    else d = { text: `WROTE the harness handed back ${outputs[1].length} bytes: ${outputs[1].slice(0, 500)}` };
  } else if (d.text && /^NO_FIND_TOOL/.test(d.text) && bridge && review && /ASK:/.test(userText)) {
    const over = (name: string, args: unknown) => ({ call: bridge, args: { name: "mcp__eidnara__" + name, arguments: args } });
    if (outputs.length === 0) d = { call: review, args: { query: "select:mcp__eidnara__memory_find,mcp__eidnara__memory_read" } };
    else if (outputs.length === 1) d = over("memory_find", { query: askWord(userText), sources: ["memory"], limit: /BADLIMIT/.test(userText) ? 99 : 5 });
    else if (outputs.length === 2) {
      const p = pointer(outputs[1]);
      d = p ? over("memory_read", { source: "memory", key: p.key, revision: p.revision }) : { text: `FIND_GAVE_NO_POINTER bytes=${outputs[1].length}` };
    } else d = { text: `FINAL outputs=2 bytes=${outputs[1].length}+${outputs[2].length} (through the bridge; its review gave ${outputs[0].length} bytes)` };
  }
  log("chat", "/chat/completions", body, { decided: d, outputs: outputs.length, tools: tools.length });
  const id = "chatcmpl-" + seq;
  const usage = { prompt_tokens: 10, completion_tokens: 5, total_tokens: 15 };
  const message: any = d.call
    ? { role: "assistant", content: null, tool_calls: [{ index: 0, id: "call_" + seq, type: "function", function: { name: d.call.name, arguments: JSON.stringify(d.args) } }] }
    : { role: "assistant", content: d.text };
  const finish_reason = d.call ? "tool_calls" : "stop";
  const base = { id, created: Math.floor(Date.now() / 1000), model: body.model ?? "scripted" };
  if (!body.stream) return Response.json({ ...base, object: "chat.completion", choices: [{ index: 0, message, finish_reason }], usage });
  const chunks = [
    { ...base, object: "chat.completion.chunk", choices: [{ index: 0, delta: message, finish_reason: null }] },
    { ...base, object: "chat.completion.chunk", choices: [{ index: 0, delta: {}, finish_reason }], usage },
  ];
  return new Response(chunks.map((c) => `data: ${JSON.stringify(c)}\n\n`).join("") + "data: [DONE]\n\n", { headers: { "content-type": "text/event-stream" } });
}

Bun.serve({
  port,
  hostname: "127.0.0.1",
  idleTimeout: 60,
  async fetch(req) {
    const url = new URL(req.url);
    const path = url.pathname + url.search;
    let body: any = undefined;
    if (req.method === "POST") {
      const raw = await req.text();
      try { body = JSON.parse(raw); } catch { body = { raw }; }
    }
    if (req.method === "POST" && /\/responses$/.test(url.pathname)) return responses(body);
    if (req.method === "POST" && /generateContent|countTokens/i.test(url.pathname)) return gemini(path, body);
    if (req.method === "POST" && /\/v1\/messages/.test(url.pathname)) return anthropic(path, body);
    if (req.method === "POST" && /\/chat\/completions$/.test(url.pathname)) return chat(body);
    log("other", req.method + " " + path, body, { headers: Object.fromEntries([...req.headers].filter(([k]) => !/authorization|key/i.test(k))) });
    if (/\/models/.test(url.pathname)) return Response.json({ object: "list", data: [{ id: "scripted", object: "model" }], models: [] });
    return Response.json({});
  },
});
console.log("peer on " + port);
