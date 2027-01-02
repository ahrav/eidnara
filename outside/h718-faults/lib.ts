// Outside seat h718 (attack, faults): helpers for one `write` of the portable contract against a daemon of my own.
// Every process here is started by this program on a data root under the seat's room; nothing else is signalled.
import { readFileSync } from "node:fs";

export const HOST = process.env.H718_HOST ?? "/data/tsw/checkout/target/debug/eidnara-host";
export const STRACE = "/usr/bin/strace";
export const SQLITE = "/usr/bin/sqlite3";

export function envOf(room: string, root: string): Record<string, string> {
  return {
    XDG_DATA_HOME: root,
    XDG_CONFIG_HOME: `${room}/config`,
    EIDNARA_HOST_TEST_PHASE_CAP_MS: "30000",
    EIDNARA_HOST_TEST_ALLOW_SELF_EXEC: "1",
  };
}

export const sleep = (ms: number) => new Promise((r) => setTimeout(r, ms));

export async function run(cmd: string[], env: Record<string, string>, timeoutMs = 60000) {
  const p = Bun.spawn(cmd, { env, stdin: "ignore", stdout: "pipe", stderr: "pipe" });
  const timer = setTimeout(() => p.kill(9), timeoutMs);
  const [out, err] = await Promise.all([new Response(p.stdout).text(), new Response(p.stderr).text()]);
  const code = await p.exited;
  clearTimeout(timer);
  return { code, out, err };
}

export function alive(pid: number): boolean {
  try {
    process.kill(pid, 0);
    // A zombie still answers signal 0: read its state.
    const stat = readFileSync(`/proc/${pid}/stat`, "utf8");
    const state = stat.slice(stat.lastIndexOf(")") + 2, stat.lastIndexOf(")") + 3);
    return state !== "Z" && state !== "X";
  } catch {
    return false;
  }
}

export function daemonPid(root: string): number | null {
  try {
    const record = JSON.parse(readFileSync(`${root}/eidnara/run/host-lifecycle.json`, "utf8"));
    return typeof record.pid === "number" ? record.pid : null;
  } catch {
    return null;
  }
}

/** One `eidnara-host gateway` process driven by lines. */
export class Gateway {
  proc: ReturnType<typeof Bun.spawn>;
  private buf = "";
  private lines: string[] = [];
  private waiters: ((l: string | null) => void)[] = [];
  ended = false;
  errText = "";
  constructor(env: Record<string, string>, args: string[] = []) {
    this.proc = Bun.spawn([HOST, "gateway", ...args], { env, stdin: "pipe", stdout: "pipe", stderr: "pipe" });
    void this.pump();
    void this.pumpErr();
  }
  private async pump() {
    const dec = new TextDecoder();
    try {
      for await (const chunk of this.proc.stdout as ReadableStream<Uint8Array>) {
        this.buf += dec.decode(chunk, { stream: true });
        let i: number;
        while ((i = this.buf.indexOf("\n")) >= 0) {
          const line = this.buf.slice(0, i);
          this.buf = this.buf.slice(i + 1);
          const w = this.waiters.shift();
          if (w) w(line);
          else this.lines.push(line);
        }
      }
    } catch {}
    this.ended = true;
    for (const w of this.waiters.splice(0)) w(null);
  }
  private async pumpErr() {
    try {
      this.errText = await new Response(this.proc.stderr as ReadableStream<Uint8Array>).text();
    } catch {}
  }
  send(obj: unknown): boolean {
    try {
      const stdin = this.proc.stdin as { write(s: string): void; flush(): void };
      stdin.write(JSON.stringify(obj) + "\n");
      stdin.flush();
      return true;
    } catch {
      return false;
    }
  }
  next(timeoutMs: number): Promise<string | null> {
    if (this.lines.length) return Promise.resolve(this.lines.shift()!);
    if (this.ended) return Promise.resolve(null);
    return new Promise((res) => {
      const w = (l: string | null) => {
        clearTimeout(t);
        res(l);
      };
      const t = setTimeout(() => {
        const k = this.waiters.indexOf(w);
        if (k >= 0) this.waiters.splice(k, 1);
        res("TIMEOUT");
      }, timeoutMs);
      this.waiters.push(w);
    });
  }
  async ask(obj: unknown, timeoutMs = 15000): Promise<string | null> {
    if (!this.send(obj)) return "NOT-SENT";
    return this.next(timeoutMs);
  }
  async close(): Promise<number | null> {
    try {
      (this.proc.stdin as { end(): void }).end();
    } catch {}
    const t = setTimeout(() => this.proc.kill(9), 10000);
    const code = await this.proc.exited;
    clearTimeout(t);
    return code;
  }
}
