// Seat h423: a host in another language than the repository's, walking a short day through the line-serving double.
// Run from this directory, with Bun 1.3.14 and the tip's build tree:
//   PATH=/opt/node/line-24/bin:$PATH bun run walk.ts ../../../target/debug/gateway
// It writes each line and each answer as they stood, with every handle cut to @H@, and exits 0 only where every
// answer was the one that the contract's sentences give. Every line is written from the tables of
// docs/portable-contract.md at 4a6ff1b9eb; nothing here links a crate of the repository.

const program = process.argv[2];
if (!program) throw new Error("the gateway program's path");
const child = Bun.spawn([program], { stdin: "pipe", stdout: "pipe", stderr: "inherit" });
const reader = child.stdout.getReader();
const decoder = new TextDecoder();
let waiting = "";

async function answerLine(): Promise<string> {
  for (;;) {
    const at = waiting.indexOf("\n");
    if (at >= 0) {
      const line = waiting.slice(0, at);
      waiting = waiting.slice(at + 1);
      return line;
    }
    const { value, done } = await reader.read();
    if (done) throw new Error("the gateway's output ended");
    waiting += decoder.decode(value, { stream: true });
  }
}

let lines = 0;
const cut = (text: string) => text.replace(/"handle":"[^"]*"/g, '"handle":"@H@"');

async function send(gateway: string, request: object): Promise<any> {
  const line = JSON.stringify(request);
  child.stdin.write(`${gateway}\t${line}\n`);
  await child.stdin.flush();
  const answer = await answerLine();
  const [name, body] = [answer.slice(0, answer.indexOf("\t")), answer.slice(answer.indexOf("\t") + 1)];
  if (name !== gateway) throw new Error(`an answer for ${name} where ${gateway} asked`);
  lines += 1;
  console.log(`${gateway} > ${cut(line)}\n${gateway} < ${cut(body)}`);
  return JSON.parse(body);
}

function expect(what: string, got: unknown, want: unknown) {
  if (JSON.stringify(got) !== JSON.stringify(want)) {
    throw new Error(`${what}: got ${JSON.stringify(got)}, expected ${JSON.stringify(want)}`);
  }
}

// The host's own records: a title that it permits as metadata, a revision, readers, and a body that never leaves it.
type Rec = { title: string; revision: number; readers: string[]; body: string };
const records: Record<string, Rec> = {
  "doc-1": { title: "harbor timetable", revision: 1, readers: ["alice", "bob"], body: "the body of doc-1" },
  "doc-2": { title: "harbor ledger", revision: 1, readers: ["alice"], body: "the body of doc-2" },
  "doc-3": { title: "quay crane log", revision: 1, readers: ["alice", "bob"], body: "the body of doc-3" },
};
const handles: Record<string, string> = {};
const orders: Record<string, number> = {};
let sent = 0;
const id = (kind: string) => `${kind}-${++sent}`;

async function bind(principal: string) {
  const bound = await send(principal, {
    bind: { request_id: id("b"), versions: [2], workspace: "team-a", principal, host_session: "walk-ts",
      sources: ["host_references"], operations: ["find", "write", "end"] },
  });
  expect(`the class of the source for ${principal}`,
    bound.capabilities.find((of: any) => of.source === "host_references")?.retention, "reference");
  handles[principal] = bound.handle;
}

async function write(principal: string, form: object) {
  return send(principal, {
    write: { request_id: id("w"), handle: handles[principal], source: "host_references", write_id: id("walk-ts"),
      deadline_ms: 1000, ...form },
  });
}

async function refer(principal: string, key: string) {
  const of = `${principal}/${key}`;
  orders[of] = (orders[of] ?? 0) + 1;
  const record = records[key];
  const answer = await write(principal, {
    refer: { key, revision: record.revision, order: orders[of], fields: [record.title] },
  });
  expect(`refer ${key} for ${principal}`, [answer.outcome, answer.key, answer.revision], ["written", key, record.revision]);
}

async function retire(principal: string, key: string, revision: number) {
  const answer = await write(principal, { retire: { key, revision } });
  expect(`retire ${key} for ${principal}`, answer.outcome, "written");
}

// One reader's question: a Find, then the host's own fetch of each result for this reader, and only then a showing.
async function ask(principal: string, query: string): Promise<string[]> {
  const answer = await send(principal, {
    find: { request_id: id("f"), handle: handles[principal], query, sources: ["host_references"], limit: 32,
      deadline_ms: 1000 },
  });
  expect("the report of a Find with a term", answer.sources, [
    { source: "host_references", outcome: "complete", freshness: "stale" },
  ]);
  const shown: string[] = [];
  for (const result of answer.results) {
    const record = records[result.key];
    if (record && record.readers.includes(principal)) shown.push(`${result.key}@${record.revision}`);
    else await retire(principal, result.key, result.revision);
  }
  return shown;
}

await bind("alice");
await bind("bob");
for (const [key, record] of Object.entries(records)) for (const reader of record.readers) await refer(reader, key);
expect("alice asks harbor", await ask("alice", "harbor"), ["doc-1@1", "doc-2@1"]);
expect("bob asks harbor", await ask("bob", "harbor"), ["doc-1@1"]);

records["doc-1"].revision = 2; // the body is edited
for (const reader of records["doc-1"].readers) await refer(reader, "doc-1");
records["doc-3"].title = "quay crane register"; // another title, the revision stays
for (const reader of records["doc-3"].readers) await refer(reader, "doc-3");
expect("bob asks the old title's word", await ask("bob", "log"), []);
expect("bob asks the new title's word", await ask("bob", "register"), ["doc-3@1"]);

records["doc-1"].readers = ["alice"]; // closed to bob: the retire, on bob's binding, of the pair handed in last
await retire("bob", "doc-1", 2);
expect("bob asks harbor behind the close", await ask("bob", "harbor"), []);

records["doc-3"].readers = ["alice"]; // bob leaves: each retire first, then the end
await retire("bob", "doc-3", 1);
const ended = await send("bob", { end: { request_id: id("e"), handle: handles["bob"] } });
expect("the end of bob's binding", ended.outcome, "ended");
expect("alice asks harbor quay", await ask("alice", "harbor quay"), ["doc-1@2", "doc-2@1", "doc-3@1"]);

child.stdin.end();
await child.exited;
console.log(`walk.ts: ${lines} lines sent, each answer as the contract's sentences give it; the gateway exited ${child.exitCode}`);
