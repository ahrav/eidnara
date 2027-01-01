// Seat h484 (explore, fields): a plain client of the gateway, in its tool mode and without it.
// It writes one line, reads one line, and keeps both, byte for byte, in a transcript.
// No product code: it speaks what a client of the Model Context Protocol speaks, and for a gateway without
// `--tools` the contract's request lines.
import { appendFileSync, writeFileSync } from "node:fs";

export const S = "/data/tsw/tmp/h484.vQjcgy";

export type Line = Record<string, unknown>;

export class Peer {
  private proc: ReturnType<typeof Bun.spawn>;
  private reader: ReadableStreamDefaultReader<Uint8Array>;
  private held = "";
  private next = 0;
  public sent = 0;

  constructor(
    private name: string,
    private transcript: string,
    bin: string,
    root: string,
    args: string[],
  ) {
    const env = {
      PATH: "/usr/bin:/bin",
      HOME: `${S}/home`,
      XDG_CONFIG_HOME: `${S}/home/.config`,
      XDG_DATA_HOME: `${S}/${root}`,
    };
    this.proc = Bun.spawn([`${S}/bin/${bin}`, ...args], {
      env,
      stdin: "pipe",
      stdout: "pipe",
      stderr: Bun.file(`${transcript}.${name}.err`),
    });
    this.reader = (this.proc.stdout as ReadableStream<Uint8Array>).getReader();
    this.note(`# ${name}: ${bin} ${args.map((a) => (a.includes(" ") || a.includes("{") ? `'${a}'` : a)).join(" ")}`);
  }

  note(text: string) {
    appendFileSync(this.transcript, `${text}\n`);
  }

  /// One line out and, where `answered`, one line back; `null` where the output ended.
  async line(text: string, answered = true): Promise<string | null> {
    this.note(`${this.name} > ${text}`);
    (this.proc.stdin as { write(b: string): void; flush(): void }).write(`${text}\n`);
    (this.proc.stdin as { flush(): void }).flush();
    this.sent += 1;
    if (!answered) return null;
    const back = await this.read();
    this.note(`${this.name} < ${back === null ? "(output ended)" : back}`);
    return back;
  }

  private async read(): Promise<string | null> {
    for (;;) {
      const at = this.held.indexOf("\n");
      if (at >= 0) {
        const line = this.held.slice(0, at);
        this.held = this.held.slice(at + 1);
        return line;
      }
      const { value, done } = await this.reader.read();
      if (done) return null;
      this.held += new TextDecoder().decode(value);
    }
  }

  /// A request of the protocol and its reply, parsed.
  async rpc(method: string, params?: unknown): Promise<Line> {
    this.next += 1;
    const message: Line = { jsonrpc: "2.0", id: this.next, method };
    if (params !== undefined) message.params = params;
    const back = await this.line(JSON.stringify(message));
    return back === null ? { ended: true } : (JSON.parse(back) as Line);
  }

  async notify(method: string) {
    await this.line(JSON.stringify({ jsonrpc: "2.0", method }), false);
  }

  /// The handshake of a client that offers the revision the mode serves, with what `capabilities` the caller gives.
  async hello(capabilities: unknown = {}): Promise<Line> {
    const hello = await this.rpc("initialize", {
      protocolVersion: "2025-11-25",
      capabilities,
      clientInfo: { name: "h484-probe", version: "0" },
    });
    await this.notify("notifications/initialized");
    return hello;
  }

  async tool(name: string, args: unknown): Promise<Line> {
    return this.rpc("tools/call", { name, arguments: args });
  }

  /// Ends the input and waits for the exit; the status.
  async end(): Promise<number> {
    (this.proc.stdin as { end(): void }).end();
    const status = await this.proc.exited;
    this.note(`# ${this.name}: exit ${status}`);
    return status;
  }
}

export function launch(over: Line = {}): string {
  return JSON.stringify({
    request_id: "launch",
    versions: [1, 2],
    workspace: "ws-h484",
    principal: "me",
    host_session: "tools-1",
    sources: ["memory"],
    operations: ["find", "read", "write"],
    ...over,
  });
}

export function fresh(path: string, title: string) {
  writeFileSync(path, `# ${title}\n`);
}

/// The structured answer of a tool call's reply, or the reply where it has none.
export function answer(reply: Line): Line {
  const result = reply.result as Line | undefined;
  return (result?.structuredContent as Line | undefined) ?? reply;
}
