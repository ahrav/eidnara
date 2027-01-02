import { Scene, Gateway, content, short, sleep, standing } from "./lib.ts";
import { spawnSync } from "node:child_process";
const root = process.argv[2];
const sc = new Scene(root);
console.log("start", JSON.stringify(sc.start().json?.reason), "pid", sc.daemonPid());
const g = new Gateway(sc, "g");
await g.bind("ws-a");
const w = await g.write("wid-1", { put: { content: content("the zephyrquill marker lives in harbor nine") } });
await g.close();
const grep = (m: string) => spawnSync("grep", ["-rlaF", m, `${root}/data`]).stdout.toString().trim().split("\n").filter(Boolean).map((p) => p.replace(root + "/", ""));
const t0 = Date.now();
let last = "";
for (let i = 0; i < 100; i++) {
  const e = sc.host(["workspace", "erase-record", "--workspace", "ws-a", "--key", w.key, "--operator", "op-1"]);
  const line = `${e.status} ${e.out.trim()}`;
  if (line !== last) { console.log(`t=${Date.now() - t0}ms erase`, line, "|", e.err.trim().slice(0, 200)); last = line; }
  if (e.status === 0) break;
  await sleep(1000);
}
console.log(`t=${Date.now() - t0}ms grep`, grep("zephyrquill"));
const ss = sc.host(["search", "status"]);
console.log("search status", ss.status, ss.out.trim().slice(0, 600), "|", ss.err.trim().slice(0, 300));
console.log(sc.log().slice(-1500));
console.log("stop", JSON.stringify(sc.stop().json?.reason));
