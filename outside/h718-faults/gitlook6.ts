// Outside seat h718: the operator's commands that take --directory, with the checkout's `.git` a link into a
// directory whose search permission is taken away (no tracer). One memory stands in the checkout's project.
// usage: bun gitlook6.ts <room> <name>
import { mkdirSync, existsSync, symlinkSync, chmodSync } from "node:fs";
import { Gateway, HOST, alive, daemonPid, envOf, run } from "./lib.ts";

const [room, name] = process.argv.slice(2);
const root = `${room}/${name}/d`;
mkdirSync(`${room}/${name}`, { recursive: true });
if (!existsSync(root)) mkdirSync(root, { mode: 0o700 });
const project = `${room}/${name}/proj`;
const volume = `${room}/${name}/volume`;
mkdirSync(`${volume}/gitdir`, { recursive: true });
mkdirSync(`${project}/pkg/app`, { recursive: true });
if (!existsSync(`${project}/.git`)) symlinkSync(`${volume}/gitdir`, `${project}/.git`);
const env = envOf(room, root);
const say = (what: string, v: unknown) => console.log(`${what}: ${typeof v === "string" ? v : JSON.stringify(v)}`);
const nonce = Date.now().toString(36);
const pid = daemonPid(root);
if (!pid || !alive(pid)) say("start", (await run([HOST, "start", "--payload-dir", `${room}/payload`], env)).out.replace(/^.*"ok":/, "ok:").slice(0, 50));
const g = new Gateway(env);
const handle = JSON.parse(String(await g.ask({ bind: { request_id: "b-1", versions: [2], workspace: "ws-op", principal: "p-1", host_session: `s-${nonce}`,
  sources: ["memory"], operations: ["find", "read", "write"], directory: `${project}/pkg/app`, existing_project: true } }))).handle;
const written = JSON.parse(String(await g.ask({ write: { request_id: "w-1", handle, source: "memory", write_id: `op-${nonce}`, deadline_ms: 5000,
  put: { content: { category: "DECISION", summary: `g6${nonce} the token of the staging account is rotated on mondays`, rationale: "h718" } } } })));
say("a memory of the checkout's project", written);
await g.close();
const cut = (text: string) => text.trim().split(room).join("").slice(0, 330);
const op = async (label: string, args: string[]) => {
  const r = await run([HOST, "workspace", ...args], env);
  say(label, `exit ${r.code} | ${cut(r.out)} | ${cut(r.err).replace(/; data root:.*$/, "")}`);
};
const dir = `${project}/pkg/app`;
await op("volume open: show --directory <checkout>/pkg/app", ["show", "--workspace", "any", "--directory", dir]);
chmodSync(volume, 0o000);
await op("volume closed: show --directory <checkout>/pkg/app", ["show", "--workspace", "any", "--directory", dir]);
await op("volume closed: show --directory <checkout>", ["show", "--workspace", "any", "--directory", project]);
await op("volume closed: erase-record --directory <checkout>/pkg/app --key <the memory>", ["erase-record", "--workspace", "any", "--directory", dir, "--key", written.key, "--operator", "me"]);
await op("volume closed: delete-memory --directory <checkout>/pkg/app", ["delete-memory", "--workspace", "any", "--directory", dir, "--operator", "me"]);
chmodSync(volume, 0o755);
await op("volume open again: show --directory <checkout>/pkg/app", ["show", "--workspace", "any", "--directory", dir]);
await op("volume open again: delete-memory --directory <checkout>/pkg/app", ["delete-memory", "--workspace", "any", "--directory", dir, "--operator", "me"]);
await op("volume open again: show --directory <checkout>", ["show", "--workspace", "any", "--directory", project]);
