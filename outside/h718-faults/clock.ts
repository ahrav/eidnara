// Outside seat h718: the system clock that the daemon reads is moved between a write and its resend, with the
// library of seat h696 (`clockshim.c`, linked ahead of libc into a build of the tip; the host's own clock is not
// touched). Three writes (put, correct, retire) are answered, then sent again behind each move, with and without a
// new start of the daemon between.
// usage: H718_HOST=<the build with the library> bun clock.ts <room> <name>
import { mkdirSync, existsSync, openSync, writeSync, closeSync } from "node:fs";
import { Gateway, HOST, alive, daemonPid, run, sleep } from "./lib.ts";

const [room, name] = process.argv.slice(2);
const base = `${room}/${name}`;
const root = `${base}/d`;
const home = `${base}/home`;
mkdirSync(home, { recursive: true });
mkdirSync(`${base}/config`, { recursive: true });
if (!existsSync(root)) mkdirSync(root, { mode: 0o700 });
const env = { XDG_DATA_HOME: root, XDG_CONFIG_HOME: `${base}/config`, HOME: home, H696_CLOCK: `${home}/h696-clock`,
  EIDNARA_HOST_TEST_PHASE_CAP_MS: "30000", EIDNARA_HOST_TEST_ALLOW_SELF_EXEC: "1" };
const say = (what: string, v: unknown) => console.log(`${what}: ${typeof v === "string" ? v : JSON.stringify(v)}`);
function setClock(seconds: number) {
  const buffer = Buffer.alloc(8);
  buffer.writeBigInt64LE(BigInt(Math.round(seconds * 1e9)));
  const fd = openSync(`${home}/h696-clock`, existsSync(`${home}/h696-clock`) ? "r+" : "w+");
  writeSync(fd, buffer, 0, 8, 0);
  closeSync(fd);
}
const nonce = Date.now().toString(36);
const marker = `ck${nonce}`;
setClock(0);
const start = async () => (await run([HOST, "start", "--payload-dir", `${room}/payload`], env)).out.replace(/^.*"ok":/, "ok:").slice(0, 60);
const restart = async () => {
  const pid = daemonPid(root);
  if (pid && alive(pid)) { process.kill(pid, 9); for (let i = 0; i < 200 && alive(pid); i++) await sleep(20); }
  return start();
};
say("start", await start());
const content = (summary: string) => ({ category: "DECISION", summary, rationale: "h718 clock" });
async function bound(session: string) {
  for (let i = 0; i < 40; i++) {
    const g = new Gateway(env);
    try {
      const j = JSON.parse(String(await g.ask({ bind: { request_id: "b-1", versions: [2], workspace: "ws-h718", principal: "p-1",
        host_session: session, sources: ["memory"], operations: ["find", "read", "write"] } }, 10000)));
      if (typeof j.handle === "string") return { g, handle: j.handle as string };
    } catch {}
    await g.close();
    await sleep(250);
  }
  throw new Error("no bind");
}
const line = (handle: string, rid: string, wid: string, body: Record<string, unknown>) =>
  ({ write: { request_id: rid, handle, source: "memory", write_id: wid, deadline_ms: 5000, ...body } });
const short = (a: string | null) => { try { const j = JSON.parse(String(a)); return `${j.outcome ?? j.refusal}${j.key ? ` ${j.key.slice(0, 12)}@${j.revision}` : ""}`; } catch { return String(a).slice(0, 60); } };

// The three writes, under the host's own time.
const first = await bound(`s0-${nonce}`);
const seedC = JSON.parse(String(await first.g.ask(line(first.handle, "w", `${marker}-seed-c`, { put: { content: content(`${marker} seed of the correct`) } }))));
const seedR = JSON.parse(String(await first.g.ask(line(first.handle, "w", `${marker}-seed-r`, { put: { content: content(`${marker} seed of the retire`) } }))));
const writes: [string, string, Record<string, unknown>][] = [
  ["put", `${marker}-put`, { put: { content: content(`${marker} first text`) } }],
  ["correct", `${marker}-correct`, { correct: { key: seedC.key, revision: 1, content: content(`${marker} corrected text`) } }],
  ["retire", `${marker}-retire`, { retire: { key: seedR.key, revision: 1 } }],
];
for (const [form, wid, body] of writes) say(`clock +0, first send, ${form}`, short(await first.g.ask(line(first.handle, "w-1", wid, body))));
await first.g.close();

let step = 0;
async function again(label: string) {
  step++;
  const { g, handle } = await bound(`s${step}-${nonce}`);
  const told: string[] = [];
  for (const [form, wid, body] of writes) told.push(`${form} ${short(await g.ask(line(handle, `w-${step}`, wid, body), 9000))}`);
  told.push(`a fresh put ${short(await g.ask(line(handle, `w-f${step}`, `${marker}-fresh-${step}`, { put: { content: content(`${marker} fresh text ${step}`) } }), 9000))}`);
  const f = String(await g.ask({ find: { request_id: "f", handle, query: marker, sources: ["memory"], limit: 32, deadline_ms: 5000 } }, 9000));
  try { told.push(`find ${JSON.parse(f).results.length}`); } catch { told.push(`find ${f.slice(0, 60)}`); }
  await g.close();
  say(label, told.join(" | "));
}
const DAY = 86400;
for (const [label, seconds, fresh] of [
  ["clock -3 days, new start", -3 * DAY, true], ["clock +400 days, new start", 400 * DAY, true], ["clock back to +0, new start", 0, true],
  ["clock -1 hour, the daemon goes on", -3600, false], ["clock +30 days, the daemon goes on", 30 * DAY, false], ["clock -10 years, new start", -3650 * DAY, true],
  ["clock +0 again, new start", 0, true],
] as [string, number, boolean][]) {
  setClock(seconds);
  const started = fresh ? await restart() : "";
  await again(`${label}${fresh ? ` (${started.slice(0, 40)})` : ""}`);
}
await run([HOST, "stop"], env);
const q = await run(["/usr/bin/sqlite3", `${root}/eidnara/context/kernel/kernel.sqlite`,
  "select count(*), min(recorded_at), max(recorded_at) from commit_log; select 'integrity', * from pragma_integrity_check; select count(*) from decisions where cast(decision_payload as text) like '%" + marker + "%';"], {});
say("commit_log count, min and max recorded_at; integrity; rows with the mark", q.out.trim().replace(/\n/g, " ; "));
