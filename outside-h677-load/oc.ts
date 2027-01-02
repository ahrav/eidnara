// Seat h677: the list in a real OpenCode 1.19.6 (`opencode run --command eidnara-memory-mark -- list`), with the built plugin and a named person,
// against the seat's daemon: three notes, the list; then 8,300 references under the same name, the list again.
// The isolated configuration, the plugin entry and the child's environment are the e2e package's own helpers. No model is asked.
import { spawn } from "node:child_process";
import { createIsolatedEnv, writeConfigs, openCodeChildEnv } from "/data/tsw/checkout/packages/e2e-tests/src/opencode-runner/spawn.ts";
import { Gateway } from "./lib";
import { Wire } from "./wire";
const [root, refsText] = process.argv.slice(2);
const env = createIsolatedEnv();
console.log(`isolated env: ${env.configDir.replace(/\/config$/, "")}`);
writeConfigs(env, "http://127.0.0.1:1", { userHostConnectionFile: `${root}/eidnara/run/connection.json`, eidnaraConfig: { principal: "alice" } } as any);
const dir = env.workdir;
async function list(label: string, ...args: string[]) {
  const child = spawn("opencode", ["run", "--command", "eidnara-memory-mark", "--", "list", ...args], { cwd: dir, env: openCodeChildEnv(env, { fixtureKey: true, extraEnv: { PWD: dir, EIDNARA_LOG_PATH: `${env.cacheDir}/eidnara.log` } }), stdio: ["ignore", "pipe", "pipe"] });
  let out = "", err = "";
  child.stdout.on("data", (c) => { out += String(c); });
  child.stderr.on("data", (c) => { err += String(c); });
  const t0 = performance.now();
  const code = await Promise.race([new Promise<number | null>((resolve) => child.once("exit", (c) => resolve(c))), Bun.sleep(150_000).then(() => { child.kill("SIGKILL"); return -1; })]);
  console.log(`--- ${label}: opencode run --command eidnara-memory-mark -- list ${args.join(" ")} : exit ${code} after ${((performance.now() - t0) / 1000).toFixed(1)} s`);
  console.log(Bun.stripANSI(err).split("\n").filter((l) => l.trim()).slice(0, 14).join("\n").slice(0, 1500));
  if (out.trim()) console.log(`stdout: ${out.slice(0, 300)}`);
}
// A harness session opens the project, then the host's gateway writes for the same name.
const identity = { project_root: dir, harness: "opencode", session: "oc-open", principal: "alice" };
const wire = await Wire.connect(root, identity);
await wire.request(identity, { method: "kernel.read", surface: "explicit_search", gated: false });
await wire.close();
const g = new Gateway(root);
await g.bind("oc-ws", "alice", { directory: dir, existing_project: true, host_session: "oc-host" });
for (let i = 0; i < 3; i++) { const a = await g.write(`oc-mem-${i}`, { put: { content: { category: "PROJECT_RULES", summary: `Standing note ${i}: the breakwater light is tested on Fridays`, rationale: "" } } }); if (a.answer.outcome !== "written") console.log(JSON.stringify(a.answer)); }
await list("three notes, no reference");
const refs = Number(refsText ?? 8300);
const t0 = performance.now();
for (let n = 0; n < refs; n++) { const a = await g.write(`oc-ref-${n}`, { refer: { key: `tickets/${n}`, revision: 1, order: 1, fields: [`ticket ${n}`] } }, "host_references"); if (a.answer.outcome !== "written") { console.log(JSON.stringify(a.answer)); break; } }
console.log(`${refs} references handed in under alice in ${((performance.now() - t0) / 1000).toFixed(0)} s`);
await g.close();
await list(`three notes behind ${refs} references`);
await list(`the same, with a word`, "breakwater");
console.log(`isolated env to remove: ${env.configDir.replace(/\/config$/, "")}`);
process.exit(0);
