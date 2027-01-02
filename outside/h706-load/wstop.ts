// Seat h706 (attack, load): one harness-like client is stopped once for a given time and let go, beside other clients
// that keep asking. What the stopped client is told afterwards is printed line by line.
// usage: bun run wstop.ts <root> <project> <stop ms> <other clients> <lanes> <watch seconds> [timeout ms] [think ms of the victim]
import { spawn } from "bun";
import { envFor, sleep } from "./lib";
const [root, project, stopText, othersText, lanesText, watchText, timeoutText, thinkText] = process.argv.slice(2);
const stopMs = Number(stopText), others = Number(othersText), watch = Number(watchText), timeout = timeoutText ?? "10000";
const total = 8 + Math.ceil(stopMs / 1000) + watch;
const t00 = Date.now();
const rel = (t: number) => ((t - t00) / 1000).toFixed(2);
function start(name: string, lanes: string, think: string, show: boolean) {
  const proc = spawn(["bun", "run", `${import.meta.dir}/wclient.ts`, root, project, name, lanes, String(total), timeout, think], { env: envFor(root), stdin: "ignore", stdout: "pipe", stderr: "inherit" });
  const w = { name, proc, pid: proc.pid, last: null as any, prev: null as any };
  (async () => {
    const rd = (proc.stdout as ReadableStream<Uint8Array>).getReader();
    const dec = new TextDecoder();
    let buf = "";
    for (;;) {
      const { value, done } = await rd.read();
      if (done) break;
      buf += dec.decode(value, { stream: true });
      for (;;) {
        const at = buf.indexOf("\n"); if (at < 0) break;
        const raw = buf.slice(0, at); buf = buf.slice(at + 1);
        let o: any; try { o = JSON.parse(raw); } catch { continue; }
        if (o.ev === "tick" || o.ev === "end") { w.prev = w.last; w.last = o; if (show) console.log(`  [${rel(o.t)}s] ${name} ${o.ev}: sent=${o.sent} settled=${o.settled} connects=${o.connects} connect_fails=${o.connectFails} oldest_in_flight_ms=${o.oldest_in_flight_ms ?? ""} ${JSON.stringify(o.stat)}`); }
        else if (show) console.log(`  [${rel(o.t1 ?? o.t ?? Date.now())}s] ${name} ${o.ev}: ${o.ev === "err" ? `lane ${o.lane} ${o.method} sent at ${rel(o.t0)}s, ${o.ms} ms, ${o.key}: ${o.msg}` : o.ev === "connect_failed" ? `tried from ${rel(o.t0)}s for ${o.t1 - o.t0} ms, ${o.key}: ${o.msg}` : JSON.stringify(o)}`);
      }
    }
  })();
  return w;
}
const bg = Array.from({ length: others }, (_, i) => start(`o${i}`, "2", "0", false));
const v = start("victim", lanesText, thinkText ?? "0", true);
await sleep(5000);
console.log(`[${rel(Date.now())}s] SIGSTOP victim (pid ${v.pid}) for ${stopMs} ms; others sent ${bg.map((b) => b.last?.sent ?? 0).join(",")}`);
process.kill(v.pid, "SIGSTOP");
await sleep(stopMs);
process.kill(v.pid, "SIGCONT");
console.log(`[${rel(Date.now())}s] SIGCONT victim; others sent ${bg.map((b) => b.last?.sent ?? 0).join(",")}`);
await sleep(watch * 1000);
console.log(`[${rel(Date.now())}s] end of watch; others: ${bg.map((b) => `${b.name} sent=${b.last?.sent} settled=${b.last?.settled} ${JSON.stringify(b.last?.stat)}`).join(" | ")}`);
for (const w of [v, ...bg]) { try { process.kill(w.pid, "SIGCONT"); w.proc.kill("SIGKILL"); } catch {} }
process.exit(0);
