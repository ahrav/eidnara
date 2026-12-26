// answers.ts: the answers of version 1 as values, their decoding from a line by the rules for a client
// ("Bind's answer", "Find's answer", "Read's answer", "Evolution"), and their lines as a provider writes them.
// Written from docs/portable-contract.md at contract-release-1.

import { type JNode, bytes, digits } from "./json";

export type Capability = { source: string; operations: string[]; candidates?: true };
export type Bound = {
  kind: "bound";
  version: number;
  handle: string;
  capabilities: Capability[];
  scope: { workspace: string; principal: string };
};
export type Refusal = { kind: "refusal"; refusal: string; versions?: number[] };
export type Label = "inferred" | "outdated" | "disputed";
export type Result = { source: string; key: string; revision: number; label?: Label };
export type Report =
  | { source: string; outcome: "complete"; freshness: string }
  | { source: string; outcome: "partial"; gap: string; freshness: string }
  | { source: string; outcome: "denied" | "unavailable" };
export type Found = { kind: "found"; results: Result[]; sources: Report[] };
export type Provenance = { source_kind: string; lineage: string; label?: Label; scope: string };
export type ReadAnswer =
  | {
      kind: "read";
      outcome: "content";
      revision: number;
      content: { category: string; summary: string; rationale: string };
      provenance: Provenance;
    }
  | { kind: "read"; outcome: "changed"; key: string; revision: number }
  | { kind: "read"; outcome: "missing" | "denied" | "unavailable" };
export type Answer = Bound | Refusal | Found | ReadAnswer;

const MAX_REVISION = 2n ** 53n - 1n;
const TEXT_FIELD = 524_288;

/** Thrown inside a decoder for a line the client discards. */
class Undecodable extends Error {}
const no = (): never => {
  throw new Undecodable();
};

/**
 * The defined members of an object the client reads. The line is undecodable where a member name is no text, a
 * defined member stands twice; every other member is passed over. A string that is no text is weighed where it is
 * read, by `str`, and by `walk` in a member the outcome does not carry.
 */
function members(n: JNode | undefined, defined: string[]): Map<string, JNode> {
  if (n === undefined || n.t !== "obj") return no();
  const out = new Map<string, JNode>();
  for (const m of n.members) {
    if (!m.nameText) no();
    if (!defined.includes(m.name)) continue;
    if (out.has(m.name)) no();
    out.set(m.name, m.value);
  }
  return out;
}
function str(n: JNode | undefined, min: number, max: number): string {
  if (n === undefined || n.t !== "str" || !n.text) return no();
  const b = bytes(n.v);
  return b >= min && b <= max ? n.v : no();
}
function int(n: JNode | undefined, max: bigint): number {
  const v = n === undefined ? undefined : digits(n);
  return v === undefined || v > max ? no() : Number(v);
}
function list(n: JNode | undefined): JNode[] {
  return n === undefined || n.t !== "arr" ? no() : n.items;
}
/** A present label: no string makes the line undecodable, and an unknown word reads as `disputed`. */
function label(n: JNode | undefined): Label | undefined {
  if (n === undefined) return undefined;
  if (n.t !== "str") return no();
  return n.v === "inferred" || n.v === "outdated" ? n.v : "disputed";
}

const TOP = {
  bind: ["request_id", "version", "handle", "capabilities", "scope"],
  find: ["request_id", "results", "sources"],
  read: ["request_id", "outcome", "revision", "key", "content", "provenance"],
};

/** The form the contract defines for a member: a string, another scalar, an object of defined members, or a list. */
type Shape = "string" | "scalar" | { members: Map<string, Shape> } | { entries: Shape };
const object = (o: Record<string, Shape>): Shape => ({ members: new Map(Object.entries(o)) });
const SHAPES: Record<"bind" | "find" | "read", Shape> = {
  bind: object({
    request_id: "string",
    version: "scalar",
    handle: "string",
    capabilities: { entries: object({ source: "string", operations: { entries: "string" }, candidates: "scalar" }) },
    scope: object({ workspace: "string", principal: "string" }),
  }),
  find: object({
    request_id: "string",
    results: { entries: object({ source: "string", key: "string", revision: "scalar", label: "string" }) },
    sources: { entries: object({ source: "string", outcome: "string", gap: "string", freshness: "string" }) },
  }),
  read: object({
    request_id: "string",
    outcome: "string",
    revision: "scalar",
    key: "string",
    content: object({ category: "string", summary: "string", rationale: "string" }),
    provenance: object({ source_kind: "string", lineage: "string", label: "string", scope: "string" }),
  }),
};

/**
 * The rules on a member that stands twice and on text, over every member the contract defines for the answer,
 * whether or not the line's outcome carries it: a defined member twice in its object, a member name that is no
 * text in an object the client reads, and a defined string that is no text make the line undecodable. A value
 * of another JSON type than its member's is no value of its field, whatever it holds, and is passed over, as the
 * value of an unknown member is.
 */
function walk(n: JNode, shape: Shape) {
  if (shape === "scalar") return;
  if (shape === "string") {
    if (n.t === "str" && !n.text) no();
    return;
  }
  if ("entries" in shape) {
    if (n.t === "arr") for (const it of n.items) walk(it, shape.entries);
    return;
  }
  if (n.t !== "obj") return;
  const seen = new Set<string>();
  for (const m of n.members) {
    if (!m.nameText) no();
    const inner = shape.members.get(m.name);
    if (inner === undefined) continue;
    if (seen.has(m.name)) no();
    seen.add(m.name);
    walk(m.value, inner);
  }
}

/** What every answer line shows before its operation is known: its request id, and whether it is a refusal. */
export function head(root: JNode): { request_id?: string; refusal?: Refusal } | undefined {
  try {
    const m = members(root, ["request_id", "refusal"]);
    const id = m.get("request_id");
    const word = m.get("refusal");
    if (id !== undefined && (id.t !== "str" || !id.text)) no();
    if (word !== undefined && (word.t !== "str" || !word.text)) no();
    if (id === undefined && word === undefined) no();
    const out: { request_id?: string; refusal?: Refusal } = {};
    if (id !== undefined) out.request_id = (id as { v: string }).v;
    if (word !== undefined) {
      out.refusal = { kind: "refusal", refusal: (word as { v: string }).v };
      // on a refusal, `versions` is the third defined member; on any other line it is an unknown one
      const served = versions(members(root, ["versions"]).get("versions"));
      if (served !== undefined) out.refusal.versions = served;
    }
    return out;
  } catch (e) {
    if (e instanceof Undecodable) return undefined;
    throw e;
  }
}

/** The served versions of a refusal; a value that does not decode reads as absent, and no single entry is dropped. */
function versions(n: JNode | undefined): number[] | undefined {
  if (n === undefined || n.t !== "arr" || n.items.length < 1 || n.items.length > 16) return undefined;
  const out: number[] = [];
  for (const it of n.items) {
    const v = digits(it);
    if (v === undefined || v >= 2n ** 32n) return undefined;
    out.push(Number(v));
  }
  return out;
}

function bound(root: JNode): Bound {
  const m = members(root, TOP.bind);
  const capabilities: Capability[] = [];
  for (const e of list(m.get("capabilities"))) {
    // an entry that is no object, lacks a member, or holds a defined member of another type is dropped
    if (e.t !== "obj") continue;
    const c = members(e, ["source", "operations", "candidates"]);
    const source = c.get("source");
    const operations = c.get("operations");
    const candidates = c.get("candidates");
    if (source?.t !== "str" || operations?.t !== "arr") continue;
    if (candidates !== undefined && candidates.t !== "bool") continue;
    const words: string[] = [];
    for (const w of operations.items) {
      if (w.t !== "str") continue; // dropped as an unknown word is
      if (!w.text) no();
      if (w.v === "find" || w.v === "read") words.push(w.v); // an unknown word is one the build does not serve: dropped
    }
    const cap: Capability = { source: source.v, operations: words };
    if (candidates?.t === "bool" && candidates.v) cap.candidates = true;
    capabilities.push(cap);
  }
  const scope = members(m.get("scope"), ["workspace", "principal"]);
  return {
    kind: "bound",
    version: int(m.get("version"), 2n ** 32n - 1n),
    handle: str(m.get("handle"), 1, 128),
    capabilities,
    scope: { workspace: str(scope.get("workspace"), 1, 256), principal: str(scope.get("principal"), 1, 256) },
  };
}

function found(root: JNode): Found {
  const m = members(root, TOP.find);
  const results = list(m.get("results")).map((e): Result => {
    const r = members(e, ["source", "key", "revision", "label"]);
    const out: Result = {
      source: str(r.get("source"), 1, 64),
      key: str(r.get("key"), 1, 512),
      revision: int(r.get("revision"), MAX_REVISION),
    };
    const l = label(r.get("label"));
    if (l !== undefined) out.label = l;
    return out;
  });
  const sources = list(m.get("sources")).map((e): Report => {
    const r = members(e, ["source", "outcome", "gap", "freshness"]);
    const source = str(r.get("source"), 1, 64);
    const outcome = r.get("outcome") ?? no();
    const word = outcome.t === "str" ? outcome.v : "unavailable"; // an outcome that is no string
    const want = (name: string): string => {
      const v = r.get(name);
      return v === undefined || v.t !== "str" ? no() : v.v; // required with its outcome, and a string
    };
    // an unknown freshness reads as not current, as `stale`; an unknown gap word is kept: the coverage is partial
    const fresh = (): string => (want("freshness") === "current" ? "current" : "stale");
    if (word === "complete") return { source, outcome: "complete", freshness: fresh() };
    if (word === "partial") return { source, outcome: "partial", gap: want("gap"), freshness: fresh() };
    if (word === "denied") return { source, outcome: "denied" };
    return { source, outcome: "unavailable" }; // `unavailable`, and every word this client does not know
  });
  return { kind: "found", results, sources };
}

function read(root: JNode): ReadAnswer {
  const m = members(root, TOP.read);
  const outcome = m.get("outcome") ?? no();
  const word = outcome.t === "str" ? outcome.v : "unavailable";
  if (word === "content") {
    const c = members(m.get("content"), ["category", "summary", "rationale"]);
    const p = members(m.get("provenance"), ["source_kind", "lineage", "label", "scope"]);
    const provenance: Provenance = {
      source_kind: str(p.get("source_kind"), 0, 4096),
      lineage: str(p.get("lineage"), 0, 4096),
      scope: str(p.get("scope"), 0, 4096),
    };
    const l = label(p.get("label"));
    if (l !== undefined) provenance.label = l;
    return {
      kind: "read",
      outcome: "content",
      revision: int(m.get("revision"), MAX_REVISION),
      content: {
        category: str(c.get("category"), 0, TEXT_FIELD),
        summary: str(c.get("summary"), 0, TEXT_FIELD),
        rationale: str(c.get("rationale"), 0, TEXT_FIELD),
      },
      provenance,
    };
  }
  if (word === "changed") {
    return { kind: "read", outcome: "changed", key: str(m.get("key"), 1, 512), revision: int(m.get("revision"), MAX_REVISION) };
  }
  if (word === "missing" || word === "denied") return { kind: "read", outcome: word };
  return { kind: "read", outcome: "unavailable" };
}

/** The answer a line with no `refusal` holds for a pending request of `op`, or undefined where it is undecodable. */
export function decode(op: "bind" | "find" | "read", root: JNode): Bound | Found | ReadAnswer | undefined {
  try {
    walk(root, SHAPES[op]);
    return op === "bind" ? bound(root) : op === "find" ? found(root) : read(root);
  } catch (e) {
    if (e instanceof Undecodable) return undefined;
    throw e;
  }
}

/** The line of an answer as a provider writes it, without its line feed. */
export function encode(request_id: string | undefined, a: Answer): string {
  const id = request_id === undefined ? {} : { request_id };
  if (a.kind === "refusal") {
    return JSON.stringify({ ...id, refusal: a.refusal, ...(a.versions === undefined ? {} : { versions: a.versions }) });
  }
  if (a.kind === "bound") {
    return JSON.stringify({ ...id, version: a.version, handle: a.handle, capabilities: a.capabilities, scope: a.scope });
  }
  if (a.kind === "found") return JSON.stringify({ ...id, results: a.results, sources: a.sources });
  const { kind: _kind, ...rest } = a;
  return JSON.stringify({ ...id, ...rest });
}
