// Seat h706: a daemon stopped by a signal (the seat's own daemon): what `status`, a new Bind, a bound gateway's Read,
// `stop` and `start` answer and after how long, against the README's paragraph "A daemon that makes no progress".
// usage: bun run frozen.ts <root> <daemon pid>
import { Gateway, hostCmd, sleep } from "./lib";
const [root, pidText] = process.argv.slice(2);
const pid = Number(pidText);
const word = (out: string, err: string) => { try { const j = JSON.parse(out); return `${j.state}/${j.reason}${j.remediation ? "/" + j.remediation : ""}${j.warnings ? " warnings=" + JSON.stringify(j.warnings) : ""}${(j.checks ?? []).filter((c: any) => c.status !== "pass").map((c: any) => ` ${c.id}:${c.status}:${c.reason}`).join("")}`; } catch { return (out + " | " + err).slice(0, 300); } };
const g = new Gateway(root, "bound");
const b = await g.bind("ws-frozen", "p", "s-1");
const w = await g.ask("write", { source: "memory", write_id: "frozen-1", deadline_ms: 5000, put: { content: { category: "note", summary: "frozen record", rationale: "" } } });
console.log("before: bind", b.obj?.handle ? "bound" : b.raw, "write", w.obj?.outcome);
process.kill(pid, "SIGSTOP");
console.log("SIGSTOP daemon");
await sleep(300);
const st = await hostCmd(root, ["status"]);
console.log(`status: ${Math.round(st.ms)} ms exit ${st.code}: ${word(st.out, st.err)}`);
const g2 = new Gateway(root, "new");
const b2 = await g2.bind("ws-frozen", "p2", "s-2");
console.log(`new Bind: ${Math.round(b2.ms)} ms: ${b2.raw.slice(0, 200)}`);
const r = await g.ask("read", { source: "memory", key: w.obj.key, revision: w.obj.revision, deadline_ms: 5000 });
console.log(`bound gateway's Read (deadline 5000): ${Math.round(r.ms)} ms: ${r.raw.slice(0, 120)}`);
const f = await g.ask("find", { query: "frozen", sources: ["memory"], limit: 4, deadline_ms: 1000 });
console.log(`bound gateway's Find (deadline 1000): ${Math.round(f.ms)} ms: ${f.raw.slice(0, 160)}`);
const wr = await g.ask("write", { source: "memory", write_id: "frozen-2", deadline_ms: 2000, put: { content: { category: "note", summary: "frozen second", rationale: "" } } });
console.log(`bound gateway's write (deadline 2000): ${Math.round(wr.ms)} ms: ${wr.raw.slice(0, 120)}`);
const sp = await hostCmd(root, ["stop"]);
console.log(`stop: ${Math.round(sp.ms)} ms exit ${sp.code}: ${word(sp.out, sp.err)}`);
process.kill(pid, "SIGCONT");
console.log("SIGCONT daemon");
await sleep(1500);
const st2 = await hostCmd(root, ["status"]);
console.log(`status after SIGCONT: ${Math.round(st2.ms)} ms: ${word(st2.out, st2.err)}`);
const r2 = await g.ask("read", { source: "memory", key: w.obj.key, revision: w.obj.revision, deadline_ms: 5000 });
console.log(`bound gateway's Read after SIGCONT: ${Math.round(r2.ms)} ms: ${r2.obj === null ? "the gateway's output ended, exit " + g.exitCode : r2.raw.slice(0, 120)}`);
const wr2 = await g.ask("write", { source: "memory", write_id: "frozen-2", deadline_ms: 2000, put: { content: { category: "note", summary: "frozen second", rationale: "" } } });
console.log(`the same write sent again: ${wr2.obj === null ? "no gateway" : wr2.raw.slice(0, 160)}`);
g.kill(); g2.kill();
process.exit(0);
