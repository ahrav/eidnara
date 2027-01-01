// Seat h484: the model takes the prompt's own write_id first. usage: bun squat.ts <binary> <data-root> <transcript> <marker>
// The prompt's line names its write `stated-<digest of the words>`, which anyone can work out. A contract `put` under
// that write_id with the same content, sent ahead of the person's hand-in, must not become the person's record.
import { createHash } from "node:crypto";
import { Peer, launch, fresh, answer, type Line } from "./peer.ts";

const [bin, root, out, marker] = process.argv.slice(2);
fresh(out, `squat: ${bin} under ${root}, marker ${marker}`);
const text = `Never push to main on a Friday (${marker}).`;

// tagged_digest(b"eidnara.portable.stated.v1", [text]): the tag, then each part behind its length as eight big-endian bytes.
const length = Buffer.alloc(8);
length.writeBigUInt64BE(BigInt(Buffer.byteLength(text)));
const digest = createHash("sha256").update("eidnara.portable.stated.v1").update(length).update(text).digest("hex");
const write_id = `stated-${digest}`;

const g = new Peer("G", out, bin, root, ["gateway"]);
const bound = JSON.parse((await g.line(`{"bind":${launch({ request_id: "b-1", host_session: "plain-squat" })}}`))!) as Line;
const content = { category: "USER_DIRECTIVES", summary: text, rationale: "" };
const first = JSON.parse(
  (await g.line(JSON.stringify({ write: { request_id: "w-1", handle: bound.handle, source: "memory", write_id, deadline_ms: 5000, put: { content } } })))!,
) as Line;
await g.end();

const c = new Peer("C", out, bin, root, ["gateway", "--tools", launch({ host_session: "tools-squat" })]);
await c.hello();
const got = await c.rpc("prompts/get", { name: "remember", arguments: { text } });
const said = String((((got.result as Line | undefined)?.messages as Line[] | undefined)?.[0]?.content as Line | undefined)?.text ?? "");
const key = /key `([^`]+)`/.exec(said)?.[1];
const found = answer(await c.tool("memory_find", { query: marker, sources: ["memory"], limit: 8 }));
const rows: unknown[] = [];
for (const result of (found.results as Line[]) ?? []) {
  const read = answer(await c.tool("memory_read", { source: "memory", key: result.key, revision: result.revision }));
  const provenance = read.provenance as Line;
  rows.push({ key: result.key, source_kind: provenance.source_kind, lineage: provenance.lineage, label: provenance.label ?? "(none)" });
}
await c.end();

console.log(JSON.stringify({ write_id, models_put: { outcome: first.outcome ?? first.refusal, key: first.key }, persons_statement: { error: got.error, key }, same_key: first.key === key, rows }, null, 1));
