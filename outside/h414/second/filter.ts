// Outside seat h414: a client that is a program, written from three published texts alone: the README's paragraph
// "A client that is a program, in any language, runs through `ThroughProgram`", docs/portable-contract.md at
// 48b3349841, and the page of `ThroughProgram`. It speaks the contract on both sides: request lines on its standard
// input, one answer line for each on its standard output, and a gateway of its own behind it.
//
//   bun run filter.ts <gateway program> [<argument>...]
import { spawn } from "node:child_process";
import { appendFileSync } from "node:fs";

const LINE_BOUND = 16_777_215; // bytes of a line ahead of its line feed
const GRACE_MS = 250; // the client's grace behind a deadline
const HOST_WAIT_MS = 120_000; // this client's own wait for Bind, reach and end, which have no deadline

// A JSON object as its members stand on the line, so that a member that appears twice is seen.
class Obj {
  entries: [string, unknown][] = [];
  all(name: string): unknown[] {
    return this.entries.filter(([key]) => key === name).map(([, value]) => value);
  }
}
// A JSON number as it is written, so that `1.0`, `1e1` and `-0` are told from integers.
class Num {
  constructor(readonly raw: string) {}
  whole(low: number, high: number): number | undefined {
    if (!/^(0|[1-9][0-9]*)$/.test(this.raw)) return undefined;
    const value = Number(this.raw);
    return value >= low && value <= high ? value : undefined;
  }
}

// A reader of one JSON value that keeps what `JSON.parse` loses: doubled members and the spelling of numbers.
function parse(text: string): unknown {
  let at = 0;
  const fail = (): never => {
    throw new Error("no JSON");
  };
  const space = () => {
    while (at < text.length && " \t\n\r".includes(text[at])) at++;
  };
  const string = (): string => {
    const from = at++;
    for (;;) {
      if (at >= text.length) fail();
      const c = text[at];
      if (c === '"') break;
      if (c === "\\") at++;
      else if (c < " ") fail();
      at++;
    }
    at++;
    return JSON.parse(text.slice(from, at)) as string;
  };
  const value = (): unknown => {
    space();
    const c = text[at];
    if (c === "{") {
      const object = new Obj();
      at++;
      space();
      if (text[at] === "}") return at++, object;
      for (;;) {
        space();
        if (text[at] !== '"') fail();
        const name = string();
        space();
        if (text[at++] !== ":") fail();
        object.entries.push([name, value()]);
        space();
        const next = text[at++];
        if (next === "}") return object;
        if (next !== ",") fail();
      }
    }
    if (c === "[") {
      const list: unknown[] = [];
      at++;
      space();
      if (text[at] === "]") return at++, list;
      for (;;) {
        list.push(value());
        space();
        const next = text[at++];
        if (next === "]") return list;
        if (next !== ",") fail();
      }
    }
    if (c === '"') return string();
    for (const [word, is] of [["true", true], ["false", false], ["null", null]] as const) {
      if (text.startsWith(word, at)) return (at += word.length), is;
    }
    const number = /^-?(0|[1-9][0-9]*)(\.[0-9]+)?([eE][+-]?[0-9]+)?/.exec(text.slice(at, at + 400));
    if (!number) fail();
    at += number![0].length;
    return new Num(number![0]);
  };
  const read = value();
  space();
  if (at !== text.length) fail();
  return read;
}

const utf8 = new TextDecoder("utf-8", { fatal: true });
const bytes = (text: string) => Buffer.byteLength(text, "utf8");
const text = (value: unknown, low: number, high: number): value is string =>
  typeof value === "string" && value.isWellFormed() && bytes(value) >= low && bytes(value) <= high;
const name = (value: unknown): value is string => typeof value === "string" && /^[a-z0-9_]{1,64}$/.test(value);

// The lines of a stream, each ahead of its line feed: a buffer, "over" for a line past the bound, null at the end.
type Line = Buffer | "over" | null;
class Lines {
  private queue: Line[] = [];
  private wake: (() => void) | null = null;
  private held: Buffer[] = [];
  private size = 0;
  constructor(stream: NodeJS.ReadableStream) {
    stream.on("data", (chunk: Buffer) => {
      let from = 0;
      for (;;) {
        const end = chunk.indexOf(10, from);
        if (end < 0) break;
        this.keep(chunk.subarray(from, end));
        this.push(this.size > LINE_BOUND ? "over" : Buffer.concat(this.held));
        this.held = [];
        this.size = 0;
        from = end + 1;
      }
      this.keep(chunk.subarray(from));
    });
    const ended = () => {
      if (this.size > 0) this.push(this.size > LINE_BOUND ? "over" : Buffer.concat(this.held));
      this.size = 0;
      this.push(null);
    };
    stream.on("end", () => (ended(), this.over()));
    stream.on("error", ended);
  }
  // Settles once the stream has ended.
  private over: () => void = () => {};
  readonly end = new Promise<void>((resolve) => (this.over = resolve));
  private keep(part: Buffer) {
    this.size += part.length;
    if (this.size <= LINE_BOUND) this.held.push(part);
    else this.held = [];
  }
  private push(line: Line) {
    if (this.queue[this.queue.length - 1] !== null || this.queue.length === 0) this.queue.push(line);
    this.wake?.();
  }
  // The next line, or "late" where none came within `ms`. The end stays: every later call gives null again.
  next(ms?: number): Promise<Line | "late"> {
    return new Promise((resolve) => {
      let timer: ReturnType<typeof setTimeout> | undefined;
      const take = () => {
        if (this.queue.length === 0) return false;
        const line = this.queue[0];
        if (line !== null) this.queue.shift();
        this.wake = null;
        if (timer !== undefined) clearTimeout(timer);
        resolve(line);
        return true;
      };
      if (take()) return;
      this.wake = take;
      if (ms !== undefined) {
        timer = setTimeout(() => {
          this.wake = null;
          resolve("late");
        }, Math.max(0, ms));
      }
    });
  }
}

class Undecodable extends Error {}
const need = (holds: boolean) => {
  if (!holds) throw new Undecodable();
};
// A member that the contract defines: its value, `undefined` where it is absent; twice makes the line undecodable.
function member(object: Obj, key: string): unknown {
  const all = object.all(key);
  need(all.length <= 1);
  return all[0];
}
const whole = (value: unknown, low: number, high: number): number | undefined =>
  value instanceof Num ? value.whole(low, high) : undefined;
const REVISIONS = 2 ** 53 - 1;
const OPERATIONS = new Set(["find", "read", "reach", "end", "write", "capture", "select", "summarize", "edit"]);
const LABELS = new Set(["inferred", "outdated", "disputed"]);
const label = (value: unknown): string | undefined => {
  if (value === undefined) return undefined;
  need(typeof value === "string");
  return LABELS.has(value as string) ? (value as string) : "disputed";
};
// What stands on the line of a request that is pending: its operation, its id and its body as it was sent.
type Pending = { op: string; id: string; body: Obj; version: number };


// Round 2 (the rule of "The JSON form of an answer"): the members that the contract defines for the answers of each
// operation, under whatever outcome. A defined member stands at most once, its text is text, and where its value is
// the object or the list that the contract defines for it, the same holds inside, also beside an outcome that does
// not carry it and inside a capability that is dropped. An unknown member is passed over whatever it holds.
const ORIGIN = { source_kind: 0, lineage: 0, label: 0, scope: 0, author: 0, applies_to: 0 };
const DEFINED: Record<string, Record<string, unknown>> = {
  bind: {
    request_id: 0, version: 0, handle: 0, scope: { workspace: 0, principal: 0 },
    capabilities: [{ source: 0, operations: [0], candidates: 0, retention: 0 }],
    unsupported: [{ operation: 0, reason: 0 }],
  },
  find: {
    request_id: 0,
    results: [{ source: 0, key: 0, revision: 0, label: 0, provenance: ORIGIN }],
    sources: [{ source: 0, outcome: 0, gap: 0, freshness: 0 }],
  },
  read: { request_id: 0, outcome: 0, revision: 0, key: 0, content: { category: 0, summary: 0, rationale: 0 }, provenance: ORIGIN },
  write: { request_id: 0, outcome: 0, key: 0, revision: 0 },
  capture: { request_id: 0, outcome: 0, work_id: 0, system: 0, prompt: 0, max_output_tokens: 0, lease_ms: 0 },
  reach: { request_id: 0, outcome: 0 },
  end: { request_id: 0, outcome: 0 },
};
function strict(object: Obj, defined: Record<string, unknown>) {
  for (const [key, value] of object.entries) {
    need(key.isWellFormed());
    if (!(key in defined)) continue;
    need(object.all(key).length === 1);
    const inner = defined[key];
    if (typeof value === "string") need(value.isWellFormed());
    else if (value instanceof Obj && inner !== 0 && !Array.isArray(inner)) strict(value, inner as Record<string, unknown>);
    else if (Array.isArray(value) && Array.isArray(inner)) {
      for (const entry of value) {
        if (typeof entry === "string") need(entry.isWellFormed());
        else if (entry instanceof Obj && inner[0] !== 0) strict(entry, inner[0] as Record<string, unknown>);
      }
    }
  }
}

type Kept = Record<string, unknown>;
// One capability as this client keeps it; an entry that is no capability is dropped, and the line stands without it.
function capability(entry: unknown, version: number): Kept[] {
  if (!(entry instanceof Obj)) return [];
  const source = member(entry, "source"), operations = member(entry, "operations");
  const candidates = member(entry, "candidates"), retention = member(entry, "retention");
  if (!name(source) || !Array.isArray(operations)) return [];
  if (candidates !== undefined && typeof candidates !== "boolean") return [];
  if (retention !== undefined && typeof retention !== "string") return [];
  const known = operations.filter((word) => typeof word === "string" && OPERATIONS.has(word));
  const kept: Kept = { source, operations: known };
  if (candidates !== undefined) kept.candidates = candidates;
  if (version >= 2 && ["durable", "reference", "transient"].includes(retention as string)) kept.retention = retention;
  return [kept];
}
function unserved(entry: unknown): Kept[] {
  if (!(entry instanceof Obj)) return [];
  const operation = member(entry, "operation"), reason = member(entry, "reason");
  return name(operation) && typeof reason === "string" ? [{ operation, reason }] : [];
}
// A provenance: the whole of a Read's, or the three members that a Find's result carries under version 2.
function origin(value: unknown, whole_: boolean, version: number): Kept {
  need(value instanceof Obj);
  const from = value as Obj, kept: Kept = {};
  if (whole_) {
    const kind = member(from, "source_kind"), lineage = member(from, "lineage");
    need(text(kind, 0, 4096) && text(lineage, 0, 4096));
    Object.assign(kept, { source_kind: kind, lineage });
    const caution = label(member(from, "label"));
    if (caution !== undefined) kept.label = caution;
  }
  const scope = member(from, "scope");
  need(typeof scope === "string");
  kept.scope = scope;
  if (version >= 2) {
    for (const who of ["author", "applies_to"]) {
      const named = member(from, who);
      if (named === undefined) continue;
      need(text(named, 1, 256));
      kept[who] = named;
    }
  }
  return kept;
}

// A client's reading of one answer line for the pending request: the answer as this client keeps it, "unoffered" for
// a Bind bound at a version that the request did not offer. It throws where the line is undecodable or does not fit.
function reading(answer: Obj, asked: Pending): Kept | "unoffered" {
  const out: Kept = { request_id: member(answer, "request_id") };
  const refused = member(answer, "refusal");
  const sent = (key: string) => asked.body.all(key)[0];
  if (refused === undefined) strict(answer, DEFINED[asked.op] ?? {});
  else strict(answer, { request_id: 0, refusal: 0, versions: 0 });
  if (refused !== undefined) {
    need(typeof refused === "string");
    out.refusal = refused;
    const versions = asked.op === "bind" ? member(answer, "versions") : undefined;
    if (Array.isArray(versions) && versions.length >= 1 && versions.length <= 16) {
      const read = versions.map((entry) => whole(entry, 0, 2 ** 32 - 1));
      if (read.every((entry) => entry !== undefined)) out.versions = read;
    }
    return out;
  }
  const outcome = (known: string[]): string => {
    const word = member(answer, "outcome");
    return typeof word === "string" && known.includes(word) ? word : "unavailable";
  };
  const pair = (): Kept => {
    const key = member(answer, "key"), revision = whole(member(answer, "revision"), 0, REVISIONS);
    need(text(key, 1, 512) && revision !== undefined);
    return { key, revision };
  };
  switch (asked.op) {
    case "bind": {
      const version = whole(member(answer, "version"), 1, 2 ** 32 - 1);
      need(version !== undefined);
      const offered = sent("versions");
      if (!Array.isArray(offered) || !offered.some((entry) => whole(entry, 1, 2 ** 32 - 1) === version)) return "unoffered";
      const handle = member(answer, "handle"), scope = member(answer, "scope"), listed = member(answer, "capabilities");
      need(text(handle, 1, 128) && scope instanceof Obj && Array.isArray(listed));
      const workspace = member(scope as Obj, "workspace"), principal = member(scope as Obj, "principal");
      need(text(workspace, 1, 256) && text(principal, 1, 256));
      const capabilities = (listed as unknown[]).flatMap((entry) => capability(entry, version!));
      Object.assign(out, { version, handle, capabilities, scope: { workspace, principal } });
      const unsupported = version! >= 2 ? member(answer, "unsupported") : undefined;
      if (Array.isArray(unsupported) && unsupported.flatMap(unserved).length > 0) out.unsupported = unsupported.flatMap(unserved);
      return out;
    }
    case "reach":
      return Object.assign(out, { outcome: outcome(["reached", "denied"]) });
    case "end":
      return Object.assign(out, { outcome: outcome(["ended", "denied"]) });
    case "write": {
      out.outcome = outcome(["written", "changed", "missing", "denied"]);
      return out.outcome === "written" || out.outcome === "changed" ? Object.assign(out, pair()) : out;
    }
    case "capture": {
      const form = ["offer", "work", "result"].find((form) => sent(form) !== undefined);
      const words = form === "offer" ? ["accepted"] : form === "work" ? ["idle", "work"] : ["taken", "expired"];
      out.outcome = outcome([...words, "denied"]);
      if (out.outcome !== "work") return out;
      const id = member(answer, "work_id"), system = member(answer, "system"), prompt = member(answer, "prompt");
      const most = whole(member(answer, "max_output_tokens"), 1, REVISIONS), lease = whole(member(answer, "lease_ms"), 0, REVISIONS);
      need(text(id, 1, 128) && text(system, 0, 65536) && text(prompt, 0, 262144) && most !== undefined && lease !== undefined);
      return Object.assign(out, { work_id: id, system, prompt, max_output_tokens: most, lease_ms: lease });
    }
    case "read": {
      out.outcome = outcome(["content", "changed", "missing", "denied"]);
      if (out.outcome === "content") {
        const revision = whole(member(answer, "revision"), 0, REVISIONS), content = member(answer, "content");
        need(revision !== undefined && content instanceof Obj);
        need(revision === whole(sent("revision"), 0, REVISIONS)); // `content` fits at the revision asked for
        const fields: Kept = {};
        for (const field of ["category", "summary", "rationale"]) {
          const value = member(content as Obj, field);
          need(text(value, 0, 524_288));
          fields[field] = value;
        }
        Object.assign(out, { revision, content: fields, provenance: origin(member(answer, "provenance"), true, asked.version) });
      } else if (out.outcome === "changed") {
        const head = pair();
        need(head.key !== sent("key") || head.revision !== whole(sent("revision"), 0, REVISIONS));
        Object.assign(out, head);
      }
      return out;
    }
    case "find": {
      const results = member(answer, "results"), reports = member(answer, "sources");
      need(Array.isArray(results) && Array.isArray(reports));
      const fallback = new Set<unknown>();
      const sources = (reports as unknown[]).map((report) => {
        need(report instanceof Obj);
        const from = report as Obj, source = member(from, "source"), word = member(from, "outcome");
        need(name(source));
        const known = typeof word === "string" && ["complete", "partial", "denied", "unavailable"].includes(word);
        if (!known) fallback.add(source);
        const kept: Kept = { source, outcome: known ? word : "unavailable" };
        if (kept.outcome === "partial") {
          kept.gap = member(from, "gap");
          need(typeof kept.gap === "string");
        }
        if (kept.outcome === "complete" || kept.outcome === "partial") {
          const freshness = member(from, "freshness");
          need(typeof freshness === "string");
          kept.freshness = freshness === "current" ? "current" : "stale";
        }
        return kept;
      });
      const all = (results as unknown[]).map((result) => {
        need(result instanceof Obj);
        const from = result as Obj, source = member(from, "source"), key = member(from, "key");
        const revision = whole(member(from, "revision"), 0, REVISIONS);
        need(name(source) && text(key, 1, 512) && revision !== undefined);
        const kept: Kept = { source, key, revision };
        const caution = label(member(from, "label"));
        if (caution !== undefined) kept.label = caution;
        const provenance = member(from, "provenance");
        if (asked.version >= 2 && provenance !== undefined) kept.provenance = origin(provenance, false, asked.version);
        return kept;
      });
      // Beside an outcome that reads as `unavailable` by its fallback alone, the source's results are left out.
      const found = all.filter((result) => !fallback.has(result.source));
      const asks = sent("sources"), limit = whole(sent("limit"), 1, 32);
      if (Array.isArray(asks) && limit !== undefined) {
        need(found.length <= limit && sources.length === asks.length);
        need(sources.every((report, at) => report.source === asks[at]));
        const seen = new Set<string>();
        for (const result of found) {
          const report = sources.find((report) => report.source === result.source);
          need(report !== undefined && report.outcome !== "denied" && report.outcome !== "unavailable");
          const named = JSON.stringify([result.source, result.key]);
          need(!seen.has(named));
          seen.add(named);
        }
      }
      return Object.assign(out, { results: found, sources });
    }
    default:
      throw new Undecodable(); // of an operation that this client does not know it reads a refusal alone
  }
}

const words = process.argv.slice(2);
if (words.length === 0) {
  process.stderr.write("usage: bun run filter.ts <gateway program> [<argument>...]\n");
  process.exit(2);
}
const gateway = spawn(words[0], words.slice(1), { stdio: ["pipe", "pipe", "inherit"] });
const exited = new Promise<number | null>((resolve) => {
  gateway.on("exit", (code) => resolve(code));
  gateway.on("error", () => resolve(null));
});
gateway.stdin!.on("error", () => {});
const requests = new Lines(process.stdin);
const answers = new Lines(gateway.stdout!);
let ended = false; // the gateway's output has ended
let bound = 1; // the version of the binding that this gateway holds

const write = (answer: unknown) =>
  new Promise<void>((resolve) => process.stdout.write(JSON.stringify(answer) + "\n", () => resolve()));

// What a request line yields: its operation, its body and its request id, by the contract's rule on the id that a
// refusal echoes. A line that yields none is answered here, since no answer to it could be paired.
function yields(line: Buffer | "over"): { op: string; body: Obj; id: string } | undefined {
  if (line === "over") return undefined;
  let value: unknown;
  try {
    value = parse(utf8.decode(line));
  } catch {
    return undefined;
  }
  if (!(value instanceof Obj) || value.entries.length !== 1) return undefined;
  const [op, body] = value.entries[0];
  if (!op.isWellFormed() || !(body instanceof Obj) || body.entries.some(([key]) => !key.isWellFormed())) return undefined;
  const ids = body.all("request_id");
  return ids.length === 1 && text(ids[0], 1, 128) ? { op, body, id: ids[0] } : undefined;
}

// The client's own `unavailable` for a request that has a deadline.
function own(asked: Pending): Kept {
  if (asked.op !== "find") return { request_id: asked.id, outcome: "unavailable" };
  const sources = asked.body.all("sources")[0];
  const reports = Array.isArray(sources) ? sources.map((source) => ({ source, outcome: "unavailable" })) : [];
  return { request_id: asked.id, results: [], sources: reports };
}

// Where `H414_FILTER_LOG` names a file, one line for each request: its operation, its deadline, the milliseconds to
// its answer, and who answered: `gateway`, `own` for this client's `unavailable` at the deadline and the grace,
// `ended` for one behind the end of the gateway's output, `none` for a Bind, a `reach` or an `end` with no answer,
// `itself` for a line that yields no request id.
function note(asked: { op: string; body: Obj } | undefined, from: number, who: string) {
  const file = process.env.H414_FILTER_LOG;
  if (file === undefined) return;
  const deadline = asked === undefined ? "-" : (whole(asked.body.all("deadline_ms")[0], 1, 5000) ?? "-");
  appendFileSync(file, `${asked?.op ?? "-"} deadline=${deadline} ms=${Math.round(performance.now() - from)} ${who}\n`);
}

// Sends one request line and returns its answer by the client rules, or `undefined` where a Bind, a `reach` or an
// `end` has none.
async function serve(asked: Pending, line: Buffer): Promise<Kept | undefined> {
  const timed = ["find", "read", "write", "capture"].includes(asked.op);
  const from = performance.now();
  const none = (who: string) => (note(asked, from, timed ? who : "none"), timed ? own(asked) : undefined);
  if (ended) return none("ended");
  const budget = timed ? (whole(asked.body.all("deadline_ms")[0], 1, 5000) ?? 5000) + GRACE_MS : HOST_WAIT_MS;
  const until = performance.now() + budget;
  gateway.stdin!.write(Buffer.concat([line, Buffer.from("\n")]));
  for (;;) {
    const next = await answers.next(until - performance.now());
    if (next === "late") return none("own");
    if (next === null) {
      ended = true;
      return none("ended");
    }
    if (next === "over") continue;
    try {
      const answer = parse(utf8.decode(next));
      need(answer instanceof Obj);
      const id = member(answer as Obj, "request_id");
      need(id === undefined || typeof id === "string");
      need(id !== undefined || member(answer as Obj, "refusal") !== undefined);
      if (id !== asked.id) continue; // no pending request holds this id
      const read = reading(answer as Obj, asked);
      note(asked, from, read === "unoffered" ? "none" : "gateway");
      return read === "unoffered" ? undefined : read;
    } catch {
      continue; // a line that does not decode, or an answer that does not fit its request, is discarded
    }
  }
}

let status = 0;
for (;;) {
  // Under `H414_END_WITH_GATEWAY`, a second reading of "the program ends as a gateway ends": the program ends where
  // its gateway has ended, with that gateway's status, and serves nothing behind it.
  const gone = process.env.H414_END_WITH_GATEWAY ? answers.end.then(() => "gone" as const) : new Promise<never>(() => {});
  const line = await Promise.race([requests.next(), gone]);
  if (line === "gone") process.exit((await exited) === 0 ? 0 : 1);
  if (line === null || line === "late") break;
  const asked = yields(line);
  if (asked === undefined) {
    note(undefined, performance.now(), "itself");
    await write({ refusal: "malformed_request" });
    continue;
  }
  const answer = await serve({ ...asked, version: bound }, line as Buffer);
  if (answer === undefined) {
    status = 1; // no answer for a Bind, a `reach` or an `end`: none is written, and the program ends
    break;
  }
  if (asked.op === "bind" && typeof answer.version === "number") bound = answer.version;
  await write(answer);
}
gateway.stdin!.end();
const code = await Promise.race([exited, new Promise<null>((resolve) => setTimeout(() => resolve(null), 9000))]);
if (code === null) gateway.kill("SIGKILL");
process.exit(status !== 0 ? status : code === 0 ? 0 : 1);
