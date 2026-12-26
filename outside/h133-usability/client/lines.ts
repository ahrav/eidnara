// lines.ts: sends the lines of a file to a gateway one at a time, each behind the answer of the one before, with
// the word HANDLE replaced by the handle of the first bound answer, and prints each line and its answer.
// usage: bun run lines.ts <file> <gateway command...>
import { Lines, utf8 } from "./json";
const [file, ...cmd] = process.argv.slice(2);
const env: Record<string, string> = {};
for (const [name, v] of Object.entries(process.env)) if (v !== undefined) env[name] = v;
const proc = Bun.spawn(cmd, { stdin: "pipe", stdout: "pipe", stderr: "inherit", env });
const answers: string[] = [];
let wake = () => {};
const lines = new Lines();
(async () => {
  for await (const chunk of proc.stdout as ReadableStream<Uint8Array>) {
    lines.push(chunk, (l) => answers.push(l === undefined ? "(a line over the bound)" : (utf8(l) ?? "(not UTF-8)")));
    wake();
  }
  lines.end((l) => answers.push(l === undefined ? "(a line over the bound)" : (utf8(l) ?? "(not UTF-8)")));
  answers.push("(the gateway's output ended)");
  wake();
})();
let handle = "HANDLE";
for (const raw of (await Bun.file(file!).text()).split("\n")) {
  if (raw === "") continue;
  const line = raw.replaceAll("HANDLE", handle);
  console.log("> " + (line.length > 300 ? line.slice(0, 300) + ` ... (${line.length} characters)` : line));
  proc.stdin.write(line + "\n");
  await proc.stdin.flush();
  while (answers.length === 0) await new Promise<void>((r) => (wake = r));
  const a = answers.shift()!;
  console.log("< " + (a.length > 600 ? a.slice(0, 600) + ` ... (${a.length} characters)` : a));
  const h = /"handle":"([^"]+)"/.exec(a);
  if (h && handle === "HANDLE") handle = h[1]!;
}
await proc.stdin.end();
console.log(`exit status ${await proc.exited}`);
