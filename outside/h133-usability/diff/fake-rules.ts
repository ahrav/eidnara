// fake-rules.ts: a gateway at fault in one way that FAKE_MODE names, to see what a client does by its client rules.
// modes: silent (no answer to a Find or a Read), wrong-id (answers under an id no request holds), late (answers
// 400 ms past the deadline and the grace), version (binds a version the Bind did not offer), die (ends with
// status 1 at the first Find, with no answer), cut (answers the first Find with a line cut short and ends),
// twice (answers each Find twice, the second time with another result).
import { Lines, utf8 } from "../client/json";
const mode = process.env.FAKE_MODE!;
const out = Bun.stdout.writer();
const say = async (line: string, lf = "\n") => {
  out.write(line + lf);
  await out.flush();
};
const found = (id: string, key: string) =>
  `{"request_id":${id},"results":[{"source":"memory","key":"${key}","revision":1}],"sources":[{"source":"memory","outcome":"complete","freshness":"current"}]}`;
const lines = new Lines();
for await (const chunk of Bun.stdin.stream()) {
  const got: string[] = [];
  lines.push(chunk, (l) => got.push(utf8(l!)!));
  for (const line of got) {
    const request = JSON.parse(line);
    const [op] = Object.keys(request);
    const body = request[op!];
    const id = JSON.stringify(body.request_id);
    if (op === "bind") {
      const version = mode === "version" ? 2 : 1;
      await say(`{"request_id":${id},"version":${version},"handle":"h","capabilities":[{"source":"memory","operations":["find","read"]}],"scope":{"workspace":"w","principal":"p"}}`);
      continue;
    }
    if (mode === "silent") continue;
    if (mode === "wrong-id") await say(found('"an id no request holds"', "k"));
    else if (mode === "late") setTimeout(() => void say(op === "find" ? found(id, "late") : `{"request_id":${id},"outcome":"missing"}`), body.deadline_ms + 650);
    else if (mode === "die") process.exit(1);
    else if (mode === "cut") {
      await say(found(id, "k").slice(0, 40), "");
      process.exit(0);
    } else if (mode === "twice") {
      await say(op === "find" ? found(id, "first") : `{"request_id":${id},"outcome":"missing"}`);
      await say(op === "find" ? found(id, "second") : `{"request_id":${id},"outcome":"denied"}`);
    } else await say(op === "find" ? found(id, "k") : `{"request_id":${id},"outcome":"missing"}`);
  }
}
