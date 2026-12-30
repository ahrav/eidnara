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

/// The defined members of `o`, each at most once and under a name that is text. `undefined`, an undecodable line,
/// where one stands twice or where one that the contract defines as a string is a string that is no text. A string
/// in the place of a member of `others`, which the contract defines as another type, "is no value of its field,
/// whatever the string holds", and is left to the reader of that member.
function members(o: Obj, defined: string[], others: string[] = []): Map<string, J> | undefined {
  const got = new Map<string, J>();
  for (const m of o.m) {
    if (m.kbad) return undefined;
    if (!defined.includes(m.k)) continue;
    if (got.has(m.k)) return undefined;
    if (m.v.t === "str" && m.v.bad && !others.includes(m.k)) return undefined;
    got.set(m.k, m.v);
  }
  return got;
}

export function peek(line: string): Peeked | undefined {
  const root = parse(line);
  if (root?.t !== "obj") return undefined;
  const f = members(root, ["request_id", "refusal", "versions"], ["versions"]);
  if (!f) return undefined;
  const idv = f.get("request_id");
  const id = idv === undefined ? undefined : text(idv, 1, 128);
  if (idv !== undefined && id === undefined) return undefined;
  const r = f.get("refusal");
  if (r === undefined) return id === undefined ? undefined : { root, id };
  if (r.t !== "str") return undefined;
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
  const f = members(e, ["source", "operations", "candidates", "retention"], ["operations", "candidates"]);
  if (!f) return false;
  const source = text(f.get("source"), 1, 64);
  const ops = f.get("operations");
  if (ops?.t === "arr" && ops.a.some((w) => w.t === "str" && w.bad)) return false;
  if (!source || !NAME.test(source) || ops?.t !== "arr") return undefined;
  const out: Capability = { source, operations: ops.a.flatMap((w) => (w.t === "str" && OPERATIONS.includes(w.s) ? [w.s] : [])) };
  const c = f.get("candidates");
  if (c !== undefined) { if (c.t !== "bool") return undefined; if (c.b) out.candidates = true; }
  if (version === 2) {
    const r = f.get("retention");
    if (r !== undefined && r.t !== "str") return undefined;
    if (r !== undefined) out.retention = ["durable", "reference", "transient"].includes(r.s) ? r.s : "durable"; // absent reads as durable where it is used
  }
  return out;
}

export function bound(root: Obj, id: string): Bound | undefined {
  const f = members(root, ["request_id", "version", "handle", "capabilities", "unsupported", "scope"], ["version", "capabilities", "unsupported", "scope"]);
  // Any version a refusal could name decodes; the client rules, not the decoding, turn down one that was not offered.
  const version = f && int(f.get("version"), 0, 2 ** 32 - 1);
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
  if (version === 2 && un?.t === "arr") {
    const list: { operation: string; reason: string }[] = [];
    for (const e of un.a) {
      if (e.t !== "obj") continue;
      const g = members(e, ["operation", "reason"]);
      if (!g) return undefined; // a member twice or no text inside an entry that would be dropped
      const operation = text(g.get("operation"), 1, 64), reason = text(g.get("reason"), 1, 64);
      if (operation && reason) list.push({ operation, reason });
    }
    if (list.length) out.unsupported = list;
  }
  return out;
}

/// An outcome word: `undefined`, an undecodable line, where the answer lacks the member, which it needs; the
/// fallback where the value is no string or an unknown word ("an `outcome` that is not a string reads as an unknown
/// outcome does"). A string that is no text never comes here: `members` has refused its line.
const outcomeOf = (v: J | undefined, known: string[], fallback: string): string | undefined =>
  v === undefined ? undefined : v.t === "str" && known.includes(v.s) ? v.s : fallback;

/// A word that its outcome carries and that has no fallback for a value that is no string: `undefined` where it is
/// absent or no string, and else the word as it stands, the empty word among them.
const carried = (v: J | undefined): string | undefined => (v?.t === "str" ? v.s : undefined);

/// The label as Find and Read give it: `null` where absent, a known word, `disputed` for an unknown one, and
/// `false`, an undecodable line, for a value that is no string.
function label(v: J | undefined): string | null | false {
  if (v === undefined) return null;
  return v.t !== "str" ? false : LABELS.includes(v.s) ? v.s : "disputed";
}

/// `author` and `applies_to` of a provenance under version 2; `false` where the line is undecodable.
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
  const f = members(root, ["request_id", "results", "sources"], ["results", "sources"]);
  const rs = f?.get("results"), ss = f?.get("sources");
  if (!f || rs?.t !== "arr" || ss?.t !== "arr") return undefined;
  const results: Result[] = [];
  for (const e of rs.a) {
    const g = e.t === "obj" ? members(e, ["source", "key", "revision", "label", "provenance"], ["revision", "provenance"]) : undefined;
    const source = g && text(g.get("source"), 1, 64), key = g && text(g.get("key"), 1, 512), revision = g && int(g.get("revision"), 0, MAX_REVISION);
    const lab = g ? label(g.get("label")) : false;
    if (!g || source === undefined || key === undefined || revision === undefined || lab === false) return undefined;
    const r: Result = { source, key, revision };
    if (lab) r.label = lab;
    const p = g.get("provenance");
    if (asked.version >= 2 && p !== undefined) {
      const h = p.t === "obj" ? members(p, ["scope", "author", "applies_to"]) : undefined;
      const scope = h && carried(h.get("scope"));
      if (!h || scope === undefined) return undefined;
      r.provenance = { scope };
      if (!attribution(h, r.provenance)) return undefined;
    }
    results.push(r);
  }
  const sources: Report[] = [];
  for (const e of ss.a) {
    const g = e.t === "obj" ? members(e, ["source", "outcome", "gap", "freshness"]) : undefined;
    const source = g && text(g.get("source"), 1, 64);
    const outcome = g && outcomeOf(g.get("outcome"), ["complete", "partial", "denied", "unavailable"], "unavailable");
    if (!g || source === undefined || outcome === undefined) return undefined;
    const r: Report = { source, outcome };
    if (outcome === "partial") { const w = carried(g.get("gap")); if (w === undefined) return undefined; r.gap = w; }
    if (outcome === "partial" || outcome === "complete") {
      const w = carried(g.get("freshness"));
      if (w === undefined) return undefined;
      r.freshness = w === "current" ? "current" : "stale";
    }
    // The fit of the client rules: no result under a source that reports the word itself, not its fallback.
    const said = carried(g.get("outcome"));
    if ((said === "denied" || said === "unavailable") && results.some((x) => x.source === source)) return undefined;
    sources.push(r);
  }
  const pairs = new Set(results.map((x) => x.source + "\0" + x.key));
  const fits = results.length <= asked.limit && pairs.size === results.length &&
    sources.length === asked.sources.length && sources.every((r, n) => r.source === asked.sources[n]) &&
    results.every((x) => asked.sources.includes(x.source));
  return fits ? { request_id: id, results, sources } : undefined;
}

export function readAnswer(root: Obj, id: string, asked: { key: string; revision: number; version: number }): ReadAnswer | undefined {
  const f = members(root, ["request_id", "outcome", "key", "revision", "content", "provenance"], ["revision", "content", "provenance"]);
  const outcome = f && outcomeOf(f.get("outcome"), ["content", "changed", "missing", "denied", "unavailable"], "unavailable");
  if (!f || outcome === undefined) return undefined;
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
  const [category, summary, rationale] = ["category", "summary", "rationale"].map((k) => text(cf.get(k), 0, 524288));
  const source_kind = text(pf.get("source_kind"), 0, 4096), lineage = text(pf.get("lineage"), 0, 4096);
  const scope = carried(pf.get("scope")), lab = label(pf.get("label"));
  if (category === undefined || summary === undefined || rationale === undefined || source_kind === undefined || lineage === undefined || scope === undefined || lab === false) return undefined;
  const provenance: Provenance = { source_kind, lineage, scope };
  if (lab) provenance.label = lab;
  if (asked.version >= 2 && !attribution(pf, provenance)) return undefined;
  return { ...out, revision: asked.revision, content: { category: category!, summary: summary!, rationale: rationale! }, provenance };
}

export type WriteAsked = { form: "put" | "correct" | "retire"; key?: string; revision?: number };

export function written(root: Obj, id: string, asked: WriteAsked): Outcome | undefined {
  const f = members(root, ["request_id", "outcome", "key", "revision"], ["revision"]);
  const outcome = f && outcomeOf(f.get("outcome"), ["written", "changed", "missing", "denied", "unavailable"], "unavailable");
  if (!f || outcome === undefined) return undefined;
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
  const outcome = f && outcomeOf(f.get("outcome"), words, "unknown");
  return f && outcome !== undefined ? { request_id: id, outcome } : undefined;
}

const CAPTURE_WORDS: Record<string, string[]> = { offer: ["accepted"], work: ["idle", "work"], result: ["taken", "expired"] };

/// The answer of a `capture`: a word that the section on Capture gives for the request's form, or one that reads as
/// `unavailable`; a known word of another form does not fit and is discarded.
export function captured(root: Obj, id: string, form: string): Outcome | undefined {
  const f = members(root, ["request_id", "outcome"]);
  const all = [...Object.values(CAPTURE_WORDS).flat(), "denied", "unavailable"];
  const outcome = f && outcomeOf(f.get("outcome"), all, "unavailable");
  if (!f || outcome === undefined) return undefined;
  return [...(CAPTURE_WORDS[form] ?? []), "denied", "unavailable"].includes(outcome) ? { request_id: id, outcome } : undefined;
}
