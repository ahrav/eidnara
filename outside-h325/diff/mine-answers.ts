// This host's reading of each answer line of the corpus: `undecodable`, or what it read, as JSON with sorted keys.
import { bound, captured, found, peek, plain, readAnswer, written } from "../src/answers.ts";
const sorted = (v: unknown): unknown => Array.isArray(v) ? v.map(sorted) : v && typeof v === "object" ? Object.fromEntries(Object.keys(v).sort().map((k) => [k, sorted((v as any)[k])])) : v;
const loose = (line: string): any => { try { return JSON.parse(line); } catch { return undefined; } };
const rows = (await Bun.file(process.argv[2]!).text()).split("\n").filter((l) => l.includes("\t"));
const out = rows.map((row) => {
  const [kind, line, label] = row.split("\t") as [string, string, string];
  const p = peek(line);
  let read: unknown;
  if (p?.refused) {
    read = kind === "bind" ? p.refused : { ...p.refused, versions: undefined };
  } else if (p) {
    const seen = loose(line);
    if (kind === "bind") read = bound(p.root, p.id!);
    if (kind === "find") {
      const sources = Array.isArray(seen?.sources) ? seen.sources.map((r: any) => r?.source).filter((s: unknown) => typeof s === "string") : [];
      read = found(p.root, p.id!, { sources, limit: 32, version: 2 });
    }
    if (kind === "read") read = readAnswer(p.root, p.id!, { key: "ASKED", revision: seen?.outcome === "content" && Number.isSafeInteger(seen?.revision) ? seen.revision : 123456789, version: 2 });
    if (kind === "write") read = written(p.root, p.id!, { form: "correct", key: "k", revision: 1 });
    if (kind === "reach") read = plain(p.root, p.id!, ["reached", "denied"]);
    if (kind === "end") read = plain(p.root, p.id!, ["ended", "denied"]);
    if (kind === "capture") read = captured(p.root, p.id!, "offer");
  }
  return `${read === undefined ? "undecodable" : JSON.stringify(sorted(read))}\t${kind}\t${label}`;
});
await Bun.write(process.argv[3]!, out.join("\n") + "\n");
