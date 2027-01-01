// Seat h484: the same hand-in and the same mark sent again behind a restart of the daemon.
// usage: bun restart.ts <binary> <data-root> <transcript> <marker>
import { Peer, launch, fresh, answer, S, type Line } from "./peer.ts";

const [bin, root, out, marker] = process.argv.slice(2);
fresh(out, `restart: ${bin} under ${root}, marker ${marker}`);
const host = (args: string[]) => Bun.spawnSync([`${S}/host.sh`, bin, root, ...args], { stdin: "ignore" }).stdout.toString().trim().slice(0, 110);
const session = async (name: string, act: (peer: Peer) => Promise<unknown>) => {
  const peer = new Peer(name, out, bin, root, ["gateway", "--tools", launch({ host_session: `tools-${name}` })]);
  await peer.hello();
  const got = await act(peer);
  await peer.end();
  return got;
};
const said = (reply: Line) => reply.error ?? String((((reply.result as Line).messages as Line[])[0].content as Line).text).split("\n")[0].slice(0, 90) + " … " + (/key `([^`]+)`/.exec(JSON.stringify(reply))?.[1] ?? "");
const words = `Keep migrations reversible (${marker}).`;
const remember = (peer: Peer) => peer.rpc("prompts/get", { name: "remember", arguments: { text: words } });
const first = (await session("before", remember)) as Line;
const key = /key `([^`]+)`/.exec(JSON.stringify(first))?.[1] as string;
const stop1 = host(["stop"]);
const start1 = host(["start", "--payload-dir", `${S}/payload`]);
const second = (await session("behind-one-restart", remember)) as Line;
const mark = (peer: Peer) => peer.rpc("prompts/get", { name: "mark_stale", arguments: { key, revision: "1" } });
const marked = (await session("mark", mark)) as Line;
const stop2 = host(["stop"]);
const start2 = host(["start", "--payload-dir", `${S}/payload`]);
const markedAgain = (await session("mark-behind-a-restart", mark)) as Line;
const third = (await session("statement-behind-the-mark", remember)) as Line;
const found = (await session("find", async (peer) => ((answer(await peer.tool("memory_find", { query: marker, sources: ["memory"], limit: 8 })).results as Line[]) ?? []).map((r) => `${r.key}@${r.revision}:${r.label ?? "no label"}`))) as string[];
console.log(JSON.stringify({ first: said(first), restarts: [stop1.slice(0, 80), start1.slice(0, 80), stop2.slice(0, 80), start2.slice(0, 80)].map((line) => /"state":"[a-z]+"/.exec(line)?.[0]), second: said(second), same_answer: JSON.stringify(first.result) === JSON.stringify(second.result), marked: said(marked), marked_again_equal: JSON.stringify(marked.result) === JSON.stringify(markedAgain.result), the_statement_again_behind_the_mark: said(third), found }, null, 1));
