// How this host reads an answer line: "Bind's answer", "Find's answer", "Read's answer", "Write's answer",
// "Reach", "End", "Client rules" and "Evolution" of docs/portable-contract.md. `undefined` is an undecodable line.
import { type J, int, parse, text } from "./json.ts";

type Obj = J & { t: "obj" };
const MAX_REVISION = 2 ** 53 - 1;
const NAME = /^[a-z0-9_]{1,64}$/;
const OPERATIONS = ["find", "read", "reach", "end", "write", "capture", "select", "summarize", "edit"];
const LABELS = ["inferred", "outdated", "disputed"];

export type Capability = { source: string; operations: string[]; candidates?: boolean; retention?: string };
export type Provenance = { source_kind?: string; lineage?: string; label?: string; scope: string; author?: string; applies_to?: string };
export type Result = { source: string; key: string; revision: number; label?: string; provenance?: Provenance };
export type Report = { source: string; outcome: string; gap?: string; freshness?: string };
export type Refused = { request_id?: string; refusal: string; versions?: number[] };
export type Bound = { request_id: string; version: number; handle: string; capabilities: Capability[]; unsupported?: { operation: string; reason: string }[]; scope: { workspace: string; principal: string } };
export type Found = { request_id: string; results: Result[]; sources: Report[] };
export type ReadAnswer = { request_id: string; outcome: string; key?: string; revision?: number; content?: { category: string; summary: string; rationale: string }; provenance?: Provenance };
export type Outcome = { request_id: string; outcome: string; key?: string; revision?: number };

/// What a line gives before its request is known: the parsed object, its request id and whether it is a refusal.
export type Peeked = { root: Obj; id?: string; refused?: Refused };

/// The defined members of `o`, each at most once and under a name that is text; `undefined` where one stands twice.
function members(o: Obj, defined: string[]): Map<string, J> | undefined {
  const got = new Map<string, J>();
  for (const m of o.m) {
    if (m.kbad) return undefined;
    if (!defined.includes(m.k)) continue;
    if (got.has(m.k)) return undefined;
    if (m.v.t === "str" && m.v.bad) return undefined; // a defined string that is no text
    got.set(m.k, m.v);
  }
  return got;
}

export function peek(line: string): Peeked | undefined {
  const root = parse(line);
  if (root?.t !== "obj") return undefined;
  const f = members(root, ["request_id", "refusal", "versions"]);
  if (!f) return undefined;
  const idv = f.get("request_id");
  const id = idv === undefined ? undefined : text(idv, 1, 128);
  if (idv !== undefined && id === undefined) return undefined;
  const r = f.get("refusal");
  if (r === undefined) return id === undefined ? undefined : { root, id };
  if (r.t !== "str" || r.bad) return undefined;
  const refused: Refused = { refusal: r.s };
  if (id !== undefined) refused.request_id = id;
  const v = f.get("versions");
  if (v?.t === "arr" && v.a.length >= 1 && v.a.length <= 16) {
    const vs = v.a.map((e) => int(e, 0, 2 ** 32 - 1));
    if (!vs.includes(undefined)) refused.versions = vs as number[];
  }
  return { root, id, refused };
}

/// A capability, `undefined` for an entry that the client drops, and `false` where the entry makes the whole line
/// undecodable: "The rules on a member that appears twice and on text hold inside such an entry too."
function capability(e: J, version: number): Capability | undefined | false {
  if (e.t !== "obj") return undefined;
  const f = members(e, ["source", "operations", "candidates", "retention"]);
  if (!f) return false;
  const source = text(f.get("source"), 1, 64);
  const ops = f.get("operations");
  if (ops?.t === "arr" && ops.a.some((w) => w.t === "str" && w.bad)) return false;
  if (!source || !NAME.test(source) || ops?.t !== "arr") return undefined;
  const out: Capability = { source, operations: ops.a.flatMap((w) => (w.t === "str" && OPERATIONS.includes(w.s) ? [w.s] : [])) };
  const c = f.get("candidates");
  if (c !== undefined) { if (c.t !== "bool") return undefined; if (c.b) out.candidates = true; }
  if (version >= 2) {
    const r = f.get("retention");
    if (r !== undefined && r.t !== "str") return undefined;
    if (r !== undefined) out.retention = ["durable", "reference", "transient"].includes(r.s) ? r.s : "durable"; // absent reads as durable where it is used
  }
  return out;
}

export function bound(root: Obj, id: string): Bound | undefined {
  const f = members(root, ["request_id", "version", "handle", "capabilities", "unsupported", "scope"]);
  const version = f && int(f.get("version"), 1, 2 ** 32 - 1);
  const handle = f && text(f.get("handle"), 1, 128);
  const caps = f?.get("capabilities"), scope = f?.get("scope");
  if (!f || version === undefined || handle === undefined || caps?.t !== "arr" || scope?.t !== "obj") return undefined;
  const s = members(scope, ["workspace", "principal"]);
  const workspace = s && text(s.get("workspace"), 1, 256), principal = s && text(s.get("principal"), 1, 256);
  if (workspace === undefined || principal === undefined) return undefined;
  const read = caps.a.map((e) => capability(e, version));
  if (read.includes(false)) return undefined;
  const out: Bound = { request_id: id, version, handle, capabilities: read.flatMap((c) => c || []), scope: { workspace, principal } };
  const un = f.get("unsupported");
  if (version >= 2 && un?.t === "arr") {
    const list = un.a.flatMap((e) => {
      const g = e.t === "obj" ? members(e, ["operation", "reason"]) : undefined;
      const operation = g && text(g.get("operation"), 1, 64), reason = g && text(g.get("reason"), 1, 64);
      return operation && reason ? [{ operation, reason }] : [];
    });
    if (list.length) out.unsupported = list;
  }
  return out;
}

/// A word: a string that is text. `null` where the member is absent, `undefined` where it is no word.
const word = (v: J | undefined): string | null | undefined => (v === undefined ? null : v.t === "str" && !v.bad ? v.s : undefined);

/// The label as Find and Read give it: absent, a known word, or `disputed` for an unknown one; `false` for no string.
function label(v: J | undefined): string | null | false {
  const w = word(v);
  return w === undefined ? false : w === null ? null : LABELS.includes(w) ? w : "disputed";
}

/// `scope`, `author` and `applies_to` of a provenance under version 2; `false` where the line is undecodable.
function attribution(f: Map<string, J>, into: Provenance): boolean {
  for (const k of ["author", "applies_to"] as const) {
    const v = f.get(k);
    if (v === undefined) continue;
    const s = text(v, 1, 256);
    if (s === undefined) return false;
    into[k] = s;
  }
  return true;
}

export type FindAsked = { sources: string[]; limit: number; version: number };

export function found(root: Obj, id: string, asked: FindAsked): Found | undefined {
  const f = members(root, ["request_id", "results", "sources"]);
  const rs = f?.get("results"), ss = f?.get("sources");
  if (!f || rs?.t !== "arr" || ss?.t !== "arr") return undefined;
  const results: Result[] = [];
  for (const e of rs.a) {
    const g = e.t === "obj" ? members(e, ["source", "key", "revision", "label", "provenance"]) : undefined;
    const source = g && text(g.get("source"), 1, 64), key = g && text(g.get("key"), 1, 512), revision = g && int(g.get("revision"), 0, MAX_REVISION);
    const lab = g ? label(g.get("label")) : false;
    if (!g || source === undefined || key === undefined || revision === undefined || lab === false) return undefined;
    const r: Result = { source, key, revision };
    if (lab) r.label = lab;
    const p = g.get("provenance");
    if (asked.version >= 2 && p !== undefined) {
      const h = p.t === "obj" ? members(p, ["scope", "author", "applies_to"]) : undefined;
      const scope = h && word(h.get("scope"));
      if (!h || !scope) return undefined;
      r.provenance = { scope };
      if (!attribution(h, r.provenance)) return undefined;
    }
    results.push(r);
  }
  const sources: Report[] = [];
  for (const e of ss.a) {
    const g = e.t === "obj" ? members(e, ["source", "outcome", "gap", "freshness"]) : undefined;
    const source = g && text(g.get("source"), 1, 64);
    if (!g || source === undefined) return undefined;
    const o = word(g.get("outcome"));
    const outcome = o && ["complete", "partial", "denied", "unavailable"].includes(o) ? o : "unavailable";
    const r: Report = { source, outcome };
    if (outcome === "partial") { const w = word(g.get("gap")); if (!w) return undefined; r.gap = w; }
    if (outcome === "partial" || outcome === "complete") {
      const w = word(g.get("freshness"));
      if (!w) return undefined;
      r.freshness = w === "current" ? "current" : "stale";
    }
    // The fit of the client rules: a result under a source that reports the word itself, not its fallback.
    if ((o === "denied" || o === "unavailable") && results.some((x) => x.source === source)) return undefined;
    sources.push(r);
  }
  const pairs = new Set(results.map((x) => x.source + "\0" + x.key));
  const fits = results.length <= asked.limit && pairs.size === results.length &&
    sources.length === asked.sources.length && sources.every((r, n) => r.source === asked.sources[n]) &&
    results.every((x) => asked.sources.includes(x.source));
  return fits ? { request_id: id, results, sources } : undefined;
}

export function readAnswer(root: Obj, id: string, asked: { key: string; revision: number; version: number }): ReadAnswer | undefined {
  const f = members(root, ["request_id", "outcome", "key", "revision", "content", "provenance"]);
  if (!f) return undefined;
  const o = word(f.get("outcome"));
  const outcome = o && ["content", "changed", "missing", "denied", "unavailable"].includes(o) ? o : "unavailable";
  const out: ReadAnswer = { request_id: id, outcome };
  // A member of another outcome is not weighed, but the rules on a member twice and on text hold inside its object.
  const c = f.get("content"), p = f.get("provenance");
  const cf = c?.t === "obj" ? members(c, ["category", "summary", "rationale"]) : undefined;
  const pf = p?.t === "obj" ? members(p, ["source_kind", "lineage", "label", "scope", "author", "applies_to"]) : undefined;
  if ((c?.t === "obj" && !cf) || (p?.t === "obj" && !pf)) return undefined;
  if (outcome === "changed") {
    const key = text(f.get("key"), 1, 512), revision = int(f.get("revision"), 0, MAX_REVISION);
    if (key === undefined || revision === undefined || (key === asked.key && revision === asked.revision)) return undefined;
    return { ...out, key, revision };
  }
  if (outcome !== "content") return out;
  if (int(f.get("revision"), 0, MAX_REVISION) !== asked.revision || !cf || !pf) return undefined;
  const [category, summary, rationale] = ["category", "summary", "rationale"].map((k) => cf && text(cf.get(k), 0, 524288));
  const source_kind = pf && text(pf.get("source_kind"), 0, 4096), lineage = pf && text(pf.get("lineage"), 0, 4096);
  const scope = pf && word(pf.get("scope")), lab = pf ? label(pf.get("label")) : false;
  if (category === undefined || summary === undefined || rationale === undefined || source_kind === undefined || lineage === undefined || !scope || lab === false) return undefined;
  const provenance: Provenance = { source_kind, lineage, scope };
  if (lab) provenance.label = lab;
  if (asked.version >= 2 && !attribution(pf!, provenance)) return undefined;
  return { ...out, revision: asked.revision, content: { category: category!, summary: summary!, rationale: rationale! }, provenance };
}

export type WriteAsked = { form: "put" | "correct" | "retire"; key?: string; revision?: number };

export function written(root: Obj, id: string, asked: WriteAsked): Outcome | undefined {
  const f = members(root, ["request_id", "outcome", "key", "revision"]);
  if (!f) return undefined;
  const o = word(f.get("outcome"));
  const outcome = o && ["written", "changed", "missing", "denied", "unavailable"].includes(o) ? o : "unavailable";
  if (outcome !== "written" && outcome !== "changed") return outcome === "missing" && asked.form === "put" ? undefined : { request_id: id, outcome };
  const key = text(f.get("key"), 1, 512), revision = int(f.get("revision"), 0, MAX_REVISION);
  if (key === undefined || revision === undefined) return undefined;
  const same = key === asked.key && revision === asked.revision;
  if (outcome === "changed" ? asked.form === "put" || same : (asked.form === "correct" && (key !== asked.key || same)) || (asked.form === "retire" && !same)) return undefined;
  return { request_id: id, outcome, key, revision };
}

/// The answer of a `reach` or an `end`: its word where the client knows it, and else `unknown`.
export function plain(root: Obj, id: string, words: string[]): Outcome | undefined {
  const f = members(root, ["request_id", "outcome"]);
  const o = f && word(f.get("outcome"));
  return f ? { request_id: id, outcome: o && words.includes(o) ? o : "unknown" } : undefined;
}
