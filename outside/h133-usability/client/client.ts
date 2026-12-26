// client.ts: a client of version 1 of the portable contract that stands at one gateway's pipes as its host.
// Written from docs/portable-contract.md at contract-release-1 ("Roles and framing", "Client rules", "Evolution"),
// without reading the reference client or the gateway.

import { type Bound, type Found, type ReadAnswer, type Refusal, decode, head } from "./answers";
import { Lines, parseLine, utf8 } from "./json";
import { type BindRequest, type FindRequest, type ReadRequest, type Request, checkNode, encode } from "./requests";

/** The client's own outcomes of a Bind, which none of Bind's refusal words says. */
export type Own = { kind: "own"; outcome: "no_answer" | "version_not_offered" };
export type BindOutcome = Bound | Refusal | Own;
type Body<T> = Omit<T, "request_id">;
type Pending = {
  op: "bind" | "find" | "read";
  offered?: number[];
  settle: (a: Bound | Found | ReadAnswer | Refusal | Own | "ended" | "cutoff") => void;
  timer: ReturnType<typeof setTimeout>;
};

const GRACE_MS = 250;

export class Gateway {
  private proc: ReturnType<typeof Bun.spawn>;
  private pending = new Map<string, Pending>();
  private sent = 0;
  /** True once the gateway's output has ended, or a write to it or a read from it failed. */
  ended = false;
  /** The sources for which this gateway's bound answer listed `candidates: true`. */
  readonly takes = new Set<string>();
  /** The gateway's exit status. */
  readonly exited: Promise<number>;
  /** Settles once every line of the gateway's output is delivered. */
  readonly drained: Promise<void>;

  /** Starts `cmd` as the gateway with `env` as its whole environment and hands each line of its log to `log`. */
  constructor(cmd: string[], env: Record<string, string>, log: (line: string) => void = () => {}) {
    this.proc = Bun.spawn(cmd, { stdin: "pipe", stdout: "pipe", stderr: "pipe", env });
    this.exited = this.proc.exited;
    this.drained = this.pump(this.proc.stdout as ReadableStream<Uint8Array>, (l) => this.line(l)).then(() => this.end());
    // the gateway waits for no reader of its log, so the log is read while the gateway runs
    void this.pump(this.proc.stderr as ReadableStream<Uint8Array>, (l) => {
      if (l !== undefined) log(utf8(l) ?? "(a log line that is not UTF-8)");
    });
  }

  private async pump(stream: ReadableStream<Uint8Array>, each: (l: Uint8Array | undefined) => void) {
    const lines = new Lines();
    try {
      for await (const chunk of stream) lines.push(chunk, each);
    } catch {
      // a read that fails: the gateway is taken as ended, and no line is owed
      return;
    }
    lines.end(each); // a last line with no line feed is read as any other line is
  }

  /** One line of the gateway's output, by the client rules: whatever does not decode or is not pending is discarded. */
  private line(l: Uint8Array | undefined) {
    if (l === undefined) return; // over the line bound
    const text = utf8(l);
    const root = text === undefined ? undefined : parseLine(text);
    if (root === undefined) return;
    const h = head(root);
    if (h === undefined || h.request_id === undefined) return; // an answer with no request id is never pending
    const p = this.pending.get(h.request_id);
    if (p === undefined) return;
    const answer = h.refusal ?? decode(p.op, root);
    if (answer === undefined) return; // undecodable: the pending request runs on
    this.pending.delete(h.request_id);
    clearTimeout(p.timer);
    if (answer.kind === "bound") {
      if (!p.offered!.includes(answer.version)) {
        // a version the Bind did not offer: the client's own outcome, and this gateway is ended
        p.settle({ kind: "own", outcome: "version_not_offered" });
        this.kill();
        return;
      }
      for (const c of answer.capabilities) if (c.candidates) this.takes.add(c.source);
    }
    p.settle(answer);
  }

  /** The end of the gateway's output: every pending Find and Read is unavailable, and a pending Bind has no answer. */
  private end() {
    this.ended = true;
    for (const [id, p] of this.pending) {
      clearTimeout(p.timer);
      this.pending.delete(id);
      p.settle("ended");
    }
  }

  private send<A>(request: Request, waitMs: number, offered?: number[]): Promise<A | "ended" | "cutoff"> {
    const id = `c${++this.sent}`; // never reused within one gateway process
    request.body.request_id = id;
    const text = encode(request);
    // the client never writes a line over the bound or a value out of its range
    if (Buffer.byteLength(text) > Lines.MAX || !checkNode(parseLine(text), this.takes).ok) {
      throw new RangeError(`the ${request.op} holds a value out of its range, and is not written`);
    }
    if (this.ended) return Promise.resolve("ended");
    return new Promise((resolve) => {
      const settle = resolve as Pending["settle"];
      // the clock starts when the line is handed to be written, whether or not the write has ended
      const timer = setTimeout(() => {
        this.pending.delete(id); // an answer that arrives later is dropped
        settle("cutoff");
      }, waitMs);
      this.pending.set(id, { op: request.op, offered, settle, timer });
      try {
        const sink = this.proc.stdin as import("bun").FileSink;
        sink.write(text + "\n");
        void Promise.resolve(sink.flush()).catch(() => this.end());
      } catch {
        this.end(); // a write that fails: the gateway is taken as ended at once
      }
    });
  }

  /**
   * Bind, which has no deadline: the client waits `waitMs` of its own, and at that bound, or where the build chose
   * a version the Bind did not offer, it ends this gateway. A refused Bind leaves the gateway open to another.
   */
  async bind(b: Body<BindRequest>, waitMs = 45_000): Promise<BindOutcome> {
    const a = await this.send<BindOutcome>({ op: "bind", body: { ...b, request_id: "" } }, waitMs, b.versions);
    if (a === "cutoff") this.kill();
    return a === "ended" || a === "cutoff" ? { kind: "own", outcome: "no_answer" } : a;
  }

  /** One Find. At its deadline and the grace, and behind the end of the gateway's output, the client answers it. */
  async find(f: Body<FindRequest>): Promise<Found | Refusal> {
    const a = await this.send<Found | Refusal>({ op: "find", body: { ...f, request_id: "" } }, f.deadline_ms + GRACE_MS);
    if (a !== "ended" && a !== "cutoff") return a;
    return { kind: "found", results: [], sources: f.sources.map((source) => ({ source, outcome: "unavailable" })) };
  }

  /** One Read, sent as it stands: no Read is answered from content the client holds. */
  async read(r: Body<ReadRequest>): Promise<ReadAnswer | Refusal> {
    const a = await this.send<ReadAnswer | Refusal>({ op: "read", body: { ...r, request_id: "" } }, r.deadline_ms + GRACE_MS);
    return a === "ended" || a === "cutoff" ? { kind: "read", outcome: "unavailable" } : a;
  }

  /** A Read of the caller's that follows `changed` at most three times, then treats the key as unavailable. */
  async readFollowing(r: Body<ReadRequest>): Promise<ReadAnswer | Refusal> {
    let { key, revision } = r;
    for (let follows = 0; ; follows++) {
      const a = await this.read({ ...r, key, revision });
      if (a.kind !== "read" || a.outcome !== "changed") return a;
      if (follows === 3) return { kind: "read", outcome: "unavailable" };
      ({ key, revision } = a);
    }
  }

  /** Ends the gateway by closing its input, behind which it finishes a line it had taken and exits. */
  async close(): Promise<number> {
    try {
      await (this.proc.stdin as import("bun").FileSink).end();
    } catch {
      // its input is closed already
    }
    await this.drained;
    return this.exited;
  }

  /** Ends a gateway the client cannot wait for. */
  kill() {
    this.proc.kill();
    this.end();
  }
}
