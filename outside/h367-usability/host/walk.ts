// The walk's cases on one gateway each. usage: bun walk.ts <case> <gateway argv...>
import { Gateway, bind, type Binding } from "./host.ts";
import { offer, drain, find, printMeter, type Model, type Piece, type HostLimits } from "./lease.ts";

type Json = Record<string, unknown>;

const [which, ...argv] = process.argv.slice(2);
const sleep = (ms: number, signal?: AbortSignal) => new Promise<void>((resolve, reject) => {
  const timer = setTimeout(resolve, ms);
  signal?.addEventListener("abort", () => { clearTimeout(timer); reject(new Error(String(signal.reason))); });
});

// The stand-in for the host's model, written by hand from the `system` that the scripted gateway's first piece held:
// "Answer with a JSON list alone, of objects with `id`, `quote`, words of that part letter for letter, and `speaker`,
// `user` or `other`." It quotes each part whole and names the speaker by the part's head line.
const byHand = (delayMs: number, quoteChars = Infinity): Model => async (piece: Piece, signal: AbortSignal) => {
  await sleep(delayMs, signal);
  const lines = piece.prompt.split("\n");
  const answer: { id: string; quote: string; speaker: string }[] = [];
  for (let at = 0; at + 1 < lines.length; at += 2) {
    const head = JSON.parse(lines[at]) as { id: string; by: string };
    answer.push({ id: head.id, quote: lines[at + 1].slice(0, quoteChars), speaker: head.by === "user" ? "user" : "other" });
  }
  return JSON.stringify(answer);
};
const prose: Model = async () => "The user decided to deploy on Fridays only after the smoke test passes.";

const parts = (tag: string) => [
  { id: `${tag}-1`, by: "user", text: `We deploy on Fridays only after the smoke test passes (${tag}).` },
  { id: `${tag}-2`, by: "assistant", text: `Understood, I will run the smoke test before a Friday deploy (${tag}).` },
  { id: `${tag}-3`, by: "tool", text: `smoke test: 41 passed, 0 failed (${tag})` },
];

async function bound(gw: Gateway, session = "s-1"): Promise<Binding> {
  const made = await bind(gw, { versions: [2], workspace: "h367-ws-b", principal: "alice", host_session: session,
    sources: ["memory"], operations: ["find", "read", "capture", "infer"] });
  if (!("mayCapture" in made) || !(made as Binding).mayCapture) { console.log(`host: no capture here: ${JSON.stringify(made)}`); process.exit(await gw.close() ?? 1); }
  return made as Binding;
}
const count = (answer: Record<string, unknown>) => `${((answer.results ?? []) as unknown[]).length} results`;

const gw = new Gateway(argv, which);
if (which === "noinfer") {
  // A host that turns capture on and does not allow the provider to hand it model work.
  const made = await bind(gw, { versions: [2], workspace: "h367-ws-b", principal: "alice", host_session: "s-1",
    sources: ["memory"], operations: ["find", "read", "capture"] }) as Binding;
  console.log(`host: the client rule ${made.mayCapture ? "allows a capture" : `forbids a capture: ${made.why}`}`);
  console.log(`host: an offer sent all the same -> ${JSON.stringify((await offer(gw, made, parts("noinfer"))).outcome)}`);
  console.log(`host: the gateway ended with status ${await gw.close()}`);
  process.exit(0);
}
const binding = await bound(gw);
const limits: HostLimits = { deadlineMs: 30_000, maxPieces: 8 };

if (which === "happy") {
  console.log(`host: offer -> ${(await offer(gw, binding, parts("happy"))).outcome}`);
  printMeter(await drain(gw, binding, byHand(50), limits));
  console.log(`host: find -> ${count(await find(gw, binding, "smoke test"))}`);
} else if (which === "prose") {
  // A model that answers in prose, as one that was not told the provider's form does.
  console.log(`host: offer -> ${(await offer(gw, binding, parts("prose"))).outcome}`);
  printMeter(await drain(gw, binding, prose, limits));
  console.log(`host: find -> ${count(await find(gw, binding, "smoke test"))}`);
  console.log(`host: the same parts offered again -> ${(await offer(gw, binding, parts("prose"))).outcome}`);
  printMeter(await drain(gw, binding, byHand(50), limits));
  console.log(`host: find -> ${count(await find(gw, binding, "smoke test"))}`);
} else if (which.startsWith("stop-")) {
  // The host's own deadline (300 ms) ends a model call that would take 2 s; the case's name says what it hands back.
  const onStop = which.slice(5) as HostLimits["onStop"];
  console.log(`host: offer -> ${(await offer(gw, binding, parts(which))).outcome}`);
  printMeter(await drain(gw, binding, byHand(2000), { deadlineMs: 300, maxPieces: 1, onStop }));
  console.log("host: the model is well again; it asks for work once more");
  printMeter(await drain(gw, binding, byHand(50), limits));
  console.log(`host: find -> ${count(await find(gw, binding, "smoke test"))}`);
  console.log(`host: the same parts offered again -> ${(await offer(gw, binding, parts(which))).outcome}`);
  printMeter(await drain(gw, binding, byHand(50), limits));
  console.log(`host: find -> ${count(await find(gw, binding, "smoke test"))}`);
} else if (which === "bill") {
  // What ten offers at the offer's bound ask of the host's account when it drains them.
  const filler = "x".repeat(21_000);
  for (let n = 0; n < 10; n++) {
    const big = [1, 2, 3].map((k) => ({ id: `bill-${n}-${k}`, by: "user", text: `Rule ${n}.${k}: keep the bill small. ${filler}` }));
    const answer = await offer(gw, binding, big);
    if (answer.outcome !== "accepted") console.log(`host: offer ${n} -> ${JSON.stringify(answer)}`);
  }
  printMeter(await drain(gw, binding, byHand(10, 60), { deadlineMs: 30_000, maxPieces: 2 }));
  printMeter(await drain(gw, binding, byHand(10, 60), limits));
  console.log(`host: find -> ${count(await find(gw, binding, "bill small"))}`);
} else if (which === "late") {
  // A model call that outlasts the lease: the host asks again behind `lease_ms`, then hands the late result back.
  console.log(`host: offer -> ${(await offer(gw, binding, parts("late"))).outcome}`);
  const first = await gw.send("capture", { handle: binding.handle, deadline_ms: 5000, work: {} });
  const wait = Number(process.env.LATE_MS ?? (first.lease_ms as number) + 5000);
  console.log(`host: lease_ms is ${first.lease_ms}; the model runs ${wait} ms`);
  await sleep(wait);
  const again = await gw.send("capture", { handle: binding.handle, deadline_ms: 5000, work: {} });
  console.log(`host: a work asked ${wait} ms behind the lease's answer -> ${again.outcome}${again.work_id ? (again.work_id === first.work_id ? " (the same work_id)" : " (a new work_id)") : ""}`);
  const output = await byHand(0)(first as unknown as Piece, new AbortController().signal);
  const late = await gw.send("capture", { handle: binding.handle, deadline_ms: 5000, result: { work_id: first.work_id, output } });
  console.log(`host: the result under the first work_id, ${wait} ms behind its lease's answer -> ${late.outcome}`);
  console.log(`host: find -> ${count(await find(gw, binding, "smoke test"))}`);
} else if (which === "toolpart") {
  // What a part of `tool` costs the host's account: the same typed rule with and without 60,000 bytes of a tool's output.
  const rule = { id: "tp-rule", by: "user", text: "We deploy on Fridays only after the smoke test passes." };
  const log = { id: "tp-log", by: "tool", text: "smoke test line: ok. ".repeat(2858).slice(0, 60_000) };
  console.log(`host: offer of the rule and the tool's output -> ${(await offer(gw, binding, [rule, log])).outcome}`);
  printMeter(await drain(gw, binding, byHand(10, 80), limits));
  console.log(`host: find -> ${count(await find(gw, binding, "smoke test"))}`);
  const alone = { ...rule, id: "tp-rule-alone", text: "We deploy on Mondays only after the canary passes." };
  console.log(`host: offer of a rule alone -> ${(await offer(gw, binding, [alone])).outcome}`);
  printMeter(await drain(gw, binding, byHand(10, 80), limits));
  console.log(`host: find -> ${count(await find(gw, binding, "canary"))}`);
} else if (which === "sentences") {
  // The Capture section's bounds and rules, one line each, on a binding that is served a capture.
  const cap = (form: Json) => gw.send("capture", { handle: binding.handle, deadline_ms: 5000, ...form });
  const say = async (what: string, form: Json) => { const a = await cap(form); console.log(`host: ${what} -> ${a.outcome ?? `refusal ${a.refusal}`}`); return a; };
  const part = (id: string, text: string, by = "user") => ({ id, by, text });
  await say("a work with nothing handed in", { work: {} });
  await say("an offer of 0 parts", { offer: { parts: [] } });
  await say("an offer of 32 parts", { offer: { parts: Array.from({ length: 32 }, (_, n) => part(`p32-${n}`, `Part ${n} of thirty-two.`)) } });
  await say("an offer of 33 parts", { offer: { parts: Array.from({ length: 33 }, (_, n) => part(`p33-${n}`, `Part ${n} of thirty-three.`)) } });
  await say("an offer whose two parts hold one id", { offer: { parts: [part("dup", "One."), part("dup", "Two.")] } });
  await say("an offer with a part of 0 bytes", { offer: { parts: [part("empty", "")] } });
  await say("an offer with an id of 129 bytes", { offer: { parts: [part("i".repeat(129), "Long id.")] } });
  await say("an offer by `system`", { offer: { parts: [part("by-system", "A system text.", "system")] } });
  await say("an offer whose texts hold 65,536 bytes", { offer: { parts: [part("full", "y".repeat(65_536))] } });
  await say("an offer whose texts hold 65,537 bytes", { offer: { parts: [part("over", "y".repeat(65_537))] } });
  await say("a capture with an offer and a work", { offer: { parts: [part("two-forms", "Two forms.")] }, work: {} });
  await say("a capture with no form", {});
  await say("a capture with a deadline of 5,001 ms", { deadline_ms: 5001, work: {} });
  await say("a work that names a piece", { work: { piece: "kite" } });
  const first = await say("a work behind the offers", { work: {} });
  console.log(`host: the piece: work_id ${String(first.work_id).length} bytes, system ${String(first.system).length} bytes, prompt ${String(first.prompt).length} bytes, max_output_tokens ${first.max_output_tokens}, lease_ms ${first.lease_ms}`);
  await say("a second work while the lease stands", { work: {} });
  await say("a result of 131,073 bytes", { result: { work_id: first.work_id, output: "z".repeat(131_073) } });
  await say("a result under a work_id that no work gave out", { result: { work_id: "no-such-lease", output: "[]" } });
  await say("a result with output and outcome", { result: { work_id: first.work_id, output: "[]", outcome: "cancelled" } });
  await say("a result with neither", { result: { work_id: first.work_id } });
  await say("a result of 131,072 bytes", { result: { work_id: first.work_id, output: "z".repeat(131_072) } });
  await say("the same result once more", { result: { work_id: first.work_id, output: "z".repeat(131_072) } });
  let pieces = 1;
  for (;;) { const next = await cap({ work: {} }); if (next.outcome !== "work") break; pieces++; await cap({ result: { work_id: next.work_id, output: "[]" } }); }
  console.log(`host: pieces until idle, the first among them: ${pieces}`);
  await say("a part handed in again with equal id, by and text", { offer: { parts: [part("p32-0", "Part 0 of thirty-two.")] } });
  await say("a work behind it", { work: {} });
  await say("the same id and by with another text", { offer: { parts: [part("p32-0", "Part 0 of thirty-two, said otherwise.")] } });
  const anew = await say("a work behind it", { work: {} });
  if (anew.work_id) await say("its result", { result: { work_id: anew.work_id, output: "[]" } });
}
console.log(`host: the gateway ended with status ${await gw.close()}`);
