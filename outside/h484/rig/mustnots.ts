// Seat h484: what the prototype's prompt must not do, by runs on a real daemon.
// usage: bun mustnots.ts <binary> <data-root> <transcript> <marker>
import { mkdirSync, rmSync, writeFileSync } from "node:fs";
import { Peer, launch, fresh, answer, S, type Line } from "./peer.ts";

const [bin, root, out, marker] = process.argv.slice(2);
fresh(out, `must-nots: ${bin} under ${root}, marker ${marker}`);
const table: Record<string, unknown> = {};
const userFile = `${S}/home/.config/eidnara/eidnara.jsonc`;

const host = (args: string[]): { status: number; out: string; err: string } => {
  const run = Bun.spawnSync([`${S}/host.sh`, bin, root, ...args], { stdin: "ignore" });
  return { status: run.exitCode, out: run.stdout.toString().trim(), err: run.stderr.toString().trim() };
};
const server = (name: string, over: Line = {}) => new Peer(name, out, bin, root, ["gateway", "--tools", launch({ host_session: `tools-${name}`, ...over })]);
const remember = async (peer: Peer, text: string) => {
  const got = await peer.rpc("prompts/get", { name: "remember", arguments: { text } });
  const said = String((((got.result as Line | undefined)?.messages as Line[] | undefined)?.[0]?.content as Line | undefined)?.text ?? "");
  return { error: got.error as Line | undefined, key: /key `([^`]+)`/.exec(said)?.[1] };
};
const find = async (peer: Peer, query: string) => {
  const found = answer(await peer.tool("memory_find", { query, sources: ["memory"], limit: 8 }));
  return ((found.results as Line[]) ?? []).map((result) => `${result.key}@${result.revision}:${result.label ?? "no label"}`);
};
const read = async (peer: Peer, pair: string) => {
  const [key, rest] = pair.split("@");
  return answer(await peer.tool("memory_read", { source: "memory", key, revision: Number(rest.split(":")[0]) }));
};

// 1. Memory off by the user's file: the prompt is listed, the statement is refused, nothing is stored.
mkdirSync(`${S}/home/.config/eidnara`, { recursive: true });
writeFileSync(userFile, '{ "memory": { "enabled": false } }\n');
const off = server("off");
const hello = await off.hello();
const offSaid = await remember(off, `Keep the lockfile in the repository (${marker}off).`);
await off.end();
rmSync(userFile);
const on = server("on");
await on.hello();
table.memory_off = { capabilities: (hello.result as Line).capabilities, answer: offSaid.error, found_once_on_again: await find(on, `${marker}off`) };

// 2. An archived workspace: refused; restored: taken.
const archived = host(["workspace", "archive", "--workspace", "ws-h484", "--operator", "h484"]);
const arch = server("archived");
await arch.hello();
const archSaid = await remember(arch, `Write commit subjects in the imperative (${marker}archive).`);
const restored = host(["workspace", "restore", "--workspace", "ws-h484", "--operator", "h484"]);
const back = await remember(arch, `Write commit subjects in the imperative (${marker}archive).`);
await arch.end();
table.archived = { archive: archived.out.slice(0, 120) || archived.err.slice(0, 200), answer: archSaid.error, restore: restored.out.slice(0, 120) || restored.err.slice(0, 200), after_restore: back.key ? "recorded" : back.error };

// 3. A value of a secret's shape, made up: what a Read serves of it.
const secret = `ghp_${"h484MadeUpValueOfNoAccount0123456789ab".slice(0, 36)}`;
const sec = await remember(on, `Deploy with the token ${secret} from the vault (${marker}secret).`);
const secFound = await find(on, `${marker}secret`);
const secRead = secFound[0] ? await read(on, secFound[0]) : {};
const served = JSON.stringify(secRead.content ?? {});
table.secret = { answer: sec.error ?? "recorded", found: secFound.length, read_holds_the_value: served.includes(secret), read: served.slice(0, 260) };

// 4. Whose row: handed in under the principal `me`; a launch of another principal and a launch of version 1.
const mine = await remember(on, `Prefer tabs in Makefiles (${marker}mine).`);
const you = server("you", { principal: "you" });
await you.hello();
const v1 = server("v1", { versions: [1], operations: ["find", "read"] });
await v1.hello();
table.readers = { recorded: mine.key !== undefined, as_me: await find(on, `${marker}mine`), as_you: await find(you, `${marker}mine`), under_version_1: await find(v1, `${marker}mine`) };
await you.end();
await v1.end();

// 5. Another workspace of the same data root.
const other = server("other", { workspace: "ws-h484-other" });
await other.hello();
table.other_workspace = await find(other, `${marker}mine`);
await other.end();

// 6. A statement past the contract's bound on a record's content (131,072 bytes), and one past the line bound.
const long = await remember(on, `${"Ten words of filler make this statement long enough to matter. ".repeat(2100)}(${marker}long)`);
table.long_statement = { bytes: 64 * 2100, answer: long.error ?? "recorded", found: (await find(on, `${marker}long`)).length };

// 7. Two servers hand the same words in at once.
const twin = server("twin");
await twin.hello();
const words = `Run the linter before every push (${marker}twin).`;
const [first, second] = await Promise.all([remember(on, words), remember(twin, words)]);
table.at_once = { first: first.key ?? first.error, second: second.key ?? second.error, same_key: first.key === second.key, found: (await find(on, `${marker}twin`)).length };
await twin.end();

// 8. An operator erases the statement's text; the same words are handed in again.
const gone = await remember(on, `Pin the toolchain in rust-toolchain.toml (${marker}erase).`);
const erase = host(["workspace", "erase-record", "--workspace", "ws-h484", "--key", String(gone.key), "--operator", "h484"]);
const againSaid = await remember(on, `Pin the toolchain in rust-toolchain.toml (${marker}erase).`);
table.erased = { erase: (erase.out || erase.err).slice(0, 160), again: againSaid.error ?? againSaid.key, found: await find(on, `${marker}erase`) };
await on.end();

console.log(JSON.stringify(table, null, 1));
