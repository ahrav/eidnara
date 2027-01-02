// The sync calls that the kernel sees of one start, one put, one correct, one erase and one stop, beside those the
// library sees: `strace -f` on the start command follows the daemon it starts.
import { Scene, bound, put, content, short, sleep, BIN } from "./lib.ts";
import { spawn, spawnSync } from "node:child_process";
import { readFileSync } from "node:fs";
const root = process.argv[2];
const sc = new Scene(root);
const tr = `${root}/strace.out`;
const st = spawn("strace", ["-f", "-y", "-e", "trace=fsync,fdatasync,sync_file_range,syncfs,sync,msync", "-o", tr, BIN, "start", "--payload-dir", `${root}/payload`], { env: sc.env, stdio: "ignore" });
for (let i = 0; i < 100 && sc.daemonPid() === null; i++) await sleep(200);
console.log("daemon pid", sc.daemonPid());
const g = await bound(sc, "A");
let w = await g.write("W1", put("the quillfen marker lives in harbor one"));
for (let i = 0; i < 30 && w.outcome !== "written"; i++) { await sleep(500); w = await g.write("W1", put("the quillfen marker lives in harbor one")); }
const c = await g.write("W2", { correct: { key: w.key, revision: w.revision, content: content("the quillfen marker lives in harbor two") } });
await sleep(1500);
await g.close();
let e = sc.host(["workspace", "erase-record", "--workspace", "ws", "--key", w.key, "--operator", "op"]);
let n = 1;
while (e.status !== 0 && n < 20) { await sleep(700); e = sc.host(["workspace", "erase-record", "--workspace", "ws", "--key", w.key, "--operator", "op"]); n++; }
console.log("put", short(w), "correct", short(c), "erase x" + n, e.status, e.out.trim());
await sleep(1500);
const stp = sc.stop();
console.log("stop", stp.status);
await sleep(500);
const lines = readFileSync(tr, "utf8").split("\n").filter((l) => /^\d+ +(fsync|fdatasync|sync_file_range|syncfs|sync|msync)\(/.test(l));
const daemonPidLines = lines.length;
const lib = sc.syncs().filter((l) => l.role === "daemon");
console.log(`strace saw ${daemonPidLines} sync calls of the start command and the processes it started; the library saw ${lib.length} of the daemon`);
const byCall: Record<string, number> = {};
for (const l of lines) { const m = l.match(/^\d+ +(\w+)\(/)!; byCall[m[1]] = (byCall[m[1]] ?? 0) + 1; }
console.log(JSON.stringify(byCall));
const all = sc.syncs().filter((l) => l.role !== "#");
console.log(`the library saw ${all.length} sync calls of every process of the scene: ${JSON.stringify(all.reduce((m: any, l) => { const r = l.role.startsWith("cli") ? "commands" : l.role; m[r] = (m[r] ?? 0) + 1; return m; }, {}))}`);
const seen = new Set(all.map((l) => l.path));
const missed: Record<string, number> = {};
for (const l of lines) { const m = l.match(/<([^>]*)>/); const p = (m ? m[1] : "?").replace(root + "/data/", ""); if (![...seen].some((s) => s === p)) missed[p] = (missed[p] ?? 0) + 1; }
console.log("paths strace saw and the library never did:", JSON.stringify(missed, null, 1));
process.exit(0);
