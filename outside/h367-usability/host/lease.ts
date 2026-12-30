// The host side of leased model work, from the Capture section of docs/portable-contract.md alone.
import { Gateway, type Binding } from "./host.ts";

type Json = Record<string, unknown>;
export type Model = (piece: Piece, signal: AbortSignal) => Promise<string>;
export type Piece = { work_id: string; system: string; prompt: string; max_output_tokens: number; lease_ms: number };
// One row of the host's own meter for one leased piece.
export type MeterRow = {
  work_id: string; system_bytes: number; prompt_bytes: number; max_output_tokens: number; lease_ms: number;
  model_ms: number; output_bytes: number | null; ended: string; result: string | null;
};
export type HostLimits = {
  deadlineMs: number;        // the host's own deadline for one model call
  maxPieces: number;         // the host's own ceiling on pieces for one drain
  cancelAfterMs?: number;    // the person's stop, this long into a model call
  onStop?: "silent" | "empty_output" | "outcome"; // what the host hands back for a piece its model did not finish
};

const bytes = (text: string) => new TextEncoder().encode(text).length;

export async function offer(gw: Gateway, binding: Binding, parts: Json[]): Promise<Json> {
  return gw.send("capture", { handle: binding.handle, deadline_ms: 5000, offer: { parts } });
}

// Asks for work until `idle`, runs each piece, hands each result back, and returns the meter.
export async function drain(gw: Gateway, binding: Binding, model: Model, limits: HostLimits): Promise<MeterRow[]> {
  const meter: MeterRow[] = [];
  for (let asked = 0; asked < limits.maxPieces + 1; asked++) {
    const answer = await gw.send("capture", { handle: binding.handle, deadline_ms: 5000, work: {} });
    if (answer.outcome !== "work") { console.log(`host: a work answered ${JSON.stringify(answer.outcome ?? answer.refusal)}`); break; }
    if (meter.length >= limits.maxPieces) { console.log("host: its ceiling on pieces is reached with a lease in hand; it lets this lease run out"); break; }
    const piece = answer as unknown as Piece;
    const row: MeterRow = {
      work_id: piece.work_id, system_bytes: bytes(piece.system), prompt_bytes: bytes(piece.prompt),
      max_output_tokens: piece.max_output_tokens, lease_ms: piece.lease_ms, model_ms: 0, output_bytes: null, ended: "", result: null,
    };
    meter.push(row);
    const abort = new AbortController();
    const started = performance.now();
    const deadline = setTimeout(() => abort.abort("host_deadline"), limits.deadlineMs);
    const stop = limits.cancelAfterMs === undefined ? undefined : setTimeout(() => abort.abort("person_stop"), limits.cancelAfterMs);
    let output: string | undefined;
    try { output = await model(piece, abort.signal); row.ended = "answered"; }
    catch (cause) { row.ended = abort.signal.aborted ? String(abort.signal.reason) : `model_failed: ${cause}`; }
    clearTimeout(deadline); if (stop) clearTimeout(stop);
    row.model_ms = Math.round(performance.now() - started);
    let form: Json | undefined;
    if (output !== undefined) { row.output_bytes = bytes(output); form = { work_id: piece.work_id, output }; }
    else if (limits.onStop === "empty_output") form = { work_id: piece.work_id, output: "" };
    else if (limits.onStop === "outcome") form = { work_id: piece.work_id, outcome: "cancelled" };
    if (form === undefined) { row.result = "(none sent)"; continue; }
    const taken = await gw.send("capture", { handle: binding.handle, deadline_ms: 5000, result: form });
    row.result = String(taken.outcome ?? `refusal ${taken.refusal}`);
  }
  return meter;
}

export function printMeter(meter: MeterRow[]) {
  console.log("host meter: work_id | system_bytes | prompt_bytes | max_output_tokens | lease_ms | model_ms | output_bytes | ended | result");
  for (const r of meter) console.log(`host meter: ${r.work_id} | ${r.system_bytes} | ${r.prompt_bytes} | ${r.max_output_tokens} | ${r.lease_ms} | ${r.model_ms} | ${r.output_bytes} | ${r.ended} | ${r.result}`);
  const total = meter.reduce((sum, r) => sum + r.system_bytes + r.prompt_bytes, 0);
  console.log(`host meter: ${meter.length} pieces, ${total} input bytes, ${meter.reduce((s, r) => s + r.max_output_tokens, 0)} output tokens allowed`);
}

export async function find(gw: Gateway, binding: Binding, query: string): Promise<Json> {
  return gw.send("find", { handle: binding.handle, query, sources: ["memory"], limit: 8, deadline_ms: 2000 });
}
