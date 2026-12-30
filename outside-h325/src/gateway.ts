// One gateway process and this host's side of its pipes, by the "Client rules" of docs/portable-contract.md:
// answers are paired by request id alone, a line that is not pending or does not decode is discarded, a Find, a Read
// and a `write` are answered by the host itself at the deadline plus 250 ms, and the end of the output answers the rest.
import { appendFileSync } from "node:fs";
import { type Peeked, peek } from "./answers.ts";
import { MAX_LINE } from "./requests.ts";

export const GRACE_MS = 250;
export type Own = "deadline" | "ended" | "wait";
type Pending = { decode: (p: Peeked) => unknown; settle: (v: unknown) => void; own: (why: Own) => unknown; timer: ReturnType<typeof setTimeout> };

export class Gateway {
  private proc: ReturnType<typeof Bun.spawn>;
  private pending = new Map<string, Pending>();
  /// True once the gateway's output has ended, or a write to it has failed.
  ended = false;
  /// Each answer line that the client rules discard, with the rule: kept as evidence, never used.
  discarded: { why: string; line: string }[] = [];
  readonly exited: Promise<number>;
  /// Settles once every answer line that the gateway wrote is read and the end of its output is taken.
  readonly outputDone: Promise<void>;
  private drained: Promise<void>[];

  constructor(command: string[], private logPath?: string, env?: Record<string, string>) {
    this.proc = Bun.spawn(command, { stdin: "pipe", stdout: "pipe", stderr: "pipe", env: env ?? process.env });
    this.exited = this.proc.exited;
    this.outputDone = this.lines(this.proc.stdout as ReadableStream<Uint8Array>, (raw) => this.answer(raw)).then(() => this.outputEnded());
    this.drained = [
      this.outputDone,
      // The gateway drops log lines that nobody reads, so the log is read while the gateway runs.
      this.lines(this.proc.stderr as ReadableStream<Uint8Array>, (raw) => {
        if (this.logPath && raw) appendFileSync(this.logPath, Buffer.concat([raw, Buffer.from("\n")]));
      }),
    ];
  }

  /// Splits a stream at line feeds and keeps at most the line bound of one line; a longer line is `undefined`.
  private async lines(stream: ReadableStream<Uint8Array>, take: (raw: Uint8Array | undefined) => void): Promise<void> {
    let parts: Uint8Array[] = [], held = 0, over = false;
    const flush = () => { take(over ? undefined : Buffer.concat(parts)); parts = []; held = 0; over = false; };
    for await (const chunk of stream) {
      let from = 0;
      for (;;) {
        const at = chunk.indexOf(10, from);
        const piece = chunk.subarray(from, at < 0 ? chunk.length : at);
        if (held + piece.length > MAX_LINE - 1) { over = true; parts = []; } else if (!over) parts.push(piece);
        held += piece.length;
        if (at < 0) break;
        flush();
        from = at + 1;
      }
    }
    if (held > 0) flush(); // a last line with no line feed is read as any other line is
  }

  /// Keeps a discarded line and its rule, and writes both to the file that H325_DISCARD_LOG names, as evidence.
  private discard(why: string, line: string): void {
    this.discarded.push({ why, line });
    if (process.env.H325_DISCARD_LOG) appendFileSync(process.env.H325_DISCARD_LOG, JSON.stringify({ why, line }) + "\n");
  }

  private answer(raw: Uint8Array | undefined): void {
    // Each answer line as the gateway wrote it, for the audit of its members against the document.
    if (process.env.H325_ANSWER_LOG && raw) appendFileSync(process.env.H325_ANSWER_LOG, Buffer.concat([raw, Buffer.from("\n")]));
    if (raw === undefined) { this.discard("over the line bound", ""); return; }
    let line: string;
    try { line = new TextDecoder("utf-8", { fatal: true }).decode(raw); } catch { this.discard("not UTF-8", ""); return; }
    const got = peek(line);
    const waits = got?.id === undefined ? undefined : this.pending.get(got.id);
    if (!got || !waits) { this.discard(got ? (got.id === undefined ? "no request id" : "not pending") : "undecodable", line.slice(0, 2000)); return; }
    const read = waits.decode(got);
    if (read === undefined) { this.discard("does not decode or does not fit its request", line.slice(0, 2000)); return; }
    this.settle(got.id!, read);
  }

  private settle(id: string, value: unknown): void {
    const waits = this.pending.get(id);
    if (!waits) return;
    clearTimeout(waits.timer);
    this.pending.delete(id);
    waits.settle(value);
  }

  private outputEnded(): void {
    this.ended = true;
    for (const [id, waits] of [...this.pending]) this.settle(id, waits.own("ended"));
  }

  /// Hands one line to be written and waits for its answer, the host's own wait `waitMs` counted from the hand-off.
  send<T>(id: string, line: string, waitMs: number, decode: (p: Peeked) => T | undefined, own: (why: Own) => T, onWait: Own = "deadline"): Promise<T> {
    if (this.ended) return Promise.resolve(own("ended"));
    return new Promise<T>((resolve) => {
      const timer = setTimeout(() => this.settle(id, own(onWait)), waitMs);
      this.pending.set(id, { decode, settle: resolve as (v: unknown) => void, own, timer });
      try {
        const sink = this.proc.stdin as import("bun").FileSink;
        sink.write(line + "\n");
        sink.flush();
      } catch {
        this.outputEnded(); // a client whose own write fails may take the gateway as ended at once
      }
    });
  }

  /// Ends the gateway by closing its input, and gives its exit status once its output and its log are read.
  async close(): Promise<number> {
    try { await (this.proc.stdin as import("bun").FileSink).end(); } catch { /* the input is closed already */ }
    const status = await this.exited;
    await Promise.all(this.drained);
    return status;
  }

  kill(): void { this.proc.kill(); }
}
