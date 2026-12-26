// requests.ts: the three requests of version 1 as values, and the check of a request line by the contract's
// first two steps (shape, ranges). Written from docs/portable-contract.md at contract-release-1:
// "JSON form", "How a request is checked", and the request tables of Bind, Find and Read.

import { type JMember, type JNode, all, bytes, digits, parseLine, twiceOrNoText, utf8 } from "./json";

export type BindRequest = {
  request_id: string;
  versions: number[];
  workspace: string;
  principal: string;
  host_session: string;
  sources: string[];
  operations: string[];
  directory?: string;
  existing_project?: boolean;
};
export type Candidate = { source: string; key: string; revision: number; fields: string[] };
export type FindRequest = {
  request_id: string;
  handle: string;
  query: string;
  sources: string[];
  limit: number;
  deadline_ms: number;
  candidates?: Candidate[];
};
export type ReadRequest = {
  request_id: string;
  handle: string;
  source: string;
  key: string;
  revision: number;
  deadline_ms: number;
};
export type Request =
  | { op: "bind"; body: BindRequest }
  | { op: "find"; body: FindRequest }
  | { op: "read"; body: ReadRequest };

/** What the check of one request line gives: the request, or the refusal `malformed_request` with the id it yielded. */
export type Checked = { ok: true; request: Request } | { ok: false; request_id?: string };

const NAME = /^[a-z0-9_]{1,64}$/; // a source name and an operation word
const MAX_REVISION = 2n ** 53n - 1n;

/** The request id a line yields for its refusal ("The refusal echoes the request id when the line yielded one"). */
function yieldedId(root: JNode): string | undefined {
  if (root.t !== "obj" || root.members.length !== 1) return undefined;
  const only = root.members[0];
  if (!only.nameText || only.value.t !== "obj") return undefined;
  if (only.value.members.some((m) => !m.nameText)) return undefined;
  const ids = all(only.value.members, "request_id");
  if (ids.length !== 1) return undefined;
  const id = ids[0];
  if (id.t !== "str" || !id.text) return undefined;
  const n = bytes(id.v);
  return n >= 1 && n <= 128 ? id.v : undefined;
}

class Body {
  private left: Map<string, JNode>;
  bad = false;
  constructor(members: JMember[]) {
    this.left = new Map(members.map((m) => [m.name, m.value]));
  }
  private take(name: string, required: boolean): JNode | undefined {
    const v = this.left.get(name);
    this.left.delete(name);
    if (v === undefined && required) this.bad = true;
    return v;
  }
  str(name: string, min: number, max: number, required = true): string | undefined {
    const v = this.take(name, required);
    if (v === undefined) return undefined;
    if (v.t !== "str" || !v.text || bytes(v.v) < min || bytes(v.v) > max) {
      this.bad = true;
      return undefined;
    }
    return v.v;
  }
  int(name: string, min: bigint, max: bigint): number {
    const v = this.take(name, true);
    const n = v === undefined ? undefined : digits(v);
    if (n === undefined || n < min || n > max) {
      this.bad = true;
      return 0;
    }
    return Number(n);
  }
  bool(name: string): boolean | undefined {
    const v = this.take(name, false);
    if (v === undefined) return undefined;
    if (v.t !== "bool") {
      this.bad = true;
      return undefined;
    }
    return v.v;
  }
  list(name: string, min: number, max: number, required = true): JNode[] | undefined {
    const v = this.take(name, required);
    if (v === undefined) return undefined;
    if (v.t !== "arr" || v.items.length < min || v.items.length > max) {
      this.bad = true;
      return undefined;
    }
    return v.items;
  }
  /** 1 to 16 distinct words of the name form. */
  names(name: string): string[] {
    const items = this.list(name, 1, 16) ?? [];
    const out: string[] = [];
    for (const it of items) {
      if (it.t !== "str" || !NAME.test(it.v) || out.includes(it.v)) this.bad = true;
      else out.push(it.v);
    }
    return out;
  }
  /** True where every member was taken and each had its form. */
  done(): boolean {
    return !this.bad && this.left.size === 0;
  }
}

function bind(b: Body): BindRequest {
  const request_id = b.str("request_id", 1, 128)!;
  const versions: number[] = [];
  for (const it of b.list("versions", 1, 16) ?? []) {
    const n = digits(it);
    if (n === undefined || n < 1n || n >= 2n ** 32n || versions.includes(Number(n))) b.bad = true;
    else versions.push(Number(n));
  }
  const workspace = b.str("workspace", 1, 256)!;
  const principal = b.str("principal", 1, 256)!;
  const host_session = b.str("host_session", 1, 256)!;
  const sources = b.names("sources");
  const operations = b.names("operations");
  const directory = b.str("directory", 1, 4096, false);
  if (directory !== undefined && (!directory.startsWith("/") || directory.includes("\0"))) b.bad = true;
  const existing_project = b.bool("existing_project");
  if (existing_project === true && directory === undefined) b.bad = true; // a statement with no directory
  const out: BindRequest = { request_id, versions, workspace, principal, host_session, sources, operations };
  if (directory !== undefined) out.directory = directory;
  if (existing_project !== undefined) out.existing_project = existing_project;
  return out;
}

/** `takes` holds the sources for which a bound answer of this gateway listed `candidates: true`. */
function find(b: Body, takes: ReadonlySet<string>): FindRequest {
  const request_id = b.str("request_id", 1, 128)!;
  const handle = b.str("handle", 1, 128)!;
  const query = b.str("query", 0, 4096)!;
  const sources = b.names("sources");
  const limit = b.int("limit", 1n, 32n);
  const deadline_ms = b.int("deadline_ms", 1n, 5000n);
  const out: FindRequest = { request_id, handle, query, sources, limit, deadline_ms };
  const entries = b.list("candidates", 0, 1024, false);
  if (entries !== undefined) {
    // the ranges step: a client sends the member only where Bind listed the capability for one of the sources
    if (!sources.some((s) => takes.has(s))) b.bad = true;
    const seen = new Set<string>();
    out.candidates = [];
    for (const e of entries) {
      if (e.t !== "obj") {
        b.bad = true;
        continue;
      }
      const c = new Body(e.members);
      const source = c.str("source", 1, 64)!;
      const key = c.str("key", 1, 512)!;
      const revision = c.int("revision", 0n, MAX_REVISION);
      const fields: string[] = [];
      let together = 0;
      for (const f of c.list("fields", 0, 16) ?? []) {
        if (f.t !== "str" || !f.text) c.bad = true;
        else {
          fields.push(f.v);
          together += bytes(f.v);
        }
      }
      const pair = JSON.stringify([source, key]);
      if (!c.done() || together > 4096 || !sources.includes(source) || !takes.has(source) || seen.has(pair)) b.bad = true;
      seen.add(pair);
      out.candidates.push({ source, key, revision, fields });
    }
  }
  return out;
}

function read(b: Body): ReadRequest {
  const request_id = b.str("request_id", 1, 128)!;
  const handle = b.str("handle", 1, 128)!;
  const source = b.str("source", 1, 64)!;
  if (source !== undefined && !NAME.test(source)) b.bad = true;
  const key = b.str("key", 1, 512)!;
  const revision = b.int("revision", 0n, MAX_REVISION);
  const deadline_ms = b.int("deadline_ms", 1n, 5000n);
  return { request_id, handle, source, key, revision, deadline_ms };
}

/** Steps 1 and 2 of the check order on one parsed line. */
export function checkNode(root: JNode | undefined, takes: ReadonlySet<string> = new Set()): Checked {
  if (root === undefined) return { ok: false };
  const request_id = yieldedId(root);
  const refused: Checked = request_id === undefined ? { ok: false } : { ok: false, request_id };
  if (root.t !== "obj" || root.members.length !== 1 || twiceOrNoText(root)) return refused;
  const { name, value } = root.members[0];
  if (value.t !== "obj") return refused;
  const b = new Body(value.members);
  let request: Request;
  if (name === "bind") request = { op: "bind", body: bind(b) };
  else if (name === "find") request = { op: "find", body: find(b, takes) };
  else if (name === "read") request = { op: "read", body: read(b) };
  else return refused;
  return b.done() ? { ok: true, request } : refused;
}

/** The check of one line of input as its bytes; `undefined` is a line over the bound, refused unread. */
export function checkLine(line: Uint8Array | undefined, takes: ReadonlySet<string> = new Set()): Checked {
  if (line === undefined) return { ok: false };
  const text = utf8(line);
  return text === undefined ? { ok: false } : checkNode(parseLine(text), takes);
}

/** The line of a request, without its line feed. */
export function encode(r: Request): string {
  return JSON.stringify({ [r.op]: r.body });
}
