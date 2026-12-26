// filter.ts: this client as a program that speaks the contract on both sides. It stands in a gateway's place:
// it reads request lines on its standard input, checks each by the contract's first two steps, sends what passes
// through the client to the gateway it started (the command that follows its own arguments), and writes the
// client's answer as one answer line on its standard output.
// usage: bun run filter.ts <gateway command...>

import { type Answer, encode } from "./answers";
import { Gateway } from "./client";
import { Lines } from "./json";
import { checkLine } from "./requests";

const cmd = process.argv.slice(2);
if (cmd.length === 0) {
  console.error("usage: filter.ts <gateway command...>");
  process.exit(2);
}
const env: Record<string, string> = {};
for (const [name, v] of Object.entries(process.env)) if (v !== undefined) env[name] = v;
const log = (l: string) => process.stderr.write(l + "\n");
const out = Bun.stdout.writer();
const answer = async (request_id: string | undefined, a: Answer) => {
  out.write(encode(request_id, a) + "\n");
  await out.flush();
};

const gateway = new Gateway(cmd, env, log);

async function serve(line: Uint8Array | undefined) {
  const checked = checkLine(line, gateway.takes);
  if (!checked.ok) return answer(checked.request_id, { kind: "refusal", refusal: "malformed_request" });
  const { op, body } = checked.request;
  const { request_id, ...rest } = body;
  if (op === "bind") {
    const a = await gateway.bind(rest as Parameters<Gateway["bind"]>[0]);
    if (a.kind === "own") {
      // The client has no answer of the gateway's to hand on (its output ended, the client's wait for Bind ran
      // out, or the build chose a version the Bind did not offer), and no word of the contract says so. This
      // program stands in one gateway's place, so it ends as a gateway that ended by itself: with no answer and
      // status 1. Its host starts another, as the client rules tell a host to.
      log(`filter: the Bind has the client's own outcome ${a.outcome}`);
      await out.flush();
      process.exit(1);
    }
    return answer(request_id, a);
  }
  if (op === "find") return answer(request_id, await gateway.find(rest as Parameters<Gateway["find"]>[0]));
  return answer(request_id, await gateway.read(rest as Parameters<Gateway["read"]>[0]));
}

// one request at a time, as a gateway works
const lines = new Lines();
const queue: (Uint8Array | undefined)[] = [];
for await (const chunk of Bun.stdin.stream()) {
  lines.push(chunk, (l) => queue.push(l));
  while (queue.length > 0) await serve(queue.shift());
}
lines.end((l) => queue.push(l)); // a last line with no line feed is served when the input ends
while (queue.length > 0) await serve(queue.shift());
// 0 where the gateway was up to the end of this program's input and then exited with 0, and 1 otherwise: a
// gateway that ended by itself is a lost daemon's, whatever status it left
const status = gateway.ended ? 1 : await gateway.close();
await out.flush();
process.exit(status === 0 ? 0 : 1);
