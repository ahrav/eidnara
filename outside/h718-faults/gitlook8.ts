// Outside seat h718: the failed lookup on the shipped payload of the newest release tag (eidnara-2026.12.29, unpacked
// from its own tarball and started as the README's pinned-build block starts one, with the manifest's digest). A
// checkout inside a checkout; the inner `.git` is a link into a directory whose search permission is taken away.
// usage: bun gitlook8.ts <release dir that holds package/ and d/> <name>
import { mkdirSync, existsSync, symlinkSync, chmodSync, writeFileSync } from "node:fs";
const [rel, name] = process.argv.slice(2);
const host = `${rel}/package/payload/bin/eidnara-host`;
const env = { XDG_DATA_HOME: `${rel}/d`, XDG_CONFIG_HOME: `${rel}/config` };
const outer = `${rel}/${name}/outer`;
const inner = `${outer}/inner`;
const volume = `${rel}/${name}/volume`;
mkdirSync(`${volume}/gitdir`, { recursive: true });
mkdirSync(`${outer}/.git`, { recursive: true });
mkdirSync(inner, { recursive: true });
if (!existsSync(`${inner}/.git`)) symlinkSync(`${volume}/gitdir`, `${inner}/.git`);
const say = (what: string, v: unknown) => console.log(`${what}: ${typeof v === "string" ? v : JSON.stringify(v)}`);
const cut = (text: string) => text.trim().split(rel).join("").slice(0, 300);
const nonce = Date.now().toString(36);
const marker = `g8${nonce}`;
async function run(args: string[]) {
  const p = Bun.spawn([host, ...args], { env, stdin: "ignore", stdout: "pipe", stderr: "pipe" });
  const [out, err] = await Promise.all([new Response(p.stdout).text(), new Response(p.stderr).text()]);
  return { code: await p.exited, out, err };
}
say("release-info sha256 line", cut((await run(["--version"])).out));
writeFileSync(`${rel}/d/eidnara/portable-seeding.marker`, "");
const statement = JSON.stringify({ workspace: "ws-1", directory: outer, existing_project: true, write: { put: { name: `first-${nonce}`,
  memory: { category: "FACT", summary: `${marker} the outer project ships from the harbor branch`, rationale: "", source_kind: "assistant", lineage: "eidnara_memory" } } } });
const seeded = await run(["gateway", "--seed", statement]);
say("seed of the outer checkout", `exit ${seeded.code} | ${cut(seeded.out)} | ${cut(seeded.err)}`);
async function gateway(label: string) {
  const p = Bun.spawn([host, "gateway"], { env, stdin: "pipe", stdout: "pipe", stderr: "pipe" });
  const reader = (p.stdout as ReadableStream<Uint8Array>).getReader();
  const dec = new TextDecoder();
  let buf = "";
  const next = async () => { for (;;) { const i = buf.indexOf("\n"); if (i >= 0) { const l = buf.slice(0, i); buf = buf.slice(i + 1); return l; } const { value, done } = await reader.read(); if (done) return "null"; buf += dec.decode(value, { stream: true }); } };
  const stdin = p.stdin as { write(s: string): void; flush(): void; end(): void };
  const ask = async (obj: unknown) => { stdin.write(JSON.stringify(obj) + "\n"); stdin.flush(); return next(); };
  const b = JSON.parse(await ask({ bind: { request_id: "b-1", versions: [1], workspace: "ws-1", principal: "p-1", host_session: `s-${label}-${nonce}`,
    sources: ["memory"], operations: ["find", "read"], directory: inner, existing_project: true } }));
  say(`${label}: bind of the inner checkout`, b.handle ? "bound" : b.refusal ?? b);
  if (b.handle) {
    const f = JSON.parse(await ask({ find: { request_id: "f-1", handle: b.handle, query: marker, sources: ["memory"], limit: 8, deadline_ms: 5000 } }));
    say(`${label}: find`, { results: (f.results ?? []).map((r: { key: string }) => r.key), sources: f.sources });
    for (const r of (f.results ?? []) as { key: string; revision: number }[]) {
      const read = JSON.parse(await ask({ read: { request_id: "r-1", handle: b.handle, source: "memory", key: r.key, revision: r.revision, deadline_ms: 5000 } }));
      say(`${label}: read`, { outcome: read.outcome, summary: read.content?.summary });
    }
  }
  stdin.end();
  await p.exited;
  say(`${label}: the gateway's log`, cut((await new Response(p.stderr as ReadableStream<Uint8Array>).text()).split("\n")[0] ?? ""));
}
await gateway("volume-open");
chmodSync(volume, 0o000);
await gateway("volume-closed");
chmodSync(volume, 0o755);
await gateway("volume-open-again");
