// Outside seat h718: a checkout inside a checkout, the inner `.git` a link into a directory whose search permission is
// taken away (no tracer); the operator's commands are given the inner checkout's own root.
// usage: bun gitlook7.ts <room> <name>
import { mkdirSync, existsSync, symlinkSync, chmodSync } from "node:fs";
import { Gateway, HOST, alive, daemonPid, envOf, run } from "./lib.ts";

const [room, name] = process.argv.slice(2);
const root = `${room}/${name}/d`;
mkdirSync(`${room}/${name}`, { recursive: true });
if (!existsSync(root)) mkdirSync(root, { mode: 0o700 });
const outer = `${room}/${name}/outer`;
const inner = `${outer}/inner`;
const volume = `${room}/${name}/volume`;
mkdirSync(`${volume}/gitdir`, { recursive: true });
mkdirSync(`${outer}/.git`, { recursive: true });
mkdirSync(inner, { recursive: true });
if (!existsSync(`${inner}/.git`)) symlinkSync(`${volume}/gitdir`, `${inner}/.git`);
const env = envOf(room, root);
const say = (what: string, v: unknown) => console.log(`${what}: ${typeof v === "string" ? v : JSON.stringify(v)}`);
const nonce = Date.now().toString(36);
const pid = daemonPid(root);
if (!pid || !alive(pid)) say("start", (await run([HOST, "start", "--payload-dir", `${room}/payload`], env)).out.replace(/^.*"ok":/, "ok:").slice(0, 50));
async function put(directory: string, text: string) {
  const g = new Gateway(env);
  const handle = JSON.parse(String(await g.ask({ bind: { request_id: "b-1", versions: [2], workspace: "ws-n", principal: "p-1", host_session: `s-${nonce}-${text.length}`,
    sources: ["memory"], operations: ["find", "read", "write"], directory, existing_project: true } }))).handle;
  const a = JSON.parse(String(await g.ask({ write: { request_id: "w-1", handle, source: "memory", write_id: `n-${nonce}-${text.length}`, deadline_ms: 5000,
    put: { content: { category: "DECISION", summary: text, rationale: "h718" } } } })));
  await g.close();
  return a.key as string;
}
say("a memory of the outer checkout", await put(outer, `g7${nonce} outer: the harbor branch ships on fridays`));
say("a memory of the inner checkout", await put(inner, `g7${nonce} inner: the quay tool needs node 24`));
const cut = (text: string) => text.trim().split(room).join("").slice(0, 300);
const op = async (label: string, args: string[]) => {
  const r = await run([HOST, "workspace", ...args], env);
  say(label, `exit ${r.code} | ${cut(r.out)} | ${cut(r.err).replace(/; data root:.*$/, "").slice(0, 210)}`);
};
const file = `${room}/${name}/inner-export-${nonce}.jsonl`;
await op("volume open: show --directory <inner>", ["show", "--workspace", "any", "--directory", inner]);
await op("volume open: show --directory <outer>", ["show", "--workspace", "any", "--directory", outer]);
chmodSync(volume, 0o000);
await op("volume closed: show --directory <inner>", ["show", "--workspace", "any", "--directory", inner]);
await op("volume closed: delete-memory --directory <inner>", ["delete-memory", "--workspace", "any", "--directory", inner, "--operator", "me"]);
await op("volume closed: archive --directory <inner>", ["archive", "--workspace", "any", "--directory", inner, "--operator", "me"]);
await op("volume closed: export --directory <inner>", ["export", "--workspace", "any", "--directory", inner, "--operator", "me", "--to", file]);
chmodSync(volume, 0o755);
await op("volume open again: show --directory <inner>", ["show", "--workspace", "any", "--directory", inner]);
await op("volume open again: show --directory <outer>", ["show", "--workspace", "any", "--directory", outer]);
if (existsSync(file)) say("the exported file's lines that hold a text", (await Bun.file(file).text()).split("\n").filter((l) => l.includes("summary")).map((l) => JSON.parse(l).summary));
