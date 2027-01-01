// A part that alone is larger than the host's room, among parts that fit. Outside seat h545.
// usage: bun loss.ts <label> <arm> <room> <second room or 0> <limit seconds> <offer 0|1> <store.db> <records dir> <gateway argv...>
//   arm refused: the host hands back `refused` for a piece over its room. Ends 0 when nothing waits any more,
//     10 when every part that waits is paused (the caller starts the daemon again, which ends such a rest), 11 at the limit.
//   arm room: the prototype's host states its room; once 5 s have passed with a part still waiting it asks with the
//     second room, as a host does that got a larger model.
import { spawnSync } from "node:child_process";
import { appendFileSync } from "node:fs";
import { Gateway, bind, type Json } from "./host.ts";
import { partText, markOf, mark } from "./texts.ts";

const [label, arm, roomText, room2Text, limitText, offerText, storeDb, records, ...argv] = process.argv.slice(2);
const room = Number(roomText), room2 = Number(room2Text), limitMs = Number(limitText) * 1000;
const bytes = (text: string) => Buffer.byteLength(text);
const sleep = (ms: number) => new Promise<void>((resolve) => setTimeout(resolve, ms));
const out = `${records}/${label}.loss.log`;
const say = (text: string) => { appendFileSync(out, text + "\n"); console.log(text); };
const workspace = `h545-${label}`;
const query = (sql: string) => spawnSync("sqlite3", ["-readonly", "-separator", " ", storeDb, sql], { encoding: "utf8" }).stdout.trim();
const BIG = 3; // the part that is too large: 8,000 bytes; the seven others hold about 300
const SMALL = 300, LARGE = 8000, N = 8;
const parts = Array.from({ length: N }, (_, i) => ({ id: `${label}-part-${i}`, by: "user", text: partText(i, i === BIG ? LARGE : SMALL) }));
const rowsOf = () => query(`select substr(job_id,1,8), length(text), attempts, failures, case when retry_at_ms>0 then retry_at_ms-${Date.now()} else 0 end, case when paused_until_ms>0 then paused_until_ms-${Date.now()} else 0 end, commit_seq is not null, abandoned_at_ms is not null, coalesce(last_error,'-') from memory_capture_jobs where session_id like 'gw-%' order by rowid`);
const waiting = () => Number(query("select count(*) from memory_capture_jobs where session_id like 'gw-%' and commit_seq is null and abandoned_at_ms is null"));
const awake = () => Number(query(`select count(*) from memory_capture_jobs where session_id like 'gw-%' and commit_seq is null and abandoned_at_ms is null and paused_until_ms <= ${Date.now()}`));

const gw = new Gateway(argv, "host", `${records}/${label}.lines.log`);
const binding = await bind(gw, { versions: [2], workspace, principal: "alice", host_session: "s-1", sources: ["memory"], operations: ["find", "read", "capture", "infer"] });
say(`-- ${new Date().toISOString()} ${label}: arm ${arm}, room ${room}${room2 ? `, second room ${room2}` : ""}; the large part is part ${BIG} (${bytes(parts[BIG].text)} bytes, mark ${mark(BIG)})`);
if (offerText === "1") {
  const answer = await gw.send("capture", { handle: binding.handle, deadline_ms: 5000, offer: { parts } });
  say(`offer of ${N} parts -> ${answer.outcome ?? answer.refusal}`);
}
const began = performance.now();
let status = 11, idleSince: number | null = null, nowRoom = room, calls = 0, refusals = 0, bytesIn = 0, bytesRefused = 0;
while (performance.now() - began < limitMs) {
  const work = await gw.send("capture", { handle: binding.handle, deadline_ms: 5000, work: arm === "room" ? { room_bytes: nowRoom } : {} });
  if (work.outcome !== "work") {
    const left = waiting();
    if (left === 0) { status = 0; break; }
    if (arm === "refused" && awake() === 0) { status = 10; break; }
    idleSince ??= performance.now();
    if (arm === "room" && room2 && nowRoom !== room2 && performance.now() - idleSince > 5000) {
      say(`${((performance.now() - began) / 1000).toFixed(1)} s: ${left} part still waits and 5 s of idle have passed; the host now states a room of ${room2}`);
      say(`  the store's rows: ${rowsOf().split("\n").join(" | ")}`);
      nowRoom = room2;
    }
    await sleep(250);
    continue;
  }
  idleSince = null;
  const piece = work as unknown as { work_id: string; system: string; prompt: string };
  const asked = JSON.parse(piece.prompt) as { messages: { id: string; role: string; text: string }[] };
  const size = bytes(piece.system) + bytes(piece.prompt);
  const marks = asked.messages.map((m) => markOf(m.text)).join(",");
  let form: Json;
  if (size > nowRoom) { form = { outcome: "refused" }; refusals += 1; bytesRefused += size; }
  else {
    const decisions = asked.messages.map((m) => {
      const first = m.text.slice(0, m.text.indexOf(". ") + 1) || m.text;
      return { message_id: m.id, memories: [{ category: "PROJECT_RULES", content: first, quote: first, speaker: "user", lifetime: "lasting" }] };
    });
    form = { output: JSON.stringify({ version: 1, decisions }) }; calls += 1; bytesIn += size;
  }
  const answer = await gw.send("capture", { handle: binding.handle, deadline_ms: 5000, result: { work_id: piece.work_id, ...form } });
  say(`${((performance.now() - began) / 1000).toFixed(1)} s: a piece of ${asked.messages.length} (${marks}), ${size} bytes: ${"output" in form ? "called" : "refused"} -> ${answer.outcome ?? answer.refusal}`);
  if (!("output" in form)) say(`  the large part's row: ${rowsOf().split("\n")[BIG] ?? "(no row)"}`);
}
await gw.close();
say(`round ended ${status === 0 ? "with nothing waiting" : status === 10 ? "with every waiting part paused" : "at its limit"}: ${calls} calls (${bytesIn} bytes in), ${refusals} refusals (${bytesRefused} bytes handed out and refused)`);
say(`the store's rows (id, bytes of text left, hand-outs, counted failures, ms to retry, ms of pause left, stored, given up, last error):`);
for (const row of rowsOf().split("\n")) say(`  ${row}`);
process.exit(status);
