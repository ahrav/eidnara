// mine.ts: what this client's decoding makes of each row of the differential.
// usage: bun run mine.ts <rows.tsv> <out>
import { decode, encode, head } from "../client/answers";
import { parseLine, utf8 } from "../client/json";
import { checkLine } from "../client/requests";

const out: string[] = [];
const takes = new Set(["memory", "other"]); // as if Bind had listed candidates for both, so the shape alone decides
for (const row of (await Bun.file(process.argv[2]!).text()).split("\n").slice(0, -1)) {
  const a = row.indexOf("\t");
  const b = row.indexOf("\t", a + 1);
  const [kind, name, line] = [row.slice(0, a), row.slice(a + 1, b), Buffer.from(row.slice(b + 1), "utf8")];
  let got: string;
  if (kind === "request") {
    const c = checkLine(line, takes);
    got = c.ok ? "ok " + JSON.stringify({ [c.request.op]: c.request.body }) : "malformed " + JSON.stringify(c.request_id ?? null);
  } else {
    const text = utf8(line);
    const root = text === undefined ? undefined : parseLine(text);
    const h = root === undefined ? undefined : head(root);
    if (h === undefined) got = "undecodable";
    else if (h.refusal) got = encode(h.request_id, h.refusal);
    else {
      const d = decode(kind as "bind" | "find" | "read", root!);
      got = d === undefined ? "undecodable" : encode(h.request_id, d);
    }
  }
  out.push(`${kind}\t${name}\t${got}`);
}
await Bun.write(process.argv[3]!, out.join("\n") + "\n");
