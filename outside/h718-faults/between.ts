// Outside seat h718: the daemon is ended and started anew between two calls of one tool server (not inside a call),
// by SIGKILL and by the product's own restart; what the next `memory_write` answers, whether the server ends, and what
// the same call answers through a new launch.
// usage: bun between.ts <room> <name> <how: kill|restart|stop>
import { mkdirSync, existsSync } from "node:fs";
import { Gateway, HOST, alive, daemonPid, envOf, run, sleep } from "./lib.ts";

const [room, name, how] = process.argv.slice(2);
const root = `${room}/${name}/d`;
mkdirSync(`${room}/${name}`, { recursive: true });
if (!existsSync(root)) mkdirSync(root, { mode: 0o700 });
const env = envOf(room, root);
const say = (what: string, v: unknown) => console.log(`${what}: ${typeof v === "string" ? v : JSON.stringify(v)}`);
const nonce = Date.now().toString(36);
const marker = `bt${nonce}`;
const start = async () => (await run([HOST, "start", "--payload-dir", `${room}/payload`], env)).out.replace(/^.*"ok":/, "ok:").slice(0, 50);
let pid = daemonPid(root);
if (!pid || !alive(pid)) say("start", await start());
pid = daemonPid(root)!;
const launch = (session: string) => JSON.stringify({ request_id: "launch", versions: [1, 2], workspace: "ws-h718", principal: "p-1",
  host_session: session, sources: ["memory"], operations: ["find", "read", "write"] });
async function server(session: string) {
  const s = new Gateway(env, ["--tools", launch(session)]);
  await s.ask({ jsonrpc: "2.0", id: 1, method: "initialize", params: { protocolVersion: "2025-11-25", capabilities: {}, clientInfo: { name: "h718", version: "1" } } }, 10000);
  s.send({ jsonrpc: "2.0", method: "notifications/initialized" });
  return s;
}
const call = (id: number, wid: string, text: string) => ({ jsonrpc: "2.0", id, method: "tools/call", params: { name: "memory_write",
  arguments: { source: "memory", write_id: wid, put: { content: { category: "DECISION", summary: text, rationale: "h718" } } } } });
const brief = (line: string | null) => { try { const j = JSON.parse(String(line)); const b = j.result.content; const f = JSON.parse(b[0].text);
  return `${f.outcome ?? f.refusal}${f.key ? ` ${f.key.slice(0, 12)}` : ""} | ${String(b[1]?.text ?? "").slice(0, 150)}`; } catch { return String(line).slice(0, 160); } };
const s1 = await server(`a-${nonce}`);
say("call 1", brief(await s1.ask(call(2, `${marker}-1`, `${marker} one`), 9000)));
if (how === "kill") { process.kill(pid, 9); for (let i = 0; i < 200 && alive(pid); i++) await sleep(20); say("new start", await start()); }
if (how === "restart") say("restart", (await run([HOST, "restart", "--payload-dir", `${room}/payload`], env)).out.replace(/^.*"ok":/, "ok:").slice(0, 50));
if (how === "stop") { say("stop", (await run([HOST, "stop"], env)).out.replace(/^.*"ok":/, "ok:").slice(0, 50)); say("new start", await start()); }
await sleep(500);
const t0 = Date.now();
say("call 2, the daemon was ended and started between", brief(await s1.ask(call(3, `${marker}-2`, `${marker} two`), 9000)));
say("call 2 took ms", Date.now() - t0);
const own = await Promise.race([s1.proc.exited, sleep(3000).then(() => "the server still runs")]);
say("the server's own end", own);
if (own === "the server still runs") {
  say("call 3 through the same server", brief(await s1.ask(call(4, `${marker}-3`, `${marker} three`), 9000)));
  await s1.close();
}
const s2 = await server(`b-${nonce}`);
say("call 2 again through a new launch", brief(await s2.ask(call(5, `${marker}-2`, `${marker} two`), 9000)));
const f = JSON.parse(String(await s2.ask({ jsonrpc: "2.0", id: 6, method: "tools/call", params: { name: "memory_find", arguments: { query: marker, sources: ["memory"], limit: 8 } } }, 9000)));
say("find of the mark", JSON.parse(f.result.content[0].text).results.length);
await s2.close();
