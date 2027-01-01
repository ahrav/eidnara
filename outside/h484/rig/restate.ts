// Seat h484: the same words handed in again behind the person's mark and behind an operator's erase.
// usage: bun restate.ts <binary> <data-root> <transcript> <marker>
import { Peer, launch, fresh, answer, S, type Line } from "./peer.ts";

const [bin, root, out, marker] = process.argv.slice(2);
fresh(out, `restate: ${bin} under ${root}, marker ${marker}`);
const host = (args: string[]) => {
  const run = Bun.spawnSync([`${S}/host.sh`, bin, root, ...args], { stdin: "ignore" });
  return `${run.exitCode}: ${run.stdout.toString().trim().slice(0, 80)}`;
};
const c = new Peer("C", out, bin, root, ["gateway", "--tools", launch({ host_session: "tools-restate" })]);
await c.hello();
const words = `Review every migration by hand (${marker}).`;
const remember = async () => {
  const got = await c.rpc("prompts/get", { name: "remember", arguments: { text: words } });
  return got.error ? JSON.stringify(got.error) : (/key `([^`]+)`/.exec(JSON.stringify(got.result))?.[1] as string);
};
const mark = async (key: string) => ((await c.rpc("prompts/get", { name: "mark_stale", arguments: { key, revision: "1" } })).error ? "refused" : "marked");
const find = async () => (((answer(await c.tool("memory_find", { query: marker, sources: ["memory"], limit: 8 })).results as Line[]) ?? []).map((r) => `${String(r.key).slice(0, 12)}…:${r.label ?? "no label"}`));
const steps: unknown[] = [];
const k1 = await remember();
steps.push({ act: "state", key: k1, find: await find() });
steps.push({ act: "mark the first", said: await mark(k1) });
const k2 = await remember();
steps.push({ act: "state the same words again", key: k2, new_key: k2 !== k1, find: await find() });
const k2b = await remember();
steps.push({ act: "and once more", key: k2b, same_as_the_second: k2b === k2 });
steps.push({ act: "mark the second", said: await mark(k2) });
const k3 = await remember();
steps.push({ act: "state again", key: k3, new_key: k3 !== k2 && k3 !== k1, find: await find() });
steps.push({ act: "an operator erases the third", said: host(["workspace", "erase-record", "--workspace", "ws-h484", "--key", k3, "--operator", "h484", "--principal", "me"]) });
const k4 = await remember();
steps.push({ act: "state again behind the erase", key: k4, new_key: ![k1, k2, k3].includes(k4), find: await find() });
await c.end();
console.log(JSON.stringify(steps, null, 1));
