// Outside seat h718: a source workspace of marked memories (puts, corrections, retires), archived and exported to a file.
// usage: bun imp-setup.ts <room> <name> <puts>
import { mkdirSync, existsSync } from "node:fs";
import { Gateway, HOST, alive, daemonPid, envOf, run } from "./lib.ts";
const [room, name, putsArg] = process.argv.slice(2);
const root = `${room}/${name}/src/d`;
mkdirSync(`${room}/${name}/src`, { recursive: true });
if (!existsSync(root)) mkdirSync(root, { mode: 0o700 });
const env = envOf(room, root);
const say = (what: string, v: unknown) => console.log(`${what}: ${typeof v === "string" ? v : JSON.stringify(v)}`);
const pid = daemonPid(root);
if (!pid || !alive(pid)) say("start", (await run([HOST, "start", "--payload-dir", `${room}/payload`], env)).out.replace(/^.*"ok":/, "ok:").slice(0, 50));
const g = new Gateway(env);
const handle = JSON.parse(String(await g.ask({ bind: { request_id: "b-1", versions: [2], workspace: "ws-src", principal: "p-1",
  host_session: "s-1", sources: ["memory"], operations: ["find", "read", "write"] } }))).handle;
const content = (summary: string) => ({ category: "DECISION", summary, rationale: "h718 import" });
const line = (wid: string, body: Record<string, unknown>) => ({ write: { request_id: "w", handle, source: "memory", write_id: wid, deadline_ms: 5000, ...body } });
const puts = Number(putsArg);
let corrected = 0, retired = 0;
for (let i = 0; i < puts; i++) {
  const a = JSON.parse(String(await g.ask(line(`imp-${i}`, { put: { content: content(`impmark${i}e first text of record ${i}`) } }))));
  if (i % 3 === 1) { await g.ask(line(`imp-${i}-c`, { correct: { key: a.key, revision: 1, content: content(`impmark${i}e corrected text of record ${i}`) } })); corrected++; }
  if (i % 5 === 4) { await g.ask(line(`imp-${i}-r`, { retire: { key: a.key, revision: i % 3 === 1 ? 2 : 1 } })); retired++; }
}
await g.close();
say("records", { puts, corrected, retired });
const file = `${room}/${name}/export.jsonl`;
for (const args of [["workspace", "show", "--workspace", "ws-src"], ["workspace", "archive", "--workspace", "ws-src", "--operator", "op-1"],
  ["workspace", "export", "--workspace", "ws-src", "--operator", "op-1", "--to", file]]) {
  const r = await run([HOST, ...args], env);
  say(args.slice(0, 2).join(" "), `${r.code} | ${r.out.trim().slice(0, 300)} | ${r.err.trim().slice(0, 200)}`);
}
await run([HOST, "stop"], env);
