// Replay for the finding of seat h676: one failed read (EIO) of kernel.sqlite inside a start, behind a stop and behind
// a kill. Prints what the daemon's log, `status`, `search status` and a gateway say, for how long, and what a plain
// restart then gives. Usage: bun replay-failed-read.ts <scratch dir> <stop|kill> <n: the n-th pread64 in each thread>
import { Scene, Gateway, content, short, sleep, BIN } from "./lib.ts";
import { spawn, spawnSync } from "node:child_process";
import { readFileSync } from "node:fs";

const [root, mode, nth] = [process.argv[2], process.argv[3] as "stop" | "kill", Number(process.argv[4])];
const sc = new Scene(root);
const sha = (p: string) => spawnSync("sha256sum", [p]).stdout.toString().slice(0, 16);
const store = `${root}/data/eidnara/context/kernel/kernel.sqlite`;
const logPath = `${root}/data/.eidnara-coordination/eidnara.log`;
console.log(`build: ${spawnSync("git", ["-C", "/data/tsw/checkout", "rev-parse", "--short=10", "HEAD"]).stdout.toString().trim()} (debug), strace ${spawnSync("strace", ["-V"]).stdout.toString().split("\n")[0]}`);
console.log("start ->", sc.start().json?.reason);
const g = new Gateway(sc, "A");
await g.bind("ws");
const put = async (id: string, text: string) => { let a = await g.write(id, { put: { content: content(text) } }); for (let i = 0; i < 40 && a.outcome === "unavailable"; i++) { await sleep(150); a = await g.write(id, { put: { content: content(text) } }); } return a; };
const kept = await put("W1", "the lantern rests under the third stair");
for (let i = 0; i < 30; i++) await put(`F${i}`, `filler line ${i} of the harbor log ${"x".repeat(300)}`);
console.log("31 puts; the first ->", short(kept));
await g.close();
if (mode === "stop") console.log("stop ->", sc.stop().json?.reason); else console.log("daemon ended by SIGKILL, pid", await sc.killAndWait());
const files = spawnSync("bash", ["-c", `cd ${root}/data/eidnara/context/kernel && ls -l kernel.sqlite* | awk '{print $9": "$5" bytes"}' | tr '\\n' ' '`]).stdout.toString();
console.log("the kernel store's files:", files);
const logBefore = readFileSync(logPath, "utf8").length;
const trace = `${root}/strace.txt`;
const st = spawn("strace", ["-I", "2", "-f", "-o", trace, "-P", store, "-e", "trace=pread64", "-e", `inject=pread64:error=EIO:when=${nth}`, BIN, "start", "--payload-dir", `${root}/payload`], { env: sc.env, stdio: ["ignore", "pipe", "pipe"] });
let out = "";
st.stdout!.on("data", (d) => (out += d));
for (let i = 0; i < 300 && !out.includes("\n"); i++) await sleep(250);
console.log(`start under strace, the ${nth}. pread64 of kernel.sqlite in each thread refused with EIO ->`, out.trim().slice(0, 150));
await sleep(3000);
st.kill("SIGINT");
await sleep(500);
console.log("strace ended (the fault is lifted); calls it refused:", spawnSync("grep", ["-c", "INJECTED", trace]).stdout.toString().trim(), "of", spawnSync("grep", ["-c", "pread64", trace]).stdout.toString().trim(), "pread64 calls on the file");
const t0 = Date.now();
const h = new Gateway(sc, "B");
await h.bind("ws", { session: "s-b" });
const words = new Map<string, number>(); let served = -1;
for (let i = 0; i < 95 && served < 0; i++) {
  const f = await h.find("lantern"), r = await h.read(kept.key, 1);
  const w = `Find ${short(f)}; Read ${short(r)}`;
  words.set(w, (words.get(w) ?? 0) + 1);
  if (r.outcome === "content") served = Date.now() - t0; else await sleep(800);
}
console.log(`a gateway bound behind the lifted fault, asked for ${Math.round((Date.now() - t0) / 1000)} s: ${[...words.entries()].map(([k, v]) => `${v}x [${k}]`).join(" ")}${served >= 0 ? ` (served ${served} ms behind the Bind)` : ""}`);
await h.close();
console.log("the daemon's log since that start:\n" + readFileSync(logPath, "utf8").slice(logBefore).split("\n").filter((l) => /kernel store|store open/.test(l)).join("\n"));
const status = sc.status();
console.log("status: exit", status.status, JSON.stringify({ ok: status.json?.ok, state: status.json?.state, reason: status.json?.reason, remediation: status.json?.remediation, failing: (status.json?.checks ?? []).filter((c: any) => c.status !== "pass") }));
const ss = sc.host(["search", "status"]);
console.log("search status: exit", ss.status, ss.out.trim().slice(0, 400), ss.err.trim().slice(0, 300));
const before = sha(store);
const rs = sc.host(["restart", "--payload-dir", `${root}/payload`]);
const k = new Gateway(sc, "C");
await k.bind("ws", { session: "s-c" });
let f2 = await k.find("lantern");
for (let i = 0; i < 30 && f2.sources?.[0]?.outcome !== "complete"; i++) { await sleep(300); f2 = await k.find("lantern"); }
const r2 = await k.read(kept.key, 1);
await k.close();
console.log(`restart with no fault -> ${rs.json?.state}/${rs.json?.reason}; Find ${short(f2)}; Read ${short(r2)} «${r2.content?.summary ?? ""}»; kernel.sqlite sha256 ${before}… ahead of the restart`);
console.log("stop ->", sc.stop().json?.reason);
