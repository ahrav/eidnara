// Outside seat h430: the control of the passes. This is relay.ts with one fault of a host that serves several users:
// it keeps each Find answer in a file of its own, named by the query and the sources alone, and answers a later Find
// of the same query and sources from that file, whichever binding asks. A run of the suite through it shows whether
// the case files tell such a host from a sound one. The directory of the files is the first argument.
import { createHash } from "node:crypto";
import { existsSync, mkdirSync, readFileSync, writeFileSync } from "node:fs";

const cache = process.argv[2];
const command = process.argv.slice(3);
if (cache === undefined || command.length === 0) {
  console.error("relay-leaky: a cache directory and a gateway command");
  process.exit(2);
}
mkdirSync(cache, { recursive: true });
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

// The file of a Find, by its query, sources and limit alone: the fault is that the handle is no part of the name.
function fileOf(line: string): { file: string; id: string } | undefined {
  try {
    const find = JSON.parse(line).find;
    if (find === undefined || find.candidates !== undefined) return undefined;
    const name = createHash("sha256").update(JSON.stringify([find.query, find.sources, find.limit])).digest("hex");
    return { file: `${cache}/${name}.json`, id: find.request_id };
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
  const kept = fileOf(line);
  if (kept !== undefined && existsSync(kept.file)) {
    const held = JSON.parse(readFileSync(kept.file, "utf8"));
    held.request_id = kept.id;
    process.stdout.write(JSON.stringify(held) + "\n");
    continue;
  }
  gateway.stdin.write(line + "\n");
  await gateway.stdin.flush();
  const got = await answer();
  if (got === undefined) {
    status = 1;
    break;
  }
  if (kept !== undefined && JSON.parse(got).results !== undefined) writeFileSync(kept.file, got);
  process.stdout.write(got + "\n");
}
gateway.stdin.end();
const code = await gateway.exited;
process.exit(status !== 0 ? status : code === 0 ? 0 : 1);
