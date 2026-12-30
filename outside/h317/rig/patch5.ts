// One-time edit of the copied peer: each logged request names the letters of the fill turns it holds (topic<N><letter>),
// so that a summarizer's request can be told to its session.
import { readFileSync, writeFileSync } from "node:fs";
const f = `${import.meta.dir}/peer.ts`;
let s = readFileSync(f, "utf8");
const a = "reply: replyLogged, marks: marks(body), bytes: raw.length,";
if (!s.includes(a)) throw new Error("not found");
s = s.replace(a, "reply: replyLogged, marks: marks(body), fills: [...new Set([...raw.matchAll(/FILL 80 topic\\d+([a-z])/g)].map((x) => x[1]))].join(\"\"), bytes: raw.length,");
writeFileSync(f, s);
