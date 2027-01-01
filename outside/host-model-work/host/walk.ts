// The cases, one gateway command each. usage: METER_FILE=<journal> bun walk.ts <case> <gateway argv...>
// Cases: done, stop, deadline, budget, late, crash, and the controls stop-control and deadline-control.
// (crash-a is the first half of crash: the host that is ended with a piece in hand.)
import { spawn, spawnSync } from "node:child_process";
import { Gateway, bind, type Binding, type Json } from "./host.ts";
import { Meter, askAndRun, offer, sleep, alive, lingering, type HostLimits } from "./lease.ts";
import { readerFinds } from "./reader.ts";

const [which, ...argv] = process.argv.slice(2);
const caseName = which === "crash-a" ? "crash" : which;
const workspace = `hmw-${caseName}`;
let meter = new Meter(process.env.METER_FILE ?? `meter-${caseName}.jsonl`);
const say = (text: string) => console.log(`host: ${text}`);

// What the person types in each case, and the words one reader looks for behind it.
const RULES = [
  { text: "We deploy on Fridays only after the smoke test passes.", query: "smoke test" },
  { text: "The staging database is restored from the nightly snapshot every Monday.", query: "nightly snapshot" },
  { text: "Release notes are written by the on-call engineer before the tag is pushed.", query: "release notes" },
];
const parts = (n: number) => [
  { id: `${caseName}-${n}-user`, by: "user", text: RULES[n].text },
  { id: `${caseName}-${n}-assistant`, by: "assistant", text: "Understood, I will keep to that." },
];
const QUICK: HostLimits = { modelMs: 300, deadlineMs: 30_000 };

async function bound(gw: Gateway): Promise<Binding> {
  const made = await bind(gw, { versions: [2], workspace, principal: "alice", host_session: "s-1",
    sources: ["memory"], operations: ["find", "read", "capture", "infer"] });
  if (!("mayCapture" in made) || !(made as Binding).mayCapture) { say(`no capture here: ${JSON.stringify(made)}`); process.exit(await gw.close() ?? 1); }
  return made as Binding;
}
const untilIdle = async (gw: Gateway, binding: Binding, limits: HostLimits) => {
  let came = "done";
  while (came === "done") came = await askAndRun(gw, binding, meter, limits);
  return came;
};
// Behind a handed-back piece the host asks again after two seconds, since the build holds such a piece for about one.
// Where the store then hands it no work, it doubles the wait, up to four times, and then leaves it.
async function askAgain(gw: Gateway, binding: Binding, limits: HostLimits): Promise<string> {
  for (let wait = 2000; wait <= 32_000; wait *= 2) {
    say(`it asks again ${wait} ms behind ${wait === 2000 ? "the handed-back piece" : "the last idle"}`);
    await sleep(wait);
    const came = await askAndRun(gw, binding, meter, limits);
    if (came !== "idle") return came;
  }
  say("the store handed it no work in 62 s behind the handed-back piece; it leaves it there");
  return "idle";
}

// The two books, side by side: the host's meter, and what the product says: the gateway's own log of the lines it
// answered for the host, the host command's `workspace show` and `status`, and the reader's Find.
const hostLog: string[] = [];        // the answered lines of a host that was ended, read from what it printed
const hostGateways: Gateway[] = [];  // the gateways of this host
function books(label: string, found: number | string) {
  console.log(`---- the two books, ${label} ----`);
  meter.print();
  const count = (values: (string | null)[]) => {
    const seen = new Map<string, number>();
    for (const v of values) seen.set(String(v), (seen.get(String(v)) ?? 0) + 1);
    return [...seen].map(([word, n]) => `${word} ${n}`).join(", ") || "none";
  };
  const lines = [...hostLog, ...hostGateways.flatMap((g) => g.answered)];
  const n = (word: string) => lines.filter((w) => w === word).length;
  const run = (args: string[]) => spawnSync(argv[0], args, { encoding: "utf8" });
  const show = run(["workspace", "show", "--workspace", workspace]).stdout.trim();
  const status = run(["status"]).stdout.trim();
  console.log(`product: workspace show -> ${show}`);
  console.log(`product: status -> ${status}`);
  let memories = -1; let state = "?";
  try { memories = (JSON.parse(show) as { memories: number }).memories; } catch { /* no line: shown as -1 */ }
  try { const s = JSON.parse(status) as Json; state = `${s.state} (${s.reason})`; } catch { /* shown as ? */ }
  const rows = meter.rows; const refused = meter.refusals.length;
  const handed = rows.filter((r) => r.handed_back !== "(none)").length + refused;
  console.log(`book, host : calls ${rows.length} | ended: ${count(rows.map((r) => r.ended))} | handed back: ${count([...rows.map((r) => r.handed_back), ...meter.refusals.map(() => "refused (no call)")])} | the store said: ${count([...rows.map((r) => r.store_said), ...meter.refusals.map((r) => r.store_said)].filter((v) => v !== null))}`);
  console.log(`book, store: the gateway's log for the host: accepted ${n("accepted")}, work ${n("work")}, idle ${n("idle")}, taken ${n("taken")}, expired ${n("expired")} | workspace show: memories ${memories} | status: ${state} | the reader's Find: ${found}`);
  const differ: string[] = [];
  const answered = rows.filter((r) => r.ended === "answered").length;
  if (n("work") !== rows.length) differ.push(`leases given out ${n("work")} at the store; calls ${rows.length} on the meter${refused ? ` (and ${refused} pieces refused ahead of a call)` : ""}`);
  if (n("taken") + n("expired") !== handed) differ.push(`results handed back ${handed} by the host; answered ${n("taken")} taken and ${n("expired")} expired by the store`);
  if (n("taken") !== rows.length) differ.push(`results taken ${n("taken")} at the store; calls ${rows.length} on the meter`);
  if (memories !== answered) differ.push(`memories ${memories} in the store; calls answered ${answered} on the meter`);
  for (const r of rows) {
    const due = r.ended === "answered" ? "output" : r.ended === "person_stop" ? "cancelled" : r.ended === "host_stopped" ? "(none)" : "failed";
    if (r.handed_back !== due) differ.push(`call ${r.call} ended ${r.ended} on the meter and was handed back as ${r.handed_back}, where the contract's word is ${due}: the store was told another end than the meter holds`);
    if (r.ended === "answered" && r.store_said !== "taken") differ.push(`call ${r.call} answered (${r.tokens_in} tokens in, ${r.tokens_out} out on the meter); the store said ${r.store_said} and took nothing from it`);
    if (r.ended === "host_stopped") differ.push(`call ${r.call} is on the meter with ${r.tokens_in} tokens in and no end of its own; the store's log holds its lease and no result`);
    if (r.process_gone === false) differ.push(`call ${r.call} ended ${r.ended} on the meter while the model's process ${r.pid} still ran: the meter's end is not the call's end`);
  }
  for (const line of differ.length ? differ : ["none"]) console.log(`differ: ${line}`);
}

const open = async (tag = "host") => { const gw = new Gateway(argv, tag); hostGateways.push(gw); return { gw, binding: await bound(gw) }; };
const finds = async (rules: number[], tag: string) => {
  const counts: number[] = [];
  for (const n of rules) counts.push(await readerFinds(argv, workspace, RULES[n].query, rules.length > 1 ? `${tag}${n + 1}` : tag));
  return counts.join(", ");
};

if (which === "done") {
  const { gw, binding } = await open();
  say(`offer -> ${(await offer(gw, binding, parts(0))).outcome}`);
  await untilIdle(gw, binding, QUICK);
  await gw.close();
  books("at the end", await finds([0], "reader"));
} else if (which === "stop" || which === "stop-control" || which === "deadline" || which === "deadline-control") {
  // A model call of 8 s. In `stop` the person stops it 400 ms in; in `deadline` the host's own deadline of 400 ms ends it.
  const first: HostLimits = which.startsWith("stop")
    ? { modelMs: 8000, deadlineMs: 30_000, cancelAfterMs: 400, ...(which === "stop-control" ? { onStop: "output" as const } : {}) }
    : { modelMs: 8000, deadlineMs: 400, ...(which === "deadline-control" ? { letRunOn: true } : {}) };
  const { gw, binding } = await open();
  say(`offer -> ${(await offer(gw, binding, parts(0))).outcome}`);
  await askAndRun(gw, binding, meter, first);
  await sleep(300);
  books(which.startsWith("stop") ? "behind the stop" : "behind the deadline", await finds([0], "reader-a"));
  say("the model is well again, and no person stops it");
  if (await askAgain(gw, binding, QUICK) === "done") await untilIdle(gw, binding, QUICK);
  await Promise.all(lingering);
  await gw.close();
  books("at the end", await finds([0], "reader-b"));
} else if (which === "budget") {
  // The person types three rules, one a turn. The host's budget holds the calls for two of them.
  const limits: HostLimits = { ...QUICK, budgetTokens: Number(process.env.BUDGET_TOKENS ?? 8000) };
  const { gw, binding } = await open();
  for (const n of [0, 1, 2]) {
    say(`offer ${n + 1} -> ${(await offer(gw, binding, parts(n))).outcome}`);
    await untilIdle(gw, binding, limits);
  }
  await sleep(300);
  books("behind the refusal", await finds([0, 1, 2], "reader-a"));
  say("to read what the store says of the third piece, it asks once more, with its budget as it stands");
  await askAgain(gw, binding, limits);
  say("its budget is spent; it asks for no further work");
  await gw.close();
  books("at the end", await finds([0, 1, 2], "reader-b"));
} else if (which === "late") {
  // The model takes three seconds longer than the lease lasts. The host's deadline is longer still, and no person stops it.
  const slow: HostLimits = { modelMs: (piece) => piece.lease_ms + 3000, deadlineMs: 400_000 };
  const { gw, binding } = await open();
  say(`offer -> ${(await offer(gw, binding, parts(0))).outcome}`);
  await askAndRun(gw, binding, meter, slow);
  await sleep(300);
  books("behind the late answer", await finds([0], "reader-a"));
  say("as the contract's table says of `expired`, it drops the result and asks for work again; its model is quick now");
  let came = await askAndRun(gw, binding, meter, QUICK);
  if (came === "idle") came = await askAgain(gw, binding, QUICK);
  if (came === "done") await untilIdle(gw, binding, QUICK);
  await gw.close();
  books("at the end", await finds([0], "reader-b"));
} else if (which === "crash-a") {
  // The host that will be ended: it offers, takes the piece, and starts a model call of 60 s.
  const { gw, binding } = await open("host-a");
  say(`offer -> ${(await offer(gw, binding, parts(0))).outcome}`);
  await askAndRun(gw, binding, meter, { modelMs: 60_000, deadlineMs: 120_000 }, async (row) => {
    await sleep(500);
    say(`a piece is in hand: work_id ${row.work_id}; host pid ${process.pid}, gateway pid ${gw.pid}, model pid ${row.pid}`);
  });
} else if (which === "crash") {
  const child = spawn(process.execPath, [import.meta.path, "crash-a", ...argv], { stdio: ["ignore", "pipe", "inherit"] });
  let text = ""; let pids: number[] = [];
  await new Promise<void>((resolve) => child.stdout.on("data", (chunk: Buffer) => {
    text += chunk.toString("utf8");
    let at;
    while ((at = text.indexOf("\n")) >= 0) {
      const line = text.slice(0, at); text = text.slice(at + 1);
      console.log(line);
      const log = line.match(/^host-a log  (\{.*\})$/);
      if (log) { try { const event = JSON.parse(log[1]) as Json; if (event.event === "answered") hostLog.push(String(event.outcome)); } catch { /* not counted */ } }
      const named = line.match(/host pid (\d+), gateway pid (\d+), model pid (\d+)/);
      if (named) { pids = named.slice(1).map(Number); resolve(); }
    }
  }));
  child.kill("SIGKILL");
  await new Promise((resolve) => child.on("exit", resolve));
  say(`the first host's process ${pids[0]} was ended with SIGKILL, the piece in hand and its model call open`);
  await sleep(1000);
  say(`one second later: the host's process is gone: ${!alive(pids[0])}; its gateway's process ${pids[1]} is gone: ${!alive(pids[1])}; its model's process ${pids[2]} is gone: ${!alive(pids[2])}`);
  meter = new Meter(process.env.METER_FILE ?? `meter-${caseName}.jsonl`);
  const { gw, binding } = await open("host-b");
  say("the next host binds with the same host_session on a new gateway and asks for work");
  let came = await askAndRun(gw, binding, meter, QUICK);
  if (came === "idle") came = await askAgain(gw, binding, QUICK);
  if (meter.rows.length > 1) say(`the next gateway was offered the piece under a work_id that is ${meter.rows[1].work_id === meter.rows[0].work_id ? "the same as" : "another than"} the first`);
  if (came === "done") await untilIdle(gw, binding, QUICK);
  await gw.close();
  books("at the end", await finds([0], "reader"));
} else {
  console.error(`unknown case: ${which}`);
  process.exit(2);
}
process.exit(0);
