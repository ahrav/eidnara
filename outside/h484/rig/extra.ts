// Seat h484: two statements that contradict each other, and the same words under two principals.
// usage: bun extra.ts <binary> <data-root> <transcript> <marker>
import { Peer, launch, fresh, answer, type Line } from "./peer.ts";

const [bin, root, out, marker] = process.argv.slice(2);
fresh(out, `extra: ${bin} under ${root}, marker ${marker}`);
const server = (name: string, over: Line = {}) => new Peer(name, out, bin, root, ["gateway", "--tools", launch({ host_session: `tools-${name}`, ...over })]);
const remember = async (peer: Peer, text: string) => {
  const got = await peer.rpc("prompts/get", { name: "remember", arguments: { text } });
  const said = String((((got.result as Line | undefined)?.messages as Line[] | undefined)?.[0]?.content as Line | undefined)?.text ?? "");
  return /key `([^`]+)`/.exec(said)?.[1] ?? got.error;
};
const find = async (peer: Peer, query: string) =>
  (((answer(await peer.tool("memory_find", { query, sources: ["memory"], limit: 8 })).results as Line[]) ?? []).map((r) => `${r.key}@${r.revision}:${r.label ?? "no label"}`));

const me = server("me");
await me.hello();
const first = await remember(me, `Indent with tabs (${marker}indent).`);
const second = await remember(me, `Indent with four spaces and never with tabs (${marker}indent).`);
const both = await find(me, `${marker}indent`);
const you = server("you", { principal: "you" });
await you.hello();
const mine = await remember(me, `Sign every commit (${marker}sign).`);
const yours = await remember(you, `Sign every commit (${marker}sign).`);
const signed = await find(me, `${marker}sign`);
await me.end();
await you.end();
console.log(JSON.stringify({ contradiction: { first, second, found: both }, two_principals: { me: mine, you: yours, same_key: mine === yours, found: signed } }, null, 1));
