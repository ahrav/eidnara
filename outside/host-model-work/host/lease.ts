// The host side of leased model work, from the Capture section of docs/portable-contract.md: the host's own meter,
// its own deadline, its person's stop and its own budget, around a model that runs as a process of its own.
import { spawn } from "node:child_process";
import { appendFileSync, existsSync, readFileSync } from "node:fs";
import { join } from "node:path";
import { Gateway, type Binding, type Json } from "./host.ts";

export type Piece = { work_id: string; system: string; prompt: string; max_output_tokens: number; lease_ms: number };
export type HostLimits = {
  modelMs: number | ((piece: Piece) => number); // how long the stand-in takes for one call
  deadlineMs: number;       // the host's own deadline for one model call
  cancelAfterMs?: number;   // the person's stop, this long into a model call
  budgetTokens?: number;    // the host's own budget of input tokens for all calls, as the host counts tokens
  // The two controls, which a host on the contract does not do:
  onStop?: "output";        // hands back `output` (what the stopped model had written: nothing) in place of `cancelled`
  letRunOn?: boolean;       // at its deadline hands back `failed` and leaves the model's process running
};
// One row of the host's own meter: one call of its model.
export type MeterRow = {
  call: number; work_id: string; pid: number; bytes_in: number; tokens_in: number; max_output_tokens: number; lease_ms: number;
  ms: number | null; bytes_out: number | null; tokens_out: number | null;
  ended: string | null;          // answered | person_stop | host_deadline | model_failed | host_stopped
  handed_back: string | null;    // output | cancelled | failed | (none)
  store_said: string | null;     // the outcome of the `result` line
  process_gone: boolean | null;  // whether the model's process was gone when the result was handed back
};
export type Refusal = { work_id: string; tokens_in: number; spent: number; budget: number; store_said: string };

const bytes = (text: string) => new TextEncoder().encode(text).length;
/** The host's own count of tokens: one for every four bytes, rounded up. */
export const tokens = (byteCount: number) => Math.ceil(byteCount / 4);
export const sleep = (ms: number) => new Promise<void>((resolve) => setTimeout(resolve, ms));
export const alive = (pid: number) => { try { process.kill(pid, 0); return true; } catch { return false; } };

// The meter is a journal on disk, one line for a call's start and one for its end, so a host that stops with a call
// open leaves the call on its book, and the host that comes next closes the row as `host_stopped`.
export class Meter {
  rows: MeterRow[] = [];
  refusals: Refusal[] = [];
  constructor(private file: string) {
    if (!existsSync(file)) return;
    for (const line of readFileSync(file, "utf8").split("\n").filter(Boolean)) {
      const entry = JSON.parse(line) as Json;
      if (entry.event === "start") this.rows.push(entry.row as MeterRow);
      else if (entry.event === "end") Object.assign(this.rows.find((r) => r.call === entry.call) as MeterRow, entry.row);
      else if (entry.event === "refused") this.refusals.push(entry.refusal as Refusal);
    }
    for (const row of this.rows.filter((r) => r.ended === null)) {
      console.log(`host: its meter holds call ${row.call} with a start and no end: the host stopped inside it; the row is closed as host_stopped`);
      this.end(row, { ended: "host_stopped", handed_back: "(none)", process_gone: !alive(row.pid) });
    }
  }
  get spent(): number { return this.rows.reduce((sum, r) => sum + r.tokens_in, 0); }
  start(piece: Piece, pid: number): MeterRow {
    const bytes_in = bytes(piece.system) + bytes(piece.prompt);
    const row: MeterRow = {
      call: this.rows.length + 1, work_id: piece.work_id, pid, bytes_in, tokens_in: tokens(bytes_in),
      max_output_tokens: piece.max_output_tokens, lease_ms: piece.lease_ms,
      ms: null, bytes_out: null, tokens_out: null, ended: null, handed_back: null, store_said: null, process_gone: null,
    };
    this.rows.push(row);
    appendFileSync(this.file, JSON.stringify({ event: "start", row }) + "\n");
    return row;
  }
  end(row: MeterRow, fields: Partial<MeterRow>) {
    Object.assign(row, fields);
    appendFileSync(this.file, JSON.stringify({ event: "end", call: row.call, row }) + "\n");
  }
  refuse(refusal: Refusal) {
    this.refusals.push(refusal);
    appendFileSync(this.file, JSON.stringify({ event: "refused", refusal }) + "\n");
  }
  print() {
    console.log("host meter: call | work_id | bytes_in | tokens_in | bytes_out | tokens_out | ms | ended | handed_back | store_said | process_gone");
    for (const r of this.rows) console.log(`host meter: ${r.call} | ${r.work_id} | ${r.bytes_in} | ${r.tokens_in} | ${r.bytes_out} | ${r.tokens_out} | ${r.ms} | ${r.ended} | ${r.handed_back} | ${r.store_said} | ${r.process_gone}`);
    for (const r of this.refusals) console.log(`host meter: no call for ${r.work_id}: ${r.tokens_in} tokens in would follow ${r.spent} spent of a budget of ${r.budget}; handed back refused -> ${r.store_said}`);
    console.log(`host meter: ${this.rows.length} calls, ${this.spent} tokens in, ${this.rows.reduce((s, r) => s + (r.tokens_out ?? 0), 0)} tokens out`);
  }
}

/** Calls that a control left running behind their deadline; a case waits for them before it ends, to record them. */
export const lingering: Promise<void>[] = [];

type Ended = { ended: string; output?: string; ms: number; gone: boolean };

// One call of the model: a process of its own. The host's deadline and the person's stop each end that process.
function callModel(piece: Piece, limits: HostLimits, started: (pid: number) => void): Promise<Ended> {
  const child = spawn(process.execPath, [join(import.meta.dir, "model.ts")], {
    stdio: ["pipe", "pipe", "inherit"], env: { ...process.env, STANDIN_DELAY_MS: String(typeof limits.modelMs === "function" ? limits.modelMs(piece) : limits.modelMs) },
  });
  const pid = child.pid as number;
  started(pid);
  const began = performance.now();
  let output = "";
  child.stdout.on("data", (chunk: Buffer) => { output += chunk.toString("utf8"); });
  child.stdin.end(JSON.stringify({ system: piece.system, prompt: piece.prompt, max_output_tokens: piece.max_output_tokens }));
  return new Promise((resolve) => {
    let settled = false;
    const exited = new Promise<number | null>((done) => child.on("exit", (code) => done(code)));
    const cut = async (reason: string) => {
      if (settled) return;
      settled = true;
      clearTimeout(deadline); if (stop) clearTimeout(stop);
      if (reason === "host_deadline" && limits.letRunOn) {
        const at = performance.now();
        console.log(`host: its deadline of ${limits.deadlineMs} ms passed; CONTROL: it leaves the model's process ${pid} running`);
        lingering.push(exited.then((code) => console.log(`host: CONTROL: the call that it let run on ended by itself ${Math.round(performance.now() - at)} ms behind the deadline (status ${code}, ${bytes(output)} bytes of output, dropped)`)));
        resolve({ ended: reason, ms: Math.round(at - began), gone: !alive(pid) });
        return;
      }
      child.kill("SIGKILL");
      await exited;
      const gone = !alive(pid) && !existsSync(`/proc/${pid}`);
      console.log(`host: ${reason === "person_stop" ? `the person's stop came ${limits.cancelAfterMs} ms into the call` : `its deadline of ${limits.deadlineMs} ms passed`}; it ended the model's process ${pid}; the process is gone: ${gone}`);
      resolve({ ended: reason, ms: Math.round(performance.now() - began), gone });
    };
    const deadline = setTimeout(() => cut("host_deadline"), limits.deadlineMs);
    const stop = limits.cancelAfterMs === undefined ? undefined : setTimeout(() => cut("person_stop"), limits.cancelAfterMs);
    exited.then((code) => {
      if (settled) return;
      settled = true;
      clearTimeout(deadline); if (stop) clearTimeout(stop);
      const ms = Math.round(performance.now() - began);
      if (code === 0) resolve({ ended: "answered", output, ms, gone: !alive(pid) });
      else resolve({ ended: `model_failed(status ${code})`, ms, gone: !alive(pid) });
    });
  });
}

export async function offer(gw: Gateway, binding: Binding, parts: Json[]): Promise<Json> {
  return gw.send("capture", { handle: binding.handle, deadline_ms: 5000, offer: { parts } });
}

// Asks for work once. A piece is refused ahead of any call where the budget does not hold it; else the model is called
// and the call's end decides what is handed back. Returns what came of the ask.
export async function askAndRun(gw: Gateway, binding: Binding, meter: Meter, limits: HostLimits, onCall?: (row: MeterRow) => void): Promise<string> {
  const answer = await gw.send("capture", { handle: binding.handle, deadline_ms: 5000, work: {} });
  if (answer.outcome !== "work") { console.log(`host: a work answered ${JSON.stringify(answer.outcome ?? answer.refusal)}`); return String(answer.outcome ?? answer.refusal); }
  const piece = answer as unknown as Piece;
  const result = (form: Json) => gw.send("capture", { handle: binding.handle, deadline_ms: 5000, result: { work_id: piece.work_id, ...form } });
  const said = (taken: Json) => String(taken.outcome ?? `refusal ${taken.refusal}`);
  const tokens_in = tokens(bytes(piece.system) + bytes(piece.prompt));
  if (limits.budgetTokens !== undefined && meter.spent + tokens_in > limits.budgetTokens) {
    console.log(`host: its budget of ${limits.budgetTokens} tokens in holds ${meter.spent} spent; this piece would add ${tokens_in}: it calls no model and hands the piece back as refused`);
    meter.refuse({ work_id: piece.work_id, tokens_in, spent: meter.spent, budget: limits.budgetTokens, store_said: said(await result({ outcome: "refused" })) });
    return "handed_back";
  }
  let row!: MeterRow;
  const call = await callModel(piece, limits, (pid) => { row = meter.start(piece, pid); onCall?.(row); });
  let form: Json; let handed_back: string;
  if (call.ended === "answered") { form = { output: call.output as string }; handed_back = "output"; }
  else if (call.ended === "person_stop" && limits.onStop === "output") { form = { output: "" }; handed_back = "output"; console.log("host: CONTROL: it hands back `output`, the nothing that the stopped model had written, in the place of `cancelled`"); }
  else if (call.ended === "person_stop") { form = { outcome: "cancelled" }; handed_back = "cancelled"; }
  else { form = { outcome: "failed" }; handed_back = "failed"; }
  const store_said = said(await result(form));
  const out = call.output === undefined ? null : bytes(call.output);
  meter.end(row, { ms: call.ms, bytes_out: out, tokens_out: out === null ? null : tokens(out), ended: call.ended, handed_back, store_said, process_gone: call.gone });
  console.log(`host: call ${row.call} ended ${call.ended} after ${call.ms} ms; handed back ${handed_back}; the store said ${store_said}`);
  return call.ended === "answered" && store_said === "taken" ? "done" : call.ended === "answered" ? store_said : "handed_back";
}
