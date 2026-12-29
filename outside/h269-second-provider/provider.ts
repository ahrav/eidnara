#!/usr/bin/env bun
// A second provider of the portable contract: a script over a file of records.
// Written by outside seat h269 from docs/portable-contract.md alone (no line of the product's code).
// usage: provider.ts open <dir> | seed <dir> <statement-json> | state <dir> <state-json> | gateway <dir> [--scan-bound N]
import { readFileSync, writeFileSync, renameSync, existsSync, mkdirSync, realpathSync, statSync, lstatSync, writeSync } from "node:fs";
import { randomBytes } from "node:crypto";
import { homedir } from "node:os";
import * as path from "node:path";

type Rev = { revision: number; category: string; summary: string; rationale: string; author?: string };
type Rec = { key: string; identity: string; revs: Rev[]; source_kind: string; lineage: string; own?: string; retired: boolean; hidden: boolean; caution?: string; seq: number };
type Wrote = { form: string; pair: string; content: string; key: string; revision: number };
type Store = { up: boolean; seq: number; workspaces: Record<string, { directory?: string; existing_project: boolean }>; records: Rec[]; writes: Record<string, Wrote>; behind?: Record<string, Rec[]> };
const EXTRA = process.env.SECOND_EXTRA === "1"; // list the conformance crate's two sources, `cautioned` and `derived`

const MAX_REV = 2 ** 53 - 1;
const WORDS = process.env.SECOND_WORDS === "1"; // list capture/select/summarize/edit for memory
const M = new Set((process.env.SECOND_MUT ?? "").split(",").filter(Boolean)); // variants: other readings of a sentence, and planted departures
const has = (m: string) => M.has(m);
const file = (dir: string) => path.join(dir, "records.json");
const load = (dir: string): Store => JSON.parse(readFileSync(file(dir), "utf8"));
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
    if (w.directory && w.resolves !== false) { mkdirSync(w.directory, { recursive: true }); if (w.existing_project === true) mkdirSync(path.join(w.directory, ".git"), { recursive: true }); }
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
  else if (st.caution) { byKey(st.caution.key).caution = st.caution.caution; }
  else if (st.hide) { byKey(st.hide.key).hidden = true; }
  else throw new Error("an unknown statement");
  save(dir, s);
  return out;
}

// ---- the gateway: one binding, one request at a time, one JSON object a line ----
type Binding = { handle: string; version: number; sources: Set<string>; operations: Set<string>; identity: string; principal: string; aliases: Map<string, string>; ended: Set<string>; reached: boolean };
function gateway(dir: string, scanBound: number | null) {
  let binding: Binding | null = null;
  let held = false; // this gateway holds or held a binding
  const caps = (version: number) => {
    const memory: any = { source: "memory", operations: ["find", "read", "write", ...(WORDS ? ["capture", "select", "summarize", "edit"] : [])] };
    const host: any = { source: "host_records", operations: ["find"], candidates: true };
    if (version === 2) { memory.retention = "durable"; host.retention = "transient"; }
    return [memory, host, ...(EXTRA && version === 1 ? [{ source: "cautioned", operations: ["find"] }, { source: "derived", operations: ["find"] }] : [])];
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
    binding = { handle: has("samehandle") ? "handle" : randomBytes(32).toString("hex"), version, sources: new Set(b.sources), operations: new Set(b.operations), identity: who.id, principal: b.principal, aliases: new Map(), ended: new Set(), reached: false };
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
    if (!known(q.handle) || b!.version !== 2 || !b!.operations.has("reach") || (b!.reached && !has("reach2")) || q.sources.some((e: any) => !b!.sources.has(e.source) || b!.ended.has(e.source))) return { request_id: id, outcome: "denied" };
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
    const searched = (s: string) => (s === "host_records" ? b.sources.has(s) : extra(s) || memoryOf(s) !== null);
    const terms = termsOf(f.query);
    // a query with no term reads no record and owes the store no probe
    if (terms.length === 0 && !has("probe")) return { request_id: id, results: [], sources: f.sources.map((s: string) => (searched(s) ? report(s, "complete", { freshness: "current" }) : report(s, "denied"))) };
    const store: Store = has("hostnoprobe") && !f.sources.some((s: string) => s !== "host_records" && searched(s)) ? { up: true, seq: 0, workspaces: {}, records: [], writes: {} } : load(dir);
    if (!store.up) return { request_id: id, results: [], sources: f.sources.map((s: string) => report(s, searched(s) ? "unavailable" : "denied")) };
    const ranked: { source: string; order: number; key: string; revision: number; n: number; seq: number; rec?: Rec; head?: Rev }[] = [];
    const reports = f.sources.map((s: string, order: number) => {
      if (!searched(s)) return report(s, "denied");
      if (terms.length === 0) return report(s, "complete", { freshness: "current" });
      if (s === "host_records") {
        for (const c of f.candidates ?? []) { const n = count(terms, c.fields); if (n > 0 || has("keepnomatch")) ranked.push({ source: s, order, key: c.key, revision: c.revision, n, seq: 0 }); }
        return report(s, "complete", { freshness: "current" });
      }
      // records the binding may see, the latest write first; the scan bound counts them
      if (extra(s) && s === "cautioned") return report(s, "complete", { freshness: "current" }); // a source of no records
      // `derived` searches a copy of the binding's memory: the records as a `behind` state copied them, or the records themselves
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
      return { source: x.source, key: x.key, revision: x.revision, ...(l ? { label: l } : {}), ...(x.rec && b.version === 2 && !has("noprov") ? { provenance: provenance(x.rec, x.head!) } : {}) };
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
    if (!known(r.handle) || !binding!.operations.has("read") || memoryOf(r.source) === null) return { request_id: id, outcome: "denied" };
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
    const forms = ["put", "correct", "retire"].filter((k) => isObj(w) && k in w);
    const ok = only(w, ["request_id", "handle", "source", "write_id", "deadline_ms"], ["put", "correct", "retire"]) && forms.length === 1 && isStr(w.request_id, 1, 128) && isStr(w.handle, 1, 128) && isName(w.source) && isStr(w.write_id, 1, 128) && isInt(w.deadline_ms, 1, 5000)
      && (forms[0] === "put" ? only(w.put, ["content"]) && text(w.put.content) : forms[0] === "correct" ? only(w.correct, ["key", "revision", "content"]) && pair(w.correct) && text(w.correct.content) : only(w.retire, ["key", "revision"]) && pair(w.retire));
    if (!ok) return refuse(id, "malformed_request");
    const b = binding;
    if (!known(w.handle) || b!.version !== 2 || !b!.operations.has("write") || w.source !== "memory" || !b!.sources.has("memory")) return { request_id: id, outcome: "denied" };
    const store = load(dir);
    if (!store.up) return { request_id: id, outcome: "unavailable" };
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
  if (mode === "open") { mkdirSync(dir, { recursive: true }); save(dir, { up: true, seq: 0, workspaces: {}, records: [], writes: {} }); }
  else if (mode === "seed") { console.log(JSON.stringify(seed(dir, JSON.parse(rest[0] ?? readFileSync(0, "utf8"))))); }
  else if (mode === "state") { const s = load(dir), st = JSON.parse(rest[0] ?? readFileSync(0, "utf8")); if (st === "unavailable") s.up = false; else if (st === "restarted") s.up = true; else if (st.behind) (s.behind ??= {})[st.behind.source] = JSON.parse(JSON.stringify(s.records)); save(dir, s); }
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
