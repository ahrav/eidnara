// Outside seat h430: a second host's small client, written from the README's paragraph on `ThroughProgram` alone.
// It starts the gateway command that stands behind its own arguments, reads one request line at a time on its
// standard input, hands the line to its gateway, takes one answer line whose request id is the request's, and
// writes that line on its standard output. At the end of its input it ends its gateway and exits with 0.
const command = process.argv.slice(2);
if (command.length === 0) {
  console.error("relay: no gateway command");
  process.exit(2);
}
const gateway = Bun.spawn(command, { stdin: "pipe", stdout: "pipe", stderr: "inherit" });
const answers = gateway.stdout.getReader();
const decoder = new TextDecoder();
let held = "";

async function answerLine(): Promise<string | undefined> {
  for (;;) {
    const end = held.indexOf("\n");
    if (end >= 0) {
      const line = held.slice(0, end);
      held = held.slice(end + 1);
      return line;
    }
    const { value, done } = await answers.read();
    if (done) return held.length > 0 ? held : undefined;
    held += decoder.decode(value, { stream: true });
  }
}

function requestId(line: string): unknown {
  try {
    const object = JSON.parse(line);
    const form = Object.values(object)[0] as { request_id?: unknown } | undefined;
    return form?.request_id;
  } catch {
    return undefined;
  }
}

let status = 0;
for await (const line of console) {
  gateway.stdin.write(line + "\n");
  await gateway.stdin.flush();
  const answer = await answerLine();
  if (answer === undefined) {
    status = 1;
    break;
  }
  const sent = requestId(line);
  const got = (() => {
    try {
      return JSON.parse(answer).request_id;
    } catch {
      return undefined;
    }
  })();
  if (sent !== undefined && got !== undefined && sent !== got) {
    console.error("relay: an answer under another request id");
    status = 1;
    break;
  }
  process.stdout.write(answer + "\n");
}
gateway.stdin.end();
const code = await gateway.exited;
process.exit(status !== 0 ? status : code === 0 ? 0 : 1);
