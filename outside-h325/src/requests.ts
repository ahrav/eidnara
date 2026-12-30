// The shape and the ranges of each request, steps 1 and 2 of "How a request is checked", as this host reads them.
// A host "never writes ... a value out of its range", so what fails here is refused by the host itself.
import { type J, type Member, bytes, int, parse, text } from "./json.ts";

export const MAX_LINE = 16 * 1024 * 1024; // 16,777,216 bytes with the line feed
export const MAX_REVISION = 2 ** 53 - 1;
const NAME = /^[a-z0-9_]{1,64}$/;
type Obj = J & { t: "obj" };

export type Checked =
  | { ok: true; op: string; id: string; body: Obj; line: string }
  | { ok: false; id?: string };

/// The request id that a line yields: one object with one member, whose value is an object, the member names of both
/// text, and `request_id` once in the value, a string of 1 to 128 bytes.
export function yieldedId(root: J | undefined): string | undefined {
  if (root?.t !== "obj" || root.m.length !== 1 || root.m[0]!.kbad) return undefined;
  const body = root.m[0]!.v;
  if (body.t !== "obj" || body.m.some((m) => m.kbad)) return undefined;
  const ids = body.m.filter((m) => m.k === "request_id");
  return ids.length === 1 ? text(ids[0]!.v, 1, 128) : undefined;
}

/// No member twice at any depth, no `null`, and no string that is no text.
function clean(v: J): boolean {
  if (v.t === "null") return false;
  if (v.t === "str") return !v.bad;
  if (v.t === "arr") return v.a.every(clean);
  if (v.t !== "obj") return true;
  const seen = new Set<string>();
  for (const m of v.m) {
    if (m.kbad || seen.has(m.k) || !clean(m.v)) return false;
    seen.add(m.k);
  }
  return true;
}

/// The members of `o`, where it holds every one of `need`, none outside `need` and `may`.
function fields(o: Obj, need: string[], may: string[] = []): Map<string, J> | undefined {
  const got = new Map(o.m.map((m: Member) => [m.k, m.v] as const));
  if (need.some((n) => !got.has(n))) return undefined;
  for (const k of got.keys()) if (!need.includes(k) && !may.includes(k)) return undefined;
  return got;
}

function names(v: J | undefined, low = 1, high = 16): string[] | undefined {
  if (v?.t !== "arr" || v.a.length < low || v.a.length > high) return undefined;
  const out = v.a.map((e) => (e.t === "str" && !e.bad && NAME.test(e.s) ? e.s : undefined));
  if (out.includes(undefined) || new Set(out).size !== out.length) return undefined;
  return out as string[];
}

/// `directory` and `existing_project` as Bind and an entry of `reach` take them.
function mapping(f: Map<string, J>): boolean {
  const dir = f.get("directory"), stated = f.get("existing_project");
  if (dir !== undefined) {
    const d = text(dir, 1, 4096);
    if (d === undefined || !d.startsWith("/") || d.includes("\0")) return false;
  }
  if (stated !== undefined && stated.t !== "bool") return false;
  return !(stated?.t === "bool" && stated.b && dir === undefined);
}

function content(v: J | undefined): boolean {
  if (v?.t !== "obj") return false;
  const f = fields(v, ["category", "summary", "rationale"]);
  if (!f) return false;
  const c = text(f.get("category"), 1, 256), s = text(f.get("summary"), 1, 131072), r = text(f.get("rationale"), 0, 131072);
  return c !== undefined && s !== undefined && r !== undefined && bytes(c) + bytes(s) + bytes(r) <= 131072;
}

function pair(f: Map<string, J> | undefined): boolean {
  return !!f && text(f.get("key"), 1, 512) !== undefined && int(f.get("revision"), 0, MAX_REVISION) !== undefined;
}

const basics = (f: Map<string, J>, deadline: boolean): boolean =>
  text(f.get("request_id"), 1, 128) !== undefined &&
  text(f.get("handle"), 1, 128) !== undefined &&
  (!deadline || int(f.get("deadline_ms"), 1, 5000) !== undefined);

function bind(o: Obj): boolean {
  const f = fields(o, ["request_id", "versions", "workspace", "principal", "host_session", "sources", "operations"], ["directory", "existing_project"]);
  if (!f || text(f.get("request_id"), 1, 128) === undefined) return false;
  const v = f.get("versions");
  if (v?.t !== "arr" || v.a.length < 1 || v.a.length > 16) return false;
  const vs = v.a.map((e) => int(e, 1, 2 ** 32 - 1));
  if (vs.includes(undefined) || new Set(vs).size !== vs.length) return false;
  for (const k of ["workspace", "principal", "host_session"]) if (text(f.get(k), 1, 256) === undefined) return false;
  return !!names(f.get("sources")) && !!names(f.get("operations")) && mapping(f);
}

function find(o: Obj): boolean {
  const f = fields(o, ["request_id", "handle", "query", "sources", "limit", "deadline_ms"], ["candidates"]);
  if (!f || !basics(f, true) || text(f.get("query"), 0, 4096) === undefined) return false;
  const sources = names(f.get("sources"));
  if (!sources || int(f.get("limit"), 1, 32) === undefined) return false;
  const c = f.get("candidates");
  if (c === undefined) return true;
  if (c.t !== "arr" || c.a.length > 1024) return false;
  const seen = new Set<string>();
  for (const e of c.a) {
    const g = e.t === "obj" ? fields(e, ["source", "key", "revision", "fields"]) : undefined;
    const src = g && text(g.get("source"), 1, 64);
    if (!g || !src || !sources.includes(src) || !pair(g)) return false;
    const fl = g.get("fields");
    if (fl?.t !== "arr" || fl.a.length > 16 || fl.a.some((x) => x.t !== "str" || x.bad)) return false;
    if (fl.a.reduce((n, x) => n + bytes((x as { s: string }).s), 0) > 4096) return false;
    const at = src + "\0" + text(g.get("key"), 1, 512);
    if (seen.has(at)) return false;
    seen.add(at);
  }
  return true;
}

function read(o: Obj): boolean {
  const f = fields(o, ["request_id", "handle", "source", "key", "revision", "deadline_ms"]);
  return !!f && basics(f, true) && NAME.test(text(f.get("source"), 1, 64) ?? "") && pair(f);
}

function write(o: Obj): boolean {
  const f = fields(o, ["request_id", "handle", "source", "write_id", "deadline_ms"], ["put", "correct", "retire"]);
  if (!f || !basics(f, true) || !NAME.test(text(f.get("source"), 1, 64) ?? "") || text(f.get("write_id"), 1, 128) === undefined) return false;
  const forms = ["put", "correct", "retire"].filter((k) => f.has(k));
  if (forms.length !== 1) return false;
  const form = f.get(forms[0]!)!;
  if (form.t !== "obj") return false;
  if (forms[0] === "put") { const g = fields(form, ["content"]); return !!g && content(g.get("content")); }
  if (forms[0] === "retire") return pair(fields(form, ["key", "revision"]));
  const g = fields(form, ["key", "revision", "content"]);
  return pair(g) && content(g!.get("content"));
}

function reach(o: Obj): boolean {
  const f = fields(o, ["request_id", "handle", "sources"]);
  const list = f?.get("sources");
  if (!f || !basics(f, false) || list?.t !== "arr" || list.a.length < 1 || list.a.length > 16) return false;
  const seen = new Set<string>();
  for (const e of list.a) {
    const g = e.t === "obj" ? fields(e, ["source", "workspace"], ["directory", "existing_project"]) : undefined;
    const alias = g && text(g.get("source"), 1, 64);
    if (!g || !alias || !NAME.test(alias) || alias === "memory" || alias === "host_records" || seen.has(alias)) return false;
    if (text(g.get("workspace"), 1, 256) === undefined || !mapping(g)) return false;
    seen.add(alias);
  }
  return true;
}

function end(o: Obj): boolean {
  const f = fields(o, ["request_id", "handle"], ["source"]);
  if (!f || !basics(f, false)) return false;
  const s = f.get("source");
  return s === undefined || (NAME.test(text(s, 1, 64) ?? "") && !["memory", "host_records"].includes((s as { s: string }).s));
}

/// A `capture`: `offer` as the section on Capture gives it, and `work` with no member. The document of this release
/// names `result` with `work_id` and `output` or `outcome` and gives none of them a type or a bound, so this host,
/// which sends no line it cannot check, refuses a `result`.
function capture(o: Obj): boolean {
  const f = fields(o, ["request_id", "handle", "deadline_ms"], ["offer", "work", "result"]);
  if (!f || !basics(f, true)) return false;
  const forms = ["offer", "work", "result"].filter((k) => f.has(k));
  if (forms.length !== 1) return false;
  const form = f.get(forms[0]!)!;
  if (form.t !== "obj") return false;
  if (forms[0] === "work") return form.m.length === 0;
  if (forms[0] === "result") return false;
  const g = fields(form, ["parts"]);
  const parts = g?.get("parts");
  if (parts?.t !== "arr" || parts.a.length < 1 || parts.a.length > 32) return false;
  const ids = new Set<string>();
  let total = 0;
  for (const e of parts.a) {
    const h = e.t === "obj" ? fields(e, ["id", "by", "text"]) : undefined;
    const id = h && text(h.get("id"), 1, 128), by = h && text(h.get("by"), 1, 64), said = h && text(h.get("text"), 1, 65536);
    if (!h || id === undefined || said === undefined || !["user", "assistant", "tool"].includes(by ?? "") || ids.has(id)) return false;
    ids.add(id);
    total += bytes(said);
  }
  return total <= 65536;
}

const OPS: Record<string, (o: Obj) => boolean> = { bind, find, read, write, reach, end, capture };

/// Reads one request line as this host understands the contract: an operation it knows, in shape and in range.
export function check(line: string): Checked {
  const root = bytes(line) + 1 > MAX_LINE ? undefined : parse(line);
  const id = yieldedId(root);
  if (root?.t !== "obj" || root.m.length !== 1 || !clean(root)) return { ok: false, id };
  const { k: op, v: body } = root.m[0]!;
  if (body.t !== "obj" || !OPS[op]?.(body)) return { ok: false, id };
  return { ok: true, op, id: id!, body, line };
}
