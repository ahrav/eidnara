import { Scene, Gateway, content, short, sleep } from "./lib.ts";
import { spawnSync } from "node:child_process";
const root = process.argv[2];
const sc = new Scene(root);
console.log("start", JSON.stringify(sc.start().json?.reason));
const g = new Gateway(sc, "g");
await g.bind("ws-a");
let w = await g.write("wid-1", { put: { content: content("the zephyrquill marker lives in harbor nine") } });
for (let i = 0; i < 20 && w.outcome === "unavailable"; i++) { await sleep(200); w = await g.write("wid-1", { put: { content: content("the zephyrquill marker lives in harbor nine") } }); }
console.log(short(w));
await g.close();
await sc.killAndWait();
const r = spawnSync("strace", ["-f", "-e", "trace=copy_file_range", "-y", "-o", `${root}/trace.txt`, process.env.EID_BIN ?? "/data/tsw/checkout/target/debug/eidnara-host", "start", "--payload-dir", `${root}/payload`], { env: sc.env, stdio: ["ignore", "pipe", "pipe"] });
console.log("start after kill", r.stdout.toString().slice(0, 160));
await sleep(1500);
console.log(spawnSync("bash", ["-c", `grep -c copy_file_range ${root}/trace.txt; grep copy_file_range ${root}/trace.txt | head -12 | cut -c1-400`]).stdout.toString());
console.log("stop", JSON.stringify(sc.stop().json?.reason));
