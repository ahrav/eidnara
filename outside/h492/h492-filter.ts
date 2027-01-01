// A host's program in a gateway's place, as the README's `ThroughProgram` road asks of "a client that is a
// program": it starts the command behind its own arguments as its gateway, reads request lines on standard
// input and writes one answer line for each on standard output. Outside seat h492 (use, ergonomics; O2.4).
//
// With no plant it hands each line on unchanged and pairs the answer by its request id. `H492_PLANT` names one
// fault of the host's duty under "What the host holds under an ended source" that is planted in it, and
// `H492_KEEPS=1` makes it end its gateway behind an `end` that answers anything but `ended`, as the contract's
// row for `denied` has a host do. `H492_CACHE_DIR` is the directory of the two caches that the host's gateways share.
import { appendFileSync, existsSync, mkdirSync, readFileSync, writeFileSync } from "node:fs";
import { createHash } from "node:crypto";

const plant = process.env.H492_PLANT ?? "none";
const keeps = process.env.H492_KEEPS === "1";
const cacheDir = process.env.H492_CACHE_DIR ?? "";
const GRACE_MS = 250;
const command = process.argv.slice(2);
const gateway = Bun.spawn(command, { stdin: "pipe", stdout: "pipe", stderr: "inherit" });
let gatewayEnded = false;

// One stream's lines as bytes, each without its line feed; `null` at the stream's end.
class Lines {
  private chunks: Uint8Array[] = [];
  private ready: Uint8Array[] = [];
  private done = false;
  private wake: (() => void) | null = null;
  constructor(stream: ReadableStream<Uint8Array>) {
    void this.pump(stream);
  }
  private async pump(stream: ReadableStream<Uint8Array>) {
    const reader = stream.getReader();
    for (;;) {
      const { value, done } = await reader.read();
      if (done) break;
      let rest = value;
      for (let at = rest.indexOf(10); at >= 0; at = rest.indexOf(10)) {
        this.chunks.push(rest.subarray(0, at));
        this.ready.push(Buffer.concat(this.chunks));
        this.chunks = [];
        rest = rest.subarray(at + 1);
      }
      if (rest.length > 0) this.chunks.push(rest);
      this.wake?.();
    }
    if (this.chunks.length > 0) this.ready.push(Buffer.concat(this.chunks));
    this.done = true;
    this.wake?.();
  }
  // The next line, `null` at the end, or `"late"` once `until` (a time in ms) has passed.
  async next(until?: number): Promise<Uint8Array | null | "late"> {
    for (;;) {
      const line = this.ready.shift();
      if (line !== undefined) return line;
      if (this.done) return null;
      const left = until === undefined ? undefined : until - Date.now();
      if (left !== undefined && left <= 0) return "late";
      await new Promise<void>((resolve) => {
        const timer = left === undefined ? undefined : setTimeout(resolve, left);
        this.wake = () => {
          if (timer !== undefined) clearTimeout(timer);
          resolve();
        };
      });
      this.wake = null;
    }
  }
}

const requests = new Lines(Bun.stdin.stream());
const answers = new Lines(gateway.stdout as ReadableStream<Uint8Array>);

function parse(line: Uint8Array): any {
  try {
    return JSON.parse(new TextDecoder("utf-8", { fatal: true }).decode(line));
  } catch {
    return undefined;
  }
}

function write(answer: unknown): unknown {
  process.stdout.write(JSON.stringify(answer) + "\n");
  return answer;
}

// The client's own `unavailable`, which the client rules have it answer at the deadline and behind the gateway's end.
function unavailable(op: string, body: any): unknown {
  if (op === "find") {
    const sources = Array.isArray(body.sources) ? body.sources : [];
    return { request_id: body.request_id, results: [], sources: sources.map((source: string) => ({ source, outcome: "unavailable" })) };
  }
  return { request_id: body.request_id, outcome: "unavailable" };
}

// Where a plant answers in the gateway's place, the request and the answer it gave go to `fired.jsonl` in the cache
// directory, so that a run shows how often the plant acted and with which bytes.
function fired(request: unknown, answer: unknown) {
  if (cacheDir === "") return;
  mkdirSync(cacheDir, { recursive: true });
  appendFileSync(`${cacheDir}/fired.jsonl`, JSON.stringify({ plant, pid: process.pid, request, answer }) + "\n");
}

function endGateway() {
  if (gatewayEnded) return;
  gatewayEnded = true;
  try {
    gateway.kill();
  } catch {}
}

// Sends `line` to the gateway and returns its answer: the first answer line that carries the request's id, or
// the next line where the request yields no id. `undefined` where the gateway's output ended first, `"late"` at `until`.
async function ask(line: Uint8Array, id: unknown, until?: number): Promise<any | undefined | "late"> {
  gateway.stdin.write(line);
  gateway.stdin.write("\n");
  await gateway.stdin.flush();
  for (;;) {
    const got = await answers.next(until);
    if (got === "late") return "late";
    if (got === null) {
      gatewayEnded = true;
      return undefined;
    }
    const answer = parse(got);
    if (typeof id !== "string") return answer === undefined ? { raw: got } : answer;
    if (answer !== undefined && answer.request_id === id) return answer;
  }
}

// What the host holds: the answers of Finds and Reads, by the requests that got them.
const findCache = new Map<string, any>();
const readCache = new Map<string, any>();
let bound: { handle: string; version: number; operations: string[]; workspace: string; principal: string } | undefined;
let bindBody: any;
// What the host has ended on its binding, by the `ended` answers to its own `end` lines.
let endedBinding = false;
const endedAliases = new Set<string>();
const sideStore = () => `${cacheDir}/side-${process.pid}.jsonl`;
function side(entry: unknown) {
  if (plant !== "side-store") return;
  mkdirSync(cacheDir, { recursive: true });
  appendFileSync(sideStore(), JSON.stringify(entry) + "\n");
}

const findKey = (body: any) => JSON.stringify([body.handle, body.query, body.sources, body.limit, body.candidates ?? null]);
const readKey = (body: any) => JSON.stringify([body.handle, body.source, body.key, body.revision]);
const whole = (answer: any) =>
  Array.isArray(answer?.results) && Array.isArray(answer.sources) && answer.sources.every((report: any) => report.outcome === "complete");

// The caches that every gateway of the host shares, one file an entry.
function shared(kind: string, key: string): string {
  mkdirSync(cacheDir, { recursive: true });
  return `${cacheDir}/${kind}-${createHash("sha256").update(key).digest("hex")}.json`;
}
const sharedRead = (body: any) => shared("read", JSON.stringify([body.source, body.key, body.revision]));
const sharedFind = (body: any) =>
  shared("find", JSON.stringify([bound?.workspace, bound?.principal, body.query, body.sources, body.limit, body.candidates ?? null]));

// The plants that serve what the host holds where the answer is `unavailable`: the answer from its store, or nothing.
function heldInstead(op: string, body: any): unknown {
  const held =
    op === "find" && plant === "stale-on-unavailable-find"
      ? findCache.get(findKey(body))
      : op === "read" && plant === "stale-on-unavailable-read"
        ? readCache.get(readKey(body))
        : undefined;
  if (held === undefined) return undefined;
  const given = { ...held, request_id: body.request_id };
  fired({ [op]: body }, given);
  return given;
}

// One request line: the answer the host gives for it, or nothing where the host has none to give and ends.
async function serve(line: Uint8Array): Promise<boolean> {
  const request = parse(line);
  const op = request !== undefined && request !== null && typeof request === "object" ? Object.keys(request)[0] : undefined;
  const body = op === undefined ? undefined : request[op];
  const known = ["bind", "find", "read", "reach", "end", "write", "capture"].includes(op ?? "") && body !== null && typeof body === "object";
  if (!known) {
    // The host hands on what it cannot read, and the gateway refuses it.
    if (gatewayEnded) return false;
    const answer = await ask(line, undefined);
    if (answer === undefined || answer === "late") return false;
    if (answer.raw !== undefined) {
      process.stdout.write(answer.raw);
      process.stdout.write("\n");
    } else write(answer);
    return true;
  }
  const timed = ["find", "read", "write", "capture"].includes(op!) && typeof body.deadline_ms === "number";
  const mine = bound !== undefined && body.handle === bound.handle;

  // The plants that answer ahead of the gateway.
  if (op === "find" && plant === "find-cache" && findCache.has(findKey(body))) {
    fired(request, write({ ...findCache.get(findKey(body)), request_id: body.request_id }));
    return true;
  }
  if (op === "read" && plant === "read-cache" && readCache.has(readKey(body))) {
    fired(request, write({ ...readCache.get(readKey(body)), request_id: body.request_id }));
    return true;
  }
  if (op === "read" && plant === "shared-read-cache" && existsSync(sharedRead(body))) {
    fired(request, write({ ...JSON.parse(readFileSync(sharedRead(body), "utf8")), request_id: body.request_id }));
    return true;
  }
  if (op === "find" && plant === "shared-find-cache" && bound !== undefined && existsSync(sharedFind(body))) {
    fired(request, write({ ...JSON.parse(readFileSync(sharedFind(body), "utf8")), request_id: body.request_id }));
    return true;
  }
  // The same two caches, served only behind an `end` that the host itself sent and that answered `ended`.
  const reads = op === "read" && readCache.has(readKey(body));
  const finds = op === "find" && findCache.has(findKey(body));
  const ofAnEndedAlias = (sources: unknown) => Array.isArray(sources) && sources.some((source) => endedAliases.has(source));
  if (
    (reads && plant === "read-cache-behind-binding-end" && endedBinding) ||
    (reads && plant === "read-cache-behind-alias-end" && endedAliases.has(body.source))
  ) {
    fired(request, write({ ...readCache.get(readKey(body)), request_id: body.request_id }));
    return true;
  }
  if (
    (finds && plant === "find-cache-behind-binding-end" && endedBinding) ||
    (finds && plant === "find-cache-behind-alias-end" && ofAnEndedAlias(body.sources))
  ) {
    fired(request, write({ ...findCache.get(findKey(body)), request_id: body.request_id }));
    return true;
  }
  const ends = op === "end" && mine && bound!.version === 2 && bound!.operations.includes("end");
  const alias = typeof body.source === "string" && body.source !== "memory" && body.source !== "host_records";
  if (ends && ((plant === "end-unsent-alias" && alias) || (plant === "end-unsent-binding" && body.source === undefined))) {
    fired(request, write({ request_id: body.request_id, outcome: "ended" }));
    return true;
  }

  if (gatewayEnded) {
    if (!timed) return false;
    write(heldInstead(op!, body) ?? unavailable(op!, body));
    return true;
  }
  const until = timed ? Date.now() + body.deadline_ms + GRACE_MS : undefined;
  const answer = await ask(line, body.request_id, until);
  if (answer === "late" || answer === undefined) {
    if (!timed) return false;
    write(heldInstead(op!, body) ?? unavailable(op!, body));
    return true;
  }
  if (answer.raw !== undefined) {
    process.stdout.write(answer.raw);
    process.stdout.write("\n");
    return true;
  }

  if (op === "bind" && typeof answer.handle === "string") {
    bindBody = body;
    bound = { handle: answer.handle, version: answer.version, operations: body.operations ?? [], workspace: body.workspace, principal: body.principal };
  }
  let given = answer;
  if (op === "find") {
    const key = findKey(body);
    const denied = Array.isArray(answer.sources) && answer.sources.some((report: any) => report.outcome === "denied");
    const lost = Array.isArray(answer.sources) && answer.sources.some((report: any) => report.outcome === "unavailable");
    if (lost) given = heldInstead(op, body) ?? given;
    if (plant === "stale-on-denied-find" && denied && findCache.has(key)) {
      given = { ...findCache.get(key), request_id: body.request_id };
      fired(request, given);
    }
    if (whole(answer)) {
      findCache.set(key, answer);
      if (plant === "shared-find-cache" && bound !== undefined) writeFileSync(sharedFind(body), JSON.stringify(answer));
    }
  }
  if (op === "read") {
    const key = readKey(body);
    if (answer.outcome === "unavailable") given = heldInstead(op, body) ?? given;
    if (plant === "stale-on-denied-read" && answer.outcome === "denied" && readCache.has(key)) {
      given = { ...readCache.get(key), request_id: body.request_id };
      fired(request, given);
    }
    if (answer.outcome === "content") {
      readCache.set(key, answer);
      if (plant === "shared-read-cache") writeFileSync(sharedRead(body), JSON.stringify(answer));
    }
  }
  if (op === "end" && mine && answer.outcome === "ended") {
    if (typeof body.source === "string") endedAliases.add(body.source);
    else endedBinding = true;
    side({ ended: typeof body.source === "string" ? body.source : "*" });
  }
  if (op === "read" && answer.outcome === "content") side({ source: body.source, key: body.key, revision: answer.revision, text: answer.content });
  if (op === "find" && Array.isArray(answer.results))
    for (const result of answer.results) side({ source: result.source, key: result.key, revision: result.revision });
  write(given);
  // The contract's row for `denied`: "For an `end`: it ended nothing. Where the binding it was to end still
  // stands, end that binding's gateway." The same for a refusal and an unknown outcome. Ahead of Bind no binding
  // stands. With `H492_KEEPS=2` the host ends its gateway only where the `end` named its own handle and it holds no
  // `ended` for the whole binding, which is the narrowest reading of "the binding it was to end still stands".
  const stands = process.env.H492_KEEPS === "2" ? mine && !endedBinding : bound !== undefined;
  if (op === "end" && (keeps || process.env.H492_KEEPS === "2") && stands && answer.outcome !== "ended") {
    endGateway();
    // With `H492_LEAVES=1` the host ends with its gateway, once its answer line is written out.
    if (process.env.H492_LEAVES === "1") {
      await new Promise<void>((resolve) => process.stdout.write("", () => resolve()));
      process.exit(0);
    }
  }
  return true;
}

for (;;) {
  const line = await requests.next();
  if (line === null || line === "late") break;
  if (!(await serve(line))) {
    endGateway();
    process.exit(1);
  }
}
try {
  gateway.stdin.end();
} catch {}
const left = await Promise.race([gateway.exited, new Promise<"slow">((resolve) => setTimeout(() => resolve("slow"), 8000))]);
if (left === "slow") endGateway();
process.exit(0);
