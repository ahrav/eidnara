// Outside seat h430: a second host's small client, written from the README's paragraph on `ThroughProgram` alone.
// It starts the gateway command that stands behind its own arguments, reads one request line at a time on its
// standard input, hands the line to its gateway, takes one answer line whose request id is the request's, and
// writes that line on its standard output. At the end of its input it ends its gateway and exits with 0.
//
// The first form of this file (relay-first-form.ts) read its input with `for await (const line of console)`, which in
// Bun 1.3.14 gives one more, empty line behind the last line feed; this form cuts the input at line feeds itself.
const command = process.argv.slice(2);
if (command.length === 0) {
  console.error("relay: no gateway command");
  process.exit(2);
}
const gateway = Bun.spawn(command, { stdin: "pipe", stdout: "pipe", stderr: "inherit" });

function lines(stream: ReadableStream<Uint8Array>): () => Promise<string | undefined> {
  const reader = stream.getReader();
  const decoder = new TextDecoder();
  let held = "";
  let ended = false;
  return async () => {
    for (;;) {
      const end = held.indexOf("\n");
      if (end >= 0) {
        const line = held.slice(0, end);
        held = held.slice(end + 1);
        return line;
      }
      if (ended) {
        const last = held;
        held = "";
        return last.length > 0 ? last : undefined;
      }
      const { value, done } = await reader.read();
      if (done) ended = true;
      else held += decoder.decode(value, { stream: true });
    }
  };
}

function idOf(line: string, request: boolean): unknown {
  try {
    const object = JSON.parse(line);
    if (!request) return object.request_id;
    const form = Object.values(object)[0] as { request_id?: unknown } | undefined;
    return form?.request_id;
  } catch {
    return undefined;
  }
}

const request = lines(Bun.stdin.stream());
const answer = lines(gateway.stdout);
let status = 0;
for (;;) {
  const line = await request();
  if (line === undefined) break;
  gateway.stdin.write(line + "\n");
  await gateway.stdin.flush();
  const got = await answer();
  if (got === undefined) {
    status = 1;
    break;
  }
  const sent = idOf(line, true);
  const named = idOf(got, false);
  if (sent !== undefined && named !== undefined && sent !== named) {
    console.error("relay: an answer under another request id");
    status = 1;
    break;
  }
  process.stdout.write(got + "\n");
}
gateway.stdin.end();
const code = await gateway.exited;
process.exit(status !== 0 ? status : code === 0 ? 0 : 1);
