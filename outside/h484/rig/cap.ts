// Seat h484: the same words taken back and handed in again until the chain of their names ends.
// usage: bun cap.ts <binary> <data-root> <transcript> <marker>
import { Peer, launch, fresh, type Line } from "./peer.ts";

const [bin, root, out, marker] = process.argv.slice(2);
fresh(out, `cap: ${bin} under ${root}, marker ${marker}`);
const c = new Peer("C", out, bin, root, ["gateway", "--tools", launch({ host_session: "tools-cap" })]);
await c.hello();
const words = `Name every migration by its date (${marker}).`;
const remember = async () => {
  const got = await c.rpc("prompts/get", { name: "remember", arguments: { text: words } });
  return got.error ? JSON.stringify(got.error) : (/key `([^`]+)`/.exec(JSON.stringify(got.result))?.[1] as string);
};
const keys: string[] = [await remember()];
for (let round = 1; round <= 9; round += 1) {
  const last = keys.at(-1) as string;
  if (!last.startsWith("mem_")) break;
  await c.rpc("prompts/get", { name: "mark_stale", arguments: { key: last, revision: "1" } });
  keys.push(await remember());
}
await c.end();
const made = keys.filter((key) => key.startsWith("mem_"));
console.log(JSON.stringify({ hand_ins: keys.length, records: new Set(made).size, last: keys.at(-1) }, null, 1));
