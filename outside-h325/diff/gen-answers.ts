// Generates answer lines for a differential run: this host's reading of the answers (src/answers.ts) against the
// contract crate's decode_answer. One row a case: the answer's kind, a tab, the line, a tab, a label.
const H = "h".repeat(64);
const scope = { workspace: "ws", principal: "p" };
const bases: Record<string, object> = {
  "bind bound_v1": { request_id: "b-1", version: 1, handle: H, capabilities: [{ source: "memory", operations: ["find", "read"] }], scope },
  "bind bound_v2": { request_id: "b-1", version: 2, handle: H, capabilities: [{ source: "memory", operations: ["find", "read", "write"], retention: "durable" }, { source: "host_records", operations: ["find"], candidates: true, retention: "transient" }], unsupported: [{ operation: "capture", reason: "needs_inference" }], scope },
  "bind refused": { request_id: "b-1", refusal: "unsupported_version", versions: [1, 2] },
  "find found": { request_id: "f-1", results: [{ source: "memory", key: "k1", revision: 3, label: "inferred", provenance: { scope: "workspace", author: "a", applies_to: "b" } }, { source: "team", key: "k2", revision: 0 }], sources: [{ source: "memory", outcome: "complete", freshness: "current" }, { source: "team", outcome: "partial", gap: "scan_bound", freshness: "stale" }, { source: "other", outcome: "denied" }] },
  "read content": { request_id: "r-1", outcome: "content", revision: 4, content: { category: "FACT", summary: "s", rationale: "" }, provenance: { source_kind: "assistant", lineage: "l", label: "outdated", scope: "principal", author: "a", applies_to: "b" } },
  "read changed": { request_id: "r-1", outcome: "changed", key: "k9", revision: 7 },
  "read missing": { request_id: "r-1", outcome: "missing" },
  "write written": { request_id: "w-1", outcome: "written", key: "k", revision: 2 },
  "write refused": { request_id: "w-1", refusal: "write_id_reused" },
  "reach reached": { request_id: "h-1", outcome: "reached" },
  "end ended": { request_id: "h-2", outcome: "ended" },
  "capture accepted": { request_id: "c-1", outcome: "accepted" },
};
const RAW = (text: string) => `@@RAW:${Buffer.from(text).toString("hex")}@@`;
const emit = (v: unknown) => JSON.stringify(v).replace(/"@@RAW:([0-9a-f]*)@@"/g, (_, hex) => Buffer.from(hex, "hex").toString());
const out: string[] = [];
let kind = "";
const add = (label: string, line: string) => { if (!line.includes("\n") && !line.includes("\t")) out.push(`${kind}\t${line}\t${label}`); };
const values: [string, unknown][] = [
  ["null", null], ["true", true], ["false", false], ["0", 0], ["1", 1], ["-1", RAW("-1")], ["1.0", RAW("1.0")], ["1e0", RAW("1e0")], ["-0", RAW("-0")],
  ["01", RAW("01")], ["1.5", 1.5], ["16", 16], ["17", 17], ["32", 32], ["33", 33], ["5000", 5000], ["5001", 5001], ["2^32-1", 4294967295], ["2^32", 4294967296],
  ["2^53-1", RAW("9007199254740991")], ["2^53", RAW("9007199254740992")], ["2^64", RAW("18446744073709551616")], ["1e400", RAW("1e400")], ["big digits", RAW("1" + "0".repeat(40))],
  ["empty string", ""], ["x", "x"], ["memory", "memory"], ["host_records", "host_records"], ["Upper", "Memory"], ["hyphen", "a-b"], ["space", "a b"], ["64 name", "a".repeat(64)], ["65 name", "a".repeat(65)],
  ["128 bytes", "a".repeat(128)], ["129 bytes", "a".repeat(129)], ["256 bytes", "a".repeat(256)], ["257 bytes", "a".repeat(257)], ["512 bytes", "a".repeat(512)], ["513 bytes", "a".repeat(513)],
  ["4096 bytes", "/" + "a".repeat(4095)], ["4097 bytes", "/" + "a".repeat(4096)], ["64 chars 128 bytes", "é".repeat(64)], ["65 chars 130 bytes", "é".repeat(65)], ["128 chars 256 bytes", "é".repeat(128)], ["129 chars 258 bytes", "é".repeat(129)],
  ["lone surrogate", RAW('"\\ud800"')], ["escaped pair", RAW('"\\ud83d\\ude00"')], ["low surrogate first", RAW('"\\udc00\\ud800"')], ["NUL", "a\u0000b"], ["relative path", "srv/x"], ["slash", "/"],
  ["empty list", []], ["list of 1", [1]], ["list of name", ["memory"]], ["dup names", ["memory", "memory"]], ["17 names", Array.from({ length: 17 }, (_, n) => `s${n}`)], ["16 names", Array.from({ length: 16 }, (_, n) => `s${n}`)],
  ["complete", "complete"], ["partial", "partial"], ["denied", "denied"], ["unavailable", "unavailable"], ["content", "content"], ["changed", "changed"], ["missing", "missing"], ["written", "written"], ["accepted", "accepted"], ["idle", "idle"], ["taken", "taken"], ["later word", "later_word"], ["current", "current"], ["stale", "stale"], ["inferred", "inferred"], ["disputed", "disputed"], ["workspace", "workspace"], ["principal", "principal"], ["durable", "durable"], ["reference", "reference"], ["find", "find"], ["write", "write"], ["malformed_request", "malformed_request"], ["list of words", ["find", "later_word", 7, "read"]], ["a capability", [{ source: "memory", operations: ["find"] }]], ["a report", [{ source: "memory", outcome: "complete", freshness: "current" }]], ["empty object", {}], ["object", { a: 1 }], ["nested null", [null]], ["list of lists", [[]]],
];
type Path = (string | number)[];
function paths(v: unknown, at: Path = []): Path[] {
  if (Array.isArray(v)) return [at, ...v.flatMap((e, n) => paths(e, [...at, n]))];
  if (v && typeof v === "object") return [at, ...Object.entries(v).flatMap(([k, e]) => paths(e, [...at, k]))];
  return [at];
}
function changed(v: unknown, at: Path, f: (parent: any, key: string | number) => void): unknown {
  const copy = structuredClone(v) as any;
  let parent = copy;
  for (const k of at.slice(0, -1)) parent = parent[k];
  f(parent, at[at.length - 1]!);
  return copy;
}
for (const [name, base] of Object.entries(bases)) {
  kind = name.split(" ")[0]!;
  add(`${name}: as it stands`, emit(base));
  for (const at of paths(base).filter((p) => p.length >= 1)) {
    const where = `${name}: ${at.join(".")}`;
    for (const [label, value] of values) add(`${where} = ${label}`, emit(changed(base, at, (p, k) => { p[k] = value; })));
    if (typeof at[at.length - 1] === "string") {
      add(`${where} left out`, emit(changed(base, at, (p, k) => { delete p[k]; })));
      // The member twice, with the same value, by a second name that the placeholder turns into the first.
      add(`${where} twice`, emit(changed(base, at, (p, k) => { p[`@@DUP@@${k}`] = p[k]; })).replace(/@@DUP@@/g, ""));
      add(`${where} under an escaped name`, emit(changed(base, at, (p, k) => { const v = p[k]; delete p[k]; p[RAW(JSON.stringify(k).replace(/^"(.)/, (_, c) => `"\\u00${c.charCodeAt(0).toString(16)}`))] = v; })).replace(/"@@RAW:([0-9a-f]*)@@":/g, (_, hex) => Buffer.from(hex, "hex").toString() + ":"));
    }
  }
  for (const at of paths(base).filter(() => true)) {
    const target = at.reduce((v: any, k) => v[k], base);
    if (target && typeof target === "object" && !Array.isArray(target)) {
      const where = `${name}: ${at.join(".") || "the answer"}`;
      for (const extra of ["project", "user", "harness", "workspace", "principal", "class", "retention", "x"]) {
        if (!(extra in target)) add(`${where} with a member ${extra}`, emit(changed(base, [...at, extra], (p, k) => { p[k] = "v"; })));
      }
    }
  }
}
await Bun.write(process.argv[2]!, out.join("\n") + "\n");
console.log(out.length, "rows");
