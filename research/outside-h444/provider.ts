#!/usr/bin/env bun
// A second provider of the portable contract: a script over a file of records.
// Written by outside seat h269 from docs/portable-contract.md alone (no line of the product's code).
// Outside seat h444 added the source `host_references` on 31 December, from the sentences that #2544 landed in
// docs/portable-contract.md and from the ten case files `reference-*.json`, with no line of the scripted provider
// read: the marks `h444` below. Its variants (SECOND_MUT) are providers that keep or serve what the documents rule out.
// usage: provider.ts open <dir> | seed <dir> <statement-json> | state <dir> <state-json> | gateway <dir> [--scan-bound N]
import { readFileSync, writeFileSync, renameSync, existsSync, mkdirSync, realpathSync, statSync, lstatSync, writeSync } from "node:fs";
import { randomBytes } from "node:crypto";
import { homedir } from "node:os";
import * as path from "node:path";

type Rev = { revision: number; category: string; summary: string; rationale: string; author?: string };
type Rec = { key: string; identity: string; revs: Rev[]; source_kind: string; lineage: string; own?: string; retired: boolean; hidden: boolean; caution?: string; seq: number };
type Wrote = { form: string; pair: string; content: string; key: string; revision: number };
// h444: what is kept of a pointer. Standing: the workspace identity, the principal, the key, the revision, the order and
// the fields. Behind a retire: the workspace identity, the principal, the key and the order, and nothing else.
type Ref = { identity: string; principal: string; key: string; order: number; revision?: number; fields?: string[]; retired: boolean; seq: number; kept?: any };
type Store = { up: boolean; seq: number; workspaces: Record<string, { directory?: string; existing_project: boolean }>; records: Rec[]; writes: Record<string, Wrote>; behind?: Record<string, Rec[]>; refs: Record<string, Ref> };
const EXTRA = process.env.SECOND_EXTRA === "1"; // list the conformance crate's two sources, `cautioned` and `derived`

const MAX_REV = 2 ** 53 - 1;
const WORDS = process.env.SECOND_WORDS === "1"; // list capture/select/summarize/edit for memory
const M = new Set((process.env.SECOND_MUT ?? "").split(",").filter(Boolean)); // variants: other readings of a sentence, and planted departures
const has = (m: string) => M.has(m);
const file = (dir: string) => path.join(dir, "records.json");
const load = (dir: string): Store => { const s = JSON.parse(readFileSync(file(dir), "utf8")); s.refs ??= {}; return s; };
const save = (dir: string, s: Store) => { writeFileSync(file(dir) + ".tmp", JSON.stringify(s)); renameSync(file(dir) + ".tmp", file(dir)); };

const enc = new TextEncoder();
const bytes = (s: string) => enc.encode(s).length;
const isObj = (v: any) => v !== null && typeof v === "object" && !Array.isArray(v);
const isStr = (v: any, lo: number, hi: number) => typeof v === "string" && bytes(v) >= lo && bytes(v) <= hi;
const isInt = (v: any, lo: number, hi: number) => typeof v === "number" && Number.isInteger(v) && v >= lo && v <= hi;
const isName = (v: any) => typeof v === "string" && /^[a-z0-9_]{1,64}$/.test(v);
const distinct = (l: any[]) => new Set(l).size === l.length;
const names = (l: any) => Array.isArray(l) && l.length >= 1 && l.length <= 16 && l.every(isName) && distinct(l);
const only = (o: any, required: string[], optional: string[] = []) =>
  isObj(o) && required.every((k) => k in o) && Object.keys(o).every((k) => required.includes(k) || optional.includes(k));
const isDir = (v: any) => isStr(v, 1, 4096) && v.startsWith("/") && !v.includes("\0");
const where = (o: any) => (o.directory === undefined || isDir(o.directory)) && (o.existing_project === undefined || typeof o.existing_project === "boolean") && !(o.existing_project === true && o.directory === undefined);

// Bind's algorithm: fold `.` and `..` out of the spelling, resolve the real path once, take the nearest directory at or
// above it that holds `.git`, or the real path itself; the home directory is no project.
function fold(p: string): string {
  const parts: string[] = [];
  for (const c of p.split("/")) { if (c === "" || c === ".") continue; if (c === "..") parts.pop(); else parts.push(c); }
  return "/" + parts.join("/");
}
function projectRoot(directory: string): string | null {
  let real: string;
  try { real = realpathSync(has("nofold") ? directory : fold(directory)); if (!statSync(real).isDirectory()) return null; } catch { return null; }
  let root = real;
  for (let d = real; ; d = path.dirname(d)) { if (!has("nogit") && existsSync(path.join(d, ".git"))) { root = d; break; } if (path.dirname(d) === d) break; }
  let home: string | null = null;
  try { home = realpathSync(process.env.HOME || homedir()); } catch {}
  if (!has("nohome") && home !== null && (real === home || root === home)) return null;
  return root;
}
function identityOf(workspace: string, directory: string | undefined, existing: boolean | undefined): { id?: string; refusal?: string } {
  if (existing === true) { const root = projectRoot(directory!); return root === null ? { refusal: "directory_unresolved" } : { id: "project:" + root }; }
  let reserved = true; try { lstatSync("/proc/eidnara-workspace"); } catch { reserved = false; }
  return reserved ? { refusal: "reserved_path_present" } : { id: "workspace:" + workspace };
}

// The expiry rule of Find.
const EXPIRY_LABELS = ["Trigger", "Rejected strategy", "Rejection reason", "Safer alternative", "Preconditions", "Attempted approach", "Observed failure", "Root cause", "Recovery", "Non-applicable when", "Expires at"];
function expired(category: string, summary: string, now: number): boolean {
  if (category !== "REJECTED_APPROACH") return false;
  const seen = new Map<string, string>();
  for (let line of summary.split("\n")) {
    if (line.endsWith("\r")) line = line.slice(0, -1);
    if (line.trim() === "") continue;
    const colon = line.indexOf(":");
    if (colon < 0) return false;
    const label = line.slice(0, colon).trim(), value = line.slice(colon + 1).trim();
    if (!EXPIRY_LABELS.includes(label) || seen.has(label)) return false;
    seen.set(label, value);
  }
  for (const k of ["Trigger", "Rejected strategy", "Rejection reason"]) if (!seen.get(k)) return false;
  const at = seen.get("Expires at");
  if (at === undefined || !/^[0-9]+$/.test(at)) return false;
  const n = BigInt(at);
  return n >= 1n && n <= BigInt(MAX_REV) && n <= BigInt(now);
}

// Terms: each whitespace-separated word of the query, lowered; a record matches a term where a text holds it.
const termsOf = (query: string) => [...new Set(query.toLowerCase().split(has("letters") ? /[^\p{L}\p{N}]+/u : /\s+/).filter((t) => t !== ""))];
const count = (terms: string[], texts: string[]) => {
  const low = has("casesens") ? texts : texts.map((t) => t.toLowerCase());
  const all = has("crossfields") ? [low.join("")] : low;
  return terms.filter((t) => all.some((x) => (has("wholeword") ? x.split(/\s+/).includes(t) : x.includes(t)))).length;
};
const byteOrder = (a: string, b: string) => Buffer.compare(Buffer.from(a), Buffer.from(b));

// ---- setup statements and store states (a test path, no request of the contract) ----
function seed(dir: string, st: any): any {
  const s = load(dir);
  const byKey = (k: string) => { const r = s.records.find((r) => r.key === k); if (!r) throw new Error("no record under " + k); return r; };
  let out: any = null;
  if (st.workspace) {
    const w = st.workspace;
    s.workspaces[w.workspace] = { directory: w.directory ?? undefined, existing_project: w.existing_project === true };
    if (w.directory && w.resolves !== false) { mkdirSync(w.directory, { recursive: true }); if (w.existing_project === true && w.has_repository !== false) mkdirSync(path.join(w.directory, ".git"), { recursive: true }); }
  } else if (st.put) {
    if (!s.up) throw new Error("the store is unavailable");
    const w = s.workspaces[st.put.workspace] ?? { existing_project: false };
    const who = identityOf(st.put.workspace, w.directory, w.existing_project);
    if (!who.id) throw new Error("the workspace has no identity: " + who.refusal);
    const m = st.put.memory;
    if (m.own && !m.author) throw new Error("a principal's own memory names its author");
    const rec: Rec = { key: "r-" + randomBytes(12).toString("hex"), identity: who.id, revs: [{ revision: 1, category: m.category, summary: m.summary, rationale: m.rationale, author: m.author ?? undefined }], source_kind: m.writer, lineage: m.lineage, own: m.own ? m.author : undefined, retired: false, hidden: false, seq: ++s.seq };
    s.records.push(rec);
    out = { key: rec.key, revision: 1 };
  } else if (st.correct) {
    if (!s.up) throw new Error("the store is unavailable");
    const r = byKey(st.correct.key), head = r.revs[r.revs.length - 1];
    r.revs.push({ ...head, revision: head.revision + 1, summary: st.correct.summary, rationale: st.correct.rationale });
    r.seq = ++s.seq; delete r.caution;
    out = { key: r.key, revision: head.revision + 1 };
  } else if (st.retire) { byKey(st.retire.key).retired = true; }
  else if (st.erase || st.delete) {
    // h444: an operator's erase replaces the summary and the rationale of every revision, takes the author and the
    // principal it applies to with them, and retires the record; a delete erases each memory of one workspace.
    const erase = (r: Rec) => { for (const v of r.revs) { v.summary = ""; v.rationale = ""; delete v.author; } delete r.own; r.retired = true; };
    if (st.erase) { const r = byKey(st.erase.key); if (r.own !== undefined) throw new Error("the memory is one principal's own, and an erase names no principal"); erase(r); }
    else {
      const w = s.workspaces[st.delete.workspace];
      if (!w || w.existing_project) throw new Error("a delete names a stated workspace that is no existing project");
      for (const r of s.records) if (r.identity === "workspace:" + st.delete.workspace) erase(r);
      // No sentence says what a delete of a workspace's memory does with the pointers handed in for it: they stay.
      // `deleterefs` is the other reading, and the one that the specification #2433 decides for the build (KTD13): the
      // delete takes the pointers, and their orders stand
      if (has("deleterefs")) for (const k of Object.keys(s.refs)) { const r = s.refs[k]; if (r.identity === "workspace:" + st.delete.workspace) s.refs[k] = { identity: r.identity, principal: r.principal, key: r.key, order: r.order, retired: true, seq: r.seq }; }
    }
  }
  else if (st.caution) { byKey(st.caution.key).caution = st.caution.caution; }
  else if (st.hide) { byKey(st.hide.key).hidden = true; }
  else throw new Error("an unknown statement");
  save(dir, s);
  return out;
}

// ---- the gateway: one binding, one request at a time, one JSON object a line ----
type Binding = { handle: string; version: number; sources: Set<string>; operations: Set<string>; identity: string; principal: string; aliases: Map<string, string>; ended: Set<string>; reached: boolean };
function gateway(dir: string, scanBound: number | null) {
  // h444: SECOND_MEMORY=off makes each binding of this gateway one "made while memory is turned off"
  const OFF = process.env.SECOND_MEMORY === "off";
  let binding: Binding | null = null;
  let held = false; // this gateway holds or held a binding
  const caps = (version: number) => {
    const memory: any = { source: "memory", operations: ["find", "read", "write", ...(WORDS ? ["capture", "select", "summarize", "edit"] : [])] };
    const host: any = { source: "host_records", operations: ["find"], candidates: true };
    if (version === 2) { memory.retention = "durable"; host.retention = "transient"; }
    // h444: "The capability of `host_references` lists `find` and `write`, the class `reference` and no `candidates`."
    const refs: any[] = (version === 2 || has("refv1")) && !has("norefs") ? [{ source: "host_references", operations: has("refread") ? ["find", "write", "read"] : ["find", "write"], ...(has("noclass") || version !== 2 ? {} : { retention: "reference" }) }] : [];
    return [memory, host, ...refs, ...(EXTRA && version === 1 ? [{ source: "cautioned", operations: ["find"] }, { source: "derived", operations: ["find"] }] : [])];
  };
  const refuse = (id: string | undefined, word: string, more: any = {}) => ({ ...(id === undefined || has("noecho") ? {} : { request_id: id }), refusal: word, ...more });
  const known = (handle: string) => binding !== null && handle === binding.handle;
  // which memory a source name of the binding reaches for Find and Read, or null where it is denied
  const memoryOf = (source: string): string | null => {
    const b = binding!;
    if (source === "memory") return b.sources.has("memory") ? b.identity : null;
    if (b.version === 2 && b.aliases.has(source) && !b.ended.has(source)) return b.aliases.get(source)!;
    return null;
  };
  const within = (r: Rec) => { const h = r.revs[r.revs.length - 1]; return bytes(r.source_kind) <= 4096 && bytes(r.lineage) <= 4096 && [h.category, h.summary, h.rationale].every((t) => bytes(t) <= 524288); };
  const sees = (r: Rec, id: string) => r.identity === id && (!r.retired || has("retirefound")) && !r.hidden && (has("nobounds") || within(r)) && (has("ownleak") || r.own === undefined || (binding!.version === 2 && r.own === binding!.principal));
  const label = (r: Rec) => r.caution ?? (has("nolabel") ? undefined : "inferred");
  const provenance = (r: Rec, head: Rev) => ({ scope: r.own === undefined ? "workspace" : "principal", ...(head.author === undefined ? {} : { author: head.author }), ...(r.own === undefined ? {} : { applies_to: r.own }) });

  function bind(b: any, id: string | undefined) {
    const ok = only(b, ["request_id", "versions", "workspace", "principal", "host_session", "sources", "operations"], ["directory", "existing_project"])
      && isStr(b.request_id, 1, 128) && Array.isArray(b.versions) && b.versions.length >= 1 && b.versions.length <= 16 && b.versions.every((v: any) => isInt(v, 1, 2 ** 32 - 1)) && distinct(b.versions)
      && isStr(b.workspace, 1, 256) && isStr(b.principal, 1, 256) && isStr(b.host_session, 1, 256) && names(b.sources) && names(b.operations) && where(b);
    if (!ok) return refuse(id, "malformed_request");
    if (held && !has("noalready")) return refuse(id, "already_bound");
    const version = [2, 1].find((v) => b.versions.includes(v));
    if (version === undefined) return refuse(id, "unsupported_version", { versions: [1, 2] });
    const who = identityOf(b.workspace, b.directory, b.existing_project);
    if (!who.id) return refuse(id, who.refusal!);
    if (!load(dir).up) return refuse(id, "daemon_unreachable");
    binding = { handle: has("samehandle") ? "handle" : randomBytes(32).toString("hex"), version, sources: new Set(b.sources), operations: new Set(b.operations), identity: who.id, principal: b.principal, aliases: new Map(), ended: new Set(), reached: false, session: b.host_session } as any;
    held = true;
    const unsupported = (version === 2 || has("v1words")) && !b.operations.includes("infer") ? ["capture", "summarize"].filter((w) => WORDS && b.operations.includes(w)).map((w) => ({ operation: w, reason: "needs_inference" })) : [];
    return { request_id: id, version, handle: binding.handle, capabilities: caps(version), ...(unsupported.length ? { unsupported } : {}), scope: { workspace: b.workspace, principal: b.principal } };
  }

  function reach(q: any, id: string | undefined) {
    const ok = only(q, ["request_id", "handle", "sources"]) && isStr(q.request_id, 1, 128) && isStr(q.handle, 1, 128) && Array.isArray(q.sources) && q.sources.length >= 1 && q.sources.length <= 16
      && q.sources.every((e: any) => only(e, ["source", "workspace"], ["directory", "existing_project"]) && isName(e.source) && e.source !== "memory" && e.source !== "host_records" && isStr(e.workspace, 1, 256) && where(e))
      && distinct(q.sources.map((e: any) => e.source));
    if (!ok) return refuse(id, "malformed_request");
    const b = binding;
    if (!known(q.handle) || b!.version !== 2 || !b!.operations.has("reach") || (b!.reached && !has("reach2")) || q.sources.some((e: any) => !b!.sources.has(e.source) || b!.ended.has(e.source) || e.source.startsWith("host_"))) return { request_id: id, outcome: "denied" };
    const ids: string[] = [];
    for (const e of q.sources) { const who = identityOf(e.workspace, e.directory, e.existing_project); if (!who.id) return refuse(id, who.refusal!); ids.push(who.id); }
    if (!has("reachdup") && (!distinct(ids) || ids.includes(b!.identity))) return refuse(id, "malformed_request");
    if (!load(dir).up) return refuse(id, "daemon_unreachable");
    q.sources.forEach((e: any, i: number) => b!.aliases.set(e.source, ids[i]));
    b!.reached = true;
    return { request_id: id, outcome: "reached" };
  }

  function end(e: any, id: string | undefined) {
    const ok = only(e, ["request_id", "handle"], ["source"]) && isStr(e.request_id, 1, 128) && isStr(e.handle, 1, 128) && (e.source === undefined || (isName(e.source) && e.source !== "memory" && e.source !== "host_records"));
    if (!ok) return refuse(id, "malformed_request");
    if (!known(e.handle) || binding!.version !== 2 || !binding!.operations.has("end")) return { request_id: id, outcome: "denied" };
    if (e.source === undefined) binding = null; else if (!has("endnoop")) binding!.ended.add(e.source);
    if (e.source === "host_references" && has("endretires")) { const s = load(dir); for (const r of Object.values(s.refs)) if (r.identity === binding!.identity && r.principal === binding!.principal) { r.retired = true; delete r.revision; delete r.fields; } save(dir, s); }
    return { request_id: id, outcome: "ended" };
  }

  function find(f: any, id: string | undefined) {
    const now = Date.now();
    const ok = only(f, ["request_id", "handle", "query", "sources", "limit", "deadline_ms"], ["candidates"]) && isStr(f.request_id, 1, 128) && isStr(f.handle, 1, 128) && isStr(f.query, 0, 4096)
      && names(f.sources) && isInt(f.limit, 1, has("clamp") ? 1000 : 32) && isInt(f.deadline_ms, 1, 5000)
      && (f.candidates === undefined || (Array.isArray(f.candidates) && f.candidates.length <= 1024 && f.sources.includes("host_records")
        && f.candidates.every((c: any) => only(c, ["source", "key", "revision", "fields"]) && c.source === "host_records" && isStr(c.key, 1, 512) && isInt(c.revision, 0, MAX_REV)
          && Array.isArray(c.fields) && c.fields.length <= 16 && c.fields.every((x: any) => typeof x === "string") && bytes(c.fields.join("")) <= 4096)
        && distinct(f.candidates.map((c: any) => c.key))));
    if (!ok) return refuse(id, "malformed_request");
    const report = (source: string, outcome: string, more: any = {}) => ({ source, outcome, ...more });
    if (!known(f.handle) || !binding!.operations.has("find")) return { request_id: id, results: [], sources: f.sources.map((s: string) => report(s, "denied")) };
    const b = binding!;
    const extra = (s: string) => EXTRA && b.version === 1 && (s === "cautioned" || s === "derived") && b.sources.has(s);
    // h444: a pointer source is searched where the binding is of version 2, its Bind listed the name and no `end` ended it
    // h444: no sentence says what a Find of the pointer source answers on a binding made while memory is off. The setting
    // "does not reach `host_records`"; this provider serves the pointers there too, and under `refoffhidden` it finds none.
    const pointers = (s: string) => s === "host_references" && (b.version === 2 || has("refv1")) && !has("norefs") && b.sources.has(s) && (!b.ended.has(s) || has("refendserved"));
    const searched = (s: string) => (s === "host_records" ? b.sources.has(s) : s === "host_references" ? pointers(s) : extra(s) || memoryOf(s) !== null);
    const terms = termsOf(f.query);
    // a query with no term reads no record and owes the store no probe
    if (terms.length === 0 && !has("probe")) return { request_id: id, results: [], sources: f.sources.map((s: string) => (searched(s) ? report(s, "complete", { freshness: s === "host_references" && has("refstalenoterm") ? "stale" : "current" }) : report(s, "denied"))) };
    const store: Store = has("hostnoprobe") && !f.sources.some((s: string) => s !== "host_records" && searched(s)) ? { up: true, seq: 0, workspaces: {}, records: [], writes: {} } : load(dir);
    if (!store.up) return { request_id: id, results: [], sources: f.sources.map((s: string) => report(s, searched(s) ? "unavailable" : "denied")) };
    const ranked: { source: string; order: number; key: string; revision: number; n: number; seq: number; rec?: Rec; head?: Rev; ref?: Ref }[] = [];
    const reports = f.sources.map((s: string, order: number) => {
      if (!searched(s)) return report(s, "denied");
      if (terms.length === 0) return report(s, "complete", { freshness: "current" });
      if (s === "host_records") {
        for (const c of f.candidates ?? []) { const n = count(terms, c.fields); if (n > 0 || has("keepnomatch")) ranked.push({ source: s, order, key: c.key, revision: c.revision, n, seq: 0 }); }
        return report(s, "complete", { freshness: "current" });
      }
      if (s === "host_references") {
        if (OFF && has("refoffhidden")) return report(s, "complete", { freshness: "current" });
        // h444: the pointers that stand for the binding's principal in its workspace, the latest hand-in first; the scan
        // bound counts them; a pointer matches as a candidate does, by its fields, and one that matches no term is no
        // result; the source reports `stale` wherever a term was searched.
        const mine = Object.values(store.refs).filter((r) => (has("refotherworkspace") || r.identity === b.identity) && (has("refotherprincipal") || r.principal === b.principal) && (!r.retired || has("retiredfound")) && (!has("sessionrefs") || (r as any).session === (b as any).session)).sort((x, y) => y.seq - x.seq);
        if (has("refscankey")) mine.sort((x, y) => byteOrder(x.key, y.key)); else if (has("refscanoldest")) mine.reverse();
        const read = scanBound === null || has("refnobound") ? mine : mine.slice(0, scanBound);
        for (const r of read) {
          const n = has("refacross") ? count(terms, [(r.fields ?? []).join("")]) : count(terms, r.fields ?? []);
          if (n > 0 || has("refnomatch")) ranked.push({ source: s, order, key: r.key, revision: r.revision ?? 0, n, seq: r.seq, ref: r });
        }
        const freshness = has("refcurrent") ? "current" : "stale";
        return read.length < mine.length ? report(s, "partial", { gap: "scan_bound", freshness }) : report(s, "complete", { freshness });
      }
      // records the binding may see, the latest write first; the scan bound counts them
      if (extra(s) && s === "cautioned") return report(s, "complete", { freshness: "current" }); // a source of no records
      // `derived` searches a copy of the binding's memory: the records as a `behind` state copied them, or the records themselves
      // h444: a binding made while memory is off reaches none: "a Find of `memory` reports `complete` with no result"
      if (OFF) return report(s, "complete", { freshness: "current" });
      const mine = extra(s) ? b.identity : memoryOf(s)!;
      const live = store.records.filter((r) => sees(r, mine));
      const copy = extra(s) && store.behind?.[s] ? store.behind[s].filter((r) => sees(r, mine)) : live;
      const pairs = (l: Rec[]) => l.map((r) => r.key + " " + r.revs[r.revs.length - 1].revision).sort().join("\n");
      const freshness = pairs(copy) === pairs(live) ? "current" : "stale";
      const visible = copy.filter((r) => live.some((l) => l.key === r.key)).sort((x, y) => y.seq - x.seq);
      const read = scanBound === null || has("scanmatch") ? visible : visible.slice(0, scanBound);
      let matched = 0, cut = false;
      for (const r of read) {
        const head = r.revs[r.revs.length - 1];
        if (!has("noexpiry") && expired(head.category, head.summary, now)) continue;
        const n = count(terms, [head.summary, head.rationale]);
        if (n === 0) continue;
        if (has("scanmatch") && scanBound !== null && matched === scanBound) { cut = true; break; }
        matched++;
        ranked.push({ source: s, order, key: r.key, revision: head.revision, n, seq: r.seq, rec: live.find((l) => l.key === r.key)!, head });
      }
      return cut || read.length < visible.length ? report(s, "partial", { gap: "scan_bound", freshness }) : report(s, "complete", { freshness });
    });
    ranked.sort((x, y) => (has("flat") ? Math.min(y.n, 1) - Math.min(x.n, 1) : y.n - x.n) || (has("recent") ? y.seq - x.seq : 0) || x.order - y.order || byteOrder(x.key, y.key));
    const results = ranked.slice(0, Math.min(f.limit, 32)).map((x) => {
      const l = x.rec ? label(x.rec) : undefined;
      return { source: x.source, key: x.key, revision: x.revision, ...(l ? { label: l } : {}), ...(x.rec && b.version === 2 && !has("noprov") ? { provenance: provenance(x.rec, x.head!) } : {}),
        ...(x.ref && has("reflabel") ? { label: "inferred" } : {}), ...(x.ref && has("refprov") ? { provenance: { scope: "principal", applies_to: x.ref.principal } } : {}), ...(x.ref && has("reffields") ? { fields: x.ref.fields } : {}) };
    });
    return { request_id: id, results, sources: reports };
  }

  // what a Read of the pair answers, and the record where it answers `content`
  function resolve(store: Store, source: string, key: string, revision: number): { outcome: string; key?: string; revision?: number; rec?: Rec } {
    const rec = store.records.find((r) => r.key === key && sees(r, memoryOf(source)!));
    if (!rec) return { outcome: "missing" };
    const head = rec.revs[rec.revs.length - 1];
    return head.revision === revision ? { outcome: "content", rec } : { outcome: "changed", key: rec.key, revision: head.revision };
  }

  function read(r: any, id: string | undefined) {
    if (has("handlefirst") && isObj(r) && !known(r.handle)) return { request_id: id, outcome: "denied" };
    const ok = only(r, ["request_id", "handle", "source", "key", "revision", "deadline_ms"]) && isStr(r.request_id, 1, 128) && isStr(r.handle, 1, 128) && isName(r.source) && isStr(r.key, 1, 512) && isInt(r.revision, 0, MAX_REV) && isInt(r.deadline_ms, 1, 5000);
    if (!ok) return refuse(id, "malformed_request");
    if (has("refread") && known(r.handle) && binding!.operations.has("read") && r.source === "host_references" && binding!.sources.has(r.source)) {
      // a wrong provider: a Read of a pointer answers the fields that stand as a text
      const row = load(dir).refs[JSON.stringify([binding!.identity, binding!.principal, r.key])];
      if (!row || row.retired) return { request_id: id, outcome: "missing" };
      if (row.revision !== r.revision) return { request_id: id, outcome: "changed", key: row.key, revision: row.revision };
      return { request_id: id, outcome: "content", revision: row.revision, content: { category: "REFERENCE", summary: (row.fields ?? []).join(" ") || "-", rationale: "" }, provenance: { source_kind: "host", lineage: "host", scope: "principal", applies_to: row.principal } };
    }
    if (!known(r.handle) || !binding!.operations.has("read") || memoryOf(r.source) === null) return { request_id: id, outcome: "denied" };
    if (OFF) return { request_id: id, outcome: "missing" };
    const store = load(dir);
    if (!store.up) return { request_id: id, outcome: "unavailable" };
    const at = resolve(store, r.source, r.key, r.revision);
    if (at.outcome !== "content") return { request_id: id, outcome: at.outcome, ...(at.outcome === "changed" ? { key: at.key, revision: at.revision } : {}) };
    const rec = at.rec!, head = rec.revs[rec.revs.length - 1], l = label(rec);
    const full = provenance(rec, head);
    return { request_id: id, outcome: "content", revision: head.revision, content: { category: head.category, summary: head.summary, rationale: head.rationale },
      provenance: { source_kind: rec.source_kind, lineage: rec.lineage, ...(l ? { label: l } : {}), ...(binding!.version === 2 ? full : { scope: "workspace" }) } };
  }

  function write(w: any, id: string | undefined) {
    const text = (c: any) => only(c, ["category", "summary", "rationale"]) && isStr(c.category, 1, 256) && typeof c.summary === "string" && bytes(c.summary) >= 1 && typeof c.rationale === "string" && bytes(c.category) + bytes(c.summary) + bytes(c.rationale) <= 131072;
    const pair = (p: any) => isStr(p.key, 1, 512) && isInt(p.revision, 0, MAX_REV);
    const forms = ["put", "correct", "retire", "refer"].filter((k) => isObj(w) && k in w);
    // h444: `refer` holds `key`, `revision`, `order` and `fields`, a list of 0 to 16 strings of at most 512 bytes together
    const pointer = (r: any) => only(r, ["key", "revision", "order", "fields"], has("refertext") ? ["content", "text"] : []) && pair(r) && isInt(r.order, 0, MAX_REV) && Array.isArray(r.fields) && r.fields.every((x: any) => typeof x === "string")
      && (has("fieldsover") || (r.fields.length <= 16 && bytes(r.fields.join("")) <= 512));
    const ok = only(w, ["request_id", "handle", "source", "write_id", "deadline_ms"], ["put", "correct", "retire", "refer", ...(has("refertext") ? ["content", "text"] : [])]) && forms.length === 1 && isStr(w.request_id, 1, 128) && isStr(w.handle, 1, 128) && isName(w.source) && isStr(w.write_id, 1, 128) && isInt(w.deadline_ms, 1, 5000)
      && (forms[0] === "put" ? only(w.put, ["content"]) && text(w.put.content) : forms[0] === "correct" ? only(w.correct, ["key", "revision", "content"]) && pair(w.correct) && text(w.correct.content) : forms[0] === "refer" ? pointer(w.refer) : only(w.retire, ["key", "revision"]) && pair(w.retire));
    if (!ok) return refuse(id, "malformed_request");
    const b = binding;
    // h444: step 4. "For `memory` the form must be `put`, `correct` or `retire`; for `host_references` it must be `refer`
    // or `retire`; no other source passes this step for a `write`." An ended source counts as one that Bind did not list.
    const takes = w.source === "memory" ? forms[0] !== "refer" : w.source === "host_references" && !has("norefs") ? forms[0] === "refer" || forms[0] === "retire" || has("refput") : false;
    if (!known(w.handle) || b!.version !== 2 || !b!.operations.has("write") || !takes || !b!.sources.has(w.source) || (b!.ended.has(w.source) && !has("refendserved"))) return { request_id: id, outcome: "denied" };
    // h444: "A binding made while memory is turned off ... writes nothing. A `write` under it answers `denied`, whatever key
    // or `write_id` it names". The sentence names no source, so a `refer` and a `retire` are denied with the rest.
    if (OFF && !has("refoffwrites")) return { request_id: id, outcome: "denied" };
    const store = load(dir);
    if (!store.up) return { request_id: id, outcome: "unavailable" };
    if (w.source === "host_references") return refer(store, forms[0], { ...w[forms[0]], ...(has("refertext") && forms[0] === "refer" && w.text !== undefined ? { text: w.text } : {}), ...(has("refertext") && forms[0] === "refer" && w.content !== undefined ? { content: w.content } : {}) }, id, w.write_id);
    const form = forms[0], body = w[form];
    const sent: Omit<Wrote, "key" | "revision"> = { form, pair: form === "put" ? "" : JSON.stringify([body.key, body.revision]), content: form === "retire" ? "" : JSON.stringify([body.content.category, body.content.summary, body.content.rationale]) };
    const name = JSON.stringify([b!.identity, b!.principal, w.write_id]);
    const first = store.writes[name];
    if (first && !has("dupwrite")) return first.form === sent.form && first.pair === sent.pair && first.content === sent.content ? { request_id: id, outcome: "written", key: first.key, revision: first.revision } : refuse(id, "write_id_reused");
    let out: { key: string; revision: number };
    if (form === "put") {
      const rec: Rec = { key: "r-" + randomBytes(12).toString("hex"), identity: b!.identity, revs: [{ revision: 1, ...body.content, author: has("wauthor") ? undefined : b!.principal }], source_kind: "second_provider_write", lineage: "portable_write", retired: false, hidden: false, seq: ++store.seq };
      store.records.push(rec);
      out = { key: rec.key, revision: 1 };
    } else {
      const at = resolve(store, "memory", body.key, body.revision);
      if (at.outcome !== "content") return { request_id: id, outcome: at.outcome, ...(at.outcome === "changed" ? { key: at.key, revision: at.revision } : {}) };
      const rec = at.rec!;
      if (form === "correct") {
        if (body.revision === MAX_REV) return refuse(id, "record_protected");
        rec.revs.push({ revision: body.revision + 1, ...body.content, author: b!.principal });
        rec.seq = ++store.seq; delete rec.caution;
        out = { key: rec.key, revision: body.revision + 1 };
      } else { rec.retired = true; out = { key: rec.key, revision: body.revision }; }
    }
    store.writes[name] = { ...sent, ...out };
    save(dir, store);
    return { request_id: id, outcome: "written", ...out };
  }

  // h444: the section "References", sentence by sentence.
  function refer(store: Store, form: string, body: any, id: string | undefined, writeId: string) {
    const b = binding!;
    // two wrong providers: `sessionrefs` keeps a pointer for the host session that handed it in alone, and `writeidrefs`
    // reads a `write_id` of this source as it reads one of `memory`, so a line sent again takes no effect again
    // `keydigest` is the least store that the class allows: a row is named by the SHA-256 of its key, and behind a `retire`
    // the key itself is dropped ("the key or a digest of it")
    const named = has("keydigest") ? new Bun.CryptoHasher("sha256").update(body.key).digest("hex") : body.key;
    const name = JSON.stringify(has("sessionrefs") ? [b.identity, b.principal, named, (b as any).session] : [b.identity, b.principal, named]);
    const again = "ref " + JSON.stringify([b.identity, b.principal, writeId]);
    if (has("writeidrefs")) {
      const first = store.writes[again];
      if (first) return first.form === form && first.pair === JSON.stringify([body.key, body.revision]) ? { request_id: id, outcome: "written", key: first.key, revision: first.revision } : refuse(id, "write_id_reused");
      store.writes[again] = { form, pair: JSON.stringify([body.key, body.revision]), content: "", key: body.key, revision: body.revision };
    }
    const row = store.refs[name];
    const written = { request_id: id, outcome: "written", key: body.key, revision: body.revision };
    const stands = (r: Ref) => ({ request_id: id, outcome: "changed", key: r.key, revision: r.revision });
    if (form === "put" || form === "correct") {
      // a wrong provider (`refput`): a text handed to the pointer source is taken and kept beside the pointers
      (store as any).texts ??= []; (store as any).texts.push(body.content); save(dir, store);
      return { request_id: id, outcome: "written", key: form === "put" ? "t-" + randomBytes(6).toString("hex") : body.key, revision: form === "put" ? 1 : body.revision + 1 };
    }
    if (form === "refer") {
      // "A `refer` hands in the reference and answers `written` where the provider knows no order for the key and
      // principal in the memory of Bind's workspace, or its `order` is above the last one there."
      if (!row || body.order > row.order || has("anyorder")) {
        const kept = has("keepold") ? [...(row?.kept ?? []), ...(row && !row.retired ? [{ revision: row.revision, order: row.order, fields: row.fields }] : [])] : undefined;
        store.refs[name] = { identity: b.identity, principal: b.principal, key: body.key, order: body.order, revision: body.revision, fields: body.fields, retired: false, seq: ++store.seq, ...(has("sessionrefs") ? { session: (b as any).session } : {}), ...(has("refkeeptime") ? { at: new Date().toISOString(), session: (b as any).session, write_id: writeId } : {}),
          ...(kept ? { kept } : {}), ...(has("refertext") && (body.content !== undefined || body.text !== undefined) ? { kept: { content: body.content, text: body.text } } : {}),
          };
        if (has("keepdigest")) ((store as any).digests ??= []).push({ bytes: bytes(body.fields.join("")), digest: new Bun.CryptoHasher("sha256").update(body.fields.join("\n")).digest("hex") });
        save(dir, store);
        return written;
      }
      // "The one that stands, sent again equal in every member, answers `written`."
      if (!has("samechanged") && !row.retired && row.revision === body.revision && row.order === body.order && JSON.stringify(row.fields) === JSON.stringify(body.fields)) return written;
      // "Any other `refer` answers `changed` with the pair that stands, or `missing` if the key stands retired."
      return row.retired ? { request_id: id, outcome: "missing" } : stands(row);
    }
    // "A `retire` of a key never handed in answers `missing`; one of a key that stands retired answers `written` with
    // the pair sent and changes nothing."
    if (!row) return { request_id: id, outcome: "missing" };
    if (row.retired) return has("retiredmissing") ? { request_id: id, outcome: "missing" } : written;
    // "A `retire` of a standing pair takes out the reference and answers `written`; at another revision of that key it
    // answers `changed` with the standing pair."
    if (row.revision !== body.revision && !has("retireany")) return stands(row);
    // "Behind a `retire` a provider keeps the workspace, the principal, the key or a digest of it, and the order, and
    // nothing else of the reference, for as long as the store stands."
    if (has("forgetorder")) delete store.refs[name];
    else if (has("keepretired") || has("retiredfound")) row.retired = true;
    else store.refs[name] = { identity: row.identity, principal: row.principal, ...(has("keydigest") ? {} : { key: row.key }), order: row.order, retired: true, seq: row.seq } as Ref;
    save(dir, store);
    return written;
  }

  function serve(raw: Uint8Array): any {
    if (raw.length > 16777215) return refuse(undefined, "malformed_request");
    let v: any;
    try { v = JSON.parse(new TextDecoder("utf-8", { fatal: true }).decode(raw)); } catch { return refuse(undefined, "malformed_request"); }
    let id: string | undefined;
    if (isObj(v) && Object.keys(v).length === 1) { const inner = v[Object.keys(v)[0]]; if (isObj(inner) && isStr(inner.request_id, 1, 128)) id = inner.request_id; }
    const op = id !== undefined || (isObj(v) && Object.keys(v).length === 1) ? Object.keys(v)[0] : "";
    const body = isObj(v) ? v[op] : undefined;
    switch (op) {
      case "bind": return bind(body, id);
      case "reach": return reach(body, id);
      case "end": return end(body, id);
      case "find": return find(body, id);
      case "read": return read(body, id);
      case "write": return write(body, id);
      default: return refuse(id, "malformed_request");
    }
  }
  const put = (answer: any) => { const out = Buffer.from(JSON.stringify(answer) + "\n"); for (let at = 0; at < out.length; ) at += writeSync(1, out, at); };
  return { serve, put };
}

async function main() {
  const [mode, dir, ...rest] = process.argv.slice(2);
  if (mode === "open") { mkdirSync(dir, { recursive: true }); save(dir, { up: true, seq: 0, workspaces: {}, records: [], writes: {}, refs: {} }); }
  else if (mode === "seed") { console.log(JSON.stringify(seed(dir, JSON.parse(rest[0] ?? readFileSync(0, "utf8"))))); }
  else if (mode === "state") { const s = load(dir), st = JSON.parse(rest[0] ?? readFileSync(0, "utf8")); if (st === "unavailable") s.up = false; else if (st === "restarted") { s.up = true; if (has("norestart")) s.refs = {}; } else if (st.behind) (s.behind ??= {})[st.behind.source] = JSON.parse(JSON.stringify(s.records)); save(dir, s); }
  else if (mode === "gateway") {
    const g = gateway(dir, rest[0] === "--scan-bound" ? Number(rest[1]) : null);
    let pending = Buffer.alloc(0);
    for await (const chunk of Bun.stdin.stream()) {
      pending = Buffer.concat([pending, Buffer.from(chunk)]);
      for (let nl = pending.indexOf(10); nl >= 0; nl = pending.indexOf(10)) { g.put(g.serve(pending.subarray(0, nl))); pending = pending.subarray(nl + 1); }
    }
    if (pending.length > 0) g.put(g.serve(pending));
  } else if (mode === "root") { console.log(JSON.stringify(projectRoot(dir))); }
  else if (mode === "expired") { for (const v of JSON.parse(readFileSync(0, "utf8"))) if (expired(v.category, v.summary, v.now_ms) !== v.expired) console.log("differs: " + v.name); }
  else { console.error("usage: provider.ts open|seed|state|gateway <dir> ..."); process.exit(2); }
}
await main();
