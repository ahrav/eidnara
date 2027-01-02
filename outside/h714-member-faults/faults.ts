// Seat h714 (explore, fields), for the source's statement O1.6: "where a member is at fault the log names it".
//
// The single-fault model of chip test, laid over the request lines of release 1 of the portable contract: every
// member at every depth of a base line gets one fault (absent, null, another JSON type, written twice, an unknown
// member beside it, a value past its bound), and each faulty line is sent to a gateway as a line of its own. The
// run keeps the answer and the gateway's log line of each, and the score says how many places of the line the
// log's `fault` leaves for the author of the line to look at.
//
//   bun faults.ts gen   <bases.jsonl>                      > mutants.jsonl
//   bun faults.ts run   <mutants.jsonl> <out.jsonl> <gateway program> [<argument>...]
//   bun faults.ts score <results.jsonl> [<label>]          > table.tsv
//
// A base line is one request line of version 1: {"bind":{...}}, {"find":{...}} or {"read":{...}}. The handle of a
// Find or a Read is written as HANDLE (64 bytes); the run puts the handle of its own Bind there.

type Node =
  | { t: "raw"; text: string }
  | { t: "list"; items: Node[] }
  | { t: "obj"; members: [string, Node][] };

const raw = (text: string): Node => ({ t: "raw", text });
const str = (s: string): Node => raw(JSON.stringify(s));
const list = (items: Node[]): Node => ({ t: "list", items });
const S = (n: number, c = "a") => str(c.repeat(n));
export const HANDLE = "H".repeat(64);

function tree(value: unknown): Node {
  if (Array.isArray(value)) return list(value.map(tree));
  if (value !== null && typeof value === "object") {
    return { t: "obj", members: Object.entries(value).map(([k, v]) => [k, tree(v)]) };
  }
  return raw(JSON.stringify(value));
}

/** The line of `node`, with the place of each node and of each member (its name's quote to its value's end); `gap` is the white space written around each colon and behind each comma. */
function write(node: Node, gap = ""): { line: string; at: Map<object, [number, number]> } {
  const at = new Map<object, [number, number]>();
  let line = "";
  const go = (n: Node) => {
    const start = line.length;
    if (n.t === "raw") line += n.text;
    else if (n.t === "list") {
      line += "[";
      n.items.forEach((item, i) => {
        if (i) line += "," + gap;
        go(item);
      });
      line += "]";
    } else {
      line += "{";
      n.members.forEach((member, i) => {
        if (i) line += "," + gap;
        const from = line.length;
        line += JSON.stringify(member[0]) + gap + ":" + gap;
        go(member[1]);
        at.set(member, [from, line.length]);
      });
      line += "}";
    }
    at.set(n, [start, line.length]);
  };
  go(node);
  return { line, at };
}

const bytes = (s: string) => Buffer.byteLength(s, "utf8");

/** The count of places (members, entries and their values' own members and entries) in `node`. */
function places(node: Node): number {
  if (node.t === "raw") return 0;
  if (node.t === "list") return node.items.reduce((n, item) => n + 1 + places(item), 0);
  return node.members.reduce((n, [, value]) => n + 1 + places(value), 0);
}

// Release 1's tables: the members that may be absent, and the values past a bound, by the member's place in the
// tables (an entry of a list is written []).
const OPTIONAL = new Set(["bind.directory", "bind.existing_project", "find.candidates"]);
const INTEGER_FORMS: [string, Node][] = [
  ["fraction", raw("1.0")],
  ["exponent", raw("1e0")],
  ["minus_zero", raw("-0")],
  ["negative", raw("-1")],
  ["past_u64", raw("18446744073709551616")],
];
const names = (n: number) => list(Array.from({ length: n }, (_, i) => str(`s${i}`)));
const id: [string, Node][] = [["low", S(0)], ["high", S(129)]];
const name256: [string, Node][] = [["low", S(0)], ["high", S(257)]];
const words: [string, Node][] = [["low", list([])], ["high", names(17)], ["distinct", list([str("memory"), str("memory")])]];
const word: [string, Node][] = [["low", S(0)], ["high", S(65)], ["form", str("Memory")]];
const BOUNDS: Record<string, [string, Node][]> = {
  "bind.request_id": id,
  "find.request_id": id,
  "read.request_id": id,
  "bind.versions": [
    ["low", list([])],
    ["high", list(Array.from({ length: 17 }, (_, i) => raw(String(i + 1))))],
    ["distinct", list([raw("1"), raw("1")])],
  ],
  "bind.versions[]": [["low", raw("0")], ["high", raw("4294967296")], ...INTEGER_FORMS],
  "bind.workspace": name256,
  "bind.principal": name256,
  "bind.host_session": name256,
  "bind.sources": words,
  "bind.sources[]": word,
  "bind.operations": words,
  "bind.operations[]": word,
  "bind.directory": [["form", str("relative/path")], ["high", str("/" + "a".repeat(4096))], ["nul", raw('"/a\\u0000b"')]],
  "find.handle": id,
  "find.query": [["high", S(4097)]],
  "find.sources": words,
  "find.sources[]": word,
  "find.limit": [["low", raw("0")], ["high", raw("33")], ["past_u32", raw("4294967296")], ...INTEGER_FORMS],
  "find.deadline_ms": [["low", raw("0")], ["high", raw("5001")], ["past_u32", raw("4294967296")], ...INTEGER_FORMS],
  "find.candidates[].source": [["form", str("other")]],
  "find.candidates[].key": [["low", S(0)], ["high", S(513)]],
  "find.candidates[].revision": [["high", raw("9007199254740992")], ...INTEGER_FORMS],
  "find.candidates[].fields": [["high", list(Array.from({ length: 17 }, () => str("f")))], ["bytes", list([S(4097)])]],
  "read.handle": id,
  "read.source": word,
  "read.key": [["low", S(0)], ["high", S(513)]],
  "read.revision": [["high", raw("9007199254740992")], ...INTEGER_FORMS],
  "read.deadline_ms": [["low", raw("0")], ["high", raw("5001")], ["past_u32", raw("4294967296")], ...INTEGER_FORMS],
};

interface Mutant {
  id: string;
  base: string;
  op: string;
  /** The place of the fault by the line's own names, as find.candidates[1].key. */
  path: string;
  /** The place in the contract's tables, as find.candidates[].key. */
  schema: string;
  /** 0 the line's outer form, 1 a member of the request, 2 an entry of its list, 3 a member of an entry, 4 an entry there. */
  depth: number;
  /** The request's member on the way to the fault; null for the outer form and for an unknown member of the request. */
  top: string | null;
  kind: string;
  line: string;
  /** The bytes of the line that hold the fault: the member or the entry, or the closing brace of an object that lacks one. */
  span: [number, number];
  /** The count of places in the request, under `top`, and in the entry of `top` on the way to the fault, each with itself. */
  places: number;
  under: number;
  within: number;
}

const RID = "RIDXXXX";
const OTHER_TYPE = (n: Node): Node[] => {
  if (n.t === "list") return [{ t: "obj", members: [] }, str("x")];
  if (n.t === "obj") return [list([]), str("x")];
  if (n.text.startsWith('"')) return [raw("7"), list([])];
  if (n.text === "true" || n.text === "false") return [str("true"), raw("1")];
  return [str("7"), raw("true")];
};

function* mutantsOf(label: string, value: Record<string, unknown>, entries?: number[], gap = ""): Generator<Mutant> {
  const op = Object.keys(value)[0];
  let count = 0;
  const emit = (root: Node, fault: object | [number, number], m: Omit<Mutant, "id" | "base" | "op" | "line" | "span" | "places" | "under" | "within">): Mutant => {
    const { line, at } = write(root, gap);
    const span = Array.isArray(fault) && typeof fault[0] === "number" ? (fault as [number, number]) : at.get(fault)!;
    if (count >= 999) throw new Error(`${label}: more than 999 lines`);
    const request = root.t === "obj" && root.members[0] ? root.members[0][1] : root;
    const top = request.t === "obj" ? request.members.find(([name]) => name === m.top) : undefined;
    const id = `m${String(++count).padStart(3, "0")}${label.slice(0, 3)}`;
    const byte = (i: number) => bytes(line.slice(0, i));
    const index = /\[(\d+)\]/.exec(m.path)?.[1];
    const entry = top && top[1].t === "list" && index !== undefined ? top[1].items[Number(index)] : undefined;
    return {
      id,
      base: label,
      op,
      ...m,
      line: line.split(RID).join(id),
      span: [byte(span[0]), byte(span[1])],
      places: places(request),
      under: top ? 1 + places(top[1]) : 0,
      within: entry ? 1 + places(entry) : 0,
    };
  };
  const fresh = (): { root: Node; request: Node } => {
    const root = tree(value);
    return { root, request: (root as { members: [string, Node][] }).members[0][1] };
  };
  const into = (node: Node, steps: number[]): Node =>
    steps.reduce((n, s) => (n.t === "obj" ? n.members[s][1] : (n as { items: Node[] }).items[s]), node);
  const closing = (root: Node, object: Node): [number, number] => {
    const end = write(root, gap).at.get(object)![1];
    return [end - 1, end];
  };

  // The line as it stands, which no gateway may refuse.
  {
    const { root } = fresh();
    yield emit(root, root, { path: op, schema: op, depth: 0, top: null, kind: "control" });
  }

  // The outer form.
  {
    const outer = (kind: string, edit: (root: { members: [string, Node][] }) => object) => {
      const { root } = fresh();
      const fault = edit(root as { members: [string, Node][] });
      return emit(root, fault, { path: op, schema: op, depth: 0, top: null, kind });
    };
    yield outer("outer_second_member", (root) => (root.members.push(["zz_h714", raw("1")]), root.members[1]));
    yield outer("outer_null", (root) => ((root.members[0][1] = raw("null")), root.members[0]));
    yield outer("outer_list", (root) => ((root.members[0][1] = list([])), root.members[0]));
    yield outer("outer_string", (root) => ((root.members[0][1] = str("x")), root.members[0]));
    yield outer("outer_unknown_operation", (root) => ((root.members[0][0] = "zz_h714"), root.members[0]));
    yield outer("outer_twice", (root) => (root.members.push([op, tree(value[op])]), root.members[1]));
  }

  // Each object and each list below the request, by the steps that lead to it.
  type Place = { steps: number[]; path: string; schema: string; depth: number; top: string | null };
  const todo: Place[] = [{ steps: [], path: op, schema: op, depth: 0, top: null }];
  while (todo.length) {
    const here = todo.shift()!;
    const model = into(fresh().request, here.steps);
    if (model.t === "obj") {
      // An unknown member, first and last in the object.
      for (const [kind, last] of [["unknown_first", false], ["unknown_last", true]] as const) {
        const { root, request } = fresh();
        const object = into(request, here.steps) as { members: [string, Node][] };
        const member: [string, Node] = ["zz_h714", raw("1")];
        if (last) object.members.push(member);
        else object.members.unshift(member);
        yield emit(root, member, { path: `${here.path}.zz_h714`, schema: `${here.schema}.*`, depth: here.depth + 1, top: here.top, kind });
      }
      for (let i = 0; i < model.members.length; i++) {
        const [name, was] = model.members[i];
        const path = `${here.path}.${name}`;
        const schema = `${here.schema}.${name}`;
        const depth = here.depth + 1;
        const top = here.top ?? name;
        const at = { path, schema, depth, top };
        const edit = (kind: string, change: (object: { members: [string, Node][] }) => object | [number, number] | "closing") => {
          const { root, request } = fresh();
          const object = into(request, here.steps) as { members: [string, Node][] };
          const fault = change(object);
          return emit(root, fault === "closing" ? closing(root, object) : fault, { ...at, kind });
        };
        const mapped = schema === "bind.directory" && (value.bind as Record<string, unknown>).existing_project === true;
        if (!OPTIONAL.has(schema) || mapped) {
          yield edit("absent", (object) => (object.members.splice(i, 1), "closing"));
        }
        yield edit("null", (object) => ((object.members[i][1] = raw("null")), object.members[i]));
        for (const [n, other] of OTHER_TYPE(was).entries()) {
          yield edit(`type_${n + 1}`, (object) => ((object.members[i][1] = other), object.members[i]));
        }
        yield edit("twice", (object) => {
          const second: [string, Node] = [name, structuredClone(object.members[i][1])];
          object.members.splice(i + 1, 0, second);
          return second;
        });
        for (const [kind, node] of BOUNDS[schema] ?? []) {
          yield edit(kind, (object) => ((object.members[i][1] = structuredClone(node)), object.members[i]));
        }
        if (schema === "find.candidates" && was.t === "list" && was.items.length) {
          yield edit("high", (object) => {
            const first = (was.items[0] as { members: [string, Node][] }).members[0][1];
            const many = Array.from({ length: 1025 }, (_, n) => tree({ source: JSON.parse((first as { text: string }).text), key: String(n), revision: 0, fields: [] }));
            object.members[i][1] = list(many);
            return object.members[i];
          });
        }
        if (was.t !== "raw") todo.push({ steps: [...here.steps, i], path, schema, depth, top });
      }
    } else if (model.t === "list") {
      for (let j = 0; j < model.items.length; j++) {
        if (entries && here.schema === "find.candidates" && !entries.includes(j)) continue;
        const was = model.items[j];
        const path = `${here.path}[${j}]`;
        const schema = `${here.schema}[]`;
        const depth = here.depth + 1;
        const at = { path, schema, depth, top: here.top };
        const edit = (kind: string, change: (items: Node[]) => void) => {
          const { root, request } = fresh();
          const items = (into(request, here.steps) as { items: Node[] }).items;
          change(items);
          return emit(root, items[j], { ...at, kind });
        };
        yield edit("null", (items) => (items[j] = raw("null")));
        for (const [n, other] of OTHER_TYPE(was).entries()) {
          yield edit(`type_${n + 1}`, (items) => (items[j] = other));
        }
        for (const [kind, node] of BOUNDS[schema] ?? []) {
          yield edit(kind, (items) => (items[j] = structuredClone(node)));
        }
        if (schema === "find.candidates[]" && j > 0 && was.t === "obj") {
          yield edit("distinct", (items) => (items[j] = structuredClone(items[0])));
        }
        if (was.t !== "raw") todo.push({ steps: [...here.steps, j], path, schema, depth, top: here.top });
      }
    }
  }
}

// ---- gen -------------------------------------------------------------------------------------------------------

async function gen(basesFile: string) {
  const out: string[] = [];
  for (const text of (await Bun.file(basesFile).text()).split("\n")) {
    if (!text.trim() || text.startsWith("#")) continue;
    const base = JSON.parse(text) as { label: string; line: Record<string, unknown>; entries?: number[]; spaced?: boolean };
    for (const mutant of mutantsOf(base.label, base.line, base.entries, base.spaced ? " " : "")) out.push(JSON.stringify(mutant));
  }
  await Bun.write(Bun.stdout, out.join("\n") + "\n");
}

// ---- run -------------------------------------------------------------------------------------------------------

const BIND =
  '{"bind":{"request_id":"b0","versions":[1],"workspace":"h714-faults","principal":"h714","host_session":"h714","sources":["memory","host_records"],"operations":["find","read"]}}';

/** Starts one gateway, sends `first` and waits for its answer where there is one, then sends `lines` made from it. */
async function gateway(program: string[], first: string | null, lines: (answer: string | null) => string[]) {
  const proc = Bun.spawn({ cmd: program, stdin: "pipe", stdout: "pipe", stderr: "pipe", env: process.env });
  const log = new Response(proc.stderr).text();
  const reader = proc.stdout.getReader();
  const decoder = new TextDecoder();
  let seen = "";
  let answer: string | null = null;
  if (first !== null) {
    proc.stdin.write(first + "\n");
    proc.stdin.flush();
    while (!seen.includes("\n")) {
      const { value, done } = await reader.read();
      if (done) break;
      seen += decoder.decode(value, { stream: true });
    }
    answer = seen.includes("\n") ? seen.slice(0, seen.indexOf("\n")) : null;
    seen = seen.includes("\n") ? seen.slice(seen.indexOf("\n") + 1) : "";
  }
  for (const line of lines(answer)) proc.stdin.write(line + "\n");
  await proc.stdin.end();
  for (;;) {
    const { value, done } = await reader.read();
    if (done) break;
    seen += decoder.decode(value, { stream: true });
  }
  const status = await proc.exited;
  const answers = seen.split("\n").filter((line) => line !== "");
  const notes = (await log).split("\n").filter((line) => line !== "");
  return { answers, notes, status };
}

const parsed = (text: string | undefined): unknown => {
  if (text === undefined) return null;
  try {
    return JSON.parse(text);
  } catch {
    return { unparsed: text.slice(0, 200) };
  }
};
const answeredNotes = (notes: string[]) => notes.filter((note) => note.includes('"event":"answered"'));

async function run(mutantsFile: string, outFile: string, program: string[]) {
  const mutants = (await Bun.file(mutantsFile).text()).split("\n").filter(Boolean).map((text) => JSON.parse(text) as Mutant);
  const results: string[] = [];
  const keep = (mutant: Mutant, answer: unknown, note: unknown, extra: Record<string, unknown> = {}) => {
    const { line, ...rest } = mutant;
    results.push(JSON.stringify({ ...rest, bytes: bytes(line), answer, note, ...extra }));
  };
  // A Bind: a gateway of its own for each line, sixteen at a time.
  const binds = mutants.filter((mutant) => mutant.op === "bind");
  for (let i = 0; i < binds.length; i += 16) {
    await Promise.all(
      binds.slice(i, i + 16).map(async (mutant) => {
        const { answers, notes, status } = await gateway(program, null, () => [mutant.line]);
        keep(mutant, parsed(answers[0]), parsed(answeredNotes(notes)[0]), { status, answers: answers.length });
      }),
    );
  }
  // A Find or a Read: behind one Bind of the run's own, at most 200 lines a gateway.
  const rest = mutants.filter((mutant) => mutant.op !== "bind");
  for (let i = 0; i < rest.length; i += 200) {
    const chunk = rest.slice(i, i + 200);
    let handle = "";
    const { answers, notes, status } = await gateway(program, BIND, (answer) => {
      handle = ((parsed(answer ?? undefined) as { handle?: string }) ?? {}).handle ?? "";
      if (handle.length !== HANDLE.length) throw new Error(`the run's own Bind was not bound: ${answer}`);
      return chunk.map((mutant) => mutant.line.split(HANDLE).join(handle));
    });
    const logged = answeredNotes(notes).slice(1); // the first is the line of the run's own Bind
    if (answers.length !== chunk.length || logged.length !== chunk.length) {
      console.error(`chunk ${i}: ${chunk.length} lines, ${answers.length} answers, ${logged.length} log lines, status ${status}`);
    }
    chunk.forEach((mutant, n) => keep(mutant, parsed(answers[n]), parsed(logged[n]), { status }));
  }
  await Bun.write(outFile, results.join("\n") + "\n");
  console.error(`${results.length} lines answered; written to ${outFile}`);
}

// ---- score -----------------------------------------------------------------------------------------------------

interface Result extends Omit<Mutant, "line"> {
  bytes: number;
  answer: { refusal?: string; [member: string]: unknown } | null;
  note: { fault?: { what?: string; member?: string; at?: number; entry?: number }; outcome?: string } | null;
}

const GROUP: Record<string, string> = {
  absent: "absent",
  null: "null",
  type_1: "another type",
  type_2: "another type",
  twice: "written twice",
  unknown_first: "unknown member",
  unknown_last: "unknown member",
  low: "past its bound",
  high: "past its bound",
  distinct: "past its bound",
  form: "past its bound",
  nul: "past its bound",
  bytes: "past its bound",
  past_u32: "no integer of its range",
  fraction: "no integer of its range",
  exponent: "no integer of its range",
  minus_zero: "no integer of its range",
  negative: "no integer of its range",
  past_u64: "no integer of its range",
};

/** Whether the log's `at`, the count of bytes read where the decode stopped, stands in the fault's own text or at a byte beside it. */
const byBytes = (r: Result): boolean => {
  const at = r.note?.fault?.at;
  return at !== undefined && at >= r.span[0] - 1 && at <= r.span[1] + 1;
};

/** How the log's line names the place of the fault, and how many places of the line it leaves. */
function named(r: Result): { how: string; suspects: number } {
  const fault = r.note?.fault;
  const member = fault?.member;
  // The prototype's `entry`: the place of the entry in its list, counted from 0.
  const steps = r.path.split(/[.[\]]+/).filter(Boolean).slice(1);
  if (r.depth >= 2 && member === r.top && fault?.entry !== undefined) {
    if (String(fault.entry) !== steps[1]) return { how: "another entry", suspects: r.under };
    return { how: "entry", suspects: r.depth === 2 ? 1 : r.within };
  }
  if (r.depth === 0) return { how: member ? "another member" : "no member, and none to name", suspects: member ? r.places : 1 };
  if (r.depth === 1) {
    // A Bind whose `existing_project` is true and whose `directory` is absent: the contract's fault is the statement.
    if (r.kind === "absent" && r.path.endsWith(".directory") && member === "existing_project") return { how: "the member", suspects: 1 };
    if (r.top !== null && member === r.top) return { how: "the member", suspects: 1 };
    return { how: member ? "another member" : "no member", suspects: r.places };
  }
  if (member === r.top) return { how: "its list alone", suspects: r.under };
  return { how: member ? "another member" : "no member", suspects: r.places };
}

async function score(resultsFile: string) {
  const results = (await Bun.file(resultsFile).text()).split("\n").filter(Boolean).map((text) => JSON.parse(text) as Result);
  const rows = new Map<string, { n: number; refused: number; bytes: number; one: number; how: Map<string, number>; suspects: number[]; whats: Map<string, number> }>();
  const escaped: string[] = [];
  const controls: string[] = [];
  for (const r of results) {
    const refused = r.answer?.refusal === "malformed_request";
    if (r.kind === "control") {
      controls.push(`${r.base}\t${refused ? "REFUSED" : "answered"}\t${JSON.stringify(r.answer).slice(0, 160)}`);
      continue;
    }
    const long = r.bytes > 65536 ? "over 64 KiB" : "64 KiB or less";
    const group = r.depth === 0 ? "outer form" : (GROUP[r.kind] ?? r.kind);
    const key = `${long}\t${r.depth}\t${group}`;
    const row = rows.get(key) ?? { n: 0, refused: 0, bytes: 0, one: 0, how: new Map(), suspects: [], whats: new Map() };
    rows.set(key, row);
    row.n++;
    if (!refused) {
      escaped.push(`${r.base}\t${r.path}\t${r.kind}\t${JSON.stringify(r.answer).slice(0, 200)}\t${JSON.stringify(r.note).slice(0, 200)}`);
      continue;
    }
    row.refused++;
    const { how, suspects: byName } = named(r);
    const suspects = byBytes(r) ? 1 : byName;
    if (byBytes(r)) row.bytes++;
    if (suspects === 1) row.one++;
    row.how.set(how, (row.how.get(how) ?? 0) + 1);
    row.suspects.push(suspects);
    const what = r.note?.fault?.what ?? "(no fault in the log)";
    row.whats.set(what, (row.whats.get(what) ?? 0) + 1);
  }
  const hows = ["the member", "entry", "its list alone", "no member", "another member", "another entry", "no member, and none to name"];
  const median = (values: number[]) => (values.length ? [...values].sort((a, b) => a - b)[Math.floor(values.length / 2)] : 0);
  console.log(["line", "depth", "fault", "lines", "refused", ...hows, "at in the fault's text", "one place left", "median places left", "most places left", "what"].join("\t"));
  for (const [key, row] of [...rows.entries()].sort()) {
    const whats = [...row.whats.entries()].map(([what, n]) => `${what} ${n}`).join(", ");
    console.log([key, row.n, row.refused, ...hows.map((how) => row.how.get(how) ?? 0), row.bytes, row.one, median(row.suspects), Math.max(0, ...row.suspects), whats].join("\t"));
  }
  console.log(`\n# lines not refused: ${escaped.length}`);
  for (const line of escaped) console.log(`NOT_REFUSED\t${line}`);
  console.log(`\n# controls: ${controls.length}`);
  for (const line of controls) console.log(`CONTROL\t${line}`);
}

const [command, ...rest] = process.argv.slice(2);
if (command === "gen") await gen(rest[0]);
else if (command === "run") await run(rest[0], rest[1], rest.slice(2));
else if (command === "score") await score(rest[0]);
else console.error("usage: bun faults.ts gen|run|score ...");
