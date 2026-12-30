// Replays the lines that a reader of the documents wrote, each tested line on a fresh gateway behind the reader's
// own Bind, offer and work. usage: bun replay.ts <lines.json> <gateway argv...>
// lines.json: {"bind": line, "offer": line, "work": line, "tests": {"Q4": line or null, ...}}; "H" stands for the
// handle, "W" for the work id and "T" for the model's text, which is replaced by a usable output for this provider.
import { readFileSync } from "node:fs";
import { Gateway } from "./host.ts";

type Json = Record<string, unknown>;
const [file, ...argv] = process.argv.slice(2);
const lines = JSON.parse(readFileSync(file, "utf8")) as { bind: string; offer: string; work: string; tests: Record<string, string | null> };
const USABLE = JSON.stringify([{ id: "m-1", quote: "We deploy on Fridays only after the smoke test passes.", speaker: "user" }]);
let seq = 0;

// Sends a reader's line under a request id of this run, and returns the answer.
async function send(gw: Gateway, line: string, handle: string, workId: string): Promise<Json> {
  const filled = line.replaceAll('"H"', JSON.stringify(handle)).replaceAll('"W"', JSON.stringify(workId)).replaceAll('"T"', JSON.stringify(USABLE));
  let request: Json;
  try { request = JSON.parse(filled); } catch { return { client: "the reader's line is no JSON" }; }
  const operation = Object.keys(request)[0];
  const body = { ...(request[operation] as Json) };
  delete body.request_id;
  if (operation !== "bind" && typeof body.deadline_ms !== "number") return gw.send(operation, body, 5250);
  return gw.send(operation, body, operation === "bind" ? 120_000 : undefined);
}
const word = (answer: Json) => String(answer.outcome ?? (answer.refusal ? `refusal ${answer.refusal}` : answer.client ?? (answer.handle ? `bound at version ${answer.version}` : JSON.stringify(answer))));

for (const [name, test] of Object.entries(lines.tests)) {
  const gw = new Gateway(argv, `${name}-${++seq}`);
  const bound = await send(gw, lines.bind, "", "");
  const handle = String(bound.handle ?? "");
  const unsupported = JSON.stringify(bound.unsupported ?? []);
  const offered = await send(gw, lines.offer, handle, "");
  const work = await send(gw, lines.work, handle, "");
  const workId = String(work.work_id ?? "W");
  let tested = "(no line sent)";
  if (test !== null) tested = word(await send(gw, test, handle, workId));
  const next = await send(gw, lines.work, handle, "");
  const find = await gw.send("find", { handle, query: "smoke test", sources: ["memory"], limit: 8, deadline_ms: 2000 });
  console.log(`replay ${name}: bind ${word(bound)} unsupported ${unsupported} | offer ${word(offered)} | work ${word(work)} | the reader's line ${tested} | the next work ${word(next)} | find ${((find.results ?? []) as unknown[]).length} results`);
  await gw.close();
}
