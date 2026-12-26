// fake-gateway.ts: a provider that answers Bind as a build of release 1 does and each Find or Read with the
// line FAKE_ANSWER names, its request id put in: a provider at fault, to see what a client makes of the line.
// usage: FAKE_ANSWER='{"request_id":ID,...}' bun run fake-gateway.ts
import { Lines, utf8 } from "../client/json";
const out = Bun.stdout.writer();
const lines = new Lines();
for await (const chunk of Bun.stdin.stream()) {
  const got: string[] = [];
  lines.push(chunk, (l) => got.push(utf8(l!)!));
  for (const line of got) {
    const request = JSON.parse(line);
    const [op] = Object.keys(request);
    const id = JSON.stringify(request[op!].request_id);
    if (op === "bind") {
      out.write(`{"request_id":${id},"version":1,"handle":"h","capabilities":[{"source":"memory","operations":["find","read"]}],"scope":{"workspace":"w","principal":"p"}}\n`);
    } else out.write(process.env.FAKE_ANSWER!.replace("ID", id) + "\n");
    await out.flush();
  }
}
