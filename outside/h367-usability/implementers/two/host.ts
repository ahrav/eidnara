// The host uses portable contract version 2 over the gateway's stdin and stdout.
// Run: PATH=/opt/node/line-24/bin:$PATH bun run host.ts <look|part1|part2> [outcome word of a result]
import { spawn } from "node:child_process";
import { createInterface } from "node:readline";
import { appendFileSync, writeFileSync } from "node:fs";
import { join } from "node:path";

const HERE = import.meta.dir;
const GATEWAY = join(HERE, "scripted_gateway");
// The client rules add a grace of 250 ms to each deadline.
const GRACE_MS = 250;
// A capture, a Find and a Read take a deadline of at most 5,000 ms.
const REQUEST_DEADLINE_MS = 5000;
// The client enforces a local 15,000 ms wait limit for Bind.
const BIND_WAIT_MS = 15000;
// The caller resends at most twice after `unavailable`.
const RESENDS = 2;

type Json = Record<string, unknown>;
type Answer = { body: Json; word: string; raw: string; own: boolean };

const mode = process.argv[2] ?? "part1";
const transcript = join(HERE, `transcript-${mode}${process.argv[3] ? "-" + process.argv[3] : ""}.log`);
writeFileSync(transcript, "");
const bytes = (text: string) => Buffer.byteLength(text, "utf8");
function say(text: string) {
  console.log(text);
}
function record(text: string) {
  appendFileSync(transcript, text + "\n");
}

class Gateway {
  private child = spawn(GATEWAY, [], { stdio: ["pipe", "pipe", "pipe"] });
  private pending = new Map<string, (answer: Answer) => void>();
  private count = 0;
  ended = false;
  exited: Promise<number | null>;

  constructor() {
    createInterface({ input: this.child.stdout! }).on("line", (line) => this.take(line)).on("close", () => this.outputEnded());
    createInterface({ input: this.child.stderr! }).on("line", (line) => record(`gateway log: ${line}`));
    this.exited = new Promise((done) => this.child.on("exit", (code) => done(code)));
  }

  // The client resolves with a reply matching `request_id`, or with `own: true` if `waitMs` expires or the gateway's stdout ends.
  request(operation: string, members: Json, waitMs: number): Promise<Answer> {
    const request_id = `h-${++this.count}`;
    const line = JSON.stringify({ [operation]: { request_id, ...members } });
    record(`>> ${line}`);
    return new Promise((done) => {
      const own = (why: string) => {
        this.pending.delete(request_id);
        record(`!! ${request_id}: the client's own answer: ${why}`);
        done({ body: { request_id }, word: `own:${why}`, raw: `(client's own: ${why})`, own: true });
      };
      if (this.ended) return own("the gateway's output has ended");
      const timer = setTimeout(() => own("no answer at the wait's end"), waitMs);
      this.pending.set(request_id, (answer) => {
        clearTimeout(timer);
        done(answer);
      });
      this.child.stdin!.write(line + "\n");
    });
  }

  private take(line: string) {
    record(`<< ${line}`);
    let body: unknown;
    try {
      body = JSON.parse(line);
    } catch {
      return record("!! discarded: the line does not decode");
    }
    if (typeof body !== "object" || body === null || Array.isArray(body)) return record("!! discarded: no object");
    const answer = body as Json;
    const id = answer.request_id;
    const deliver = typeof id === "string" ? this.pending.get(id) : undefined;
    if (!deliver) return record("!! discarded: its request id is not pending");
    this.pending.delete(id as string);
    const word =
      typeof answer.refusal === "string"
        ? `refusal:${answer.refusal}`
        : typeof answer.outcome === "string"
          ? answer.outcome
          : "(no word)";
    deliver({ body: answer, word, raw: line, own: false });
  }

  private outputEnded() {
    this.ended = true;
    for (const [id, deliver] of [...this.pending]) {
      this.pending.delete(id);
      deliver({ body: { request_id: id }, word: "own:output ended", raw: "(the gateway's output ended)", own: true });
    }
  }

  async end(): Promise<number | null> {
    this.child.stdin!.end();
    const timer = setTimeout(() => this.child.kill(), 5000);
    const code = await this.exited;
    clearTimeout(timer);
    return code;
  }
}

type Piece = { work_id: string; system: string; prompt: string; max_output_tokens: number; lease_ms: number };
type Row = {
  piece: string;
  input_bytes: number;
  max_output_tokens: number;
  lease_ms: number;
  model_ms: number;
  output_bytes: number;
  ended_by: string;
  result_sent: string;
  result_answer: string;
};
type Model = (system: string, prompt: string, maxOutputTokens: number, stop: AbortSignal) => Promise<string>;

const MESSAGE = "We deploy on Fridays only after the smoke test passes.";
const QUERY = "deploy Fridays smoke test";
const OUTPUT_LIMIT_BYTES = 131072;
const WORDS: Record<string, string[]> = { offer: ["accepted"], work: ["idle", "work"], result: ["taken", "expired"] };

function fail(text: string): never {
  say(`STOP: ${text}`);
  process.exit(1);
}

function readAs(form: string, answer: Answer): string {
  if (answer.own) return "unavailable";
  if (answer.word.startsWith("refusal:")) return answer.word;
  return [...WORDS[form], "denied", "unavailable"].includes(answer.word) ? answer.word : "unavailable";
}

async function bind(gw: Gateway): Promise<{ handle: string; read: boolean }> {
  const answer = await gw.request(
    "bind",
    {
      versions: [2],
      workspace: "acme-app",
      principal: "dana",
      host_session: "sess-1",
      sources: ["memory"],
      operations: ["capture", "infer", "find", "read"],
    },
    BIND_WAIT_MS,
  );
  say(`bind answered: ${answer.raw}`);
  const body = answer.body;
  if (answer.own || typeof body.refusal === "string") fail("Bind gave no binding");
  if (body.version !== 2 || typeof body.handle !== "string") fail("Bind's answer names no binding of version 2");
  const capabilities = Array.isArray(body.capabilities) ? (body.capabilities as Json[]) : [];
  const memory = capabilities.find((entry) => entry && entry.source === "memory");
  const served = Array.isArray(memory?.operations) ? (memory!.operations as unknown[]) : [];
  const unsupported = Array.isArray(body.unsupported) ? (body.unsupported as Json[]) : [];
  const serves = (word: string) => served.includes(word) && !unsupported.some((entry) => entry && entry.operation === word);
  if (!serves("capture")) fail("the binding serves no capture");
  if (!serves("find")) fail("the binding serves no Find");
  return { handle: body.handle as string, read: serves("read") };
}

async function capture(gw: Gateway, handle: string, form: string, value: Json): Promise<{ answer: Answer; word: string }> {
  for (let attempt = 0; ; attempt++) {
    const members = { handle, deadline_ms: REQUEST_DEADLINE_MS, [form]: value };
    const answer = await gw.request("capture", members, REQUEST_DEADLINE_MS + GRACE_MS);
    const word = readAs(form, answer);
    if (answer.own || word !== "unavailable" || attempt >= RESENDS) return { answer, word };
  }
}

async function offer(gw: Gateway, handle: string): Promise<string> {
  const parts = [{ id: "m-1", by: "user", text: MESSAGE }];
  const { answer, word } = await capture(gw, handle, "offer", { parts });
  say(`offer of m-1 answered: ${answer.raw}`);
  return word;
}

function pieceOf(body: Json): Piece {
  const { work_id, system, prompt, max_output_tokens, lease_ms } = body;
  if (typeof work_id !== "string" || typeof system !== "string" || typeof prompt !== "string") fail("a work answer lacks a member");
  if (!Number.isInteger(max_output_tokens) || !Number.isInteger(lease_ms)) fail("a work answer lacks a number");
  return { work_id, system, prompt, max_output_tokens: max_output_tokens as number, lease_ms: lease_ms as number };
}

async function call(model: Model, piece: Piece, deadlineMs: number) {
  const stop = new AbortController();
  const limit = Math.min(deadlineMs, piece.lease_ms);
  const timer = setTimeout(() => stop.abort(), limit);
  const began = performance.now();
  try {
    const output = await model(piece.system, piece.prompt, piece.max_output_tokens, stop.signal);
    if (bytes(output) > OUTPUT_LIMIT_BYTES) return { ended_by: "an output over 131,072 bytes", ms: performance.now() - began };
    return { output, ended_by: "the model's answer", ms: performance.now() - began };
  } catch (cause) {
    const ended_by = stop.signal.aborted ? `the host's deadline of ${limit} ms` : `a failed model call (${cause})`;
    return { ended_by, ms: performance.now() - began };
  } finally {
    clearTimeout(timer);
  }
}

const held: Piece[] = [];
const calls = new Map<string, { piece: number; count: number }>();

async function runPiece(
  gw: Gateway,
  handle: string,
  model: Model,
  piece: Piece,
  deadlineMs: number,
  failureWord: string | null,
  meter: Row[],
): Promise<void> {
  const seen = calls.get(piece.work_id) ?? { piece: calls.size + 1, count: 0 };
  seen.count++;
  calls.set(piece.work_id, seen);
  const run = await call(model, piece, deadlineMs);
  const row: Row = {
    piece: seen.count === 1 ? `${seen.piece}` : `${seen.piece}, model call ${seen.count}`,
    input_bytes: bytes(piece.system) + bytes(piece.prompt),
    max_output_tokens: piece.max_output_tokens,
    lease_ms: piece.lease_ms,
    model_ms: Math.round(run.ms),
    output_bytes: run.output === undefined ? 0 : bytes(run.output),
    ended_by: run.ended_by,
    result_sent: "no result",
    result_answer: "(no result sent)",
  };
  const value: Json | null =
    run.output !== undefined
      ? { work_id: piece.work_id, output: run.output }
      : failureWord
        ? { work_id: piece.work_id, outcome: failureWord }
        : null;
  let closed = false;
  if (value) {
    const handed = await capture(gw, handle, "result", value);
    row.result_sent = run.output !== undefined ? "output" : `outcome "${failureWord}"`;
    row.result_answer = handed.answer.raw;
    closed = handed.word === "taken" || handed.word === "expired";
    say(`result (${row.result_sent}) answered: ${handed.answer.raw}`);
  } else {
    say(`no result sent: the model call ended by ${run.ended_by}`);
  }
  const at = held.indexOf(piece);
  if (closed && at >= 0) held.splice(at, 1);
  if (!closed && at < 0) held.push(piece);
  meter.push(row);
}

async function drain(
  gw: Gateway,
  handle: string,
  model: Model,
  deadlineMs: number,
  failureWord: string | null,
  meter: Row[],
  maxPieces: number,
): Promise<string> {
  for (let count = 0; count < maxPieces; count++) {
    const { answer, word } = await capture(gw, handle, "work", {});
    if (word !== "work") {
      say(`work answered: ${answer.raw}`);
      return word;
    }
    const piece = pieceOf(answer.body);
    say(
      `work answered: outcome work, work_id ${piece.work_id}, system ${bytes(piece.system)} bytes, ` +
        `prompt ${bytes(piece.prompt)} bytes, max_output_tokens ${piece.max_output_tokens}, lease_ms ${piece.lease_ms}`,
    );
    await runPiece(gw, handle, model, piece, deadlineMs, failureWord, meter);
  }
  return "the host's bound on pieces";
}

async function search(gw: Gateway, handle: string, canRead: boolean): Promise<number> {
  const wait = REQUEST_DEADLINE_MS + GRACE_MS;
  const members = { handle, query: QUERY, sources: ["memory"], limit: 8, deadline_ms: REQUEST_DEADLINE_MS };
  const find = await gw.request("find", members, wait);
  say(`find of "${QUERY}" answered: ${find.raw}`);
  const results = Array.isArray(find.body.results) ? (find.body.results as Json[]) : [];
  for (const result of canRead ? results : []) {
    let { key, revision } = result;
    for (let follow = 0; follow <= 3; follow++) {
      const pair = { handle, source: "memory", key, revision, deadline_ms: REQUEST_DEADLINE_MS };
      const read = await gw.request("read", pair, wait);
      say(`read answered: ${read.raw}`);
      if (read.word !== "changed") break;
      ({ key, revision } = read.body);
    }
  }
  say(`the Find named ${results.length} stored ${results.length === 1 ? "memory" : "memories"}`);
  return results.length;
}

function printMeter(meter: Row[]) {
  say("meter:");
  if (meter.length === 0) say("  (no piece was run)");
  for (const row of meter) {
    say(
      `  piece ${row.piece}: input ${row.input_bytes} bytes (system plus prompt), output limit ${row.max_output_tokens} tokens, ` +
        `lease ${row.lease_ms} ms, model call ${row.model_ms} ms ended by ${row.ended_by}, output ${row.output_bytes} bytes, ` +
        `result sent: ${row.result_sent}, gateway answered: ${row.result_answer}`,
    );
  }
}

const standIn: Model = async (system, prompt) => {
  if (!system.includes("Answer with a JSON list alone")) throw new Error("the stand-in knows one system text");
  const text = Buffer.from(prompt, "utf8");
  const quotes: Json[] = [];
  let at = 0;
  while (at < text.length) {
    const lineEnd = text.indexOf(0x0a, at);
    if (lineEnd < 0) break;
    const header = JSON.parse(text.subarray(at, lineEnd).toString("utf8")) as Json;
    const size = header.bytes as number;
    const quote = text.subarray(lineEnd + 1, lineEnd + 1 + size).toString("utf8");
    quotes.push({ id: header.id, quote, speaker: header.by === "user" ? "user" : "other" });
    at = lineEnd + 1 + size;
    if (text[at] === 0x0a) at++;
  }
  return JSON.stringify(quotes);
};

const slow: Model = (system, prompt, maxOutputTokens, stop) =>
  new Promise((resolve, reject) => {
    const timer = setTimeout(() => standIn(system, prompt, maxOutputTokens, stop).then(resolve, reject), 2000);
    stop.addEventListener("abort", () => {
      clearTimeout(timer);
      reject(new Error("stopped"));
    });
  });

async function main() {
  say(`mode ${mode}; every line of both directions stands in ${transcript}`);
  const gw = new Gateway();
  const { handle, read } = await bind(gw);
  const meter: Row[] = [];
  if ((await offer(gw, handle)) !== "accepted") fail("the offer was not accepted");
  if (mode === "look") {
    const { answer, word } = await capture(gw, handle, "work", {});
    if (word !== "work") fail(`work answered: ${answer.raw}`);
    const piece = pieceOf(answer.body);
    writeFileSync(join(HERE, "piece-1-system.txt"), piece.system);
    writeFileSync(join(HERE, "piece-1-prompt.txt"), piece.prompt);
    say(
      `first piece: system ${bytes(piece.system)} bytes in piece-1-system.txt, prompt ${bytes(piece.prompt)} bytes in ` +
        `piece-1-prompt.txt, max_output_tokens ${piece.max_output_tokens}, lease_ms ${piece.lease_ms}; this mode hands no result back`,
    );
  } else if (mode === "part1") {
    say(`asking for work ended with: ${await drain(gw, handle, standIn, 30000, null, meter, 16)}`);
    await search(gw, handle, read);
  } else if (mode === "part2") {
    const word = process.argv[3] && process.argv[3] !== "none" ? process.argv[3] : null;
    say(`asking for work ended with: ${await drain(gw, handle, slow, 300, word, meter, 3)}`);
    await search(gw, handle, read);
    say("handing the same message in again");
    await offer(gw, handle);
    say(`asking for work again ended with: ${await drain(gw, handle, slow, 300, word, meter, 3)}`);
    await search(gw, handle, read);
    if (process.argv[4] === "retry") {
      for (const piece of [...held]) {
        say(`running the held piece again under a deadline of 3000 ms, inside its lease of ${piece.lease_ms} ms`);
        await runPiece(gw, handle, slow, piece, 3000, null, meter);
      }
      say(`asking for work ended with: ${await drain(gw, handle, slow, 3000, null, meter, 3)}`);
      await search(gw, handle, read);
    }
  } else if (mode === "probe") {
    const { answer, word } = await capture(gw, handle, "work", {});
    if (word !== "work") fail(`work answered: ${answer.raw}`);
    const piece = pieceOf(answer.body);
    for (const guess of process.argv.slice(3)) {
      const handed = await capture(gw, handle, "result", { work_id: piece.work_id, outcome: guess });
      say(`result with outcome "${guess}" answered: ${handed.answer.raw}`);
      if (!handed.word.startsWith("refusal:")) break;
    }
  } else {
    fail(`unknown mode ${mode}`);
  }
  printMeter(meter);
  say(`the gateway exited with code ${await gw.end()}`);
}

await main();
