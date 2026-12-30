// This host's verdict on each line of the corpus: `ok`, or `malformed` with the request id the line yields.
import { check } from "../src/requests.ts";
const lines = (await Bun.file(process.argv[2]!).text()).split("\n").filter((l) => l.includes("\t"));
const out = lines.map((l) => { const [line, label] = l.split("\t"); const c = check(line!); return `${c.ok ? "ok" : `malformed:${c.id ?? "-"}`}\t${label}`; });
await Bun.write(process.argv[3]!, out.join("\n") + "\n");
