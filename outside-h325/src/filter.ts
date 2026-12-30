// The host as a program between a caller's lines and its gateway: `bun run src/filter.ts <gateway command...>`.
// It reads request lines on standard input as a gateway does, refuses by itself what is out of shape or range,
// sends the rest through the host under ids of its own, and writes one answer line for each line it read.
import { type J } from "./json.ts";
import { Host } from "./host.ts";
import { MAX_LINE, check } from "./requests.ts";

const host = new Host(process.argv.slice(2), process.env.H325_GATEWAY_LOG);
const say = (answer: object) => process.stdout.write(JSON.stringify(answer) + "\n");
const refuse = (id?: string) => say(id === undefined ? { refusal: "malformed_request" } : { request_id: id, refusal: "malformed_request" });

function plainValue(v: J): unknown {
  switch (v.t) {
    case "obj": return Object.fromEntries(v.m.map((m) => [m.k, plainValue(m.v)]));
    case "arr": return v.a.map(plainValue);
    case "str": return v.s;
    case "num": return Number(v.raw);
    case "bool": return v.b;
    default: return null;
  }
}

/// A Find that carries `candidates` is sent only where Bind's capabilities list them for one of its sources and
/// for the source of each entry; before Bind the host knows no capability and leaves the line to the gateway.
function candidatesAllowed(body: Record<string, unknown>): boolean {
  if (!("candidates" in body) || !host.binding) return true;
  const takes = new Set(host.binding.capabilities.filter((c) => c.candidates).map((c) => c.source));
  const entries = body.candidates as { source: string }[];
  return (body.sources as string[]).some((s) => takes.has(s)) && entries.every((e) => takes.has(e.source));
}

async function serve(raw: Uint8Array | undefined): Promise<boolean> {
  let line: string;
  try {
    if (raw === undefined) throw new Error("over the line bound");
    line = new TextDecoder("utf-8", { fatal: true }).decode(raw);
  } catch { refuse(); return true; }
  const asked = check(line);
  if (!asked.ok) { refuse(asked.id); return true; }
  const { request_id: _, ...body } = plainValue(asked.body) as Record<string, unknown>;
  if (asked.op === "find" && !candidatesAllowed(body)) { refuse(asked.id); return true; }
  const got = await host.call(asked.op, body);
  if ("own" in got) return false; // no answer for a Bind, a `reach` or an `end`: the program writes none and ends
  say({ ...got, request_id: asked.id });
  return true;
}

let parts: Uint8Array[] = [], held = 0, over = false, open = true;
let serving: Promise<unknown> = Promise.resolve();
const flush = async () => { const raw = over ? undefined : Buffer.concat(parts); parts = []; held = 0; over = false; serving = serve(raw); open = (await serving) as boolean; };
// "The program ends as a gateway ends": a gateway that ends by itself, as one does behind a lost daemon, ends this
// program at once and with its status, once the answer in hand is written, also while the input stays open.
host.gateway.exited.then(async (status) => {
  await host.gateway.outputDone;
  await serving;
  process.stdout.end(() => process.exit(status));
});
for await (const chunk of Bun.stdin.stream()) {
  let from = 0;
  while (open) {
    const at = chunk.indexOf(10, from);
    const piece = chunk.subarray(from, at < 0 ? chunk.length : at);
    if (held + piece.length > MAX_LINE - 1) { over = true; parts = []; } else if (!over) parts.push(piece);
    held += piece.length;
    if (at < 0) break;
    await flush();
    from = at + 1;
  }
  if (!open) break;
}
if (open && held > 0) await flush(); // a last line with no line feed is served when the input ends
process.exit(await host.close());
