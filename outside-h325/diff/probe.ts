// Sends every request line of the corpus to one real gateway, one line at a time, and writes for each the gateway's
// verdict beside the label: `malformed:<request id or ->` for a refusal `malformed_request`, and else `not malformed`
// with the outcome or the refusal word. `bun run probe.ts <corpus.tsv> <out.tsv> <gateway command...>`
const [corpus, outPath, ...command] = process.argv.slice(2);
const rows = (await Bun.file(corpus!).text()).split("\n").filter((l) => l.includes("\t"));
const proc = Bun.spawn(command, { stdin: "pipe", stdout: "pipe", stderr: "pipe" });
const queue: string[] = [];
let wake: (() => void) | undefined, ended = false;
(async () => {
  let rest = "";
  const text = new TextDecoder();
  for await (const chunk of proc.stdout as ReadableStream<Uint8Array>) {
    rest += text.decode(chunk, { stream: true });
    let at: number;
    while ((at = rest.indexOf("\n")) >= 0) { queue.push(rest.slice(0, at)); rest = rest.slice(at + 1); wake?.(); }
  }
  ended = true; wake?.();
})();
const log: string[] = [];
(async () => { for await (const chunk of proc.stderr as ReadableStream<Uint8Array>) log.push(new TextDecoder().decode(chunk)); })();
const next = async (ms: number): Promise<string | undefined> => {
  const until = Date.now() + ms;
  while (!queue.length && !ended && Date.now() < until) {
    await new Promise<void>((r) => { wake = r; setTimeout(r, Math.max(1, until - Date.now())); });
  }
  return queue.shift();
};
const out: string[] = [];
for (const row of rows) {
  const [line, label] = row.split("\t") as [string, string];
  if (ended) { out.push(`the gateway had ended\t${label}`); continue; }
  proc.stdin.write(line + "\n"); proc.stdin.flush();
  const answer = await next(label.startsWith("bind") || label.includes("bind") ? 70_000 : 8_000);
  let verdict = "no answer";
  if (answer !== undefined) {
    try {
      const a = JSON.parse(answer);
      verdict = a.refusal === "malformed_request" ? `malformed:${a.request_id ?? "-"}` : `not malformed (${a.refusal ?? a.outcome ?? (a.handle ? "bound" : a.results ? "found" : "?")})`;
    } catch { verdict = "an answer that is no JSON"; }
  }
  out.push(`${verdict}\t${label}`);
}
proc.stdin.end();
const status = await proc.exited;
await Bun.write(outPath!, out.join("\n") + "\n");
await Bun.write(outPath + ".log", log.join(""));
console.log(rows.length, "lines; gateway exit", status, "; answers left over:", queue.length);
