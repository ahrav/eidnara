// Seat h484: an operator erases a statement that is kept for one principal; the same words are handed in again.
// usage: bun erase.ts <binary> <data-root> <transcript> <marker>
import { Peer, launch, fresh, answer, S, type Line } from "./peer.ts";

const [bin, root, out, marker] = process.argv.slice(2);
fresh(out, `erase: ${bin} under ${root}, marker ${marker}`);
const host = (args: string[]) => {
  const run = Bun.spawnSync([`${S}/host.sh`, bin, root, ...args], { stdin: "ignore" });
  return { status: run.exitCode, out: run.stdout.toString().trim(), err: run.stderr.toString().trim().slice(0, 300) };
};
const c = new Peer("C", out, bin, root, ["gateway", "--tools", launch({ host_session: "tools-erase" })]);
await c.hello();
const remember = async (text: string) => {
  const got = await c.rpc("prompts/get", { name: "remember", arguments: { text } });
  const said = String((((got.result as Line | undefined)?.messages as Line[] | undefined)?.[0]?.content as Line | undefined)?.text ?? "");
  return { error: got.error as Line | undefined, key: /key `([^`]+)`/.exec(said)?.[1] };
};
const find = async (query: string) => (((answer(await c.tool("memory_find", { query, sources: ["memory"], limit: 8 })).results as Line[]) ?? []).map((r) => `${r.key}@${r.revision}:${r.label ?? "no label"}`));
const words = `Pin the toolchain in rust-toolchain.toml (${marker}).`;
const first = await remember(words);
const without = host(["workspace", "erase-record", "--workspace", "ws-h484", "--key", String(first.key), "--operator", "h484"]);
const erased: unknown[] = [];
for (let n = 0; n < 4; n += 1) {
  const run = host(["workspace", "erase-record", "--workspace", "ws-h484", "--key", String(first.key), "--operator", "h484", "--principal", "me"]);
  erased.push({ status: run.status, out: run.out });
  if (run.out.includes('"done"')) break;
  await Bun.sleep(3000);
}
const again = await remember(words);
const found = await find(marker);
await c.end();
console.log(JSON.stringify({ key: first.key, without_the_principal: { status: without.status, err: without.err }, with_the_principal: erased, the_same_words_again: again.error ?? again.key, found }, null, 1));
