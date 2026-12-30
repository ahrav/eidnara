// Generates request lines for a differential run: this host's reading of "How a request is checked" (src/requests.ts)
// against the contract crate's `decode_request`. One line a case; a tab and a label behind each line.
const H = "h".repeat(64);
const content = { category: "FACT", summary: "s", rationale: "r" };
const bases: Record<string, object> = {
  bind: { bind: { request_id: "b-1", versions: [2, 1], workspace: "ws", principal: "p", host_session: "s", sources: ["memory", "team"], operations: ["find", "read"], directory: "/srv/x", existing_project: true } },
  bind_plain: { bind: { request_id: "b-1", versions: [1], workspace: "ws", principal: "p", host_session: "s", sources: ["memory"], operations: ["find"] } },
  find: { find: { request_id: "f-1", handle: H, query: "alpha", sources: ["memory", "host_records"], limit: 5, deadline_ms: 1000, candidates: [{ source: "host_records", key: "k", revision: 1, fields: ["a", "b"] }] } },
  find_plain: { find: { request_id: "f-1", handle: H, query: "", sources: ["memory"], limit: 1, deadline_ms: 1 } },
  read: { read: { request_id: "r-1", handle: H, source: "memory", key: "k", revision: 4, deadline_ms: 500 } },
  put: { write: { request_id: "w-1", handle: H, source: "memory", write_id: "w", deadline_ms: 5000, put: { content } } },
  correct: { write: { request_id: "w-1", handle: H, source: "memory", write_id: "w", deadline_ms: 5000, correct: { key: "k", revision: 1, content } } },
  retire: { write: { request_id: "w-1", handle: H, source: "memory", write_id: "w", deadline_ms: 5000, retire: { key: "k", revision: 1 } } },
  reach: { reach: { request_id: "h-1", handle: H, sources: [{ source: "team", workspace: "ws-9" }, { source: "shop", workspace: "ws-4", directory: "/srv/shop", existing_project: true }] } },
  end: { end: { request_id: "h-2", handle: H, source: "team" } },
  end_whole: { end: { request_id: "h-2", handle: H } },
  offer: { capture: { request_id: "c-1", handle: H, deadline_ms: 1000, offer: { parts: [{ id: "1", by: "user", text: "t" }, { id: "2", by: "assistant", text: "u" }] } } },
};
const RAW = (text: string) => `@@RAW:${Buffer.from(text).toString("hex")}@@`;
const emit = (v: unknown) => JSON.stringify(v).replace(/"@@RAW:([0-9a-f]*)@@"/g, (_, hex) => Buffer.from(hex, "hex").toString());
const out: string[] = [];
const add = (label: string, line: string) => { if (!line.includes("\n") && !line.includes("\t")) out.push(`${line}\t${label}`); };
const values: [string, unknown][] = [
  ["null", null], ["true", true], ["false", false], ["0", 0], ["1", 1], ["-1", RAW("-1")], ["1.0", RAW("1.0")], ["1e0", RAW("1e0")], ["-0", RAW("-0")],
  ["01", RAW("01")], ["1.5", 1.5], ["16", 16], ["17", 17], ["32", 32], ["33", 33], ["5000", 5000], ["5001", 5001], ["2^32-1", 4294967295], ["2^32", 4294967296],
  ["2^53-1", RAW("9007199254740991")], ["2^53", RAW("9007199254740992")], ["2^64", RAW("18446744073709551616")], ["1e400", RAW("1e400")], ["big digits", RAW("1" + "0".repeat(40))],
  ["empty string", ""], ["x", "x"], ["memory", "memory"], ["host_records", "host_records"], ["user", "user"], ["tool", "tool"], ["system", "system"], ["Upper", "Memory"], ["hyphen", "a-b"], ["space", "a b"], ["64 name", "a".repeat(64)], ["65 name", "a".repeat(65)],
  ["128 bytes", "a".repeat(128)], ["129 bytes", "a".repeat(129)], ["256 bytes", "a".repeat(256)], ["257 bytes", "a".repeat(257)], ["512 bytes", "a".repeat(512)], ["513 bytes", "a".repeat(513)],
  ["4096 bytes", "/" + "a".repeat(4095)], ["4097 bytes", "/" + "a".repeat(4096)], ["64 chars 128 bytes", "é".repeat(64)], ["65 chars 130 bytes", "é".repeat(65)], ["128 chars 256 bytes", "é".repeat(128)], ["129 chars 258 bytes", "é".repeat(129)],
  ["lone surrogate", RAW('"\\ud800"')], ["escaped pair", RAW('"\\ud83d\\ude00"')], ["low surrogate first", RAW('"\\udc00\\ud800"')], ["NUL", "a\u0000b"], ["relative path", "srv/x"], ["slash", "/"],
  ["empty list", []], ["list of 1", [1]], ["list of name", ["memory"]], ["dup names", ["memory", "memory"]], ["17 names", Array.from({ length: 17 }, (_, n) => `s${n}`)], ["16 names", Array.from({ length: 16 }, (_, n) => `s${n}`)],
  ["empty object", {}], ["object", { a: 1 }], ["nested null", [null]], ["list of lists", [[]]],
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
  add(`${name}: as it stands`, emit(base));
  for (const at of paths(base).filter((p) => p.length >= 2)) {
    const where = `${name}: ${at.slice(1).join(".")}`;
    for (const [label, value] of values) add(`${where} = ${label}`, emit(changed(base, at, (p, k) => { p[k] = value; })));
    if (typeof at[at.length - 1] === "string") {
      add(`${where} left out`, emit(changed(base, at, (p, k) => { delete p[k]; })));
      // The member twice, with the same value, by a second name that the placeholder turns into the first.
      add(`${where} twice`, emit(changed(base, at, (p, k) => { p[`@@DUP@@${k}`] = p[k]; })).replace(/@@DUP@@/g, ""));
      add(`${where} under an escaped name`, emit(changed(base, at, (p, k) => { const v = p[k]; delete p[k]; p[RAW(JSON.stringify(k).replace(/^"(.)/, (_, c) => `"\\u00${c.charCodeAt(0).toString(16)}`))] = v; })).replace(/"@@RAW:([0-9a-f]*)@@":/g, (_, hex) => Buffer.from(hex, "hex").toString() + ":"));
    }
  }
  for (const at of paths(base).filter((p) => p.length >= 1)) {
    const target = at.reduce((v: any, k) => v[k], base);
    if (target && typeof target === "object" && !Array.isArray(target)) {
      const where = `${name}: ${at.slice(1).join(".") || "the request"}`;
      for (const extra of ["project", "user", "harness", "workspace", "principal", "class", "retention", "x"]) {
        if (!(extra in target)) add(`${where} with a member ${extra}`, emit(changed(base, [...at, extra], (p, k) => { p[k] = "v"; })));
      }
    }
  }
}
// Lines whose fault is in the frame and not in a member.
const good = emit(bases.read);
const frame: [string, string][] = [
  ["frame: white space and a carriage return", ` \r ${good} \r`], ["frame: two members", emit({ ...bases.read, find: (bases.find_plain as any).find })], ["frame: no member", "{}"],
  ["frame: a list", `[${good}]`], ["frame: an unknown operation", emit({ list: (bases.read as any).read })], ["frame: an operation in capitals", emit({ Read: (bases.read as any).read })],
  ["frame: a body that is a list", emit({ read: [1] })], ["frame: a body that is a string", emit({ read: "x" })], ["frame: a body that is null", emit({ read: null })],
  ["frame: text behind the object", `${good} x`], ["frame: a second object behind", `${good}${good}`], ["frame: a byte order mark", `\ufeff${good}`], ["frame: an empty line", ""], ["frame: no JSON", "varied"],
  ["frame: a trailing comma", good.replace(/}}$/, ",}}")], ["frame: single quotes", good.replace(/"/g, "'")], ["frame: a comment", `${good.slice(0, -1)}/*c*/}`],
  ["frame: request_id twice, equal", good.replace('"request_id":"r-1"', '"request_id":"r-1","request_id":"r-1"')],
  ["frame: unknown operation with a request id", emit({ later: { request_id: "x-1" } })], ["frame: unknown operation, request id of 129 bytes", emit({ later: { request_id: "a".repeat(129) } })],
  ["frame: unknown operation, request id no string", emit({ later: { request_id: 7 } })], ["frame: unknown operation, a name that is no text", `{"later":{"request_id":"x-1","\\ud800":1}}`],
  ["frame: operation name that is no text", `{"\\ud800":{"request_id":"x-1"}}`], ["frame: a lone surrogate in an unknown member's value", good.replace(/}}$/, ',"x":"\\ud800"}}')],
  ["frame: capture offer", emit({ capture: { request_id: "c-1", handle: H, deadline_ms: 1000, offer: { parts: [{ id: "1", by: "user", text: "t" }] } } })],
  ["frame: capture work", emit({ capture: { request_id: "c-1", handle: H, deadline_ms: 1000, work: {} } })],
  ["frame: capture result with output", emit({ capture: { request_id: "c-1", handle: H, deadline_ms: 1000, result: { work_id: "w", output: "o" } } })],
  ["frame: capture offer and work", emit({ capture: { request_id: "c-1", handle: H, deadline_ms: 1000, offer: { parts: [{ id: "1", by: "user", text: "t" }] }, work: {} } })],
  ["frame: capture with two parts of one id", emit({ capture: { request_id: "c-1", handle: H, deadline_ms: 1000, offer: { parts: [{ id: "1", by: "user", text: "t" }, { id: "1", by: "tool", text: "u" }] } } })],
  ["frame: capture with texts of 65536 bytes together", emit({ capture: { request_id: "c-1", handle: H, deadline_ms: 1000, offer: { parts: [{ id: "1", by: "user", text: "t".repeat(65535) }, { id: "2", by: "tool", text: "u" }] } } })],
  ["frame: capture with texts of 65537 bytes together", emit({ capture: { request_id: "c-1", handle: H, deadline_ms: 1000, offer: { parts: [{ id: "1", by: "user", text: "t".repeat(65536) }, { id: "2", by: "tool", text: "u" }] } } })],
  ["frame: capture with 32 parts", emit({ capture: { request_id: "c-1", handle: H, deadline_ms: 1000, offer: { parts: Array.from({ length: 32 }, (_, n) => ({ id: String(n), by: "user", text: "t" })) } } })],
  ["frame: capture with 33 parts", emit({ capture: { request_id: "c-1", handle: H, deadline_ms: 1000, offer: { parts: Array.from({ length: 33 }, (_, n) => ({ id: String(n), by: "user", text: "t" })) } } })],
  ["frame: capture by a word the contract does not define", emit({ capture: { request_id: "c-1", handle: H, deadline_ms: 1000, offer: { parts: [{ id: "1", by: "system", text: "t" }] } } })],
  ["frame: a candidate under a source the Find does not name", emit(Object.assign(structuredClone(bases.find) as any, {})).replace('"source":"host_records","key"', '"source":"other","key"')],
  ["frame: two candidates of one source and key", emit({ find: { ...(bases.find as any).find, candidates: [{ source: "host_records", key: "k", revision: 1, fields: [] }, { source: "host_records", key: "k", revision: 2, fields: [] }] } })],
  ["frame: candidate fields of 4096 bytes together", emit({ find: { ...(bases.find as any).find, candidates: [{ source: "host_records", key: "k", revision: 1, fields: ["a".repeat(4000), "b".repeat(96)] }] } })],
  ["frame: candidate fields of 4097 bytes together", emit({ find: { ...(bases.find as any).find, candidates: [{ source: "host_records", key: "k", revision: 1, fields: ["a".repeat(4000), "b".repeat(97)] }] } })],
  ["frame: 17 candidate fields", emit({ find: { ...(bases.find as any).find, candidates: [{ source: "host_records", key: "k", revision: 1, fields: Array(17).fill("a") }] } })],
  ["frame: 1024 candidates", emit({ find: { ...(bases.find as any).find, candidates: Array.from({ length: 1024 }, (_, n) => ({ source: "host_records", key: `k${n}`, revision: 1, fields: [] })) } })],
  ["frame: 1025 candidates", emit({ find: { ...(bases.find as any).find, candidates: Array.from({ length: 1025 }, (_, n) => ({ source: "host_records", key: `k${n}`, revision: 1, fields: [] })) } })],
  ["frame: a query of 4096 bytes", emit({ find: { ...(bases.find_plain as any).find, query: "q".repeat(4096) } })], ["frame: a query of 4097 bytes", emit({ find: { ...(bases.find_plain as any).find, query: "q".repeat(4097) } })],
  ["frame: write with two forms", emit({ write: { ...(bases.put as any).write, retire: { key: "k", revision: 1 } } })], ["frame: write with no form", emit({ write: { request_id: "w-1", handle: H, source: "memory", write_id: "w", deadline_ms: 5000 } })],
  ["frame: content of 131072 bytes together", emit({ write: { ...(bases.put as any).write, put: { content: { category: "C", summary: "s".repeat(131070), rationale: "r" } } } })],
  ["frame: content of 131073 bytes together", emit({ write: { ...(bases.put as any).write, put: { content: { category: "C", summary: "s".repeat(131071), rationale: "r" } } } })],
  ["frame: an empty rationale", emit({ write: { ...(bases.put as any).write, put: { content: { category: "C", summary: "s", rationale: "" } } } })],
  ["frame: write of an alias", emit({ write: { ...(bases.put as any).write, source: "team" } })],
  ["frame: reach of one alias twice", emit({ reach: { request_id: "h-1", handle: H, sources: [{ source: "team", workspace: "a" }, { source: "team", workspace: "b" }] } })],
  ["frame: reach of one workspace twice", emit({ reach: { request_id: "h-1", handle: H, sources: [{ source: "team", workspace: "a" }, { source: "shop", workspace: "a" }] } })],
  ["frame: existing_project false with no directory", emit({ bind: { ...(bases.bind_plain as any).bind, existing_project: false } })], ["frame: existing_project true with no directory", emit({ bind: { ...(bases.bind_plain as any).bind, existing_project: true } })],
  ["frame: directory with no statement", emit({ bind: { ...(bases.bind_plain as any).bind, directory: "/srv/x" } })], ["frame: versions with one entry twice", emit({ bind: { ...(bases.bind_plain as any).bind, versions: [1, 1] } })],
  ["frame: versions with zero", emit({ bind: { ...(bases.bind_plain as any).bind, versions: [0] } })], ["frame: 17 versions", emit({ bind: { ...(bases.bind_plain as any).bind, versions: Array.from({ length: 17 }, (_, n) => n + 1) } })],
  ["frame: a principal with NUL", emit({ bind: { ...(bases.bind_plain as any).bind, principal: "a\u0000b" } })], ["frame: a handle of 129 bytes", emit({ read: { ...(bases.read as any).read, handle: "h".repeat(129) } })],
];
for (const [label, line] of frame) add(label, line);
await Bun.write(process.argv[2]!, out.join("\n") + "\n");
console.log(out.length, "lines");
