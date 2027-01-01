// One run of a host whose meter allows `room` bytes of `system` and `prompt` for one call of its model, against
// `eidnara-host gateway` under version 2. Outside seat h545 (explore, fields). No model is called: the host's model is
// the function `model` below, which answers in the form that a piece's `system` asks for.
//
// usage: bun drive.ts <label> <arm> <n> <part bytes> <room bytes> <limit seconds> <store.db> <records dir> <gateway argv...>
//   arm refused | cancelled | failed: what the host hands back for a piece that its room does not hold
//   arm room: the prototype's host, which states its room with each `work` (`"work":{"room_bytes":<room>}`)
//   arm none: a host with no bound (room is ignored)
import { spawnSync } from "node:child_process";
import { writeFileSync } from "node:fs";
import { Gateway, bind, type Json } from "./host.ts";
import { partText, repeatText, correctionText, markOf } from "./texts.ts";

const [label, arm, nText, partBytesText, roomText, limitText, storeDb, records, ...argv] = process.argv.slice(2);
const n = Number(nText), partBytes = Number(partBytesText), room = Number(roomText), limitMs = Number(limitText) * 1000;
const bytes = (text: string) => Buffer.byteLength(text);
const sleep = (ms: number) => new Promise<void>((resolve) => setTimeout(resolve, ms));
const workspace = `h545-${label}`;
const bindBody = { versions: [2], workspace, principal: "alice", host_session: "s-1", sources: ["memory"], operations: ["find", "read", "capture", "infer"] };

// CORRECTS=k: the first k parts of the backlog each change the rule of a seeded part.
const corrects = Number(process.env.CORRECTS ?? 0);
let namedTargets = 0, noTarget = 0;

// The host's model: one memory for each message of `user`, its first sentence quoted whole; none for another message.
function model(system: string, prompt: string): string {
  if (!system.includes('{"version":1,"decisions":[')) throw new Error("the system text asks for another form");
  const asked = JSON.parse(prompt) as { existing_memories: { id: string; content: string; can_replace?: boolean }[]; messages: { id: string; role: string; text: string }[] };
  const taken = new Set<string>();
  const decisions = asked.messages.map((message) => {
    const first = message.text.slice(0, message.text.indexOf(". ") + 1) || message.text;
    const memory: Json = { category: "PROJECT_RULES", content: first, quote: first, speaker: "user", lifetime: "lasting" };
    // CORRECTS=k: a message that changes a stored rule names that rule's row where the piece holds it, as a model does
    // that reads the piece; where the piece holds no such row, it can name none.
    if (corrects > 0 && first.includes("from today on")) {
      const target = asked.existing_memories.find((row) => row.can_replace === true && !taken.has(row.id) && row.content.includes(markOf(first) ?? "(no mark)") && !row.content.includes("from today on"));
      if (target) { memory.replaces = target.id; taken.add(target.id); namedTargets += 1; } else { noTarget += 1; }
    }
    return { message_id: message.id, memories: message.role === "user" ? [memory] : [] };
  });
  return JSON.stringify({ version: 1, decisions });
}

type Lease = {
  i: number; at_ms: number; work_id: string; system_bytes: number; prompt_bytes: number; existing_bytes: number;
  messages: number; marks: string[]; did: string; store_said: string; bytes_out: number;
};
const leases: Lease[] = [];
const gw = new Gateway(argv, "host", `${records}/${label}.lines.log`);
const began = performance.now();
const binding = await bind(gw, bindBody);

// The backlog: n parts of `user`, handed in by offers of at most 32 parts and 65,536 bytes of text.
// REPEATS=k: the first k parts of the backlog each state the rule of a seeded part again, word for word.
const repeats = Number(process.env.REPEATS ?? 0);
const parts = Array.from({ length: n }, (_, i) => ({ id: `${label}-part-${i}`, by: "user", text: i < corrects ? correctionText(1000 + i, i, partBytes) : i < repeats ? repeatText(1000 + i, i, partBytes) : partText(i, partBytes) }));
const offers: string[] = [];
let offersUnavailable = 0;
async function handIn(list: typeof parts) {
  for (let at = 0; at < list.length;) {
    const chunk: typeof parts = [];
    let size = 0;
    while (at < list.length && chunk.length < 32 && size + bytes(list[at].text) <= 65_536) { size += bytes(list[at].text); chunk.push(list[at++]); }
    // A daemon whose store still opens answers `unavailable`; a part handed in again takes no further effect, so the
    // offer is sent again, up to 30 s.
    let answer = await gw.send("capture", { handle: binding.handle, deadline_ms: 5000, offer: { parts: chunk } });
    for (let tries = 0; answer.outcome === "unavailable" && tries < 120; tries += 1) {
      offersUnavailable += 1;
      await sleep(250);
      answer = await gw.send("capture", { handle: binding.handle, deadline_ms: 5000, offer: { parts: chunk } });
    }
    offers.push(String(answer.outcome ?? answer.refusal));
  }
}
const sql = "select count(*), coalesce(sum(commit_seq is not null),0), coalesce(sum(abandoned_at_ms is not null),0), coalesce(sum(failures),0), coalesce(max(failures),0), coalesce(sum(attempts),0), coalesce(max(attempts),0), coalesce(sum(paused_until_ms>0),0) from memory_capture_jobs where session_id like 'gw-%'";
const storeRows = () => spawnSync("sqlite3", ["-readonly", "-separator", " ", storeDb, sql], { encoding: "utf8" }).stdout.trim().split(" ").map(Number);
// A store that already holds memories: SEED_PARTS parts of about 300 bytes, handed in and read by a host with no
// bound before the backlog is handed in. Their calls are not on the meter of this run.
const seedParts = Number(process.env.SEED_PARTS ?? 0);
let seedCalls = 0;
if (seedParts > 0) {
  await handIn(Array.from({ length: seedParts }, (_, i) => ({ id: `${label}-seed-${i}`, by: "user", text: partText(1000 + i, 300) })));
  for (let idle = 0; idle < 2;) {
    const work = await gw.send("capture", { handle: binding.handle, deadline_ms: 5000, work: {} });
    if (work.outcome !== "work") { idle += 1; await sleep(200); continue; }
    idle = 0; seedCalls += 1;
    const piece = work as unknown as { work_id: string; system: string; prompt: string };
    await gw.send("capture", { handle: binding.handle, deadline_ms: 5000, result: { work_id: piece.work_id, output: model(piece.system, piece.prompt) } });
  }
}
const seeded = storeRows();
await handIn(parts);
const offered = performance.now();

const answeredMarks = new Set<string>();
let idlePolls = 0, unavailable = 0, overRoomUnderArmRoom = 0;
let doneAt: number | null = null;
while (performance.now() - offered < limitMs) {
  const work = await gw.send("capture", { handle: binding.handle, deadline_ms: 5000, work: arm === "room" ? { room_bytes: room } : {} });
  if (work.outcome === "idle") {
    if (answeredMarks.size >= n) { doneAt = performance.now(); break; }
    idlePolls += 1;
    await sleep(200);
    continue;
  }
  if (work.outcome !== "work") { unavailable += 1; await sleep(200); continue; }
  const piece = work as unknown as { work_id: string; system: string; prompt: string; max_output_tokens: number };
  const asked = JSON.parse(piece.prompt) as { existing_memories: unknown[]; messages: { id: string; role: string; text: string }[] };
  const lease: Lease = {
    i: leases.length + 1, at_ms: Math.round(performance.now() - offered), work_id: piece.work_id,
    system_bytes: bytes(piece.system), prompt_bytes: bytes(piece.prompt), existing_bytes: bytes(JSON.stringify(asked.existing_memories)),
    messages: asked.messages.length, marks: asked.messages.map((m) => markOf(m.text)).filter((m): m is string => m !== null),
    did: "", store_said: "", bytes_out: 0,
  };
  leases.push(lease);
  const size = lease.system_bytes + lease.prompt_bytes;
  const result = async (form: Json) => {
    const answer = await gw.send("capture", { handle: binding.handle, deadline_ms: 5000, result: { work_id: piece.work_id, ...form } });
    lease.store_said = String(answer.outcome ?? `refusal ${answer.refusal}`);
  };
  if (arm !== "none" && size > room) {
    if (arm === "room") overRoomUnderArmRoom += 1;
    lease.did = arm === "room" ? "refused" : arm; // the prototype's host still refuses what is over its room
    await result({ outcome: lease.did });
    continue;
  }
  const output = model(piece.system, piece.prompt);
  lease.did = "called"; lease.bytes_out = bytes(output);
  await result({ output });
  if (lease.store_said === "taken") for (const mark of lease.marks) answeredMarks.add(mark);
}
const seconds = ((doneAt ?? performance.now()) - offered) / 1000;
await gw.close();

// What stands in the store: the queue's rows, `workspace show`, and one reader's Find for each part's mark.
const rows = storeRows();
const lastErrors = spawnSync("sqlite3", ["-readonly", "-separator", " ", storeDb, "select coalesce(last_error,'-'), count(*) from memory_capture_jobs where session_id like 'gw-%' group by 1 order by 1"], { encoding: "utf8" }).stdout.trim().split("\n").join("; ");
const show = spawnSync(argv[0], ["workspace", "show", "--workspace", workspace], { encoding: "utf8" }).stdout.trim();
const reader = new Gateway(argv, "reader", `${records}/${label}.lines.log`);
const reading = await bind(reader, { ...bindBody, host_session: "reader-1", operations: ["find", "read"] });
let found = 0, foundTwice = 0;
for (let i = 0; i < n; i += 1) {
  const answer = await reader.send("find", { handle: reading.handle, query: markOf(parts[i].text), sources: ["memory"], limit: 4, deadline_ms: 2000 });
  const results = ((answer.results ?? []) as unknown[]).length;
  if (results > 0) found += 1;
  if (results > 1) foundTwice += 1;
}
await reader.close();

const called = leases.filter((l) => l.did === "called");
const sum = (list: Lease[], of: (l: Lease) => number) => list.reduce((total, l) => total + of(l), 0);
const summary = {
  label, arm, n, part_bytes: partBytes, room_bytes: arm === "none" ? null : room, offers: offers.join(","), offers_answered_unavailable_first: offersUnavailable,
  leases: leases.length, calls: called.length, declined: leases.length - called.length,
  bytes_handed_out: sum(leases, (l) => l.system_bytes + l.prompt_bytes),
  bytes_in_on_the_meter: sum(called, (l) => l.system_bytes + l.prompt_bytes),
  of_them_system: sum(called, (l) => l.system_bytes), of_them_existing: sum(called, (l) => l.existing_bytes),
  bytes_out: sum(called, (l) => l.bytes_out), largest_call: Math.max(0, ...called.map((l) => l.system_bytes + l.prompt_bytes)),
  over_room_under_arm_room: overRoomUnderArmRoom,
  parts_per_call: called.map((l) => l.messages).join(","), store_said: [...new Set(leases.map((l) => `${l.did}->${l.store_said}`))].join(","),
  idle_polls: idlePolls, unavailable, done: doneAt !== null, seconds_to_idle: Number(seconds.toFixed(3)), bind_to_offered_s: Number(((offered - began) / 1000).toFixed(3)),
  answered_marks: answeredMarks.size,
  seed_parts: seedParts, seed_calls: seedCalls,
  queue_rows: rows[0] - seeded[0], rows_stored: rows[1] - seeded[1], rows_given_up: rows[2] - seeded[2], counted_failures: rows[3] - seeded[3], most_failures_of_a_part: rows[4],
  hand_outs: rows[5] - seeded[5], most_hand_outs_of_a_part: rows[6], rows_paused: rows[7], last_errors: lastErrors,
  workspace_show: show, found_by_find: found, repeats, corrects, targets_named_by_the_model: namedTargets, corrections_with_no_target_in_the_piece: noTarget, marks_with_two_results: foundTwice,
};
writeFileSync(`${records}/${label}.leases.jsonl`, leases.map((l) => JSON.stringify(l)).join("\n") + "\n");
writeFileSync(`${records}/${label}.summary.json`, JSON.stringify(summary) + "\n");
console.log(JSON.stringify(summary));
